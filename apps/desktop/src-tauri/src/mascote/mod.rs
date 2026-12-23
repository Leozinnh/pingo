//! O Pingo na área de trabalho.
//!
//! `estado` decide o que ele faz, `sprites` prepara as imagens e `janela` mostra na tela.

mod ajustes;
mod estado;
mod fichas;
mod janela;
mod menu;
mod sprites;

pub use janela::{Controle, iniciar};
