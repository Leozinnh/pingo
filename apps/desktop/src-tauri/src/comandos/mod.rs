//! Os comandos, úteis e de zoeira: "ei Pingo, limpa meu cache", ou pelo menu.
//!
//! Só existem os desta lista, e nenhum texto vira comando: a frase falada escolhe um deles, em
//! `painel/src/listas/comando.ts`. O que apaga ou muda alguma coisa mostra antes o que vai fazer e
//! espera um clique. Vêm desligados, e quem liga é a pessoa.

mod desligar;
mod faxina;
pub mod hacker;
mod magica;

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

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

use crate::agenda;
use crate::ausencia::brinquedos::Brinquedo;
use crate::copiados;
use crate::dev::surto::Surto;
use crate::dev::{self, porta};
use crate::mascote::{self, Anim, Brincadeira, Pedido, Travessura};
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
    /// Desliga daqui a este tempo, fechando tudo. Zero é "sem dizer quando".
    Desligar {
        segundos: u32,
    },
    /// Desiste do desligamento marcado.
    NaoDesligar,
    Gerenciador,
    /// Conta como o computador está.
    Estado,
    /// Um truque de mágica.
    Abracadabra,
    /// Vários terminais fingindo uma invasão.
    Hackear,
    Piada,
    Danca,
    Guitarra,
    Selfie,
    Malabarismo,
    /// Um dos jogos abaixo.
    Brincar,
    Bolhas,
    Bola,
    Aviao,
    PegaPega,
    /// As travessuras com o ponteiro e com uma janela, que voltam para o lugar no fim.
    Pescaria,
    Chute,
    Surfe,
    CamaElastica,
    Cabecada,
    /// Quem está usando esta porta.
    Porta {
        numero: u16,
    },
    /// Encerra o programa que está na porta. Só existe no botão do balão: nenhum texto vira isto.
    #[serde(skip)]
    Encerrar {
        porta: u16,
        id: u32,
    },
    /// Explica o erro que está copiado.
    Erro,
    /// O resumo dos commits, já copiado para colar.
    Daily,
    /// O que falta guardar nos projetos.
    Commits,
    /// Pode fazer deploy agora?
    Deploy,
    /// O pânico do deploy na sexta, em qualquer dia.
    Sexta,
    /// Um surto em tela cheia, de mentira. Sem dizer qual, um sorteado.
    Surto {
        #[serde(default)]
        qual: Option<Surto>,
    },
}

impl Comando {
    /// Só brinca, devolvendo tudo no fim, ou só mostra o que já está aqui: não depende da chave "Aceitar comandos".
    fn so_do_pingo(self) -> bool {
        matches!(
            self,
            Comando::Piada
                | Comando::Danca
                | Comando::Guitarra
                | Comando::Selfie
                | Comando::Malabarismo
                | Comando::Brincar
                | Comando::Bolhas
                | Comando::Bola
                | Comando::Aviao
                | Comando::PegaPega
                | Comando::Pescaria
                | Comando::Chute
                | Comando::Surfe
                | Comando::CamaElastica
                | Comando::Cabecada
        ) || self.e_de_dev()
    }

