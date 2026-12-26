//! Chaves, senhas e arquivos `.env` a caminho de um commit.
//!
//! Procura só o que tem cara certa de segredo, para o aviso valer a pena. O valor nunca é mostrado,
//! guardado nem enviado: daqui só saem o nome do arquivo e o tipo do segredo.

/// O começo de cada chave conhecida, quantas letras vêm depois, no mínimo, e de quem ela é.
const CHAVES: [(&str, usize, &str); 22] = [
    ("sk-ant-", 30, "uma chave da Anthropic"),
    ("sk-proj-", 30, "uma chave da OpenAI"),
    ("sk-", 28, "uma chave de IA"),
    ("ghp_", 30, "um token do GitHub"),
    ("gho_", 30, "um token do GitHub"),
    ("ghs_", 30, "um token do GitHub"),
    ("ghu_", 30, "um token do GitHub"),
    ("github_pat_", 30, "um token do GitHub"),
    ("glpat-", 18, "um token do GitLab"),
    ("AKIA", 16, "uma chave da AWS"),
    ("ASIA", 16, "uma chave da AWS"),
    ("AIza", 30, "uma chave do Google"),
    ("xoxb-", 20, "um token do Slack"),
    ("xoxp-", 20, "um token do Slack"),
    ("sk_live_", 16, "uma chave da Stripe"),
    ("rk_live_", 16, "uma chave da Stripe"),
    ("npm_", 30, "um token do npm"),
    ("SG.", 30, "uma chave do SendGrid"),
    ("dop_v1_", 30, "um token da DigitalOcean"),
    ("shpat_", 24, "um token da Shopify"),
    ("hf_", 30, "um token do Hugging Face"),
    ("APP_USR-", 30, "uma chave do Mercado Pago"),
];
const PRIVADA: &str = "PRIVATE KEY-----";
const COMECO: &str = "-----BEGIN ";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Achado {
    pub arquivo: String,
    pub tipo: &'static str,
}

/// Um arquivo que não devia estar no Git só pelo nome.
pub fn do_nome(caminho: &str) -> Option<&'static str> {
    let nome = caminho.rsplit(['/', '\\']).next()?.to_lowercase();
    let modelo = ["example", "sample", "template", "dist", "exemplo", "modelo", "schema", "defaults", "test"];
    if nome == ".env" || nome.starts_with(".env.") {
        return (!nome.split('.').any(|p| modelo.contains(&p))).then_some("um arquivo .env");
    }
    let fim = nome.rsplit_once('.').map_or("", |(_, f)| f);
    if ["id_rsa", "id_ed25519", "id_ecdsa", "id_dsa"].contains(&nome.as_str()) {
        Some("uma chave de SSH")
    } else if ["pfx", "p12", "jks", "keystore", "ppk"].contains(&fim) {
        Some("um certificado com a chave")
    } else if fim == "json" && (nome.starts_with("service-account") || nome.starts_with("serviceaccount")) {
        Some("uma credencial do Google")
    } else {
        None
    }
}

/// O pedaço desta linha que é um segredo, e de que tipo.
fn na_linha(linha: &str) -> Option<(std::ops::Range<usize>, &'static str)> {
    if let Some(i) = linha.find(COMECO)
        && let Some(f) = linha[i..].find(PRIVADA)
    {
        return Some((i..i + f + PRIVADA.len(), "uma chave privada"));
    }
    let faz_parte = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    let mut inicio = None;
    for (i, c) in linha.char_indices().chain([(linha.len(), ' ')]) {
        match (faz_parte(c), inicio) {
            (true, None) => inicio = Some(i),
            (false, Some(de)) => {
                if let Some(tipo) = chave(&linha[de..i]) {
                    return Some((de..i, tipo));
                }
                inicio = None;
            }
            _ => {}
        }
    }
    senha_no_endereco(linha).map(|onde| (onde, "uma senha dentro de um endereço"))
}

fn chave(palavra: &str) -> Option<&'static str> {
    let &(comeco, minimo, tipo) = CHAVES.iter().find(|(c, _, _)| palavra.starts_with(c))?;
    let resto = &palavra[comeco.len()..];
    let numeros = resto.bytes().filter(u8::is_ascii_digit).count();
    // "sk-ant-sua-chave-aqui-xxxxxxxxxxxx" é exemplo; uma chave de verdade parece sorteada.
    let mut diferentes = [false; 128];
    resto.bytes().for_each(|b| diferentes[b as usize & 127] = true);
    let sorteada = diferentes.iter().filter(|d| **d).count() >= 9;
    let exemplo = ["example", "exemplo", "xxxx", "1234567890", "0000000"];
    let minusculas = resto.to_lowercase();
    let de_verdade =
        resto.len() >= minimo && numeros >= 2 && sorteada && !exemplo.iter().any(|e| minusculas.contains(e));
    de_verdade.then_some(tipo)
}

