//! O Pingo em cima da janela que a pessoa está usando.
//!
//! Quem olha as janelas é `janelas`, do lado do Windows. Daqui só se conhece a borda de cima.

use super::{ALTURA, Estado, MARGEM, Modo, Pingo, altura_sem_tontura, limites};

/// A borda de cima de uma janela, em pixels da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Borda {
    pub esquerda: f64,
    pub direita: f64,
    pub topo: f64,
    /// Entre onde e onde ela aparece, sem outra janela na frente.
    pub livre: (f64, f64),
}

impl Borda {
    /// Sem nada na frente.
    pub fn inteira(esquerda: f64, direita: f64, topo: f64) -> Borda {
        Borda { esquerda, direita, topo, livre: (esquerda, direita) }
    }
}

/// Chance de, na hora de decidir o que fazer, ir sentar na janela.
const CHANCE_DE_SUBIR: f64 = 0.4;
/// Já em cima dela e de pé, chance de sentar de novo em vez de descer.
const CHANCE_DE_FICAR: f64 = 0.5;
/// Estando para ficar, chance de fazer uma graça em cima da janela em vez de só sentar parado.
const CHANCE_DE_GESTO_NO_POLEIRO: f64 = 0.55;
/// Espaço dos botões de minimizar, maximizar e fechar, que ele não cobre por conta própria.
const BOTOES: f64 = 160.0;
/// Altura mínima acima do chão. Mais baixo que isto, não vale o pulo.
const DEGRAU: f64 = 120.0;
/// Pulando para subir, ele sai deste tanto para o lado, para pegar um embalo mais largo.
const EMBALO: f64 = 110.0;
/// Altura do salto para subir na janela: bem mais alto que um pulo comum, para o arco aparecer.
const ALTURA_DO_SALTO: f64 = 150.0;
/// A janela andando mais que isto (pixels em um piscar de olhos) derruba o Pingo.
const SACUDIDA: f64 = 120.0;
/// Esse piscar de olhos, em segundos.
const MEMORIA: f64 = 0.12;

impl Pingo {
    /// Está em cima da janela, ou no pulo até ela.
    pub fn na_janela(&self) -> bool {
        self.apoio.is_some()
    }

    /// No ar, com o pulo ainda pela metade.
    pub fn pulando(&self) -> bool {
        matches!(self.estado, Estado::Pulando(_))
    }

    /// A caminho de uma janela, para sentar nela.
    pub fn subindo(&self) -> bool {
        self.subida.is_some()
    }

    /// Nas mãos da pessoa ou caindo: a janela que vale é a que estiver embaixo dele.
    pub fn no_ar(&self) -> bool {
        matches!(self.estado, Estado::Arrastado | Estado::Caindo { .. })
    }

    /// A janela em que ele pode sentar. Com ele em cima de uma, é dessa que se fala: a borda anda com ela,
    /// e `None` diz que ela fechou, foi minimizada ou não tem mais lugar para ele.
    ///
    /// `dt` é o tempo desde a última vez, em segundos.
    pub fn viu_janela(&mut self, borda: Option<Borda>, dt: f64) {
        let borda = borda.filter(|b| self.cabe(b));
        let antes = std::mem::replace(&mut self.borda, borda);
        let Some(ponto) = self.apoio else {
            self.sacudida = 0.0;
            return;
        };
        let Some(borda) = self.borda else {
            self.apoio = None;
            if !matches!(self.estado, Estado::Pulando(_)) {
                self.escorregar();
            }
            return;
        };
        self.sacudida =
            self.sacudida * (-dt / MEMORIA).exp() + antes.map_or(0.0, |a| quanto_andou(&a, &borda));
        let (min, max) = lugares(&borda, self.mundo.escala);
        let x = (borda.esquerda + ponto).clamp(min, max);
        if self.sacudida > SACUDIDA && !self.pulando() {
            // Um tranco desses ninguém aguenta.
            self.mudar(Estado::Caindo { velocidade: 0.0, de: self.y });
            self.prender_na_tela();
            (self.derrubado, self.ofendido) = (true, true);
        } else if let Estado::Pulando(pulo) = &mut self.estado {
            pulo.para = (x, borda.topo);
        } else {
            (self.x, self.y) = (x, borda.topo);
            // A janela pode ter sido levada para outro monitor.
            self.mundo = self.tela_perto(x, borda.topo);
        }
    }

    /// Com "Brincar" ligado ele também sobe nas janelas no cantinho e parado, e depois volta.
    pub fn travesso(&mut self, sim: bool) {
        self.travesso = sim;
    }

