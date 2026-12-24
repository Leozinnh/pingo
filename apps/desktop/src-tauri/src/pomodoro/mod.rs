//! O Pomodoro: tempo de foco, tempo de descanso, e o Pingo avisando ou cobrindo a tela.
//!
//! `ciclo` decide tudo, `balao` é o aviso ao lado do Pingo, `descanso` é a tela que cobre os
//! monitores (em um processo à parte) e aqui fica o motor, que dorme até a próxima mudança.

pub mod balao;
mod ciclo;
mod cobertura;
pub mod descanso;
pub mod relogio;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};

use crate::mascote;
use crate::voz::{self, Fala};
use balao::{Aviso, Toque};
pub use ciclo::{Acao, Jeito, Retrato};
use ciclo::{Ajustes, Ciclo, Dia, Entorno, Fato, Ms, Volta};
use descanso::{Capa, Situacao};

/// Com a tela coberta, de quanto em quanto tempo dizer a ela que o Pingo está bem.
const SINAL: Duration = Duration::from_secs(1);

struct Pc;

impl Entorno for Pc {
    fn agora(&self) -> Ms {
        relogio::agora()
    }
    fn dia(&self) -> String {
        relogio::dia()
    }
    fn tela_cheia(&self) -> bool {
        !mascote::telas_cheias().is_empty()
    }
}

/// O que fica em `pomodoro.json`. Se está ligado não fica: ele começa sempre desligado.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Arquivo {
    ajustes: Ajustes,
    hoje: Dia,
}

impl Arquivo {
    /// Sem arquivo, ou com um arquivo estragado, vale o padrão.
    fn ler(arquivo: &Path) -> Arquivo {
        std::fs::read_to_string(arquivo)
            .ok()
            .and_then(|texto| serde_json::from_str(&texto).ok())
            .unwrap_or_default()
    }

    fn salvar(&self, arquivo: &Path) -> std::io::Result<()> {
        if let Some(pasta) = arquivo.parent() {
            std::fs::create_dir_all(pasta)?;
        }
        std::fs::write(arquivo, serde_json::to_string_pretty(self)?)
    }
}

/// Comanda o Pomodoro a partir do menu, do balão e da aba.
#[derive(Clone)]
pub struct Controle {
    dentro: Arc<(Mutex<Ciclo>, Condvar)>,
    arquivo: Arc<PathBuf>,
}

impl Controle {
    pub fn novo(arquivo: PathBuf) -> Controle {
        let Arquivo { ajustes, hoje } = Arquivo::ler(&arquivo);
        let ciclo = Ciclo::novo(ajustes, hoje);
        Controle { dentro: Arc::new((Mutex::new(ciclo), Condvar::new())), arquivo: Arc::new(arquivo) }
    }

    pub fn pedir(&self, acao: Acao) {
        self.mudar(|c| c.pedir(acao, &Pc));
    }

    pub fn bloquearam_a_tela(&self) {
        self.mudar(|c| c.saiu(&Pc));
    }

    pub fn desbloquearam_a_tela(&self) {
        self.mudar(|c| c.voltou(&Pc));
    }

    /// O PC voltou da suspensão. Sem isto, o motor só perceberia em até meio minuto.
    pub fn acordou(&self) {
        self.mudar(|c| c.tique(&Pc));
    }

    pub fn retrato(&self) -> Retrato {
        self.ciclo().retrato(&Pc)
    }

    fn mudar(&self, mudanca: impl FnOnce(&mut Ciclo)) {
        mudanca(&mut self.ciclo());
        self.dentro.1.notify_one();
    }

    fn ciclo(&self) -> MutexGuard<'_, Ciclo> {
        self.dentro.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Liga o motor, em uma linha de execução própria. Desligado, ele não gasta nada.
    pub fn iniciar(&self, pingo: mascote::Controle) -> std::io::Result<()> {
        let controle = self.clone();
        std::thread::Builder::new().name("pomodoro".into()).spawn(move || controle.viver(pingo))?;
        Ok(())
    }

