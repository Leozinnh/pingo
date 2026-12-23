//! O atalho de teclado que abre o painel de qualquer lugar do Windows.
//!
//! O Windows avisa a linha de execução que registrou o atalho; ela só existe com ele ligado.

use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::thread::JoinHandle;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, PostThreadMessageW, WM_HOTKEY, WM_QUIT};

use crate::painel::{self, Aba, Painel};

const NUMERO: i32 = 1;
/// Ctrl+Alt+P. O texto que a pessoa vê está em `painel/src/main.ts`.
const TECLA: u32 = b'P' as u32;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Situacao {
    Ligado,
    Desligado,
    /// Outro programa já usa a mesma combinação.
    Ocupado,
}

/// A linha de execução do atalho, enquanto ele estiver ligado.
#[derive(Default)]
pub struct Atalho(Mutex<Option<(u32, JoinHandle<()>)>>);

impl Atalho {
    fn linha(&self) -> MutexGuard<'_, Option<(u32, JoinHandle<()>)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Liga, se já não estiver ligado. `apertaram` roda a cada uso do atalho.
    pub fn ligar(&self, apertaram: impl Fn() + Send + 'static) {
        let mut linha = self.linha();
        if linha.is_some() {
            return;
        }
        let (avisar, esperar) = mpsc::channel();
        let nova = std::thread::spawn(move || unsafe {
            let teclas = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
            let conseguiu = RegisterHotKey(None, NUMERO, teclas, TECLA).is_ok();
            let _ = avisar.send(conseguiu.then(|| GetCurrentThreadId()));
            if !conseguiu {
                return;
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                if msg.message == WM_HOTKEY {
                    apertaram();
                }
            }
            let _ = UnregisterHotKey(None, NUMERO);
        });
        *linha = esperar.recv().ok().flatten().map(|id| (id, nova));
    }

    fn desligar(&self) {
        if let Some((id, linha)) = self.linha().take() {
            unsafe {
                let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
            }
            let _ = linha.join();
        }
    }
}

/// Liga o atalho, se a pessoa não o desligou no painel.
pub fn iniciar(programa: &AppHandle) {
    if programa.state::<Painel>().quer_atalho() {
        let abrir = programa.clone();
        programa.state::<Atalho>().ligar(move || painel::abrir(&abrir, Aba::Listas));
    }
}

#[tauri::command]
pub fn atalho(atalho: State<Atalho>, painel: State<Painel>) -> Situacao {
    match (atalho.linha().is_some(), painel.quer_atalho()) {
        (true, _) => Situacao::Ligado,
        (false, true) => Situacao::Ocupado,
        (false, false) => Situacao::Desligado,
    }
}

#[tauri::command]
pub fn ligar_atalho(programa: AppHandle, ligar: bool) -> Result<Situacao, String> {
    let painel = programa.state::<Painel>();
    let salvou = painel.escolheu_atalho(ligar);
    programa.state::<Atalho>().desligar();
    iniciar(&programa);
    salvou.map_err(|_| "o atalho mudou, mas só até o Pingo fechar: não consegui salvar a escolha")?;
    Ok(atalho(programa.state(), painel))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn com_a_combinacao_em_uso_fica_desligado_e_libera_ao_desligar() {
        let (primeiro, segundo) = (Atalho::default(), Atalho::default());
        primeiro.ligar(|| {});
        // Se um Pingo de verdade estiver aberto, nem o primeiro consegue; o segundo, nunca.
        let livre = primeiro.linha().is_some();
        segundo.ligar(|| {});
        assert!(segundo.linha().is_none());
        primeiro.desligar();
        segundo.ligar(|| {});
        assert_eq!(segundo.linha().is_some(), livre);
        segundo.desligar();
    }
}
