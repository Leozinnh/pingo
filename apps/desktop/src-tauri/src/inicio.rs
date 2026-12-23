//! Abrir o Pingo junto com o Windows. Quem liga na primeira vez é o instalador; depois, o menu.
//!
//! É a lista comum do Windows, a mesma que aparece no Gerenciador de Tarefas, só deste usuário.

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{PCWSTR, w};

const LISTA: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// O desinstalador apaga este nome da lista, por isso ele é igual ao do produto.
const NOME: PCWSTR = w!("Pingo");

/// O Windows vai abrir este mesmo programa, e não uma cópia em outra pasta.
pub fn ligado() -> bool {
    // O Windows não diferencia maiúsculas em um caminho.
    let igual = |a: String, b: String| a.to_lowercase() == b.to_lowercase();
    este_programa().zip(ler(LISTA)).is_some_and(|(programa, lido)| igual(programa, lido))
}

pub fn ligar(ligar: bool) -> windows::core::Result<()> {
    match este_programa() {
        Some(programa) if ligar => gravar(LISTA, &programa),
        _ => apagar(LISTA),
    }
}

/// O caminho entre aspas, para as pastas com espaço no nome.
fn este_programa() -> Option<String> {
    Some(format!("\"{}\"", std::env::current_exe().ok()?.to_str()?))
}

fn ler(lista: PCWSTR) -> Option<String> {
    let mut texto = [0u16; 1024];
    let mut bytes = size_of_val(&texto) as u32;
    let destino = Some((&raw mut texto).cast());
    let lido = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, lista, NOME, RRF_RT_REG_SZ, None, destino, Some(&mut bytes))
    };
    // O tamanho conta o zero do fim.
    (lido == ERROR_SUCCESS)
        .then(|| String::from_utf16_lossy(&texto[..(bytes as usize / 2).saturating_sub(1)]))
}

fn gravar(lista: PCWSTR, programa: &str) -> windows::core::Result<()> {
    let texto: Vec<u16> = programa.encode_utf16().chain([0]).collect();
    let bytes = size_of_val(&texto[..]) as u32;
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, lista, NOME, REG_SZ.0, Some(texto.as_ptr().cast()), bytes) }
        .ok()
}

fn apagar(lista: PCWSTR) -> windows::core::Result<()> {
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, lista, NOME) }.ok()
}

#[cfg(test)]
mod testes {
    use super::*;
    use windows::Win32::System::Registry::RegDeleteKeyW;

    #[test]
    fn grava_le_e_apaga_sem_tocar_na_lista_do_windows() {
        let lista = w!("Software\\br.pingo.teste");
        assert_eq!(ler(lista), None);
        let programa = este_programa().unwrap();
        gravar(lista, &programa).unwrap();
        assert_eq!(ler(lista), Some(programa));
        apagar(lista).unwrap();
        assert_eq!(ler(lista), None);
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, lista) }.ok().unwrap();
    }
}
