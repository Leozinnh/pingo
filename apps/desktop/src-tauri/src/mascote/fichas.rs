//! Ficha técnica de cada animação, lida do `sprites.json` gerado pelo estúdio.

use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lado {
    Esq,
    Dir,
}

impl Lado {
    /// Para onde o `x` da tela vai andando para este lado.
    pub fn sinal(self) -> f64 {
        if self == Lado::Dir { 1.0 } else { -1.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Anim {
    Andar(Lado),
    Parado(Lado),
    Sentar(Lado),
    Sentado(Lado),
    /// Virando o corpo; o quadro depende do ângulo.
    Girar,
    Susto,
    Festa,
    Arrastado,
    Cair,
    /// A batida no chão.
    Tombo,
    /// Sentado, com passarinhos em volta da cabeça.
    Tonto,
    Recuperar,
}

#[derive(Deserialize, Debug)]
pub struct Ponto {
    pub x: f64,
    pub y: f64,
}

/// Medidas em pixels a 100% de escala.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Ficha {
    pub largura: f64,
    pub altura: f64,
    pub colunas: usize,
    pub quadros: usize,
    pub fps: f64,
    /// Ponto do quadro que fica no chão, entre os pés.
    pub ancora: Ponto,
    /// Para onde o corpo aponta, em radianos: positivo é a direita da tela.
    /// Em `Girar`, é o maior ângulo; a animação vai dele negativo ao positivo.
    pub giro: f64,
    /// Quanto o Pingo anda por ciclo de passos.
    #[serde(default)]
    pub avanco_por_ciclo: f64,
}

impl Anim {
    /// Na ordem em que são abertas: primeiro o que aparece ao iniciar.
    pub const TODAS: [Anim; 16] = [
        Anim::Cair,
        Anim::Tombo,
        Anim::Tonto,
        Anim::Recuperar,
        Anim::Parado(Lado::Dir),
        Anim::Girar,
        Anim::Andar(Lado::Dir),
        Anim::Andar(Lado::Esq),
        Anim::Arrastado,
        Anim::Susto,
        Anim::Festa,
        Anim::Parado(Lado::Esq),
        Anim::Sentar(Lado::Dir),
        Anim::Sentado(Lado::Dir),
        Anim::Sentar(Lado::Esq),
        Anim::Sentado(Lado::Esq),
    ];

    pub fn nome(self) -> &'static str {
        match self {
            Anim::Andar(Lado::Esq) => "andar-esq",
            Anim::Andar(Lado::Dir) => "andar-dir",
            Anim::Parado(Lado::Esq) => "parado-esq",
            Anim::Parado(Lado::Dir) => "parado-dir",
            Anim::Sentar(Lado::Esq) => "sentar-esq",
            Anim::Sentar(Lado::Dir) => "sentar-dir",
            Anim::Sentado(Lado::Esq) => "sentado-esq",
            Anim::Sentado(Lado::Dir) => "sentado-dir",
            Anim::Girar => "girar",
            Anim::Susto => "susto",
            Anim::Festa => "festa",
            Anim::Arrastado => "arrastado",
            Anim::Cair => "cair",
            Anim::Tombo => "tombo",
            Anim::Tonto => "tonto",
            Anim::Recuperar => "recuperar",
        }
    }

    pub fn ficha(self) -> &'static Ficha {
        static FICHAS: OnceLock<Vec<Ficha>> = OnceLock::new();
        let fichas = FICHAS.get_or_init(|| {
            let mut todas: std::collections::HashMap<String, Ficha> =
                serde_json::from_str(include_str!("../../../../../assets/sprites/sprites.json"))
                    .expect("sprites.json inválido");
            Anim::TODAS
                .iter()
                .map(|a| todas.remove(a.nome()).expect("animação ausente no sprites.json"))
                .collect()
        });
        let i = Anim::TODAS.iter().position(|a| *a == self).unwrap();
        &fichas[i]
    }
}
