//! Os projetos da pessoa: acha os que ela abriu no editor e olha o Git deles, sem mudar nada.

use std::collections::HashSet;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

use super::segredo::{self, Achado};
use super::tarefas;

const MAXIMO: usize = 12;
/// Projetos em que ninguém mexe há mais tempo não valem um lembrete.
const RECENTE: Duration = Duration::from_secs(45 * 24 * 3600);
/// Bytes que ele aceita ler de uma resposta do Git.
const LIMITE: u64 = 4 * 1024 * 1024;

const HORA: f64 = 3600.0;
const MUITOS_ARQUIVOS: usize = 10;
const MUITAS_LINHAS: usize = 250;
/// Sem commit há este tempo, com muita coisa mudada.
const ESQUECIDO: f64 = 3.0 * HORA;
/// Commits que só existem neste computador.
const SEM_PUSH: f64 = 5.0 * HORA;
/// Mudanças paradas há dias foram deixadas assim de propósito.
const ABANDONADO: f64 = 20.0 * HORA;

/// Roda o Git, só para ler. `None` se ele não existe ou não gostou do pedido.
pub fn git(pasta: &Path, pedido: &[&str]) -> Option<String> {
    let mut filho = Command::new("git.exe")
        .arg("-C")
        .arg(pasta)
        // Nada de programas do projeto, senhas nem travas: quem está trabalhando não pode esperar.
        .args(["-c", "core.fsmonitor=false", "-c", "core.quotepath=false", "--no-pager"])
        .args(pedido)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0)
        .spawn()
        .ok()?;
    let mut saida = Vec::new();
    let lida = filho.stdout.take()?.take(LIMITE).read_to_end(&mut saida);
    if saida.len() as u64 >= LIMITE {
        let _ = filho.kill();
        let _ = filho.wait();
    } else if lida.is_err() || !filho.wait().ok()?.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&saida).into_owned())
}

/// As pastas abertas há pouco no VS Code e nos parentes dele, da mais nova para a mais velha.
pub fn achar(appdata: &Path) -> Vec<PathBuf> {
    let mut achadas: Vec<(SystemTime, PathBuf)> = Vec::new();
    for editor in ["Code", "Cursor", "Windsurf", "VSCodium", "Code - Insiders", "Antigravity"] {
        let Ok(lidas) = std::fs::read_dir(appdata.join(editor).join(r"User\workspaceStorage")) else {
            continue;
        };
        for guardada in lidas.flatten().map(|e| e.path()) {
            let usada = ["state.vscdb", "workspace.json"]
                .iter()
                .filter_map(|n| std::fs::metadata(guardada.join(n)).ok()?.modified().ok())
                .max();
            let Some(usada) = usada.filter(|u| u.elapsed().is_ok_and(|e| e < RECENTE)) else { continue };
            let Some(pasta) = std::fs::read_to_string(guardada.join("workspace.json"))
                .ok()
                .and_then(|texto| serde_json::from_str::<serde_json::Value>(&texto).ok())
                .and_then(|v| do_endereco(v["folder"].as_str()?))
            else {
                continue;
            };
            achadas.push((usada, pasta));
        }
    }
    achadas.sort_by_key(|a| std::cmp::Reverse(a.0));
    let mut projetos = Vec::new();
    for (_, pasta) in achadas {
        if let Some(raiz) = raiz(&pasta)
            && !projetos.contains(&raiz)
        {
            projetos.push(raiz);
        }
        if projetos.len() == MAXIMO {
            break;
        }
    }
    projetos
}

