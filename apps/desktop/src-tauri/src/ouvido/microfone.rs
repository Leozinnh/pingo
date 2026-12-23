//! O som do microfone padrão do Windows, em blocos curtos.

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::{
    CALLBACK_EVENT, HWAVEIN, WAVE_FORMAT_PCM, WAVE_MAPPER, WAVEFORMATEX, WAVEHDR, WHDR_DONE, waveInAddBuffer,
    waveInClose, waveInOpen, waveInPrepareHeader, waveInReset, waveInStart, waveInUnprepareHeader,
};
use windows::Win32::System::Threading::CreateEventW;

/// Amostras por segundo. É o que o reconhecedor do Windows e o Whisper esperam.
pub const TAXA: usize = 16_000;
/// Amostras em cada bloco: um décimo de segundo.
pub const BLOCO: usize = TAXA / 10;
/// Os blocos à espera de som. O Windows guarda este tanto se o Pingo se atrasar.
const BLOCOS: usize = 10;
const CABECALHO: u32 = size_of::<WAVEHDR>() as u32;

/// Um canal de números de 16 bits.
pub const FORMATO: WAVEFORMATEX = WAVEFORMATEX {
    wFormatTag: WAVE_FORMAT_PCM as u16,
    nChannels: 1,
    nSamplesPerSec: TAXA as u32,
    nAvgBytesPerSec: TAXA as u32 * 2,
    nBlockAlign: 2,
    wBitsPerSample: 16,
    cbSize: 0,
};

pub struct Microfone {
    entrada: HWAVEIN,
    /// O Windows avisa aqui quando enche um bloco.
    chegou: HANDLE,
    // O Windows guarda os endereços dos dois, por isso eles não mudam de lugar.
    cabecalhos: Box<[WAVEHDR]>,
    _amostras: Box<[[i16; BLOCO]]>,
    proximo: usize,
}

impl Microfone {
    /// `None` se não houver microfone, se ele estiver em uso exclusivo ou se o Windows não deixar.
    pub fn abrir() -> Option<Microfone> {
        // Para testar com um som gravado, sem usar o microfone de quem programa.
        #[cfg(debug_assertions)]
        if let Some(outro) = std::env::var("PINGO_MICROFONE").ok().and_then(|numero| numero.parse().ok()) {
            return Microfone::abrir_este(outro);
        }
        Microfone::abrir_este(WAVE_MAPPER)
    }

    fn abrir_este(aparelho: u32) -> Option<Microfone> {
        unsafe {
            let chegou = CreateEventW(None, false, false, None).ok()?;
            let mut entrada = HWAVEIN::default();
            let aviso = Some(chegou.0 as usize);
            if waveInOpen(Some(&mut entrada), aparelho, &FORMATO, aviso, None, CALLBACK_EVENT) != 0 {
                let _ = CloseHandle(chegou);
                return None;
            }
            let mut amostras = vec![[0i16; BLOCO]; BLOCOS].into_boxed_slice();
            let cabecalhos = amostras
                .iter_mut()
                .map(|bloco| WAVEHDR {
                    lpData: windows::core::PSTR(bloco.as_mut_ptr().cast()),
                    dwBufferLength: size_of_val(bloco) as u32,
                    ..Default::default()
                })
                .collect();
            let mut microfone = Microfone { entrada, chegou, cabecalhos, _amostras: amostras, proximo: 0 };
            for cabecalho in &mut microfone.cabecalhos {
                if waveInPrepareHeader(entrada, cabecalho, CABECALHO) != 0
                    || waveInAddBuffer(entrada, cabecalho, CABECALHO) != 0
                {
                    return None;
                }
            }
            (waveInStart(entrada) == 0).then_some(microfone)
        }
    }

    pub fn chegou(&self) -> HANDLE {
        self.chegou
    }

    /// Entrega os blocos que já encheram, do mais antigo para o mais novo. Responde quantos foram.
    pub fn ler(&mut self, mut usar: impl FnMut(&[i16])) -> usize {
        let mut quantos = 0;
        // No máximo uma volta: quem se atrasou muito não fica preso aqui.
        while quantos < BLOCOS {
            let cabecalho = &raw mut self.cabecalhos[self.proximo];
            // SAFETY: o Windows muda o cabeçalho por fora, por isso a leitura não pode ser guardada.
            // Com `WHDR_DONE` ele já largou o bloco, até o `waveInAddBuffer`.
            unsafe {
                if (&raw const (*cabecalho).dwFlags).read_volatile() & WHDR_DONE == 0 {
                    break;
                }
                let gravadas = (*cabecalho).dwBytesRecorded as usize / 2;
                usar(std::slice::from_raw_parts((*cabecalho).lpData.0.cast::<i16>(), gravadas));
                waveInAddBuffer(self.entrada, cabecalho, CABECALHO);
            }
            self.proximo = (self.proximo + 1) % BLOCOS;
            quantos += 1;
        }
        quantos
    }
}

impl Drop for Microfone {
    fn drop(&mut self) {
        unsafe {
            waveInReset(self.entrada);
            for cabecalho in &mut self.cabecalhos {
                waveInUnprepareHeader(self.entrada, cabecalho, CABECALHO);
            }
            waveInClose(self.entrada);
            let _ = CloseHandle(self.chegou);
        }
    }
}