    /// Foi derrubado da janela há pouco? Só responde sim uma vez.
    pub fn reclamar_do_tombo(&mut self) -> bool {
        std::mem::take(&mut self.ofendido)
    }

    /// Outra janela ficou na frente da dele: pula de volta para o chão.
    pub fn descer(&mut self) {
        if self.apoio.is_some() && !self.caiu() {
            self.pular_para(self.mundo);
        }
    }

    /// Ficou sem apoio. É um susto, e não um tombo dos grandes: por mais alta que fosse a janela,
    /// ele não fica tonto.
    pub(super) fn escorregar(&mut self) {
        self.mudar(Estado::Caindo { velocidade: 0.0, de: self.y.max(altura_sem_tontura(&self.mundo)) });
        self.prender_na_tela();
    }

    pub(super) fn decidir_na_janela(&mut self) {
        let fica = match self.modo {
            Modo::Passear => self.acaso.fracao() < CHANCE_DE_FICAR,
            Modo::Cantinho => false,
            // Se foi a pessoa que o pôs ali, é ali que ele fica.
            Modo::Parado => self.casa.is_none(),
        };
        if !fica {
            return self.descer();
        }
        // Já que vai ficar, na maioria das vezes faz uma graça ali em cima (pescar, dançar,
        // cochilar...) em vez de só sentar parado de novo.
        if self.acaso.fracao() < CHANCE_DE_GESTO_NO_POLEIRO && self.gesto_no_poleiro() {
            return;
        }
        self.mudar(Estado::Sentando);
    }

    /// Às vezes resolve sentar na janela, e então vai andando até perto dela.
    pub(super) fn quis_subir(&mut self) -> bool {
        let escala = self.mundo.escala;
        let Some(borda) = self.borda else { return false };
        let (min, max) = lugares(&borda, escala);
        let (min, max) = (min.max(borda.livre.0 + MARGEM * escala), max.min(borda.livre.1 - MARGEM * escala));
        let (tela_min, tela_max) = limites(&self.mundo);
        // Do meio para a direita, porque à esquerda costumam ficar as abas e os menus.
        let meio = (min + max) / 2.0;
        let (min, max) = (meio.max(tela_min), max.min(borda.direita - BOTOES * escala).min(tela_max));
        if max < min || self.acaso.fracao() >= CHANCE_DE_SUBIR {
            return false;
        }
        let x = self.acaso.entre(min, max).round();
        let embalo = if self.x < x { -EMBALO } else { EMBALO } * escala;
        let destino = (x + embalo).clamp(tela_min, tela_max).round();
        let ponto = x - borda.esquerda;
        if self.modo == Modo::Parado {
            self.casa.get_or_insert(self.x);
        }
        if (destino - self.x).abs() < 1.0 {
            self.subir(ponto);
        } else {
            self.ir_andando(destino);
            self.subida = Some(ponto);
        }
        true
    }

    /// Pula para cima da janela, se ela ainda estiver lá.
    pub(super) fn subir(&mut self, ponto: f64) {
        let Some(borda) = self.borda else { return self.ficar_parado() };
        let (min, max) = lugares(&borda, self.mundo.escala);
        let x = (borda.esquerda + ponto).clamp(min, max);
        self.saltar((x, borda.topo), ALTURA_DO_SALTO);
        self.apoio = Some(x - borda.esquerda);
    }

    /// O que há embaixo dele: a janela, se ele estiver acima dela, ou o chão.
    pub(super) fn embaixo(&self) -> (f64, Option<f64>) {
        if let Some(borda) = self.borda.filter(|_| !self.derrubado) {
            let (min, max) = lugares(&borda, self.mundo.escala);
            if self.y <= borda.topo && (min..=max).contains(&self.x) {
                return (borda.topo, Some(self.x - borda.esquerda));
            }
        }
        (self.mundo.chao, None)
    }

    /// Há lugar para ele, de pé, entre a janela e o alto da tela.
    pub fn cabe(&self, borda: &Borda) -> bool {
        let (min, max) = lugares(borda, 1.0);
        let tela = self.tela_perto((min + max) / 2.0, borda.topo);
        let (min, max) = lugares(borda, tela.escala);
        // Para chegar em uma janela de outro monitor, ele precisa ir até lá antes.
        (self.apoio.is_some() || tela == self.mundo)
            && min <= max
            && borda.topo - ALTURA * tela.escala >= tela.topo
            && borda.topo <= tela.chao - DEGRAU * tela.escala
    }
}

