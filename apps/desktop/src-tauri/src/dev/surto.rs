//! Os surtos em tela cheia, para quando a vida de quem programa pede drama: o mesmo exagero da
//! sexta-feira, em outros momentos. Nenhum impede nada.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::sexta::relogio;
use super::tarefas::Tipo;
use super::terminou::{self, Fim};
use crate::agenda;
use crate::ausencia::{self, Dizeres, Estilo, Luz, Turma};
use crate::mascote::{self, Anim, Controle};
use crate::voz::{self, Fala};

/// O mesmo erro, tantas vezes seguidas.
const TEIMOSIA: u32 = 3;
/// Uma instalação destas baixou a internet, em segundos.
const INTERMINAVEL: f64 = 120.0;
/// Sem ninguém há este tempo, em segundos, o surto não teria plateia.
const SOZINHO: f64 = 90.0;

/// O último surto de qualquer tipo, com o da sexta.
static ULTIMO: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surto {
    /// `git push --force` em um ramo que é de todos.
    Forca,
    /// Um merge que não se resolveu sozinho.
    Conflito,
    /// O mesmo comando quebrou de novo.
    DeNovo,
    /// E, depois de tanto quebrar, funcionou.
    Compilou,
    /// Uma chave indo para o commit.
    Segredo,
    /// Programando de madrugada.
    Madrugada,
    /// Um `npm install` sem fim.
    Internet,
    /// Sexta, depois das 16:30.
    Sextou,
}

pub const TODOS: [Surto; 8] = [
    Surto::Forca,
    Surto::Conflito,
    Surto::DeNovo,
    Surto::Compilou,
    Surto::Segredo,
    Surto::Madrugada,
    Surto::Internet,
    Surto::Sextou,
];

const AMARELO: [u8; 3] = [255, 204, 0];

static FORCA: Estilo = Estilo {
    fundo: [38, 16, 2],
    forte: [240, 104, 16],
    faixa: AMARELO,
    luz: Luz::Sirenes,
    turma: Turma::Correndo,
    cantos: Some(Anim::Susto),
    caindo: &["a3f9c1e", "7b02d4f", "e91c0aa", "c0ffee1", "deadbee", "f00ba47"],
    confete: false,
};
static CONFLITO: Estilo = Estilo {
    fundo: [26, 6, 40],
    forte: [168, 52, 232],
    faixa: [255, 146, 60],
    luz: Luz::Sirenes,
    turma: Turma::Brigando,
    cantos: None,
    caindo: &["<<<<<<< HEAD", "=======", ">>>>>>> main"],
    confete: false,
};
static DE_NOVO: Estilo = Estilo {
    fundo: [36, 6, 14],
    forte: [214, 30, 78],
    faixa: [255, 214, 90],
    luz: Luz::Nenhuma,
    turma: Turma::Parados(&[Anim::Bug, Anim::Tonto, Anim::Pato, Anim::Lupa, Anim::Bug]),
    cantos: None,
    caindo: &["undefined", "NaN", "null", "exit code 1", "404", "[object Object]"],
    confete: false,
};
static COMPILOU: Estilo = Estilo {
    fundo: [2, 30, 18],
    forte: [22, 160, 82],
    faixa: [150, 240, 120],
    luz: Luz::Nenhuma,
    turma: Turma::Parados(&[Anim::Dancar, Anim::Compilou, Anim::Guitarra, Anim::Festa, Anim::Dancar]),
    cantos: None,
    caindo: &[],
    confete: true,
};
static SEGREDO: Estilo = Estilo {
    fundo: [40, 2, 6],
    forte: [232, 28, 44],
    faixa: AMARELO,
    luz: Luz::Sirenes,
    turma: Turma::Correndo,
    cantos: Some(Anim::Susto),
    caindo: &["********", "****", "******"],
    confete: false,
};
static MADRUGADA: Estilo = Estilo {
    fundo: [4, 6, 34],
    forte: [62, 84, 214],
    faixa: [168, 190, 255],
    luz: Luz::Lua,
    turma: Turma::Parados(&[
        Anim::Cochilo,
        Anim::CafeBeber,
        Anim::Espreguicar,
        Anim::Cochilo,
        Anim::CafeBeber,
    ]),
    cantos: None,
    caindo: &["z", "Z", "zZz"],
    confete: false,
};
static INTERNET: Estilo = Estilo {
    fundo: [2, 22, 38],
    forte: [14, 126, 206],
    faixa: [110, 226, 236],
    luz: Luz::Nenhuma,
    turma: Turma::Correndo,
    cantos: Some(Anim::Pizza),
    caindo: &["left-pad", "is-odd", "is-even", "is-number", "lodash", "node_modules"],
    confete: false,
};
static SEXTOU: Estilo = Estilo {
    fundo: [44, 10, 40],
    forte: [236, 62, 120],
    faixa: [255, 200, 70],
    luz: Luz::Nenhuma,
    turma: Turma::Parados(&[
        Anim::Guitarra,
        Anim::Dancar,
        Anim::Pizza,
        Anim::Malabarismo,
        Anim::Dancar,
        Anim::Guitarra,
    ]),
    cantos: None,
    caindo: &[],
    confete: true,
};

