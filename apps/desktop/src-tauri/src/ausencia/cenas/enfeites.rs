//! O Pingo enfeita a tela: luzinhas, bandeirinhas, adesivos e, em dezembro, uma árvore.

use std::f64::consts::{PI, TAU};

use windows::Win32::System::SystemInformation::GetLocalTime;

use super::super::papel::{Cor, Papel, Sorte, coracao, suave};
use super::{Cena, Elenco, Lugar, passou};
use crate::mascote::{Anim, Lado};

const CORES: [Cor; 6] =
    [[255, 92, 92], [255, 198, 64], [96, 214, 120], [92, 170, 255], [226, 116, 246], [255, 146, 66]];
const FIO: Cor = [44, 70, 58];
/// Quanto um adesivo leva para colar.
const COLAR: f64 = 0.45;
/// Voltas de brilho por segundo, bem devagar.
const BRILHO: f64 = 0.35;

struct Adesivo {
    tipo: usize,
    x: f64,
    y: f64,
    raio: f64,
    giro: f64,
    cor: Cor,
    comeca: f64,
}

pub struct Enfeites {
    lugar: Lugar,
    escala: f64,
    t: f64,
    adesivos: Vec<Adesivo>,
    arvore: bool,
}

impl Enfeites {
    pub fn novos(lugar: Lugar, sorte: Sorte) -> Enfeites {
        let dezembro = unsafe { GetLocalTime() }.wMonth == 12;
        Enfeites::no_mes(lugar, sorte, dezembro)
    }

    pub fn no_mes(lugar: Lugar, mut sorte: Sorte, arvore: bool) -> Enfeites {
        let Lugar { l, a, e } = lugar;
        // Uma casa para cada adesivo, para não ficarem um em cima do outro.
        let mut casas: Vec<(usize, usize)> = (0..15).map(|i| (i % 5, i / 5)).collect();
        sorte.embaralhar(&mut casas);
        let adesivos = casas
            .into_iter()
            .take(11)
            .enumerate()
            .map(|(i, (c, r))| Adesivo {
                tipo: i % 6,
                x: l * (0.06 + 0.88 * (c as f64 + sorte.entre(0.25, 0.75)) / 5.0),
                y: a * (0.24 + 0.52 * (r as f64 + sorte.entre(0.25, 0.75)) / 3.0),
                raio: sorte.entre(38.0, 58.0) * e,
                giro: sorte.entre(-0.35, 0.35),
                cor: CORES[(i + i / 6 * 2) % CORES.len()],
                comeca: 3.0 + i as f64 * 1.7,
            })
            .collect();
        Enfeites { lugar, escala: 1.4 * e, t: 0.0, adesivos, arvore }
    }

    /// Segundos de uma ponta à outra da tela.
    fn travessia(&self) -> f64 {
        (self.lugar.l + 160.0 * self.escala) / (150.0 * self.escala)
    }

    /// Altura do fio em `x`: ele cai entre um prego e outro.
    fn fio(&self, x: f64, alto: f64, cai: f64) -> f64 {
        let u = (x / (320.0 * self.lugar.e)).rem_euclid(1.0);
        (alto + cai * 4.0 * u * (1.0 - u)) * self.lugar.e
    }

    fn luzes(&self) -> impl Iterator<Item = (usize, f64, f64)> {
        let passo = 46.0 * self.lugar.e;
        (0..(self.lugar.l / passo) as usize + 1).map(move |i| {
            let x = (i as f64 + 0.5) * passo;
            (i, x, self.fio(x, 14.0, 46.0) + 12.0 * self.lugar.e)
        })
    }
}

