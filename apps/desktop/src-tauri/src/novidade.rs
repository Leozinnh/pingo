//! As versões novas do Pingo: ele percebe que saiu uma, avisa e instala com um clique.
//!
//! Uma vez por dia pergunta ao GitHub qual é a última versão publicada do projeto. Nada da pessoa
//! vai junto, e nada é baixado sem ela pedir. Só o Pingo instalado procura: quem roda a partir do
//! código atualiza pelo `git`.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::Deserialize;
use tauri::AppHandle;

use crate::mascote::{self, Pedido};
use crate::pomodoro::balao::{Aviso, Toque};
use crate::rede::{self, Arquivo};

const ULTIMA: &str = "https://api.github.com/repos/Leozinnh/pingo/releases/latest";
/// Só vale o que foi publicado no próprio projeto.
const ONDE: &str = "https://github.com/Leozinnh/pingo/releases/download/";
/// O fim do nome que o Tauri dá ao instalador.
const INSTALADOR: &str = "x64-setup.exe";

const AO_ABRIR: Duration = Duration::from_secs(60);
const ENTRE: Duration = Duration::from_secs(24 * 60 * 60);
const SEM_INTERNET: Duration = Duration::from_secs(60 * 60);

type Versao = (u64, u64, u64);

#[derive(Clone, Debug, PartialEq)]
struct Nova {
    versao: Versao,
    arquivo: Arquivo,
}

#[derive(Default)]
struct Estado {
    nova: Option<Nova>,
    /// Quanto por cento do instalador já veio.
    baixando: Option<u64>,
}

#[derive(Clone)]
pub struct Controle {
    estado: Arc<Mutex<Estado>>,
    /// Onde o instalador fica até ser usado.
    pasta: Arc<PathBuf>,
}

impl Controle {
    pub fn novo(pasta: PathBuf) -> Controle {
        Controle { estado: Arc::default(), pasta: Arc::new(pasta) }
    }

    fn estado(&self) -> MutexGuard<'_, Estado> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Há uma versão nova à espera de um clique.
    pub fn tem(&self) -> bool {
        let estado = self.estado();
        estado.nova.is_some() && estado.baixando.is_none()
    }

    /// Quanto do download já veio, para o alto do menu.
    pub fn resumo(&self) -> Option<String> {
        self.estado().baixando.map(|quanto| format!("Baixando a versão nova: {quanto}%"))
    }

    /// Procura agora e uma vez por dia. Entre uma vez e outra, só dorme.
    pub fn iniciar(&self, versao: &str, pingo: mascote::Controle) -> std::io::Result<()> {
        // O instalador da última atualização já fez o que tinha de fazer.
        let _ = std::fs::remove_dir_all(&*self.pasta);
        let Some(minha) = ler_versao(versao).filter(|_| instalado()) else { return Ok(()) };
        let controle = self.clone();
        std::thread::Builder::new().name("novidade".into()).spawn(move || {
            std::thread::sleep(AO_ABRIR);
            loop {
                std::thread::sleep(match controle.procurar(minha, pingo) {
                    Ok(()) => ENTRE,
                    Err(_) => SEM_INTERNET,
                });
            }
        })?;
        Ok(())
    }

    fn procurar(&self, minha: Versao, pingo: mascote::Controle) -> Result<(), String> {
        let resposta = rede::ler(ULTIMA, 1 << 20)?;
        let Some(nova) = escolher(&resposta).filter(|nova| nova.versao > minha) else { return Ok(()) };
        if self.estado().nova.as_ref() == Some(&nova) {
            return Ok(());
        }
        // Um filme em tela cheia ou uma cadeira vazia: a novidade espera.
        while !mascote::telas_cheias().is_empty() || mascote::ausente() {
            std::thread::sleep(AO_ABRIR);
        }
        let (a, b, c) = nova.versao;
        self.estado().nova = Some(nova);
        pingo.dizer(Some(Aviso {
            titulo: "Tem novidade!",
            linhas: [format!("Saiu o Pingo {a}.{b}.{c}."), "Eu me atualizo sozinho, posso?".into()],
            botoes: vec![("Atualizar", Toque::Pedir(Pedido::Atualizar)), ("Depois", Toque::Fechar)],
            segundos: 60,
        }));
        Ok(())
    }