/// O que entra nas frases. O que faltar vira uma frase sem isso.
#[derive(Clone, Debug, Default)]
pub struct Detalhe {
    /// O comando, o arquivo ou o ramo.
    pub nome: String,
    pub projeto: String,
    /// Tentativas, arquivos ou segundos.
    pub quanto: u32,
}

impl Surto {
    pub fn fala(self) -> Fala {
        match self {
            Surto::Forca => Fala::Forca,
            Surto::Conflito => Fala::Conflito,
            Surto::DeNovo => Fala::DeNovo,
            Surto::Compilou => Fala::Compilou,
            Surto::Segredo => Fala::Segredo,
            Surto::Madrugada => Fala::Madrugada,
            Surto::Internet => Fala::Internet,
            Surto::Sextou => Fala::Sextou,
        }
    }

    /// O que ele faz quando não dá para usar a tela toda.
    pub fn ato(self) -> Anim {
        match self {
            Surto::Forca | Surto::Segredo => Anim::Susto,
            Surto::Conflito | Surto::DeNovo => Anim::Bug,
            Surto::Compilou => Anim::Compilou,
            Surto::Madrugada => Anim::Cochilo,
            Surto::Internet => Anim::Tombo,
            Surto::Sextou => Anim::Dancar,
        }
    }

    /// Quanto tempo depois do último surto este já pode vir.
    fn folego(self) -> Duration {
        Duration::from_secs(match self {
            // O conserto costuma vir logo depois do "de novo", e é o final feliz dele.
            Surto::Segredo | Surto::Compilou => 20,
            Surto::Forca => 4 * 60,
            _ => 10 * 60,
        })
    }

    /// O surto por um motivo de verdade. `depois` roda quando ele acaba, com o que há de útil para
    /// dizer. `false`, sem mostrar nada, se não é hora para isso.
    pub fn mostrar(self, pingo: Controle, detalhe: Detalhe, depois: impl FnOnce() + Send + 'static) -> bool {
        // Escondido, em um jogo ou sem ninguém por perto, um balão basta.
        let com_plateia = mascote::a_vista()
            && mascote::telas_cheias().is_empty()
            && !mascote::tela_bloqueada()
            && mascote::sem_uso() < SOZINHO;
        if !com_plateia || !tomar_folego(self.folego()) {
            return false;
        }
        std::thread::spawn(move || {
            encenar(pingo, &self.dizeres(&detalhe, relogio(agenda::agora())), self.fala(), self.ato());
            depois();
        });
        true
    }

    /// Para mostrar aos amigos, a qualquer hora.
    pub fn ensaiar(self, pingo: Controle) {
        let dizeres = self.dizeres(&Detalhe::default(), relogio(agenda::agora()));
        encenar(pingo, &dizeres, self.fala(), self.ato());
        pingo.responder("Era só um ensaio! Mas eu fico de olho de verdade.".into());
    }

