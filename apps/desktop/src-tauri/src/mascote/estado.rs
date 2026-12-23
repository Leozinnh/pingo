//! O comportamento do Pingo: o que ele está fazendo, onde está e o que faz em seguida.
//!
//! Aqui não há nada de Windows. A janela avisa o que aconteceu (`tique`, `clicou`...)
//! e pergunta o que desenhar (`cena`), por isso tudo pode ser testado sem tela.

use serde::{Deserialize, Serialize};

use super::fichas::{Anim, Lado};

/// O que ele faz quando ninguém mexe com ele.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Modo {
    #[default]
    Passear,
    /// Fica onde está, em pé ou sentado.
    Parado,
    /// Vai para o canto direito, perto do relógio, e fica lá.
    Cantinho,
}

/// Onde ele pode ficar, em pixels da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mundo {
    pub esquerda: f64,
    pub direita: f64,
    pub topo: f64,
    /// Linha onde ele pisa: a borda de cima da barra de tarefas.
    pub chao: f64,
    /// Só senta se houver espaço para as pernas abaixo da borda.
    pub pode_sentar: bool,
    /// 1.0 em um monitor a 100%.
    pub escala: f64,
}

/// O que a janela deve desenhar: a âncora do quadro fica em (`x`, `y`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cena {
    pub anim: Anim,
    pub quadro: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Estado {
    Parado { resta: f64 },
    Andando { destino: f64 },
    Sentando,
    Sentado { resta: f64 },
    Levantando,
    Susto,
    Festa { ciclos: u32 },
    Arrastado,
    Caindo { velocidade: f64 },
}

/// Virada do corpo de um ângulo para outro, feita antes de começar a ação seguinte.
#[derive(Clone, Copy, Debug)]
struct Giro {
    de: f64,
    para: f64,
    passou: f64,
    duracao: f64,
}

/// Diferença de ângulo pequena demais para precisar de giro, em radianos.
const GIRO_MINIMO: f64 = 0.15;
const INTERVALO_ENTRE_SUSTOS: f64 = 6.0;
const GRAVIDADE: f64 = 2600.0;
/// Quadros por segundo quando a posição muda na tela.
const FPS_MOVIMENTO: f64 = 60.0;
const CICLOS_FESTA: u32 = 2;
/// Folga entre os pés e a lateral da tela, para o corpo não sair dela.
const MARGEM: f64 = 60.0;
const CAMINHADA_MINIMA: f64 = 120.0;
const CAMINHADA_MAXIMA: f64 = 700.0;
const CHANCE_DE_SENTAR: f64 = 0.35;

pub struct Pingo {
    estado: Estado,
    modo: Modo,
    lado: Lado,
    /// Quadro da animação; a parte quebrada é o tempo já passado dentro dele.
    quadro: f64,
    giro: Option<Giro>,
    /// Para onde o corpo aponta agora, em radianos.
    angulo: f64,
    x: f64,
    y: f64,
    mundo: Mundo,
    /// Segundos que faltam para ele poder se assustar de novo.
    calma: f64,
    acaso: Acaso,
}

impl Pingo {
    /// Começa caindo do alto da tela.
    pub fn novo(mundo: Mundo, modo: Modo, semente: u64) -> Self {
        let mut acaso = Acaso(semente | 1);
        let (min, max) = limites(&mundo);
        let x = acaso.entre(min, max);
        Pingo {
            estado: Estado::Caindo { velocidade: 0.0 },
            modo,
            lado: Lado::Dir,
            quadro: 0.0,
            giro: None,
            angulo: Anim::Arrastado.ficha().giro,
            x,
            y: mundo.topo,
            mundo,
            calma: 0.0,
            acaso,
        }
    }