    /// Os pedidos de quem programa, que também saem da aba Dev.
    pub fn e_de_dev(self) -> bool {
        matches!(
            self,
            Comando::Porta { .. }
                | Comando::Erro
                | Comando::Daily
                | Comando::Commits
                | Comando::Deploy
                | Comando::Sexta
                | Comando::Surto { .. }
        )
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
        Comando::Desligar { segundos } if segundos < desligar::PERTO => {
            let linhas = desligar::pergunta(segundos);
            perguntar(
                pingo,
                "Desligar o computador?",
                [&linhas[0], &linhas[1]],
                [("Desligar", Pedido::Rodar(comando))],
            );
        }
        Comando::Porta { numero } => porta_ocupada(numero, pingo),
        // Quem mandou foi o botão, e o programa pode já ser outro: pergunta de novo.
        Comando::Encerrar { porta, .. } => porta_ocupada(porta, pingo),
        // Com mais tempo dá para cancelar no balão, e quem pediu pode já ter saído de perto.
        Comando::Desligar { .. } | Comando::NaoDesligar => fazer(comando, pingo),
        // Os outros só mostram ou abrem alguma coisa, ou devolvem tudo no fim.
        Comando::Bloquear
        | Comando::Gerenciador
        | Comando::Estado
        | Comando::Abracadabra
        | Comando::Hackear
        | Comando::Piada
        | Comando::Danca
        | Comando::Guitarra
        | Comando::Selfie
        | Comando::Malabarismo
        | Comando::Brincar
        | Comando::Bolhas
        | Comando::Bola
        | Comando::Aviao
        | Comando::PegaPega
        | Comando::Pescaria
        | Comando::Chute
        | Comando::Surfe
        | Comando::CamaElastica
        | Comando::Cabecada
        | Comando::Erro
        | Comando::Daily
        | Comando::Commits
        | Comando::Deploy
        | Comando::Sexta
        | Comando::Surto { .. } => {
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
        Comando::Desligar { segundos } => desligar::marcar(segundos, pingo),
        Comando::NaoDesligar => desligar::cancelar(pingo),
        Comando::Gerenciador => unsafe {
            ShellExecuteW(None, w!("open"), w!("taskmgr.exe"), None, None, SW_SHOWNORMAL);
        },
        Comando::Estado => {
            let (uso, livres) = saude::agora();
            contar(pingo, "O computador agora", [&uso, &livres]);
        }
        Comando::Abracadabra => no_palco(|| {
            let fala = magica::apresentar(pingo);
            contar(pingo, "Tcharam!", fala);
        }),
        Comando::Hackear => no_palco(|| {
            // Neste modo ele fica calado: só os balões, em verde.
            pingo.hacker(true);
            pingo.dizer(Some(calado("Modo hacker", ["Acesso concedido.", "Qualquer tecla encerra."], 8)));
            match hacker::apresentar() {
                None => contar(pingo, "Não consegui", ["O computador não me deixou", "abrir os terminais."]),
                Some(Fim::Inteiro) => {
                    contar(pingo, "Era brincadeira!", ["Seu computador e seu monitor", "estão inteiros."]);
                }
                Some(Fim::Interrompido) => {
                    contar(pingo, "Fui descoberto!", ["Era brincadeira, não mexi", "em nada."]);
                }
            }
            pingo.hacker(false);
        }),
        Comando::Porta { numero } => porta_ocupada(numero, pingo),
        Comando::Encerrar { porta, id } => encerrar(porta, id, pingo),
        Comando::Erro => {
            pingo.atuar(Anim::Lupa, 20.0);
            pingo.dizer(Some(espere(["Lendo o erro que você", "copiou…"])));
            let explicacao = dev::erro::explicar(pingo);
            pingo.dizer(None);
            match explicacao {
                Ok(texto) => {
                    pingo.atuar(Anim::Ideia, 0.0);
                    pingo.responder(texto);
                }
                Err(falha) => contar(pingo, "Não consegui explicar", falha.linhas),
            }
        }
        Comando::Daily => match dev::daily() {
            None => contar(pingo, "Sem commits", ["Não achei commits seus nos", "últimos dias."]),
            Some((texto, quantos)) => {
                copiados::escrever(pingo.janela(), &texto);
                let conta = if quantos == 1 { "1 commit".into() } else { format!("{quantos} commits") };
                contar(pingo, "Daily pronta!", [&format!("Juntei {conta}. Já está"), "copiado: é só colar."]);
                pingo.atuar(Anim::Compilou, 0.0);
                voz::falar(Fala::Pronto);
            }
        },
        Comando::Commits => pingo.responder(dev::falta_guardar()),
        Comando::Deploy => {
            if dev::sexta::e_sexta() {
                no_palco(|| dev::sexta::encenar(pingo, None));
            }
            pingo.responder(dev::sexta::conselho(agenda::agora()).into());
        }
        Comando::Sexta => no_palco(|| dev::sexta::encenar(pingo, None)),
        Comando::Surto { qual } => no_palco(|| qual.unwrap_or_else(dev::surto::sorteado).ensaiar(pingo)),
        _ if comando.so_do_pingo() && !mascote::a_vista() => {
            contar(pingo, "Estou escondido!", ["Escolha “Mostrar” no menu, que", "eu me apresento."]);
        }
        Comando::Piada => pingo.brincar(Some(Brincadeira::Piada)),
        Comando::Danca => pingo.atuar(Anim::Dancar, 0.0),
        Comando::Guitarra => pingo.atuar(Anim::Guitarra, 0.0),
        Comando::Selfie => pingo.atuar(Anim::Selfie, 0.0),
        Comando::Malabarismo => pingo.atuar(Anim::Malabarismo, 0.0),
        Comando::Brincar => pingo.brincar(None),
        Comando::Bolhas => pingo.brincar(Some(Brincadeira::Brinquedo(Brinquedo::Bolhas))),
        Comando::Bola => pingo.brincar(Some(Brincadeira::Brinquedo(Brinquedo::Bola))),
        Comando::Aviao => pingo.brincar(Some(Brincadeira::Brinquedo(Brinquedo::Aviao))),
        Comando::PegaPega => pingo.brincar(Some(Brincadeira::PegaPega)),
        Comando::Pescaria => pingo.brincar(Some(Brincadeira::Travessura(Travessura::Pescaria))),
        Comando::Chute => pingo.brincar(Some(Brincadeira::Travessura(Travessura::Chute))),
        Comando::Surfe => pingo.brincar(Some(Brincadeira::Travessura(Travessura::Surfe))),
        Comando::CamaElastica => pingo.brincar(Some(Brincadeira::Travessura(Travessura::CamaElastica))),
        Comando::Cabecada => pingo.brincar(Some(Brincadeira::Travessura(Travessura::Cabecada))),
    }
}

/// Mostra quem está na porta e oferece encerrar.
fn porta_ocupada(numero: u16, pingo: mascote::Controle) {
    let Some(dono) = porta::quem(numero) else {
        return contar(pingo, "Porta livre!", [&format!("Ninguém está usando a {numero}."), ""]);
    };
    let quem = format!("{} está na {numero}:", dono.nome);
    let resumo = porta::resumo(&dono);
    if dono.protegido {
        return contar(pingo, "Porta ocupada", [&quem, "é do Windows, não mexo."]);
    }
    let fechar = Comando::Encerrar { porta: numero, id: dono.id };
    if LIGADOS.load(Ordering::Relaxed) {
        perguntar(pingo, "Porta ocupada", [&quem, &resumo], [("Encerrar", Pedido::Rodar(fechar))]);
    } else {
        // Encerrar um programa precisa da chave "Aceitar comandos". Depois de ligada, pergunta de novo.
        perguntar(
            pingo,
            "Porta ocupada",
            [&quem, &resumo],
            [("Ligar comandos", Pedido::LigarComandos(fechar))],
        );
    }
}

fn encerrar(porta: u16, id: u32, pingo: mascote::Controle) {
    if !LIGADOS.load(Ordering::Relaxed) {
        return;
    }
    match porta::encerrar(porta, id) {
        Ok(nome) => {
            contar(pingo, "Porta livre!", [&format!("Encerrei o {nome}."), &format!("A {porta} é sua.")]);
            comemorar(pingo);
        }
        Err(porta::Erro::Mudou) => {
            contar(pingo, "Já tinha saído", ["O programa mudou enquanto eu", "perguntava. Não mexi em nada."])
        }
        Err(porta::Erro::Recusado) => falhou(pingo, ["O Windows não me deixou", "encerrar esse programa."]),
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
        assert_eq!(ler("\"pega_pega\""), Some(Comando::PegaPega));
        assert_eq!(ler("\"cama_elastica\""), Some(Comando::CamaElastica));
        assert_eq!(ler("\"cabecada\""), Some(Comando::Cabecada));
        assert_eq!(ler("\"surfe\""), Some(Comando::Surfe));
        assert_eq!(ler("\"pescaria\""), Some(Comando::Pescaria));
        assert_eq!(ler("\"chute\""), Some(Comando::Chute));
        assert_eq!(ler("\"aviao\""), Some(Comando::Aviao));
        assert_eq!(ler("{\"desligar\":{\"segundos\":5400}}"), Some(Comando::Desligar { segundos: 5400 }));
        assert_eq!(ler("\"nao_desligar\""), Some(Comando::NaoDesligar));
        assert_eq!(ler("{\"porta\":{\"numero\":3000}}"), Some(Comando::Porta { numero: 3000 }));
        assert_eq!(ler("\"erro\""), Some(Comando::Erro));
        assert_eq!(ler("\"daily\""), Some(Comando::Daily));
        assert_eq!(ler("\"commits\""), Some(Comando::Commits));
        assert_eq!(ler("\"deploy\""), Some(Comando::Deploy));
        assert_eq!(ler("\"sexta\""), Some(Comando::Sexta));
        assert_eq!(ler("{\"surto\":{}}"), Some(Comando::Surto { qual: None }));
        for surto in dev::surto::TODOS {
            let nome = serde_json::to_string(&surto).unwrap();
            let comando = ler(&format!("{{\"surto\":{{\"qual\":{nome}}}}}"));
            assert_eq!(comando, Some(Comando::Surto { qual: Some(surto) }));
        }
        for outro in [
            "{\"desligar\":{\"segundos\":-1}}",
            "{\"porta\":{\"numero\":70000}}",
            "{\"encerrar\":{\"porta\":3000,\"id\":4}}",
            "{\"desligar\":\"/r\"}",
            "\"desligar\"",
            "\"format c:\"",
            "\"\"",
            "\"powershell\"",
            "{\"cache\":\"C:\\\\\"}",
        ] {
            assert_eq!(ler(outro), None, "{outro}");
        }
    }

    #[test]
    fn so_as_brincadeiras_dispensam_a_chave() {
        use Comando::*;
        for precisa in [
            Cache,
            Dns,
            Lixeira,
            Bloquear,
            Desligar { segundos: 0 },
            NaoDesligar,
            Gerenciador,
            Estado,
            Abracadabra,
            Hackear,
            Encerrar { porta: 3000, id: 1 },
        ] {
            assert!(!precisa.so_do_pingo(), "{precisa:?}");
        }
        for livre in [
            Piada,
            Danca,
            Guitarra,
            Selfie,
            Malabarismo,
            Brincar,
            Bolhas,
            Bola,
            Aviao,
            PegaPega,
            Pescaria,
            Chute,
            Surfe,
            CamaElastica,
            Cabecada,
        ] {
            assert!(livre.so_do_pingo() && !livre.e_de_dev(), "{livre:?}");
        }
        for de_dev in [Porta { numero: 3000 }, Erro, Daily, Commits, Deploy, Sexta, Surto { qual: None }] {
            assert!(de_dev.so_do_pingo() && de_dev.e_de_dev(), "{de_dev:?}");
        }
    }

    #[test]
    fn ve_a_lixeira_sem_mexer_nela() {
        assert!(lixeira().is_some());
    }
}
