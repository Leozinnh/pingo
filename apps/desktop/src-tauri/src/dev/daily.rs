//! O resumo para a daily: os commits da pessoa no último dia de trabalho, prontos para colar.

use std::path::{Path, PathBuf};

use super::repos;
use crate::agenda::contas::{Agora, Data};

const DIAS: [&str; 7] = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];
/// Até onde procurar, para quem volta de uma folga.
const VOLTA: i64 = 10;
/// Quantos commits de cada projeto entram.
const POR_PROJETO: usize = 8;

struct Commit {
    projeto: String,
    dia: Data,
    texto: String,
}

/// O texto, e quantos commits há nele. `None` se não houver nenhum nos últimos dias.
pub fn montar(projetos: &[PathBuf], agora: Agora) -> Option<(String, usize)> {
    let hoje = agora.hoje();
    let commits: Vec<Commit> = projetos.iter().flat_map(|p| ler(p, hoje)).collect();
    escrever(&commits, hoje)
}

fn ler(pasta: &Path, hoje: Data) -> Vec<Commit> {
    let Some(email) = repos::git(pasta, &["config", "user.email"]) else { return Vec::new() };
    let (ano, mes, dia) = hoje.mais(-VOLTA).partes();
    let desde = format!("--since={ano}-{mes:02}-{dia:02}T00:00:00");
    let autor = format!("--author={}", email.trim());
    let pedido = [
        "log",
        "--all",
        "--no-merges",
        "--fixed-strings",
        "--date=format-local:%Y-%m-%d",
        "--format=%ad%x09%s",
        &desde,
        &autor,
    ];
    let projeto = repos::nome(pasta);
    let texto = repos::git(pasta, &pedido).unwrap_or_default();
    // Do mais antigo para o mais novo, na ordem em que a pessoa trabalhou.
    let ler = |linha: &str| {
        let (dia, texto) = linha.split_once('\t')?;
        Some(Commit { projeto: projeto.clone(), dia: Data::ler(dia)?, texto: texto.trim().into() })
    };
    texto.lines().rev().filter_map(ler).filter(|c| util(&c.texto)).collect()
}

/// "wip" e os guardados do `git stash` não contam nada a ninguém.
fn util(texto: &str) -> bool {
    let texto = texto.to_lowercase();
    !texto.is_empty()
        && !["wip", ".", "..", "...", "tmp", "temp", "save"].contains(&texto.as_str())
        && !["wip on ", "index on ", "untracked files on ", "fixup!", "squash!"]
            .iter()
            .any(|c| texto.starts_with(c))
}

fn escrever(commits: &[Commit], hoje: Data) -> Option<(String, usize)> {
    let ultimo = commits.iter().map(|c| c.dia).filter(|d| *d < hoje).max();
    // Quem trabalhou no fim de semana conta tudo desde a sexta.
    let primeiro = ultimo.map(|d| match d.semana() {
        6 => d.mais(-1),
        0 => d.mais(-2),
        _ => d,
    });
    let antes: Vec<&Commit> =
        commits.iter().filter(|c| c.dia < hoje && primeiro.is_some_and(|p| c.dia >= p)).collect();
    let de_hoje: Vec<&Commit> = commits.iter().filter(|c| c.dia == hoje).collect();
    if antes.is_empty() && de_hoje.is_empty() {
        return None;
    }
    let mut texto = String::new();
    let mut quantos = 0;
    if let Some(ultimo) = ultimo {
        let (_, mes, dia) = ultimo.partes();
        let nome = DIAS[ultimo.semana() as usize];
        let titulo = if ultimo == hoje.mais(-1) { "Ontem".into() } else { maiuscula(nome) };
        texto += &format!("{titulo} ({dia:02}/{mes:02}):\n");
        quantos += listar(&mut texto, &antes);
    }
    texto += if texto.is_empty() { "Hoje:\n" } else { "\nHoje:\n" };
    quantos += listar(&mut texto, &de_hoje);
    texto += "- \n\nImpedimentos:\n- Nenhum\n";
    Some((texto, quantos))
}