    /// O que ele diz depois de surtar por causa de um comando.
    pub fn no_fim(self, d: &Detalhe) -> String {
        let nome = terminou::curto(&d.nome);
        match self {
            Surto::DeNovo => format!(
                "\u{201c}{nome}\u{201d} quebrou {} vezes seguidas. Copie o erro e diga \u{201c}ei Pingo, explica esse erro\u{201d}: eu ajudo!",
                d.quanto
            ),
            Surto::Compilou => {
                format!(
                    "\u{201c}{nome}\u{201d} deu certo na tentativa {}! Faça um commit agora, enquanto funciona.",
                    d.quanto
                )
            }
            _ => format!(
                "\u{201c}{nome}\u{201d} terminou, depois de {}. Pode voltar!",
                terminou::duracao(d.quanto as f64)
            ),
        }
    }

    pub fn dizeres(self, d: &Detalhe, (_, hora, minuto): (i64, i64, i64)) -> Dizeres {
        let nome: String = d.nome.chars().take(40).collect();
        let grande = nome.to_uppercase();
        let com = |tem: bool, frase: String, sem: &str| if tem { frase } else { sem.to_string() };
        let (estilo, titulo, primeira, frases, faixa) = match self {
            Surto::Forca => (
                &FORCA,
                format!("FORCE PUSH NA {}?!", if grande.is_empty() { "MAIN" } else { &grande }),
                com(
                    !d.projeto.is_empty(),
                    format!("COITADO DO \u{201c}{}\u{201d}", d.projeto),
                    "COITADO DO PROJETO",
                ),
                &[
                    "O HISTÓRICO ERA TÃO BONITO…",
                    "E O COMMIT DO COLEGA?!",
                    "NINGUÉM DÁ GIT PULL!!!",
                    "REFLOG, EU TE AMO",
                ][..],
                "  NINGUÉM MEXE   •   HISTÓRICO REESCRITO   •",
            ),
            Surto::Conflito => (
                &CONFLITO,
                "CONFLITO!".into(),
                match d.quanto {
                    0 => "DOIS CÓDIGOS, UM LUGAR SÓ".into(),
                    1 => format!("BRIGANDO POR \u{201c}{nome}\u{201d}"),
                    n => format!("{n} ARQUIVOS BRIGANDO"),
                },
                &["O MEU OU O SEU?", "QUEM MEXEU NISSO?!", "FOI VOCÊ, HÁ TRÊS MESES.", "SEPARA! SEPARA!"][..],
                "  MANTENHA A CALMA   •   NÃO ACEITE TUDO SEM LER   •",
            ),
            Surto::DeNovo => (
                &DE_NOVO,
                "DE NOVO?!".into(),
                com(
                    d.quanto > 1,
                    format!("\u{201c}{nome}\u{201d} QUEBROU {} VEZES", d.quanto),
                    "QUEBROU TRÊS VEZES SEGUIDAS",
                ),
                &[
                    "VOCÊ SALVOU O ARQUIVO?",
                    "LEU O ERRO ATÉ O FIM?",
                    "É O CACHE. SEMPRE É O CACHE.",
                    "OU UM PONTO E VÍRGULA.",
                ][..],
                "  RESPIRE   •   BEBA ÁGUA   •   LEIA O ERRO   •",
            ),
            Surto::Compilou => (
                &COMPILOU,
                "FUNCIONOU!!!".into(),
                com(d.quanto > 1, format!("DEPOIS DE {} TENTATIVAS", d.quanto), "DEPOIS DE MUITO SOFRIMENTO"),
                &["NINGUÉM ENCOSTA EM NADA!", "NÃO ME PERGUNTE COMO", "COMMITA ANTES QUE PARE!"][..],
                "  NÃO MEXA   •   ESTÁ FUNCIONANDO   •",
            ),
            Surto::Segredo => (
                &SEGREDO,
                "TEM SENHA AÍ!".into(),
                com(!nome.is_empty(), format!("NO ARQUIVO \u{201c}{nome}\u{201d}"), "INDO PARA O COMMIT"),
                &["TIRA! TIRA! TIRA!", "OS ROBÔS ACHAM EM UM MINUTO", "SEU CARTÃO DE CRÉDITO AGRADECE"][..],
                "  NÃO DÊ PUSH   •   SEGREDO À MOSTRA   •",
            ),
            Surto::Madrugada => (
                &MADRUGADA,
                "VAI DORMIR!".into(),
                com(hora < 6, format!("SÃO {hora}:{minuto:02} DA MANHÃ"), "OLHA A HORA!"),
                &[
                    "O BUG VAI ESTAR AÍ AMANHÃ",
                    "CAFÉ NÃO É JANTAR",
                    "SEU TRAVESSEIRO ABRIU UM CHAMADO",
                    "COMMITA E APAGA A LUZ",
                ][..],
                "  AMANHÃ VOCÊ RESOLVE EM 5 MINUTOS   •   BOA NOITE   •",
            ),
            Surto::Internet => (
                &INTERNET,
                "BAIXOU A INTERNET!".into(),
                com(
                    d.quanto > 0,
                    format!(
                        "\u{201c}{nome}\u{201d} LEVOU {}",
                        terminou::duracao(d.quanto as f64).to_uppercase()
                    ),
                    "TODINHA. ESTÁ NA node_modules",
                ),
                &[
                    "PARA CENTRALIZAR UMA DIV",
                    "PRECISAVA MESMO DO is-odd?",
                    "ISSO JÁ TEM GRAVIDADE PRÓPRIA",
                    "SEU SSD PEDIU DEMISSÃO",
                ][..],
                "  node_modules   •   O OBJETO MAIS PESADO DO UNIVERSO   •",
            ),
            Surto::Sextou => (
                &SEXTOU,
                "SEXTOU!!!".into(),
                com((hora, minuto) >= (16, 30), format!("SÃO {hora}:{minuto:02}"), "ACABOU A SEMANA"),
                &[
                    "FECHA ESSE NOTEBOOK!",
                    "O QUE QUEBROU, QUEBROU",
                    "SEGUNDA A GENTE VÊ",
                    "E NADA DE DEPLOY, HEIN?",
                ][..],
                "  SEXTOU   •   FECHA TUDO   •   VAI VIVER   •",
            ),
        };
        let frases = std::iter::once(primeira).chain(frases.iter().map(|f| f.to_string())).collect();
        Dizeres { estilo, titulo, frases, faixa: faixa.into() }
    }
}