    fn viver(&self, pingo: mascote::Controle) {
        // As medidas das janelas em pixels reais, para reconhecer a tela cheia.
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let mut capa: Option<Capa> = None;
        let mut ciclo = self.ciclo();
        loop {
            ciclo.tique(&Pc);
            match capa.as_mut().map(Capa::conferir) {
                Some(Situacao::Interrompida) => ciclo.emergencia(&Pc),
                // Terminou por conta própria, um instante antes do motor. Não abre outra vez.
                Some(Situacao::Terminou) => capa = None,
                Some(Situacao::Aberta) | None => {}
            }
            let fatos = ciclo.fatos();
            let retrato = ciclo.retrato(&Pc);
            let coberto = ciclo.coberto();
            let arquivo = Arquivo { ajustes: ciclo.ajustes, hoje: ciclo.hoje.clone() };
            drop(ciclo);

            if !coberto {
                capa = None;
            }
            for fato in fatos {
                match fato {
                    // Se não der para gravar, vale até fechar o programa.
                    Fato::Salvar => {
                        if let Err(erro) = arquivo.salvar(&self.arquivo) {
                            eprintln!("não consegui salvar o Pomodoro: {erro}");
                        }
                    }
                    Fato::FocoFeito => pingo.comemorar(),
                    Fato::Descansando { .. } if coberto => {
                        pingo.dizer(None);
                        match Capa::abrir(retrato.resta) {
                            Ok(nova) => capa = Some(nova),
                            // Sem a tela, o descanso segue só com o aviso.
                            Err(erro) => {
                                eprintln!("não consegui abrir a tela de descanso: {erro}");
                                pingo.dizer(falar(fato, &retrato));
                            }
                        }
                    }
                    _ => {
                        if matches!(fato, Fato::HoraDeDescansar) {
                            voz::falar(Fala::Descanso);
                        }
                        if matches!(fato, Fato::DeVolta(Volta::Descansou)) {
                            pingo.comemorar();
                            voz::falar(Fala::Volta);
                        }
                        pingo.dizer(falar(fato, &retrato));
                    }
                }
            }
            pingo.descansar(retrato.fase == "descanso" && !retrato.pausado);

            // O que mudou enquanto a trava esteve solta já conta para o sono.
            ciclo = self.ciclo();
            let sono = ciclo.dormir().map(relogio::espera);
            let sono = if capa.is_some() { Some(sono.map_or(SINAL, |s| s.min(SINAL))) } else { sono };
            if ciclo.tem_fatos() {
                continue;
            }
            let avisar = &self.dentro.1;
            ciclo = match sono {
                Some(sono) => avisar.wait_timeout(ciclo, sono).map_or_else(|e| e.into_inner().0, |r| r.0),
                None => avisar.wait(ciclo).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }
}

fn minutos(quantos: u64) -> String {
    if quantos == 1 { "1 minuto".into() } else { format!("{quantos} minutos") }
}

/// As palavras do Pingo para cada acontecimento.
fn falar(fato: Fato, r: &Retrato) -> Option<Aviso> {
    let a = &r.ajustes;
    let foco = minutos(a.foco);
    let entendi = ("Entendi", Toque::Fechar);
    let aviso = |titulo: &'static str, linhas: [String; 2], botoes: &[_], segundos| {
        Some(Aviso { titulo, linhas, botoes: botoes.to_vec(), segundos })
    };
    match fato {
        Fato::HoraDeDescansar => {
            let longo = a.descanso_longo && r.seguidos >= a.cada;
            let quanto = minutos(if longo { a.longo } else { a.descanso });
            let convite = if longo { "Agora o descanso é longo:" } else { "Que tal parar por" };
            let fim = if longo { "." } else { "?" };
            aviso(
                "Hora de descansar",
                [format!("Você focou por {foco}."), format!("{convite} {quanto}{fim}")],
                &[("Descansar", Toque::Pomodoro(Acao::Pular)), ("Mais 5 min", Toque::Pomodoro(Acao::Adiar))],
                45,
            )
        }
        Fato::FaltaPouco { pode_adiar } => {
            let linhas = ["Vou cobrir a tela para o descanso.".into(), "Salve o que estiver aberto.".into()];
            let adiar = ("Adiar 5 min", Toque::Pomodoro(Acao::Adiar));
            let botoes: &[_] = if pode_adiar { &[entendi, adiar] } else { &[entendi] };
            aviso("Falta 1 minuto", linhas, botoes, 60)
        }
        Fato::TelaCheia => aviso(
            "Hora de descansar",
            ["O descanso começa quando você".into(), "sair da tela cheia.".into()],
            &[entendi],
            15,
        ),
        Fato::Descansando { .. } => {
            let (titulo, detalhe) = descanso::sugestao(relogio::real() / 1000);
            aviso(titulo, [detalhe.into(), "Eu aviso quando acabar.".into()], &[], 12)
        }
        Fato::DeVolta(Volta::Descansou) => aviso(
            "Descanso feito!",
            ["Valendo mais um foco".into(), format!("de {foco}.")],
            &[entendi, ("Pausar", Toque::Pomodoro(Acao::Pausar))],
            12,
        ),
        Fato::DeVolta(Volta::EsteveFora) => aviso(
            "Que bom que voltou",
            ["O tempo fora valeu como descanso.".into(), format!("Valendo um foco de {foco}.")],
            &[entendi, ("Pausar", Toque::Pomodoro(Acao::Pausar))],
            12,
        ),
        Fato::DeVolta(Volta::Emergencia) => aviso(
            "Descanso encerrado",
            ["O PC é seu de novo.".into(), format!("Valendo um foco de {foco}.")],
            &[entendi, ("Desligar", Toque::Pomodoro(Acao::Desligar))],
            12,
        ),
        Fato::Silencio | Fato::FocoFeito | Fato::Salvar => None,
    }
}

#[tauri::command]
pub fn pomodoro(controle: tauri::State<Controle>) -> Retrato {
    controle.retrato()
}

#[tauri::command]
pub fn pomodoro_pedir(acao: Acao, controle: tauri::State<Controle>) -> Retrato {
    controle.pedir(acao);
    controle.retrato()
}

#[cfg(test)]
mod testes {
    use super::*;
    use ciclo::Jeito;

