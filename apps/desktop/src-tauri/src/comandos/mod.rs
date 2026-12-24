//! Os comandos, úteis e de zoeira: "ei Pingo, limpa meu cache", ou pelo menu.
//!
//! Só existem os desta lista, e nenhum texto vira comando: a frase falada escolhe um deles, em
//! `painel/src/listas/comando.ts`. O que apaga ou muda alguma coisa mostra antes o que vai fazer e
//! espera um clique. Vêm desligados, e quem liga é a pessoa.

mod faxina;
pub mod hacker;
mod magica;

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Deserialize;
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, GetExitCodeProcess, INFINITE, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND,
    SHEmptyRecycleBinW, SHQUERYRBINFO, SHQueryRecycleBinW, ShellExecuteExW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};
use windows::core::{HRESULT, HSTRING, PCWSTR, w};

use crate::mascote::{self, Pedido};
use crate::pomodoro::balao::{Aviso, Toque};
use crate::saude;
use crate::voz::{self, Fala};
use faxina::Achado;
use hacker::Fim;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Comando {
    /// Apaga os arquivos temporários, da pasta `%TEMP%`.
    Cache,
    /// `ipconfig /flushdns`.
    Dns,
    Lixeira,
    /// Pede a senha para voltar, como Windows+L.
    Bloquear,
    Gerenciador,
    /// Conta como o computador está.
    Estado,
    /// Um truque de mágica.
    Abracadabra,
    /// Vários terminais fingindo uma invasão.
    Hackear,
    Piada,
    Danca,
}

impl Comando {
    /// Só mexe com o próprio Pingo: não depende da chave "Aceitar comandos".
    fn so_do_pingo(self) -> bool {
        matches!(self, Comando::Piada | Comando::Danca)
    }
}

static LIGADOS: AtomicBool = AtomicBool::new(false);
/// Uma mágica ou um espetáculo de cada vez.
static NO_PALCO: AtomicBool = AtomicBool::new(false);

pub fn ligar(ligados: bool) {
    LIGADOS.store(ligados, Ordering::Relaxed);
}

/// A pessoa pediu, por voz ou no menu. Volta na hora.
pub fn pedir(comando: Comando, pingo: mascote::Controle) {
    if !LIGADOS.load(Ordering::Relaxed) && !comando.so_do_pingo() {
        return perguntar(
            pingo,
            "Posso rodar comandos?",
            ["Eles vêm desligados. Dá para", "desligar de novo nos ajustes."],
            [("Pode", Pedido::LigarComandos(comando))],
        );
    }
    // Medir as pastas leva tempo.
    std::thread::spawn(move || match comando {
        Comando::Cache => {
            pingo.dizer(Some(espere(["Vendo quanto dá para limpar.", ""])));
            match faxina::temporarios().map(|pasta| faxina::olhar(&pasta)) {
                None => falhou(pingo, ["Não encontrei a pasta dos", "arquivos temporários."]),
                Some(achado) if achado.arquivos == 0 => {
                    contar(
                        pingo,
                        "Já está limpo!",
                        ["Só há arquivos de hoje ou em", "uso, e esses eu não apago."],
                    );
                }
                Some(achado) => perguntar(
                    pingo,
                    "Limpar o cache?",
                    [&achado.resumo(), "Os de hoje e os em uso ficam."],
                    [("Limpar", Pedido::Rodar(comando))],
                ),
            }
        }
        Comando::Lixeira => match lixeira() {
            None => falhou(pingo, ["O Windows não me deixou ver", "a lixeira."]),
            Some(achado) if achado.arquivos == 0 => {
                contar(pingo, "Já está vazia!", ["Não há nada na lixeira.", ""]);
            }
            Some(achado) => perguntar(
                pingo,
                "Esvaziar a lixeira?",
                [&achado.resumo(), "Depois não dá para recuperar."],
                [("Esvaziar", Pedido::Rodar(comando))],
            ),
        },
        Comando::Dns => perguntar(
            pingo,
            "Limpar o DNS?",
            ["Rodo ipconfig /flushdns. Talvez", "o Windows peça permissão."],
            [("Limpar", Pedido::Rodar(comando))],
        ),
        // Estes só mostram ou abrem alguma coisa, ou devolvem tudo no fim.
        Comando::Bloquear
        | Comando::Gerenciador
        | Comando::Estado
        | Comando::Abracadabra
        | Comando::Hackear
        | Comando::Piada
        | Comando::Danca => {
            pingo.dizer(None);
            fazer(comando, pingo);
        }
    });
}

