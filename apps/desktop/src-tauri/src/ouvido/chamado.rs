//! Percebe "ei Pingo" com o reconhecedor de voz que já vem no Windows, sem internet.
//!
//! Ele só conhece essas duas palavras: o resto da conversa não vira texto aqui.

use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use windows::Win32::Foundation::{E_NOTIMPL, E_POINTER, HANDLE, S_FALSE, S_OK};
use windows::Win32::Media::Speech::{
    ISpObjectToken, ISpRecoContext, ISpRecoGrammar, ISpRecoResult, ISpRecognizer, ISpStream, SPEVENT,
    SPRAF_Active, SPRAF_TopLevel, SPRS_ACTIVE, SPRST_ACTIVE, SPRST_INACTIVE, SPSTATEHANDLE, SPWT_LEXICAL,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, ISequentialStream, ISequentialStream_Impl,
    IStream, IStream_Impl, LOCKTYPE, STATFLAG, STATSTG, STGC, STREAM_SEEK, STREAM_SEEK_CUR,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
};
use windows::core::{GUID, HRESULT, HSTRING, PCWSTR, PWSTR, Ref, Result, implement, w};

use super::microfone::FORMATO;

// O reconhecedor novo do Windows (OneCore). O antigo, do Painel de Controle, não tem português.
const RECONHECEDOR: GUID = GUID::from_u128(0x8a44ffb7_8140_432f_bec5_1b5ff725bac8);
const FICHA: GUID = GUID::from_u128(0x9ff65b15_f7b4_4858_bfe6_db2083dedf68);
const SOM: GUID = GUID::from_u128(0x0dd1b55e_2eb8_42e2_b8d0_f11594a29477);
/// `SPDFID_WaveFormatEx`: o som vem no formato de `WAVEFORMATEX`.
const EM_ONDA: GUID = GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c);
const IDIOMAS: PCWSTR = w!("SOFTWARE\\Microsoft\\Speech_OneCore\\Recognizers\\Tokens");
/// Português do Brasil.
const PT_BR: u16 = 0x0416;
const SPEI_RECOGNITION: i32 = 38;
/// Os acontecimentos que se quer receber. Os dois últimos bits o Windows sempre exige.
const INTERESSE: u64 = 1 << SPEI_RECOGNITION | 1 << 30 | 1 << 33;

// "ô pingo" saiu: curto demais, casava com qualquer vogal solta e disparava sozinho.
const FRASES: [&str; 2] = ["ei pingo", "oi pingo"];
/// Nas medições, quem chamou ficou acima de 0,85 e quem não chamou, abaixo de 0,4.
/// Em 0,8 corta quase todo disparo à toa sem perder quem chama de verdade.
const CERTEZA: f32 = 0.8;

/// Onde "ei Pingo" foi dito, em amostras desde o começo do que foi enviado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trecho {
    pub inicio: u64,
    pub fim: u64,
}

pub struct Chamado {
    reconhecedor: ISpRecognizer,
    contexto: ISpRecoContext,
    _gramatica: ISpRecoGrammar,
    fila: Arc<Fila>,
}

impl Chamado {
    /// Falha se o Windows não tiver o reconhecimento de fala em português.
    pub fn novo() -> Result<Chamado> {
        let ficha = idioma().ok_or_else(|| windows::core::Error::from(E_NOTIMPL))?;
        let fila = Arc::new(Fila::default());
        unsafe {
            let reconhecedor: ISpRecognizer = CoCreateInstance(&RECONHECEDOR, None, CLSCTX_INPROC_SERVER)?;
            let pt: ISpObjectToken = CoCreateInstance(&FICHA, None, CLSCTX_INPROC_SERVER)?;
            pt.SetId(PCWSTR::null(), &HSTRING::from(ficha), false)?;
            reconhecedor.SetRecognizer(&pt)?;
            let som: ISpStream = CoCreateInstance(&SOM, None, CLSCTX_INPROC_SERVER)?;
            let fluxo: IStream = Som { fila: fila.clone() }.into();
            som.SetBaseStream(&fluxo, &EM_ONDA, &FORMATO)?;
            reconhecedor.SetInput(&som, true)?;
            let contexto = reconhecedor.CreateRecoContext()?;
            contexto.SetNotifyWin32Event()?;
            contexto.SetInterest(INTERESSE, INTERESSE)?;
            let gramatica = contexto.CreateGrammar(1)?;
            gramatica.ResetGrammar(PT_BR)?;
            let mut comeco = SPSTATEHANDLE::default();
            let regra = (SPRAF_TopLevel.0 | SPRAF_Active.0) as u32;
            gramatica.GetRule(w!("chamado"), 1, regra, true, &mut comeco)?;
            let mut dito = SPSTATEHANDLE::default();
            gramatica.CreateNewState(comeco, &mut dito)?;
            let nada = std::ptr::null();
            for frase in FRASES {
                let frase = HSTRING::from(frase);
                gramatica.AddWordTransition(comeco, dito, &frase, w!(" "), SPWT_LEXICAL, 1.0, nada)?;
            }
            // Ir para o estado nulo encerra a frase.
            let fim = SPSTATEHANDLE::default();
            gramatica.AddWordTransition(dito, fim, None, None, SPWT_LEXICAL, 1.0, nada)?;
            gramatica.Commit(0)?;
            gramatica.SetRuleIdState(1, SPRS_ACTIVE)?;
            // Com isto ele começa a pedir o som.
            reconhecedor.SetRecoState(SPRST_ACTIVE)?;
            Ok(Chamado { reconhecedor, contexto, _gramatica: gramatica, fila })
        }
    }

