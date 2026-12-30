// Sem a janela preta de console na versão final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agenda;
mod atalho;
mod ausencia;
mod banco;
mod bandeja;
mod bomdia;
mod comandos;
mod copiados;
mod dev;
mod epoca;
mod espaco;
mod ia;
mod inicio;
mod listas;
mod mascote;
mod novidade;
mod ouvido;
mod painel;
mod pomodoro;
mod postit;
mod rede;
mod saude;
mod sites;
mod voz;

use std::path::PathBuf;

use atalho::Atalho;
use listas::Listas;
use mascote::{Pedido, Situacao};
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
    if let Some(terminal) = comandos::hacker::pedido() {
        // Este processo só escreve em um dos terminais do modo hacker.
        comandos::hacker::viver(terminal);
    }
    if std::env::var_os(PASTA_DE_TESTE).is_none() && ja_esta_aberto() {
        return;
    }
    tauri::Builder::default()
        // Cada comando também precisa estar em `build.rs` e em `capabilities`.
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
            ouvido::ouvido_frase,
            ouvido::ouvido_feito,
            ia::conversa,
            ia::conversa_ligar,
            ia::conversa_guardar,
            ia::conversa_apagar,
            ia::conversa_testar,
            copiados::copiados,
            copiados::copiados_ligar,
            copiados::copiados_usar,
            copiados::copiados_esquecer,
            sites::sites,
            sites::sites_juntar,
            sites::sites_tirar,
            sites::sites_conferir,
            sites::sites_fora,
            espaco::espaco_discos,
            espaco::espaco,
            espaco::espaco_medir,
            espaco::espaco_parar,
            espaco::espaco_abrir,
            epoca::epoca,
            epoca::epoca_vestir,
            epoca::epoca_aniversario,
            dev::dev,
            dev::dev_comando,
            dev::dev_ajustar,
            dev::dev_pasta_juntar,
            dev::dev_pasta_tirar,
            dev::dev_github,
            dev::dev_abrir,
            dev::visita_entrar,
            dev::visita_convite,
            dev::visita_aceitar,
            dev::visita_mandar,
            dev::visita_tirar,
            dev::visita_sair,
        ])
        .setup(|app| {
            let em_teste = std::env::var_os(PASTA_DE_TESTE).is_some();
            let dados = pasta_de_dados(app)?;
            // O que é grande e dá para baixar de novo não acompanha a pessoa pela rede da empresa.
            let pesados = if em_teste { dados.clone() } else { app.path().app_local_data_dir()? };
            app.manage(Listas::novas(dados.join("pingo.db")));
            app.manage(Painel::novo(&dados, em_teste));
            app.manage(Atalho::default());
            let ia = ia::Controle::novo(&dados);
            app.manage(ia.clone());
            let programa = app.handle().clone();
            let pomodoro = pomodoro::Controle::novo(dados.join("pomodoro.json"));
            app.manage(pomodoro.clone());
            let ouvido = ouvido::Controle::novo(dados.join("ouvido.json"), pesados.join("ouvido"))?;
            app.manage(ouvido.clone());
            let novidade = novidade::Controle::novo(pesados.join("atualizacao"));
            let situacao = {
                let (ouvido, novidade) = (ouvido.clone(), novidade.clone());
                move || Situacao {
                    escutando: ouvido.ligado(),
                    novidade: novidade.tem(),
                    baixando: ouvido.resumo().or_else(|| novidade.resumo()),
                }
            };
            let pedir = {
                let (ouvido, novidade) = (ouvido.clone(), novidade.clone());
                move |pedido| {
                    let pingo = *programa.state::<mascote::Controle>();
                    match pedido {
                        Pedido::Abrir(aba) => painel::abrir(&programa, aba),
                        Pedido::CriarNota => postit::perguntar(&programa),
                        Pedido::Escutar(ligar) => ouvido.escutar(ligar, pingo),
                        Pedido::BaixarOuvido => ouvido.baixar(pingo),
                        Pedido::Desfazer => ouvido.desfazer(&programa, pingo),
                        Pedido::Atualizar => novidade.atualizar(&programa, pingo),
                        Pedido::Comando(comando) => comandos::pedir(comando, pingo),
                        Pedido::LigarComandos(comando) => {
                            pingo.aceitar_comandos();
                            comandos::pedir(comando, pingo);
                        }
                        Pedido::Rodar(comando) => comandos::rodar(comando, pingo),
                        Pedido::Fechar => programa.exit(0),
                    }
                }
            };
            epoca::preparar(dados.join("epoca.json"));
            let pingo = mascote::iniciar(dados.join("ajustes.json"), pomodoro.clone(), situacao, pedir)?;
            app.manage(pingo);
            pomodoro.iniciar(pingo)?;
            ouvido.iniciar(app.handle().clone(), pingo)?;
            if !em_teste {
                novidade.iniciar(&app.package_info().version.to_string(), pingo)?;
            }
            agenda::iniciar(dados.join("pingo.db"), pingo)?;
            saude::iniciar(pingo)?;
            sites::iniciar(dados.join("sites.json"), pingo)?;
            epoca::iniciar(pingo)?;
            dev::iniciar(&dados, ia, pingo)?;
            copiados::iniciar(dados.join("copiados.json"));
            bomdia::iniciar(dados.join("bom-dia.json"), ouvido.clone(), pingo)?;
            let pomodoro = pomodoro.clone();
            ausencia::iniciar(pingo, move || ["chamando", "descanso"].contains(&pomodoro.retrato().fase))?;
            bandeja::criar(app, pingo)?;
            atalho::iniciar(app.handle());
            postit::iniciar(app.handle().clone(), dados.join("pingo.db"));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("erro ao iniciar o Pingo")
        .run(|_, evento| match evento {
            // Fechar o painel não fecha o Pingo. `code` só vem preenchido em `exit`.
            RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
            RunEvent::Exit => postit::guardar(),
            _ => {}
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
