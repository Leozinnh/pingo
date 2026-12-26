//! Os surtos em tela cheia, como o do deploy na sexta: faixas de perigo, sirenes, letras enormes e
//! pinguins correndo. Cada um tem o seu `Estilo`.
//!
//! Exagerado, mas sem piscar: a luz das sirenes gira devagar, para não fazer mal a ninguém. É só
//! desenho: os cliques passam direto e o que a pessoa mandou fazer continua.

use std::f64::consts::TAU;

use super::cenas::{Cena, Elenco, Lugar};
use super::festa::Festa;
use super::letreiro::{Letra, Letreiro};
use super::papel::{self, Cor, Papel, Sorte, suave};
use crate::mascote::{Anim, Lado};

const PRETO: Cor = [18, 16, 20];
const BRANCO: Cor = [255, 255, 255];

/// Segundos de cada frase do meio.
const FRASE: f64 = 1.9;

/// O que os pinguins fazem embaixo.
#[derive(Clone, Copy)]
pub enum Turma {
    /// De um lado para o outro, sem saber para onde ir.
    Correndo,
    /// Dois bandos que se trombam no meio.
    Brigando,
    /// Cada um no seu lugar, com estas animações.
    Parados(&'static [Anim]),
}

#[derive(Clone, Copy)]
pub enum Luz {
    Sirenes,
    Lua,
    Nenhuma,
}

pub struct Estilo {
    /// Cobre o que estava aberto, sem esconder.
    pub fundo: Cor,
    /// O contorno do título e as sirenes.
    pub forte: Cor,
    /// As faixas e as frases.
    pub faixa: Cor,
    pub luz: Luz,
    pub turma: Turma,
    /// Um de cada lado, atrás da turma.
    pub cantos: Option<Anim>,
    /// Palavras caindo pela tela.
    pub caindo: &'static [&'static str],
    pub confete: bool,
}

/// O que vai escrito, e com que cara.
pub struct Dizeres {
    pub estilo: &'static Estilo,
    /// "HOJE É SEXTA!"
    pub titulo: String,
    /// Passam uma de cada vez, embaixo do título.
    pub frases: Vec<String>,
    /// Anda nas faixas de perigo.
    pub faixa: String,
}

struct Correndo {
    x: f64,
    andou: f64,
    lado: Lado,
    ligeiro: f64,
    tamanho: f64,
    atraso: f64,
    /// Onde ele dá meia-volta.
    vai: (f64, f64),
}

struct Caindo {
    qual: usize,
    x: f64,
    y: f64,
    cai: f64,
    fase: f64,
}

pub struct Panico {
    lugar: Lugar,
    estilo: &'static Estilo,
    t: f64,
    pintou: bool,
    titulo: Option<Letreiro>,
    frases: Vec<Option<Letreiro>>,
    faixa: Option<Letreiro>,
    dica: Option<Letreiro>,
    correndo: Vec<Correndo>,
    palavras: Vec<Option<Letreiro>>,
    caindo: Vec<Caindo>,
    festa: Option<Festa>,
}

impl Panico {
    pub fn novo(lugar: Lugar, mut sorte: Sorte, dizeres: &Dizeres) -> Panico {
        let Lugar { l, a, .. } = lugar;
        let estilo = dizeres.estilo;
        let letra = |altura: f64, cor, borda: Cor| Letra {
            altura: a * altura,
            cor,
            borda: Some((borda, a * altura * 0.07)),
            cabe: l * 0.92,
        };
        // O título ocupa a tela quase toda, seja ela larga ou em pé.
        let do_titulo = f64::min(0.2, 1.36 * l / a / dizeres.titulo.chars().count().max(6) as f64);
        let quantos = match estilo.turma {
            Turma::Correndo => 7,
            Turma::Brigando => 8,
            Turma::Parados(_) => 0,
        };
        let correndo = (0..quantos)
            .map(|i| {
                let lado = if i % 2 == 0 { Lado::Dir } else { Lado::Esq };
                let vai = match (estilo.turma, lado) {
                    (Turma::Brigando, Lado::Dir) => (0.12 * l, 0.47 * l),
                    (Turma::Brigando, Lado::Esq) => (0.53 * l, 0.88 * l),
                    _ => (-0.12 * l, 1.12 * l),
                };
                Correndo {
                    x: if i % 2 == 0 { -0.12 * l } else { 1.12 * l },
                    vai,
                    andou: 0.0,
                    lado,
                    ligeiro: a * sorte.entre(0.42, 0.72),
                    tamanho: sorte.entre(0.75, 1.25),
                    atraso: i as f64 * 0.55,
                }
            })
            .collect();
        let palavras: Vec<_> =
            estilo.caindo.iter().map(|p| Letreiro::novo(p, &letra(0.034, estilo.faixa, PRETO))).collect();
        let caindo = (0..if palavras.is_empty() { 0 } else { 16 })
            .map(|i| Caindo {
                qual: i % palavras.len(),
                // Um em cada coluna, para não se amontoarem.
                x: l * (i as f64 * 7.0 % 16.0 + sorte.entre(0.2, 0.8)) / 16.0,
                y: -a * sorte.entre(0.05, 0.9),
                cai: a * sorte.entre(0.13, 0.24),
                fase: sorte.fracao() * TAU,
            })
            .collect();
        let dura = duracao(dizeres.frases.len());
        Panico {
            palavras,
            caindo,
            festa: estilo.confete.then(|| Festa::nova(lugar, sorte, dura)),
            lugar,
            estilo,
            t: 0.0,
            pintou: false,
            titulo: Letreiro::novo(&dizeres.titulo, &letra(do_titulo, BRANCO, estilo.forte)),
            frases: dizeres
                .frases
                .iter()
                .map(|f| Letreiro::novo(f, &letra(0.062, estilo.faixa, PRETO)))
                .collect(),
            faixa: Letreiro::novo(
                &dizeres.faixa,
                &Letra { altura: a * 0.034, cor: PRETO, borda: None, cabe: 1e5 },
            ),
            dica: Letreiro::novo("Aperte qualquer tecla para fechar", &letra(0.02, BRANCO, estilo.fundo)),
            correndo,
        }
    }