    pub fn cena(&self) -> Cena {
        if self.giro.is_some() {
            let ficha = Anim::Girar.ficha();
            let fracao = (self.angulo / ficha.giro + 1.0) / 2.0;
            let quadro = (fracao.clamp(0.0, 1.0) * (ficha.quadros - 1) as f64).round() as usize;
            return Cena { anim: Anim::Girar, quadro, x: self.x, y: self.y };
        }
        let anim = self.anim();
        let ultimo = anim.ficha().quadros - 1;
        let quadro = (self.quadro as usize).min(ultimo);
        let quadro = if self.estado == Estado::Levantando { ultimo - quadro } else { quadro };
        Cena { anim, quadro, x: self.x, y: self.y }
    }

    /// Quantas vezes por segundo a ação atual precisa ser redesenhada.
    pub fn fps(&self) -> f64 {
        if self.giro.is_some() {
            return FPS_MOVIMENTO;
        }
        match self.estado {
            // Um pixel por vez é o movimento mais liso possível.
            Estado::Andando { .. } => self.velocidade().clamp(45.0, 90.0),
            Estado::Arrastado | Estado::Caindo { .. } => FPS_MOVIMENTO,
            _ => self.anim().ficha().fps,
        }
    }

    pub fn mundo(&self) -> &Mundo {
        &self.mundo
    }

    pub fn arrastado(&self) -> bool {
        self.estado == Estado::Arrastado
    }

    /// Avança `dt` segundos.
    pub fn tique(&mut self, dt: f64) {
        self.calma = (self.calma - dt).max(0.0);
        if let Some(giro) = &mut self.giro {
            giro.passou += dt;
            let t = (giro.passou / giro.duracao).min(1.0);
            // Começa e termina devagar.
            self.angulo = giro.de + (giro.para - giro.de) * t * t * (3.0 - 2.0 * t);
            if t == 1.0 {
                self.giro = None;
            }
            return;
        }
        if let Estado::Andando { destino } = self.estado {
            self.andar(destino, dt);
            return;
        }
        let ficha = self.anim().ficha();
        let terminou = self.avancar_quadro(ficha.fps * dt, ficha.quadros);

        match self.estado {
            Estado::Parado { resta } if resta <= dt => self.decidir(),
            Estado::Parado { resta } => self.estado = Estado::Parado { resta: resta - dt },
            Estado::Sentando if terminou => {
                let resta = self.acaso.entre(20.0, 60.0);
                self.mudar(Estado::Sentado { resta });
            }
            Estado::Sentado { resta } if resta <= dt => self.mudar(Estado::Levantando),
            Estado::Sentado { resta } => self.estado = Estado::Sentado { resta: resta - dt },
            Estado::Levantando if terminou => self.ficar_parado(),
            Estado::Susto if terminou => {
                self.calma = INTERVALO_ENTRE_SUSTOS;
                self.ficar_parado();
            }
            Estado::Festa { ciclos } if terminou && ciclos <= 1 => self.ficar_parado(),
            Estado::Festa { ciclos } if terminou => {
                self.estado = Estado::Festa { ciclos: ciclos - 1 };
            }
            Estado::Caindo { velocidade } => self.cair(velocidade, dt),
            Estado::Andando { .. }
            | Estado::Sentando
            | Estado::Levantando
            | Estado::Susto
            | Estado::Festa { .. }
            | Estado::Arrastado => {}
        }
    }

    pub fn mouse_entrou(&mut self) {
        let ocupado = matches!(
            self.estado,
            Estado::Susto | Estado::Festa { .. } | Estado::Arrastado | Estado::Caindo { .. }
        );
        if !ocupado && self.calma == 0.0 {
            self.mudar(Estado::Susto);
        }
    }

    pub fn clicou(&mut self) {
        match self.estado {
            Estado::Arrastado | Estado::Caindo { .. } => {}
            // Clicar de novo prolonga a festa, sem recomeçar o pulo no meio.
            Estado::Festa { .. } => self.estado = Estado::Festa { ciclos: CICLOS_FESTA },
            _ => self.mudar(Estado::Festa { ciclos: CICLOS_FESTA }),
        }
    }

    pub fn escolheu_modo(&mut self, modo: Modo) {
        self.modo = modo;
        match self.estado {
            // Obedece logo, em vez de terminar o que estava fazendo.
            Estado::Parado { .. } | Estado::Andando { .. } => self.mudar(Estado::Parado { resta: 0.2 }),
            Estado::Sentado { .. } if modo != Modo::Parado => self.mudar(Estado::Levantando),
            _ => {}
        }
    }