/// A pessoa confirmou no balão. Volta na hora.
pub fn rodar(comando: Comando, pingo: mascote::Controle) {
    std::thread::spawn(move || fazer(comando, pingo));
}

fn fazer(comando: Comando, pingo: mascote::Controle) {
    match comando {
        Comando::Cache => {
            let Some(pasta) = faxina::temporarios() else { return };
            pingo.dizer(Some(espere(["Limpando os arquivos", "temporários."])));
            let apagado = faxina::limpar(&pasta);
            contar(pingo, "Cache limpo!", [&format!("Liberei {}.", faxina::tamanho(apagado.bytes)), ""]);
            comemorar(pingo);
        }
        Comando::Lixeira => {
            let antes = lixeira().unwrap_or_default();
            let como = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
            if unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), como) }.is_err() {
                return falhou(pingo, ["O Windows não conseguiu", "esvaziar a lixeira."]);
            }
            contar(pingo, "Lixeira vazia!", [&format!("Liberei {}.", faxina::tamanho(antes.bytes)), ""]);
            comemorar(pingo);
        }
        Comando::Dns => match limpar_dns() {
            Ok(()) => {
                contar(pingo, "DNS limpo!", ["Se um site não abria, tente", "de novo agora."]);
                comemorar(pingo);
            }
            Err(Recusa::Pessoa) => {
                contar(pingo, "Tudo bem, não limpei", ["O Windows precisa da sua", "permissão para isso."])
            }
            Err(Recusa::Windows) => falhou(pingo, ["O Windows não aceitou o", "ipconfig /flushdns."]),
        },
        Comando::Bloquear => {
            if unsafe { LockWorkStation() }.is_err() {
                falhou(pingo, ["O Windows não me deixou", "bloquear a tela."]);
            }
        }
        Comando::Gerenciador => unsafe {
            ShellExecuteW(None, w!("open"), w!("taskmgr.exe"), None, None, SW_SHOWNORMAL);
        },
        Comando::Estado => {
            let (uso, livres) = saude::agora();
            contar(pingo, "O computador agora", [&uso, &livres]);
        }
        Comando::Abracadabra => no_palco(|| {
            pingo.dizer(Some(calado("Abracadabra…", ["Sim salabim, peixe frito", "e gelatina!"], 4)));
            voz::falar(Fala::Abracadabra);
            std::thread::sleep(Duration::from_millis(1800));
            pingo.dizer(None);
            contar(pingo, "Tcharam!", magica::fazer(pingo));
        }),
        Comando::Hackear => no_palco(|| {
            pingo.dizer(Some(calado(
                "Modo hacker!",
                ["É só teatro. Qualquer tecla", "acaba com o show."],
                30,
            )));
            voz::falar(Fala::Hackeando);
            match hacker::apresentar() {
                None => return falhou(pingo, ["O computador não me deixou", "abrir os terminais."]),
                Some(Fim::Inteiro) => {
                    contar(pingo, "Era brincadeira!", ["Não mexi em nada. Só fiz", "pose de hacker."]);
                }
                Some(Fim::Interrompido) => {
                    contar(pingo, "Fui descoberto!", ["Era brincadeira, não mexi", "em nada."]);
                }
            }
            pingo.comemorar();
            voz::falar(Fala::Zoeira);
        }),
        Comando::Piada | Comando::Danca if !mascote::a_vista() => {
            contar(pingo, "Estou escondido!", ["Escolha “Mostrar” no menu, que", "eu me apresento."]);
        }
        Comando::Piada => pingo.contar_piada(),
        Comando::Danca => pingo.comemorar(),
    }
}

/// Se já houver um truque acontecendo, este fica para outra hora.
fn no_palco(mostrar: impl FnOnce()) {
    if !NO_PALCO.swap(true, Ordering::Relaxed) {
        mostrar();
        NO_PALCO.store(false, Ordering::Relaxed);
    }
}

enum Recusa {
    /// Disse não na pergunta do Windows.
    Pessoa,
    Windows,
}