    pub fn dura(&self) -> f64 {
        duracao(self.frases.len())
    }

    /// A faixa amarela e preta, com o aviso andando nela.
    fn faixa(&self, papel: &mut Papel, y: f64, sentido: f64) {
        let Lugar { l, a, .. } = self.lugar;
        let meio = a * 0.036;
        papel.encher(0.0, y - meio, l, y + meio, self.estilo.faixa, 1.0);
        let passo = meio * 2.2;
        for (de, ate) in [(y - meio, y - meio * 0.72), (y + meio * 0.72, y + meio)] {
            let inclina = (ate - de) * 0.8;
            let anda = (self.t * a * 0.1 * sentido).rem_euclid(passo);
            for i in -1..(l / passo) as i32 + 2 {
                let x = i as f64 * passo + anda;
                let meio = passo / 2.0;
                papel.poligono(
                    &[(x + inclina, de), (x + meio + inclina, de), (x + meio, ate), (x, ate)],
                    PRETO,
                    1.0,
                );
            }
        }
        if let Some(texto) = &self.faixa {
            let passo = texto.l as f64;
            let anda = (self.t * a * 0.12 * sentido).rem_euclid(passo);
            for i in -1..(l / passo) as i32 + 2 {
                texto.carimbar(papel, i as f64 * passo + anda + passo / 2.0, y, 1.0);
            }
        }
    }

    /// Uma sirene girando, com o facho que passa pela tela.
    fn sirene(&self, papel: &mut Papel, x: f64, y: f64, volta: f64) {
        let e = self.lugar.a / 1080.0;
        let giro = self.t * volta * TAU;
        for lado in [0.0, TAU / 2.0] {
            let (sen, cos) = (giro + lado).sin_cos();
            // O facho visto de lado: abre quando aponta para cá e some quando aponta para trás.
            let largura = 60.0 * e;
            let longe = 520.0 * e * cos;
            let ponta = (x + longe, y + 90.0 * e * sen);
            let forca = 0.16 + 0.12 * sen.max(0.0);
            papel.poligono(
                &[
                    (x, y - 8.0 * e),
                    (ponta.0, ponta.1 - largura),
                    (ponta.0, ponta.1 + largura),
                    (x, y + 8.0 * e),
                ],
                self.estilo.forte,
                forca,
            );
        }
        papel.brilho(x, y, 150.0 * e, self.estilo.forte, 0.75);
        papel.placa((x, y + 34.0 * e), (58.0 * e, 14.0 * e), 0.0, 6.0 * e, PRETO, 1.0);
        papel.placa((x, y), (42.0 * e, 34.0 * e), 0.0, 30.0 * e, self.estilo.forte, 1.0);
        let brilho = giro.sin() * 26.0 * e;
        papel.elipse(x + brilho, y - 4.0 * e, 12.0 * e, 24.0 * e, BRANCO, 0.65);
    }

    fn lua(&self, papel: &mut Papel) {
        let Lugar { l, a, .. } = self.lugar;
        // Sobe devagar no canto.
        let (x, y) = (l * 0.87, a * (0.27 - 0.05 * suave((self.t / 6.0).min(1.0))));
        let r = a * 0.075;
        papel.brilho(x, y, r * 2.6, [190, 205, 255], 0.5);
        papel.disco(x, y, r, [250, 244, 214], 1.0);
        for (u, v, w) in [(-0.35, -0.2, 0.2), (0.3, 0.35, 0.26), (0.28, -0.42, 0.13), (-0.3, 0.45, 0.12)] {
            papel.disco(x + r * u, y + r * v, r * w, [224, 214, 178], 1.0);
        }
        for i in 0..14u64 {
            let (u, v) = (papel::espalhar(i, 3), papel::espalhar(i, 7));
            let raio = a * (0.004 + 0.005 * papel::espalhar(i, 9));
            papel.estrela(l * u, a * (0.11 + 0.2 * v), raio, 0.0, [255, 246, 200], 0.85);
        }
    }
}

