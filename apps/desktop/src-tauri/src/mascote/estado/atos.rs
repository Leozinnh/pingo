//! O que ele encena sem sair do lugar: levar um soco, mexer o bico, programar, sumir em fumaça.
//!
//! Um ato toca a animação até o fim, ou a repete por um tempo. Os que são sentados passam pelo
//! mesmo sentar e levantar do passeio.

use super::{Estado, Lado, Modo, Pausa, Pingo, altura_sem_tontura, limites};
use crate::mascote::fichas::Anim;

/// O que ele faz da vida, no lugar de só passear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Papel {
    #[default]
    Nenhum,
    /// Sentado no canto da tela com a roupa de hacker, até mandarem parar.
    Hacker,
    /// Programa um pouco, reclama de um erro, toma um café, estica as pernas...
    Programador,
}

/// Altura do clique, em pixels a partir dos pés dele em pé, onde começa cada parte do corpo.
const BARRIGA: f64 = 26.0;
const ROSTO: f64 = 84.0;
const TOPO: f64 = 138.0;
/// Quantos socos seguidos ele aguenta antes de cair.
const AGUENTA: f64 = 5.0;
/// Quantos socos ele perdoa por segundo.
pub(super) const PERDOA: f64 = 0.7;
/// Chance de, depois de programar um tempo, ele ir passear em vez de fazer um gesto.
const CHANCE_DE_ESTICAR: f64 = 0.25;
/// O que ele faz entre um trecho de código e outro.
const GESTOS: [Anim; 11] = [
    Anim::Bug,
    Anim::CafeMaquina,
    Anim::Ideia,
    Anim::Compilou,
    Anim::Cochilo,
    Anim::Pato,
    Anim::Lupa,
    Anim::Deploy,
    Anim::Incendio,
    Anim::Pizza,
    Anim::Espreguicar,
];
/// O que ele inventa sozinho quando não há nada para fazer. Os de lado (Varrer, Bolhas) guardam
/// aqui um lado qualquer; na hora de brincar ele vira para o lado em que estiver (ver `virar`).
const PASSATEMPOS: [Anim; 20] = [
    Anim::Acenar,
    Anim::Espreguicar,
    Anim::Dancar,
    Anim::Malabarismo,
    Anim::Selfie,
    Anim::Guitarra,
    Anim::Espirro,
    Anim::Chiclete,
    Anim::Pizza,
    Anim::Cochilo,
    Anim::Magica,
    Anim::Varrer(Lado::Dir),
    Anim::Ideia,
    Anim::Pato,
    Anim::Festa,
    Anim::Lupa,
    Anim::CafeMaquina,
    Anim::Bolhas(Lado::Dir),
    Anim::Deploy,
    Anim::Aviaozinho,
];

/// Quantos segundos ele cochila quando o sono vem no meio da ociosidade.
const SONECA: (f64, f64) = (6.0, 12.0);
/// Graças que ele faz empoleirado numa janela, sem descer dela. As de lado (Pesca) viram para
/// o lado em que ele está.
const NO_POLEIRO: [Anim; 7] = [
    Anim::Cochilo,
    Anim::Lupa,
    Anim::Chute,
    Anim::Pesca(Lado::Dir),
    Anim::Guitarra,
    Anim::Dancar,
    Anim::Espreguicar,
];
/// Chance de se distrair com um deles a cada vez que decide o que fazer...
const CHANCE_DE_PASSATEMPO: f64 = 0.16;
/// ...e com "Brincar comigo" ligado.
const CHANCE_DE_TRAVESSO: f64 = 0.34;

/// Atos com ele no chão, com as pernas dobradas.
fn sentado_em(anim: Anim) -> bool {
    matches!(anim, Anim::Digitar(_) | Anim::Hacker(_) | Anim::HackerOlha | Anim::Cochilo)
}

fn do_programador(anim: Anim) -> bool {
    matches!(anim, Anim::Digitar(_) | Anim::CafeBeber) || GESTOS.contains(&anim)
}

/// Um passatempo virado para o lado em que ele está. Os sem lado passam intactos.
fn virar(anim: Anim, lado: Lado) -> Anim {
    match anim {
        Anim::Varrer(_) => Anim::Varrer(lado),
        Anim::Bolhas(_) => Anim::Bolhas(lado),
        Anim::Pesca(_) => Anim::Pesca(lado),
        outro => outro,
    }
}