    /// Para de andar, para não fugir de quem está falando com ele.
    pub fn esperou(&mut self) {
        if matches!(self.estado, Estado::Andando { .. }) {
            self.ficar_parado();
        }
    }

    /// O mouse está segurando o Pingo neste ponto da tela.
    pub fn arrastou(&mut self, x: f64, y: f64) {
        if self.estado != Estado::Arrastado {
            self.mudar(Estado::Arrastado);
        }
        (self.x, self.y) = (x, y);
    }

    /// Foi solto no monitor descrito por `mundo`.
    pub fn soltou(&mut self, mundo: Mundo) {
        if self.estado == Estado::Arrastado {
            self.mundo = mundo;
            self.estado = Estado::Caindo { velocidade: 0.0 };
            self.prender_na_tela();
        }
    }

    /// A resolução, a escala ou a barra de tarefas mudou.
    pub fn mudou_mundo(&mut self, mundo: Mundo) {
        if mundo == self.mundo {
            return;
        }
        self.mundo = mundo;
        match self.estado {
            Estado::Arrastado => {}
            Estado::Caindo { .. } => self.prender_na_tela(),
            _ => {
                self.prender_na_tela();
                self.y = mundo.chao;
                // O destino da caminhada ou o apoio pode não existir mais.
                self.ficar_parado();
            }
        }
    }

    fn anim(&self) -> Anim {
        match self.estado {
            Estado::Parado { .. } => Anim::Parado(self.lado),
            Estado::Andando { .. } => Anim::Andar(self.lado),
            Estado::Sentando | Estado::Levantando => Anim::Sentar(self.lado),
            Estado::Sentado { .. } => Anim::Sentado(self.lado),
            Estado::Susto => Anim::Susto,
            Estado::Festa { .. } => Anim::Festa,
            Estado::Arrastado | Estado::Caindo { .. } => Anim::Arrastado,
        }
    }

    fn mudar(&mut self, estado: Estado) {
        self.estado = estado;
        self.quadro = 0.0;
        let para = self.anim().ficha().giro;
        let falta = (para - self.angulo).abs();
        // Quando o mouse pega o Pingo ele precisa vir na hora.
        if falta < GIRO_MINIMO || estado == Estado::Arrastado {
            self.angulo = para;
            self.giro = None;
        } else {
            self.giro = Some(Giro { de: self.angulo, para, passou: 0.0, duracao: 0.1 + falta / 6.0 });
        }
    }

    /// Avança a animação e diz se ela chegou ao fim (e recomeçou).
    fn avancar_quadro(&mut self, quanto: f64, quadros: usize) -> bool {
        let quadros = quadros as f64;
        self.quadro += quanto;
        // A folga evita perder um quadro por arredondamento.
        let terminou = self.quadro >= quadros - 1e-6;
        if terminou {
            self.quadro = (self.quadro - quadros).max(0.0) % quadros;
        }
        terminou
    }

    fn ficar_parado(&mut self) {
        let resta = self.acaso.entre(4.0, 10.0);
        self.mudar(Estado::Parado { resta });
    }

    fn decidir(&mut self) {
        let (min, max) = limites(&self.mundo);
        let destino = match self.modo {
            Modo::Cantinho if max - self.x >= 1.0 => Some(max),
            Modo::Cantinho | Modo::Parado => None,
            Modo::Passear => Some(self.sortear_destino(min, max)),
        };
        if self.modo == Modo::Cantinho && destino.is_none() {
            // No canto, olha para a tela e não para a parede.
            self.lado = Lado::Esq;
        }
        let chegou = destino.is_none() && self.modo == Modo::Cantinho;
        let quer_sentar = chegou || self.acaso.fracao() < CHANCE_DE_SENTAR;
        // A caminho do canto ele não para para sentar.
        let pode_sentar = self.mundo.pode_sentar && (self.modo != Modo::Cantinho || chegou);
        match destino {
            _ if quer_sentar && pode_sentar => self.mudar(Estado::Sentando),
            Some(destino) => {
                self.lado = if destino > self.x { Lado::Dir } else { Lado::Esq };
                self.mudar(Estado::Andando { destino });
            }
            None => self.ficar_parado(),
        }
    }