fn duracao(frases: usize) -> f64 {
    1.2 + frases as f64 * FRASE
}

impl Cena for Panico {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        self.t += dt;
        let Lugar { l, a, .. } = self.lugar;
        if !self.pintou {
            self.pintou = true;
            // Escurece, mas ainda deixa ver o que estava aberto.
            fundo.encher(0.0, 0.0, l, a, self.estilo.fundo, 0.72);
        }
        for p in &mut self.correndo {
            if self.t < p.atraso {
                continue;
            }
            let passo = p.ligeiro * dt;
            p.andou += passo;
            p.x += if p.lado == Lado::Dir { passo } else { -passo };
            // Chega na ponta, dá meia-volta e continua sem saber para onde ir.
            if p.x > p.vai.1 {
                p.lado = Lado::Esq;
            } else if p.x < p.vai.0 {
                p.lado = Lado::Dir;
            }
        }
        for c in &mut self.caindo {
            c.y += c.cai * dt;
            if c.y > a * 1.05 {
                c.y = -a * 0.05;
            }
        }
        if let Some(festa) = &mut self.festa {
            festa.avancar(dt, fundo);
        }
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let Lugar { l, a, .. } = self.lugar;
        for c in &self.caindo {
            if let Some(palavra) = &self.palavras[c.qual] {
                palavra.carimbar(papel, c.x + (self.t * 1.3 + c.fase).sin() * a * 0.02, c.y, 0.6);
            }
        }
        match self.estilo.luz {
            Luz::Sirenes => {
                self.sirene(papel, l * 0.1, a * 0.2, 0.55);
                self.sirene(papel, l * 0.9, a * 0.2, -0.55);
            }
            Luz::Lua => self.lua(papel),
            Luz::Nenhuma => {}
        }
        self.faixa(papel, a * 0.05, 1.0);
        self.faixa(papel, a * 0.955, -1.0);

        // O título cai com força, e o susto o faz tremer até sossegar.
        let entra = suave((self.t / 0.35).min(1.0));
        let susto = (1.0 - self.t / 1.6).max(0.0) * a * 0.012;
        let treme = a * 0.0022 + susto;
        let (dx, dy) = ((self.t * 41.0).sin() * treme, (self.t * 53.0).cos() * treme);
        if let Some(titulo) = &self.titulo {
            titulo.carimbar(papel, l / 2.0 + dx, a * (0.38 - 0.3 * (1.0 - entra)) + dy, entra);
        }
        let desde = self.t - 0.9;
        if desde > 0.0 && !self.frases.is_empty() {
            let qual = ((desde / FRASE) as usize).min(self.frases.len() - 1);
            let nela = desde - qual as f64 * FRASE;
            if let Some(frase) = &self.frases[qual] {
                let entra = suave((nela / 0.2).min(1.0));
                frase.carimbar(papel, l / 2.0, a * (0.62 + 0.03 * (1.0 - entra)), entra);
            }
        }
        let chao = a * 0.915;
        for p in &self.correndo {
            let tamanho = p.tamanho * a / 1080.0;
            let salto = (p.andou / (a * 0.06)).sin().abs() * a * 0.02;
            elenco.andando(papel, p.lado, p.andou * 0.5, (p.x, chao - salto), tamanho);
        }
        if let Turma::Parados(anims) = self.estilo.turma {
            for (i, anim) in anims.iter().enumerate() {
                let x = l * (i as f64 + 0.5) / anims.len() as f64;
                // Fora de compasso, para não parecerem cópias.
                elenco.repetindo(papel, *anim, self.t + i as f64 * 0.37, (x, chao), a / 1080.0 * 1.35);
            }
        }
        if let Some(anim) = self.estilo.cantos {
            for x in [0.13, 0.87] {
                elenco.repetindo(papel, anim, self.t, (l * x, a * 0.8), a / 1080.0 * 1.5);
            }
        }
        if let Some(festa) = &mut self.festa {
            festa.frente(papel, elenco);
        }
        // Por cima de todos: é como se sai daqui.
        if let Some(dica) = &self.dica {
            dica.carimbar(papel, l / 2.0, a * 0.895, suave(((self.t - 3.0) / 0.6).clamp(0.0, 1.0)));
        }
    }

    fn acabou(&self) -> bool {
        self.t > self.dura()
    }
}
