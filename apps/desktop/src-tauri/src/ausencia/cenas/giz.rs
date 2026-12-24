//! A tela vira uma lousa, e o Pingo rabisca com giz enquanto deixa pegadas.

use std::f64::consts::TAU;

use super::super::papel::{Cor, Papel, Sorte};
use super::{Cena, Elenco, Lugar, sinal};
use crate::mascote::{Anim, Lado};

type Tracos = Vec<Vec<(f64, f64)>>;

const LOUSA: Cor = [28, 58, 50];
const GIZES: [Cor; 5] = [[246, 246, 240], [255, 226, 128], [255, 170, 186], [160, 214, 255], [180, 240, 176]];

/// Um arco, em voltas: 0 é a direita e 0.25 é para baixo.
fn arco(x: f64, y: f64, rx: f64, ry: f64, de: f64, ate: f64) -> Vec<(f64, f64)> {
    let n = ((ate - de).abs() * 26.0).ceil() as usize;
    (0..=n)
        .map(|i| {
            let (sen, cos) = ((de + (ate - de) * i as f64 / n as f64) * TAU).sin_cos();
            (x + rx * cos, y + ry * sen)
        })
        .collect()
}

/// Os rabiscos, em um quadrado de 0 a 1.
fn rabiscos() -> [Tracos; 9] {
    let casa = vec![
        vec![(0.15, 0.45), (0.15, 0.95), (0.85, 0.95), (0.85, 0.45)],
        vec![(0.05, 0.5), (0.5, 0.08), (0.95, 0.5)],
        vec![(0.42, 0.95), (0.42, 0.65), (0.6, 0.65), (0.6, 0.95)],
        vec![(0.68, 0.22), (0.68, 0.06), (0.78, 0.06), (0.78, 0.32)],
    ];
    let mut sol = vec![arco(0.5, 0.5, 0.24, 0.24, 0.0, 1.0)];
    for i in 0..10 {
        let (sen, cos) = (i as f64 / 10.0 * TAU).sin_cos();
        sol.push(vec![(0.5 + 0.31 * cos, 0.5 + 0.31 * sen), (0.5 + 0.47 * cos, 0.5 + 0.47 * sen)]);
    }
    sol.push(arco(0.5, 0.53, 0.11, 0.08, 0.05, 0.45));
    sol.push(vec![(0.42, 0.44), (0.42, 0.47)]);
    sol.push(vec![(0.58, 0.44), (0.58, 0.47)]);
    let peixe = vec![
        arco(0.42, 0.5, 0.36, 0.22, 0.03, 0.97),
        vec![(0.76, 0.46), (0.97, 0.28), (0.97, 0.72), (0.76, 0.54)],
        arco(0.22, 0.44, 0.025, 0.025, 0.0, 1.0),
        arco(0.42, 0.5, 0.08, 0.15, -0.2, 0.2),
        arco(0.05, 0.2, 0.035, 0.035, 0.0, 1.0),
        arco(0.13, 0.08, 0.02, 0.02, 0.0, 1.0),
    ];
    let mut coracao = super::super::papel::coracao(0.5, 0.48, 0.46, 0.0);
    coracao.push(coracao[0]);
    let velha = vec![
        vec![(0.36, 0.05), (0.36, 0.95)],
        vec![(0.66, 0.05), (0.66, 0.95)],
        vec![(0.05, 0.36), (0.95, 0.36)],
        vec![(0.05, 0.66), (0.95, 0.66)],
        vec![(0.1, 0.1), (0.29, 0.29)],
        vec![(0.29, 0.1), (0.1, 0.29)],
        arco(0.51, 0.5, 0.1, 0.1, 0.0, 1.0),
        vec![(0.43, 0.1), (0.59, 0.29)],
        vec![(0.59, 0.1), (0.43, 0.29)],
        arco(0.81, 0.82, 0.1, 0.1, 0.0, 1.0),
        vec![(0.73, 0.1), (0.9, 0.29)],
        vec![(0.9, 0.1), (0.73, 0.29)],
        vec![(0.04, 0.2), (0.97, 0.2)],
    ];
    let oi = vec![
        arco(0.27, 0.5, 0.21, 0.32, -0.25, 0.75),
        vec![(0.63, 0.2), (0.63, 0.82)],
        vec![(0.86, 0.2), (0.86, 0.62)],
        arco(0.86, 0.79, 0.02, 0.02, 0.0, 1.0),
    ];
    let mut flor: Tracos = (0..6)
        .map(|i| {
            let (sen, cos) = (i as f64 / 6.0 * TAU).sin_cos();
            arco(0.5 + 0.17 * cos, 0.3 + 0.17 * sen, 0.1, 0.1, 0.0, 1.0)
        })
        .collect();
    flor.push(arco(0.5, 0.3, 0.07, 0.07, 0.0, 1.0));
    flor.push(vec![(0.5, 0.57), (0.48, 0.75), (0.5, 0.98)]);
    flor.push(arco(0.62, 0.77, 0.13, 0.06, 0.5, 1.5));
    let barco = vec![
        vec![(0.08, 0.66), (0.24, 0.88), (0.76, 0.88), (0.92, 0.66), (0.08, 0.66)],
        vec![(0.5, 0.66), (0.5, 0.06), (0.84, 0.56), (0.5, 0.56)],
        vec![(0.44, 0.18), (0.18, 0.56), (0.44, 0.56), (0.44, 0.18)],
        vec![(0.0, 0.96), (0.12, 0.92), (0.24, 0.97), (0.36, 0.92), (0.5, 0.97), (0.64, 0.92), (0.8, 0.97)],
    ];
    let pinguim = vec![
        arco(0.5, 0.52, 0.27, 0.42, 0.0, 1.0),
        arco(0.5, 0.6, 0.18, 0.29, 0.0, 1.0),
        arco(0.42, 0.26, 0.025, 0.03, 0.0, 1.0),
        arco(0.58, 0.26, 0.025, 0.03, 0.0, 1.0),
        vec![(0.45, 0.34), (0.55, 0.34), (0.5, 0.41), (0.45, 0.34)],
        vec![(0.24, 0.45), (0.08, 0.66), (0.24, 0.64)],
        vec![(0.76, 0.45), (0.92, 0.3), (0.77, 0.6)],
        vec![(0.32, 0.96), (0.46, 0.96)],
        vec![(0.54, 0.96), (0.68, 0.96)],
    ];
    [casa, sol, peixe, vec![coracao], velha, oi, flor, barco, pinguim]
}

