//! Neva na tela, e uma fila de Pingos pequenos passeia pela neve.

use std::f64::consts::TAU;

use super::super::papel::{Cor, Papel, Ret, Sorte, espalhar, suave};
use super::{Cena, Elenco, Lugar, sinal};
use crate::mascote::Lado;

const NEVE: Cor = [240, 246, 255];
const SOMBRA: Cor = [150, 178, 218];
/// Segundos até a neve parar de subir.
const JUNTAR: f64 = 26.0;

struct Floco {
    x: f64,
    y: f64,
    raio: f64,
    cai: f64,
    fase: f64,
}

pub struct Neve {
    lugar: Lugar,
    t: f64,
    flocos: Vec<Floco>,
    /// Altura final da neve em cada coluna, e a de agora.
    monte: Vec<f64>,
    altura: Vec<i32>,
}

impl Neve {
    pub fn nova(lugar: Lugar, mut sorte: Sorte) -> Neve {
        let Lugar { l, a, e } = lugar;
        let quantos = (l * a / (e * e) / 13_000.0).clamp(60.0, 260.0) as usize;
        let flocos = (0..quantos)
            .map(|_| Floco {
                x: sorte.fracao() * l,
                y: -sorte.fracao() * a * 1.1,
                raio: sorte.entre(2.0, 5.5) * e,
                cai: sorte.entre(55.0, 120.0) * e,
                fase: sorte.fracao() * TAU,
            })
            .collect();
        let fase = sorte.fracao() * TAU;
        let monte = (0..l as usize)
            .map(|x| {
                let u = x as f64 / (e * 190.0);
                (64.0 + 12.0 * (u + fase).sin() + 7.0 * (u * 2.3 + fase * 2.0).sin()) * e
            })
            .collect();
        Neve { lugar, t: 0.0, flocos, monte, altura: vec![0; l as usize] }
    }

    fn chao(&self, x: f64) -> f64 {
        let i = (x.max(0.0) as usize).min(self.altura.len() - 1);
        self.lugar.a - self.altura[i] as f64
    }
}

impl Cena for Neve {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        self.t += dt;
        let Lugar { l, a, e } = self.lugar;
        for f in &mut self.flocos {
            f.y += f.cai * dt;
            f.x += (self.t * 0.8 + f.fase).sin() * 16.0 * e * dt;
            if f.y > a {
                f.y -= a + 20.0 * e;
                f.x = (f.x + l * 0.37).rem_euclid(l);
            }
        }
        // A neve sobe junto com a que cai, uns pixels de cada vez.
        let quanto = suave(self.t / JUNTAR);
        let maior = (self.monte.iter().fold(0.0, |m: f64, v| m.max(*v)) * quanto) as i32;
        let mut mudou = false;
        for (h, monte) in self.altura.iter_mut().zip(&self.monte) {
            let novo = (monte * quanto) as i32;
            mudou |= novo != *h;
            *h = novo;
        }
        if mudou {
            let altura = &self.altura;
            let r = Ret { x0: 0, y0: a as i32 - maior - 1, x1: l as i32, y1: a as i32 };
            let topo = |x: f64| a - altura[(x as usize).min(altura.len() - 1)] as f64;
            fundo.pintar(r, NEVE, |x, y| f64::from(y > topo(x)));
            // Um pouco de sombra embaixo dá volume.
            fundo.pintar(
                r,
                SOMBRA,
                |x, y| if y > topo(x) { (y - topo(x)) / (110.0 * e) * 0.25 } else { 0.0 },
            );
        }
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let Lugar { l, e, .. } = self.lugar;
        self.boneco(papel);
        // Vão em fila e voltam em fila, o maior na frente.
        let v = 95.0 * e;
        let ida = (l + 460.0 * e) / v;
        for (comeca, lado) in [(6.0, Lado::Dir), (6.0 + ida, Lado::Esq)] {
            for i in 0..6 {
                let s = if i == 0 { 0.8 } else { 0.55 } * e;
                let andou = (self.t - comeca) * v - i as f64 * 66.0 * e;
                if andou > 0.0 && andou < l + 120.0 * e {
                    let x = if lado == Lado::Dir { andou - 60.0 * e } else { l + 60.0 * e - andou };
                    let chao = self.chao(x) + 5.0 * e;
                    elenco.andando(papel, lado, andou + sinal(lado) * i as f64 * 9.0, (x, chao), s);
                }
            }
        }
        for f in &self.flocos {
            papel.disco(f.x, f.y, f.raio + 0.8 * e, SOMBRA, 0.45);
            papel.disco(f.x, f.y, f.raio, [250, 252, 255], 0.95);
        }
    }

    fn acabou(&self) -> bool {
        self.t > 6.0 + 2.0 * (self.lugar.l + 460.0 * self.lugar.e) / (95.0 * self.lugar.e)
    }
}

impl Neve {
    /// O boneco cresce uma bola de cada vez.
    fn boneco(&self, papel: &mut Papel) {
        let e = self.lugar.e * 1.35;
        let x = self.lugar.l * (0.72 + 0.1 * espalhar(self.monte.len() as u64, self.flocos.len() as u64));
        let chao = self.chao(x) + 8.0 * e;
        let bola = |papel: &mut Papel, comeca: f64, y: f64, raio: f64| {
            let r = raio * suave((self.t - comeca) / 1.8) * e;
            if r > 0.5 {
                papel.disco(x, chao - y * e, r + 1.5 * e, SOMBRA, 1.0);
                papel.disco(x - r * 0.04, chao - y * e - r * 0.05, r * 0.96, NEVE, 1.0);
            }
        };
        bola(papel, 9.0, 34.0, 38.0);
        bola(papel, 11.0, 88.0, 29.0);
        bola(papel, 13.0, 130.0, 21.0);
        if self.t > 15.0 {
            let y = |v: f64| chao - v * e;
            let preto = [44, 46, 62];
            for u in [-7.0, 7.0] {
                papel.disco(x + u * e, y(135.0), 2.6 * e, preto, 1.0);
            }
            papel.poligono(&[(x, y(131.0)), (x, y(124.0)), (x - 20.0 * e, y(126.0))], [255, 140, 50], 1.0);
            papel.risco((x - 17.0 * e, y(110.0)), (x + 17.0 * e, y(110.0)), 8.0 * e, [220, 70, 78], 1.0);
            papel.risco((x + 11.0 * e, y(110.0)), (x + 15.0 * e, y(84.0)), 8.0 * e, [220, 70, 78], 1.0);
            for v in [94.0, 82.0] {
                papel.disco(x - 4.0 * e, y(v), 2.6 * e, preto, 1.0);
            }
            for d in [-1.0, 1.0] {
                papel.risco(
                    (x + d * 25.0 * e, y(92.0)),
                    (x + d * 56.0 * e, y(112.0)),
                    4.0 * e,
                    [116, 78, 50],
                    1.0,
                );
            }
            papel.placa((x, y(148.0)), (24.0 * e, 3.0 * e), 0.0, 3.0 * e, preto, 1.0);
            papel.placa((x, y(161.0)), (15.0 * e, 14.0 * e), 0.0, 2.0 * e, preto, 1.0);
        }
    }
}
