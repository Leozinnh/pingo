//! Visita: o Pingo de um amigo aparece na tela com um recado.
//!
//! Precisa do servidor da pasta `server/`. Só fala com ele quem entrou em um, e só visita quem foi
//! aceito dos dois lados. O recado é um texto curto para mostrar na tela: nunca vale como ordem.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::Url;

use crate::rede;

const LIMITE: usize = 128 * 1024;
const PRAZO: Duration = Duration::from_secs(20);
pub const RECADO: usize = 140;
const NOME: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Amigo {
    pub id: String,
    pub nome: String,
}

/// O que fica em `visita.json`. O segredo da conta fica trancado, em `visita.chave`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Conta {
    pub servidor: String,
    pub id: String,
    pub nome: String,
    pub amigos: Vec<Amigo>,
    /// O número do último recado que já chegou aqui.
    pub lido: u64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Recado {
    numero: u64,
    pub nome: String,
    pub recado: String,
}

/// Um convite como a pessoa cola: `pingo.exemplo.workers.dev/id.codigo`.
pub fn ler_convite(texto: &str) -> Option<(String, String)> {
    let texto = texto.trim();
    let (servidor, convite) = texto.trim_end_matches('/').rsplit_once('/')?;
    let (id, codigo) = convite.split_once('.')?;
    let certo = |t: &str| (8..=40).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric());
    (certo(id) && certo(codigo)).then_some(())?;
    Some((arrumar(servidor)?, convite.into()))
}

/// O endereço do servidor, sempre em `https`. Pode ser uma pasta de um site, como `site.com.br/pingo`.
pub fn arrumar(digitado: &str) -> Option<String> {
    let digitado = digitado.trim().trim_end_matches('/');
    let com = if digitado.contains("://") { digitado.into() } else { format!("https://{digitado}") };
    let url = Url::parse(&com).ok()?;
    let de_teste = cfg!(debug_assertions) && url.host_str() == Some("127.0.0.1");
    let certo = (url.scheme() == "https" || de_teste)
        && url.host_str().is_some_and(|s| s.contains('.'))
        && url.username().is_empty()
        && url.query().is_none()
        && url.fragment().is_none();
    let pasta = url.path().trim_end_matches('/');
    let simples = |parte: &str| {
        !parte.is_empty() && parte.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.~".contains(&b))
    };
    (certo && pasta.split('/').skip(1).all(simples))
        .then(|| format!("{}{pasta}", url.origin().ascii_serialization()))
}

/// Letras que mudam a ordem do texto ou pulam linha não passam.
pub fn limpar(texto: &str, maximo: usize) -> String {
    let certas = texto
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !matches!(*c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFEFF));
    let texto: String = certas.collect();
    texto.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(maximo).collect()
}

fn pedir(servidor: &str, chave: &str, onde: &str, corpo: &Value) -> Result<Value, String> {
    let endereco = format!("{servidor}/{onde}");
    let (numero, resposta) = rede::enviar(&endereco, chave, corpo.to_string().as_bytes(), LIMITE, PRAZO)
        .map_err(|_| "O servidor da visita não respondeu.".to_string())?;
    let resposta: Value = serde_json::from_slice(&resposta).unwrap_or_default();
    if numero == 200 {
        return Ok(resposta);
    }
    // O texto vem do servidor: passa pela mesma limpeza dos recados.
    let motivo = limpar(resposta["erro"].as_str().unwrap_or_default(), 120);
    Err(if motivo.is_empty() { format!("O servidor respondeu {numero}.") } else { motivo })
}

/// Cria a conta, com a senha do dono do servidor ou com o convite de um amigo. Devolve o segredo dela.
pub fn entrar(servidor: &str, nome: &str, senha: &str, convite: &str) -> Result<(Conta, String), String> {
    let nome = limpar(nome, NOME);
    if nome.is_empty() {
        return Err("Escreva o seu nome, para o seu amigo saber quem é.".into());
    }
    let r =
        pedir(servidor, "ninguem", "entrar", &json!({ "nome": nome, "senha": senha, "convite": convite }))?;
    let texto = |c: &str| r[c].as_str().map(str::to_string).ok_or("Isto não parece um servidor do Pingo.");
    let (id, segredo) = (texto("id")?, texto("segredo")?);
    let conta = Conta { servidor: servidor.into(), id, nome, amigos: amigos(&r), lido: 0 };
    Ok((conta, segredo))
}

