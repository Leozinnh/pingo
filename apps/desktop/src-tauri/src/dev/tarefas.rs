//! Reconhece, pela linha de comando de um programa, um build, um teste, uma instalação de pacotes
//! ou um deploy. São só contas: nada aqui olha o computador.

/// O que está rodando.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Build,
    Teste,
    Instalacao,
    Deploy,
    /// `git push`, para o ramo que a linha de comando disser.
    Push,
    /// Abrir um pull request (ou merge request): `gh pr create`, `glab mr create`.
    PR,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tarefa {
    pub tipo: Tipo,
    /// Como a pessoa a conhece: "npm run build".
    pub nome: String,
}

/// Os programas que valem a pena olhar. Os outros nem são abertos.
const PROGRAMAS: [&str; 44] = [
    "node",
    "bun",
    "deno",
    "cargo",
    "dotnet",
    "msbuild",
    "go",
    "java",
    "python",
    "python3",
    "py",
    "pytest",
    "pip",
    "pip3",
    "uv",
    "poetry",
    "php",
    "phpunit",
    "cmake",
    "ninja",
    "make",
    "mingw32-make",
    "docker",
    "git",
    "gh",
    "glab",
    "kubectl",
    "helm",
    "terraform",
    "tofu",
    "flyctl",
    "fly",
    "vercel",
    "netlify",
    "wrangler",
    "firebase",
    "eb",
    "cdk",
    "pnpm",
    "yarn",
    "npm",
    "flutter",
    "dart",
    "esbuild",
];

/// `programa` é o nome do executável, sem o ".exe".
pub fn interessa(programa: &str) -> bool {
    PROGRAMAS.contains(&programa)
}

/// Separa a linha de comando como o Windows faz: por espaços, com aspas em volta do que tem espaço.
pub fn separar(linha: &str) -> Vec<String> {
    let (mut partes, mut atual, mut aspas, mut tem) = (Vec::new(), String::new(), false, false);
    for letra in linha.chars() {
        match letra {
            '"' => (aspas, tem) = (!aspas, true),
            c if c.is_whitespace() && !aspas => {
                if std::mem::take(&mut tem) {
                    partes.push(std::mem::take(&mut atual));
                }
            }
            c => {
                atual.push(c);
                tem = true;
            }
        }
    }
    if tem {
        partes.push(atual);
    }
    partes
}

/// A tarefa desta linha de comando, se for uma das que terminam e interessam.
pub fn reconhecer(programa: &str, linha: &str) -> Option<Tarefa> {
    let partes = separar(linha);
    let mut resto: Vec<&str> = partes.iter().skip(1).map(String::as_str).collect();
    match programa {
        "node" | "php" => {
            // O programa de verdade é o primeiro arquivo; antes dele só há opções do próprio Node.
            let onde = resto.iter().position(|p| !p.starts_with('-'))?;
            let ferramenta = do_script(resto[onde]);
            ferramenta_com(&ferramenta, &resto[onde + 1..])
        }
        "python" | "python3" | "py" => {
            // "-X utf8" e "-W ignore" gastam a palavra seguinte.
            let valor = |i: usize| i > 0 && ["-X", "-W"].contains(&resto[i - 1]);
            let onde =
                (0..resto.len()).find(|&i| resto[i] == "-m" || !resto[i].starts_with('-') && !valor(i))?;
            let modulo = if resto[onde] == "-m" { onde + 1 } else { onde };
            ferramenta_com(&do_script(resto.get(modulo)?), &resto[modulo + 1..])
        }
        "java" => {
            let onde = resto.iter().position(|p| {
                p.ends_with("GradleWrapperMain") || p.ends_with("GradleMain") || p.ends_with(".Launcher")
            });
            let onde = onde.or_else(|| resto.iter().position(|p| p.ends_with("gradle-wrapper.jar")))?;
            let nome = if resto[onde].ends_with(".Launcher") { "mvn" } else { "gradle" };
            ferramenta_com(nome, &resto[onde + 1..])
        }
        "cargo" => {
            resto.retain(|p| !p.starts_with('+'));
            ferramenta_com(programa, &resto)
        }
        _ => ferramenta_com(programa, &resto),
    }
}