/// `file:///d%3A/loja` vira `D:\loja`. Pastas de outro computador ficam de fora.
fn do_endereco(endereco: &str) -> Option<PathBuf> {
    let resto = endereco.strip_prefix("file:///")?;
    let mut bytes = Vec::new();
    let mut letras = resto.bytes();
    while let Some(b) = letras.next() {
        if b == b'%' {
            let par = [letras.next()?, letras.next()?];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&par).ok()?, 16).ok()?);
        } else {
            bytes.push(b);
        }
    }
    let caminho = String::from_utf8(bytes).ok()?.replace('/', "\\");
    let (unidade, resto) = caminho.split_once(':')?;
    (unidade.len() == 1).then(|| PathBuf::from(format!("{}:{resto}", unidade.to_uppercase())))
}

/// A pasta do projeto que contém esta, se ele usa Git.
pub fn raiz(pasta: &Path) -> Option<PathBuf> {
    pasta.ancestors().find(|p| p.join(".git").is_dir()).map(Path::to_path_buf)
}

pub fn nome(pasta: &Path) -> String {
    pasta.file_name().map_or_else(|| pasta.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// Os segredos que estão a caminho: os do próximo commit e os de commits que ainda não saíram daqui.
/// `true` quando ainda dá tempo de tirar do próximo commit.
pub fn segredos(pasta: &Path) -> Vec<(Achado, bool)> {
    const DIFERENCA: [&str; 4] = ["--no-ext-diff", "--no-textconv", "--no-color", "-U0"];
    let prontos = git(pasta, &[&["diff", "--cached"], &DIFERENCA[..]].concat());
    let feitos = git(
        pasta,
        &[&["log", "-p", "--format=", "--max-count=20"], &DIFERENCA[..], &["HEAD", "--not", "--remotes"]]
            .concat(),
    );
    let mut achados: Vec<(Achado, bool)> =
        segredo::no_diff(&prontos.unwrap_or_default()).into_iter().map(|a| (a, true)).collect();
    // Um projeto que nunca foi para lugar nenhum não vaza nada, e a primeira leitura seria o histórico todo.
    if tem_remoto(pasta) {
        achados.extend(segredo::no_diff(&feitos.unwrap_or_default()).into_iter().map(|a| (a, false)));
    }
    achados
}

fn tem_remoto(pasta: &Path) -> bool {
    pasta.join(r".git\refs\remotes").is_dir() || pasta.join(r".git\packed-refs").is_file()
}

/// Quando algo mudou no que vai para o commit, ou houve um commit.
pub fn mexido(pasta: &Path) -> [Option<SystemTime>; 2] {
    [r".git\index", r".git\logs\HEAD"].map(|a| std::fs::metadata(pasta.join(a)).ok()?.modified().ok())
}

/// O tamanho dos registros dos ramos que vão para o ar: cresce a cada push.
pub fn envios(pasta: &Path) -> Vec<(String, u64)> {
    let Ok(lidos) = std::fs::read_dir(pasta.join(r".git\logs\refs\remotes\origin")) else {
        return Vec::new();
    };
    lidos
        .flatten()
        .filter_map(|e| {
            let ramo = e.file_name().into_string().ok()?;
            let tamanho = e.metadata().ok().filter(std::fs::Metadata::is_file)?.len();
            tarefas::ramo_do_ar(&ramo).then_some((ramo, tamanho))
        })
        .collect()
}

/// A última linha do registro foi um push, e não um `git fetch`.
pub fn foi_push(pasta: &Path, ramo: &str) -> bool {
    std::fs::read_to_string(pasta.join(r".git\logs\refs\remotes\origin").join(ramo))
        .is_ok_and(|texto| texto.lines().last().is_some_and(|l| l.ends_with("update by push")))
}

/// O último push jogou fora commits que já estavam lá: um `--force`.
pub fn forcado(pasta: &Path, ramo: &str) -> bool {
    let registro =
        std::fs::read_to_string(pasta.join(r".git\logs\refs\remotes\origin").join(ramo)).unwrap_or_default();
    let mut commits = registro.lines().last().unwrap_or_default().split(' ');
    let (Some(antes), Some(depois)) = (commits.next(), commits.next()) else { return false };
    let e_commit = |c: &str| c.len() >= 40 && c.bytes().all(|b| b.is_ascii_hexdigit());
    // Só zeros é um ramo que acabou de nascer.
    e_commit(antes)
        && e_commit(depois)
        && antes.bytes().any(|b| b != b'0')
        && git(pasta, &["cat-file", "-e", antes]).is_some()
        && git(pasta, &["cat-file", "-e", depois]).is_some()
        && git(pasta, &["merge-base", "--is-ancestor", antes, depois]).is_none()
}

pub struct Conflito {
    pub arquivos: Vec<String>,
    /// O comando que volta tudo como estava.
    pub desistir: &'static str,
}

pub fn conflito(pasta: &Path) -> Option<Conflito> {
    // Sem nenhum destes, não há o que perguntar ao Git.
    let desistir = [
        ("rebase-merge", "git rebase --abort"),
        ("rebase-apply", "git rebase --abort"),
        ("CHERRY_PICK_HEAD", "git cherry-pick --abort"),
        ("REVERT_HEAD", "git revert --abort"),
        ("MERGE_HEAD", "git merge --abort"),
    ]
    .iter()
    .find_map(|(sinal, comando)| pasta.join(".git").join(sinal).exists().then_some(*comando))?;
    let lista = git(pasta, &["diff", "--name-only", "--diff-filter=U", "--no-ext-diff"])?;
    Some(Conflito { arquivos: lista.lines().map(String::from).collect(), desistir })
}

/// O que falta guardar em um projeto.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pendencia {
    pub ramo: String,
    pub arquivos: usize,
    pub linhas: usize,
    pub sem_push: usize,
    /// Segundos desde o último commit.
    pub do_commit: f64,
    /// Segundos desde o commit mais antigo que ainda não foi enviado.
    pub do_envio: f64,
    /// Segundos desde a última mudança em um arquivo.
    pub da_mudanca: f64,
}

pub fn pendencia(pasta: &Path) -> Option<Pendencia> {
    let estado = git(pasta, &["status", "--porcelain=v2", "--branch"])?;
    let mut p = ler_estado(&estado);
    let agora = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs_f64();
    let ha = |texto: Option<String>| {
        texto.and_then(|t| t.lines().last()?.trim().parse::<f64>().ok()).map_or(0.0, |t| (agora - t).max(0.0))
    };
    p.do_commit = ha(git(pasta, &["log", "-1", "--format=%ct"]));
    if p.sem_push > 0 {
        p.do_envio = ha(git(pasta, &["log", "--format=%ct", "@{upstream}..HEAD"]));
    }
    if p.arquivos > 0 {
        p.linhas = git(pasta, &["diff", "HEAD", "--numstat", "--no-ext-diff", "--no-textconv"])
            .map_or(0, |t| t.lines().map(linhas).sum());
        p.da_mudanca = mudados(&estado)
            .filter_map(|a| std::fs::metadata(pasta.join(a)).ok()?.modified().ok()?.elapsed().ok())
            .map(|d| d.as_secs_f64())
            .fold(f64::INFINITY, f64::min);
    }
    Some(p)
}

/// "12  3  src/a.ts" são quinze linhas. Uma imagem vem com traços no lugar dos números.
fn linhas(numeros: &str) -> usize {
    numeros.split('\t').take(2).filter_map(|n| n.parse::<usize>().ok()).sum()
}

fn mudados(estado: &str) -> impl Iterator<Item = &str> {
    estado.lines().filter_map(|l| {
        let campos = match l.as_bytes().first()? {
            b'1' => 9,
            b'2' => 10,
            b'u' => 11,
            b'?' => 2,
            _ => return None,
        };
        l.splitn(campos, ' ').last()?.split('\t').next()
    })
}

fn ler_estado(estado: &str) -> Pendencia {
    let mut p = Pendencia { arquivos: mudados(estado).count(), ..Pendencia::default() };
    for linha in estado.lines() {
        if let Some(ramo) = linha.strip_prefix("# branch.head ") {
            p.ramo = ramo.into();
        } else if let Some(contas) = linha.strip_prefix("# branch.ab +") {
            p.sem_push = contas.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
        }
    }
    p
}

impl Pendencia {
    /// O lembrete, se já for hora de um.
    pub fn lembrete(&self, projeto: &str) -> Option<String> {
        let muita = self.arquivos >= MUITOS_ARQUIVOS || self.linhas >= MUITAS_LINHAS;
        if muita && self.do_commit > ESQUECIDO && self.da_mudanca < ABANDONADO {
            let quanto = if self.linhas > 0 {
                format!("{} arquivos e {} linhas", self.arquivos, self.linhas)
            } else {
                format!("{} arquivos", self.arquivos)
            };
            let horas = (self.do_commit / HORA) as u32;
            let ha = if horas > 48 { format!("{} dias", horas / 24) } else { format!("{horas} horas") };
            return Some(format!(
                "Esqueceu do commit? Em {projeto} há {quanto} mudados. O último foi há {ha}."
            ));
        }
        if self.sem_push > 0 && self.do_envio > SEM_PUSH && self.do_envio < 14.0 * 24.0 * HORA {
            let quantos = match self.sem_push {
                1 => "1 commit que só existe".to_string(),
                n => format!("{n} commits que só existem"),
            };
            return Some(format!("Falta o push! Em {projeto} há {quantos} neste computador."));
        }
        None
    }
}

/// A frase do aviso de segredo. O valor nunca aparece.
pub fn alerta(projeto: &str, achado: &Achado, da_tempo: bool) -> String {
    let arquivo = curto(&achado.arquivo);
    let e_o_arquivo = segredo::do_nome(&achado.arquivo) == Some(achado.tipo);
    let o_que = if e_o_arquivo { arquivo } else { format!("{} em {arquivo}", achado.tipo) };
    if da_tempo {
        format!(
            "PARE! Tem segredo indo para o commit de {projeto}: {o_que}. Tire com \u{201c}git restore --staged\u{201d} antes do commit."
        )
    } else {
        format!(
            "CUIDADO! Um commit de {projeto} leva {o_que}. NÃO dê push: desfaça com \u{201c}git reset --soft HEAD~1\u{201d} e troque a chave."
        )
    }
}

/// A pasta e o nome do arquivo.
pub fn curto(caminho: &str) -> String {
    let partes: Vec<&str> = caminho.split('/').collect();
    partes[partes.len().saturating_sub(2)..].join("/")
}

/// Une os achados no editor com os que a pessoa juntou, sem os que ela tirou.
pub fn unir(achados: Vec<PathBuf>, juntados: &[PathBuf], tirados: &[PathBuf]) -> Vec<PathBuf> {
    let mut vistos = HashSet::new();
    juntados
        .iter()
        .cloned()
        .chain(achados)
        .filter(|p| !tirados.contains(p) && p.join(".git").is_dir())
        .filter(|p| vistos.insert(p.to_string_lossy().to_lowercase()))
        .collect()
}

#[cfg(test)]
pub mod testes {
    use super::*;

    /// Um projeto de verdade em uma pasta temporária, que some no fim.
    pub struct Projeto(pub PathBuf);

    impl Projeto {
        pub fn novo(nome: &str) -> Projeto {
            let pasta = std::env::temp_dir().join(format!("pingo-repo-{nome}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&pasta);
            std::fs::create_dir_all(&pasta).unwrap();
            let p = Projeto(pasta);
            p.git(&["init", "-q", "-b", "main"]);
            p.git(&["config", "user.email", "teste@pingo.invalid"]);
            p.git(&["config", "user.name", "Teste"]);
            p.git(&["config", "commit.gpgsign", "false"]);
            p
        }

        pub fn git(&self, pedido: &[&str]) {
            self.git_em(pedido, None);
        }

        pub fn git_em(&self, pedido: &[&str], quando: Option<&str>) {
            let mut comando = Command::new("git.exe");
            comando.arg("-C").arg(&self.0).args(pedido).creation_flags(CREATE_NO_WINDOW.0);
            if let Some(quando) = quando {
                comando.env("GIT_AUTHOR_DATE", quando).env("GIT_COMMITTER_DATE", quando);
            }
            assert!(comando.output().unwrap().status.success(), "{pedido:?}");
        }

        pub fn escrever(&self, nome: &str, texto: &str) {
            std::fs::write(self.0.join(nome), texto).unwrap();
        }
    }

    impl Drop for Projeto {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn entende_o_endereco_do_editor() {
        assert_eq!(
            do_endereco("file:///d%3A/meus%20projetos/a%C3%A7%C3%A3o"),
            Some(r"D:\meus projetos\ação".into())
        );
        assert_eq!(do_endereco("vscode-remote://wsl/home/eu"), None);
        assert_eq!(do_endereco("file:///home/eu"), None);
    }

    #[test]
    fn acha_os_projetos_abertos_no_editor() {
        let projeto = Projeto::novo("achar");
        let appdata = projeto.0.join("appdata");
        let guardada = appdata.join(r"Code\User\workspaceStorage\abc");
        std::fs::create_dir_all(&guardada).unwrap();
        std::fs::create_dir_all(projeto.0.join("dentro")).unwrap();
        let endereco = projeto.0.join("dentro").to_string_lossy().replace('\\', "/").replace(':', "%3A");
        std::fs::write(guardada.join("workspace.json"), format!("{{\"folder\":\"file:///{endereco}\"}}"))
            .unwrap();
        assert_eq!(achar(&appdata), std::slice::from_ref(&projeto.0));
        assert!(unir(achar(&appdata), &[], std::slice::from_ref(&projeto.0)).is_empty());
    }

    #[test]
    fn ve_o_segredo_antes_e_depois_do_commit() {
        let projeto = Projeto::novo("segredo");
        projeto.escrever("a.ts", "const a = 1;\n");
        projeto.git(&["add", "."]);
        projeto.git(&["commit", "-qm", "Começa"]);
        assert!(segredos(&projeto.0).is_empty());
        projeto.escrever(".env", "PORTA=3000\n");
        projeto.git(&["add", "-f", ".env"]);
        let achados = segredos(&projeto.0);
        assert_eq!(achados.len(), 1);
        assert!(achados[0].1);
        assert!(alerta("loja", &achados[0].0, true).contains(".env"));
        projeto.git(&["commit", "-qm", "Ops"]);
        assert!(segredos(&projeto.0).is_empty(), "sem remoto, não há para onde vazar");
        projeto.git(&["update-ref", "refs/remotes/origin/main", "HEAD~1"]);
        let achados = segredos(&projeto.0);
        assert_eq!((achados.len(), achados[0].1), (1, false));
    }

    #[test]
    fn conta_o_que_falta_guardar() {
        let projeto = Projeto::novo("pendencia");
        projeto.escrever("a b.txt", "um\n");
        projeto.git(&["add", "."]);
        projeto.git_em(&["commit", "-qm", "Um"], Some("2026-01-05T10:00:00"));
        projeto.escrever("a b.txt", "um\ndois\ntres\n");
        projeto.escrever("novo.txt", "x\n");
        let p = pendencia(&projeto.0).unwrap();
        assert_eq!((p.ramo.as_str(), p.arquivos, p.linhas, p.sem_push), ("main", 2, 2, 0));
        assert!(p.do_commit > ESQUECIDO && p.da_mudanca < 60.0, "{p:?}");
        assert_eq!(p.lembrete("loja"), None, "duas linhas não são muita coisa");
    }

    #[test]
    fn lembra_na_hora_certa() {
        let muita = Pendencia {
            arquivos: 12,
            linhas: 300,
            do_commit: 4.0 * HORA,
            da_mudanca: 60.0,
            ..Pendencia::default()
        };
        assert_eq!(
            muita.lembrete("loja").unwrap(),
            "Esqueceu do commit? Em loja há 12 arquivos e 300 linhas mudados. O último foi há 4 horas."
        );
        assert_eq!(Pendencia { do_commit: HORA, ..muita.clone() }.lembrete("loja"), None);
        assert_eq!(Pendencia { da_mudanca: 90.0 * HORA, ..muita }.lembrete("loja"), None);
        let falta = Pendencia { sem_push: 2, do_envio: 6.0 * HORA, ..Pendencia::default() };
        assert_eq!(
            falta.lembrete("loja").unwrap(),
            "Falta o push! Em loja há 2 commits que só existem neste computador."
        );
        assert_eq!(Pendencia { do_envio: HORA, ..falta }.lembrete("loja"), None);
    }

    #[test]
    fn percebe_o_push_forcado() {
        let servidor = Projeto::novo("servidor");
        servidor.git(&["config", "receive.denyCurrentBranch", "ignore"]);
        let projeto = Projeto::novo("forca");
        projeto.git(&["remote", "add", "origin", &servidor.0.to_string_lossy()]);
        let enviar = |texto: &str, commit: &[&str], push: &[&str]| {
            projeto.escrever("a.txt", texto);
            projeto.git(&["add", "."]);
            projeto.git(&[&["commit", "-qm", texto], commit].concat());
            projeto.git(&[&["push", "-q", "origin", "main"], push].concat());
            assert!(foi_push(&projeto.0, "main"));
            forcado(&projeto.0, "main")
        };
        assert!(!enviar("um", &[], &[]), "o ramo acabou de nascer");
        assert!(!enviar("dois", &[], &[]));
        assert!(enviar("outro dois", &["--amend"], &["--force"]));
        assert!(!enviar("três", &[], &[]));
    }

    #[test]
    fn percebe_o_conflito() {
        let projeto = Projeto::novo("conflito");
        let guardar = |texto: &str| {
            projeto.escrever("ação.txt", texto);
            projeto.git(&["add", "."]);
            projeto.git(&["commit", "-qm", texto]);
        };
        guardar("um\n");
        projeto.git(&["checkout", "-qb", "outro"]);
        guardar("dois\n");
        projeto.git(&["checkout", "-q", "main"]);
        guardar("três\n");
        assert!(conflito(&projeto.0).is_none());
        for (pedido, desistir) in [("merge", "git merge --abort"), ("rebase", "git rebase --abort")] {
            assert!(git(&projeto.0, &[pedido, "outro"]).is_none(), "era para brigar");
            let c = conflito(&projeto.0).unwrap();
            assert_eq!((c.arquivos.as_slice(), c.desistir), (&["ação.txt".to_string()][..], desistir));
            projeto.git(&[pedido, "--abort"]);
            assert!(conflito(&projeto.0).is_none());
        }
    }

    #[test]
    fn separa_o_push_do_fetch() {
        let projeto = Projeto::novo("push");
        let registros = projeto.0.join(r".git\logs\refs\remotes\origin");
        std::fs::create_dir_all(&registros).unwrap();
        std::fs::write(registros.join("main"), "a b Eu <e> 1 -0300\tupdate by push\n").unwrap();
        std::fs::write(registros.join("ajuste"), "a b Eu <e> 1 -0300\tupdate by push\n").unwrap();
        let envios = envios(&projeto.0);
        assert_eq!(envios.len(), 1);
        assert_eq!(envios[0].0, "main");
        assert!(foi_push(&projeto.0, "main"));
        std::fs::write(registros.join("main"), "a b Eu <e> 1 -0300\tfetch origin: fast-forward\n").unwrap();
        assert!(!foi_push(&projeto.0, "main"));
    }
}