    #[test]
    fn salva_le_e_ignora_arquivo_estragado() {
        let pasta = std::env::temp_dir().join(format!("pingo-pomodoro-{}", std::process::id()));
        let arquivo = pasta.join("pomodoro.json");
        assert_eq!(Arquivo::ler(&arquivo).ajustes, Ajustes::default());
        let ajustes = Ajustes { foco: 45, descanso: 15, jeito: Jeito::Obrigar, ..Ajustes::default() };
        let hoje = Dia { dia: "2026-12-22".into(), focos: 3, minutos: 135 };
        Arquivo { ajustes, hoje: hoje.clone() }.salvar(&arquivo).unwrap();
        let lido = Arquivo::ler(&arquivo);
        assert_eq!((lido.ajustes, lido.hoje), (ajustes, hoje));
        std::fs::write(&arquivo, "{ quebrado").unwrap();
        assert_eq!(Arquivo::ler(&arquivo).ajustes, Ajustes::default());
        // Valores absurdos são corrigidos ao entrar.
        std::fs::write(&arquivo, r#"{ "ajustes": { "foco": 99999 } }"#).unwrap();
        assert_eq!(Controle::novo(arquivo).retrato().ajustes, Ajustes { foco: 120, ..Ajustes::default() });
        std::fs::remove_dir_all(pasta).unwrap();
    }

    #[test]
    fn a_aba_e_o_rust_falam_a_mesma_lingua() {
        let ler = |texto| serde_json::from_str::<Acao>(texto).unwrap();
        assert_eq!(ler(r#""recomecar""#), Acao::Recomecar);
        let texto = r#"{"ajustar":{"foco":15,"descanso":5,"descanso_longo":true,"longo":20,"cada":3,"jeito":"obrigar"}}"#;
        let ajustes = Ajustes {
            foco: 15,
            descanso: 5,
            descanso_longo: true,
            longo: 20,
            cada: 3,
            jeito: Jeito::Obrigar,
        };
        assert_eq!(ler(texto), Acao::Ajustar(ajustes));
    }
}
