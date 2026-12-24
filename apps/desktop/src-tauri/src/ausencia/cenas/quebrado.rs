//! O Pingo encosta no monitor e ele "quebra": trincas, listras, pixels mortos e fumacinha.

use std::f64::consts::TAU;

use super::super::papel::{Papel, Sorte, suave};
use super::{Cena, Elenco, Lugar, passou};
use crate::mascote::{Anim, Lado};

const LISTRAS: [[u8; 3]; 6] =
    [[255, 60, 190], [70, 255, 120], [70, 220, 255], [255, 255, 255], [255, 210, 60], [90, 90, 255]];
/// Depois da batida ele fica olhando o estrago, e então sai de fininho.
const FICA: f64 = 21.0;

struct Listra {
    x: f64,
    largura: f64,
    cor: [u8; 3],
    comeca: f64,
}

/// De onde, até onde e com que grossura.
type Pedaco = ((f64, f64), (f64, f64), f64);

pub struct Quebrado {
    lugar: Lugar,
    escala: f64,
    t: f64,
    para_em: f64,
    batida: (f64, f64),
    /// Pedaços da trinca, do mais perto da batida para o mais longe.
    trinca: Vec<Pedaco>,
    trincou: usize,
    listras: Vec<Listra>,
    mancha: Vec<(f64, f64, f64)>,
    queimados: Vec<(f64, f64, f64)>,
    mortos: Vec<(f64, f64, [u8; 3])>,
}

impl Quebrado {
    pub fn novo(lugar: Lugar, mut sorte: Sorte) -> Quebrado {
        let Lugar { l, a, e } = lugar;
        let escala = 1.4 * e;
        let para_em = l * sorte.entre(0.42, 0.6);
        let batida = (para_em + 58.0 * escala, a - 125.0 * escala);
        let raios: Vec<Vec<(f64, f64)>> = (0..13)
            .map(|i| {
                let mut angulo = (i as f64 + sorte.entre(-0.3, 0.3)) / 13.0 * TAU;
                let mut ponto = batida;
                let mut raio = vec![ponto];
                for _ in 0..sorte.entre(4.0, 9.0) as usize {
                    let passo = sorte.entre(45.0, 105.0) * e;
                    ponto = (ponto.0 + passo * angulo.cos(), ponto.1 + passo * angulo.sin());
                    angulo += sorte.entre(-0.28, 0.28);
                    raio.push(ponto);
                }
                raio
            })
            .collect();
        let mut trinca = Vec::new();
        for (i, raio) in raios.iter().enumerate() {
            for (k, par) in raio.windows(2).enumerate() {
                trinca.push((par[0], par[1], (3.2 - k as f64 * 0.3).max(1.0) * e));
            }
            // Os anéis em volta da batida, com falhas.
            let vizinho = &raios[(i + 1) % raios.len()];
            for k in 1..raio.len().min(vizinho.len()).min(5) {
                if sorte.fracao() < 0.7 {
                    trinca.push((raio[k], vizinho[k], 1.5 * e));
                }
            }
        }
        let longe = |p: &(f64, f64)| f64::hypot(p.0 - batida.0, p.1 - batida.1);
        trinca.sort_by(|x, y| longe(&x.0).total_cmp(&longe(&y.0)));
        let feixe = [sorte.entre(0.08, 0.3) * l, sorte.entre(0.7, 0.92) * l];
        let listras = (0..16)
            .map(|i| Listra {
                x: feixe[i % 2] + sorte.entre(-0.06, 0.06) * l,
                largura: sorte.entre(1.0, 5.0) * e,
                cor: sorte.um_de(&LISTRAS),
                comeca: 1.5 + i as f64 * 0.8,
            })
            .collect();
        let canto = (if sorte.fracao() < 0.5 { 0.0 } else { l }, 0.0);
        let mancha = (0..9)
            .map(|_| {
                let raio = sorte.entre(50.0, 130.0) * e;
                (canto.0 + sorte.entre(-170.0, 170.0) * e, canto.1 + sorte.entre(-40.0, 110.0) * e, raio)
            })
            .collect();
        let queimados = (0..4)
            .map(|_| (sorte.entre(0.15, 0.85) * l, sorte.entre(0.2, 0.6) * a, sorte.entre(45.0, 85.0) * e))
            .collect();
        let mortos =
            (0..90).map(|_| (sorte.fracao() * l, sorte.fracao() * a, sorte.um_de(&LISTRAS))).collect();
        Quebrado {
            lugar,
            escala,
            t: 0.0,
            para_em,
            batida,
            trinca,
            trincou: 0,
            listras,
            mancha,
            queimados,
            mortos,
        }
    }

    fn velocidade(&self) -> f64 {
        115.0 * self.escala
    }

