// Sem a janela preta de console na versão final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bandeja;
mod mascote;

use tauri::Manager;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::w;

fn main() {
    if ja_esta_aberto() {
        return;
    }
    tauri::Builder::default()
        .setup(|app| {
            let ajustes = app.path().app_config_dir()?.join("ajustes.json");
            let programa = app.handle().clone();
            let pingo = mascote::iniciar(ajustes, move || programa.exit(0))?;
            bandeja::criar(app, pingo)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Pingo");
}

/// Reserva um nome no Windows; se ele já existir, há outro Pingo rodando.
fn ja_esta_aberto() -> bool {
    // A reserva dura até o programa fechar, por isso não é liberada aqui.
    unsafe {
        CreateMutexW(None, false, w!("Local\\br.pingo.desktop")).is_ok()
            && GetLastError() == ERROR_ALREADY_EXISTS
    }
}