/// Um pedaço reto do caminho do giz. Sem cor, ele está no ar.
struct Trecho {
    de: (f64, f64),
    ate: (f64, f64),
    cor: Option<Cor>,
}

pub struct Giz {
    lugar: Lugar,
    escala: f64,
    t: f64,
    caminho: Vec<Trecho>,
    /// Em que trecho o giz está, e quanto já andou nele.
    trecho: usize,
    andado: f64,
    ponta: (f64, f64),
    x: f64,
    lado: Lado,
    andou: f64,
    parado: bool,
    fim: f64,
}

impl Giz {
    pub fn novo(lugar: Lugar, mut sorte: Sorte) -> Giz {
        let Lugar { l, a, e } = lugar;
        let escala = 1.3 * e;
        let mut desenhos = rabiscos();
        sorte.embaralhar(&mut desenhos);
        let mut caminho = Vec::new();
        let mut aqui = (0.0, a * 0.5);
        for (i, desenho) in desenhos.iter().take(6).enumerate() {
            // Três em cima e três embaixo; os de baixo vêm na volta.
            let coluna = if i < 3 { i } else { 5 - i } as f64;
            let lado = f64::min(l / 3.0 * 0.72, a * 0.36);
            let x = l * (coluna + 0.5) / 3.0 - lado / 2.0 + sorte.entre(-0.03, 0.03) * l;
            let y = a * if i < 3 { 0.04 } else { 0.43 } + sorte.entre(0.0, 0.03) * a;
            let cor = GIZES[i % GIZES.len()];
            for traco in desenho {
                let ponto = |p: &(f64, f64)| (x + p.0 * lado, y + p.1 * lado);
                caminho.push(Trecho { de: aqui, ate: ponto(&traco[0]), cor: None });
                for par in traco.windows(2) {
                    caminho.push(Trecho { de: ponto(&par[0]), ate: ponto(&par[1]), cor: Some(cor) });
                }
                aqui = ponto(&traco[traco.len() - 1]);
            }
        }
        Giz {
            lugar,
            escala,
            t: 0.0,
            caminho,
            trecho: 0,
            andado: 0.0,
            ponta: (0.0, a * 0.5),
            x: -80.0 * escala,
            lado: Lado::Dir,
            andou: 0.0,
            parado: false,
            fim: 0.0,
        }
    }
}

