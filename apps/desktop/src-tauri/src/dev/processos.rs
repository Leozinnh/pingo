//! Os programas abertos: nome, linha de comando e como cada um terminou. Só leitura.

use windows::Wdk::System::Threading::{NtQueryInformationProcess, PROCESSINFOCLASS};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, UNICODE_STRING, WAIT_OBJECT_0};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows::core::PWSTR;

/// `ProcessCommandLineInformation`: o Windows entrega a linha de comando sem abrir a memória do programa.
const LINHA_DE_COMANDO: PROCESSINFOCLASS = PROCESSINFOCLASS(60);

#[derive(Clone, Debug)]
pub struct Processo {
    pub id: u32,
    pub pai: u32,
    /// O executável, em minúsculas e sem ".exe".
    pub nome: String,
}

/// Todos os programas abertos agora.
pub fn abertos() -> Vec<Processo> {
    let mut lista = Vec::new();
    let Ok(foto) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else { return lista };
    let mut um = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut tem = unsafe { Process32FirstW(foto, &mut um) }.is_ok();
    while tem {
        let fim = um.szExeFile.iter().position(|c| *c == 0).unwrap_or(um.szExeFile.len());
        let nome = String::from_utf16_lossy(&um.szExeFile[..fim]).to_lowercase();
        let nome = nome.strip_suffix(".exe").map(str::to_string).unwrap_or(nome);
        lista.push(Processo { id: um.th32ProcessID, pai: um.th32ParentProcessID, nome });
        tem = unsafe { Process32NextW(foto, &mut um) }.is_ok();
    }
    unsafe {
        let _ = CloseHandle(foto);
    }
    lista
}

/// Um programa que estamos acompanhando.
pub struct Aberto(HANDLE);

// SAFETY: o identificador vale no processo inteiro, e só quem tem o `Aberto` o fecha.
unsafe impl Send for Aberto {}

impl Aberto {
    /// Para ler e saber quando termina.
    pub fn novo(id: u32) -> Option<Aberto> {
        Aberto::com(id, PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE)
    }

    pub fn com(id: u32, direitos: PROCESS_ACCESS_RIGHTS) -> Option<Aberto> {
        unsafe { OpenProcess(direitos, false, id) }.ok().map(Aberto)
    }

    pub fn cabo(&self) -> HANDLE {
        self.0
    }

    /// O caminho completo do executável.
    pub fn caminho(&self) -> Option<String> {
        let mut caminho = [0u16; 1024];
        let mut letras = caminho.len() as u32;
        unsafe {
            QueryFullProcessImageNameW(self.0, PROCESS_NAME_WIN32, PWSTR(caminho.as_mut_ptr()), &mut letras)
        }
        .ok()?;
        Some(String::from_utf16_lossy(&caminho[..letras as usize]))
    }

    pub fn linha(&self) -> Option<String> {
        // O texto vem logo depois da estrutura, no mesmo pedaço de memória.
        let mut memoria = vec![0u64; 1024];
        for _ in 0..2 {
            let (tamanho, mut precisa) = (memoria.len() * 8, 0);
            let resposta = unsafe {
                NtQueryInformationProcess(
                    self.0,
                    LINHA_DE_COMANDO,
                    memoria.as_mut_ptr().cast(),
                    tamanho as u32,
                    &mut precisa,
                )
            };
            if resposta.is_ok() {
                // SAFETY: a memória tem uma `UNICODE_STRING` no começo, alinhada em 8 bytes, e o
                // texto para onde ela aponta fica dentro da própria memória.
                unsafe {
                    let texto = &*memoria.as_ptr().cast::<UNICODE_STRING>();
                    if texto.Buffer.is_null() {
                        return None;
                    }
                    let letras = std::slice::from_raw_parts(texto.Buffer.0, texto.Length as usize / 2);
                    return Some(String::from_utf16_lossy(letras));
                }
            }
            if precisa as usize <= tamanho || precisa > 1 << 20 {
                return None;
            }
            memoria = vec![0; precisa as usize / 8 + 1];
        }
        None
    }

    /// O código de saída, se já terminou.
    pub fn terminou(&self) -> Option<u32> {
        if unsafe { WaitForSingleObject(self.0, 0) } != WAIT_OBJECT_0 {
            return None;
        }
        let mut codigo = 0;
        unsafe { GetExitCodeProcess(self.0, &mut codigo) }.ok()?;
        Some(codigo)
    }

    /// Quantos segundos ele viveu. Só vale depois que terminou.
    pub fn durou(&self) -> f64 {
        let (mut nasceu, mut morreu) = (FILETIME::default(), FILETIME::default());
        let (mut nucleo, mut dele) = (FILETIME::default(), FILETIME::default());
        if unsafe { GetProcessTimes(self.0, &mut nasceu, &mut morreu, &mut nucleo, &mut dele) }.is_err() {
            return 0.0;
        }
        let em = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
        em(morreu).saturating_sub(em(nasceu)) as f64 / 1e7
    }
}

impl Drop for Aberto {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod testes {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    use super::*;

    #[test]
    fn acha_o_programa_le_a_linha_e_ve_como_terminou() {
        let mut filho = Command::new("cmd.exe")
            .raw_arg("/d /c \"ping -n 3 127.0.0.1 >nul & exit 7\"")
            .creation_flags(0x0800_0000)
            .spawn()
            .unwrap();
        let achado = abertos().into_iter().find(|p| p.id == filho.id()).expect("está aberto");
        assert_eq!((achado.nome.as_str(), achado.pai), ("cmd", std::process::id()));
        let aberto = Aberto::novo(filho.id()).unwrap();
        assert!(aberto.linha().unwrap().contains("exit 7"));
        assert!(aberto.caminho().unwrap().to_lowercase().ends_with("cmd.exe"));
        assert_eq!(aberto.terminou(), None);
        filho.wait().unwrap();
        assert_eq!(aberto.terminou(), Some(7));
        assert!((1.0..20.0).contains(&aberto.durou()));
    }
}