fn amigos(r: &Value) -> Vec<Amigo> {
    let lidos: Vec<Amigo> = serde_json::from_value(r["amigos"].clone()).unwrap_or_default();
    lidos.into_iter().map(|a| Amigo { nome: limpar(&a.nome, NOME), ..a }).collect()
}

impl Conta {
    pub fn existe(&self) -> bool {
        !self.id.is_empty()
    }

    fn pedir(&self, segredo: &str, onde: &str, corpo: &Value) -> Result<Value, String> {
        pedir(&self.servidor, &format!("{}.{segredo}", self.id), onde, corpo)
    }

    /// O texto que o amigo cola no Pingo dele.
    pub fn convidar(&self, segredo: &str) -> Result<String, String> {
        let r = self.pedir(segredo, "convidar", &json!({}))?;
        let convite = r["convite"].as_str().ok_or("O servidor não criou o convite.")?;
        Ok(format!("{}/{convite}", self.servidor.trim_start_matches("https://")))
    }

    pub fn aceitar(&mut self, segredo: &str, convite: &str) -> Result<(), String> {
        let r = self.pedir(segredo, "aceitar", &json!({ "convite": convite }))?;
        self.amigos = amigos(&r);
        Ok(())
    }

    pub fn visitar(&self, segredo: &str, para: &str, recado: &str) -> Result<(), String> {
        let recado = limpar(recado, RECADO);
        if recado.is_empty() {
            return Err("Escreva o recado.".into());
        }
        self.pedir(segredo, "visitar", &json!({ "para": para, "recado": recado })).map(|_| ())
    }

    pub fn tirar(&mut self, segredo: &str, amigo: &str) -> Result<(), String> {
        let r = self.pedir(segredo, "tirar", &json!({ "amigo": amigo }))?;
        self.amigos = amigos(&r);
        Ok(())
    }

    pub fn sair(&self, segredo: &str) -> Result<(), String> {
        self.pedir(segredo, "sair", &json!({})).map(|_| ())
    }

    /// Os recados que chegaram. O servidor só os apaga quando sabe que eles foram lidos.
    pub fn caixa(&mut self, segredo: &str) -> Result<Vec<Recado>, String> {
        let r = self.pedir(segredo, "caixa", &json!({ "lido": self.lido }))?;
        self.amigos = amigos(&r);
        let recados: Vec<Recado> = serde_json::from_value(r["recados"].clone()).unwrap_or_default();
        let lido = self.lido;
        let novos: Vec<Recado> = recados
            .into_iter()
            .filter(|r| r.numero > lido)
            .map(|r| Recado { nome: limpar(&r.nome, NOME), recado: limpar(&r.recado, RECADO), ..r })
            .filter(|r| !r.recado.is_empty())
            .collect();
        self.lido = novos.iter().map(|r| r.numero).max().unwrap_or(lido);
        Ok(novos)
    }
}

#[cfg(test)]
mod testes {
    use std::io::{BufRead, BufReader};
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    use super::*;

    #[test]
    fn entende_o_convite_colado() {
        let certo = Some(("https://pingo.leo.workers.dev".into(), "abcdefgh1234.zyxwvuts99".into()));
        assert_eq!(ler_convite(" pingo.leo.workers.dev/abcdefgh1234.zyxwvuts99 "), certo);
        assert_eq!(ler_convite("https://pingo.leo.workers.dev/abcdefgh1234.zyxwvuts99/"), certo);
        let na_pasta = Some(("https://a.b/x/index.php".into(), "abcdefgh1234.zyxwvuts99".into()));
        assert_eq!(ler_convite("a.b/x/index.php/abcdefgh1234.zyxwvuts99"), na_pasta);
        for errado in
            ["", "oi", "http://a.b/abcdefgh1234.zyxwvuts99", "a.b/x?/abcdefgh1234.zyxwvuts99", "a.b/abc.def"]
        {
            assert_eq!(ler_convite(errado), None, "{errado}");
        }
    }

