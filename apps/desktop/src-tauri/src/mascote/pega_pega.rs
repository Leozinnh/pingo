//! O pega-pega: a pessoa encosta o mouse no Pingo, e ele foge correndo ou em uma nuvem de fumaça.
//!
//! O ponteiro só é lido, nunca levado.

use super::brincadeiras::{Computador, Vigia};
use super::estado::{Acaso, Pingo};

/// Quantas vezes é preciso pegá-lo.
pub const VEZES: u32 = 3;
/// Segundos de jogo.
const PARTIDA: f64 = 40.0;
/// Segundos esperando alguém chegar perto pela primeira vez.
const ESPERA_ALGUEM: f64 = 14.0;
/// Segundos em que ele não pode ser pego, no começo e depois de reaparecer.
const TREGUA: f64 = 1.0;
/// Pixels, a 100% de escala, do meio do corpo ao ponteiro.
const PERTO: f64 = 190.0;
const CORRIDA: f64 = 460.0;
/// Encurralado, com menos que isto para correr, ele passa para o outro lado.
const ENCURRALADO: f64 = 150.0;

pub struct PegaPega {
    passou: f64,
    tregua: f64,
    pegadas: u32,
    /// Alguém já chegou perto.
    jogando: bool,
    vigia: Vigia,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Andamento {
    Jogando,
    /// Acabou, com quantas vezes ele foi pego. `None` se ninguém quis brincar.
    Acabou(Option<u32>),
    /// A pessoa voltou a trabalhar.
    Interrompido,
}

impl PegaPega {
    pub fn novo(pc: &impl Computador) -> PegaPega {
        PegaPega { passou: 0.0, tregua: TREGUA, pegadas: 0, jogando: false, vigia: Vigia::novo(pc) }
    }

    pub fn tique(
        &mut self,
        dt: f64,
        pingo: &mut Pingo,
        acaso: &mut Acaso,
        pc: &impl Computador,
    ) -> Andamento {
        self.passou += dt;
        let (mundo, x) = (*pingo.mundo(), pingo.cena().x);
        let e = mundo.escala;
        if self.vigia.olhar(dt, e, pc).ocupado {
            return Andamento::Interrompido;
        }
        // No meio da fumaça não há quem pegar.
        if pingo.atuando() {
            return Andamento::Jogando;
        }
        self.tregua -= dt;
        if self.passou > PARTIDA || (!self.jogando && self.passou > ESPERA_ALGUEM) {
            return Andamento::Acabou(self.jogando.then_some(self.pegadas));
        }
        let (mx, my) = (pc.mouse().0 as f64, pc.mouse().1 as f64);
        let pes = pingo.cena().y;
        let encostou = (mx - x).abs() < 42.0 * e && my < pes && my > pes - 128.0 * e;
        if encostou && self.tregua <= 0.0 {
            self.jogando = true;
            self.pegadas += 1;
            if self.pegadas == VEZES {
                return Andamento::Acabou(Some(VEZES));
            }
            pingo.sumir_em_fumaca(Some((longe_do_mouse(mx, pingo, acaso), mundo.chao)));
            self.tregua = TREGUA;
            return Andamento::Jogando;
        }
        if f64::hypot(mx - x, my - (pes - 64.0 * e)) > PERTO * e {
            return Andamento::Jogando;
        }
        self.jogando = true;
        if pingo.sentado() {
            pingo.preparar();
        } else if pingo.livre() || pingo.chegou() {
            let (min, max) = pingo.alcance();
            let direita = if mx < x { max - x > ENCURRALADO * e } else { x - min <= ENCURRALADO * e };
            pingo.correr_ate(x + if direita { CORRIDA } else { -CORRIDA } * e);
        }
        Andamento::Jogando
    }
}

/// Um ponto do chão na metade da tela em que o mouse não está.
fn longe_do_mouse(mx: f64, pingo: &Pingo, acaso: &mut Acaso) -> f64 {
    let (min, max) = pingo.alcance();
    let quanto = acaso.entre(0.05, 0.4) * (max - min);
    if mx > (min + max) / 2.0 { min + quanto } else { max - quanto }
}