    /// Segundos desde a batida; negativo enquanto ele vem andando.
    fn desde_a_batida(&self) -> f64 {
        self.t - (self.para_em + 80.0 * self.escala) / self.velocidade() - 1.2
    }
}

impl Cena for Quebrado {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        let antes = self.desde_a_batida();
        self.t += dt;
        let agora = self.desde_a_batida();
        if agora < 0.0 {
            return;
        }
        let Lugar { a, e, .. } = self.lugar;
        while let Some(&(de, ate, grossura)) = self.trinca.get(self.trincou) {
            if f64::hypot(de.0 - self.batida.0, de.1 - self.batida.1) > agora * 1500.0 * e {
                break;
            }
            let sombra = |p: (f64, f64)| (p.0 + 1.5 * e, p.1 + 1.5 * e);
            fundo.risco(sombra(de), sombra(ate), grossura + 1.5 * e, [10, 12, 18], 0.75);
            fundo.risco(de, ate, grossura, [232, 240, 250], 0.95);
            self.trincou += 1;
        }
        for listra in &self.listras {
            // Cada uma desce uma vez só e fica.
            let y = |t: f64| ((t - listra.comeca) * 1400.0 * e).clamp(0.0, a).floor();
            if y(agora) > y(antes) {
                let x1 = listra.x + listra.largura.max(1.0);
                fundo.encher(listra.x, y(antes), x1, y(agora), listra.cor, 0.9);
            }
        }
        let cresceu = suave((agora - 2.5) / 9.0);
        if cresceu > suave((antes - 2.5) / 9.0) {
            for &(x, y, raio) in &self.mancha {
                // Cresce a partir do canto, como tinta escorrendo.
                let canto = if x < self.lugar.l / 2.0 { 0.0 } else { self.lugar.l };
                let x = canto + (x - canto) * cresceu;
                fundo.disco(x, y * cresceu, raio * cresceu, [12, 8, 22], 1.0);
            }
        }
        for (i, &(x, y, raio)) in self.queimados.iter().enumerate() {
            let comeca = 3.0 + i as f64 * 2.6;
            if agora > comeca && antes < comeca + 2.0 {
                let r = raio * suave((agora - comeca) / 2.0);
                fundo.brilho(x, y, r.max(1.0), [58, 30, 10], 0.16);
                fundo.brilho(x, y, (r * 0.5).max(1.0), [16, 8, 4], 0.22);
            }
        }
        for (i, &(x, y, cor)) in self.mortos.iter().enumerate() {
            if passou(antes, agora, 0.4 + i as f64 * 0.16) {
                let lado = (2.0 * e).ceil() * if i % 6 == 0 { 3.0 } else { 1.0 };
                let cor = if i % 3 == 0 { [0, 0, 0] } else { cor };
                fundo.encher(x, y, x + lado, y + lado, cor, 1.0);
            }
        }
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let (s, e) = (self.escala, self.lugar.e);
        let agora = self.desde_a_batida();
        for (i, &(x, y, raio)) in self.queimados.iter().enumerate() {
            let t = agora - 3.6 - i as f64 * 2.6;
            for k in 0..5 {
                let idade = t / 3.0 - k as f64 / 5.0;
                if t > 0.0 && idade > 0.0 && t < 13.0 {
                    let f = idade.fract();
                    let x = x + (f * 5.0 + k as f64).sin() * 14.0 * e;
                    let y = y - raio * 0.2 - f * 130.0 * e;
                    papel.brilho(x, y, (14.0 + f * 34.0) * e, [112, 112, 120], (1.0 - f) * 0.75);
                }
            }
        }
        let onde = (self.para_em, self.lugar.a - 4.0 * s);
        if agora < -1.2 {
            let andou = self.t * self.velocidade();
            elenco.andando(papel, Lado::Dir, andou, (andou - 80.0 * s, onde.1), s);
        } else if agora < 0.0 {
            // A última olhada antes do acidente.
            elenco.repetindo(papel, Anim::Parado(Lado::Dir), agora + 1.2, onde, s);
        } else if agora < 2.4 {
            elenco.uma_vez(papel, Anim::Susto, agora, onde, s);
        } else if agora < FICA {
            elenco.repetindo(papel, Anim::Parado(Lado::Dir), agora, onde, s);
        } else {
            let andou = (agora - FICA) * self.velocidade() * 1.3;
            elenco.andando(papel, Lado::Esq, andou, (onde.0 - andou, onde.1), s);
        }
    }

    fn acabou(&self) -> bool {
        let saiu = (self.para_em + 80.0 * self.escala) / (self.velocidade() * 1.3);
        self.desde_a_batida() > FICA + saiu + 2.0
    }
}
