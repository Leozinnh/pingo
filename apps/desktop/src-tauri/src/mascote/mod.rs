//! O Pingo na área de trabalho.
//!
//! `estado` decide o que ele faz, `sprites` prepara as imagens, `ritmo` escolhe os quadros
//! por segundo, `tela_cheia` percebe vídeos e jogos e `janela` mostra tudo na tela.

mod ajustes;
mod estado;
mod fichas;
mod janela;
mod menu;
mod ritmo;
mod sprites;
mod tela;
mod tela_cheia;

pub use janela::{Controle, iniciar};
