//! O som do microfone padrão do Windows, em blocos curtos.
//!
//! O microfone é dos outros programas também. Por isso ele é aberto pelo WASAPI, compartilhado: se
//! um jogo ou uma chamada pedir o microfone só para si, o Windows tira do Pingo na hora, e ele
//! espera devolverem. O jeito antigo (`waveIn`) tentava pegar de volta, e travava o outro programa.

use std::ptr::null_mut;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_E_DEVICE_IN_USE, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
    MMDeviceEnumerator, WAVE_FORMAT_PCM, WAVEFORMATEX, eCapture, eCommunications,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::Threading::CreateEventW;
use windows::core::{PCWSTR, Result};

/// Amostras por segundo. É o que o reconhecedor do Windows e o Whisper esperam.
pub const TAXA: usize = 16_000;
/// Amostras em cada bloco: um décimo de segundo.
pub const BLOCO: usize = TAXA / 10;
/// O som que o Windows guarda se o Pingo se atrasar: um segundo, em centésimos de microssegundo.
const FOLGA: i64 = 10_000_000;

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Falta {
    /// Outro programa está com o microfone só para ele.
    Emprestado,
    /// Não há microfone, ou o Windows não deixa usar.
    SemMicrofone,
}

/// O microfone aberto. Exige o COM iniciado na linha de execução.
pub struct Microfone {
    cliente: IAudioClient,
    captura: IAudioCaptureClient,
    /// O Windows avisa aqui quando chega som.
    chegou: Sinal,
    /// Qual aparelho é este, para perceber quando a pessoa escolhe outro.
    nome: String,
    /// O bloco que ainda está enchendo.
    bloco: Vec<i16>,
}

struct Sinal(HANDLE);

impl Drop for Sinal {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

impl Microfone {
    pub fn abrir() -> std::result::Result<Microfone, Falta> {
        unsafe { Microfone::abrir_padrao() }.map_err(|erro| {
            if erro.code() == AUDCLNT_E_DEVICE_IN_USE { Falta::Emprestado } else { Falta::SemMicrofone }
        })
    }

    unsafe fn abrir_padrao() -> Result<Microfone> {
        unsafe {
            let nome = padrao()?;
            let aparelhos: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let texto: Vec<u16> = nome.encode_utf16().chain([0]).collect();
            let cliente: IAudioClient =
                aparelhos.GetDevice(PCWSTR(texto.as_ptr()))?.Activate(CLSCTX_ALL, None)?;
            // O Windows converte do formato do aparelho para o nosso.
            let jeito = AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            cliente.Initialize(AUDCLNT_SHAREMODE_SHARED, jeito, FOLGA, 0, &FORMATO, None)?;
            let chegou = Sinal(CreateEventW(None, false, false, None)?);
            cliente.SetEventHandle(chegou.0)?;
            let captura = cliente.GetService()?;
            cliente.Start()?;
            Ok(Microfone { cliente, captura, chegou, nome, bloco: Vec::with_capacity(BLOCO) })
        }
    }

    pub fn chegou(&self) -> HANDLE {
        self.chegou.0
    }

    /// A pessoa escolheu outro microfone no Windows.
    pub fn trocaram(&self) -> bool {
        unsafe { padrao() }.is_ok_and(|nome| nome != self.nome)
    }

    /// Entrega os blocos que já encheram, do mais antigo para o mais novo. Responde se veio som.
    /// Dá erro se outro programa ficou com o microfone ou se ele foi desligado.
    pub fn ler(&mut self, mut usar: impl FnMut(&[i16])) -> Result<bool> {
        let mut veio = false;
        // SAFETY: o endereço vale até o `ReleaseBuffer`, com `quantas` amostras de 16 bits.
        unsafe {
            while self.captura.GetNextPacketSize()? > 0 {
                let (mut dados, mut quantas, mut marcas) = (null_mut(), 0, 0);
                self.captura.GetBuffer(&mut dados, &mut quantas, &mut marcas, None, None)?;
                let mudo = marcas & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                for i in 0..quantas as usize {
                    self.bloco.push(if mudo { 0 } else { dados.cast::<i16>().add(i).read_unaligned() });
                    if self.bloco.len() == BLOCO {
                        #[cfg(debug_assertions)]
                        tocar_gravacao(&mut self.bloco);
                        usar(&self.bloco);
                        self.bloco.clear();
                    }
                }
                self.captura.ReleaseBuffer(quantas)?;
                veio |= quantas > 0;
            }
        }
        Ok(veio)
    }
}

impl Drop for Microfone {
    fn drop(&mut self) {
        unsafe {
            let _ = self.cliente.Stop();
        }
    }
}

/// `PINGO_GRAVACAO=frase.wav` faz de conta que a pessoa disse aquilo, uma vez, 3 segundos depois de
/// abrir o microfone. O som é de 16 kHz, um canal.
#[cfg(debug_assertions)]
fn tocar_gravacao(bloco: &mut [i16]) {
    use std::sync::{Mutex, OnceLock};
    static SOM: OnceLock<Option<Mutex<std::vec::IntoIter<i16>>>> = OnceLock::new();
    let som = SOM.get_or_init(|| {
        let wav = std::fs::read(std::env::var("PINGO_GRAVACAO").ok()?).ok()?;
        let mut som = vec![0; TAXA * 3];
        som.extend(wav.get(44..)?.as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)));
        Some(Mutex::new(som.into_iter()))
    });
    let Some(som) = som else { return };
    if let Ok(mut som) = som.lock() {
        bloco.fill_with(|| som.next().unwrap_or(0));
    }
}

/// O microfone de comunicação do Windows neste momento. É o aparelho que o Windows reserva para voz
/// e chamadas — onde os headsets costumam entrar — e o mesmo que os navegadores usam para gravar.
/// Com o padrão comum (eConsole), uns headsets ficavam de fora e o Pingo abria um aparelho que só
/// entregava silêncio, mesmo aparecendo como "em uso" no Windows.
unsafe fn padrao() -> Result<String> {
    // Para testar com um som gravado, sem usar o microfone de quem programa.
    #[cfg(debug_assertions)]
    if let Ok(nome) = std::env::var("PINGO_MICROFONE") {
        return Ok(nome);
    }
    unsafe {
        let aparelhos: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let nome = aparelhos.GetDefaultAudioEndpoint(eCapture, eCommunications)?.GetId()?;
        let texto = String::from_utf16_lossy(nome.as_wide());
        CoTaskMemFree(Some(nome.0.cast()));
        Ok(texto)
    }
}