/// Quantos pixels a janela saiu do lugar. Mudar só a largura dela não conta.
fn quanto_andou(antes: &Borda, agora: &Borda) -> f64 {
    let (e, d) = (agora.esquerda - antes.esquerda, agora.direita - antes.direita);
    f64::hypot(if e.abs() < d.abs() { e } else { d }, agora.topo - antes.topo)
}

/// Entre onde e onde ele pode sentar sem sobrar para fora da janela.
fn lugares(borda: &Borda, escala: f64) -> (f64, f64) {
    (borda.esquerda + MARGEM * escala, borda.direita - MARGEM * escala)
}

#[cfg(test)]
mod testes {
    use super::super::testes::{MUNDO, ate, no_chao};
    use super::super::{Mundo, Pausa};
    use super::*;

    const JANELA: Borda = Borda { esquerda: 400.0, direita: 1400.0, topo: 500.0, livre: (400.0, 1400.0) };
    const DT: f64 = 1.0 / 60.0;

    fn sentado_nela(semente: u64) -> Pingo {
        let mut p = no_chao(MUNDO, semente);
        p.viu_janela(Some(JANELA), DT);
        ate(&mut p, |p| p.na_janela() && p.sentado());
        p
    }

    #[test]
    fn sobe_senta_longe_dos_botoes_e_desce() {
        for semente in [1, 2, 3, 99, 12345] {
            let mut p = sentado_nela(semente);
            let c = p.cena();
            assert_eq!(c.y, JANELA.topo);
            assert!(c.x >= 900.0 && c.x <= JANELA.direita - BOTOES, "sentou em {}", c.x);
            ate(&mut p, |p| !p.na_janela() && matches!(p.estado, Estado::Andando { .. }));
            assert_eq!(p.cena().y, MUNDO.chao);
        }
    }

    #[test]
    fn acompanha_a_janela_que_anda() {
        let mut p = sentado_nela(3);
        let antes = p.cena().x;
        let nova = Borda::inteira(300.0, 1300.0, 620.0);
        for i in 1..=30 {
            let t = i as f64 / 30.0;
            p.viu_janela(Some(Borda::inteira(400.0 - 100.0 * t, 1400.0 - 100.0 * t, 500.0 + 120.0 * t)), DT);
        }
        assert_eq!((p.cena().x, p.cena().y), (antes - 100.0, 620.0));
        // Encolhida, ele continua dentro dela.
        p.viu_janela(Some(Borda { direita: 500.0, ..nova }), DT);
        assert_eq!(p.cena().x, 440.0);
        assert!(p.sentado());
    }

    #[test]
    fn cai_sem_ficar_tonto_quando_a_janela_some() {
        // Subiu demais, desceu demais ou fechou.
        let bordas = [None, Some(Borda { topo: 0.0, ..JANELA }), Some(Borda { topo: 1000.0, ..JANELA })];
        for borda in bordas {
            let mut p = sentado_nela(3);
            p.y = 200.0;
            p.viu_janela(borda, DT);
            assert!(matches!(p.estado, Estado::Caindo { .. }) && !p.na_janela());
            for _ in 0..600 {
                p.tique(DT);
                assert!(!matches!(p.estado, Estado::Tonto { .. }));
            }
            assert_eq!(p.cena().y, MUNDO.chao);
        }
    }

    #[test]
    fn janela_que_some_no_meio_do_pulo_nao_deixa_ele_no_ar() {
        let mut p = no_chao(MUNDO, 3);
        p.viu_janela(Some(JANELA), DT);
        ate(&mut p, |p| matches!(p.estado, Estado::Pulando(_)) && p.giro.is_none());
        p.viu_janela(None, DT);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        assert_eq!(p.cena().y, MUNDO.chao);
    }

