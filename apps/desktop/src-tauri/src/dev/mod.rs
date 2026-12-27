//! O que o Pingo faz por quem programa: avisa quando o build acaba, lembra do commit, acha segredos
//! antes do push, olha o GitHub, surta em tela cheia e recebe a visita dos amigos.
//!
//! Tudo só lê: nenhum comando do Git daqui muda um projeto. Três linhas de execução dormem quase o
//! tempo todo: uma olha os programas abertos, outra os projetos e a última a internet, e esta só com o
//! GitHub ou a visita ligados. Com um jogo em tela cheia, todas ficam mais devagar.

pub mod daily;
pub mod erro;
mod github;
pub mod porta;
mod processos;
mod repos;
mod segredo;
pub mod sexta;
pub mod surto;
mod tarefas;
mod terminou;
mod visita;

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};
use tauri::State;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

use crate::comandos::{self, Comando};
use crate::mascote::{self, Anim, Controle};
use crate::voz::{self, Fala};
use crate::{agenda, ausencia, bomdia, ia};
use surto::{Detalhe, Surto, Tropecos, Vistos};
use tarefas::Tipo;
use terminou::{Aconteceu, Fim, Vigia};

/// Um aviso que ninguém pôde ver em meia hora já não interessa.
const VENCE: Duration = Duration::from_secs(30 * 60);
/// Com um aviso esperando, chama o Pingo de novo a cada tanto: ele podia estar ocupado.
const CHAMAR: Duration = Duration::from_secs(15);
/// Uma sequência de comandos rápidos não vira uma sequência de festas.
const ENTRE_AVISOS: Duration = Duration::from_secs(60);

const OLHAR_PROJETOS: Duration = Duration::from_secs(6);
const PROCURAR_PROJETOS: Duration = Duration::from_secs(10 * 60);
const VER_PENDENCIAS: Duration = Duration::from_secs(15 * 60);
/// Com a aba aberta, o que falta guardar não pode ser velho.
const PENDENCIA_VELHA: Duration = Duration::from_secs(20);
/// Depois de ligar o computador, espera antes de mexer no disco.
const COMECO: Duration = Duration::from_secs(60);
/// O mesmo projeto não é lembrado antes disto.
const LEMBRAR_PROJETO: Duration = Duration::from_secs(4 * 3600);
const LEMBRAR: Duration = Duration::from_secs(30 * 60);

const VER_GITHUB: Duration = Duration::from_secs(3 * 60);
const VER_VISITA: Duration = Duration::from_secs(60);
const EM_JOGO: Duration = Duration::from_secs(5 * 60);
/// Sem ninguém há este tempo, em segundos, a visita espera.
const FORA: f64 = 180.0;
const RECENTES: usize = 5;
const VISTOS: &str = "surtos.json";

static QUADRO: Mutex<Option<Quadro>> = Mutex::new(None);
static MUDOU: Condvar = Condvar::new();
static IA: OnceLock<ia::Controle> = OnceLock::new();

/// O que fica em `dev.json`. Tudo vem ligado: o que precisa de uma conta só funciona com ela.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Ajustes {
    terminou: bool,
    sexta: bool,
    surtos: bool,
    commits: bool,
    segredos: bool,
    github: bool,
    visita: bool,
    /// Projetos que a pessoa juntou, além dos que ela abre no editor.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pastas: Vec<PathBuf>,
    /// Os que ela tirou.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    fora: Vec<PathBuf>,
}

impl Default for Ajustes {
    fn default() -> Ajustes {
        Ajustes {
            terminou: true,
            sexta: true,
            surtos: true,
            commits: true,
            segredos: true,
            github: true,
            visita: true,
            pastas: Vec::new(),
            fora: Vec::new(),
        }
    }
}

struct Aviso {
    fala: Fala,
    texto: String,
    /// O que ele encena enquanto fala.
    ato: Option<Anim>,
    quando: Instant,
    /// Passa na frente dos outros e não vence.
    urgente: bool,
    no_balao: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Chegou {
    nome: String,
    recado: String,
    /// Em milissegundos desde 1970.
    quando: i64,
}

/// O que fica em `visita.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Visitas {
    conta: visita::Conta,
    recentes: Vec<Chegou>,
}

struct Quadro {
    dados: PathBuf,
    ajustes: Ajustes,
    avisos: VecDeque<Aviso>,
    projetos: Vec<PathBuf>,
    pendencias: HashMap<PathBuf, (repos::Pendencia, Instant)>,
    /// A aba está aberta e quer saber o que falta guardar.
    pediram: bool,
    github: Option<github::Visto>,
    problema_github: Option<&'static str>,
    ver_github: bool,
    visitas: Visitas,
    problema_visita: Option<String>,
}

