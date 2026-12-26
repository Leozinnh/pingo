//! Vigia do GitHub: um PR que espera a revisão da pessoa, ou um CI que quebrou.
//!
//! Um pedido só, de poucos em poucos minutos, direto ao GitHub e só para ler. Sem o token, que a pessoa
//! põe no painel, nada disto acontece.

use std::collections::HashSet;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::rede;

const ENDERECO: &str = "https://api.github.com/graphql";
const LIMITE: usize = 512 * 1024;
const PRAZO: Duration = Duration::from_secs(25);
/// Quantos avisos antigos lembrar, para não repetir depois de reiniciar.
const LEMBRAR: usize = 200;

const PERGUNTA: &str = "query {
  viewer {
    login
    pullRequests(states: OPEN, first: 20, orderBy: {field: UPDATED_AT, direction: DESC}) {
      nodes { number title url repository { nameWithOwner }
        commits(last: 1) { nodes { commit { oid statusCheckRollup { state } } } } }
    }
    repositories(first: 12, ownerAffiliations: [OWNER, COLLABORATOR, ORGANIZATION_MEMBER],
        orderBy: {field: PUSHED_AT, direction: DESC}) {
      nodes { nameWithOwner url
        defaultBranchRef { name target { ... on Commit { oid author { user { login } } statusCheckRollup { state } } } } }
    }
  }
  search(query: \"is:open is:pr review-requested:@me archived:false\", type: ISSUE, first: 20) {
    nodes { ... on PullRequest { number title url isDraft author { login } repository { nameWithOwner } } }
  }
}";

/// Um item da lista do painel.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub titulo: String,
    pub onde: String,
    pub url: String,
    /// Muda quando a mesma coisa quebra de novo.
    #[serde(skip)]
    chave: String,
    #[serde(skip)]
    autor: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Visto {
    pub login: String,
    pub revisar: Vec<Item>,
    pub quebrados: Vec<Item>,
    /// O token não deixa ver o CI de tudo.
    pub sem_ci: bool,
}

/// O que já foi avisado. Fica em `github.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Avisados(Vec<String>);

