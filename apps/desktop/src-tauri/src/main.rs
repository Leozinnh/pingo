// Sem a janela preta de console na versão final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agenda;
mod atalho;
mod banco;
mod bandeja;
mod inicio;
mod listas;
mod mascote;
mod painel;
mod pomodoro;

use std::path::PathBuf;

use atalho::Atalho;
use listas::Listas;
use mascote::Pedido;
use painel::Painel;
use tauri::{App, Manager, RunEvent};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::w;

/// Pasta de dados para experimentar sem mexer nos dados de verdade. Com ela, também dá para abrir
/// um segundo Pingo.
const PASTA_DE_TESTE: &str = "PINGO_DADOS";

fn main() {
    if let Some(resta) = pomodoro::descanso::pedido() {
        // Este processo é só a tela que cobre os monitores no descanso.
        pomodoro::descanso::viver(resta);
    }
    if std::env::var_os(PASTA_DE_TESTE).is_none() && ja_esta_aberto() {
        return;
    }
    tauri::Builder::default()
        // Cada comando também precisa estar em `build.rs` e em `capabilities/painel.json`.
        .invoke_handler(tauri::generate_handler![
            listas::ler_listas,
            listas::salvar,
            listas::apagar,
            listas::restaurar,
            listas::abrir_link,
            listas::comemorar,
            atalho::atalho,
            atalho::ligar_atalho,
            pomodoro::pomodoro,
            pomodoro::pomodoro_pedir,
        ])
        .setup(|app| {
            let dados = pasta_de_dados(app)?;
            app.manage(Listas::novas(dados.join("pingo.db")));
            app.manage(Painel::novo(&dados, std::env::var_os(PASTA_DE_TESTE).is_some()));
            app.manage(Atalho::default());
            let programa = app.handle().clone();
            let pomodoro = pomodoro::Controle::novo(dados.join("pomodoro.json"));
            app.manage(pomodoro.clone());
            let pingo =
                mascote::iniciar(dados.join("ajustes.json"), pomodoro.clone(), move |pedido| match pedido {
                    Pedido::Abrir(aba) => painel::abrir(&programa, aba),
                    Pedido::Fechar => programa.exit(0),
                })?;
            app.manage(pingo);
            pomodoro.iniciar(pingo)?;
            agenda::iniciar(dados.join("pingo.db"), pingo)?;
            bandeja::criar(app, pingo)?;
            atalho::iniciar(app.handle());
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