/// O nome da ferramenta em um caminho como `…\node_modules\npm\bin\npm-cli.js`.
fn do_script(caminho: &str) -> String {
    let caminho = caminho.replace('\\', "/").to_lowercase();
    let arquivo = caminho.rsplit('/').next().unwrap_or("");
    let nome = arquivo.split('.').next().unwrap_or("").trim_end_matches("-cli").to_string();
    // `vite/bin/vite.js` já diz tudo; `playwright/cli.js` e `vercel/dist/index.js` não.
    if !["cli", "index", "main", "bin", "run", "ng"].contains(&nome.as_str()) {
        return nome;
    }
    let Some((_, pacote)) = caminho.rsplit_once("node_modules/") else { return nome };
    let mut partes = pacote.split('/');
    let primeiro = partes.next().unwrap_or("");
    let pacote = if primeiro.starts_with('@') { partes.next().unwrap_or("") } else { primeiro };
    if primeiro == "@angular" { "ng".into() } else { pacote.trim_end_matches("-cli").to_string() }
}

/// Opções que gastam a palavra seguinte.
const COM_VALOR: [&str; 14] = [
    "--prefix",
    "-C",
    "--cwd",
    "--filter",
    "-w",
    "--workspace",
    "--dir",
    "-c",
    "-f",
    "--file",
    "-n",
    "--namespace",
    "--git-dir",
    "--work-tree",
];

/// As palavras que não são opções.
fn palavras<'a>(partes: &[&'a str]) -> Vec<&'a str> {
    let mut palavras = Vec::new();
    let mut pular = false;
    for parte in partes {
        if std::mem::take(&mut pular) {
            continue;
        }
        if parte.starts_with('-') {
            pular = COM_VALOR.contains(parte);
        } else {
            palavras.push(*parte);
        }
    }
    palavras
}