    /// Baixa, confere e instala. O instalador fecha este Pingo e abre o novo.
    pub fn atualizar(&self, programa: &AppHandle, pingo: mascote::Controle) {
        let mut estado = self.estado();
        let Some(nova) = estado.nova.clone().filter(|_| estado.baixando.is_none()) else { return };
        estado.baixando = Some(0);
        drop(estado);
        pingo.dizer(Some(Aviso {
            titulo: "Baixando a versão nova",
            linhas: ["Eu fecho e volto sozinho.".into(), "Suas listas ficam como estão.".into()],
            botoes: vec![],
            segundos: 20,
        }));
        let (controle, programa) = (self.clone(), programa.clone());
        std::thread::spawn(move || {
            let destino = controle.pasta.join("Pingo-setup.exe");
            let instalando = rede::baixar(&nova.arquivo, &destino, |vieram| {
                controle.estado().baixando = Some(vieram * 100 / nova.arquivo.tamanho.max(1));
                true
            })
            .and_then(|()| instalar(&destino).map_err(|erro| erro.to_string()));
            match instalando {
                Ok(()) => programa.exit(0),
                Err(motivo) => {
                    eprintln!("não consegui atualizar: {motivo}");
                    controle.estado().baixando = None;
                    pingo.dizer(Some(Aviso {
                        titulo: "Não consegui atualizar",
                        linhas: ["Continuo na versão de antes.".into(), "Quer tentar de novo?".into()],
                        botoes: vec![("Tentar", Toque::Pedir(Pedido::Atualizar)), ("Depois", Toque::Fechar)],
                        segundos: 60,
                    }));
                }
            }
        });
    }
}

/// Só com uma barra de progresso (`/P`), por cima do que existe (`/UPDATE`), e abre no fim (`/R`).
fn instalar(instalador: &Path) -> std::io::Result<()> {
    Command::new(instalador).raw_arg("/P /R /UPDATE").spawn()?;
    Ok(())
}

/// O instalador deixa o desinstalador ao lado do programa.
fn instalado() -> bool {
    std::env::current_exe().is_ok_and(|programa| programa.with_file_name("uninstall.exe").is_file())
}

/// "v0.2.0" ou "0.2.0". Versões de teste, como "0.2.0-beta", não valem.
fn ler_versao(texto: &str) -> Option<Versao> {
    let mut partes = texto.strip_prefix('v').unwrap_or(texto).split('.').map(|parte| parte.parse().ok());
    let versao = (partes.next()??, partes.next()??, partes.next()??);
    partes.next().is_none().then_some(versao)
}

#[derive(Deserialize)]
struct Publicada {
    tag_name: String,
    assets: Vec<Anexo>,
}

#[derive(Deserialize)]
struct Anexo {
    name: String,
    size: u64,
    /// "sha256:…", calculado pelo GitHub.
    digest: Option<String>,
    browser_download_url: String,
}

/// O instalador da última versão publicada, se houver um que dê para conferir.
fn escolher(resposta: &[u8]) -> Option<Nova> {
    let publicada: Publicada = serde_json::from_slice(resposta).ok()?;
    let versao = ler_versao(&publicada.tag_name)?;
    publicada.assets.into_iter().find_map(|anexo| {
        let sha256 = anexo.digest?.strip_prefix("sha256:").filter(|s| s.len() == 64)?.to_string();
        let serve = anexo.name.ends_with(INSTALADOR) && anexo.browser_download_url.starts_with(ONDE);
        let arquivo = Arquivo { endereco: anexo.browser_download_url, tamanho: anexo.size, sha256 };
        serve.then_some(Nova { versao, arquivo })
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn compara_versoes_como_numeros() {
        assert_eq!(ler_versao("v0.2.0"), Some((0, 2, 0)));
        assert!(ler_versao("0.10.0") > ler_versao("v0.9.9"));
        for ruim in ["", "v1", "1.2", "1.2.3.4", "0.2.0-beta", "ultima"] {
            assert_eq!(ler_versao(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn so_aceita_o_instalador_do_proprio_projeto() {
        let sha = "ab".repeat(32);
        let resposta = |nome: &str, onde: &str, digest: &str| {
            format!(
                r#"{{"tag_name":"v0.2.0","draft":false,"assets":[
                {{"name":"notas.txt","size":3,"digest":null,"browser_download_url":"{ONDE}v0.2.0/notas.txt"}},
                {{"name":"{nome}","size":9,"digest":{digest},"browser_download_url":"{onde}v0.2.0/{nome}"}}]}}"#
            )
        };
        let nome = "Pingo_0.2.0_x64-setup.exe";
        let certo = format!("\"sha256:{sha}\"");
        assert_eq!(
            escolher(resposta(nome, ONDE, &certo).as_bytes()),
            Some(Nova {
                versao: (0, 2, 0),
                arquivo: Arquivo { endereco: format!("{ONDE}v0.2.0/{nome}"), tamanho: 9, sha256: sha }
            })
        );
        for (nome, onde, digest) in [
            (nome, "https://github.com/outra/pessoa/", certo.as_str()),
            (nome, ONDE, "null"),
            (nome, ONDE, "\"md5:00\""),
            ("codigo.zip", ONDE, certo.as_str()),
        ] {
            assert_eq!(escolher(resposta(nome, onde, digest).as_bytes()), None);
        }
        assert_eq!(escolher(b"{}"), None);
        assert_eq!(escolher(b"<html>"), None);
    }
}