    fn sortear_destino(&mut self, min: f64, max: f64) -> f64 {
        let minima = CAMINHADA_MINIMA * self.mundo.escala;
        let distancia = self.acaso.entre(CAMINHADA_MINIMA, CAMINHADA_MAXIMA) * self.mundo.escala;
        let para_direita = if self.x - min < minima {
            true
        } else if max - self.x < minima {
            false
        } else {
            self.acaso.fracao() < 0.5
        };
        let destino = if para_direita { self.x + distancia } else { self.x - distancia };
        destino.clamp(min, max)
    }

    /// Pixels por quadro da caminhada.
    fn passada(&self) -> f64 {
        let ficha = Anim::Andar(self.lado).ficha();
        ficha.avanco_por_ciclo.abs() / ficha.quadros as f64 * self.mundo.escala
    }

    /// Pixels por segundo da caminhada.
    fn velocidade(&self) -> f64 {
        self.passada() * Anim::Andar(self.lado).ficha().fps
    }

    fn andar(&mut self, destino: f64, dt: f64) {
        // Só pixels inteiros: passos desiguais (1, 0, 1, 2...) é que parecem travados.
        let passo = (self.velocidade() * dt).round().max(1.0);
        let falta = destino - self.x;
        if falta.abs() <= passo {
            self.x = destino;
            self.ficar_parado();
            return;
        }
        self.x += passo.copysign(falta);
        // As pernas seguem a distância percorrida, para o pé não escorregar.
        let quadros = Anim::Andar(self.lado).ficha().quadros;
        self.avancar_quadro(passo / self.passada(), quadros);
    }

    fn cair(&mut self, velocidade: f64, dt: f64) {
        let velocidade = velocidade + GRAVIDADE * self.mundo.escala * dt;
        self.y += velocidade * dt;
        self.estado = Estado::Caindo { velocidade };
        // Pendurado, a âncora é o topo da cabeça; em pé, são os pés.
        let ficha = Anim::Arrastado.ficha();
        let ate_os_pes = (ficha.altura - ficha.ancora.y) * self.mundo.escala;
        if self.y + ate_os_pes >= self.mundo.chao {
            self.y = self.mundo.chao;
            self.ficar_parado();
        }
    }

    fn prender_na_tela(&mut self) {
        let (min, max) = limites(&self.mundo);
        self.x = self.x.clamp(min, max);
    }
}

fn limites(m: &Mundo) -> (f64, f64) {
    let margem = (MARGEM * m.escala).min((m.direita - m.esquerda) / 2.0);
    (m.esquerda + margem, m.direita - margem)
}

/// Sorteio simples (xorshift). Não serve para segurança, só para variar o passeio.
struct Acaso(u64);