    /// O Windows avisa aqui quando há algo em `chamaram`.
    pub fn avisos(&self) -> HANDLE {
        unsafe { self.contexto.GetNotifyEventHandle() }
    }

    pub fn ouvir(&self, amostras: &[i16]) {
        let mut dentro = self.fila.dentro();
        dentro.bytes.extend(amostras.iter().flat_map(|a| a.to_le_bytes()));
        self.fila.chegou.notify_all();
    }

    /// O último "ei Pingo" percebido desde a pergunta anterior.
    pub fn chamaram(&self) -> Option<Trecho> {
        let mut ultimo = None;
        loop {
            let mut evento = SPEVENT::default();
            let mut quantos = 0;
            let lido = unsafe { self.contexto.GetEvents(1, &mut evento, &mut quantos) };
            if lido.is_err() || quantos == 0 {
                return ultimo;
            }
            if evento._bitfield & 0xffff == SPEI_RECOGNITION {
                // SAFETY: neste acontecimento o `lParam` é um `ISpRecoResult`, e passa a ser nosso.
                let resultado: ISpRecoResult = unsafe { std::mem::transmute(evento.lParam.0) };
                ultimo = unsafe { trecho(&resultado) }.or(ultimo);
            }
        }
    }
}

impl Drop for Chamado {
    fn drop(&mut self) {
        // Primeiro acaba o som, ou o Windows esperaria por ele para sempre.
        self.fila.dentro().acabou = true;
        self.fila.chegou.notify_all();
        unsafe {
            let _ = self.reconhecedor.SetRecoState(SPRST_INACTIVE);
        }
    }
}

/// De onde até onde vai a frase, se ele tiver certeza dela.
unsafe fn trecho(resultado: &ISpRecoResult) -> Option<Trecho> {
    unsafe {
        let frase = resultado.GetPhrase().ok()?;
        let base = &(*frase).Base;
        let certo = base.Rule.SREngineConfidence >= CERTEZA;
        let inicio = base.ullAudioStreamPosition / 2;
        let fim = inicio + base.ulAudioSizeBytes as u64 / 2;
        CoTaskMemFree(Some(frase as *const c_void));
        certo.then_some(Trecho { inicio, fim })
    }
}

/// O reconhecedor de português, se o Windows o tiver instalado.
fn idioma() -> Option<String> {
    unsafe {
        let mut chave = HKEY::default();
        RegOpenKeyExW(HKEY_LOCAL_MACHINE, IDIOMAS, None, KEY_READ, &mut chave).ok().ok()?;
        let mut achado = None;
        for i in 0.. {
            let mut nome = [0u16; 256];
            let mut tamanho = nome.len() as u32;
            let destino = Some(PWSTR(nome.as_mut_ptr()));
            if RegEnumKeyExW(chave, i, destino, &mut tamanho, None, None, None, None).is_err() {
                break;
            }
            let nome = String::from_utf16_lossy(&nome[..tamanho as usize]);
            if nome.starts_with(&format!("MS-{PT_BR}-")) {
                achado = Some(format!("HKEY_LOCAL_MACHINE\\{}\\{nome}", IDIOMAS.to_string().ok()?));
                break;
            }
        }
        let _ = RegCloseKey(chave);
        achado
    }
}

pub fn tem_portugues() -> bool {
    idioma().is_some()
}

/// O caminho do som entre o microfone e o reconhecedor.
#[derive(Default)]
struct Fila {
    dentro: Mutex<Dentro>,
    chegou: Condvar,
}

