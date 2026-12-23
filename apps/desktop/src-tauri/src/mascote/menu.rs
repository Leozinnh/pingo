//! O menu do botão direito, no Pingo e no ícone ao lado do relógio.

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetForegroundWindow, HMENU, MF_CHECKED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, WM_NULL,
};
use windows::core::{HSTRING, PCWSTR, Result};

use super::ajustes::{Ajustes, Tamanho};
use super::estado::Modo;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Escolha {
    Modo(Modo),
    Tamanho(Tamanho),
    Esconder(bool),
    Fechar,
}

const MODOS: [(&str, Modo); 3] = [
    ("Passear pela tela", Modo::Passear),
    ("Ficar parado onde está", Modo::Parado),
    ("Ficar no cantinho", Modo::Cantinho),
];
const TAMANHOS: [(&str, Tamanho); 4] = [
    ("Pequeno", Tamanho::Pequeno),
    ("Médio", Tamanho::Medio),
    ("Grande", Tamanho::Grande),
    ("Muito grande", Tamanho::MuitoGrande),
];

/// Mostra o menu e espera a escolha. Enquanto ele está aberto, o Windows continua
/// entregando as mensagens da janela, então quem chama não pode estar com ela em uso.
pub fn abrir(dono: HWND, onde: POINT, ajustes: Ajustes, escondido: bool) -> Option<Escolha> {
    unsafe {
        let mut escolhas = Vec::new();
        let menu = montar(&mut escolhas, ajustes, escondido).ok()?;
        // Sem isto o menu não fecha quando se clica fora dele.
        let antes = GetForegroundWindow();
        let _ = SetForegroundWindow(dono);
        let id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, onde.x, onde.y, None, dono, None).0;
        let _ = PostMessageW(Some(dono), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        if GetForegroundWindow() == dono {
            // Devolve o teclado para o programa em que o usuário estava.
            let _ = SetForegroundWindow(antes);
        }
        // Zero é "fechou sem escolher".
        escolhas.get((id as usize).wrapping_sub(1)).copied()
    }
}

unsafe fn montar(escolhas: &mut Vec<Escolha>, ajustes: Ajustes, escondido: bool) -> Result<HMENU> {
    let mut item = |menu: HMENU, texto: &str, marcado: bool, escolha: Escolha| {
        escolhas.push(escolha);
        let estilo = if marcado { MF_STRING | MF_CHECKED } else { MF_STRING };
        unsafe { AppendMenuW(menu, estilo, escolhas.len(), &HSTRING::from(texto)) }
    };
    unsafe {
        let menu = CreatePopupMenu()?;
        for (texto, modo) in MODOS {
            item(menu, texto, ajustes.modo == modo, Escolha::Modo(modo))?;
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
        let tamanhos = CreatePopupMenu()?;
        for (texto, tamanho) in TAMANHOS {
            item(tamanhos, texto, ajustes.tamanho == tamanho, Escolha::Tamanho(tamanho))?;
        }
        AppendMenuW(menu, MF_POPUP, tamanhos.0 as usize, &HSTRING::from("Tamanho"))?;
        AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
        item(menu, if escondido { "Mostrar" } else { "Esconder" }, false, Escolha::Esconder(!escondido))?;
        item(menu, "Fechar o Pingo", false, Escolha::Fechar)?;
        Ok(menu)
    }
}
