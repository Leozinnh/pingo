//! As cenas da bagunça. Cada uma dura menos de um minuto e é só desenho.
//!
//! Nada pisca: o que brilha muda devagar, e o que aparece fica.

mod aquario;
mod enfeites;
mod faxina;
mod giz;
mod neve;
mod quebrado;
mod tv;

use std::time::Duration;

use super::papel::{Papel, Sorte};
use crate::mascote::{Anim, Folha, Lado, cores_rgb, roupa};

pub trait Cena {
    /// Passa `dt` segundos e desenha o que vai ficar.
    fn avancar(&mut self, dt: f64, fundo: &mut Papel);
    /// Desenha o que se mexe, por cima do que ficou.
    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco);
    fn acabou(&self) -> bool;
    /// De quanto em quanto tempo ela precisa ser redesenhada.
    fn quadro(&self) -> Duration {
        super::QUADRO
    }
}

/// O tamanho do monitor em pixels, e a escala dele.
#[derive(Clone, Copy)]
pub struct Lugar {
    pub l: f64,
    pub a: f64,
    pub e: f64,
}

type Criar = fn(Lugar, Sorte) -> Box<dyn Cena>;

pub const CENAS: [(&str, Criar); 7] = [
    ("faxina", |lugar, sorte| Box::new(faxina::Faxina::nova(lugar, sorte))),
    ("quebrado", |lugar, sorte| Box::new(quebrado::Quebrado::novo(lugar, sorte))),
    ("tv", |lugar, _| Box::new(tv::Tv::nova(lugar))),
    ("enfeites", |lugar, sorte| Box::new(enfeites::Enfeites::novos(lugar, sorte))),
    ("giz", |lugar, sorte| Box::new(giz::Giz::novo(lugar, sorte))),
    ("neve", |lugar, sorte| Box::new(neve::Neve::nova(lugar, sorte))),
    ("aquario", |lugar, sorte| Box::new(aquario::Aquario::novo(lugar, sorte))),
];

/// Embaralha as cenas e só repete depois de passar por todas.
pub struct Saco {
    faltam: Vec<usize>,
    ultima: Option<usize>,
}

impl Saco {
    pub const fn novo() -> Saco {
        Saco { faltam: Vec::new(), ultima: None }
    }

    pub fn tirar(&mut self, sorte: &mut Sorte) -> usize {
        if self.faltam.is_empty() {
            self.faltam = (0..CENAS.len()).collect();
            sorte.embaralhar(&mut self.faltam);
            // A próxima sai do fim: não pode ser a mesma que acabou de passar.
            if self.faltam.last().copied() == self.ultima {
                self.faltam.reverse();
            }
        }
        let cena = self.faltam.pop().expect("o saco acabou de ser enchido");
        self.ultima = Some(cena);
        cena
    }
}

struct Aberta {
    anim: Anim,
    escala: f64,
    folha: Folha,
    usada: bool,
}

/// As imagens do Pingo usadas nas cenas, abertas só quando aparecem.
#[derive(Default)]
pub struct Elenco {
    abertas: Vec<Aberta>,
    quadro: Vec<u8>,
    /// Para as luzes dele mudarem de cor.
    pub relogio: f64,
}

impl Elenco {
    /// Solta as imagens que não foram usadas desde a última vez.
    pub fn arrumar(&mut self) {
        self.abertas.retain(|a| a.usada);
        self.abertas.iter_mut().for_each(|a| a.usada = false);
    }

    /// O Pingo com os pés em `(x, chao)`. `fase` vai de 0 a 1 em cada volta da animação.
    pub fn pingo(&mut self, papel: &mut Papel, anim: Anim, fase: f64, (x, chao): (f64, f64), escala: f64) {
        let i = self.abertas.iter().position(|a| a.anim == anim && a.escala == escala).unwrap_or_else(|| {
            let folha = Folha::abrir(anim, escala, roupa());
            self.abertas.push(Aberta { anim, escala, folha, usada: true });
            self.abertas.len() - 1
        });
        let aberta = &mut self.abertas[i];
        aberta.usada = true;
        let ficha = anim.ficha();
        let quadro = (fase.rem_euclid(1.0) * ficha.quadros as f64) as usize % ficha.quadros;
        aberta.folha.compor(quadro, cores_rgb(self.relogio), &mut self.quadro);
        let (x, y) = (x - aberta.folha.ancora.0 * escala, chao - aberta.folha.ancora.1 * escala);
        papel.carimbo(&self.quadro, aberta.folha.largura, x.round() as i32, y.round() as i32, 1.0);
    }

    /// Andando, com os passos no ritmo do quanto ele `andou`.
    pub fn andando(&mut self, papel: &mut Papel, lado: Lado, andou: f64, onde: (f64, f64), escala: f64) {
        self.andando_como(papel, Anim::Andar(lado), andou, onde, escala);
    }

    /// O mesmo, com outra animação que também sai do lugar.
    pub fn andando_como(&mut self, papel: &mut Papel, anim: Anim, andou: f64, onde: (f64, f64), escala: f64) {
        let fase = andou / (anim.ficha().avanco_por_ciclo.abs() * escala);
        self.pingo(papel, anim, fase, onde, escala);
    }

    /// Uma animação no ritmo dela, repetindo.
    pub fn repetindo(&mut self, papel: &mut Papel, anim: Anim, t: f64, onde: (f64, f64), escala: f64) {
        let ficha = anim.ficha();
        self.pingo(papel, anim, t * ficha.fps / ficha.quadros as f64, onde, escala);
    }

    /// Uma animação que toca uma vez e para no último quadro.
    pub fn uma_vez(&mut self, papel: &mut Papel, anim: Anim, t: f64, onde: (f64, f64), escala: f64) {
        let ficha = anim.ficha();
        let fase = (t * ficha.fps / ficha.quadros as f64).clamp(0.0, 0.9999);
        self.pingo(papel, anim, fase, onde, escala);
    }
}

/// Para que lado a pessoa vê ele ir.
fn sinal(lado: Lado) -> f64 {
    match lado {
        Lado::Esq => -1.0,
        Lado::Dir => 1.0,
    }
}

/// Passou por este momento agora.
fn passou(antes: f64, agora: f64, momento: f64) -> bool {
    antes < momento && agora >= momento
}