#[derive(Default)]
struct Dentro {
    bytes: VecDeque<u8>,
    /// Quantos bytes o reconhecedor já levou.
    lidos: u64,
    acabou: bool,
}

impl Fila {
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.dentro.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Para o reconhecedor, um arquivo de som que vai crescendo: ler espera o som chegar.
#[implement(IStream, ISequentialStream)]
struct Som {
    fila: Arc<Fila>,
}

impl ISequentialStream_Impl for Som_Impl {
    fn Read(&self, destino: *mut c_void, quantos: u32, lidos: *mut u32) -> HRESULT {
        if destino.is_null() {
            return E_POINTER;
        }
        let quer = quantos as usize;
        let mut dentro = self.fila.dentro();
        // Entregar menos que o pedido quer dizer que o som acabou.
        while dentro.bytes.len() < quer && !dentro.acabou {
            dentro = self.fila.chegou.wait(dentro).unwrap_or_else(PoisonError::into_inner);
        }
        // Depois do fim, o que sobrou não interessa a ninguém.
        let vai = if dentro.acabou { 0 } else { quer };
        // SAFETY: quem chama garante `quantos` bytes em `destino`.
        let destino = unsafe { std::slice::from_raw_parts_mut(destino.cast::<u8>(), vai) };
        for (para, byte) in destino.iter_mut().zip(dentro.bytes.drain(..vai)) {
            *para = byte;
        }
        dentro.lidos += vai as u64;
        if !lidos.is_null() {
            unsafe { *lidos = vai as u32 };
        }
        if vai == quer { S_OK } else { S_FALSE }
    }

    fn Write(&self, _: *const c_void, _: u32, _: *mut u32) -> HRESULT {
        E_NOTIMPL
    }
}

impl IStream_Impl for Som_Impl {
    fn Seek(&self, quanto: i64, de: STREAM_SEEK, posicao: *mut u64) -> Result<()> {
        // Só serve para perguntar onde está.
        if de != STREAM_SEEK_CUR || quanto != 0 {
            return Err(E_NOTIMPL.into());
        }
        if !posicao.is_null() {
            unsafe { *posicao = self.fila.dentro().lidos };
        }
        Ok(())
    }

    fn SetSize(&self, _: u64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn CopyTo(&self, _: Ref<IStream>, _: u64, _: *mut u64, _: *mut u64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Commit(&self, _: &STGC) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Revert(&self) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn LockRegion(&self, _: u64, _: u64, _: &LOCKTYPE) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn UnlockRegion(&self, _: u64, _: u64, _: u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Stat(&self, _: *mut STATSTG, _: &STATFLAG) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Clone(&self) -> Result<IStream> {
        Err(E_NOTIMPL.into())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    /// Precisa de `PINGO_SONS`, uma pasta com `.raw` de 16 kHz: os que terminam em 3 e 4 não chamam.
    #[test]
    #[ignore = "precisa de gravações"]
    fn percebe_quem_chamou_no_ritmo_da_fala() {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.unwrap();
        let mut arquivos: Vec<_> = std::fs::read_dir(std::env::var("PINGO_SONS").unwrap())
            .unwrap()
            .map(|a| a.unwrap().path())
            .filter(|a| a.extension().is_some_and(|e| e == "raw"))
            .collect();
        arquivos.sort();
        let chamado = Chamado::novo().unwrap();
        let (mut enviadas, mut erros) = (0u64, 0);
        for arquivo in arquivos {
            let bytes = std::fs::read(&arquivo).unwrap();
            let mut som: Vec<i16> = bytes.as_chunks().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
            som.extend([0; 32_000]);
            let (inicio, relogio) = (enviadas, Instant::now());
            let mut achou = None;
            for (i, bloco) in som.chunks(1600).enumerate() {
                chamado.ouvir(bloco);
                enviadas += bloco.len() as u64;
                std::thread::sleep(
                    Duration::from_millis(100 * (i as u64 + 1)).saturating_sub(relogio.elapsed()),
                );
                if let Some(t) = chamado.chamaram() {
                    achou = Some((
                        (t.inicio as i64 - inicio as i64) as f64 / 16e3,
                        (t.fim as i64 - inicio as i64) as f64 / 16e3,
                        relogio.elapsed().as_secs_f64(),
                    ));
                }
            }
            let nome = arquivo.file_stem().unwrap().to_string_lossy().into_owned();
            let devia = !nome.ends_with(['3', '4']);
            erros += (achou.is_some() != devia) as u32;
            println!("{nome}: {achou:.2?} de {:.1} s", som.len() as f64 / 16e3);
        }
        assert_eq!(erros, 0);
    }
}
