//! O Pingo na área de trabalho.
//!
//! `estado` decide o que ele faz, `sprites` prepara as imagens, `ritmo` escolhe os quadros
//! por segundo, `tela_cheia` percebe vídeos e jogos e `janela` mostra tudo na tela.
//! `brincadeiras` escolhe o que ele apronta, `maos` faz e `balao` mostra o que ele fala.
//! `programador` percebe os editores de código abertos.

mod ajustes;
mod balao;
mod brincadeiras;
mod estado;
mod fichas;
mod janela;
mod janelas;
mod maos;
mod menu;
mod pega_pega;
mod piadas;
mod programador;
mod ritmo;
mod roupas;
mod sprites;
mod tela;
mod tela_cheia;
mod travessuras;

pub use brincadeiras::Tipo as Brincadeira;
pub use fichas::{Anim, Lado};
pub use janela::{Controle, Pedido, Situacao, a_vista, iniciar};
pub use maos::{ausente, listar as janelas_abertas, sem_uso, tela_bloqueada, ultimo_uso};
pub use menu::{
    Area, CONTORNO, Cor, FUNDO_ALTO, FUNDO_BAIXO, Pincel, ROXO, TEXTO, TEXTO_FRACO, cor_da_luz, fonte,
};
pub use roupas::{Roupa, atual as roupa, vestir};
pub use sprites::{Folha, cores_de_hacker, cores_rgb};
pub use tela::Tela;
pub use tela_cheia::monitores as telas_cheias;
pub use travessuras::Travessura;