fn ferramenta_com(ferramenta: &str, partes: &[&str]) -> Option<Tarefa> {
    // Ajuda, versão e o que o editor roda sozinho por baixo não são da pessoa.
    let do_editor = |p: &&str| {
        p.starts_with("--message-format") || p.to_lowercase().contains("/nodemode") || p.contains("nodeReuse")
    };
    let so_mostra = ["--help", "-h", "--version", "--dry-run"];
    if partes.iter().any(do_editor) || partes.iter().any(|p| so_mostra.contains(p)) {
        return None;
    }
    let tem = |opcoes: &[&str]| partes.iter().any(|p| opcoes.contains(p));
    let palavras = palavras(partes);
    let (primeira, segunda) = (palavras.first().copied(), palavras.get(1).copied());
    let tarefa = |tipo, nome: &str| Some(Tarefa { tipo, nome: nome.to_string() });
    let como = |tipo| {
        let nome = std::iter::once(ferramenta).chain(primeira).collect::<Vec<_>>().join(" ");
        Some(Tarefa { tipo, nome })
    };
    let vigiando = tem(&["--watch", "-w", "--serve", "--watchAll", "--ui"]);

    match ferramenta {
        "npm" | "pnpm" | "yarn" | "bun" => match primeira {
            None if ferramenta == "yarn" => tarefa(Tipo::Instalacao, "yarn install"),
            None => None,
            Some("run" | "run-script" | "rum") => do_projeto(ferramenta, "run ", segunda?),
            Some("install" | "i" | "ci" | "add" | "isntall") => como(Tipo::Instalacao),
            Some("test" | "t" | "tst") => tarefa(Tipo::Teste, &format!("{ferramenta} test")),
            Some("publish") => como(Tipo::Deploy),
            Some("exec" | "x" | "dlx") => {
                let onde = partes.iter().position(|p| Some(*p) == segunda)?;
                ferramenta_com(segunda?, &partes[onde + 1..])
            }
            // `npm build` não roda nada; nos outros, o "run" é opcional.
            Some(script) if ferramenta != "npm" => do_projeto(ferramenta, "", script),
            Some(_) => None,
        },
        "npx" | "bunx" => {
            let onde = partes.iter().position(|p| Some(*p) == primeira)?;
            ferramenta_com(primeira?, &partes[onde + 1..])
        }
        "vite" | "next" | "nuxt" | "nuxi" | "astro" | "tauri" | "electron-builder" | "parcel"
        | "remotion" | "expo" | "nest" | "gatsby" | "turbo" | "nx" => match primeira {
            Some("build" | "render" | "export") if !vigiando => como(Tipo::Build),
            Some("test") => como(Tipo::Teste),
            Some("run") => do_projeto(ferramenta, "run ", segunda?),
            _ => None,
        },
        "ng" => match primeira {
            Some("build" | "b") if !vigiando => tarefa(Tipo::Build, "ng build"),
            Some("test" | "e2e") if tem(&["--watch=false", "--no-watch"]) => como(Tipo::Teste),
            Some("deploy") => como(Tipo::Deploy),
            _ => None,
        },
        "tsc" | "vue-tsc" | "webpack" | "rollup" | "tsup" | "esbuild" => {
            let servindo = vigiando || matches!(primeira, Some("serve" | "watch"));
            (!servindo).then(|| Tarefa { tipo: Tipo::Build, nome: ferramenta.into() })
        }
        "jest" | "mocha" | "ava" | "phpunit" | "pytest" | "eslint" | "unittest" | "nose2" | "tox" => {
            (!vigiando).then(|| Tarefa { tipo: Tipo::Teste, nome: ferramenta.into() })
        }
        // Sem o "run", ele fica aberto esperando mudanças.
        "vitest" => (primeira == Some("run") || tem(&["--run"]))
            .then(|| Tarefa { tipo: Tipo::Teste, nome: "vitest".into() }),
        "playwright" => (primeira == Some("test") && !vigiando)
            .then(|| Tarefa { tipo: Tipo::Teste, nome: "playwright test".into() }),
        "cypress" => {
            (primeira == Some("run")).then(|| Tarefa { tipo: Tipo::Teste, nome: "cypress run".into() })
        }
        "cargo" => match primeira {
            Some("build" | "b" | "check" | "c" | "clippy" | "doc" | "rustc") => como(Tipo::Build),
            Some("test" | "t" | "bench" | "nextest") => como(Tipo::Teste),
            Some("install") => como(Tipo::Instalacao),
            Some("publish") => como(Tipo::Deploy),
            Some("tauri") if segunda == Some("build") => tarefa(Tipo::Build, "cargo tauri build"),
            _ => None,
        },
        "dotnet" => match primeira {
            Some("build" | "publish" | "pack" | "msbuild") => como(Tipo::Build),
            Some("test") => como(Tipo::Teste),
            Some("restore") => como(Tipo::Instalacao),
            _ => None,
        },
        "msbuild" | "ninja" | "make" | "mingw32-make" => match primeira {
            Some(alvo) if alvo.contains("test") => como(Tipo::Teste),
            Some("deploy" | "publish" | "release") => como(Tipo::Deploy),
            _ => tarefa(Tipo::Build, ferramenta),
        },
        "cmake" => tem(&["--build"]).then(|| Tarefa { tipo: Tipo::Build, nome: "cmake --build".into() }),
        "go" => match primeira {
            Some("build" | "install") => como(Tipo::Build),
            Some("test") => como(Tipo::Teste),
            _ => None,
        },
        "flutter" | "dart" => match primeira {
            Some("build") => como(Tipo::Build),
            Some("test") => como(Tipo::Teste),
            Some("pub") => como(Tipo::Instalacao),
            _ => None,
        },
        "gradle" | "mvn" => {
            let alguma = |nomes: &[&str]| {
                palavras.iter().copied().find(|p| {
                    let p = p.rsplit(':').next().unwrap_or(p).to_lowercase();
                    nomes.iter().any(|n| p.starts_with(n))
                })
            };
            let nome = |alvo: &str| format!("{ferramenta} {alvo}");
            if let Some(alvo) = alguma(&["deploy", "publish"]) {
                tarefa(Tipo::Deploy, &nome(alvo))
            } else if let Some(alvo) = alguma(&["test", "check", "verify", "connected"]) {
                tarefa(Tipo::Teste, &nome(alvo))
            } else {
                let alvo = alguma(&["build", "assemble", "package", "install", "compile", "bundle"])?;
                tarefa(Tipo::Build, &nome(alvo))
            }
        }
        "pip" | "pip3" | "uv" | "poetry" | "composer" => match primeira {
            Some("install" | "sync" | "update" | "add" | "require") => como(Tipo::Instalacao),
            Some("publish") => como(Tipo::Deploy),
            _ => None,
        },
        "manage" | "artisan" => (primeira == Some("test"))
            .then(|| Tarefa { tipo: Tipo::Teste, nome: format!("{ferramenta} test") }),
        "docker" => match (primeira, segunda) {
            (Some("build"), _) | (Some("buildx" | "compose"), Some("build")) => {
                tarefa(Tipo::Build, "docker build")
            }
            (Some("push"), _) | (Some("compose"), Some("push")) => tarefa(Tipo::Deploy, "docker push"),
            _ => None,
        },
        "git" => {
            // As opções do próprio Git vêm antes do comando; o ramo, depois.
            (primeira == Some("push") && !tem(&["--delete", "-d", "-n"])).then(|| Tarefa {
                tipo: Tipo::Push,
                nome: std::iter::once("git").chain(palavras.iter().copied()).collect::<Vec<_>>().join(" "),
            })
        }
        "vercel" | "vc" => (matches!(primeira, None | Some("deploy" | "promote")) || tem(&["--prod"]))
            .then(|| Tarefa { tipo: Tipo::Deploy, nome: "vercel".into() }),
        "netlify" | "ntl" | "wrangler" | "firebase" | "serverless" | "sls" | "flyctl" | "fly" | "eb"
        | "cdk" | "gh-pages" | "surge" | "railway" | "sst" => match primeira {
            Some("deploy" | "publish" | "up") => como(Tipo::Deploy),
            _ if ["gh-pages", "surge"].contains(&ferramenta) => tarefa(Tipo::Deploy, ferramenta),
            _ => None,
        },
        "gh" => match (primeira, segunda) {
            (Some("release"), Some("create")) => {
                tarefa(Tipo::Deploy, "gh release create")
            }
            (Some("pr"), Some("create")) => tarefa(Tipo::PR, "gh pr create"),
            _ => None,
        },
        "glab" => (primeira == Some("mr") && segunda == Some("create"))
            .then(|| Tarefa { tipo: Tipo::PR, nome: "glab mr create".into() }),
        "kubectl" => matches!(primeira, Some("apply" | "rollout" | "set" | "replace"))
            .then(|| Tarefa { tipo: Tipo::Deploy, nome: format!("kubectl {}", primeira.unwrap_or("")) }),
        "helm" => matches!(primeira, Some("upgrade" | "install"))
            .then(|| Tarefa { tipo: Tipo::Deploy, nome: "helm upgrade".into() }),
        "terraform" | "tofu" | "pulumi" => matches!(primeira, Some("apply" | "up"))
            .then(|| Tarefa { tipo: Tipo::Deploy, nome: "terraform apply".into() }),
        _ => None,
    }
}

