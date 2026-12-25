//! Bom dia e boa noite: na primeira vez que a pessoa usa o computador, o Pingo conta como está o dia; à
//! noite, o que ela fez e o que ficou para amanhã.
//!
//! O dia começa às quatro da manhã, para quem ainda está acordado de madrugada. O texto é o mesmo
//! de "ei Pingo, bom dia" e "ei Pingo, boa noite": quem o prepara é a janela escondida do `ouvido`, com
//! `painel/src/listas/perguntas.ts`. Quem fala é o Pingo, que vem buscá-lo na hora de mostrar.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::agenda::{self, contas::Agora, contas::MINUTO};
use crate::mascote::{self, Controle};
use crate::ouvido;
use crate::voz::Fala;

/// De quanto em quanto tempo ver se a pessoa chegou.
const PASSO: Duration = Duration::from_secs(15);
/// Mexeu há menos segundos que isto: está no computador.
const MEXEU: f64 = 30.0;
const HORA: i64 = 60 * MINUTO;
const COMECO_DO_DIA: i64 = 4 * HORA;
/// Daqui em diante, até o dia virar, é hora do boa noite.
const NOITE: i64 = 18 * HORA - COMECO_DO_DIA;
/// Quem acabou de ouvir como está o dia ainda não tem o que contar dele.
const ENTRE_OS_DOIS: i64 = 3 * HORA;
/// Um texto mais velho que isto é feito de novo: algo pode ter mudado enquanto ele esperava.
const VALE: i64 = 20 * MINUTO;
/// Se o texto não vier, tenta outra vez depois disto.
const TENTAR: i64 = 5 * MINUTO;

static LIGADO: AtomicBool = AtomicBool::new(false);
static QUADRO: Mutex<Quadro> = Mutex::new(Quadro {
    visto: Visto { dia: None, em: None, noite: None },
    pedido: None,
    texto: None,
    no_balao: None,
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Resumo {
    BomDia,
    BoaNoite,
}

impl Resumo {
    /// O que a pessoa diria para ouvir o mesmo.
    pub fn frase(self) -> &'static str {
        match self {
            Resumo::BomDia => "Ei Pingo, bom dia",
            Resumo::BoaNoite => "Ei Pingo, boa noite",
        }
    }
}

/// O que fica em `bom-dia.json`. Os dias são contados desde 1970.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Visto {
    /// O último dia em que ele deu bom dia, e quando, em milissegundos.
    dia: Option<i64>,
    em: Option<i64>,
    /// O último dia em que ele deu boa noite.
    noite: Option<i64>,
}

struct Quadro {
    visto: Visto,
    /// Qual texto foi pedido, e quando, em milissegundos desde 1970.
    pedido: Option<(Resumo, i64)>,
    texto: Option<String>,
    no_balao: Option<Resumo>,
}

#[derive(Debug, PartialEq)]
enum Passo {
    Nada,
    /// Falta o texto, ou o que há está velho.
    Preparar(Resumo),
    /// O texto está pronto.
    Avisar(Resumo),
}

impl Visto {
    /// O que falta contar agora.
    fn falta(&self, agora: Agora) -> Option<Resumo> {
        let hoje = dia(agora);
        if self.dia != Some(hoje) {
            return Some(Resumo::BomDia);
        }
        let descansou = self.em.is_none_or(|em| (agora.utc - em).abs() >= ENTRE_OS_DOIS);
        let de_noite = (agora.utc + agora.fuso - COMECO_DO_DIA).rem_euclid(24 * HORA) >= NOITE;
        (self.noite != Some(hoje) && de_noite && descansou).then_some(Resumo::BoaNoite)
    }
}

impl Quadro {
    fn passo(&self, agora: Agora) -> Passo {
        let Some(qual) = self.visto.falta(agora) else { return Passo::Nada };
        // O relógio pode ter sido atrasado.
        let faz =
            self.pedido.filter(|(pedido, _)| *pedido == qual).map(|(_, quando)| (agora.utc - quando).abs());
        match (&self.texto, faz) {
            (Some(_), Some(faz)) if faz < VALE => Passo::Avisar(qual),
            (None, Some(faz)) if faz < TENTAR => Passo::Nada,
            _ => Passo::Preparar(qual),
        }
    }
}

fn quadro() -> MutexGuard<'static, Quadro> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