/// O que a aba Dev mostra.
#[derive(Serialize)]
pub struct Retrato {
    ajustes: serde_json::Value,
    projetos: Vec<Projeto>,
    github: Github,
    visita: Visita,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Projeto {
    pasta: PathBuf,
    nome: String,
    ramo: String,
    arquivos: usize,
    sem_push: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Github {
    ligado: bool,
    login: Option<String>,
    revisar: Vec<github::Item>,
    quebrados: Vec<github::Item>,
    sem_ci: bool,
    problema: Option<&'static str>,
}

#[derive(Serialize)]
struct Visita {
    entrou: bool,
    nome: String,
    servidor: String,
    amigos: Vec<visita::Amigo>,
    recentes: Vec<Chegou>,
    problema: Option<String>,
}

fn ler<T: Default + for<'a> Deserialize<'a>>(arquivo: &Path) -> T {
    let texto = std::fs::read_to_string(arquivo).unwrap_or_default();
    serde_json::from_str(&texto).unwrap_or_default()
}

impl Quadro {
    fn novo(dados: PathBuf) -> Quadro {
        Quadro {
            ajustes: ler(&dados.join("dev.json")),
            visitas: ler(&dados.join("visita.json")),
            dados,
            avisos: VecDeque::new(),
            projetos: Vec::new(),
            pendencias: HashMap::new(),
            pediram: false,
            github: None,
            problema_github: None,
            ver_github: false,
            problema_visita: None,
        }
    }

    fn gravar(&self, nome: &str, conteudo: &impl Serialize) -> Result<(), String> {
        let texto = serde_json::to_vec_pretty(conteudo).map_err(|e| e.to_string())?;
        ia::gravar(&self.dados.join(nome), &texto)
    }

    fn guardar(&self) -> Result<(), String> {
        self.gravar("dev.json", &self.ajustes)
    }

    fn guardar_visitas(&self) {
        if let Err(erro) = self.gravar("visita.json", &self.visitas) {
            eprintln!("não consegui guardar a visita: {erro}");
        }
    }

    /// Um segredo trancado para esta conta do Windows.
    fn chave(&self, nome: &str) -> Option<String> {
        let trancada = std::fs::read(self.dados.join(nome)).ok()?;
        String::from_utf8(ia::destrancar(&trancada).ok()?).ok()
    }

    fn trancar(&self, nome: &str, segredo: &str) -> Result<(), String> {
        let trancada =
            ia::trancar(segredo.as_bytes()).map_err(|_| "O Windows não conseguiu trancar a chave.")?;
        ia::gravar(&self.dados.join(nome), &trancada)
    }

    fn vencer(&mut self) {
        self.avisos.retain(|a| a.urgente || a.no_balao || a.quando.elapsed() < VENCE);
    }

    /// Primeiro os urgentes; depois, o mais antigo.
    fn recado(&mut self) -> Option<(Fala, String)> {
        self.vencer();
        for aviso in &mut self.avisos {
            aviso.no_balao = false;
        }
        let qual = self.avisos.iter().position(|a| a.urgente).unwrap_or(0);
        let aviso = self.avisos.get_mut(qual)?;
        aviso.no_balao = true;
        Some((aviso.fala, aviso.texto.clone()))
    }

    fn retrato(&self) -> Retrato {
        let Ajustes { terminou, sexta, surtos, commits, segredos, github, visita, .. } = self.ajustes;
        let projetos = self.projetos.iter().map(|pasta| {
            let p = self.pendencias.get(pasta).map(|(p, _)| p.clone()).unwrap_or_default();
            Projeto {
                nome: repos::nome(pasta),
                pasta: pasta.clone(),
                ramo: p.ramo,
                arquivos: p.arquivos,
                sem_push: p.sem_push,
            }
        });
        let visto = self.github.clone().unwrap_or_default();
        let Visitas { conta, recentes } = &self.visitas;
        Retrato {
            ajustes: serde_json::json!({
                "terminou": terminou, "sexta": sexta, "surtos": surtos, "commits": commits,
                "segredos": segredos, "github": github, "visita": visita,
            }),
            projetos: projetos.collect(),
            github: Github {
                ligado: self.dados.join("github.chave").exists(),
                login: Some(visto.login).filter(|l| !l.is_empty()),
                revisar: visto.revisar,
                quebrados: visto.quebrados,
                sem_ci: visto.sem_ci,
                problema: self.problema_github,
            },
            visita: Visita {
                entrou: conta.existe(),
                nome: conta.nome.clone(),
                servidor: conta.servidor.trim_start_matches("https://").into(),
                amigos: conta.amigos.clone(),
                recentes: recentes.clone(),
                problema: self.problema_visita.clone(),
            },
        }
    }
}

fn trava() -> MutexGuard<'static, Option<Quadro>> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Usa o quadro, que existe desde `iniciar`.
fn com<T>(usar: impl FnOnce(&mut Quadro) -> T) -> Option<T> {
    trava().as_mut().map(usar)
}

fn ajustes() -> Ajustes {
    com(|q| q.ajustes.clone()).unwrap_or_default()
}

/// Dorme, mas acorda antes se a pessoa mexer em algo.
fn dormir(quanto: Duration) {
    drop(MUDOU.wait_timeout(trava(), quanto).unwrap_or_else(PoisonError::into_inner));
}

fn avisar(pingo: Controle, fala: Fala, texto: String, ato: Option<Anim>, urgente: bool) {
    com(|q| {
        q.avisos.push_back(Aviso { fala, texto, ato, quando: Instant::now(), urgente, no_balao: false });
    });
    pingo.avisar();
}

/// Um surto em tela cheia e, depois dele, o que há de útil para dizer. Se não der para o show, vai um
/// aviso comum.
fn surtar(pingo: Controle, surto: Surto, detalhe: Detalhe, texto: String) {
    let depois = texto.clone();
    if !surto.mostrar(pingo, detalhe, move || pingo.responder(depois)) {
        avisar(pingo, surto.fala(), texto, Some(surto.ato()), false);
    }
}

/// O que o Pingo deve dizer agora, em voz alta e no balão.
pub fn recado() -> Option<(Fala, String)> {
    com(Quadro::recado)?
}

/// O que ele encena com o aviso que está no balão.
pub fn ato() -> Option<Anim> {
    com(|q| q.avisos.iter().find(|a| a.no_balao)?.ato)?
}

/// A pessoa viu o balão, ou teve tempo para isso.
pub fn viram() {
    com(|q| q.avisos.retain(|a| !a.no_balao));
}

pub fn iniciar(dados: &Path, ia: ia::Controle, pingo: Controle) -> std::io::Result<()> {
    *trava() = Some(Quadro::novo(dados.into()));
    let _ = IA.set(ia);
    let nova = |nome: &str| std::thread::Builder::new().name(nome.into());
    nova("tarefas").spawn(move || vigiar_tarefas(pingo))?;
    nova("projetos").spawn(move || vigiar_projetos(pingo))?;
    nova("amigos").spawn(move || vigiar_internet(pingo))?;
    Ok(())
}

fn em_jogo() -> bool {
    !mascote::telas_cheias().is_empty()
}

// Os programas abertos.

/// O que já foi avisado há pouco.
#[derive(Default)]
struct Avisados {
    certo: Option<Instant>,
    errados: HashMap<String, Instant>,
}

impl Avisados {
    fn pode(&mut self, nome: &str, fim: Fim) -> bool {
        self.errados.retain(|_, quando| quando.elapsed() < ENTRE_AVISOS);
        if fim == Fim::Certo {
            let pode = self.certo.is_none_or(|q| q.elapsed() >= ENTRE_AVISOS);
            if pode {
                self.certo = Some(Instant::now());
            }
            return pode;
        }
        self.errados.insert(nome.into(), Instant::now()).is_none()
    }
}

fn vigiar_tarefas(pingo: Controle) {
    let (mut vigia, mut avisados, mut chamou) = (Vigia::default(), Avisados::default(), Instant::now());
    // O que já estava aberto quando o Pingo chegou não acabou de começar.
    let _ = vigia.olhar();
    let mut tropecos = Tropecos::default();
    let mut vistos: Vistos = com(|q| ler(&q.dados.join(VISTOS))).unwrap_or_default();
    loop {
        let (ajustes, esperando) = com(|q| {
            q.vencer();
            (q.ajustes.clone(), !q.avisos.is_empty())
        })
        .unwrap_or_default();
        if esperando && chamou.elapsed() >= CHAMAR {
            chamou = Instant::now();
            pingo.avisar();
        }
        let sexta = ajustes.sexta && sexta::e_sexta();
        let novos = if ajustes.terminou || ajustes.surtos || sexta { vigia.olhar() } else { Vec::new() };
        let trabalhando = !novos.is_empty();
        for novo in novos {
            aconteceu(novo, &ajustes, &mut avisados, &mut tropecos, pingo);
        }
        if ajustes.surtos {
            pela_hora(&mut vistos, trabalhando, pingo);
        }
        let quanto = match (em_jogo(), sexta) {
            (true, _) => 10,
            (_, true) => 1,
            _ => 2,
        };
        std::thread::sleep(Duration::from_secs(quanto));
    }
}

/// Os surtos que só dependem do relógio: programar de madrugada e o fim da sexta.
fn pela_hora(vistos: &mut Vistos, trabalhando: bool, pingo: Controle) {
    let agora = agenda::agora();
    let (dia, relogio) = (bomdia::dia(agora), sexta::relogio(agora));
    let mut novos = *vistos;
    let (surto, texto) = if trabalhando && novos.madrugada(dia, relogio.1) {
        (Surto::Madrugada, "Sério: guarda isso em um commit e vai descansar. Amanhã eu te lembro.")
    } else if novos.sextou(dia, relogio) && com(|q| !q.projetos.is_empty()) == Some(true) {
        (
            Surto::Sextou,
            "Bom fim de semana! Antes de sair, pergunte: \u{201c}ei Pingo, falta commitar?\u{201d}",
        )
    } else {
        return;
    };
    // Se não deu agora, tenta de novo na próxima volta.
    if surto.mostrar(pingo, Detalhe::default(), move || pingo.responder(texto.into())) {
        *vistos = novos;
        if let Some(Err(erro)) = com(|q| q.gravar(VISTOS, vistos)) {
            eprintln!("não consegui guardar o surto: {erro}");
        }
    }
}

fn aconteceu(
    novo: Aconteceu,
    ajustes: &Ajustes,
    avisados: &mut Avisados,
    tropecos: &mut Tropecos,
    pingo: Controle,
) {
    match novo {
        Aconteceu::Comecou(tarefa) => {
            let vai_para_o_ar = tarefa.tipo == Tipo::Deploy
                || tarefa.tipo == Tipo::Push && tarefas::push_para_o_ar(&tarefa.nome) == Some(true);
            if ajustes.sexta && vai_para_o_ar {
                sexta::deploy(pingo, &tarefa.nome);
            } else if ajustes.sexta && tarefa.tipo == Tipo::PR {
                sexta::pr(pingo, &tarefa.nome);
            }
        }
        Aconteceu::Acabou { tarefa, fim, segundos } => {
            let surto = tropecos.contar(tarefa.tipo, &tarefa.nome, fim, segundos);
            let de_sexta = tarefa.tipo == Tipo::Deploy && ajustes.sexta && sexta::e_sexta();
            if let Some((surto, quanto)) = surto.filter(|_| ajustes.surtos && !de_sexta) {
                let detalhe = Detalhe { nome: tarefa.nome.clone(), quanto, ..Detalhe::default() };
                let texto = surto.no_fim(&detalhe);
                if surto.mostrar(pingo, detalhe, move || pingo.responder(texto)) {
                    return;
                }
            }
            let texto = if de_sexta && fim != Fim::Parado {
                Some(sexta::acabou(fim == Fim::Certo).into())
            } else if ajustes.terminou {
                terminou::recado(&tarefa, fim, segundos)
            } else {
                None
            };
            let Some(texto) = texto.filter(|_| avisados.pode(&tarefa.nome, fim)) else { return };
            let (fala, ato) = match (fim, tarefa.tipo) {
                (Fim::Certo, Tipo::Build | Tipo::Teste) => (Fala::Terminou, Anim::Compilou),
                (Fim::Certo, _) => (Fala::Terminou, Anim::Festa),
                (_, Tipo::Deploy) => (Fala::Quebrou, Anim::Incendio),
                (_, Tipo::Teste) => (Fala::Quebrou, Anim::Bug),
                // Cai duro.
                _ => (Fala::Quebrou, Anim::Tombo),
            };
            avisar(pingo, fala, texto, Some(ato), false);
        }
    }
}

// Os projetos.

#[derive(Default)]
struct Olhado {
    mexido: Option<[Option<SystemTime>; 2]>,
    envios: Option<Vec<(String, u64)>>,
    /// Segredos já avisados, pelo arquivo e pelo tipo.
    segredos: HashSet<String>,
    /// Quantos arquivos estavam em conflito na última olhada.
    conflito: Option<usize>,
    lembrado: Option<Instant>,
}

fn vigiar_projetos(pingo: Controle) {
    let comecou = Instant::now();
    let mut olhados: HashMap<PathBuf, Olhado> = HashMap::new();
    let (mut procurou, mut pendencias): (Option<Instant>, Option<Instant>) = (None, None);
    let mut lembrou: Option<Instant> = None;
    loop {
        let ajustes = ajustes();
        let pediram = com(|q| std::mem::take(&mut q.pediram)).unwrap_or(false);
        let cedo = comecou.elapsed() < COMECO;
        if !pediram && (em_jogo() || cedo) {
            dormir(OLHAR_PROJETOS);
            continue;
        }
        if pediram || procurou.is_none_or(|p| p.elapsed() >= PROCURAR_PROJETOS) {
            procurou = Some(Instant::now());
            procurar(&ajustes);
        }
        let projetos = com(|q| q.projetos.clone()).unwrap_or_default();
        olhados.retain(|pasta, _| projetos.contains(pasta));
        if pediram {
            for pasta in &projetos {
                conferir(pasta, PENDENCIA_VELHA);
            }
        }
        if cedo {
            continue;
        }
        // Um projeto novo por volta, para não ler todos de uma vez.
        let mut novo = false;
        for pasta in &projetos {
            let olhado = olhados.entry(pasta.clone()).or_default();
            let mexido = repos::mexido(pasta);
            if olhado.mexido != Some(mexido) && !(novo && olhado.mexido.is_none()) {
                novo |= olhado.mexido.is_none();
                olhado.mexido = Some(mexido);
                if ajustes.segredos {
                    ver_segredos(pasta, olhado, ajustes.surtos, pingo);
                }
                if ajustes.surtos {
                    ver_conflito(pasta, olhado, pingo);
                }
            }
            if ajustes.sexta || ajustes.surtos {
                ver_envios(pasta, olhado, &ajustes, pingo);
            }
        }
        if ajustes.commits && pendencias.is_none_or(|p| p.elapsed() >= VER_PENDENCIAS) {
            pendencias = Some(Instant::now());
            for pasta in &projetos {
                conferir(pasta, PENDENCIA_VELHA);
                let olhado = olhados.entry(pasta.clone()).or_default();
                if lembrou.is_some_and(|l| l.elapsed() < LEMBRAR)
                    || olhado.lembrado.is_some_and(|l| l.elapsed() < LEMBRAR_PROJETO)
                {
                    continue;
                }
                let texto = com(|q| q.pendencias.get(pasta)?.0.lembrete(&repos::nome(pasta))).flatten();
                if let Some(texto) = texto {
                    (lembrou, olhado.lembrado) = (Some(Instant::now()), Some(Instant::now()));
                    avisar(pingo, Fala::Lembrete, texto, Some(Anim::Lupa), false);
                }
            }
        }
        dormir(OLHAR_PROJETOS);
    }
}

/// Os projetos que a pessoa abre no editor, e os que ela juntou.
fn procurar(ajustes: &Ajustes) {
    let achados = std::env::var_os("APPDATA").map(|p| repos::achar(Path::new(&p))).unwrap_or_default();
    let projetos = repos::unir(achados, &ajustes.pastas, &ajustes.fora);
    com(|q| {
        q.pendencias.retain(|pasta, _| projetos.contains(pasta));
        q.projetos = projetos;
    });
}

/// Vê de novo o que falta guardar neste projeto, se o que sabemos já é velho.
fn conferir(pasta: &Path, velha: Duration) {
    if com(|q| q.pendencias.get(pasta).is_some_and(|(_, quando)| quando.elapsed() < velha)) == Some(true) {
        return;
    }
    if let Some(nova) = repos::pendencia(pasta) {
        com(|q| q.pendencias.insert(pasta.into(), (nova, Instant::now())));
    }
}

fn ver_segredos(pasta: &Path, olhado: &mut Olhado, surtos: bool, pingo: Controle) {
    let achados = repos::segredos(pasta);
    let chave = |a: &segredo::Achado, da_tempo: bool| format!("{da_tempo} {} {}", a.tipo, a.arquivo);
    // Depois de tirado do commit, colocar de novo merece outro aviso.
    olhado.segredos.retain(|c| achados.iter().any(|(a, t)| chave(a, *t) == *c));
    for (achado, da_tempo) in &achados {
        if olhado.segredos.insert(chave(achado, *da_tempo)) {
            let texto = repos::alerta(&repos::nome(pasta), achado, *da_tempo);
            // O aviso vem de qualquer jeito, e só sai quando a pessoa viu.
            let alertar = move || avisar(pingo, Fala::Segredo, texto, Some(Anim::Susto), true);
            let detalhe = Detalhe { nome: repos::curto(&achado.arquivo), ..Detalhe::default() };
            if !surtos || !Surto::Segredo.mostrar(pingo, detalhe, alertar.clone()) {
                alertar();
            }
        }
    }
}

/// Um merge que acabou de dar errado. O que já estava assim quando o Pingo chegou não é novidade.
fn ver_conflito(pasta: &Path, olhado: &mut Olhado, pingo: Controle) {
    let conflito = repos::conflito(pasta);
    let quantos = conflito.as_ref().map_or(0, |c| c.arquivos.len());
    let antes = olhado.conflito.replace(quantos);
    let Some(conflito) = conflito.filter(|_| antes == Some(0) && quantos > 0) else { return };
    let projeto = repos::nome(pasta);
    let detalhe = Detalhe { nome: repos::curto(&conflito.arquivos[0]), projeto, quanto: quantos as u32 };
    let texto = format!(
        "{} em conflito em {}. Para desistir e voltar como estava: \u{201c}{}\u{201d}.",
        if quantos == 1 { "1 arquivo".into() } else { format!("{quantos} arquivos") },
        detalhe.projeto,
        conflito.desistir,
    );
    surtar(pingo, Surto::Conflito, detalhe, texto);
}

/// O push feito pelo botão do editor é rápido demais para aparecer na lista de programas.
fn ver_envios(pasta: &Path, olhado: &mut Olhado, ajustes: &Ajustes, pingo: Controle) {
    let envios = repos::envios(pasta);
    if let Some(antes) = &olhado.envios
        && *antes != envios
    {
        for (ramo, _) in envios.iter().filter(|e| !antes.contains(e)) {
            if !repos::foi_push(pasta, ramo) {
                continue;
            }
            if ajustes.sexta && sexta::e_sexta() {
                sexta::deploy(pingo, &format!("git push {ramo}"));
            } else if ajustes.surtos && repos::forcado(pasta, ramo) {
                let detalhe =
                    Detalhe { nome: ramo.clone(), projeto: repos::nome(pasta), ..Detalhe::default() };
                let texto = format!(
                    "O histórico de {ramo} em {} foi reescrito. Se sumiu algum commit, \u{201c}git reflog\u{201d} mostra onde ele está. Avise o time!",
                    detalhe.projeto
                );
                surtar(pingo, Surto::Forca, detalhe, texto);
            }
        }
    }
    olhado.envios = Some(envios);
}

/// Os projetos de agora, para um pedido da pessoa.
fn projetos() -> Vec<PathBuf> {
    if com(|q| q.projetos.is_empty()) == Some(true) {
        procurar(&ajustes());
    }
    com(|q| q.projetos.clone()).unwrap_or_default()
}

/// O texto da daily e quantos commits entraram nele.
pub fn daily() -> Option<(String, usize)> {
    daily::montar(&projetos(), agenda::agora())
}

/// O que falta guardar em todos os projetos, para o balão.
pub fn falta_guardar() -> String {
    let projetos = projetos();
    if projetos.is_empty() {
        return "Ainda não conheço os seus projetos. Abra um no VS Code, ou junte a pasta dele na aba Dev."
            .into();
    }
    for pasta in &projetos {
        conferir(pasta, PENDENCIA_VELHA);
    }
    let faltas = com(|q| {
        let lidas = q.projetos.iter().filter_map(|p| Some((repos::nome(p), q.pendencias.get(p)?.0.clone())));
        lidas.filter(|(_, p)| p.arquivos + p.sem_push > 0).collect::<Vec<_>>()
    });
    resumir(&faltas.unwrap_or_default())
}

fn resumir(faltas: &[(String, repos::Pendencia)]) -> String {
    if faltas.is_empty() {
        return "Está tudo guardado e enviado! Pode ir dormir tranquilo.".into();
    }
    let um = |(nome, p): &(String, repos::Pendencia)| {
        let arquivos = match p.arquivos {
            0 => None,
            1 => Some("1 arquivo sem commit".to_string()),
            n => Some(format!("{n} arquivos sem commit")),
        };
        let envios = match p.sem_push {
            0 => None,
            1 => Some("1 commit sem push".to_string()),
            n => Some(format!("{n} commits sem push")),
        };
        format!("{nome}: {}.", arquivos.into_iter().chain(envios).collect::<Vec<_>>().join(" e "))
    };
    let mut linhas: Vec<String> = faltas.iter().take(4).map(um).collect();
    if faltas.len() > 4 {
        linhas.push(format!("E mais {} projetos.", faltas.len() - 4));
    }
    linhas.join(" ")
}

// A internet.

fn vigiar_internet(pingo: Controle) {
    let (mut github, mut visita): (Option<Instant>, Option<Instant>) = (None, None);
    let mut chegaram: VecDeque<visita::Recado> = VecDeque::new();
    loop {
        let jogando = em_jogo();
        let vez = |quando: Option<Instant>, entre: Duration| {
            quando.is_none_or(|q| q.elapsed() >= if jogando { EM_JOGO } else { entre })
        };
        let (pediram, com_github, com_visita) = com(|q| {
            let com_github = q.ajustes.github && q.dados.join("github.chave").exists();
            let com_visita = q.ajustes.visita && q.visitas.conta.existe();
            (std::mem::take(&mut q.ver_github), com_github, com_visita)
        })
        .unwrap_or_default();
        if com_github && (pediram || vez(github, VER_GITHUB)) {
            github = Some(Instant::now());
            ver_github(pingo);
        }
        // O servidor só apaga um recado depois que ele foi mostrado: por isso não pede outros antes.
        if com_visita && chegaram.is_empty() && vez(visita, VER_VISITA) {
            visita = Some(Instant::now());
            chegaram = ver_visita().into();
        }
        if com_visita && !jogando && mascote::sem_uso() < FORA && !mascote::tela_bloqueada() {
            while let Some(recado) = chegaram.front() {
                if !receber(recado) {
                    break;
                }
                chegaram.pop_front();
            }
            if chegaram.is_empty() {
                com(|q| q.guardar_visitas());
            }
        } else if !com_visita {
            chegaram.clear();
        }
        dormir(Duration::from_secs(if com_github || com_visita { 15 } else { 60 }));
    }
}

fn ver_github(pingo: Controle) {
    let Some(token) = com(|q| q.chave("github.chave")).flatten() else {
        com(|q| q.problema_github = Some(github::Falha::Token.texto()));
        return;
    };
    match github::perguntar(&token) {
        Ok(visto) => {
            for novidade in viu_github(visto) {
                let (fala, ato) = match novidade {
                    github::Novidade::Revisar(_) => (Fala::Revisao, Anim::Lupa),
                    github::Novidade::Quebrou(_) => (Fala::Quebrou, Anim::Incendio),
                };
                avisar(pingo, fala, novidade.texto(), Some(ato), false);
            }
        }
        Err(falha) => {
            com(|q| q.problema_github = Some(falha.texto()));
        }
    }
}

/// Guarda o que veio e devolve o que ainda não foi avisado.
fn viu_github(visto: github::Visto) -> Vec<github::Novidade> {
    com(|q| {
        let arquivo = q.dados.join("github.json");
        let mut avisados: github::Avisados = ler(&arquivo);
        let novidades = avisados.novidades(&visto, !arquivo.exists());
        if (!novidades.is_empty() || !arquivo.exists())
            && let Err(erro) = q.gravar("github.json", &avisados)
        {
            eprintln!("não consegui guardar o que vi no GitHub: {erro}");
        }
        (q.github, q.problema_github) = (Some(visto), None);
        novidades
    })
    .unwrap_or_default()
}

fn ver_visita() -> Vec<visita::Recado> {
    let Ok((mut conta, segredo)) = conta() else { return Vec::new() };
    let veio = conta.caixa(&segredo);
    com(|q| {
        // A pessoa pode ter saído enquanto isso.
        if q.visitas.conta.id != conta.id {
            return Vec::new();
        }
        match veio {
            Ok(recados) => {
                let mudou = q.visitas.conta.amigos != conta.amigos;
                q.visitas.conta.amigos = conta.amigos;
                if mudou {
                    q.guardar_visitas();
                }
                // No disco, só depois de mostrar.
                q.visitas.conta.lido = conta.lido;
                q.problema_visita = None;
                recados
            }
            Err(erro) => {
                q.problema_visita = Some(erro);
                Vec::new()
            }
        }
    })
    .unwrap_or_default()
}

/// Mostra o amigo na tela. `false` se não dava agora.
fn receber(recado: &visita::Recado) -> bool {
    voz::falar(Fala::Visita);
    if !ausencia::visitar(&recado.nome, &recado.recado) {
        return false;
    }
    com(|q| {
        let quando = agenda::agora().utc;
        q.visitas
            .recentes
            .insert(0, Chegou { nome: recado.nome.clone(), recado: recado.recado.clone(), quando });
        q.visitas.recentes.truncate(RECENTES);
    });
    true
}

/// A conta da visita e o segredo dela.
fn conta() -> Result<(visita::Conta, String), String> {
    com(|q| {
        let conta = Some(q.visitas.conta.clone()).filter(visita::Conta::existe)?;
        Some((conta, q.chave("visita.chave")?))
    })
    .flatten()
    .ok_or_else(|| "Você ainda não entrou em um servidor da visita.".into())
}

// O que a aba Dev pede.

fn retrato() -> Result<Retrato, String> {
    com(|q| q.retrato()).ok_or_else(|| "O Pingo ainda está abrindo.".into())
}

#[tauri::command]
pub fn dev() -> Result<Retrato, String> {
    let velho = com(|q| {
        let fresca =
            |p: &PathBuf| q.pendencias.get(p).is_some_and(|(_, quando)| quando.elapsed() < PENDENCIA_VELHA);
        q.pediram = q.projetos.is_empty() || !q.projetos.iter().all(fresca);
        q.pediram
    });
    if velho == Some(true) {
        MUDOU.notify_all();
    }
    retrato()
}

/// Um dos pedidos desta aba, como se a pessoa tivesse falado. Os outros comandos não passam por aqui.
#[tauri::command]
pub fn dev_comando(comando: Comando, pingo: State<Controle>) -> Result<(), String> {
    if !comando.e_de_dev() {
        return Err("Esse comando não é desta aba.".into());
    }
    comandos::pedir(comando, *pingo);
    Ok(())
}

#[tauri::command]
pub fn dev_ajustar(nome: String, ligado: bool) -> Result<Retrato, String> {
    com(|q| {
        let ajuste = match nome.as_str() {
            "terminou" => &mut q.ajustes.terminou,
            "sexta" => &mut q.ajustes.sexta,
            "surtos" => &mut q.ajustes.surtos,
            "commits" => &mut q.ajustes.commits,
            "segredos" => &mut q.ajustes.segredos,
            "github" => &mut q.ajustes.github,
            "visita" => &mut q.ajustes.visita,
            _ => return Err("Não conheço esse ajuste.".to_string()),
        };
        *ajuste = ligado;
        q.guardar()
    })
    .unwrap_or(Ok(()))?;
    MUDOU.notify_all();
    retrato()
}

#[tauri::command(async)]
pub fn dev_pasta_juntar(pasta: String) -> Result<Retrato, String> {
    let digitada = PathBuf::from(pasta.trim().trim_matches('"'));
    // Só pastas deste computador: um endereço de rede pediria a senha da pessoa a outro.
    if !digitada.is_absolute() || digitada.to_string_lossy().starts_with(r"\\") {
        return Err(r"Escreva o caminho inteiro, como C:\projetos\loja.".into());
    }
    let raiz = repos::raiz(&digitada).ok_or("Não achei um projeto do Git nessa pasta.")?;
    com(|q| {
        q.ajustes.fora.retain(|p| *p != raiz);
        if !q.ajustes.pastas.contains(&raiz) {
            q.ajustes.pastas.push(raiz.clone());
        }
        q.guardar()
    })
    .unwrap_or(Ok(()))?;
    procurar(&ajustes());
    conferir(&raiz, Duration::ZERO);
    retrato()
}

#[tauri::command(async)]
pub fn dev_pasta_tirar(pasta: String) -> Result<Retrato, String> {
    let pasta = PathBuf::from(pasta);
    com(|q| {
        q.ajustes.pastas.retain(|p| *p != pasta);
        if !q.ajustes.fora.contains(&pasta) {
            q.ajustes.fora.push(pasta);
        }
        q.guardar()
    })
    .unwrap_or(Ok(()))?;
    procurar(&ajustes());
    retrato()
}

/// Guarda o token, depois de ver que ele funciona. Vazio, apaga.
#[tauri::command(async)]
pub fn dev_github(token: String) -> Result<Retrato, String> {
    let token = token.trim();
    if token.is_empty() {
        com(|q| {
            for nome in ["github.chave", "github.json"] {
                let _ = std::fs::remove_file(q.dados.join(nome));
            }
            (q.github, q.problema_github) = (None, None);
        });
        return retrato();
    }
    if token.len() > 300 || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Isso não parece um token do GitHub.".into());
    }
    let visto = github::perguntar(token).map_err(github::Falha::texto)?;
    com(|q| {
        q.trancar("github.chave", token)?;
        (q.github, q.problema_github) = (Some(visto), None);
        // O que já estava esperando a pessoa ela vê na aba; o aviso vem na próxima volta.
        q.ver_github = true;
        Ok::<_, String>(())
    })
    .unwrap_or(Ok(()))?;
    MUDOU.notify_all();
    retrato()
}

/// Abre um item da lista no navegador. Só do GitHub.
#[tauri::command(async)]
pub fn dev_abrir(url: String) -> Result<(), String> {
    let url = tauri::Url::parse(&url)
        .ok()
        .filter(|u| u.scheme() == "https" && u.host_str() == Some("github.com") && u.username().is_empty())
        .ok_or("Este link não é do GitHub.")?;
    let resposta =
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url.as_str()), None, None, SW_SHOWNORMAL) };
    // O Windows devolve até 32 quando não conseguiu.
    if resposta.0 as usize > 32 { Ok(()) } else { Err("Não consegui abrir o navegador.".into()) }
}

