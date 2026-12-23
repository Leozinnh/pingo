//! O Pingo na área de trabalho.
//!
//! `estado` decide o que ele faz, `sprites` prepara as imagens, `ritmo` escolhe os quadros
//! por segundo, `tela_cheia` percebe vídeos e jogos e `janela` mostra tudo na tela.
//! `brincadeiras` escolhe o que ele apronta, `maos` faz e `balao` mostra o que ele fala.

mod ajustes;
mod balao;
mod brincadeiras;
mod estado;
mod fichas;
mod janela;
mod maos;
mod menu;
mod piadas;
mod ritmo;
mod sprites;
mod tela;
mod tela_cheia;

pub use janela::{Controle, Pedido, iniciar};