impl Pingo {
    /// Troca o que ele faz da vida. Vale assim que ele terminar o que não dá para interromper.
    pub fn papel(&mut self, papel: Papel) {
        let antes = std::mem::replace(&mut self.papel, papel);
        if antes == papel {
            return;
        }
        let atuando = matches!(self.estado, Estado::Ato { .. } | Estado::Puf { .. });
        let calmo = matches!(
            self.estado,
            Estado::Parado { .. } | Estado::Andando { .. } | Estado::Sentado { .. } | Estado::Susto
        );
        self.esticar = 0.0;
        if papel == Papel::Hacker && (atuando || calmo) {
            // Some em uma nuvem de fumaça e aparece no canto, já de capuz.
            let canto = (limites(&self.mundo).1, self.mundo.chao);
            self.lado = Lado::Esq;
            self.sumir_em_fumaca(Some(canto));
        } else if antes == Papel::Hacker && atuando {
            self.sumir_em_fumaca(None);
        } else if atuando && matches!(self.estado, Estado::Ato { anim, .. } if do_programador(anim)) {
            self.acabou_o_ato();
        }
    }

    pub fn qual_papel(&self) -> Papel {
        self.papel
    }

    /// Mexe o bico por pelo menos estes segundos, se estiver parado ou sentado.
    pub fn falar(&mut self, segundos: f64) {
        self.falando = self.falando.max(segundos);
    }

    pub fn calar(&mut self) {
        self.falando = 0.0;
    }

    /// O ato que começou desde a última pergunta.
    pub fn novo_ato(&mut self) -> Option<Anim> {
        self.novo_ato.take()
    }

    /// Está encenando alguma coisa, ou sentando e levantando para isso.
    pub fn atuando(&self) -> bool {
        matches!(self.estado, Estado::Ato { .. } | Estado::Puf { .. }) || self.depois.is_some()
    }

    /// Está encenando o papel de programador, que pode parar a qualquer momento.
    pub(super) fn programando(&self) -> bool {
        matches!(self.estado, Estado::Ato { anim, .. } if do_programador(anim))
    }

    /// Larga o computador para falar com a pessoa. Volta quando fechar o bico.
    pub(super) fn largar_o_computador(&mut self) {
        let Estado::Ato { anim, .. } = self.estado else { return };
        if sentado_em(anim) && self.pode_sentar() {
            self.mudar(Estado::Levantando);
        } else {
            self.ficar_parado();
        }
    }

    /// Toca a animação uma vez, ou a repete por este tempo. Não, se ele estiver no ar, caído
    /// ou nas mãos da pessoa.
    pub fn atuar(&mut self, anim: Anim, segundos: f64) -> bool {
        if self.estado == Estado::Arrastado || self.caiu() || self.pendurado() {
            return false;
        }
        let estava = match self.estado {
            Estado::Sentado { .. } => true,
            Estado::Ato { anim, .. } => sentado_em(anim),
            _ => false,
        };
        let vai = sentado_em(anim);
        let ato = (anim, segundos);
        if estava == vai || !self.pode_sentar() {
            self.comecar_ato(ato);
        } else {
            self.mudar(if vai { Estado::Sentando } else { Estado::Levantando });
            self.depois = Some(ato);
        }
        true
    }

    /// Desiste deste ato no meio, se for o que ele está encenando.
    pub fn largar_o_ato(&mut self, qual: Anim) {
        if matches!(self.estado, Estado::Ato { anim, .. } if anim == qual) {
            self.acabou_o_ato();
        }
    }

    pub(super) fn comecar_ato(&mut self, (anim, resta): (Anim, f64)) {
        self.mudar(Estado::Ato { anim, resta });
        self.novo_ato = Some(anim);
    }

    /// Some em uma nuvem de fumaça e reaparece neste ponto, ou onde estava. No alto da tela,
    /// aparece e cai.
    pub fn sumir_em_fumaca(&mut self, para: Option<(f64, f64)>) -> bool {
        if self.estado == Estado::Arrastado || self.caiu() {
            return false;
        }
        self.mudar(Estado::Puf { volta: false, para });
        true
    }