fn colar(papel: &mut Papel, a: &Adesivo, raio: f64) {
    let Adesivo { tipo, x, y, giro, cor, .. } = *a;
    const BRANCO: Cor = [255, 255, 255];
    const ESCURO: Cor = [40, 36, 58];
    let (sen, cos) = giro.sin_cos();
    let girar = |u: f64, v: f64| (x + (u * cos - v * sen) * raio, y + (u * sen + v * cos) * raio);
    match tipo {
        0 => {
            papel.estrela(x, y, raio * 1.22, giro, BRANCO, 1.0);
            papel.estrela(x, y, raio, giro, cor, 1.0);
        }
        1 => {
            papel.poligono(&coracao(x, y, raio * 1.18, giro), BRANCO, 1.0);
            papel.poligono(&coracao(x, y, raio, giro), cor, 1.0);
        }
        2 => {
            papel.disco(x, y, raio, BRANCO, 1.0);
            papel.disco(x, y, raio * 0.88, [255, 214, 74], 1.0);
            for u in [-0.3, 0.3] {
                let p = girar(u, -0.2);
                papel.disco(p.0, p.1, raio * 0.11, ESCURO, 1.0);
            }
            let boca: Vec<_> = (0..=8).map(|i| i as f64 / 8.0 * PI).collect();
            let boca: Vec<_> = boca.iter().map(|t| girar(t.cos() * 0.48, 0.14 + t.sin() * 0.36)).collect();
            boca.windows(2).for_each(|p| papel.risco(p[0], p[1], raio * 0.11, ESCURO, 1.0));
        }
        3 => {
            let petala = |i: usize| (i as f64 / 6.0 * TAU).sin_cos();
            for (folga, tinta) in [(0.12, BRANCO), (0.0, cor)] {
                for (s, c) in (0..6).map(petala) {
                    let p = girar(c * 0.58, s * 0.58);
                    papel.disco(p.0, p.1, raio * (0.36 + folga), tinta, 1.0);
                }
            }
            papel.disco(x, y, raio * 0.3, [255, 226, 110], 1.0);
        }
        4 => {
            for (folga, tinta) in [(0.13, BRANCO), (0.0, cor)] {
                let cauda = [(0.45, 0.0), (1.05 + folga, -0.46 - folga), (1.05 + folga, 0.46 + folga)];
                papel.poligono(&cauda.map(|(u, v)| girar(u, v)), tinta, 1.0);
                papel.elipse(x - 0.15 * raio, y, raio * (0.78 + folga), raio * (0.5 + folga), tinta, 1.0);
            }
            let p = girar(-0.52, -0.1);
            papel.disco(p.0, p.1, raio * 0.09, ESCURO, 1.0);
        }
        _ => {
            let raio_da_nuvem = [
                (0.1, -1.0),
                (-0.55, 0.15),
                (-0.08, 0.15),
                (-0.2, 1.0),
                (0.55, -0.2),
                (0.08, -0.2),
                (0.45, -1.0),
            ];
            let pontos = raio_da_nuvem.map(|(u, v)| girar(u, v));
            for i in 0..pontos.len() {
                papel.risco(pontos[i], pontos[(i + 1) % pontos.len()], raio * 0.26, BRANCO, 1.0);
            }
            papel.poligono(&pontos, [255, 206, 58], 1.0);
        }
    }
}