    #[test]
    fn sacudir_a_janela_derruba_ele_ate_o_chao() {
        for fps in [20.0, 60.0, 165.0] {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 0.7)] {
                let mut p = sentado_nela(3);
                let mut b = JANELA;
                // Vai e volta depressa, como quem chacoalha.
                for i in 0..(0.4 * fps) as usize {
                    let anda = 1600.0 / fps * if i as f64 / fps % 0.2 < 0.1 { 1.0 } else { -1.0 };
                    b = Borda::inteira(b.esquerda + dx * anda, b.direita + dx * anda, b.topo + dy * anda);
                    p.viu_janela(Some(b), 1.0 / fps);
                    p.tique(1.0 / fps);
                }
                assert!(!p.na_janela(), "continuou nela a {fps} FPS");
                ate(&mut p, |p| p.livre());
                assert_eq!(p.cena().y, MUNDO.chao);
                assert!(p.reclamar_do_tombo() && !p.reclamar_do_tombo());
            }
        }
    }

    #[test]
    fn levar_a_janela_com_calma_ou_mudar_o_tamanho_nao_derruba() {
        let mut p = sentado_nela(3);
        let mut b = JANELA;
        for i in 0..240 {
            let anda = if i % 120 < 60 { 10.0 } else { -10.0 };
            b = Borda::inteira(b.esquerda + anda, b.direita + anda, b.topo);
            p.viu_janela(Some(b), DT);
        }
        p.viu_janela(Some(Borda::inteira(b.esquerda, b.direita + 400.0, b.topo)), DT);
        assert!(p.na_janela());
    }

    #[test]
    fn com_brincar_ligado_sobe_em_qualquer_modo_e_volta() {
        for modo in [Modo::Cantinho, Modo::Parado] {
            let mut p = no_chao(MUNDO, 5);
            p.escolheu_modo(modo);
            p.travesso(true);
            for _ in 0..3600 {
                p.tique(DT);
            }
            let lugar = p.x;
            p.viu_janela(Some(JANELA), DT);
            ate(&mut p, |p| p.na_janela() && p.sentado());
            ate(&mut p, |p| !p.na_janela() && p.livre());
            p.travesso(false);
            ate(&mut p, |p| p.x == lugar && p.livre());
            assert_eq!(p.cena().y, MUNDO.chao);
        }
    }

    #[test]
    fn so_senta_na_parte_que_aparece() {
        for semente in 1..20 {
            let mut p = no_chao(MUNDO, semente);
            p.viu_janela(Some(Borda { livre: (400.0, 800.0), ..JANELA }), DT);
            ate(&mut p, |p| p.na_janela() && p.sentado());
            assert!((600.0..=740.0).contains(&p.x), "sentou em {}", p.x);
        }
    }

    #[test]
    fn coberta_por_outra_ele_desce_pulando() {
        let mut p = sentado_nela(3);
        p.descer();
        assert!(matches!(p.estado, Estado::Pulando(_)));
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        assert_eq!(p.cena().y, MUNDO.chao);
    }

    #[test]
    fn solto_em_cima_da_janela_senta_nela_em_qualquer_modo() {
        for modo in [Modo::Passear, Modo::Parado] {
            let mut p = no_chao(MUNDO, 3);
            p.escolheu_modo(modo);
            p.viu_janela(Some(JANELA), DT);
            p.apertou(p.x, p.y);
            p.arrastou(600.0, 470.0);
            p.soltou(600.0, 470.0);
            ate(&mut p, |p| p.sentado());
            assert_eq!((p.cena().x, p.cena().y), (600.0, JANELA.topo));
        }
        // Solto ao lado ou abaixo da borda, vai para o chão.
        for (x, y) in [(200.0, 470.0), (600.0, 700.0)] {
            let mut p = no_chao(MUNDO, 3);
            p.viu_janela(Some(JANELA), DT);
            p.apertou(p.x, p.y);
            p.arrastou(x, y);
            p.soltou(x, y);
            ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
            assert_eq!(p.cena().y, MUNDO.chao);
        }
    }

    #[test]
    fn so_sobe_passeando_e_se_couber() {
        let alta = Borda { topo: 100.0, ..JANELA };
        let estreita = Borda { direita: 480.0, ..JANELA };
        let casos = [
            (Modo::Parado, JANELA),
            (Modo::Cantinho, JANELA),
            (Modo::Passear, alta),
            (Modo::Passear, estreita),
        ];
        for (modo, borda) in casos {
            let mut p = no_chao(MUNDO, 5);
            p.escolheu_modo(modo);
            p.viu_janela(Some(borda), DT);
            for _ in 0..60_000 {
                p.tique(DT);
                assert!(!p.na_janela());
            }
        }
    }

    #[test]
    fn mudar_de_tamanho_ou_ir_para_o_cantinho_nao_o_teleporta() {
        let mut p = sentado_nela(3);
        p.mudaram_telas(vec![Mundo { escala: 0.5, ..MUNDO }]);
        assert_eq!(p.cena().y, JANELA.topo);
        p.escolheu_modo(Modo::Cantinho);
        ate(&mut p, |p| matches!(p.estado, Estado::Pulando(_)));
        ate(&mut p, |p| p.sentado());
        assert_eq!((p.cena().x, p.cena().y), (1890.0, MUNDO.chao));
    }

    #[test]
    fn na_janela_nao_brinca_e_descansa_ali_mesmo() {
        let mut p = sentado_nela(3);
        p.pausar(Pausa::Descanso);
        for _ in 0..20_000 {
            p.tique(DT);
            assert!(p.na_janela() && !p.livre());
        }
    }
}