impl Cena for Giz {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        let Lugar { l, a, e } = self.lugar;
        if self.t == 0.0 {
            fundo.encher(0.0, 0.0, l, a, LOUSA, 0.86);
        }
        self.t += dt;
        let mut resta = dt;
        while let Some(trecho) = self.caminho.get(self.trecho) {
            let tamanho = f64::hypot(trecho.ate.0 - trecho.de.0, trecho.ate.1 - trecho.de.1).max(0.01);
            let velocidade = if trecho.cor.is_some() { 520.0 } else { 1300.0 } * e;
            let em = |v: f64| {
                let u = v / tamanho;
                (
                    trecho.de.0 + (trecho.ate.0 - trecho.de.0) * u,
                    trecho.de.1 + (trecho.ate.1 - trecho.de.1) * u,
                )
            };
            let ate = (self.andado + resta * velocidade).min(tamanho);
            if let Some(cor) = trecho.cor {
                fundo.giz(em(self.andado), em(ate), 6.5 * e, cor);
            }
            self.ponta = em(ate);
            resta -= (ate - self.andado) / velocidade;
            self.andado = ate;
            if ate < tamanho {
                break;
            }
            self.trecho += 1;
            self.andado = 0.0;
        }
        let terminou = self.trecho == self.caminho.len();
        if terminou {
            self.fim += dt;
        }
        // Ele segue o giz por baixo.
        let alvo = if terminou { l * 0.5 } else { self.ponta.0 - 30.0 * e };
        let falta = alvo - self.x;
        self.parado = if self.parado { falta.abs() < 170.0 * e } else { falta.abs() < 6.0 * e };
        if !self.parado {
            self.lado = if falta < 0.0 { Lado::Esq } else { Lado::Dir };
            let passo = (190.0 * self.escala * dt).min(falta.abs());
            let entre = 27.0 * self.escala;
            let pe = (self.andou / entre) as i64;
            self.x += sinal(self.lado) * passo;
            self.andou += passo;
            if (self.andou / entre) as i64 > pe {
                let y = a - if pe % 2 == 0 { 7.0 } else { 17.0 } * self.escala;
                pegada(fundo, (self.x, y), sinal(self.lado), self.escala);
            }
        }
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let (s, e) = (self.escala, self.lugar.e);
        let onde = (self.x, self.lugar.a - 10.0 * s);
        if self.fim > 0.0 && self.parado {
            elenco.repetindo(papel, Anim::Festa, self.fim, onde, s);
        } else if self.parado {
            elenco.repetindo(papel, Anim::Parado(self.lado), self.t, onde, s);
        } else {
            elenco.andando(papel, self.lado, self.andou, onde, s);
        }
        if let Some(trecho) = self.caminho.get(self.trecho) {
            let (x, y) = self.ponta;
            let cor = trecho.cor.unwrap_or(GIZES[0]);
            papel.risco((x + 3.0 * e, y - 3.0 * e), (x + 30.0 * e, y - 34.0 * e), 12.0 * e, cor, 1.0);
        }
    }

    fn acabou(&self) -> bool {
        self.fim > 8.0
    }
}

/// Três dedos apontando para onde ele vai.
fn pegada(papel: &mut Papel, (x, y): (f64, f64), para: f64, s: f64) {
    for v in [-0.55, 0.0, 0.55] {
        let ponta = (x + para * (11.0 - v * v * 7.0) * s, y + v * 11.0 * s);
        papel.giz((x, y), ponta, 3.6 * s, GIZES[0]);
    }
}