    pub(super) fn acabou_a_fumaca(&mut self, volta: bool, para: Option<(f64, f64)>) {
        if !volta {
            if let Some((x, y)) = para {
                self.mundo = self.tela_perto(x, y);
                (self.y, self.apoio) = (y.min(self.mundo.chao), None);
                self.x = x;
                self.prender_na_tela();
            }
            self.mudar(Estado::Puf { volta: true, para: None });
        } else if self.apoio.is_none() && self.y < self.mundo.chao {
            // Foi ele que quis, e por isso não fica tonto.
            let de = self.y.max(altura_sem_tontura(&self.mundo));
            self.mudar(Estado::Caindo { velocidade: 0.0, de });
        } else {
            self.olhar_para_dentro();
            if !self.seguir_o_papel(None) {
                self.ficar_parado();
            }
        }
    }

    pub(super) fn acabou_o_ato(&mut self) {
        let Estado::Ato { anim, .. } = self.estado else { return };
        if self.seguir_o_papel(Some(anim)) {
            return;
        }
        self.largar_o_computador();
    }

    fn pode_sentar(&self) -> bool {
        self.mundo.pode_sentar || self.apoio.is_some()
    }

    /// Começa o próximo ato do papel dele. `antes` é o que acabou agora.
    pub(super) fn seguir_o_papel(&mut self, antes: Option<Anim>) -> bool {
        let (anim, segundos) = match self.papel {
            Papel::Hacker => match antes {
                Some(Anim::Hacker(_)) => (Anim::HackerOlha, 0.0),
                _ => (Anim::Hacker(self.lado), self.acaso.entre(4.0, 9.0)),
            },
            Papel::Programador if self.pausa == Pausa::Nenhuma && !self.quer_andar() => match antes {
                Some(Anim::CafeMaquina) => (Anim::CafeBeber, 0.0),
                Some(Anim::Digitar(_)) => {
                    if self.modo == Modo::Passear && self.acaso.fracao() < CHANCE_DE_ESTICAR {
                        self.esticar = self.acaso.entre(20.0, 40.0);
                        return false;
                    }
                    self.sortear_gesto()
                }
                _ => (Anim::Digitar(self.lado), self.acaso.entre(14.0, 32.0)),
            },
            _ => return false,
        };
        self.atuar(anim, segundos)
    }

    /// Está esticando as pernas, ou fora do lugar em que a pessoa mandou ele ficar.
    fn quer_andar(&self) -> bool {
        let lugar = match self.modo {
            Modo::Passear => None,
            Modo::Cantinho => Some(limites(&self.mundo).1),
            Modo::Parado => self.casa,
        };
        self.esticar > 0.0 || lugar.is_some_and(|x| self.apoio.is_some() || (x - self.x).abs() >= 1.0)
    }

    /// De vez em quando, faz uma graça no lugar em que está.
    pub(super) fn quis_se_distrair(&mut self) -> bool {
        let chance = if self.travesso { CHANCE_DE_TRAVESSO } else { CHANCE_DE_PASSATEMPO };
        if self.papel != Papel::Nenhum || self.quer_andar() || self.acaso.fracao() >= chance {
            return false;
        }
        let anim = virar(self.sortear(&PASSATEMPOS), self.lado);
        let tempo = if anim == Anim::Cochilo { self.acaso.entre(SONECA.0, SONECA.1) } else { 0.0 };
        self.atuar(anim, tempo)
    }

    /// Empoleirado na janela, faz uma graça ali mesmo em vez de só sentar parado. Diz se conseguiu.
    /// Os gestos mantêm o apoio, então ele continua em cima da janela até ela fechar ou ele descer.
    pub(super) fn gesto_no_poleiro(&mut self) -> bool {
        let anim = virar(self.sortear(&NO_POLEIRO), self.lado);
        let tempo = if anim == Anim::Cochilo { self.acaso.entre(SONECA.0, SONECA.1) } else { 0.0 };
        self.atuar(anim, tempo)
    }