    #[test]
    fn o_servidor_pode_ser_uma_pasta_do_site() {
        for (digitado, certo) in [
            (" pingo.leo.workers.dev/ ", "https://pingo.leo.workers.dev"),
            ("https://Site.com.br/Pingo/", "https://site.com.br/Pingo"),
            ("site.com.br/~leo/pingo/index.php", "https://site.com.br/~leo/pingo/index.php"),
            ("site.com.br:8443/pingo", "https://site.com.br:8443/pingo"),
            ("site.com.br/a/../pingo", "https://site.com.br/pingo"),
        ] {
            assert_eq!(arrumar(digitado).as_deref(), Some(certo), "{digitado}");
        }
        for errado in [
            "http://site.com.br/pingo",
            "ftp://site.com.br/pingo",
            "site.com.br/pingo?a=b",
            "site.com.br/pingo#a",
            "site.com.br/a//b",
            "site.com.br/a%2Fb",
            "site.com.br/a b",
            "leo:senha@site.com.br/pingo",
            "site/pingo",
        ] {
            assert_eq!(arrumar(errado), None, "{errado}");
        }
    }

    #[test]
    fn o_recado_e_so_texto_curto() {
        assert_eq!(limpar("  bora\r\n almoçar?\u{202e} ", 140), "bora almoçar?");
        assert_eq!(limpar(&"a".repeat(500), RECADO).len(), RECADO);
    }

    /// Dois Pingos e o servidor de verdade, com a memória no lugar da Cloudflare.
    #[test]
    fn um_visita_o_outro() {
        com_servidor("local.ts", |porta| conversa(&format!("http://127.0.0.1:{porta}")));
    }

    /// O mesmo, com o servidor em PHP em uma pasta do site. Só roda onde houver PHP.
    #[test]
    fn um_visita_o_outro_pelo_php() {
        com_servidor("local-php.ts", |endereco| {
            assert!(endereco.ends_with("/pingo"), "{endereco}");
            assert_eq!(arrumar(endereco).as_deref(), Some(endereco));
            conversa(endereco);
        });
    }

    /// Liga um dos servidores de teste e entrega a linha que ele escreve. Sem Node ou PHP, não faz nada.
    fn com_servidor(qual: &str, usar: impl FnOnce(&str)) {
        let servidor = format!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../server/testes/{}"), qual);
        let Ok(mut filho) = Command::new("node")
            .args(["--no-warnings", &servidor])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .creation_flags(0x0800_0000)
            .spawn()
        else {
            return;
        };
        let mut linha = String::new();
        BufReader::new(filho.stdout.take().unwrap()).read_line(&mut linha).unwrap();
        if !linha.trim().is_empty() {
            usar(linha.trim());
        }
        // Com a entrada fechada, o do PHP desliga o que abriu e sai. O outro não abriu nada.
        drop(filho.stdin.take());
        if qual == "local.ts" {
            filho.kill().unwrap();
        }
        filho.wait().unwrap();
    }

    fn conversa(endereco: &str) {
        assert!(entrar(endereco, "Penetra", "errada", "").is_err());
        let (mut leo, do_leo) = entrar(endereco, "Leo", "senha-de-teste", "").unwrap();
        let convite = leo.convidar(&do_leo).unwrap();
        let (_, convite) = ler_convite(&format!("http://{}", convite.trim_start_matches("http://"))).unwrap();
        let (mut ana, da_ana) = entrar(endereco, "Ana", "", &convite).unwrap();
        assert_eq!(ana.amigos[0].nome, "Leo");
        assert!(entrar(endereco, "Outro", "", &convite).is_err(), "cada convite vale uma vez");

        ana.visitar(&da_ana, &leo.id, "Bora almoçar? \"já\" <b>").unwrap();
        let chegaram = leo.caixa(&do_leo).unwrap();
        assert_eq!(
            (chegaram[0].nome.as_str(), chegaram[0].recado.as_str()),
            ("Ana", "Bora almoçar? \"já\" <b>")
        );
        assert_eq!(leo.amigos, [Amigo { id: ana.id.clone(), nome: "Ana".into() }]);
        assert!(leo.caixa(&do_leo).unwrap().is_empty());
        assert!(leo.caixa("outro-segredo").is_err());

        leo.tirar(&do_leo, &ana.id.clone()).unwrap();
        assert!(ana.visitar(&da_ana, &leo.id, "Oi?").is_err(), "não é mais amigo");
        assert!(ana.caixa(&da_ana).unwrap().is_empty() && ana.amigos.is_empty());
        ana.sair(&da_ana).unwrap();
        assert!(ana.caixa(&da_ana).is_err());
    }
}
