//! O ícone ao lado do relógio. Clicar nele abre o mesmo menu do botão direito no Pingo.

use tauri::App;
use tauri::tray::{MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::mascote::Controle;

pub fn criar(app: &App, pingo: Controle) -> tauri::Result<()> {
    let icone = app.default_window_icon().expect("o ícone vai dentro do programa").clone();
    TrayIconBuilder::new()
        .icon(icone)
        .tooltip("Pingo")
        .on_tray_icon_event(move |_, evento| {
            if let TrayIconEvent::Click { button_state: MouseButtonState::Up, .. } = evento {
                pingo.abrir_menu();
            }
        })
        .build(app)?;
    Ok(())
}