fn maiuscula(nome: &str) -> String {
    let mut letras = nome.chars();
    letras.next().map(|l| l.to_uppercase().chain(letras).collect()).unwrap_or_default()
}

fn listar(texto: &mut String, commits: &[&Commit]) -> usize {
    let mut projetos: Vec<&str> = Vec::new();
    for c in commits {
        if !projetos.contains(&c.projeto.as_str()) {
            projetos.push(&c.projeto);
        }
    }
    let mut quantos = 0;
    for projeto in &projetos {
        let mut feitos: Vec<&str> = Vec::new();
        for c in commits.iter().filter(|c| c.projeto == *projeto) {
            // O mesmo commit pode estar em dois ramos.
            if !feitos.contains(&c.texto.as_str()) {
                feitos.push(&c.texto);
            }
        }
        for feito in feitos.iter().take(POR_PROJETO) {
            *texto += &format!("- [{projeto}] {feito}\n");
        }
        if feitos.len() > POR_PROJETO {
            *texto += &format!("- [{projeto}] e mais {} ajustes\n", feitos.len() - POR_PROJETO);
        }
        quantos += feitos.len();
    }
    quantos
}

#[cfg(test)]
mod testes {
    use super::super::repos::testes::Projeto;
    use super::*;

    fn dia(texto: &str) -> Data {
        Data::ler(texto).unwrap()
    }

    fn commit(projeto: &str, em: &str, texto: &str) -> Commit {
        Commit { projeto: projeto.into(), dia: dia(em), texto: texto.into() }
    }

    #[test]
    fn na_segunda_conta_desde_a_sexta() {
        let feitos = [
            commit("loja", "2026-12-24", "Antigo"),
            commit("loja", "2026-12-25", "Corrige o frete"),
            commit("api", "2026-12-26", "Sobe a versão"),
            commit("loja", "2026-12-28", "Começa o carrinho"),
            commit("loja", "2026-12-28", "Começa o carrinho"),
        ];
        let (texto, quantos) = escrever(&feitos, dia("2026-12-28")).unwrap();
        assert_eq!(
            texto,
            "Sábado (26/12):\n- [loja] Corrige o frete\n- [api] Sobe a versão\n\nHoje:\n- [loja] Começa o \
             carrinho\n- \n\nImpedimentos:\n- Nenhum\n"
        );
        assert_eq!(quantos, 3);
        assert!(escrever(&[], dia("2026-12-28")).is_none());
    }

    #[test]
    fn ontem_e_so_ontem() {
        let feitos = [commit("a", "2026-12-21", "Velho"), commit("a", "2026-12-22", "Novo")];
        let (texto, _) = escrever(&feitos, dia("2026-12-23")).unwrap();
        assert!(texto.starts_with("Ontem (22/12):\n- [a] Novo\n\nHoje:"), "{texto}");
    }

    #[test]
    fn le_do_git_so_os_da_pessoa() {
        let projeto = Projeto::novo("daily");
        projeto.escrever("a", "1");
        projeto.git(&["add", "."]);
        projeto.git_em(&["commit", "-qm", "Ajusta o botão"], Some("2026-12-22T15:00:00"));
        projeto.git_em(&["commit", "-qm", "wip", "--allow-empty"], Some("2026-12-22T15:10:00"));
        projeto.git(&["config", "user.email", "outra@pingo.invalid"]);
        projeto.git_em(&["commit", "-qm", "De outra pessoa", "--allow-empty"], Some("2026-12-22T16:00:00"));
        projeto.git(&["config", "user.email", "teste@pingo.invalid"]);
        let lidos = ler(&projeto.0, dia("2026-12-23"));
        assert_eq!(lidos.len(), 1);
        assert_eq!((lidos[0].texto.as_str(), lidos[0].dia), ("Ajusta o botão", dia("2026-12-22")));
    }
}
