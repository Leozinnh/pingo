//! A janela do painel, onde ficam as listas e o Pomodoro. A tela é feita em TypeScript, em `painel/`.
//!
//! Ela só existe enquanto está aberta: cada janela destas carrega um navegador, que pesa
//! mais que o Pingo inteiro.

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

const NOME: &str = "painel";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aba {
    Listas,
    Pomodoro,
}

impl Aba {
    /// O nome da aba em `painel/src/main.ts`.
    fn nome(self) -> &'static str {
        match self {
            Aba::Listas => "listas",
            Aba::Pomodoro => "pomodoro",
        }
    }
}

/// Abre o painel nesta aba, ou traz para a frente o que já estiver aberto.
pub fn abrir(programa: &AppHandle, aba: Aba) {
    let programa = programa.clone();
    // Criar a janela na linha de execução que atende o Windows travaria o programa.
    std::thread::spawn(move || {
        if let Err(erro) = mostrar(&programa, aba) {
            eprintln!("não consegui abrir o painel: {erro}");
        }
    });
}

fn mostrar(programa: &AppHandle, aba: Aba) -> tauri::Result<()> {
    if let Some(janela) = programa.get_webview_window(NOME) {
        janela.emit("abrir-aba", aba.nome())?;
        janela.unminimize()?;
        janela.show()?;
        return janela.set_focus();
    }
    let pagina = WebviewUrl::App(format!("index.html#{}", aba.nome()).into());
    WebviewWindowBuilder::new(programa, NOME, pagina)
        .title("Pingo")
        .inner_size(460.0, 680.0)
        .min_inner_size(380.0, 480.0)
        .center()
        .build()?;
    Ok(())
}