impl Cena for Enfeites {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        let antes = self.t;
        self.t += dt;
        let (e, l) = (self.lugar.e, self.lugar.l);
        let ida = self.travessia();
        let x = |t: f64| (t * 150.0 - 80.0) * self.escala;
        // Na ida, ele pendura as luzes.
        let passo = 8.0 * e;
        for i in 0..(l / passo) as usize + 1 {
            let u = i as f64 * passo;
            if passou(x(antes), x(self.t), u) {
                let (de, ate) = ((u, self.fio(u, 14.0, 46.0)), (u + passo, self.fio(u + passo, 14.0, 46.0)));
                fundo.risco(de, ate, 3.0 * e, FIO, 1.0);
            }
            // Na volta, as bandeirinhas.
            let volta = |t: f64| x(t - ida);
            if passou(volta(antes), volta(self.t), u) {
                let v = l - u;
                let de = (v, self.fio(v, 84.0, 60.0));
                let ate = (v - passo, self.fio(v - passo, 84.0, 60.0));
                fundo.risco(de, ate, 2.5 * e, [246, 240, 226], 1.0);
            }
        }
        for (i, u, y) in self.luzes() {
            if passou(x(antes), x(self.t), u) {
                fundo.placa((u, y - 8.0 * e), (4.0 * e, 4.0 * e), 0.0, e, FIO, 1.0);
                fundo.elipse(u, y + 4.0 * e, 7.5 * e, 10.0 * e, CORES[i % CORES.len()], 1.0);
                fundo.elipse(u - 2.0 * e, y + e, 2.0 * e, 3.5 * e, [255, 255, 255], 0.8);
            }
        }
        let largura = 64.0 * e;
        for i in 0..(l / largura) as usize + 1 {
            let u = (i as f64 + 0.5) * largura;
            if passou(x(antes - ida), x(self.t - ida), l - u) {
                let m = largura * 0.36;
                let (y0, y1) = (self.fio(u - m, 84.0, 60.0), self.fio(u + m, 84.0, 60.0));
                let baixo = (y0 + y1) / 2.0 + 52.0 * e;
                // O corte em V das bandeirinhas de festa junina.
                let bandeira =
                    [(u - m, y0), (u + m, y1), (u + m, baixo), (u, baixo - 18.0 * e), (u - m, baixo)];
                fundo.poligono(&bandeira, CORES[(i * 5 + 1) % CORES.len()], 1.0);
            }
        }
        for adesivo in &self.adesivos {
            if passou(antes, self.t, adesivo.comeca + COLAR) {
                colar(fundo, adesivo, adesivo.raio);
            }
        }
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let Lugar { l, a, e } = self.lugar;
        let (s, ida) = (self.escala, self.travessia());
        for (i, u, y) in self.luzes() {
            if u < (self.t * 150.0 - 80.0) * s {
                let luz = 0.5 + 0.5 * ((self.t * BRILHO + i as f64 * 0.21) * TAU).sin();
                papel.brilho(u, y + 4.0 * e, 30.0 * e, CORES[i % CORES.len()], 0.25 + 0.6 * luz);
            }
        }
        for adesivo in &self.adesivos {
            let t = (self.t - adesivo.comeca) / COLAR;
            if (0.0..1.0).contains(&t) {
                // Passa um pouco do tamanho e volta, como quem aperta com o dedo.
                let u = t - 1.0;
                let salto = 1.0 + 2.7 * u * u * u + 1.7 * u * u;
                colar(papel, adesivo, adesivo.raio * salto.max(0.05));
            }
        }
        let cresce = suave((self.t - 2.0 * ida) / 1.6);
        if self.arvore && cresce > 0.0 {
            arvore(papel, (l * 0.86, a), 1.5 * e * cresce, self.t);
        }
        let chao = a - 4.0 * s;
        if self.t < ida {
            let andou = self.t * 150.0 * s;
            elenco.andando(papel, Lado::Dir, andou, (andou - 80.0 * s, chao), s);
        } else if self.t < 2.0 * ida {
            let andou = (self.t - ida) * 150.0 * s;
            elenco.andando(papel, Lado::Esq, andou, (l + 80.0 * s - andou, chao), s);
        } else {
            // Volta para ver como ficou.
            let andou = ((self.t - 2.0 * ida) * 150.0 * s).min(l * 0.3 + 80.0 * s);
            let onde = (andou - 80.0 * s, chao);
            let parou = self.t - 2.0 * ida - (l * 0.3 + 80.0 * s) / (150.0 * s);
            if parou < 0.0 {
                elenco.andando(papel, Lado::Dir, andou, onde, s);
            } else {
                elenco.repetindo(papel, Anim::Festa, parou, onde, s);
            }
        }
    }

    fn acabou(&self) -> bool {
        self.t > 2.0 * self.travessia() + 16.0
    }
}

fn arvore(papel: &mut Papel, (x, chao): (f64, f64), s: f64, t: f64) {
    papel.placa((x, chao - 18.0 * s), (13.0 * s, 20.0 * s), 0.0, 2.0 * s, [112, 72, 44], 1.0);
    for (i, (meia, base, alto)) in
        [(92.0, 34.0, 112.0), (74.0, 92.0, 164.0), (54.0, 148.0, 212.0)].into_iter().enumerate()
    {
        let verde = [[30, 116, 72], [36, 132, 80], [44, 148, 90]][i];
        let pontos = [(x - meia * s, chao - base * s), (x + meia * s, chao - base * s), (x, chao - alto * s)];
        papel.poligono(&pontos, verde, 1.0);
    }
    for i in 0..15u64 {
        let v = (i as f64 + 0.5) / 15.0;
        let meia = (1.0 - v) * 70.0;
        let (bx, by) =
            (x + ((i as f64 * 0.618).fract() * 2.0 - 1.0) * meia * s, chao - (44.0 + v * 140.0) * s);
        let cor = CORES[i as usize % CORES.len()];
        let luz = 0.5 + 0.5 * ((t * BRILHO + i as f64 * 0.17) * TAU).sin();
        papel.brilho(bx, by, 16.0 * s, cor, 0.3 + 0.5 * luz);
        papel.disco(bx, by, 5.0 * s, cor, 1.0);
    }
    papel.estrela(x, chao - 214.0 * s, 17.0 * s, 0.0, [255, 214, 74], 1.0);
}