/// Um surto atrás do outro perde a graça. `true` se já dá para outro, que passa a ser o último.
pub fn tomar_folego(folego: Duration) -> bool {
    let mut ultimo = ULTIMO.lock().unwrap_or_else(PoisonError::into_inner);
    if ultimo.is_some_and(|u| u.elapsed() < folego) {
        return false;
    }
    *ultimo = Some(Instant::now());
    true
}

/// O show na tela toda. Só volta no fim.
pub fn encenar(pingo: Controle, dizeres: &Dizeres, fala: Fala, ato: Anim) {
    voz::falar(fala);
    pingo.dar_lugar(true);
    let mostrou = ausencia::panico(dizeres);
    pingo.dar_lugar(false);
    if !mostrou {
        // Em um jogo ou em uma apresentação, o drama cabe no balão.
        pingo.atuar(ato, 0.0);
    }
}

/// Um qualquer, para "ei Pingo, surta!".
pub fn sorteado() -> Surto {
    let agora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    TODOS[(agora.subsec_nanos() / 100) as usize % TODOS.len()]
}

/// Quantas vezes seguidas cada comando quebrou.
#[derive(Default)]
pub struct Tropecos(HashMap<String, u32>);

impl Tropecos {
    /// Um comando acabou: isto merece um surto?
    pub fn contar(&mut self, tipo: Tipo, nome: &str, fim: Fim, segundos: f64) -> Option<(Surto, u32)> {
        match (fim, tipo) {
            (_, Tipo::Push | Tipo::PR) | (Fim::Parado, _) => None,
            (Fim::Errado, _) => {
                let vezes = self.0.entry(nome.into()).or_default();
                *vezes += 1;
                (*vezes == TEIMOSIA).then_some((Surto::DeNovo, TEIMOSIA))
            }
            (Fim::Certo, _) => match self.0.remove(nome) {
                Some(vezes) if vezes >= TEIMOSIA => Some((Surto::Compilou, vezes + 1)),
                _ if tipo == Tipo::Instalacao && segundos >= INTERMINAVEL => {
                    Some((Surto::Internet, segundos as u32))
                }
                _ => None,
            },
        }
    }
}