    /// Tira um da lista, e só repete depois de passar por todos.
    fn sortear(&mut self, lista: &[Anim]) -> Anim {
        let novos = |feitos: &[Anim]| -> Vec<Anim> {
            lista.iter().copied().filter(|anim| !feitos.contains(anim)).collect()
        };
        let mut restam = novos(&self.feitos);
        if restam.is_empty() {
            // O último não vem duas vezes seguidas.
            let ultimo = self.feitos.pop();
            self.feitos.retain(|anim| !lista.contains(anim));
            self.feitos.extend(ultimo);
            restam = novos(&self.feitos);
        }
        let anim = restam[(self.acaso.fracao() * restam.len() as f64) as usize];
        self.feitos.push(anim);
        anim
    }

    fn sortear_gesto(&mut self) -> (Anim, f64) {
        let gesto = self.sortear(&GESTOS);
        (gesto, if gesto == Anim::Cochilo { self.acaso.entre(8.0, 14.0) } else { 0.0 })
    }

    /// Clicaram nele neste ponto da tela. Ele reage conforme o lugar em que pegou, e cai se
    /// apanhar demais.
    pub fn levou_soco(&mut self, x: f64, y: f64) -> Option<Anim> {
        if self.estado == Estado::Arrastado || self.caiu() || matches!(self.estado, Estado::Puf { .. }) {
            return None;
        }
        if self.pendurado() {
            self.largar();
            return None;
        }
        let escala = self.mundo.escala;
        let altura = (self.y - y) / escala + self.abaixado() * super::ALTURA_SENTADO;
        let anim = if altura > TOPO {
            Anim::SocoTopo
        } else if altura > ROSTO {
            Anim::SocoRosto(if x < self.x { Lado::Esq } else { Lado::Dir })
        } else if altura > BARRIGA {
            Anim::SocoBarriga
        } else {
            Anim::SocoPe
        };
        self.golpes += 1.0;
        if self.golpes > AGUENTA {
            self.golpes = 0.0;
            self.mudar(Estado::Tombo { voltas: 1 });
            return Some(Anim::Tombo);
        }
        // De novo no mesmo lugar, a pancada recomeça do início.
        self.comecar_ato((anim, 0.0));
        Some(anim)
    }

