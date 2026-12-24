//! Percebe se há um editor de código aberto, para o Pingo programar junto.
//!
//! Só olha o nome do programa dono de cada janela à vista. Nenhum título, arquivo ou texto é lido.

use std::collections::HashMap;

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::core::PWSTR;

use super::maos;

const EDITORES: [&str; 25] = [
    "code",
    "code - insiders",
    "vscodium",
    "devenv",
    "cursor",
    "windsurf",
    "zed",
    "antigravity",
    "kiro",
    "trae",
    "idea64",
    "webstorm64",
    "phpstorm64",
    "pycharm64",
    "rider64",
    "clion64",
    "goland64",
    "rubymine64",
    "rustrover64",
    "datagrip64",
    "studio64",
    "sublime_text",
    "notepad++",
    "eclipse",
    "netbeans64",
];

/// Lembra o que cada programa é, para perguntar ao Windows uma vez só.
#[derive(Default)]
pub struct Editores {
    vistos: HashMap<u32, bool>,
}

impl Editores {
    /// Há um editor com a janela à vista, sem estar minimizada.
    pub fn algum_aberto(&mut self) -> bool {
        let donos: Vec<u32> = maos::listar().iter().map(|vista| dono(vista.id)).collect();
        // O Windows reaproveita os números dos programas que fecharam.
        self.vistos.retain(|processo, _| donos.contains(processo));
        for processo in donos {
            self.vistos.entry(processo).or_insert_with(|| programa(processo).is_some_and(|p| e_editor(&p)));
        }
        self.vistos.values().any(|&editor| editor)
    }
}

fn dono(janela: isize) -> u32 {
    let mut processo = 0;
    unsafe { GetWindowThreadProcessId(HWND(janela as _), Some(&mut processo)) };
    processo
}

/// O caminho do programa.
fn programa(processo: u32) -> Option<String> {
    let mut caminho = [0u16; 1024];
    let mut letras = caminho.len() as u32;
    unsafe {
        let aberto = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, processo).ok()?;
        let lido =
            QueryFullProcessImageNameW(aberto, PROCESS_NAME_WIN32, PWSTR(caminho.as_mut_ptr()), &mut letras);
        let _ = CloseHandle(aberto);
        lido.ok()?;
    }
    Some(String::from_utf16_lossy(&caminho[..letras as usize]))
}

fn e_editor(caminho: &str) -> bool {
    let nome = caminho.rsplit(['\\', '/']).next().unwrap_or(caminho).to_lowercase();
    EDITORES.contains(&nome.strip_suffix(".exe").unwrap_or(&nome))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn conhece_os_editores_pelo_nome_do_programa() {
        for caminho in [
            r"C:\Users\Ana\AppData\Local\Programs\Microsoft VS Code\Code.exe",
            r"C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\IDE\devenv.exe",
            r"C:\Program Files\JetBrains\PhpStorm\bin\phpstorm64.exe",
        ] {
            assert!(e_editor(caminho), "{caminho}");
        }
        for caminho in [r"C:\Windows\explorer.exe", r"C:\code\jogo.exe", r"C:\barcode.exe", ""] {
            assert!(!e_editor(caminho), "{caminho}");
        }
    }

    #[test]
    fn le_o_nome_deste_programa() {
        let este = programa(std::process::id()).unwrap().to_lowercase();
        assert_eq!(este, std::env::current_exe().unwrap().to_string_lossy().to_lowercase());
    }
}