impl Acaso {
    fn fracao(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn entre(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.fracao()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const MUNDO: Mundo =
        Mundo { esquerda: 0.0, direita: 1920.0, topo: 0.0, chao: 1032.0, pode_sentar: true, escala: 1.0 };

    const DT: f64 = 1.0 / 60.0;

    fn no_chao(mundo: Mundo, semente: u64) -> Pingo {
        let mut p = Pingo::novo(mundo, Modo::Passear, semente);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        p
    }

    fn ate(p: &mut Pingo, chegou: impl Fn(&Pingo) -> bool) {
        for _ in 0..200_000 {
            if chegou(p) {
                return;
            }
            p.tique(DT);
        }
        panic!("nunca chegou; parou em {:?}", p.estado);
    }

    #[test]
    fn comeca_caindo_e_pousa_no_chao() {
        let mut p = Pingo::novo(MUNDO, Modo::Passear, 7);
        assert_eq!(p.cena().anim, Anim::Arrastado);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        assert_eq!(p.cena().y, MUNDO.chao);
    }

    #[test]
    fn passeia_por_horas_sem_sair_da_tela() {
        for semente in [1, 2, 3, 99, 12345] {
            let mut p = no_chao(MUNDO, semente);
            let (mut andou, mut sentou) = (false, false);
            for _ in 0..100_000 {
                p.tique(DT);
                let c = p.cena();
                assert!(c.x >= 60.0 && c.x <= 1860.0, "saiu da tela em {}", c.x);
                assert_eq!(c.y, MUNDO.chao);
                assert!(c.quadro < c.anim.ficha().quadros);
                andou |= matches!(c.anim, Anim::Andar(_));
                sentou |= matches!(c.anim, Anim::Sentado(_));
            }
            assert!(andou && sentou);
        }
    }

    #[test]
    fn anda_para_o_lado_que_olha() {
        let mut p = no_chao(MUNDO, 5);
        for _ in 0..20_000 {
            let antes = p.cena();
            p.tique(DT);
            let depois = p.cena();
            if antes.anim == depois.anim {
                match depois.anim {
                    Anim::Andar(Lado::Dir) => assert!(depois.x > antes.x),
                    Anim::Andar(Lado::Esq) => assert!(depois.x < antes.x),
                    _ => assert_eq!(depois.x, antes.x),
                }
            }
        }
    }

    #[test]
    fn anda_em_passos_iguais_e_sem_escorregar() {
        // (escala, atualizações por segundo): monitores de 60, 144 e 165 Hz.
        for (escala, hz) in [(1.0, 60.0), (1.0, 55.0), (1.0, 72.0), (1.25, 82.5), (0.75, 60.0), (1.6, 60.0)] {
            let mut p = no_chao(Mundo { escala, ..MUNDO }, 5);
            ate(&mut p, |p| matches!(p.estado, Estado::Andando { .. }) && p.giro.is_none());
            let passada = p.passada();
            let (mut anterior, mut passos) = (p.cena(), Vec::new());
            p.tique(1.0 / hz);
            while matches!(p.estado, Estado::Andando { .. }) {
                let c = p.cena();
                let quadros = c.anim.ficha().quadros as f64;
                let andou = (c.x - anterior.x).abs();
                let avancou = (c.quadro as f64 - anterior.quadro as f64).rem_euclid(quadros);
                assert!((avancou * passada - andou).abs() <= passada + 1e-6, "pé escorregou");
                passos.push(andou);
                anterior = c;
                p.tique(1.0 / hz);
            }
            assert!(passos.len() > 30);
            assert!(
                passos.iter().all(|a| (a - passos[0]).abs() < 1e-6),
                "passos desiguais na escala {escala}"
            );
            assert!(passos[0] <= 2.0);
        }
    }

    #[test]
    fn corpo_nunca_muda_de_direcao_de_repente() {
        let mut p = no_chao(MUNDO, 8);
        ate(&mut p, |p| p.giro.is_none());
        let (mut angulo, mut assustou_de_lado) = (p.angulo, false);
        for i in 0..200_000 {
            if i % 997 == 0 {
                p.mouse_entrou();
                assustou_de_lado |= p.estado == Estado::Susto && p.giro.is_some();
            }
            if i % 4999 == 0 {
                p.clicou();
            }
            p.tique(DT);
            let c = p.cena();
            let mostrado = if c.anim == Anim::Girar { p.angulo } else { c.anim.ficha().giro };
            assert!((mostrado - angulo).abs() < 0.18, "virou de {angulo} para {mostrado}");
            angulo = mostrado;
        }
        assert!(assustou_de_lado);
    }

    #[test]
    fn modo_parado_nunca_anda() {
        let mut p = no_chao(MUNDO, 4);
        p.escolheu_modo(Modo::Parado);
        let (x, mut sentou) = (p.cena().x, false);
        for _ in 0..60_000 {
            p.tique(DT);
            assert_eq!(p.cena().x, x);
            sentou |= matches!(p.cena().anim, Anim::Sentado(_));
        }
        assert!(sentou);
    }

    #[test]
    fn modo_cantinho_vai_para_o_canto_e_volta_se_for_tirado() {
        let mut p = no_chao(MUNDO, 4);
        p.escolheu_modo(Modo::Cantinho);
        ate(&mut p, |p| matches!(p.estado, Estado::Sentado { .. }));
        assert_eq!(p.cena().x, 1860.0);
        assert_eq!(p.lado, Lado::Esq);
        p.arrastou(400.0, 500.0);
        p.soltou(MUNDO);
        ate(&mut p, |p| matches!(p.estado, Estado::Sentado { .. }));
        assert_eq!(p.cena().x, 1860.0);
    }

    #[test]
    fn nao_senta_sem_espaco_para_as_pernas() {
        let mut p = no_chao(Mundo { pode_sentar: false, ..MUNDO }, 3);
        for _ in 0..50_000 {
            p.tique(DT);
            assert!(!matches!(p.cena().anim, Anim::Sentar(_) | Anim::Sentado(_)));
        }
    }

    #[test]
    fn levantar_e_sentar_ao_contrario() {
        let mut p = no_chao(MUNDO, 1);
        ate(&mut p, |p| p.estado == Estado::Levantando);
        let ultimo = Anim::Sentar(Lado::Dir).ficha().quadros - 1;
        assert_eq!(p.cena().quadro, ultimo);
        p.tique(1.0 / 30.0);
        assert_eq!(p.cena().quadro, ultimo - 1);
    }

    #[test]
    fn assusta_uma_vez_e_depois_se_acostuma() {
        let mut p = no_chao(MUNDO, 1);
        p.mouse_entrou();
        assert_eq!(p.cena().anim, Anim::Susto);
        ate(&mut p, |p| p.estado != Estado::Susto);
        p.mouse_entrou();
        assert_ne!(p.cena().anim, Anim::Susto);
        ate(&mut p, |p| p.calma == 0.0);
        p.mouse_entrou();
        assert_eq!(p.cena().anim, Anim::Susto);
    }

    #[test]
    fn clique_interrompe_o_susto_e_a_festa_acaba() {
        let mut p = no_chao(MUNDO, 1);
        p.mouse_entrou();
        p.clicou();
        assert_eq!(p.cena().anim, Anim::Festa);
        p.mouse_entrou();
        assert_eq!(p.cena().anim, Anim::Festa);
        let ficha = Anim::Festa.ficha();
        for _ in 0..ficha.quadros * 2 {
            assert_eq!(p.cena().anim, Anim::Festa);
            p.tique(1.0 / ficha.fps);
        }
        assert!(matches!(p.estado, Estado::Parado { .. }));
    }

    #[test]
    fn arrastado_segue_o_mouse_e_cai_no_monitor_onde_foi_solto() {
        let mut p = no_chao(MUNDO, 1);
        p.arrastou(2500.0, 300.0);
        assert_eq!(p.cena(), Cena { anim: Anim::Arrastado, quadro: 0, x: 2500.0, y: 300.0 });
        p.clicou();
        assert_eq!(p.cena().anim, Anim::Arrastado);
        let outro = Mundo { esquerda: 1920.0, direita: 3840.0, chao: 1400.0, ..MUNDO };
        p.soltou(outro);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        assert_eq!((p.cena().x, p.cena().y), (2500.0, 1400.0));
    }

    #[test]
    fn solto_abaixo_do_chao_volta_para_o_chao() {
        let mut p = no_chao(MUNDO, 1);
        p.arrastou(5.0, 1070.0);
        p.soltou(MUNDO);
        p.tique(DT);
        assert_eq!((p.cena().x, p.cena().y), (60.0, MUNDO.chao));
    }

    #[test]
    fn acompanha_mudanca_de_resolucao() {
        let mut p = no_chao(MUNDO, 1);
        p.x = 1800.0;
        p.mudou_mundo(Mundo { direita: 1280.0, chao: 680.0, ..MUNDO });
        assert_eq!((p.cena().x, p.cena().y), (1220.0, 680.0));
    }
}
