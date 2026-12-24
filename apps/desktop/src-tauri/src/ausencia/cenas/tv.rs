//! O Pingo tropeça na tomada, a tela apaga como uma TV antiga e ele acende de volta.

use super::super::papel::{Papel, Ret, suave};
use super::{Cena, Elenco, Lugar};
use crate::mascote::{Anim, Lado};

const PRETO: [u8; 3] = [4, 4, 8];
/// Segundos do tropeço até cada momento.
const FECHA: f64 = 0.5;
const PONTO: f64 = 0.45;
const ESCURO: f64 = 1.6;
const LANTERNA: f64 = 5.2;
const ACENDE: f64 = 17.5;
const ABRE: f64 = 0.7;
const FIM: f64 = 25.0;

pub struct Tv {
    lugar: Lugar,
    escala: f64,
    t: f64,
    /// Até onde o preto já veio, contado do alto e da base.
    fechado: f64,
}

impl Tv {
    pub fn nova(lugar: Lugar) -> Tv {
        Tv { lugar, escala: 1.4 * lugar.e, t: 0.0, fechado: 0.0 }
    }

    fn tomada(&self) -> (f64, f64) {
        (self.lugar.l * 0.42, self.lugar.a - 30.0 * self.escala)
    }

    fn velocidade(&self) -> f64 {
        125.0 * self.escala
    }

    fn desde_o_tropeco(&self) -> f64 {
        self.t - (self.lugar.l + 80.0 * self.escala - self.tomada().0) / self.velocidade()
    }

    /// O meio e o tamanho do facho.
    fn lanterna(&self, t: f64) -> (f64, f64, f64) {
        let Lugar { l, a, e } = self.lugar;
        let d = t - LANTERNA;
        let x = l * (0.5 + 0.36 * (d * 0.62 + 3.6).sin());
        let y = a * (0.42 + 0.26 * (d * 0.95).sin());
        let raio = 170.0 * e * suave(d / 0.6) * suave((ACENDE - 0.8 - t) / 0.6);
        (x, y, raio)
    }
}

impl Cena for Tv {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        self.t += dt;
        let t = self.desde_o_tropeco();
        let Lugar { l, a, .. } = self.lugar;
        let meio = a / 2.0;
        let quer = if t < ACENDE {
            suave(t / FECHA) * meio
        } else {
            (1.0 - suave((t - ACENDE - 0.4) / ABRE)) * meio
        };
        let quer = quer.round();
        let (menor, maior) = (quer.min(self.fechado), quer.max(self.fechado));
        if maior > menor {
            let opaco = if quer > self.fechado { 1.0 } else { 0.0 };
            fundo.encher(0.0, menor, l, maior, PRETO, opaco);
            fundo.encher(0.0, a - maior, l, a - menor, PRETO, opaco);
        }
        self.fechado = quer;
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let (s, t) = (self.escala, self.desde_o_tropeco());
        let Lugar { l, a, e } = self.lugar;
        let tomada = self.tomada();
        let onde = (tomada.0, a - 4.0 * s);
        if t < FECHA {
            // O fio vem da parede até a tomada, que se solta no tropeço.
            let solta = suave(t / 0.3) * 46.0 * s;
            let mut antes = (0.0, a - 12.0 * s);
            for i in 1..=24 {
                let u = i as f64 / 24.0;
                let onda = (u * 9.0).sin() * 9.0 * s * (1.0 - u);
                let p = (u * (tomada.0 - 40.0 * s - solta), a - 12.0 * s - onda);
                papel.risco(antes, p, 7.0 * s, [30, 32, 42], 1.0);
                papel.risco(antes, p, 3.0 * s, [150, 156, 176], 1.0);
                antes = p;
            }
            papel.placa(
                (antes.0 + 8.0 * s, antes.1),
                (12.0 * s, 9.0 * s),
                0.0,
                3.0 * s,
                [235, 235, 240],
                1.0,
            );
        }
        if t < 0.0 {
            let andou = self.t * self.velocidade();
            elenco.andando(papel, Lado::Esq, andou, (l + 80.0 * s - andou, onde.1), s);
        } else if t < FECHA {
            elenco.uma_vez(papel, Anim::Susto, t, onde, s);
        }
        // Uma linha de luz que encolhe até virar um ponto, bem no meio.
        let meio = (l / 2.0, a / 2.0);
        let largura = if t < ACENDE {
            if t > FECHA * 0.8 { 1.0 - suave((t - FECHA) / PONTO) } else { 0.0 }
        } else {
            suave((t - ACENDE) / 0.4) * f64::from(t < ACENDE + 0.45)
        };
        let ponto = 1.0 - suave((t - FECHA - PONTO) / 0.9);
        if largura > 0.0 || (t > FECHA && t < ESCURO) {
            let meia = largura * l * 0.48;
            let forca = if t < ACENDE { ponto } else { 1.0 };
            let (de, ate) = ((meio.0 - meia, meio.1), (meio.0 + meia, meio.1));
            papel.risco(de, ate, 12.0 * e, [90, 130, 190], 0.45 * forca);
            papel.risco(de, ate, 5.0 * e, [225, 238, 255], forca);
        }
        if t > ESCURO && t < ACENDE {
            // Só os olhos dele no escuro, piscando de vez em quando.
            let abre = suave((t - ESCURO) / 0.5);
            let pisca = [3.4, 7.0, 10.6, 14.2].iter().any(|p| (t - p).abs() < 0.09);
            let olha = (t * 0.8).sin() * 4.0 * s;
            for d in [-15.0, 15.0] {
                let (x, y) = (onde.0 + d * s, onde.1 - 118.0 * s);
                let altura = if pisca { 1.5 } else { 11.0 * abre + 0.5 };
                papel.elipse(x, y, 9.0 * s, altura * s, [210, 240, 255], 1.0);
                if !pisca {
                    papel.disco(x + olha, y, 4.0 * s * abre, [20, 24, 40], 1.0);
                }
            }
        }
        if t > LANTERNA && t < ACENDE - 0.8 {
            // Onde a luz bate, a tela de trás aparece.
            let (x, y, raio) = self.lanterna(t);
            let mao = (onde.0 + 26.0 * s, onde.1 - 72.0 * s);
            let (dx, dy) = (x - mao.0, y - mao.1);
            let longe = f64::hypot(dx, dy).max(1.0);
            let (nx, ny) = (-dy / longe * raio, dx / longe * raio);
            papel.poligono(&[mao, (x + nx, y + ny), (x - nx, y - ny)], [255, 240, 190], 0.10);
            let r = Ret {
                x0: (x - raio) as i32,
                y0: (y - raio) as i32,
                x1: (x + raio) as i32,
                y1: (y + raio) as i32,
            };
            papel.apagar(r, |px, py| (1.0 - f64::hypot(px - x, py - y) / raio.max(1.0)) * 4.0);
            papel.brilho(x, y, raio.max(1.0), [255, 240, 190], 0.18);
            let ponta = (mao.0 + dx / longe * 30.0 * s, mao.1 + dy / longe * 30.0 * s);
            papel.risco(mao, ponta, 13.0 * s, [206, 76, 70], 1.0);
            papel.disco(ponta.0, ponta.1, 8.0 * s, [255, 246, 214], 1.0);
        }
        if t > ACENDE + 0.4 {
            elenco.repetindo(papel, Anim::Festa, t - ACENDE - 0.4, onde, s);
        }
    }

    fn acabou(&self) -> bool {
        self.desde_o_tropeco() > FIM
    }
}