/// O que já aconteceu nesta noite e nesta sexta, em `surtos.json`: o Pingo pode ser reaberto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Vistos {
    madrugada: i64,
    sextou: i64,
}

impl Vistos {
    /// Programando a esta hora: só uma vez por noite.
    pub fn madrugada(&mut self, dia: i64, hora: i64) -> bool {
        (2..5).contains(&hora) && std::mem::replace(&mut self.madrugada, dia) != dia
    }

    /// Uma vez por sexta, no fim do expediente.
    pub fn sextou(&mut self, dia: i64, (semana, hora, minuto): (i64, i64, i64)) -> bool {
        let hora = hora * 60 + minuto;
        semana == 5
            && (16 * 60 + 30..21 * 60).contains(&hora)
            && std::mem::replace(&mut self.sextou, dia) != dia
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tres_erros_seguidos_e_a_volta_por_cima() {
        let mut t = Tropecos::default();
        let mut conta = |nome, fim| t.contar(Tipo::Teste, nome, fim, 5.0);
        assert_eq!(conta("npm test", Fim::Errado), None);
        assert_eq!(conta("npm test", Fim::Errado), None);
        // Outro comando e um Ctrl+C não entram na conta.
        assert_eq!(conta("tsc", Fim::Errado), None);
        assert_eq!(conta("npm test", Fim::Parado), None);
        assert_eq!(conta("npm test", Fim::Errado), Some((Surto::DeNovo, 3)));
        // A quarta já não é novidade.
        assert_eq!(conta("npm test", Fim::Errado), None);
        assert_eq!(conta("npm test", Fim::Certo), Some((Surto::Compilou, 5)));
        assert_eq!(conta("npm test", Fim::Certo), None);
        assert_eq!(conta("tsc", Fim::Certo), None);
    }

    #[test]
    fn so_a_instalacao_sem_fim_baixa_a_internet() {
        let mut t = Tropecos::default();
        assert_eq!(t.contar(Tipo::Instalacao, "npm install", Fim::Certo, 60.0), None);
        assert_eq!(
            t.contar(Tipo::Instalacao, "npm install", Fim::Certo, 185.0),
            Some((Surto::Internet, 185))
        );
        assert_eq!(t.contar(Tipo::Build, "npm run build", Fim::Certo, 900.0), None);
    }

    #[test]
    fn uma_vez_por_noite_e_uma_por_sexta() {
        let mut v = Vistos::default();
        assert!(!v.madrugada(100, 1) && v.madrugada(100, 3) && !v.madrugada(100, 4));
        assert!(v.madrugada(101, 2) && !v.madrugada(102, 5));
        assert!(!v.sextou(100, (5, 16, 29)) && v.sextou(100, (5, 16, 30)) && !v.sextou(100, (5, 20, 59)));
        assert!(!v.sextou(101, (6, 19, 0)) && !v.sextou(101, (5, 21, 0)) && v.sextou(101, (5, 17, 0)));
    }

    #[test]
    fn as_frases_contam_o_que_houve() {
        let d = Detalhe { nome: "npm install".into(), projeto: "loja".into(), quanto: 190 };
        let hora = (5, 3, 7);
        assert_eq!(
            Surto::Internet.dizeres(&d, hora).frases[0],
            "\u{201c}npm install\u{201d} LEVOU 3 MIN E 10 S"
        );
        assert_eq!(Surto::Madrugada.dizeres(&d, hora).frases[0], "SÃO 3:07 DA MANHÃ");
        // Sem nada para contar, nenhuma frase fica com um buraco.
        for surto in TODOS {
            let dizeres = surto.dizeres(&Detalhe::default(), (2, 15, 0));
            assert!((4..=6).contains(&dizeres.frases.len()), "{surto:?}");
            for frase in dizeres.frases.iter().chain([&dizeres.titulo]) {
                assert!(!frase.contains("\u{201c}\u{201d}") && !frase.contains(" 0 "), "{frase}");
            }
        }
    }
}