/// `postgres://usuario:senha@banco.com`, menos os de dentro do computador e os modelos.
fn senha_no_endereco(linha: &str) -> Option<std::ops::Range<usize>> {
    let depois = linha.find("://")? + 3;
    let fim = linha[depois..]
        .find(|c: char| c.is_whitespace() || "\"'`/".contains(c))
        .map_or(linha.len(), |f| depois + f);
    let dentro = &linha[depois..fim];
    let (entrada, servidor) = dentro.rsplit_once('@')?;
    let (usuario, senha) = entrada.split_once(':')?;
    let de_casa = !servidor.contains('.') || servidor.starts_with("127.") || servidor.contains("example");
    let modelo = senha.len() < 6
        || senha.contains(['$', '<', '{', '%', '*'])
        || ["password", "senha", "secret", "postgres", "changeme"].contains(&senha.to_lowercase().as_str());
    let inicio = depois + usuario.len() + 1;
    (!de_casa && !modelo).then(|| inicio..inicio + senha.len())
}

/// O que entra com este `git diff` ou `git log -p`: olha só as linhas novas.
pub fn no_diff(diff: &str) -> Vec<Achado> {
    let mut achados: Vec<Achado> = Vec::new();
    let mut arquivo = String::new();
    let mut juntar = |arquivo: &str, tipo| {
        let achado = Achado { arquivo: arquivo.into(), tipo };
        if !achados.contains(&achado) {
            achados.push(achado);
        }
    };
    for linha in diff.lines() {
        if let Some(nome) = linha.strip_prefix("+++ ") {
            // Um arquivo apagado vira `/dev/null`: tirar um segredo é bom.
            let nome = nome.trim_matches('"');
            arquivo = nome.strip_prefix("b/").unwrap_or("").to_string();
            if let Some(tipo) = do_nome(&arquivo) {
                juntar(&arquivo, tipo);
            }
        } else if let Some(nova) = linha.strip_prefix('+')
            && !arquivo.is_empty()
            // Uma linha enorme é um arquivo gerado.
            && nova.len() < 4000
            && let Some((_, tipo)) = na_linha(nova)
        {
            juntar(&arquivo, tipo);
        }
    }
    achados
}

/// O texto sem os segredos, para poder sair do computador.
pub fn mascarar(texto: &str) -> String {
    let mut linhas = Vec::new();
    let mut na_chave = false;
    for linha in texto.lines() {
        if na_chave {
            na_chave = !linha.contains("-----END");
            continue;
        }
        if linha.contains(COMECO) && linha.contains(PRIVADA) {
            na_chave = !linha.contains("-----END");
            linhas.push("[chave escondida]".to_string());
            continue;
        }
        let mut linha = linha.to_string();
        while let Some((onde, _)) = na_linha(&linha) {
            linha.replace_range(onde, "***");
        }
        linhas.push(esconder_valor(&linha));
    }
    linhas.join("\n")
}

/// Para sair do computador basta parecer: aqui um engano só esconde uma palavra.
fn lembra_chave(palavra: &str) -> bool {
    palavra.len() >= 16
        && palavra.bytes().any(|b| b.is_ascii_digit())
        && CHAVES.iter().any(|(comeco, _, _)| palavra.starts_with(comeco))
}

