//! As fases do Pomodoro: foco, descanso, adiar, pausar e o que fazer depois de uma ausência.
//!
//! Aqui não há nada de Windows. O relógio, a data e a tela cheia chegam por `Entorno`, e o
//! que deve aparecer na tela sai em `fatos`, por isso tudo pode ser testado sem esperar.

use serde::{Deserialize, Serialize};

/// Milissegundos de um relógio que nunca volta nem pula, mesmo se mudarem a hora do PC.
pub type Ms = u64;

pub const MINUTO: Ms = 60_000;
/// Quanto antes o jeito "obrigar" avisa, para dar tempo de salvar.
const AVISO: Ms = MINUTO;
const EXTRA: Ms = 5 * MINUTO;
/// No jeito "avisar", o tempo entre um lembrete e outro.
const LEMBRETE: Ms = 5 * MINUTO;
/// Sem notícias por mais que isto, o PC estava suspenso. O motor acorda no máximo a cada
/// `PASSO`, então não há como confundir.
const SALTO: Ms = 90_000;
const PASSO: Ms = 30_000;
/// De quanto em quanto tempo olhar se há algo em tela cheia, quando isso importa.
const OLHADA: Ms = 2_000;

/// O que a lógica precisa saber do mundo.
pub trait Entorno {
    fn agora(&self) -> Ms;
    /// O dia de hoje no calendário, só para o resumo.
    fn dia(&self) -> String;
    fn tela_cheia(&self) -> bool;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Jeito {
    #[default]
    Avisar,
    Obrigar,
}

/// O que a pessoa escolhe na aba. Os tempos são em minutos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub foco: u64,
    pub descanso: u64,
    pub descanso_longo: bool,
    pub longo: u64,
    /// O descanso longo vem depois de tantos focos.
    pub cada: u32,
    pub jeito: Jeito,
}

impl Default for Ajustes {
    fn default() -> Ajustes {
        Ajustes { foco: 25, descanso: 5, descanso_longo: false, longo: 15, cada: 4, jeito: Jeito::Avisar }
    }
}

impl Ajustes {
    /// Traz para os limites o que vier do arquivo ou da aba.
    pub fn sensatos(self) -> Ajustes {
        Ajustes {
            foco: self.foco.clamp(5, 120),
            descanso: self.descanso.clamp(1, 30),
            longo: self.longo.clamp(5, 60),
            cada: self.cada.clamp(2, 8),
            ..self
        }
    }
}

/// Resumo de um dia.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dia {
    pub dia: String,
    pub focos: u32,
    pub minutos: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Acao {
    Ligar,
    Desligar,
    Pausar,
    Continuar,
    /// Vai para a fase seguinte agora.
    Pular,
    /// Começa o foco do zero.
    Recomecar,
    /// Mais cinco minutos.
    Adiar,
    Ajustar(Ajustes),
}

