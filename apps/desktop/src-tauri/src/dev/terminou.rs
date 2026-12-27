//! "Terminou!": acompanha os builds, os testes e as instalações, e conta como acabaram.
//!
//! De tempos em tempos olha a lista de programas abertos e, só nos que são ferramentas de quem
//! programa, a linha de comando. O que aparece no terminal nunca é lido.

use std::collections::HashMap;

use super::processos::{self, Aberto, Processo};
use super::tarefas::{self, Tarefa, Tipo};

/// Menos que isto a pessoa esperou olhando: não precisa de aviso.
const DEMORADO: f64 = 15.0;
/// Um erro merece aviso mais cedo.
const ERRO: f64 = 6.0;

#[derive(Debug)]
pub enum Aconteceu {
    Comecou(Tarefa),
    /// Uma tarefa que a pessoa mandou rodar, não uma parte de outra.
    Acabou {
        tarefa: Tarefa,
        fim: Fim,
        segundos: f64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fim {
    Certo,
    Errado,
    /// Ctrl+C, ou o terminal foi fechado.
    Parado,
}

struct Rodando {
    id: u32,
    aberto: Aberto,
    tarefa: Tarefa,
    /// Foi aberta por outra tarefa, como o `vite build` de um `npm run build`.
    parte: bool,
}

#[derive(Default)]
pub struct Vigia {
    /// Os que já foram olhados, para não ler a mesma linha de comando de novo.
    vistos: HashMap<u32, String>,
    rodando: Vec<Rodando>,
}

impl Vigia {
    pub fn olhar(&mut self) -> Vec<Aconteceu> {
        self.com(&processos::abertos())
    }

    fn com(&mut self, abertos: &[Processo]) -> Vec<Aconteceu> {
        let mut aconteceu = Vec::new();
        let pais: HashMap<u32, u32> = abertos.iter().map(|p| (p.id, p.pai)).collect();
        // Um número pode ser usado de novo por outro programa.
        self.vistos.retain(|id, nome| abertos.iter().any(|p| p.id == *id && p.nome == *nome));
        let mut novas = Vec::new();
        for p in abertos.iter().filter(|p| tarefas::interessa(&p.nome)) {
            if self.vistos.contains_key(&p.id) {
                continue;
            }
            self.vistos.insert(p.id, p.nome.clone());
            let Some(aberto) = Aberto::novo(p.id) else { continue };
            let Some(tarefa) = aberto.linha().and_then(|l| tarefas::reconhecer(&p.nome, &l)) else {
                continue;
            };
            novas.push(Rodando { id: p.id, aberto, tarefa, parte: false });
        }
        let de_antes = self.rodando.len();
        self.rodando.append(&mut novas);
        for i in de_antes..self.rodando.len() {
            let parte = descende(self.rodando[i].id, &pais, &self.rodando);
            self.rodando[i].parte = parte;
            aconteceu.push(Aconteceu::Comecou(self.rodando[i].tarefa.clone()));
        }
        self.rodando.retain(|r| {
            let Some(codigo) = r.aberto.terminou() else { return true };
            if !r.parte {
                aconteceu.push(Aconteceu::Acabou {
                    tarefa: r.tarefa.clone(),
                    fim: fim(codigo),
                    segundos: r.aberto.durou(),
                });
            }
            false
        });
        aconteceu
    }
}

/// Algum programa acima dele também é uma tarefa.
fn descende(id: u32, pais: &HashMap<u32, u32>, rodando: &[Rodando]) -> bool {
    let mut atual = id;
    // Um pai que já fechou pode ter o número de outro; o limite evita dar voltas.
    for _ in 0..12 {
        let Some(pai) = pais.get(&atual) else { return false };
        if rodando.iter().any(|r| r.id == *pai) {
            return true;
        }
        atual = *pai;
    }
    false
}

pub fn fim(codigo: u32) -> Fim {
    const CTRL_C: u32 = 0xC000_013A;
    match codigo {
        0 => Fim::Certo,
        CTRL_C | 130 | 143 | u32::MAX => Fim::Parado,
        _ => Fim::Errado,
    }
}

/// O recado de quando acaba, se valer a pena interromper a pessoa.
pub fn recado(tarefa: &Tarefa, fim: Fim, segundos: f64) -> Option<String> {
    let (nome, tempo) = (curto(&tarefa.nome), duracao(segundos));
    match (fim, tarefa.tipo) {
        // O Push rápido demais e o parado de propósito não são novidade para ninguém.
        // O PR já teve seu aviso na hora de abrir: ao terminar, nada a dizer.
        (_, Tipo::Push | Tipo::PR) | (Fim::Parado, _) => None,
        (Fim::Certo, _) if segundos < DEMORADO => None,
        (Fim::Errado, _) if segundos < ERRO => None,
        (Fim::Certo, Tipo::Teste) => Some(format!("Tudo verde! \u{201c}{nome}\u{201d} passou em {tempo}.")),
        (Fim::Certo, Tipo::Instalacao) => {
            Some(format!("Terminou! \u{201c}{nome}\u{201d} instalou tudo em {tempo}."))
        }
        (Fim::Certo, Tipo::Deploy) => Some(format!("Foi para o ar! \u{201c}{nome}\u{201d} levou {tempo}.")),
        (Fim::Certo, Tipo::Build) => Some(format!("Terminou! \u{201c}{nome}\u{201d} deu certo em {tempo}.")),
        (Fim::Errado, _) => Some(format!(
            "Deu erro em \u{201c}{nome}\u{201d}, depois de {tempo}. Copie o erro e diga \u{201c}ei Pingo, explica esse erro\u{201d}."
        )),
    }
}

/// O nome cabe no balão.
pub fn curto(nome: &str) -> String {
    if nome.chars().count() <= 40 {
        return nome.to_string();
    }
    nome.chars().take(39).chain(['…']).collect()
}

pub fn duracao(segundos: f64) -> String {
    let segundos = segundos.round() as u64;
    let (horas, minutos, resto) = (segundos / 3600, segundos / 60 % 60, segundos % 60);
    match (horas, minutos) {
        (0, 0) => format!("{resto} s"),
        (0, _) if resto == 0 => format!("{minutos} min"),
        (0, _) => format!("{minutos} min e {resto} s"),
        _ => format!("{horas} h e {minutos} min"),
    }
}

#[cfg(test)]
mod testes {
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant};

    use super::*;

    fn tarefa(tipo: Tipo) -> Tarefa {
        Tarefa { tipo, nome: "npm run build".into() }
    }

    #[test]
    fn so_interrompe_quando_vale_a_pena() {
        assert_eq!(recado(&tarefa(Tipo::Build), Fim::Certo, 4.0), None);
        assert_eq!(recado(&tarefa(Tipo::Build), Fim::Errado, 2.0), None);
        assert_eq!(recado(&tarefa(Tipo::Build), Fim::Parado, 400.0), None);
        assert_eq!(recado(&tarefa(Tipo::Push), Fim::Certo, 40.0), None);
        let certo = recado(&tarefa(Tipo::Build), Fim::Certo, 80.0).unwrap();
        assert_eq!(certo, "Terminou! \u{201c}npm run build\u{201d} deu certo em 1 min e 20 s.");
        assert!(recado(&tarefa(Tipo::Teste), Fim::Errado, 9.0).unwrap().contains("Deu erro"));
    }

    #[test]
    fn conta_o_tempo_como_gente() {
        assert_eq!(duracao(9.6), "10 s");
        assert_eq!(duracao(120.0), "2 min");
        assert_eq!(duracao(3_725.0), "1 h e 2 min");
    }

    #[test]
    fn sabe_como_acabou() {
        assert_eq!(
            [0, 1, 101, 0xC000_013A, 130].map(fim),
            [Fim::Certo, Fim::Errado, Fim::Errado, Fim::Parado, Fim::Parado]
        );
    }

    /// Um programa de mentira com nome de ferramenta: uma cópia do `cmd.exe` chamada `make.exe`.
    fn ferramenta(pasta: &std::path::Path, resto: &str) -> Child {
        let programa = pasta.join("make.exe");
        if !programa.exists() {
            let cmd = std::env::var("ComSpec").unwrap();
            std::fs::copy(cmd, &programa).unwrap();
        }
        Command::new(programa).raw_arg(resto).creation_flags(0x0800_0000).spawn().unwrap()
    }

    #[test]
    fn acompanha_do_comeco_ao_fim_e_junta_as_partes() {
        let pasta = std::env::temp_dir().join(format!("pingo-terminou-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        // Um dentro do outro: só o de fora conta.
        let dentro = pasta.join("make.exe");
        let linha = format!("/d /c \"\"{}\" /d /c \"ping -n 2 127.0.0.1 >nul\" & exit 3\"", dentro.display());
        let mut filho = ferramenta(&pasta, &linha);
        let meu = std::process::id();
        let (mut vigia, mut comecaram, mut acabaram) = (Vigia::default(), 0, Vec::new());
        let comeco = Instant::now();
        while acabaram.is_empty() && comeco.elapsed() < Duration::from_secs(15) {
            // Só os desta prova: outros programas do computador não entram.
            let todos = processos::abertos();
            let pais: HashMap<u32, u32> = todos.iter().map(|p| (p.id, p.pai)).collect();
            let meus = |p: &&Processo| {
                let avo = pais.get(&p.pai).copied();
                p.nome == "make" && (p.pai == meu || avo == Some(meu))
            };
            let meus: Vec<Processo> = todos.iter().filter(meus).cloned().collect();
            for a in vigia.com(&meus) {
                match a {
                    Aconteceu::Comecou(_) => comecaram += 1,
                    Aconteceu::Acabou { tarefa, fim, segundos } => {
                        acabaram.push((tarefa.nome, fim, segundos))
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        filho.wait().unwrap();
        let _ = std::fs::remove_dir_all(&pasta);
        assert_eq!(comecaram, 2);
        assert_eq!(acabaram.len(), 1);
        assert_eq!((acabaram[0].0.as_str(), acabaram[0].1), ("make", Fim::Errado));
        assert!((0.5..10.0).contains(&acabaram[0].2));
    }
}