/// Um script do `package.json`: só o nome diz o que ele faz.
fn do_projeto(ferramenta: &str, meio: &str, script: &str) -> Option<Tarefa> {
    let nome = script.to_lowercase();
    let palavras: Vec<&str> = nome.split([':', '-', '_', '.']).collect();
    let tem = |nomes: &[&str]| palavras.iter().any(|p| nomes.contains(p));
    let tipo = if tem(&["deploy", "publish", "release", "ship"]) {
        Tipo::Deploy
    } else if tem(&["watch", "dev", "start", "serve", "preview", "storybook"]) {
        // Estes ficam abertos: não há o que avisar.
        return None;
    } else if tem(&["test", "tests", "teste", "testes", "spec", "e2e", "lint", "check", "typecheck", "unit"])
    {
        Tipo::Teste
    } else if tem(&["build", "dist", "compile", "bundle", "instalador", "package", "make", "render"]) {
        Tipo::Build
    } else {
        return None;
    };
    Some(Tarefa { tipo, nome: format!("{ferramenta} {meio}{script}") })
}

/// Este `git push` vai para um ramo que costuma ir para o ar? `None` quando a linha não diz o ramo.
pub fn push_para_o_ar(nome: &str) -> Option<bool> {
    // git push <remoto> <ramo>
    let ramo = nome.split(' ').nth(3)?;
    let destino = ramo.rsplit(':').next().unwrap_or(ramo).trim_start_matches('+');
    if destino == "HEAD" {
        return None;
    }
    Some(ramo_do_ar(destino) || e_versao(destino))
}

