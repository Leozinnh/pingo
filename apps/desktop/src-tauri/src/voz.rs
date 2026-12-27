//! A voz do Pingo: falas curtas já gravadas, guardadas no próprio programa.
//!
//! Só fala com "Falar em voz alta" ligado no menu.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FLAGS, SND_MEMORY, SND_NODEFAULT, SND_SYNC};
use windows::core::PCWSTR;

#[derive(Clone, Copy, Debug, PartialEq)]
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
    Descanso,
    Volta,
    BomDia,
    /// O mesmo que `BomDia`, a qualquer hora.
    SeuDia,
    BoaNoite,
    /// Chegou a hora marcada.
    Lembrete,
    SiteFora,
    SiteVoltou,
    Parabens,
    Natal,
    Junina,
    /// Deploy na sexta-feira.
    Sexta,
    /// O build ou os testes deram certo.
    Terminou,
    Quebrou,
    /// O Pingo de um amigo chegou.
    Visita,
    /// Uma chave está indo para o commit.
    Segredo,
    /// Um PR espera a revisão da pessoa.
    Revisao,
    // Uma para cada surto em tela cheia.
    Forca,
    Conflito,
    DeNovo,
    Compilou,
    Madrugada,
    Internet,
    Sextou,
    /// Só o balão, sem voz.
    Nenhuma,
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
            Fala::Descanso => include_bytes!("../sons/descanso.wav"),
            Fala::Volta => include_bytes!("../sons/volta.wav"),
            Fala::BomDia => include_bytes!("../sons/bom-dia.wav"),
            Fala::SeuDia => include_bytes!("../sons/seu-dia.wav"),
            Fala::BoaNoite => include_bytes!("../sons/boa-noite.wav"),
            Fala::Lembrete => include_bytes!("../sons/lembrete.wav"),
            Fala::SiteFora => include_bytes!("../sons/site-fora.wav"),
            Fala::SiteVoltou => include_bytes!("../sons/site-voltou.wav"),
            Fala::Parabens => include_bytes!("../sons/parabens.wav"),
            Fala::Natal => include_bytes!("../sons/natal.wav"),
            Fala::Junina => include_bytes!("../sons/junina.wav"),
            Fala::Sexta => include_bytes!("../sons/sexta.wav"),
            Fala::Terminou => include_bytes!("../sons/terminou.wav"),
            Fala::Quebrou => include_bytes!("../sons/quebrou.wav"),
            Fala::Visita => include_bytes!("../sons/visita.wav"),
            Fala::Segredo => include_bytes!("../sons/segredo.wav"),
            Fala::Revisao => include_bytes!("../sons/revisao.wav"),
            Fala::Forca => include_bytes!("../sons/forca.wav"),
            Fala::Conflito => include_bytes!("../sons/conflito.wav"),
            Fala::DeNovo => include_bytes!("../sons/denovo.wav"),
            Fala::Compilou => include_bytes!("../sons/compilou.wav"),
            Fala::Madrugada => include_bytes!("../sons/madrugada.wav"),
            Fala::Internet => include_bytes!("../sons/internet.wav"),
            Fala::Sextou => include_bytes!("../sons/sextou.wav"),
            Fala::Nenhuma => &[],
        }
    }
}

static LIGADA: AtomicBool = AtomicBool::new(false);
/// Quando acaba a fala que está tocando.
static ATE: Mutex<Option<Instant>> = Mutex::new(None);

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

/// Está falando em voz alta agora.
pub fn falando() -> bool {
    ATE.lock().unwrap_or_else(PoisonError::into_inner).is_some_and(|ate| Instant::now() < ate)
}

/// Quanto dura um WAV: o tamanho dele dividido pelos bytes por segundo, que ficam no byte 28.
fn duracao(som: &[u8]) -> Duration {
    let por_segundo = u32::from_le_bytes([som[28], som[29], som[30], som[31]]);
    Duration::from_secs_f64(som.len() as f64 / por_segundo.max(1) as f64)
}

fn tocar(fala: Fala, como: SND_FLAGS) {
    if fala == Fala::Nenhuma || !LIGADA.load(Ordering::Relaxed) {
        return;
    }
    *ATE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now() + duracao(fala.som()));
    // SAFETY: com `SND_MEMORY` o endereço é o do som, que vive enquanto o programa viver.
    let _ =
        unsafe { PlaySoundW(PCWSTR(fala.som().as_ptr().cast()), None, SND_MEMORY | SND_NODEFAULT | como) };
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sabe_quanto_dura_cada_fala() {
        for fala in [Fala::Oi, Fala::Pronto, Fala::Abracadabra, Fala::Compromisso, Fala::Volta] {
            let dura = duracao(fala.som()).as_secs_f64();
            assert!((0.4..8.0).contains(&dura), "{fala:?}: {dura}");
        }
    }
}