/// O dia em que a pessoa acha que está.
pub fn dia(agora: Agora) -> i64 {
    (agora.utc + agora.fuso - COMECO_DO_DIA).div_euclid(24 * HORA)
}

fn de_manha(agora: Agora) -> bool {
    (COMECO_DO_DIA..12 * HORA).contains(&(agora.utc + agora.fuso).rem_euclid(24 * HORA))
}

pub fn ligar(ligado: bool) {
    LIGADO.store(ligado, Ordering::Relaxed);
}

/// Começa a esperar a pessoa chegar.
pub fn iniciar(arquivo: PathBuf, ouvido: ouvido::Controle, pingo: Controle) -> std::io::Result<()> {
    std::thread::Builder::new().name("bom-dia".into()).spawn(move || esperar(&arquivo, ouvido, pingo))?;
    Ok(())
}

/// O texto que foi pedido ao `ouvido`.
pub fn chegou(resumo: Resumo, texto: String) {
    let mut quadro = quadro();
    if quadro.pedido.is_some_and(|(pedido, _)| pedido == resumo) {
        quadro.texto = Some(texto);
    }
}

/// O que o Pingo deve dizer agora, em voz alta e no balão.
pub fn recado() -> Option<(Fala, String)> {
    let mut quadro = quadro();
    let agora = agenda::agora();
    if !LIGADO.load(Ordering::Relaxed) {
        return None;
    }
    let Passo::Avisar(resumo) = quadro.passo(agora) else { return None };
    let fala = match resumo {
        Resumo::BoaNoite => Fala::BoaNoite,
        // "Bom dia" só de manhã.
        Resumo::BomDia if de_manha(agora) => Fala::BomDia,
        Resumo::BomDia => Fala::SeuDia,
    };
    quadro.no_balao = Some(resumo);
    Some((fala, quadro.texto.clone()?))
}

/// A pessoa viu o balão, ou teve tempo para isso: agora, só amanhã.
pub fn viram() {
    let mut quadro = quadro();
    let agora = agenda::agora();
    match quadro.no_balao.take() {
        Some(Resumo::BomDia) => (quadro.visto.dia, quadro.visto.em) = (Some(dia(agora)), Some(agora.utc)),
        Some(Resumo::BoaNoite) => quadro.visto.noite = Some(dia(agora)),
        None => return,
    }
    quadro.texto = None;
}

fn esperar(arquivo: &Path, ouvido: ouvido::Controle, pingo: Controle) {
    let mut guardado = ler(arquivo);
    quadro().visto = guardado;
    loop {
        std::thread::sleep(PASSO);
        let visto = quadro().visto;
        if visto != guardado {
            guardado = visto;
            if let Err(erro) = guardar(arquivo, visto) {
                eprintln!("não consegui lembrar do bom dia: {erro}");
            }
        }
        let agora = agenda::agora();
        if !LIGADO.load(Ordering::Relaxed) || visto.falta(agora).is_none() || !chegou_alguem() {
            continue;
        }
        let mut quadro = quadro();
        match quadro.passo(agora) {
            Passo::Nada => {}
            Passo::Preparar(qual) => {
                (quadro.pedido, quadro.texto) = (Some((qual, agora.utc)), None);
                drop(quadro);
                ouvido.preparar_resumo(qual);
            }
            // Repetido a cada volta: ele pode estar ocupado com outro aviso.
            Passo::Avisar(_) => pingo.avisar(),
        }
    }
}

/// A pessoa está usando o computador e o Pingo está à vista: nem escondido, nem atrás de um jogo.
fn chegou_alguem() -> bool {
    mascote::sem_uso() < MEXEU && !mascote::tela_bloqueada() && mascote::a_vista()
}

fn ler(arquivo: &Path) -> Visto {
    let texto = std::fs::read_to_string(arquivo).unwrap_or_default();
    serde_json::from_str(&texto).unwrap_or_default()
}

fn guardar(arquivo: &Path, visto: Visto) -> std::io::Result<()> {
    if let Some(pasta) = arquivo.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    std::fs::write(arquivo, serde_json::to_string(&visto)?)
}

#[cfg(test)]
mod testes {
    use super::*;

    const DIA: i64 = 24 * HORA;