pub fn ramo_do_ar(ramo: &str) -> bool {
    let ramo = ramo.trim_start_matches("refs/heads/").to_lowercase();
    ["main", "master", "prod", "production", "producao", "release", "deploy", "gh-pages", "live"]
        .contains(&ramo.as_str())
}

/// Uma etiqueta de versão, como "v1.2.0".
fn e_versao(ramo: &str) -> bool {
    let ramo = ramo.trim_start_matches("refs/tags/");
    let numeros = ramo.strip_prefix('v').unwrap_or(ramo);
    numeros.contains('.') && numeros.starts_with(|c: char| c.is_ascii_digit())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tipo(programa: &str, linha: &str) -> Option<(Tipo, String)> {
        reconhecer(programa, linha).map(|t| (t.tipo, t.nome))
    }

    #[test]
    fn reconhece_o_que_a_pessoa_roda_todo_dia() {
        let npm = r#""C:\Program Files\nodejs\node.exe" "C:\Program Files\nodejs/node_modules/npm/bin/npm-cli.js" "#;
        for (programa, linha, esperado, nome) in [
            ("node", format!("{npm}run build"), Tipo::Build, "npm run build"),
            ("node", format!("{npm}--prefix apps/web run test:unit"), Tipo::Teste, "npm run test:unit"),
            ("node", format!("{npm}install"), Tipo::Instalacao, "npm install"),
            ("node", format!("{npm}ci"), Tipo::Instalacao, "npm ci"),
            ("node", format!("{npm}t"), Tipo::Teste, "npm test"),
            ("node", format!("{npm}run deploy:prod"), Tipo::Deploy, "npm run deploy:prod"),
            ("node", r"node D:\app\node_modules\.bin\..\vite\bin\vite.js build".into(), Tipo::Build, "vite build"),
            ("node", r"node D:\app\node_modules\playwright\cli.js test".into(), Tipo::Teste, "playwright test"),
            ("node", r"node C:\x\node_modules\vercel\dist\index.js --prod".into(), Tipo::Deploy, "vercel"),
            ("node", r"node C:\x\npx-cli.js wrangler deploy".into(), Tipo::Deploy, "wrangler deploy"),
            ("node", r"node C:\x\yarn.js".into(), Tipo::Instalacao, "yarn install"),
            ("node", r"node C:\x\pnpm.cjs build".into(), Tipo::Build, "pnpm build"),
            ("cargo", "cargo +nightly test --offline".into(), Tipo::Teste, "cargo test"),
            ("cargo", "cargo.exe build --release".into(), Tipo::Build, "cargo build"),
            ("dotnet", "dotnet build Loja.sln".into(), Tipo::Build, "dotnet build"),
            ("python", "python -X utf8 -m pytest -q".into(), Tipo::Teste, "pytest"),
            ("python", r"python manage.py test".into(), Tipo::Teste, "manage test"),
            (
                "java",
                r"java -Xmx64m -classpath C:\a\gradle\wrapper\gradle-wrapper.jar org.gradle.wrapper.GradleWrapperMain :app:assembleDebug".into(),
                Tipo::Build,
                "gradle :app:assembleDebug",
            ),
            ("docker", "docker push loja/api:1.2".into(), Tipo::Deploy, "docker push"),
            ("kubectl", "kubectl -n prod apply -f k8s.yaml".into(), Tipo::Deploy, "kubectl apply"),
            ("git", "git push origin main".into(), Tipo::Push, "git push origin main"),
            ("git", "git -C D:/loja push".into(), Tipo::Push, "git push"),
            ("gh", "gh release create v1.0".into(), Tipo::Deploy, "gh release create"),
            ("gh", "gh pr create --fill".into(), Tipo::PR, "gh pr create"),
            ("glab", "glab mr create --fill".into(), Tipo::PR, "glab mr create"),
        ] {
            assert_eq!(tipo(programa, &linha), Some((esperado, nome.into())), "{linha}");
        }
    }

    #[test]
    fn servidor_editor_e_ajuda_ficam_de_fora() {
        for (programa, linha) in [
            ("node", r"node C:\x\npm-cli.js run dev"),
            ("node", r"node C:\x\npm-cli.js run start:dev"),
            ("node", r"node C:\x\npm-cli.js run build:watch"),
            ("node", r"node C:\x\npm-cli.js run qualquer"),
            ("node", r"node C:\x\npm-cli.js --version"),
            ("node", r"node C:\x\node_modules\vite\bin\vite.js"),
            ("node", r"node C:\x\node_modules\typescript\lib\tsc.js --watch"),
            ("node", r"node C:\x\node_modules\vitest\vitest.mjs"),
            ("node", r"node server.js"),
            ("node", r"node"),
            ("cargo", "cargo check --workspace --message-format=json"),
            ("cargo", "cargo run"),
            ("dotnet", r"dotnet C:\sdk\MSBuild.dll /nodemode:1 /nodeReuse:true"),
            ("dotnet", "dotnet run"),
            ("python", "python servidor.py"),
            ("java", "java -jar loja.jar"),
            ("git", "git status"),
            ("git", "git push --dry-run origin main"),
            ("git", "git push origin --delete velho"),
            ("vercel", "vercel logs"),
            ("docker", "docker run nginx"),
            ("gh", "gh pr list"),
            ("gh", "gh pr view 12"),
            ("glab", "glab mr list"),
        ] {
            assert_eq!(tipo(programa, linha), None, "{linha}");
        }
    }

    #[test]
    fn sabe_quando_o_push_vai_para_o_ar() {
        assert_eq!(push_para_o_ar("git push origin main"), Some(true));
        assert_eq!(push_para_o_ar("git push origin HEAD:master"), Some(true));
        assert_eq!(push_para_o_ar("git push origin v1.4.0"), Some(true));
        assert_eq!(push_para_o_ar("git push origin ajuste-do-menu"), Some(false));
        assert_eq!(push_para_o_ar("git push origin HEAD"), None);
        assert_eq!(push_para_o_ar("git push"), None);
    }

    #[test]
    fn separa_como_o_windows() {
        assert_eq!(
            separar(r#""C:\Program Files\x.exe"  a "b c" """#),
            [r"C:\Program Files\x.exe", "a", "b c", ""]
        );
    }
}