fn entrar(servidor: &str, nome: &str, senha: &str, convite: &str) -> Result<(), String> {
    let (conta, segredo) = visita::entrar(servidor, nome, senha, convite)?;
    com(|q| {
        q.trancar("visita.chave", &segredo)?;
        q.visitas = Visitas { conta, recentes: Vec::new() };
        q.problema_visita = None;
        q.guardar_visitas();
        Ok(())
    })
    .unwrap_or(Ok(()))
}

/// Para o dono do servidor, que sabe a senha dele.
#[tauri::command(async)]
pub fn visita_entrar(servidor: String, senha: String, nome: String) -> Result<Retrato, String> {
    let servidor = visita::arrumar(&servidor).ok_or("Não entendi o endereço do servidor.")?;
    entrar(&servidor, &nome, senha.trim(), "")?;
    retrato()
}

#[tauri::command(async)]
pub fn visita_convite() -> Result<String, String> {
    let (conta, segredo) = conta()?;
    conta.convidar(&segredo)
}

/// Fica amigo de quem mandou o convite. Quem ainda não tem conta ganha uma no mesmo servidor.
#[tauri::command(async)]
pub fn visita_aceitar(convite: String, nome: String) -> Result<Retrato, String> {
    let (servidor, codigo) =
        visita::ler_convite(&convite).ok_or("Não entendi esse convite. Copie ele inteiro.")?;
    match conta() {
        Err(_) => entrar(&servidor, &nome, "", &codigo)?,
        Ok((conta, _)) if conta.servidor != servidor => {
            return Err("Esse convite é de outro servidor. Saia do atual para usar ele.".into());
        }
        Ok((mut conta, segredo)) => {
            conta.aceitar(&segredo, &codigo)?;
            novos_amigos(conta);
        }
    }
    retrato()
}