    /// O quanto a cabeça está mais baixa do que com ele em pé, de 0 a 1.
    pub(super) fn abaixado(&self) -> f64 {
        match self.estado {
            Estado::Sentado { .. } | Estado::Tombo { .. } | Estado::Tonto { .. } => 1.0,
            Estado::Ato { anim, .. } if sentado_em(anim) => 1.0,
            Estado::Sentando | Estado::Levantando => {
                let quadros = self.anim().ficha().quadros as f64;
                let fracao = (self.quadro / quadros).min(1.0);
                if self.estado == Estado::Sentando { fracao } else { 1.0 - fracao }
            }
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::super::testes::{MUNDO, ate, no_chao};
    use super::super::{Borda, Mundo};
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn programando(p: &Pingo) -> bool {
        matches!(p.estado, Estado::Ato { anim: Anim::Digitar(_), .. })
    }

    #[test]
    fn o_soco_depende_de_onde_pega() {
        let casos = [
            (0.0, 160.0, Anim::SocoTopo),
            (-20.0, 110.0, Anim::SocoRosto(Lado::Esq)),
            (20.0, 110.0, Anim::SocoRosto(Lado::Dir)),
            (0.0, 60.0, Anim::SocoBarriga),
            (10.0, 5.0, Anim::SocoPe),
        ];
        for escala in [0.5, 1.0, 1.6] {
            for (dx, altura, anim) in casos {
                let mut p = no_chao(Mundo { escala, ..MUNDO }, 3);
                let x = p.x;
                assert_eq!(p.levou_soco(x + dx * escala, p.y - altura * escala), Some(anim));
                // Reage no mesmo instante, sem girar o corpo antes.
                assert_eq!((p.cena().anim, p.cena().quadro), (anim, 0));
                ate(&mut p, |p| p.livre());
                assert_eq!((p.x, p.y), (x, MUNDO.chao));
            }
        }
    }

    #[test]
    fn apanhando_demais_ele_cai_mas_devagar_ele_perdoa() {
        let mut p = no_chao(MUNDO, 3);
        let mut socos = 0;
        while p.levou_soco(p.x, p.y - 60.0) != Some(Anim::Tombo) {
            socos += 1;
            assert!(socos < 10);
            for _ in 0..12 {
                p.tique(DT);
            }
        }
        assert!(socos >= 5, "caiu com {socos}");
        assert_eq!(p.levou_soco(p.x, p.y - 60.0), None, "caído, ele não apanha");
        ate(&mut p, |p| p.livre());
        for _ in 0..30 {
            assert_eq!(p.levou_soco(p.x, p.y - 60.0), Some(Anim::SocoBarriga));
            for _ in 0..100 {
                p.tique(DT);
            }
        }
    }

    #[test]
    fn mexe_o_bico_parado_e_sentado_e_para_na_hora() {
        let mut p = no_chao(MUNDO, 3);
        p.ficar_quieto(5.0);
        p.falar(2.0);
        assert_eq!(p.cena().anim, Anim::Falar(p.lado));
        for _ in 0..(2.1 / DT) as usize {
            p.tique(DT);
        }
        assert_eq!(p.cena().anim, Anim::Parado(p.lado));
        ate(&mut p, |p| p.sentado());
        p.falar(1.0);
        assert_eq!(p.cena().anim, Anim::FalarSentado(p.lado));
        p.calar();
        assert_eq!(p.cena().anim, Anim::Sentado(p.lado));
    }

    #[test]
    fn some_em_fumaca_e_aparece_do_outro_lado() {
        let mut p = no_chao(MUNDO, 3);
        assert!(p.sumir_em_fumaca(Some((1500.0, MUNDO.chao))));
        assert_eq!(p.cena().quadro, 0);
        let ultimo = Anim::Puf.ficha().quadros - 1;
        let mut anterior = (p.x, 0);
        while matches!(p.estado, Estado::Puf { .. }) {
            p.tique(1.0 / Anim::Puf.ficha().fps);
            let c = p.cena();
            if c.x != anterior.0 {
                assert!(anterior.1 >= ultimo - 1 && c.quadro == ultimo, "mudou de lugar à vista");
            }
            anterior = (c.x, c.quadro);
        }
        assert_eq!((p.x, p.y), (1500.0, MUNDO.chao));
        // No alto da tela ele aparece e cai, sem ficar tonto.
        assert!(p.sumir_em_fumaca(Some((400.0, 250.0))));
        ate(&mut p, |p| {
            assert!(!matches!(p.estado, Estado::Tonto { .. }));
            p.livre()
        });
        assert_eq!((p.x, p.y), (400.0, MUNDO.chao));
    }

    #[test]
    fn hacker_vai_para_o_canto_e_fica_ate_mandarem_parar() {
        let mut p = no_chao(MUNDO, 3);
        p.papel(Papel::Hacker);
        ate(&mut p, |p| matches!(p.estado, Estado::Ato { anim: Anim::Hacker(Lado::Esq), .. }));
        let mut olhou = false;
        for _ in 0..60 * 60 {
            p.tique(DT);
            assert_eq!((p.x, p.y), (1860.0, MUNDO.chao));
            olhou |= p.cena().anim == Anim::HackerOlha;
        }
        assert!(olhou);
        p.papel(Papel::Nenhum);
        ate(&mut p, |p| p.livre());
        for _ in 0..60 * 120 {
            p.tique(DT);
            assert!(!matches!(p.cena().anim, Anim::Hacker(_) | Anim::HackerOlha));
        }
    }

    #[test]
    fn programador_faz_de_tudo_e_ainda_passeia() {
        for pode_sentar in [true, false] {
            let mut p = no_chao(Mundo { pode_sentar, ..MUNDO }, 3);
            p.papel(Papel::Programador);
            let (mut vistos, mut andou, mut anterior) = (Vec::new(), false, p.cena().anim);
            for _ in 0..60 * 60 * 40 {
                p.tique(DT);
                let anim = p.cena().anim;
                andou |= matches!(anim, Anim::Andar(_));
                if anim == Anim::CafeBeber && anterior != anim {
                    assert_ne!(anterior, Anim::CafeBeber);
                }
                if let Some(novo) = p.novo_ato()
                    && !vistos.contains(&novo)
                {
                    vistos.push(novo);
                }
                anterior = anim;
                assert!((60.0..=1860.0).contains(&p.x) && p.y == MUNDO.chao);
            }
            assert!(andou);
            assert!(GESTOS.iter().chain([&Anim::CafeBeber]).all(|g| vistos.contains(g)), "{vistos:?}");
        }
    }

    #[test]
    fn se_distrai_sozinho_no_lugar_que_a_pessoa_escolheu() {
        for modo in [Modo::Passear, Modo::Cantinho, Modo::Parado] {
            let mut vezes = [0, 0];
            for travesso in [false, true] {
                let mut p = no_chao(MUNDO, 3);
                p.escolheu_modo(modo);
                p.travesso(travesso);
                let (mut vistos, mut anterior) = (Vec::new(), None);
                // Varrer e Bolhas vêm virados para o lado dele, então comparamos sempre no mesmo lado.
                let mesmo = |a| virar(a, Lado::Dir);
                for _ in 0..60 * 60 * 120 {
                    p.tique(DT);
                    let Some(novo) = p.novo_ato() else { continue };
                    assert!(PASSATEMPOS.iter().any(|a| mesmo(*a) == mesmo(novo)));
                    assert_ne!(anterior, Some(novo), "o mesmo duas vezes seguidas");
                    anterior = Some(novo);
                    vistos.push(novo);
                    if modo == Modo::Cantinho {
                        assert_eq!(p.x, 1860.0);
                    }
                }
                assert!(
                    PASSATEMPOS.iter().all(|a| vistos.iter().any(|v| mesmo(*v) == mesmo(*a))),
                    "{modo:?}: {vistos:?}"
                );
                vezes[travesso as usize] = vistos.len();
            }
            assert!(vezes[1] > vezes[0], "{modo:?}: {vezes:?}");
        }
    }

    #[test]
    fn programador_descansa_no_pomodoro_e_para_quando_fecham_o_editor() {
        let mut p = no_chao(MUNDO, 3);
        p.papel(Papel::Programador);
        ate(&mut p, programando);
        p.pausar(Pausa::Descanso);
        ate(&mut p, |p| p.sentado());
        for _ in 0..60 * 200 {
            p.tique(DT);
            assert!(!programando(&p));
        }
        p.pausar(Pausa::Nenhuma);
        ate(&mut p, programando);
        p.papel(Papel::Nenhum);
        ate(&mut p, |p| p.livre());
        for _ in 0..60 * 200 {
            p.tique(DT);
            assert!(!programando(&p));
        }
    }

    #[test]
    fn programa_no_lugar_que_a_pessoa_escolheu() {
        let mut p = no_chao(MUNDO, 3);
        p.escolheu_modo(Modo::Cantinho);
        p.papel(Papel::Programador);
        ate(&mut p, programando);
        assert_eq!(p.x, 1860.0);

        let mut p = no_chao(MUNDO, 3);
        p.escolheu_modo(Modo::Parado);
        let x = p.x;
        p.papel(Papel::Programador);
        for _ in 0..60 * 600 {
            p.tique(DT);
            assert_eq!(p.x, x);
        }
    }

    #[test]
    fn programa_em_cima_da_janela_e_cai_se_ela_fechar() {
        let mut p = no_chao(MUNDO, 3);
        p.viu_janela(Some(Borda::inteira(400.0, 1400.0, 500.0)), DT);
        ate(&mut p, |p| p.na_janela() && p.sentado());
        p.papel(Papel::Programador);
        ate(&mut p, programando);
        assert!(p.na_janela() && p.y == 500.0);
        p.viu_janela(None, DT);
        ate(&mut p, |p| p.livre());
        assert_eq!(p.y, MUNDO.chao);
    }

    #[test]
    fn pode_ser_pego_no_meio_de_qualquer_ato() {
        for anim in Anim::RARAS {
            let mut p = no_chao(MUNDO, 3);
            assert!(p.atuar(anim, 5.0));
            for _ in 0..40 {
                p.tique(DT);
            }
            p.apertou(p.x, p.y - 80.0);
            p.arrastou(700.0, 300.0);
            assert!(p.arrastado() && !p.atuar(anim, 1.0) && !p.sumir_em_fumaca(None));
            p.soltou(700.0, 300.0);
            ate(&mut p, |p| p.livre());
        }
    }
}