    /// Em Brasília, a esta hora do dia 20000.
    fn as_horas(horas: f64) -> Agora {
        let fuso = -3 * HORA;
        Agora { utc: 20_000 * DIA + (horas * HORA as f64) as i64 - fuso, fuso }
    }

    #[test]
    fn o_dia_comeca_as_quatro_da_manha() {
        assert_eq!(dia(as_horas(3.9)), 19_999);
        assert_eq!(dia(as_horas(4.0)), 20_000);
        assert_eq!(dia(as_horas(23.9)), 20_000);
        assert_eq!(dia(as_horas(27.0)), 20_000);
        assert!(!de_manha(as_horas(3.0)) && de_manha(as_horas(8.0)) && !de_manha(as_horas(12.0)));
    }

    #[test]
    fn conta_uma_vez_por_dia_e_refaz_o_que_ficou_velho() {
        use Resumo::BomDia;
        let visto = Visto { dia: Some(19_999), em: None, noite: Some(19_999) };
        let mut quadro = Quadro { visto, pedido: None, texto: None, no_balao: None };
        assert_eq!(quadro.passo(as_horas(3.0)), Passo::Nada);
        assert_eq!(quadro.passo(as_horas(8.0)), Passo::Preparar(BomDia));
        quadro.pedido = Some((BomDia, as_horas(8.0).utc));
        assert_eq!(quadro.passo(as_horas(8.01)), Passo::Nada);
        // O texto não veio.
        assert_eq!(quadro.passo(as_horas(8.1)), Passo::Preparar(BomDia));
        quadro.texto = Some("Bom dia!".into());
        assert_eq!(quadro.passo(as_horas(8.1)), Passo::Avisar(BomDia));
        assert_eq!(quadro.passo(as_horas(9.0)), Passo::Preparar(BomDia));
        quadro.visto.dia = Some(20_000);
        assert_eq!(quadro.passo(as_horas(9.0)), Passo::Nada);
        assert_eq!(quadro.passo(as_horas(32.0)), Passo::Preparar(BomDia));
    }

    #[test]
    fn boa_noite_so_de_noite_e_longe_do_bom_dia() {
        use Resumo::{BoaNoite, BomDia};
        let mut visto = Visto { dia: Some(20_000), em: Some(as_horas(8.0).utc), noite: None };
        assert_eq!(visto.falta(as_horas(17.9)), None);
        assert_eq!(visto.falta(as_horas(18.0)), Some(BoaNoite));
        // Depois da meia-noite ainda é a mesma noite.
        assert_eq!(visto.falta(as_horas(27.0)), Some(BoaNoite));
        assert_eq!(visto.falta(as_horas(28.0)), Some(BomDia));
        // Ligou o computador às sete da noite.
        visto.em = Some(as_horas(19.0).utc);
        assert_eq!(visto.falta(as_horas(21.0)), None);
        assert_eq!(visto.falta(as_horas(22.0)), Some(BoaNoite));
        visto.noite = Some(20_000);
        assert_eq!(visto.falta(as_horas(23.0)), None);
        // O texto do bom dia não serve para a noite.
        let visto = Visto { noite: None, ..visto };
        let quadro = Quadro {
            visto,
            pedido: Some((BomDia, as_horas(23.0).utc)),
            texto: Some("Oi".into()),
            no_balao: None,
        };
        assert_eq!(quadro.passo(as_horas(23.0)), Passo::Preparar(BoaNoite));
    }

    #[test]
    fn lembra_o_dia_e_aguenta_arquivo_estragado() {
        let pasta = std::env::temp_dir().join(format!("pingo-bom-dia-{}", std::process::id()));
        let arquivo = pasta.join("bom-dia.json");
        assert_eq!(ler(&arquivo), Visto::default());
        let visto = Visto { dia: Some(20_000), em: Some(5), noite: None };
        guardar(&arquivo, visto).unwrap();
        assert_eq!(ler(&arquivo), visto);
        // Como a versão 0.5.0 guardava.
        std::fs::write(&arquivo, r#"{"dia":20000}"#).unwrap();
        assert_eq!(ler(&arquivo), Visto { dia: Some(20_000), ..Visto::default() });
        std::fs::write(&arquivo, "{ quebrado").unwrap();
        assert_eq!(ler(&arquivo), Visto::default());
        std::fs::remove_dir_all(pasta).unwrap();
    }
}