fn novos_amigos(conta: visita::Conta) {
    com(|q| {
        q.visitas.conta.amigos = conta.amigos;
        q.guardar_visitas();
    });
}

#[tauri::command(async)]
pub fn visita_mandar(amigo: String, recado: String) -> Result<(), String> {
    let (conta, segredo) = conta()?;
    conta.visitar(&segredo, &amigo, &recado)
}

#[tauri::command(async)]
pub fn visita_tirar(amigo: String) -> Result<Retrato, String> {
    let (mut conta, segredo) = conta()?;
    conta.tirar(&segredo, &amigo)?;
    novos_amigos(conta);
    retrato()
}

/// Apaga a conta do servidor e daqui.
#[tauri::command(async)]
pub fn visita_sair() -> Result<Retrato, String> {
    if let Ok((conta, segredo)) = conta() {
        conta.sair(&segredo)?;
    }
    com(|q| {
        let _ = std::fs::remove_file(q.dados.join("visita.chave"));
        q.visitas = Visitas::default();
        q.problema_visita = None;
        q.guardar_visitas();
    });
    retrato()
}

/// A chave da DeepSeek, para explicar um erro.
fn ia() -> Option<&'static ia::Controle> {
    IA.get()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quadro() -> Quadro {
        Quadro::novo(std::env::temp_dir().join(format!("pingo-dev-{}", std::process::id())))
    }

    fn aviso(texto: &str, urgente: bool) -> Aviso {
        Aviso {
            fala: Fala::Terminou,
            texto: texto.into(),
            ato: None,
            quando: Instant::now(),
            urgente,
            no_balao: false,
        }
    }

    #[test]
    fn tudo_vem_ligado_e_o_que_foi_desligado_fica() {
        let Ajustes { terminou, sexta, surtos, commits, segredos, github, visita, .. } =
            serde_json::from_str("{}").unwrap();
        assert!(terminou && sexta && surtos && commits && segredos && github && visita);
        let lido: Ajustes = serde_json::from_str(r#"{"sexta":false}"#).unwrap();
        assert!(!lido.sexta && lido.terminou);
    }

    #[test]
    fn o_segredo_passa_na_frente_e_cada_aviso_sai_uma_vez() {
        let mut q = quadro();
        q.avisos.extend([aviso("build", false), aviso("teste", false), aviso("segredo", true)]);
        for esperado in ["segredo", "build", "teste"] {
            assert_eq!(q.recado().unwrap().1, esperado);
            // Interrompido, volta a ser dito.
            assert_eq!(q.recado().unwrap().1, esperado);
            q.avisos.retain(|a| !a.no_balao);
        }
        assert!(q.recado().is_none());
    }

    #[test]
    fn o_retrato_tem_os_nomes_que_a_aba_espera() {
        let mut q = quadro();
        q.projetos.push(PathBuf::from(r"C:\projetos\loja"));
        let r = serde_json::to_value(q.retrato()).unwrap();
        assert_eq!(r["projetos"][0]["nome"], "loja");
        assert_eq!(r["projetos"][0]["semPush"], 0);
        assert_eq!(r["github"]["semCi"], false);
        assert!(r["github"]["login"].is_null() && r["github"]["problema"].is_null());
        assert_eq!(r["visita"]["entrou"], false);
        assert_eq!((&r["ajustes"]["sexta"], &r["ajustes"]["surtos"]), (&true.into(), &true.into()));
    }

    #[test]
    fn uma_festa_por_vez_e_um_susto_por_comando() {
        let mut a = Avisados::default();
        assert!(a.pode("npm run build", Fim::Certo));
        assert!(!a.pode("npm test", Fim::Certo));
        assert!(a.pode("npm test", Fim::Errado));
        assert!(!a.pode("npm test", Fim::Errado));
        assert!(a.pode("cargo test", Fim::Errado));
    }

    #[test]
    fn resume_o_que_falta_guardar() {
        let p = |arquivos, sem_push| repos::Pendencia { arquivos, sem_push, ..Default::default() };
        assert!(resumir(&[]).contains("tudo guardado"));
        let faltas = [("loja".to_string(), p(12, 1)), ("api".to_string(), p(0, 3))];
        assert_eq!(
            resumir(&faltas),
            "loja: 12 arquivos sem commit e 1 commit sem push. api: 3 commits sem push."
        );
    }

    #[test]
    fn so_abre_o_github() {
        for ruim in [
            "https://github.com.exemplo.com/a",
            "http://github.com/a",
            "file:///c:/",
            "calc.exe",
            "https://a@github.com/",
        ] {
            assert!(dev_abrir(ruim.into()).is_err(), "{ruim}");
        }
    }
}