/// O que acabou de acontecer, para o Pingo contar à pessoa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fato {
    /// Nada mais a dizer: fecha o balão.
    Silencio,
    FaltaPouco {
        pode_adiar: bool,
    },
    /// O tempo acabou, mas há algo em tela cheia e o descanso espera.
    TelaCheia,
    FocoFeito,
    HoraDeDescansar,
    Descansando {
        longo: bool,
    },
    DeVolta(Volta),
    /// O arquivo precisa ser gravado.
    Salvar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Volta {
    Descansou,
    /// Ficou fora do PC tempo suficiente para valer como descanso.
    EsteveFora,
    Emergencia,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Aviso {
    Falta,
    Dado,
    /// A tela cheia segurou o aviso; depois dela, ele vem com um minuto inteiro.
    Segurando,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fase {
    Desligado,
    Foco {
        fim: Ms,
        aviso: Aviso,
        /// Já entrou no resumo do dia, ou não deve entrar.
        contado: bool,
    },
    /// Só no jeito "avisar": o foco acabou e a pessoa ainda não disse que vai descansar.
    Chamando {
        lembrar: Ms,
    },
    Descanso {
        fim: Ms,
        longo: bool,
        coberto: bool,
    },
}

/// O que a aba e o menu mostram.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Retrato {
    pub fase: &'static str,
    pub resta: Ms,
    pub total: Ms,
    pub pausado: bool,
    pub longo: bool,
    /// O tempo acabou e o descanso espera a tela cheia sair.
    pub segurando: bool,
    /// Focos seguidos desde o último descanso longo.
    pub seguidos: u32,
    pub ajustes: Ajustes,
    pub focos_hoje: u32,
    pub minutos_hoje: u64,
}

impl Retrato {
    /// O que cabe em uma linha do menu. `None` com ele desligado.
    pub fn resumo(&self) -> Option<String> {
        let nome = match self.fase {
            "desligado" => return None,
            "chamando" => return Some("descanse!".into()),
            _ if self.segurando => return Some("esperando".into()),
            _ if self.pausado => "pausa",
            fase => fase,
        };
        let segundos = self.resta.div_ceil(1000);
        Some(format!("{nome} {}:{:02}", segundos / 60, segundos % 60))
    }
}

pub struct Ciclo {
    pub ajustes: Ajustes,
    pub hoje: Dia,
    fase: Fase,
    /// Desde quando está pausado.
    pausado: Option<Ms>,
    /// Desde quando a tela está bloqueada.
    ausente: Option<Ms>,
    /// A última vez que o motor deu notícias.
    ultimo: Ms,
    adiou: bool,
    seguidos: u32,
    fatos: Vec<Fato>,
}

impl Ciclo {
    pub fn novo(ajustes: Ajustes, hoje: Dia) -> Ciclo {
        Ciclo {
            ajustes: ajustes.sensatos(),
            hoje,
            fase: Fase::Desligado,
            pausado: None,
            ausente: None,
            ultimo: 0,
            adiou: false,
            seguidos: 0,
            fatos: Vec::new(),
        }
    }

    pub fn fatos(&mut self) -> Vec<Fato> {
        std::mem::take(&mut self.fatos)
    }

    pub fn tem_fatos(&self) -> bool {
        !self.fatos.is_empty()
    }

    /// A tela deve estar coberta agora.
    pub fn coberto(&self) -> bool {
        matches!(self.fase, Fase::Descanso { coberto: true, .. })
    }

    pub fn pedir(&mut self, acao: Acao, e: &impl Entorno) {
        let agora = e.agora();
        self.tique(e);
        // Quem mexe aqui está na frente do PC.
        self.ausente = None;
        match acao {
            Acao::Ligar if self.fase == Fase::Desligado => self.comecar_foco(agora),
            Acao::Desligar => {
                (self.fase, self.pausado, self.seguidos) = (Fase::Desligado, None, 0);
                self.fatos.push(Fato::Silencio);
            }
            Acao::Pausar if self.pausado.is_none() && self.contando() && !self.coberto() => {
                self.pausado = Some(agora);
                self.fatos.push(Fato::Silencio);
            }
            Acao::Continuar => self.continuar(agora),
            Acao::Recomecar if self.fase != Fase::Desligado => {
                self.pausado = None;
                self.fatos.push(Fato::Silencio);
                self.comecar_foco(agora);
            }
            Acao::Pular => self.pular(agora),
            Acao::Adiar => self.adiar(agora),
            Acao::Ajustar(novos) => self.ajustar(novos.sensatos(), agora),
            _ => {}
        }
        self.tique(e);
    }

    /// A tela foi bloqueada.
    pub fn saiu(&mut self, e: &impl Entorno) {
        self.tique(e);
        self.ausente.get_or_insert(e.agora());
    }

    /// A tela foi desbloqueada.
    pub fn voltou(&mut self, e: &impl Entorno) {
        if let Some(desde) = self.ausente.take() {
            self.ultimo = e.agora();
            self.descontar_ausencia(desde, e);
        }
        self.tique(e);
    }

    /// A pessoa usou a saída de emergência da tela de descanso.
    pub fn emergencia(&mut self, e: &impl Entorno) {
        if self.coberto() {
            self.fatos.push(Fato::DeVolta(Volta::Emergencia));
            self.comecar_foco(e.agora());
        }
    }

    /// Muda de fase se já deu a hora. Pode ser chamado a qualquer momento.
    pub fn tique(&mut self, e: &impl Entorno) {
        let agora = e.agora();
        let antes = std::mem::replace(&mut self.ultimo, agora);
        if self.ausente.is_some() || self.pausado.is_some() || self.fase == Fase::Desligado {
            return;
        }
        if agora - antes > SALTO {
            self.descontar_ausencia(antes, e);
        }
        match self.fase {
            Fase::Foco { fim, contado, .. } if self.ajustes.jeito == Jeito::Avisar && agora >= fim => {
                self.contar(contado, e);
                self.fatos.push(Fato::HoraDeDescansar);
                self.fase = Fase::Chamando { lembrar: agora + LEMBRETE };
            }
            Fase::Foco { fim, aviso, contado }
                if self.ajustes.jeito == Jeito::Obrigar && agora + AVISO >= fim =>
            {
                match aviso {
                    Aviso::Dado if agora < fim => {}
                    _ if e.tela_cheia() => {
                        if agora >= fim && aviso != Aviso::Segurando {
                            self.fase = Fase::Foco { fim, aviso: Aviso::Segurando, contado };
                            self.fatos.push(Fato::TelaCheia);
                        }
                    }
                    Aviso::Dado => {
                        self.contar(contado, e);
                        self.comecar_descanso(agora);
                    }
                    Aviso::Falta | Aviso::Segurando => {
                        let fim = fim.max(agora + AVISO);
                        self.fase = Fase::Foco { fim, aviso: Aviso::Dado, contado };
                        self.fatos.push(Fato::FaltaPouco { pode_adiar: !self.adiou });
                    }
                }
            }
            Fase::Chamando { lembrar } if agora >= lembrar => {
                self.fatos.push(Fato::HoraDeDescansar);
                self.fase = Fase::Chamando { lembrar: agora + LEMBRETE };
            }
            Fase::Descanso { fim, .. } if agora >= fim => {
                self.fatos.push(Fato::DeVolta(Volta::Descansou));
                self.comecar_foco(agora);
            }
            _ => {}
        }
    }

    /// Quanto o motor pode dormir. `None`: até alguém pedir algo.
    pub fn dormir(&self) -> Option<Ms> {
        if self.ausente.is_some() || self.pausado.is_some() {
            return None;
        }
        let ate = match self.fase {
            Fase::Desligado => return None,
            Fase::Foco { fim, .. } if self.ajustes.jeito == Jeito::Avisar => fim,
            Fase::Foco { fim, aviso: Aviso::Dado, .. } => fim,
            Fase::Foco { fim, .. } => (fim - AVISO.min(fim)).max(self.ultimo + OLHADA),
            Fase::Chamando { lembrar } => lembrar,
            Fase::Descanso { fim, .. } => fim,
        };
        Some(ate.saturating_sub(self.ultimo).min(PASSO))
    }

    pub fn retrato(&self, e: &impl Entorno) -> Retrato {
        let agora = self.pausado.or(self.ausente).unwrap_or(e.agora());
        let (fase, fim, total, longo) = match self.fase {
            Fase::Desligado => ("desligado", None, self.ajustes.foco, false),
            Fase::Foco { fim, .. } => ("foco", Some(fim), self.ajustes.foco, false),
            Fase::Chamando { .. } => ("chamando", Some(agora), self.ajustes.foco, false),
            Fase::Descanso { fim, longo, .. } => {
                let total = if longo { self.ajustes.longo } else { self.ajustes.descanso };
                ("descanso", Some(fim), total, longo)
            }
        };
        let resta = fim.map_or(total * MINUTO, |fim| fim.saturating_sub(agora));
        let hoje = Some(&self.hoje).filter(|h| h.dia == e.dia());
        Retrato {
            fase,
            resta,
            total: (total * MINUTO).max(resta),
            pausado: self.pausado.is_some(),
            longo,
            segurando: matches!(self.fase, Fase::Foco { aviso: Aviso::Segurando, .. }),
            seguidos: self.seguidos,
            ajustes: self.ajustes,
            focos_hoje: hoje.map_or(0, |h| h.focos),
            minutos_hoje: hoje.map_or(0, |h| h.minutos),
        }
    }

    /// Há um tempo correndo, que pode ser pausado.
    fn contando(&self) -> bool {
        matches!(self.fase, Fase::Foco { .. } | Fase::Descanso { .. })
    }

    fn comecar_foco(&mut self, agora: Ms) {
        self.adiou = false;
        let fim = agora + self.ajustes.foco * MINUTO;
        self.fase = Fase::Foco { fim, aviso: Aviso::Falta, contado: false };
    }

    fn comecar_descanso(&mut self, agora: Ms) {
        let longo = self.ajustes.descanso_longo && self.seguidos >= self.ajustes.cada;
        if longo {
            self.seguidos = 0;
        }
        let minutos = if longo { self.ajustes.longo } else { self.ajustes.descanso };
        let coberto = self.ajustes.jeito == Jeito::Obrigar;
        self.fase = Fase::Descanso { fim: agora + minutos * MINUTO, longo, coberto };
        self.fatos.push(Fato::Descansando { longo });
    }

    fn continuar(&mut self, agora: Ms) {
        let Some(desde) = self.pausado.take() else { return };
        self.empurrar(agora - desde);
    }

    /// O tempo parado não conta: tudo acontece mais tarde. O aviso de um minuto se repete.
    fn empurrar(&mut self, quanto: Ms) {
        match &mut self.fase {
            Fase::Foco { fim, aviso, .. } => {
                *fim += quanto;
                *aviso = Aviso::Falta;
            }
            Fase::Descanso { fim, .. } => *fim += quanto,
            Fase::Chamando { .. } | Fase::Desligado => {}
        }
    }

    fn pular(&mut self, agora: Ms) {
        self.pausado = None;
        match self.fase {
            Fase::Desligado => {}
            // Quem pediu já sabe: sem o aviso de um minuto, mas ainda respeitando a tela cheia.
            Fase::Foco { .. } if self.ajustes.jeito == Jeito::Obrigar => {
                self.fase = Fase::Foco { fim: agora, aviso: Aviso::Dado, contado: true };
            }
            Fase::Foco { .. } | Fase::Chamando { .. } => self.comecar_descanso(agora),
            Fase::Descanso { .. } => {
                self.fatos.push(Fato::Silencio);
                self.comecar_foco(agora);
            }
        }
    }

    fn adiar(&mut self, agora: Ms) {
        match self.fase {
            Fase::Chamando { .. } => {
                self.fase = Fase::Foco { fim: agora + EXTRA, aviso: Aviso::Falta, contado: true };
            }
            // Obrigando, só uma vez por foco e só depois do aviso.
            Fase::Foco { fim, aviso: Aviso::Dado, contado } if !self.adiou => {
                self.adiou = true;
                self.fase = Fase::Foco { fim: fim + EXTRA, aviso: Aviso::Falta, contado };
            }
            _ => return,
        }
        self.fatos.push(Fato::Silencio);
    }

    fn ajustar(&mut self, novos: Ajustes, agora: Ms) {
        let antigos = std::mem::replace(&mut self.ajustes, novos);
        if let Fase::Foco { fim, aviso, contado: false } = &mut self.fase
            && (novos.foco != antigos.foco || novos.jeito != antigos.jeito)
        {
            // O que já passou continua valendo, mas o foco nunca acaba de surpresa.
            let agora = self.pausado.unwrap_or(agora);
            *fim = (*fim + novos.foco * MINUTO).saturating_sub(antigos.foco * MINUTO).max(agora + AVISO);
            *aviso = Aviso::Falta;
            self.fatos.push(Fato::Silencio);
        }
        self.fatos.push(Fato::Salvar);
    }

    /// Põe o foco que acabou no resumo do dia.
    fn contar(&mut self, contado: bool, e: &impl Entorno) {
        if contado {
            return;
        }
        let dia = e.dia();
        if self.hoje.dia != dia {
            self.hoje = Dia { dia, ..Dia::default() };
        }
        self.hoje.focos += 1;
        self.hoje.minutos += self.ajustes.foco;
        self.seguidos += 1;
        self.fatos.extend([Fato::FocoFeito, Fato::Salvar]);
    }

    /// A pessoa esteve fora de `desde` até agora, com a tela bloqueada ou o PC suspenso.
    fn descontar_ausencia(&mut self, desde: Ms, e: &impl Entorno) {
        let agora = e.agora();
        let fora = agora - desde;
        if self.pausado.is_some() || self.fase == Fase::Desligado {
            return;
        }
        // No descanso, estar fora é descansar: o tempo segue correndo.
        if matches!(self.fase, Fase::Descanso { .. }) {
            return;
        }
        if fora < self.ajustes.descanso * MINUTO {
            return self.empurrar(fora);
        }
        if let Fase::Foco { fim, contado, .. } = self.fase
            && fim <= desde
        {
            self.contar(contado, e);
        }
        if fora >= self.ajustes.longo * MINUTO {
            self.seguidos = 0;
        }
        self.fatos.push(Fato::DeVolta(Volta::EsteveFora));
        self.comecar_foco(agora);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::cell::{Cell, RefCell};

    struct Falso {
        agora: Cell<Ms>,
        cheia: Cell<bool>,
        dia: RefCell<String>,
    }

    impl Entorno for Falso {
        fn agora(&self) -> Ms {
            self.agora.get()
        }
        fn dia(&self) -> String {
            self.dia.borrow().clone()
        }
        fn tela_cheia(&self) -> bool {
            self.cheia.get()
        }
    }

    struct Teste {
        c: Ciclo,
        e: Falso,
        vistos: Vec<Fato>,
    }

    impl Teste {
        fn novo(ajustes: Ajustes) -> Teste {
            let e = Falso {
                agora: Cell::new(1_000_000),
                cheia: Cell::new(false),
                dia: RefCell::new("2026-12-22".into()),
            };
            Teste { c: Ciclo::novo(ajustes, Dia::default()), e, vistos: Vec::new() }
        }

        fn ligado(ajustes: Ajustes) -> Teste {
            let mut t = Teste::novo(ajustes);
            t.pedir(Acao::Ligar);
            t
        }

        fn pedir(&mut self, acao: Acao) {
            self.c.pedir(acao, &self.e);
            self.vistos.extend(self.c.fatos());
        }

        /// Deixa passar o tempo como o motor faz: dormindo o que a lógica pedir.
        fn passar(&mut self, quanto: Ms) {
            let ate = self.e.agora.get() + quanto;
            let mut vezes = 0;
            while self.e.agora.get() < ate {
                let resta = ate - self.e.agora.get();
                let sono = self.c.dormir().unwrap_or(resta).min(resta);
                assert!(sono > 0 || vezes < 100_000, "o motor ficaria girando à toa");
                self.e.agora.set(self.e.agora.get() + sono);
                self.c.tique(&self.e);
                self.vistos.extend(self.c.fatos());
                vezes += 1;
            }
        }

        /// O PC suspende: o tempo anda sem ninguém dar notícias.
        fn suspender(&mut self, quanto: Ms) {
            self.e.agora.set(self.e.agora.get() + quanto);
            self.c.tique(&self.e);
            self.vistos.extend(self.c.fatos());
        }

        fn bloquear(&mut self, quanto: Ms) {
            self.c.saiu(&self.e);
            self.passar(quanto);
            self.c.voltou(&self.e);
            self.vistos.extend(self.c.fatos());
        }

        fn fase(&self) -> &'static str {
            self.c.retrato(&self.e).fase
        }

        fn resta(&self) -> Ms {
            self.c.retrato(&self.e).resta
        }

        /// O que aconteceu desde a última pergunta.
        fn vistos(&mut self) -> Vec<Fato> {
            std::mem::take(&mut self.vistos)
        }
    }

    const AVISAR: Ajustes =
        Ajustes { foco: 25, descanso: 5, descanso_longo: false, longo: 15, cada: 4, jeito: Jeito::Avisar };
    const OBRIGAR: Ajustes = Ajustes { jeito: Jeito::Obrigar, ..AVISAR };

    #[test]
    fn comeca_desligado_e_nao_acorda_o_motor() {
        let mut t = Teste::novo(AVISAR);
        assert_eq!((t.fase(), t.c.dormir()), ("desligado", None));
        t.passar(500 * MINUTO);
        assert_eq!((t.fase(), t.vistos()), ("desligado", vec![]));
    }

    #[test]
    fn ciclo_completo_avisando() {
        let mut t = Teste::ligado(AVISAR);
        t.passar(25 * MINUTO - 1);
        assert_eq!((t.fase(), t.resta(), t.vistos()), ("foco", 1, vec![]));
        t.passar(1);
        assert_eq!(t.fase(), "chamando");
        assert_eq!(t.vistos(), [Fato::FocoFeito, Fato::Salvar, Fato::HoraDeDescansar]);
        // Sem resposta, lembra de tempos em tempos e não descansa sozinho.
        t.passar(LEMBRETE * 2);
        assert_eq!(t.vistos(), [Fato::HoraDeDescansar; 2]);
        t.pedir(Acao::Pular);
        assert_eq!((t.fase(), t.c.coberto()), ("descanso", false));
        t.passar(5 * MINUTO);
        assert_eq!((t.fase(), t.resta()), ("foco", 25 * MINUTO));
        assert_eq!(t.vistos(), [Fato::Descansando { longo: false }, Fato::DeVolta(Volta::Descansou)]);
        assert_eq!((t.c.hoje.focos, t.c.hoje.minutos), (1, 25));
    }

    #[test]
    fn ciclo_completo_obrigando_avisa_um_minuto_antes() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(24 * MINUTO - 1);
        assert_eq!(t.vistos(), []);
        t.passar(1);
        assert_eq!(t.vistos(), [Fato::FaltaPouco { pode_adiar: true }]);
        t.passar(MINUTO - 1);
        assert!(!t.c.coberto());
        t.passar(1);
        assert!(t.c.coberto());
        t.passar(5 * MINUTO);
        assert_eq!((t.fase(), t.c.coberto()), ("foco", false));
    }

    #[test]
    fn mais_cinco_minutos_nao_conta_o_foco_duas_vezes() {
        let mut t = Teste::ligado(AVISAR);
        t.passar(25 * MINUTO);
        t.pedir(Acao::Adiar);
        assert_eq!((t.fase(), t.resta()), ("foco", 5 * MINUTO));
        t.vistos();
        t.passar(5 * MINUTO);
        assert_eq!((t.fase(), t.vistos()), ("chamando", vec![Fato::HoraDeDescansar]));
        assert_eq!(t.c.hoje.focos, 1);
    }

    #[test]
    fn obrigando_adia_uma_vez_so() {
        let mut t = Teste::ligado(OBRIGAR);
        // Antes do aviso não há o que adiar.
        t.pedir(Acao::Adiar);
        assert_eq!(t.resta(), 25 * MINUTO);
        t.passar(24 * MINUTO + 10_000);
        t.pedir(Acao::Adiar);
        assert_eq!(t.resta(), 5 * MINUTO + 50_000);
        t.vistos();
        t.passar(4 * MINUTO + 50_000);
        assert_eq!(t.vistos(), [Fato::FaltaPouco { pode_adiar: false }]);
        t.pedir(Acao::Adiar);
        assert_eq!(t.resta(), MINUTO);
        t.passar(MINUTO);
        assert!(t.c.coberto());
        // No foco seguinte pode de novo.
        t.passar(5 * MINUTO + 24 * MINUTO);
        assert!(t.vistos().contains(&Fato::FaltaPouco { pode_adiar: true }));
    }

    #[test]
    fn pausar_congela_o_tempo() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(10 * MINUTO);
        t.pedir(Acao::Pausar);
        assert_eq!(t.c.dormir(), None);
        t.passar(300 * MINUTO);
        assert_eq!((t.fase(), t.resta()), ("foco", 15 * MINUTO));
        t.pedir(Acao::Continuar);
        assert_eq!(t.resta(), 15 * MINUTO);
        t.passar(15 * MINUTO);
        assert!(t.c.coberto());
        // Com a tela coberta não há pausa: ela ficaria coberta para sempre.
        t.pedir(Acao::Pausar);
        assert!(!t.c.retrato(&t.e).pausado);
    }

    #[test]
    fn pausar_no_ultimo_minuto_avisa_de_novo_com_um_minuto_inteiro() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(25 * MINUTO - 5_000);
        t.pedir(Acao::Pausar);
        t.passar(MINUTO);
        t.vistos();
        t.pedir(Acao::Continuar);
        assert_eq!((t.vistos(), t.resta()), (vec![Fato::FaltaPouco { pode_adiar: true }], MINUTO));
    }

    #[test]
    fn pular_e_recomecar() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(3 * MINUTO);
        t.pedir(Acao::Pular);
        assert!(t.c.coberto(), "quem pediu não precisa do aviso");
        assert_eq!(t.c.hoje.focos, 0, "foco pulado não conta");
        t.pedir(Acao::Pular);
        assert_eq!((t.fase(), t.resta()), ("foco", 25 * MINUTO));
        t.passar(7 * MINUTO);
        t.pedir(Acao::Recomecar);
        assert_eq!((t.fase(), t.resta()), ("foco", 25 * MINUTO));
    }

    #[test]
    fn descanso_longo_a_cada_tantos_focos() {
        let ajustes = Ajustes { descanso_longo: true, cada: 3, ..OBRIGAR };
        let mut t = Teste::ligado(ajustes);
        let mut longos = Vec::new();
        for _ in 0..6 {
            t.passar(25 * MINUTO);
            let longo = t.c.retrato(&t.e).longo;
            longos.push(longo);
            t.passar(if longo { 15 } else { 5 } * MINUTO);
            assert_eq!(t.fase(), "foco");
        }
        assert_eq!(longos, [false, false, true, false, false, true]);
        assert_eq!(t.c.hoje.focos, 6);
    }

    #[test]
    fn trocar_os_tempos_no_meio_mantem_o_que_ja_passou() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(10 * MINUTO);
        t.pedir(Acao::Ajustar(Ajustes { foco: 45, descanso: 15, ..OBRIGAR }));
        assert_eq!(t.resta(), 35 * MINUTO);
        // Menor do que já passou: ainda dá um minuto para salvar, com o aviso.
        t.vistos();
        t.pedir(Acao::Ajustar(Ajustes { foco: 5, ..OBRIGAR }));
        assert_eq!(t.resta(), MINUTO);
        assert!(t.vistos().contains(&Fato::FaltaPouco { pode_adiar: true }));
        t.passar(MINUTO);
        assert_eq!((t.c.coberto(), t.resta()), (true, 5 * MINUTO));
    }

    #[test]
    fn trocar_para_obrigar_no_fim_ainda_avisa_antes() {
        let mut t = Teste::ligado(AVISAR);
        t.passar(25 * MINUTO - 3_000);
        t.pedir(Acao::Ajustar(OBRIGAR));
        assert_eq!((t.c.coberto(), t.resta()), (false, MINUTO));
    }

    #[test]
    fn ajustes_absurdos_voltam_aos_limites() {
        let mut t = Teste::novo(AVISAR);
        t.pedir(Acao::Ajustar(Ajustes { foco: 0, descanso: 9999, longo: 0, cada: 0, ..AVISAR }));
        let a = t.c.ajustes;
        assert_eq!((a.foco, a.descanso, a.longo, a.cada), (5, 30, 5, 2));
    }

    #[test]
    fn suspensao_curta_nao_conta_e_longa_vale_como_descanso() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(10 * MINUTO);
        t.suspender(3 * MINUTO);
        assert_eq!((t.fase(), t.resta(), t.vistos()), ("foco", 15 * MINUTO, vec![]));
        // Suspenso por horas, já passada a hora do descanso: volta com um foco novo.
        t.suspender(600 * MINUTO);
        assert_eq!((t.fase(), t.resta()), ("foco", 25 * MINUTO));
        assert_eq!(t.vistos(), [Fato::DeVolta(Volta::EsteveFora)]);
        assert_eq!(t.c.hoje.focos, 0);
    }

    #[test]
    fn bloquear_a_tela_funciona_como_suspender() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(24 * MINUTO + 30_000);
        t.vistos();
        t.bloquear(2 * MINUTO);
        // Voltou no meio do aviso: ele recomeça, com um minuto inteiro.
        assert_eq!((t.resta(), t.vistos()), (MINUTO, vec![Fato::FaltaPouco { pode_adiar: true }]));
        t.bloquear(5 * MINUTO);
        assert_eq!((t.fase(), t.resta(), t.c.coberto()), ("foco", 25 * MINUTO, false));
    }

    #[test]
    fn suspenso_com_a_tela_bloqueada_so_conta_ao_desbloquear() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(20 * MINUTO);
        t.c.saiu(&t.e);
        t.suspender(200 * MINUTO);
        assert_eq!((t.c.coberto(), t.resta()), (false, 5 * MINUTO));
        t.c.voltou(&t.e);
        assert_eq!((t.fase(), t.resta()), ("foco", 25 * MINUTO));
    }

    #[test]
    fn ausencia_no_descanso_e_descanso() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(25 * MINUTO);
        t.bloquear(2 * MINUTO);
        assert_eq!((t.c.coberto(), t.resta()), (true, 3 * MINUTO));
        t.bloquear(60 * MINUTO);
        // O foco conta de quando voltou, e não de quando o descanso terminaria.
        assert_eq!((t.fase(), t.resta()), ("foco", 25 * MINUTO));
        t.passar(25 * MINUTO);
        t.suspender(60 * MINUTO);
        assert_eq!((t.fase(), t.resta(), t.c.coberto()), ("foco", 25 * MINUTO, false));
    }

    #[test]
    fn pausado_a_ausencia_nao_muda_nada() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(5 * MINUTO);
        t.pedir(Acao::Pausar);
        t.bloquear(60 * MINUTO);
        t.suspender(60 * MINUTO);
        assert_eq!((t.fase(), t.resta()), ("foco", 20 * MINUTO));
        assert!(t.c.retrato(&t.e).pausado);
    }

    #[test]
    fn mudar_a_hora_do_pc_so_mexe_no_resumo() {
        let mut t = Teste::ligado(AVISAR);
        t.passar(25 * MINUTO);
        t.pedir(Acao::Pular);
        t.passar(10 * MINUTO);
        let resta = t.resta();
        *t.e.dia.borrow_mut() = "2019-01-01".into();
        t.passar(MINUTO);
        assert_eq!(t.resta(), resta - MINUTO);
        assert_eq!(t.c.retrato(&t.e).focos_hoje, 0);
        t.passar(19 * MINUTO);
        assert_eq!(t.c.hoje, Dia { dia: "2019-01-01".into(), focos: 1, minutos: 25 });
    }

    #[test]
    fn desligar_no_meio_do_descanso_descobre_a_tela() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(26 * MINUTO);
        assert!(t.c.coberto());
        t.pedir(Acao::Desligar);
        assert_eq!((t.fase(), t.c.coberto(), t.c.dormir()), ("desligado", false, None));
        t.passar(100 * MINUTO);
        assert_eq!(t.fase(), "desligado");
    }

    #[test]
    fn emergencia_volta_ao_foco() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(26 * MINUTO);
        t.c.emergencia(&t.e);
        assert_eq!((t.fase(), t.resta(), t.c.coberto()), ("foco", 25 * MINUTO, false));
        assert_eq!(t.c.fatos(), [Fato::DeVolta(Volta::Emergencia)]);
        // Um aviso atrasado da tela de descanso não recomeça o foco.
        t.passar(MINUTO);
        t.c.emergencia(&t.e);
        assert_eq!(t.resta(), 24 * MINUTO);
    }

    #[test]
    fn tela_cheia_segura_o_descanso_e_depois_avisa() {
        let mut t = Teste::ligado(OBRIGAR);
        t.passar(20 * MINUTO);
        t.e.cheia.set(true);
        t.passar(60 * MINUTO);
        assert_eq!((t.fase(), t.c.coberto(), t.vistos()), ("foco", false, vec![Fato::TelaCheia]));
        t.e.cheia.set(false);
        t.passar(OLHADA);
        assert_eq!(t.vistos(), [Fato::FaltaPouco { pode_adiar: true }]);
        assert!(!t.c.coberto());
        // Voltou à tela cheia dentro do aviso: espera outra vez.
        t.e.cheia.set(true);
        t.passar(3 * MINUTO);
        assert!(!t.c.coberto());
        t.e.cheia.set(false);
        t.passar(OLHADA + MINUTO);
        assert!(t.c.coberto());
        assert_eq!(t.c.hoje.focos, 1);
    }

    #[test]
    fn pular_com_tela_cheia_tambem_espera() {
        let mut t = Teste::ligado(OBRIGAR);
        t.e.cheia.set(true);
        t.pedir(Acao::Pular);
        assert!(!t.c.coberto());
    }

    #[test]
    fn dia_inteiro_em_qualquer_ajuste_dorme_quase_sempre() {
        for (foco, descanso) in [(5, 1), (15, 5), (45, 15), (120, 30)] {
            for jeito in [Jeito::Avisar, Jeito::Obrigar] {
                let mut t = Teste::ligado(Ajustes { foco, descanso, jeito, ..AVISAR });
                t.passar(24 * 60 * MINUTO);
                assert_ne!(t.fase(), "desligado");
            }
        }
    }
}
