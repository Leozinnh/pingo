//! A tela enche de água, passam uns peixes e depois tudo escoa.

use std::f64::consts::TAU;

use super::super::papel::{Cor, Papel, Sorte, suave};
use super::{Cena, Elenco, Lugar};
use crate::mascote::Anim;

const AGUA: Cor = [24, 104, 196];
const PEIXES: [Cor; 5] = [[255, 140, 60], [255, 214, 80], [250, 100, 140], [130, 230, 160], [190, 150, 255]];
const ENCHER: f64 = 9.0;
const ESCOAR: f64 = 38.0;
const FIM: f64 = 45.0;

struct Peixe {
    x: f64,
    y: f64,
    v: f64,
    raio: f64,
    cor: Cor,
    fase: f64,
}

struct Bolha {
    x: f64,
    y: f64,
    raio: f64,
}

pub struct Aquario {
    lugar: Lugar,
    sorte: Sorte,
    t: f64,
    /// Altura em pixels da superfície, contada do alto.
    nivel: f64,
    peixes: Vec<Peixe>,
    bolhas: Vec<Bolha>,
    algas: Vec<(f64, f64, f64)>,
}

impl Aquario {
    pub fn novo(lugar: Lugar, mut sorte: Sorte) -> Aquario {
        let Lugar { l, a, e } = lugar;
        let peixes = (0..11)
            .map(|i| {
                let para = if i % 2 == 0 { 1.0 } else { -1.0 };
                Peixe {
                    x: l / 2.0 - para * (l / 2.0 + sorte.entre(80.0, 900.0) * e),
                    y: a * sorte.entre(0.2, 0.8),
                    v: para * sorte.entre(80.0, 170.0) * e,
                    raio: sorte.entre(24.0, 50.0) * e,
                    cor: PEIXES[i % PEIXES.len()],
                    fase: sorte.fracao() * TAU,
                }
            })
            .collect();
        let algas = (0..14)
            .map(|_| (sorte.fracao() * l, sorte.entre(90.0, 230.0) * e, sorte.fracao() * TAU))
            .collect();
        Aquario { lugar, sorte, t: 0.0, nivel: a, peixes, bolhas: Vec::new(), algas }
    }

    fn cheio(&self) -> f64 {
        suave(self.t / ENCHER) * (1.0 - suave((self.t - ESCOAR) / (FIM - ESCOAR - 0.5)))
    }
}

impl Cena for Aquario {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        self.t += dt;
        let Lugar { l, a, e } = self.lugar;
        let nivel = (a * (1.0 - 0.94 * self.cheio())).round();
        if nivel < self.nivel {
            fundo.encher(0.0, nivel, l, self.nivel, AGUA, 0.5);
        } else if nivel > self.nivel {
            fundo.encher(0.0, self.nivel, l, nivel, AGUA, 0.0);
        }
        self.nivel = nivel;
        for p in &mut self.peixes {
            // Só nadam com água em volta.
            if self.t > ENCHER * 0.7 {
                p.x += p.v * dt;
            }
            let longe = l / 2.0 + 200.0 * e;
            if (p.x - l / 2.0) * p.v.signum() > longe && self.t < ESCOAR - 12.0 {
                p.x = l / 2.0 - p.v.signum() * longe;
            }
        }
        if self.sorte.fracao() < dt * 7.0 {
            let (x, raio) = (self.sorte.fracao() * l, self.sorte.entre(4.0, 13.0) * e);
            self.bolhas.push(Bolha { x, y: a, raio });
        }
        for b in &mut self.bolhas {
            b.y -= (60.0 + b.raio * 5.0 / e) * e * dt;
            b.x += (b.y * 0.03 / e + b.raio).sin() * 14.0 * e * dt;
        }
        self.bolhas.retain(|b| b.y > nivel + b.raio);
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let Lugar { l, a, e } = self.lugar;
        for &(x, alto, fase) in &self.algas {
            let alto = alto.min(a - self.nivel - 6.0 * e).max(0.0);
            let mut antes = (x, a);
            for i in 1..=8 {
                let u = i as f64 / 8.0;
                let balanco = (self.t * 1.2 + fase + u * 2.4).sin() * 20.0 * u * e;
                let p = (x + balanco, a - alto * u);
                papel.risco(antes, p, (15.0 - 10.0 * u) * e, [36, 160 + (u * 50.0) as u8, 104], 0.95);
                antes = p;
            }
        }
        for p in &self.peixes {
            let y = p.y + (self.t * 1.3 + p.fase).sin() * 14.0 * e;
            if y > self.nivel + p.raio {
                peixe(papel, p, y, (self.t * TAU * 1.4 + p.fase).sin());
            }
        }
        // O Pingo boia na superfície, até a água o deixar no chão.
        let s = 1.3 * e;
        let onde = (l * 0.5 + (self.t * 0.35).sin() * 0.16 * l, self.nivel + (self.t * 1.7).sin() * 5.0 * e);
        let chao = (onde.1 + 150.0 * s).min(a + 20.0 * s);
        elenco.repetindo(papel, Anim::Arrastado, self.t * 0.6, (onde.0, chao), s);
        for b in &self.bolhas {
            papel.disco(b.x, b.y, b.raio, [214, 240, 255], 0.35);
            papel.disco(b.x - b.raio * 0.3, b.y - b.raio * 0.35, b.raio * 0.28, [255, 255, 255], 0.9);
        }
        if self.nivel < a - 2.0 {
            let y = |x: f64| self.nivel + ((x / (90.0 * e)) + self.t * 1.8).sin() * 4.0 * e;
            let passo = 24.0 * e;
            for i in 0..(l / passo) as usize + 1 {
                let x = i as f64 * passo;
                papel.risco((x, y(x)), (x + passo, y(x + passo)), 6.0 * e, [176, 224, 255], 0.9);
            }
        }
    }

    fn acabou(&self) -> bool {
        self.t > FIM
    }
}

fn peixe(papel: &mut Papel, p: &Peixe, y: f64, abana: f64) {
    let (r, d) = (p.raio, p.v.signum());
    let ponto = |u: f64, v: f64| (p.x + d * u * r, y + v * r);
    let escura = p.cor.map(|c| (c as f64 * 0.72) as u8);
    let cauda = 1.55 + abana * 0.14;
    papel.poligono(
        &[ponto(-0.7, 0.0), ponto(-cauda, -0.62), ponto(-1.25, 0.0), ponto(-cauda, 0.62)],
        escura,
        1.0,
    );
    papel.poligono(&[ponto(-0.4, -0.45), ponto(0.1, -0.98), ponto(0.42, -0.42)], escura, 1.0);
    papel.elipse(p.x, y, r, r * 0.62, p.cor, 1.0);
    papel.elipse(p.x + d * r * 0.1, y + r * 0.24, r * 0.6, r * 0.26, [255, 255, 255], 0.3);
    let olho = ponto(0.55, -0.14);
    papel.disco(olho.0, olho.1, r * 0.17, [255, 255, 255], 1.0);
    papel.disco(olho.0 + d * r * 0.05, olho.1, r * 0.09, [24, 24, 40], 1.0);
}