#[derive(Debug, PartialEq)]
pub enum Novidade {
    Revisar(Vec<Item>),
    Quebrou(Vec<Item>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Falha {
    Internet,
    /// O token venceu, foi apagado ou está errado.
    Token,
    Limite,
    Estranha,
}

impl Falha {
    pub fn texto(self) -> &'static str {
        match self {
            Falha::Internet => "O GitHub não respondeu. Tento de novo daqui a pouco.",
            Falha::Token => "O GitHub não aceitou o token. Ele pode ter vencido.",
            Falha::Limite => "O GitHub pediu para esperar um pouco.",
            Falha::Estranha => "O GitHub respondeu algo que eu não entendi.",
        }
    }
}

pub fn perguntar(token: &str) -> Result<Visto, Falha> {
    let corpo = json!({ "query": PERGUNTA }).to_string();
    let (numero, resposta) =
        rede::enviar(ENDERECO, token, corpo.as_bytes(), LIMITE, PRAZO).map_err(|erro| {
            eprintln!("o GitHub não respondeu: {erro}");
            Falha::Internet
        })?;
    match numero {
        200 => ler(&resposta).ok_or(Falha::Estranha),
        401 => Err(Falha::Token),
        403 | 429 => Err(Falha::Limite),
        500..=599 => Err(Falha::Internet),
        _ => Err(Falha::Estranha),
    }
}

fn ler(resposta: &[u8]) -> Option<Visto> {
    let tudo: Value = serde_json::from_slice(resposta).ok()?;
    // Uma permissão que falta vem como erro ao lado do resto, com `null` no lugar do que faltou.
    let sem_ci = tudo["errors"].as_array().is_some_and(|e| !e.is_empty());
    let eu = &tudo["data"]["viewer"];
    let login = eu["login"].as_str()?.to_string();
    let nos = |v: &Value| v["nodes"].as_array().cloned().unwrap_or_default();
    let texto = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let quebrou = |v: &Value| matches!(v["statusCheckRollup"]["state"].as_str(), Some("FAILURE" | "ERROR"));
    let pr = |n: &Value, chave: String| Item {
        titulo: texto(&n["title"]),
        onde: format!("{} #{}", texto(&n["repository"]["nameWithOwner"]), n["number"]),
        url: texto(&n["url"]),
        chave,
        autor: texto(&n["author"]["login"]),
    };
    let revisar = nos(&tudo["data"]["search"])
        .iter()
        .filter(|n| n["url"].is_string() && n["isDraft"] != true)
        .map(|n| pr(n, format!("rev {}", texto(&n["url"]))))
        .collect();
    let mut quebrados: Vec<Item> = Vec::new();
    for n in nos(&eu["pullRequests"]) {
        let commit = &n["commits"]["nodes"][0]["commit"];
        if quebrou(commit) {
            quebrados.push(pr(&n, format!("ci {}", texto(&commit["oid"]))));
        }
    }
    for n in nos(&eu["repositories"]) {
        let (ramo, commit) = (texto(&n["defaultBranchRef"]["name"]), &n["defaultBranchRef"]["target"]);
        // O que outra pessoa quebrou no ramo principal é com ela.
        if quebrou(commit) && commit["author"]["user"]["login"] == login.as_str() {
            let onde = texto(&n["nameWithOwner"]);
            let titulo = format!("O ramo {ramo} está quebrado");
            let url = format!("{}/commit/{}", texto(&n["url"]), texto(&commit["oid"]));
            quebrados.push(Item {
                titulo,
                onde,
                url,
                chave: format!("ci {}", texto(&commit["oid"])),
                autor: String::new(),
            });
        }
    }
    let mut vistos = HashSet::new();
    quebrados.retain(|q| vistos.insert(q.chave.clone()));
    Some(Visto { login, revisar, quebrados, sem_ci })
}

impl Avisados {
    /// O que há de novo. Na primeira vez, o CI que já estava quebrado não é novidade.
    pub fn novidades(&mut self, visto: &Visto, primeira: bool) -> Vec<Novidade> {
        let mut novos = |itens: &[Item]| -> Vec<Item> {
            let novos: Vec<Item> = itens.iter().filter(|i| !self.0.contains(&i.chave)).cloned().collect();
            self.0.extend(novos.iter().map(|i| i.chave.clone()));
            novos
        };
        let (revisar, quebrados) = (novos(&visto.revisar), novos(&visto.quebrados));
        // Pedir revisão de novo no mesmo PR, depois de feita a primeira, avisa outra vez.
        self.0.retain(|c| !c.starts_with("rev ") || visto.revisar.iter().any(|r| r.chave == *c));
        let sobra = self.0.len().saturating_sub(LEMBRAR);
        self.0.drain(..sobra);
        let mut novidades = Vec::new();
        if !quebrados.is_empty() && !primeira {
            novidades.push(Novidade::Quebrou(quebrados));
        }
        if !revisar.is_empty() {
            novidades.push(Novidade::Revisar(revisar));
        }
        novidades
    }
}

impl Novidade {
    pub fn texto(&self) -> String {
        let curto = |t: &str| match t.chars().count() {
            0..=60 => t.to_string(),
            _ => t.chars().take(59).chain(['…']).collect(),
        };
        match self {
            Novidade::Revisar(itens) => match itens.as_slice() {
                [um] if !um.autor.is_empty() => {
                    format!(
                        "{} pediu a sua revisão em {}: \u{201c}{}\u{201d}.",
                        um.autor,
                        um.onde,
                        curto(&um.titulo)
                    )
                }
                [um] => {
                    format!("Pediram a sua revisão em {}: \u{201c}{}\u{201d}.", um.onde, curto(&um.titulo))
                }
                varios => format!("{} PRs esperam a sua revisão. Estão na aba Dev.", varios.len()),
            },
            Novidade::Quebrou(itens) => match itens.as_slice() {
                [um] => format!("O CI quebrou em {}: \u{201c}{}\u{201d}.", um.onde, curto(&um.titulo)),
                varios => format!("O CI quebrou em {} lugares. Estão na aba Dev.", varios.len()),
            },
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resposta(estado: &str, commit: &str) -> Vec<u8> {
        json!({
            "data": {
                "viewer": {
                    "login": "eu",
                    "pullRequests": { "nodes": [
                        { "number": 7, "title": "Carrinho", "url": "https://github.com/a/loja/pull/7",
                          "repository": { "nameWithOwner": "a/loja" },
                          "commits": { "nodes": [{ "commit": { "oid": commit, "statusCheckRollup": { "state": estado } } }] } },
                        { "number": 8, "title": "Sem CI", "url": "u", "repository": { "nameWithOwner": "a/loja" },
                          "commits": { "nodes": [{ "commit": { "oid": "x", "statusCheckRollup": null } }] } },
                    ] },
                    "repositories": { "nodes": [
                        { "nameWithOwner": "a/api", "url": "https://github.com/a/api", "defaultBranchRef": null },
                        { "nameWithOwner": "a/site", "url": "https://github.com/a/site", "defaultBranchRef":
                          { "name": "main", "target": { "oid": "s1", "author": { "user": { "login": "outra" } },
                            "statusCheckRollup": { "state": "FAILURE" } } } },
                        null,
                    ] },
                },
                "search": { "nodes": [
                    { "number": 3, "title": "Login", "url": "https://github.com/a/api/pull/3", "isDraft": false,
                      "author": { "login": "ana" }, "repository": { "nameWithOwner": "a/api" } },
                    { "number": 4, "title": "Rascunho", "url": "r", "isDraft": true, "author": null,
                      "repository": { "nameWithOwner": "a/api" } },
                    {},
                ] },
            }
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn separa_o_que_e_com_a_pessoa() {
        let visto = ler(&resposta("FAILURE", "c1")).unwrap();
        assert_eq!(visto.login, "eu");
        assert_eq!(visto.revisar.iter().map(|r| r.onde.as_str()).collect::<Vec<_>>(), ["a/api #3"]);
        assert_eq!(visto.quebrados.iter().map(|r| r.onde.as_str()).collect::<Vec<_>>(), ["a/loja #7"]);
        assert!(ler(b"{\"message\":\"Bad credentials\"}").is_none());
    }

    #[test]
    fn avisa_cada_coisa_uma_vez() {
        let mut avisados = Avisados::default();
        let visto = ler(&resposta("FAILURE", "c1")).unwrap();
        let primeiras = avisados.novidades(&visto, true);
        assert_eq!(primeiras.len(), 1, "o CI já estava quebrado");
        assert_eq!(primeiras[0].texto(), "ana pediu a sua revisão em a/api #3: \u{201c}Login\u{201d}.");
        assert!(avisados.novidades(&visto, false).is_empty());
        // Outro commit, e quebrou de novo.
        let de_novo = avisados.novidades(&ler(&resposta("ERROR", "c2")).unwrap(), false);
        assert_eq!(de_novo[0].texto(), "O CI quebrou em a/loja #7: \u{201c}Carrinho\u{201d}.");
        assert!(avisados.novidades(&ler(&resposta("SUCCESS", "c3")).unwrap(), false).is_empty());
        // Revisou, e pediram outra vez.
        let sem = Visto { revisar: vec![], ..visto.clone() };
        assert!(avisados.novidades(&sem, false).is_empty());
        assert_eq!(avisados.novidades(&visto, false).len(), 1);
    }
}
