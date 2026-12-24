//! A voz do Pingo: falas curtas já gravadas, guardadas no próprio programa.
//!
//! Só fala com "Falar em voz alta" ligado no menu.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FLAGS, SND_MEMORY, SND_NODEFAULT, SND_SYNC};
use windows::core::PCWSTR;

#[derive(Clone, Copy, Debug)]
pub enum Fala {
    Oi,
    Pronto,
    Anotado,
    Agenda,
    Desfeito,
    NaoEntendi,
    FaltouODia,
    Falhou,
    Compromisso,
    /// O computador está no limite.
    Socorro,
    /// Antes de rodar um comando.
    Posso,
    Limpo,
    Abracadabra,
    Hackeando,
    /// Depois do modo hacker.
    Zoeira,
    Descanso,
    Volta,
}

impl Fala {
    /// Um WAV em ADPCM, que o próprio Windows sabe tocar.
    fn som(self) -> &'static [u8] {
        match self {
            Fala::Oi => include_bytes!("../sons/oi.wav"),
            Fala::Pronto => include_bytes!("../sons/pronto.wav"),
            Fala::Anotado => include_bytes!("../sons/anotado.wav"),
            Fala::Agenda => include_bytes!("../sons/agenda.wav"),
            Fala::Desfeito => include_bytes!("../sons/desfeito.wav"),
            Fala::NaoEntendi => include_bytes!("../sons/nao-entendi.wav"),
            Fala::FaltouODia => include_bytes!("../sons/faltou-o-dia.wav"),
            Fala::Falhou => include_bytes!("../sons/falhou.wav"),
            Fala::Compromisso => include_bytes!("../sons/compromisso.wav"),
            Fala::Socorro => include_bytes!("../sons/socorro.wav"),
            Fala::Posso => include_bytes!("../sons/posso.wav"),
            Fala::Limpo => include_bytes!("../sons/limpo.wav"),
            Fala::Abracadabra => include_bytes!("../sons/abracadabra.wav"),
            Fala::Hackeando => include_bytes!("../sons/hackeando.wav"),
            Fala::Zoeira => include_bytes!("../sons/zoeira.wav"),
            Fala::Descanso => include_bytes!("../sons/descanso.wav"),
            Fala::Volta => include_bytes!("../sons/volta.wav"),
        }
    }
}

static LIGADA: AtomicBool = AtomicBool::new(false);

pub fn ligar(ligada: bool) {
    LIGADA.store(ligada, Ordering::Relaxed);
}

/// Começa a falar e volta na hora. Uma fala nova interrompe a anterior.
pub fn falar(fala: Fala) {
    tocar(fala, SND_ASYNC);
}

/// Fala e só volta no fim, para o microfone não ouvir o próprio Pingo.
pub fn falar_ate_o_fim(fala: Fala) {
    tocar(fala, SND_SYNC);
}

fn tocar(fala: Fala, como: SND_FLAGS) {
    if !LIGADA.load(Ordering::Relaxed) {
        return;
    }
    // SAFETY: com `SND_MEMORY` o endereço é o do som, que vive enquanto o programa viver.
    let _ =
        unsafe { PlaySoundW(PCWSTR(fala.som().as_ptr().cast()), None, SND_MEMORY | SND_NODEFAULT | como) };
}
