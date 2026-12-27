//! As roupas de época: uma para cada festa do ano, mais a do aniversário e a do Dia do Programador.
//!
//! São folhas à parte, só com o que muda em cada quadro, e entram na hora de abrir a animação: depois
//! disso, o Pingo vestido custa o mesmo que sem roupa. Feitas com `npm run roupas`, em `tools/estudio`.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use serde::Deserialize;

use super::fichas::Anim;

/// A que ele está usando: zero é nenhuma.
static ATUAL: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roupa {
    Natal = 1,
    Junina = 2,
    Aniversario = 3,
    AnoNovo = 4,
    Carnaval = 5,
    Pascoa = 6,
    Halloween = 7,
    Programador = 8,
}

/// O que a roupa muda em uma animação. As medidas são em 100%, a partir do canto do quadro sem roupa.
#[derive(Deserialize)]
pub struct Peca {
    pub x: i32,
    pub y: i32,
    pub largura: i32,
    pub altura: i32,
    pub colunas: usize,
    /// Onde estão, no arquivo, a roupa e as luzes dela: começo e tamanho.
    imagens: [(usize, usize); 2],
}

type Indice = HashMap<String, Peca>;

macro_rules! arquivos {
    ($nome:literal) => {{
        static INDICE: OnceLock<Indice> = OnceLock::new();
        let indice = INDICE.get_or_init(|| {
            serde_json::from_str(include_str!(concat!("../../../../../assets/roupas/", $nome, ".json")))
                .expect("índice da roupa inválido")
        });
        (indice, include_bytes!(concat!("../../../../../assets/roupas/", $nome, ".bin")).as_slice())
    }};
}

impl Roupa {
    pub const TODAS: [Roupa; 8] = [
        Roupa::Natal,
        Roupa::Junina,
        Roupa::Aniversario,
        Roupa::AnoNovo,
        Roupa::Carnaval,
        Roupa::Pascoa,
        Roupa::Halloween,
        Roupa::Programador,
    ];

    fn arquivos(self) -> (&'static Indice, &'static [u8]) {
        match self {
            Roupa::Natal => arquivos!("natal"),
            Roupa::Junina => arquivos!("junina"),
            Roupa::Aniversario => arquivos!("aniversario"),
            Roupa::AnoNovo => arquivos!("ano-novo"),
            Roupa::Carnaval => arquivos!("carnaval"),
            Roupa::Pascoa => arquivos!("pascoa"),
            Roupa::Halloween => arquivos!("halloween"),
            Roupa::Programador => arquivos!("programador"),
        }
    }

    /// O que muda em `anim`. Em algumas ele já tem outro traje, e fica como está.
    pub fn peca(self, anim: Anim) -> Option<&'static Peca> {
        self.arquivos().0.get(anim.nome())
    }

    /// As imagens da peça e das luzes, em WebP.
    pub fn imagens(self, peca: &Peca) -> [&'static [u8]; 2] {
        let arquivo = self.arquivos().1;
        peca.imagens.map(|(inicio, tamanho)| &arquivo[inicio..inicio + tamanho])
    }
}

pub fn atual() -> Option<Roupa> {
    let numero = ATUAL.load(Ordering::Relaxed);
    Roupa::TODAS.into_iter().find(|r| *r as u8 == numero)
}

/// Troca a roupa. Quem o desenha percebe no próximo quadro.
pub fn vestir(roupa: Option<Roupa>) {
    ATUAL.store(roupa.map_or(0, |r| r as u8), Ordering::Relaxed);
}
