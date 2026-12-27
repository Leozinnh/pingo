//! O que o painel pode pedir sobre as listas: tarefas, agenda, compras, desejos e notas.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, State, Url};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

use crate::agenda;
use crate::banco::{Banco, Registro, Resultado, Tipo};
use crate::mascote::Controle;
use crate::{painel, postit};

/// O banco daqui só fica aberto enquanto o painel existe.
pub struct Listas {
    arquivo: PathBuf,
    banco: Mutex<Option<Banco>>,
}

impl Listas {
    pub fn novas(arquivo: PathBuf) -> Listas {
        Listas { arquivo, banco: Mutex::new(None) }
    }

    fn com_banco<T>(&self, usar: impl FnOnce(&mut Banco) -> Resultado<T>) -> Result<T, String> {
        let mut banco = self.banco.lock().unwrap_or_else(PoisonError::into_inner);
        let aberto = match banco.take() {
            Some(aberto) => Ok(aberto),
            None => Banco::abrir(&self.arquivo),
        };
        aberto.and_then(|aberto| usar(banco.insert(aberto))).map_err(|erro| erro.to_string())
    }

    /// O mesmo, para o que muda esta tabela.
    fn mudar<T>(&self, tipo: Tipo, usar: impl FnOnce(&mut Banco) -> Resultado<T>) -> Result<T, String> {
        let resposta = self.com_banco(usar)?;
        match tipo {
            Tipo::Compromissos => agenda::mudou(),
            Tipo::Notas => postit::mudou(),
            _ => {}
        }
        Ok(resposta)
    }

    /// Apaga sem passar pelo painel, para desfazer um pedido por voz.
    pub fn tirar(&self, tipo: Tipo, ids: &[String]) -> Result<(), String> {
        self.mudar(tipo, |banco| banco.apagar(tipo, ids, true))
    }

    /// Desfaz o "já paguei a luz".
    pub fn reabrir(&self, tipo: Tipo, ids: &[String]) -> Result<(), String> {
        self.mudar(tipo, |banco| banco.reabrir(tipo, ids))
    }

    pub fn fechar(&self) {
        *self.banco.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

/// O painel aberto lê estas de novo.
pub fn avisar_painel(programa: &AppHandle, ids: &[String]) {
    if painel::aberto(programa) {
        let _ = programa.emit_to(painel::NOME, "listas-mudaram", json!({ "velhos": ids }));
    }
}

// `async` tira a gravação da linha de execução que atende as janelas.

#[tauri::command(async)]
pub fn ler_listas(listas: State<Listas>) -> Result<Value, String> {
    listas.com_banco(|banco| banco.ler())
}

#[tauri::command(async)]
pub fn salvar(
    programa: AppHandle,
    listas: State<Listas>,
    tipo: Tipo,
    registros: Vec<Registro>,
) -> Result<(), String> {
    if tipo != Tipo::Notas {
        return listas.mudar(tipo, |banco| banco.salvar(tipo, &registros));
    }
    let juntadas = listas.mudar(tipo, |banco| banco.salvar_notas(registros))?;
    if !juntadas.is_empty() {
        avisar_painel(&programa, &juntadas);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn apagar(listas: State<Listas>, tipo: Tipo, ids: Vec<String>) -> Result<(), String> {
    listas.mudar(tipo, |banco| banco.apagar(tipo, &ids, true))
}

#[tauri::command(async)]
pub fn restaurar(listas: State<Listas>, tipo: Tipo, ids: Vec<String>) -> Result<(), String> {
    listas.mudar(tipo, |banco| banco.apagar(tipo, &ids, false))
}

/// Abre o link de um desejo no navegador padrão. O painel manda só o identificador: assim ele
/// não consegue pedir para abrir outra coisa.
#[tauri::command(async)]
pub fn abrir_link(listas: State<Listas>, id: String) -> Result<(), String> {
    let link = listas.com_banco(|banco| banco.link_do_desejo(&id))?;
    let link = link.as_deref().and_then(endereco).ok_or("este link não é de um site")?;
    let resposta =
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(link.as_str()), None, None, SW_SHOWNORMAL) };
    // O Windows devolve até 32 quando não conseguiu.
    if resposta.0 as usize > 32 { Ok(()) } else { Err("não consegui abrir o navegador".into()) }
}

/// O endereço, se for de um site. Qualquer outra coisa (arquivo, programa) é recusada.
fn endereco(link: &str) -> Option<Url> {
    Url::parse(link).ok().filter(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
}

/// Uma tarefa foi concluída: o Pingo faz festa.
#[tauri::command]
pub fn comemorar(pingo: State<Controle>) {
    pingo.comemorar();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_abre_endereco_de_site() {
        assert_eq!(endereco("https://exemplo.com/a b").unwrap().as_str(), "https://exemplo.com/a%20b");
        assert!(endereco("HTTP://exemplo.com").is_some());
        for ruim in ["file:///C:/Windows/notepad.exe", "C:\\x.exe", "javascript:alert(1)", "ms-word:x", ""] {
            assert!(endereco(ruim).is_none(), "{ruim}");
        }
    }
}
