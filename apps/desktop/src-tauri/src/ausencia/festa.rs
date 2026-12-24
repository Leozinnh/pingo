//! Chuva de confete, cartas e estrelas por cima do monitor principal.

use std::f64::consts::{PI, TAU};

use super::cenas::{Cena, Elenco, Lugar};
use super::papel::{Cor, Papel, Sorte, coracao};

const CORES: [Cor; 7] = [
    [255, 92, 92],
    [255, 198, 64],
    [96, 214, 120],
    [92, 170, 255],
    [226, 116, 246],
    [255, 146, 66],
    [120, 232, 226],
];

enum Tipo {
    Confete,
    Estrela,
    /// Com o naipe, de 0 a 3.
    Carta(usize),
}

struct Papelzinho {
    tipo: Tipo,
    x: f64,
    y: f64,
    cai: f64,
    lado: f64,
    giro: f64,
    gira: f64,
    /// Virando de frente e de costas, em voltas por segundo.
    vira: f64,
    fase: f64,
    cor: Cor,
}

pub struct Festa {
    lugar: Lugar,
    t: f64,
    dura: f64,
    caindo: Vec<Papelzinho>,
}

impl Festa {
    pub fn nova(lugar: Lugar, mut sorte: Sorte, dura: f64) -> Festa {
        let Lugar { l, a, e } = lugar;
        let caindo = (0..170)
            .map(|i| {
                let tipo = match i % 17 {
                    0 | 8 => Tipo::Carta(i / 8 % 4),
                    3 | 12 => Tipo::Estrela,
                    _ => Tipo::Confete,
                };
                Papelzinho {
                    tipo,
                    x: sorte.fracao() * l,
                    y: -sorte.entre(0.02, 1.0) * a,
                    cai: sorte.entre(190.0, 400.0) * e,
                    lado: sorte.entre(-40.0, 40.0) * e,
                    giro: sorte.fracao() * TAU,
                    gira: sorte.entre(-2.4, 2.4),
                    vira: sorte.entre(0.25, 0.7),
                    fase: sorte.fracao() * TAU,
                    cor: sorte.um_de(&CORES),
                }
            })
            .collect();
        Festa { lugar, t: 0.0, dura, caindo }
    }
}

impl Cena for Festa {
    fn avancar(&mut self, dt: f64, _: &mut Papel) {
        self.t += dt;
        let Lugar { l, a, e } = self.lugar;
        for p in &mut self.caindo {
            p.y += p.cai * dt;
            p.x += (p.lado + (self.t * 1.8 + p.fase).sin() * 45.0 * e) * dt;
            p.giro += p.gira * dt;
            if p.y > a + 60.0 * e {
                p.y = -60.0 * e;
                p.x = p.x.rem_euclid(l);
            }
        }
    }

    fn frente(&mut self, papel: &mut Papel, _: &mut Elenco) {
        let e = self.lugar.e;
        for p in &self.caindo {
            if p.y < -60.0 * e {
                continue;
            }
            let virada = (self.t * p.vira * TAU + p.fase).cos();
            let aperto = virada.abs().max(0.12);
            match p.tipo {
                Tipo::Confete => {
                    let cor = if virada > 0.0 { p.cor } else { p.cor.map(|c| (c as f64 * 0.78) as u8) };
                    papel.placa((p.x, p.y), (5.0 * e, 9.0 * aperto * e), p.giro, e, cor, 1.0);
                }
                Tipo::Estrela => papel.estrela(p.x, p.y, 17.0 * e, p.giro, [255, 212, 70], 1.0),
                Tipo::Carta(naipe) => carta(papel, p, naipe, aperto, virada > 0.0, e),
            }
        }
    }

    fn acabou(&self) -> bool {
        self.t > self.dura
    }
}

fn carta(papel: &mut Papel, p: &Papelzinho, naipe: usize, aperto: f64, frente: bool, e: f64) {
    // Cartas giram menos, para dar para ver o naipe.
    let giro = p.giro * 0.5;
    let meio = |f: f64| (24.0 * f * aperto * e, 34.0 * f * e);
    papel.placa((p.x, p.y), meio(1.05), giro, 5.0 * e, [52, 40, 84], 1.0);
    if !frente {
        papel.placa((p.x, p.y), meio(0.97), giro, 4.0 * e, [246, 244, 255], 1.0);
        papel.placa((p.x, p.y), meio(0.78), giro, 3.0 * e, [116, 76, 214], 1.0);
        papel.placa((p.x, p.y), meio(0.4), giro, 3.0 * e, [255, 198, 64], 1.0);
        return;
    }
    papel.placa((p.x, p.y), meio(0.98), giro, 4.0 * e, [252, 252, 255], 1.0);
    let (sen, cos) = giro.sin_cos();
    let girar = |(u, v): (f64, f64)| {
        let (u, v) = (u * aperto * e, v * e);
        (p.x + u * cos - v * sen, p.y + u * sen + v * cos)
    };
    const VERMELHO: Cor = [222, 48, 66];
    const PRETO: Cor = [34, 34, 48];
    let pe = [(0.0, 2.0), (6.0, 16.0), (-6.0, 16.0)];
    match naipe {
        0 => papel.poligono(
            &coracao(0.0, 0.0, 14.0, 0.0).into_iter().map(girar).collect::<Vec<_>>(),
            VERMELHO,
            1.0,
        ),
        1 => {
            papel.poligono(&[(0.0, -17.0), (12.0, 0.0), (0.0, 17.0), (-12.0, 0.0)].map(girar), VERMELHO, 1.0)
        }
        2 => {
            let copa = coracao(0.0, -2.0, 14.0, PI).into_iter().map(girar).collect::<Vec<_>>();
            papel.poligono(&copa, PRETO, 1.0);
            papel.poligono(&pe.map(girar), PRETO, 1.0);
        }
        _ => {
            for bola in [(0.0, -9.0), (-7.5, 3.0), (7.5, 3.0)] {
                let (x, y) = girar(bola);
                papel.disco(x, y, 6.8 * aperto.max(0.4) * e, PRETO, 1.0);
            }
            papel.poligono(&pe.map(girar), PRETO, 1.0);
        }
    }
}