/// "API_KEY=abc", "senha: abc" e "Authorization: Bearer abc" ficam só com o nome.
fn esconder_valor(linha: &str) -> String {
    const NOMES: [&str; 11] = [
        "senha",
        "password",
        "passwd",
        "pwd",
        "secret",
        "token",
        "api_key",
        "apikey",
        "api-key",
        "bearer",
        "authorization",
    ];
    let palavras: Vec<&str> =
        linha.split_inclusive([' ', '=', ':', ',', ';', '"', '\'', '&', '?', '(']).collect();
    let mut saida = String::new();
    let mut esconder = false;
    for palavra in palavras {
        let so = palavra.trim_end_matches([' ', '=', ':', ',', ';', '"', '\'', '&', '?', '(']);
        let fim = &palavra[so.len()..];
        let minuscula = so.to_lowercase();
        if NOMES.iter().any(|n| minuscula.ends_with(n)) {
            saida.push_str(palavra);
            // Só vale se vier um sinal, ou "Bearer" e um espaço: "token inválido" é parte do erro.
            esconder = fim.contains(['=', ':']) || minuscula == "bearer";
        } else if so.is_empty() {
            saida.push_str(palavra);
        } else if esconder {
            saida.push_str("***");
            saida.push_str(fim);
            esconder = false;
        } else if lembra_chave(so) {
            saida.push_str("***");
            saida.push_str(fim);
        } else {
            saida.push_str(palavra);
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Montadas aqui para este arquivo não ter nenhuma chave escrita.
    fn falsa(comeco: &str) -> String {
        format!("{comeco}{}", "aB3dE6fG9hJ2kL5mN8pQ1rS4tU7vW0xYz")
    }

    #[test]
    fn acha_as_chaves_conhecidas() {
        for (comeco, tipo) in [
            ("sk-", "uma chave de IA"),
            ("sk-ant-", "uma chave da Anthropic"),
            ("ghp_", "um token do GitHub"),
            ("AKIA", "uma chave da AWS"),
            ("AIza", "uma chave do Google"),
        ] {
            let linha = format!("const chave = \"{}\";", falsa(comeco));
            assert_eq!(na_linha(&linha).map(|a| a.1), Some(tipo), "{comeco}");
        }
        let endereco = format!("DATABASE_URL=postgres://loja:{}@db.loja.com.br:5432/loja", "f8Kd02mQ");
        assert_eq!(na_linha(&endereco).unwrap().1, "uma senha dentro de um endereço");
        assert!(na_linha(&format!("{COMECO}RSA {PRIVADA}")).is_some());
    }

    #[test]
    fn exemplo_e_codigo_nao_assustam() {
        for linha in [
            "sk-ant-sua-chave-aqui-troque-por-uma-de-verdade",
            "DEEPSEEK_API_KEY=sk-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            ".sk-folding-cube .sk-cube1-before-and-after-animation-2 {",
            "postgres://postgres:postgres@localhost:5432/loja",
            "postgres://loja:${SENHA_DO_BANCO}@db.loja.com.br/loja",
            "https://exemplo.com.br/a@b",
            "AKIAIOSFODNN7EXAMPLE",
            "let token = ler_token();",
        ] {
            assert_eq!(na_linha(linha), None, "{linha}");
        }
    }

    #[test]
    fn sabe_quais_arquivos_nao_entram() {
        for sim in [".env", "apps/web/.env.local", ".env.production", "chaves/id_rsa", "loja.pfx"] {
            assert!(do_nome(sim).is_some(), "{sim}");
        }
        for nao in [".env.example", ".env.sample", "src/env.ts", "ambiente.env.md", "public.pem", "README.md"]
        {
            assert!(do_nome(nao).is_none(), "{nao}");
        }
    }

    #[test]
    fn olha_so_o_que_entra() {
        let chave = falsa("ghp_");
        let diff = format!(
            "diff --git a/a.ts b/a.ts\n--- a/a.ts\n+++ b/a.ts\n@@ -1 +1 @@\n-{chave}\n+const a = 1;\n\
             diff --git a/b.ts b/b.ts\n--- a/b.ts\n+++ b/b.ts\n+const b = '{chave}';\n+const c = '{chave}';\n\
             diff --git a/.env b/.env\n--- /dev/null\n+++ b/.env\n+PORTA=3000\n\
             diff --git a/.env.local b/.env.local\n--- a/.env.local\n+++ /dev/null\n-X={chave}\n"
        );
        let achados = no_diff(&diff);
        let nomes: Vec<_> = achados.iter().map(|a| (a.arquivo.as_str(), a.tipo)).collect();
        assert_eq!(nomes, [("b.ts", "um token do GitHub"), (".env", "um arquivo .env")]);
    }

    #[test]
    fn nenhum_segredo_sai_no_erro() {
        let chave = falsa("sk-");
        let texto = format!(
            "Error: 401 Unauthorized\nAuthorization: Bearer {chave}\nDB_PASSWORD=abc123\n\
             url=https://api.loja.com/?token=zzz999&pagina=2\nTypeError: token inválido em login.ts:42\n\
             {COMECO}{PRIVADA}\nMIIEabc\n-----END {PRIVADA}\nfim"
        );
        let limpo = mascarar(&texto);
        for valor in [chave.as_str(), "abc123", "zzz999", "MIIE"] {
            assert!(!limpo.contains(valor), "{valor}: {limpo}");
        }
        for fica in ["401 Unauthorized", "pagina=2", "TypeError: token inválido em login.ts:42", "fim"] {
            assert!(limpo.contains(fica), "{fica}: {limpo}");
        }
    }
}