/// Em algumas versões o Windows só aceita de um administrador. Aí quem pergunta é ele.
fn limpar_dns() -> Result<(), Recusa> {
    // O endereço inteiro, para não rodar outro programa com o mesmo nome.
    let programa = std::env::var("SystemRoot").map_err(|_| Recusa::Windows)? + "\\System32\\ipconfig.exe";
    let direto = Command::new(&programa).arg("/flushdns").creation_flags(CREATE_NO_WINDOW.0).output();
    if direto.is_ok_and(|saida| saida.status.success()) {
        return Ok(());
    }
    let programa = HSTRING::from(programa);
    let mut pedido = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(programa.as_ptr()),
        lpParameters: w!("/flushdns"),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if let Err(erro) = ShellExecuteExW(&mut pedido) {
            let nao = erro.code() == HRESULT::from_win32(ERROR_CANCELLED.0);
            return Err(if nao { Recusa::Pessoa } else { Recusa::Windows });
        }
        let mut saida = 1;
        WaitForSingleObject(pedido.hProcess, INFINITE);
        let _ = GetExitCodeProcess(pedido.hProcess, &mut saida);
        let _ = CloseHandle(pedido.hProcess);
        if saida == 0 { Ok(()) } else { Err(Recusa::Windows) }
    }
}

fn lixeira() -> Option<Achado> {
    let mut l = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut l) }.ok()?;
    Some(Achado { arquivos: l.i64NumItems as u64, bytes: l.i64Size as u64 })
}

fn perguntar(
    pingo: mascote::Controle,
    titulo: &'static str,
    linhas: [&str; 2],
    [(sim, pedido)]: [(&'static str, Pedido); 1],
) {
    let botoes = vec![(sim, Toque::Pedir(pedido)), ("Agora não", Toque::Fechar)];
    pingo.dizer(Some(Aviso { titulo, linhas: linhas.map(Into::into), botoes, segundos: 60 }));
    voz::falar(Fala::Posso);
}

fn espere(linhas: [&str; 2]) -> Aviso {
    calado("Um instante", linhas, 600)
}

/// Um balão sem botões.
fn calado(titulo: &'static str, linhas: [&str; 2], segundos: u32) -> Aviso {
    Aviso { titulo, linhas: linhas.map(Into::into), botoes: vec![], segundos }
}

fn contar(pingo: mascote::Controle, titulo: &'static str, linhas: [&str; 2]) {
    let botoes = vec![("Entendi", Toque::Fechar)];
    pingo.dizer(Some(Aviso { titulo, linhas: linhas.map(Into::into), botoes, segundos: 15 }));
}

fn comemorar(pingo: mascote::Controle) {
    pingo.comemorar();
    voz::falar(Fala::Limpo);
}

fn falhou(pingo: mascote::Controle, linhas: [&str; 2]) {
    contar(pingo, "Não consegui", linhas);
    voz::falar(Fala::Falhou);
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_entende_os_comandos_da_lista() {
        let ler = |texto: &str| serde_json::from_str::<Comando>(texto).ok();
        assert_eq!(ler("\"cache\""), Some(Comando::Cache));
        assert_eq!(ler("\"dns\""), Some(Comando::Dns));
        assert_eq!(ler("\"gerenciador\""), Some(Comando::Gerenciador));
        assert_eq!(ler("\"abracadabra\""), Some(Comando::Abracadabra));
        assert_eq!(ler("\"hackear\""), Some(Comando::Hackear));
        assert_eq!(ler("\"danca\""), Some(Comando::Danca));
        for outro in ["\"format c:\"", "\"\"", "\"powershell\"", "{\"cache\":\"C:\\\\\"}"] {
            assert_eq!(ler(outro), None, "{outro}");
        }
    }

    #[test]
    fn so_piada_e_danca_dispensam_a_chave() {
        use Comando::*;
        for precisa in [Cache, Dns, Lixeira, Bloquear, Gerenciador, Estado, Abracadabra, Hackear] {
            assert!(!precisa.so_do_pingo(), "{precisa:?}");
        }
        assert!(Piada.so_do_pingo() && Danca.so_do_pingo());
    }

    #[test]
    fn ve_a_lixeira_sem_mexer_nela() {
        assert!(lixeira().is_some());
    }
}
