// Sem a janela preta de console na versão final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bandeja;
mod mascote;
mod painel;

use std::path::PathBuf;

use mascote::Pedido;
use tauri::{App, Manager, RunEvent};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::w;

/// Pasta de dados para experimentar sem mexer nos dados de verdade. Com ela, também dá para abrir
/// um segundo Pingo.
const PASTA_DE_TESTE: &str = "PINGO_DADOS";

fn main() {
    if std::env::var_os(PASTA_DE_TESTE).is_none() && ja_esta_aberto() {
        return;
    }
    tauri::Builder::default()
        .setup(|app| {
            let dados = pasta_de_dados(app)?;
            let programa = app.handle().clone();
            let pingo = mascote::iniciar(dados.join("ajustes.json"), move |pedido| match pedido {
                Pedido::Abrir(aba) => painel::abrir(&programa, aba),
                Pedido::Fechar => programa.exit(0),
            })?;
            bandeja::criar(app, pingo)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("erro ao iniciar o Pingo")
        .run(|_, evento| {
            // Fechar o painel não fecha o Pingo. `code` só vem preenchido em `exit`.
            if let RunEvent::ExitRequested { code: None, api, .. } = evento {
                api.prevent_exit();
            }
        });
}

/// Onde ficam os ajustes e as listas.
fn pasta_de_dados(app: &App) -> tauri::Result<PathBuf> {
    match std::env::var_os(PASTA_DE_TESTE) {
        Some(pasta) => Ok(pasta.into()),
        None => app.path().app_config_dir(),
    }
}

/// Reserva um nome no Windows; se ele já existir, há outro Pingo rodando.
fn ja_esta_aberto() -> bool {
    // A reserva dura até o programa fechar, por isso não é liberada aqui.
    unsafe {
        CreateMutexW(None, false, w!("Local\\br.pingo.desktop")).is_ok()
            && GetLastError() == ERROR_ALREADY_EXISTS
    }
}
