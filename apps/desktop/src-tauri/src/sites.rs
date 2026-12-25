//! Vigia de sites: avisa quando um site da pessoa sai do ar e quando ele volta.
//!
//! De cinco em cinco minutos, o Pingo pede a primeira página de cada um e olha só o número da resposta.
//! Um tropeço não vale: ele tenta de novo antes de avisar, e, se nenhum responder, confere se quem caiu
//! não foi a internet daqui. Sem nenhum site na lista, isto fica dormindo.

use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::Url;

use crate::agenda::{self, contas::MINUTO};
use crate::mascote::Controle;
use crate::rede;
use crate::voz::Fala;

/// De quanto em quanto tempo conferir.
const ENTRE: i64 = 5 * MINUTO;
/// Depois de uma falha, confere de novo antes de dizer que caiu.
const CONFIRMAR: i64 = MINUTO / 2;
/// Com um aviso esperando, chama o Pingo de novo a cada tanto: ele podia estar ocupado.
const CHAMAR: i64 = MINUTO / 4;
const MAXIMO: usize = 20;
/// Quantos pedidos ao mesmo tempo.
const JUNTOS: usize = 5;
/// Um arquivo pequeno que está sempre no ar. Em HTTPS, para a tela de entrada de um Wi-Fi público não passar
/// por internet.
const TEM_INTERNET: &str = "https://www.microsoft.com/favicon.ico";

static QUADRO: Mutex<Quadro> = Mutex::new(Quadro { sites: Vec::new(), arquivo: None });
static MUDOU: Condvar = Condvar::new();

#[derive(Clone, Copy, Debug, PartialEq)]
enum Aviso {
    Caiu,
    /// Quanto tempo ficou fora, em milissegundos.
    Voltou(i64),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Site {
    endereco: String,
    /// Desde quando está fora do ar, em milissegundos desde 1970.
    fora_desde: Option<i64>,
    /// O que ele respondeu da última vez, e quando.
    #[serde(skip)]
    resposta: Option<Resposta>,
    #[serde(skip)]
    visto: Option<i64>,
    /// Falhou uma vez, e falta confirmar.
    #[serde(skip)]
    duvida: Option<i64>,
    #[serde(skip)]
    aviso: Option<Aviso>,
    #[serde(skip)]
    no_balao: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Resposta {
    Numero(u32),
    Nenhuma,
    /// Quem não tem internet é este computador.
    SemInternet,
}

struct Quadro {
    sites: Vec<Site>,
    arquivo: Option<PathBuf>,
}

/// O que o painel mostra de cada um.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Retrato {
    endereco: String,
    nome: String,
    /// `esperando`, `no-ar`, `duvida`, `fora` ou `sem-internet`.
    situacao: &'static str,
    detalhe: String,
    fora_desde: Option<i64>,
    visto: Option<i64>,
}

impl Resposta {
    /// Pedir senha ou reclamar de tantos pedidos também é estar no ar.
    fn boa(self) -> bool {
        matches!(self, Resposta::Numero(n) if n < 500 && n != 404 && n != 410)
    }

    fn texto(self) -> String {
        match self {
            Resposta::Numero(404 | 410) => "Página não encontrada".into(),
            Resposta::Numero(n) if n >= 500 => format!("Erro {n} no servidor"),
            Resposta::Numero(_) => "Respondendo".into(),
            Resposta::Nenhuma => "Não respondeu".into(),
            Resposta::SemInternet => "Este computador está sem internet".into(),
        }
    }
}

impl Site {
    fn novo(endereco: String) -> Site {
        Site { endereco, ..Site::default() }
    }

    fn nome(&self) -> String {
        nome(&self.endereco)
    }

    /// Quando conferir de novo.
    fn proxima(&self) -> i64 {
        match (self.visto, self.duvida) {
            (None, _) => i64::MIN,
            (_, Some(desde)) => desde + CONFIRMAR,
            (Some(visto), None) => visto + ENTRE,
        }
    }

    fn respondeu(&mut self, resposta: Resposta, agora: i64) {
        self.visto = Some(agora);
        self.resposta = Some(resposta);
        if resposta == Resposta::SemInternet {
            self.duvida = None;
        } else if resposta.boa() {
            self.duvida = None;
            if let Some(desde) = self.fora_desde.take() {
                self.aviso = Some(Aviso::Voltou((agora - desde).max(0)));
                self.no_balao = false;
            }
        } else if self.fora_desde.is_none() {
            match self.duvida.take() {
                None => self.duvida = Some(agora),
                Some(desde) => {
                    self.fora_desde = Some(desde);
                    self.aviso = Some(Aviso::Caiu);
                    self.no_balao = false;
                }
            }
        }
    }

    fn retrato(&self) -> Retrato {
        let situacao = match self.resposta {
            Some(Resposta::SemInternet) => "sem-internet",
            _ if self.fora_desde.is_some() => "fora",
            _ if self.duvida.is_some() => "duvida",
            Some(_) => "no-ar",
            None => "esperando",
        };
        Retrato {
            endereco: self.endereco.clone(),
            nome: self.nome(),
            situacao,
            detalhe: self.resposta.map_or("Conferindo…".into(), Resposta::texto),
            fora_desde: self.fora_desde,
            visto: self.visto,
        }
    }
}

impl Quadro {
    fn guardar(&self) {
        let Some(arquivo) = &self.arquivo else { return };
        let salvar = || -> std::io::Result<()> {
            if let Some(pasta) = arquivo.parent() {
                std::fs::create_dir_all(pasta)?;
            }
            std::fs::write(arquivo, serde_json::to_string_pretty(&self.sites)?)
        };
        if let Err(erro) = salvar() {
            eprintln!("não consegui guardar os sites: {erro}");
        }
    }

    /// Em quantos milissegundos há algo para fazer. `None`: nunca, até alguém mexer na lista.
    fn espera(&self, agora: i64) -> Option<i64> {
        let conferir = self.sites.iter().map(|s| s.proxima().saturating_sub(agora)).min()?;
        let avisando = self.sites.iter().any(|s| s.aviso.is_some());
        Some(if avisando { conferir.min(CHAMAR) } else { conferir }.max(0))
    }

    /// Quem caiu vem antes de quem voltou.
    fn recado(&mut self) -> Option<(Fala, String)> {
        let caiu = |s: &Site| s.aviso == Some(Aviso::Caiu);
        let cairam = self.sites.iter().any(caiu);
        let mut nomes = Vec::new();
        let mut fora = 0;
        for site in &mut self.sites {
            site.no_balao = site.aviso.is_some() && caiu(site) == cairam;
            if site.no_balao {
                nomes.push(site.nome());
                if let Some(Aviso::Voltou(tempo)) = site.aviso {
                    fora = tempo;
                }
            }
        }
        let motivo = self.sites.iter().find(|s| s.no_balao)?.resposta.map(Resposta::texto);
        let texto = match (nomes.as_slice(), cairam) {
            ([], _) => return None,
            ([um], true) => {
                format!("Saiu do ar: {um}\n{}.", motivo.unwrap_or_else(|| "Não respondeu".into()))
            }
            ([um], false) => format!("Voltou ao ar: {um}\nFicou fora por {}.", duracao(fora)),
            (varios, true) => format!("Saíram do ar: {}", juntar(varios)),
            (varios, false) => format!("Voltaram ao ar: {}", juntar(varios)),
        };
        Some((if cairam { Fala::SiteFora } else { Fala::SiteVoltou }, texto))
    }
}

fn quadro() -> MutexGuard<'static, Quadro> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `https://www.exemplo.com.br/` vira `exemplo.com.br`.
fn nome(endereco: &str) -> String {
    let sem = endereco.split_once("://").map_or(endereco, |(_, resto)| resto);
    sem.strip_prefix("www.").unwrap_or(sem).trim_end_matches('/').into()
}

fn juntar(nomes: &[String]) -> String {
    match nomes {
        [] => String::new(),
        [um] => um.clone(),
        [comeco @ .., ultimo] if comeco.len() <= 3 => format!("{} e {ultimo}", comeco.join(", ")),
        [a, b, c, resto @ ..] => format!("{a}, {b}, {c} e mais {}", resto.len()),
        _ => unreachable!("com até quatro nomes, vale a linha de cima"),
    }
}

fn duracao(ms: i64) -> String {
    let minutos = (ms / MINUTO).max(1);
    match (minutos / 60, minutos % 60) {
        (0, 1) => "1 minuto".into(),
        (0, m) => format!("{m} minutos"),
        (h, _) if h >= 48 => format!("{} dias", h / 24),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// Entende `exemplo.com.br` do jeito que a pessoa digita.
fn arrumar(digitado: &str) -> Result<String, String> {
    let digitado = digitado.trim();
    let com = if digitado.contains("://") { digitado.into() } else { format!("https://{digitado}") };
    let mut url = Url::parse(&com).map_err(|_| "Não entendi esse endereço.")?;
    if !["https", "http"].contains(&url.scheme()) {
        return Err("Só dá para vigiar endereços da internet.".into());
    }
    let servidor = url.host_str().unwrap_or_default();
    if !servidor.contains(['.', ':']) && servidor != "localhost" || digitado.contains(char::is_whitespace) {
        return Err("Não entendi esse endereço. Exemplo: exemplo.com.br".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Escreva o endereço sem usuário e senha.".into());
    }
    url.set_fragment(None);
    Ok(url.into())
}

pub fn iniciar(arquivo: PathBuf, pingo: Controle) -> std::io::Result<()> {
    let mut quadro = quadro();
    quadro.sites = ler(&arquivo);
    quadro.arquivo = Some(arquivo);
    drop(quadro);
    std::thread::Builder::new().name("sites".into()).spawn(move || vigiar(pingo))?;
    Ok(())
}

fn ler(arquivo: &Path) -> Vec<Site> {
    let texto = std::fs::read_to_string(arquivo).unwrap_or_default();
    serde_json::from_str(&texto).unwrap_or_default()
}

/// O que o Pingo deve dizer agora, em voz alta e no balão.
pub fn recado() -> Option<(Fala, String)> {
    quadro().recado()
}

/// A pessoa viu o balão, ou teve tempo para isso.
pub fn viram() {
    for site in &mut quadro().sites {
        if std::mem::take(&mut site.no_balao) {
            site.aviso = None;
        }
    }
}

fn vigiar(pingo: Controle) {
    loop {
        let mut quadro = quadro();
        loop {
            let agora = agenda::agora().utc;
            if quadro.sites.iter().any(|s| s.aviso.is_some()) {
                pingo.avisar();
            }
            if quadro.sites.iter().any(|s| s.proxima() <= agora) {
                break;
            }
            quadro = match quadro.espera(agora) {
                None => MUDOU.wait(quadro).unwrap_or_else(PoisonError::into_inner),
                Some(ms) => {
                    // Um pouco a mais, para não acordar um instante antes da hora.
                    let espera = Duration::from_millis(ms as u64 + 200);
                    MUDOU.wait_timeout(quadro, espera).unwrap_or_else(PoisonError::into_inner).0
                }
            };
        }
        let agora = agenda::agora().utc;
        let vez: Vec<String> =
            quadro.sites.iter().filter(|s| s.proxima() <= agora).map(|s| s.endereco.clone()).collect();
        // Os pedidos podem demorar: o painel não espera por eles.
        drop(quadro);
        let respostas = perguntar(&vez);
        let mut quadro = self::quadro();
        let agora = agenda::agora().utc;
        for (endereco, resposta) in vez.iter().zip(respostas) {
            // Pode ter sido tirado da lista enquanto isso.
            if let Some(site) = quadro.sites.iter_mut().find(|s| s.endereco == *endereco) {
                site.respondeu(resposta, agora);
            }
        }
        quadro.guardar();
    }
}

fn perguntar(enderecos: &[String]) -> Vec<Resposta> {
    let pedir = |endereco: &String| rede::situacao(endereco).map_or(Resposta::Nenhuma, Resposta::Numero);
    let mut respostas = Vec::new();
    for grupo in enderecos.chunks(JUNTOS) {
        std::thread::scope(|s| {
            let pedidos: Vec<_> = grupo.iter().map(|e| s.spawn(move || pedir(e))).collect();
            respostas.extend(pedidos.into_iter().map(|p| p.join().unwrap_or(Resposta::Nenhuma)));
        });
    }
    // Quem respondeu um erro existe, e a internet daqui também.
    let ninguem = respostas.iter().all(|r| *r == Resposta::Nenhuma);
    if ninguem && rede::situacao(TEM_INTERNET).is_err() {
        respostas.fill(Resposta::SemInternet);
    }
    respostas
}

#[tauri::command]
pub fn sites() -> Vec<Retrato> {
    quadro().sites.iter().map(Site::retrato).collect()
}

#[tauri::command]
pub fn sites_juntar(endereco: String) -> Result<Vec<Retrato>, String> {
    let endereco = arrumar(&endereco)?;
    {
        let mut quadro = quadro();
        if quadro.sites.iter().any(|s| s.endereco == endereco) {
            return Err("Esse já está na lista.".into());
        }
        if quadro.sites.len() >= MAXIMO {
            return Err(format!("A lista vai até {MAXIMO} sites."));
        }
        quadro.sites.push(Site::novo(endereco));
        quadro.guardar();
    }
    MUDOU.notify_all();
    Ok(sites())
}

#[tauri::command]
pub fn sites_tirar(endereco: String) -> Vec<Retrato> {
    let mut quadro = quadro();
    quadro.sites.retain(|s| s.endereco != endereco);
    quadro.guardar();
    drop(quadro);
    sites()
}

/// Confere todos agora, sem esperar a vez deles.
#[tauri::command]
pub fn sites_conferir() -> Vec<Retrato> {
    for site in &mut quadro().sites {
        site.visto = None;
    }
    MUDOU.notify_all();
    sites()
}

/// Para as perguntas por voz: quantos estão na lista e os nomes dos que estão fora.
#[tauri::command]
pub fn sites_fora() -> (usize, Vec<String>) {
    let quadro = quadro();
    let fora = quadro.sites.iter().filter(|s| s.fora_desde.is_some()).map(Site::nome).collect();
    (quadro.sites.len(), fora)
}

#[cfg(test)]
mod testes {
    use super::*;

    const OK: Resposta = Resposta::Numero(200);
    const ERRO: Resposta = Resposta::Numero(503);

    fn com(nomes: &[&str]) -> Quadro {
        let sites = nomes.iter().map(|n| Site::novo(arrumar(n).unwrap())).collect();
        Quadro { sites, arquivo: None }
    }

    #[test]
    fn arruma_o_que_a_pessoa_digita() {
        assert_eq!(arrumar(" exemplo.com.br ").unwrap(), "https://exemplo.com.br/");
        assert_eq!(arrumar("http://exemplo.com/a?b=1#c").unwrap(), "http://exemplo.com/a?b=1");
        assert_eq!(arrumar("localhost:3000").unwrap(), "https://localhost:3000/");
        for ruim in ["", "meu site", "exemplo", "file:///C:/x", "ftp://a.com", "https://eu:senha@a.com"] {
            assert!(arrumar(ruim).is_err(), "{ruim}");
        }
        assert_eq!(nome("https://www.exemplo.com.br/"), "exemplo.com.br");
        assert_eq!(nome("https://exemplo.com/loja/"), "exemplo.com/loja");
    }

    #[test]
    fn so_avisa_na_segunda_falha_e_conta_quanto_ficou_fora() {
        let mut q = com(&["a.com"]);
        q.sites[0].respondeu(OK, 0);
        assert_eq!(q.espera(0), Some(ENTRE));
        q.sites[0].respondeu(ERRO, ENTRE);
        assert_eq!(q.recado(), None);
        assert_eq!(q.espera(ENTRE), Some(CONFIRMAR));
        q.sites[0].respondeu(ERRO, ENTRE + CONFIRMAR);
        let (fala, texto) = q.recado().unwrap();
        assert!(fala == Fala::SiteFora && texto.contains("a.com") && texto.contains("503"), "{texto}");
        q.sites[0].aviso = None;
        // Continuar fora não é novidade.
        q.sites[0].respondeu(ERRO, 3 * ENTRE);
        assert_eq!(q.recado(), None);
        q.sites[0].respondeu(OK, ENTRE + 72 * MINUTO);
        let (fala, texto) = q.recado().unwrap();
        assert!(fala == Fala::SiteVoltou && texto.contains("1 h 12 min"), "{texto}");
    }

    #[test]
    #[ignore = "usa a internet"]
    fn sozinho_na_lista_o_site_que_caiu_nao_vira_falta_de_internet() {
        assert_eq!(perguntar(&["https://nao-existe-pingo.invalid/".into()]), [Resposta::Nenhuma]);
        assert_eq!(perguntar(&["https://example.com/".into()]), [Resposta::Numero(200)]);
    }

    #[test]
    fn um_tropeco_ou_a_internet_daqui_nao_contam() {
        let mut q = com(&["a.com"]);
        q.sites[0].respondeu(ERRO, 0);
        q.sites[0].respondeu(OK, CONFIRMAR);
        assert_eq!(q.recado(), None);
        q.sites[0].respondeu(ERRO, ENTRE);
        q.sites[0].respondeu(Resposta::SemInternet, ENTRE + CONFIRMAR);
        q.sites[0].respondeu(ERRO, 2 * ENTRE);
        assert_eq!(q.recado(), None);
        assert_eq!(q.sites[0].retrato().situacao, "duvida");
    }

    #[test]
    fn pedir_senha_tambem_e_estar_no_ar() {
        for n in [200, 204, 301, 401, 403, 405, 429] {
            assert!(Resposta::Numero(n).boa(), "{n}");
        }
        for n in [404, 410, 500, 502, 521] {
            assert!(!Resposta::Numero(n).boa(), "{n}");
        }
        assert!(!Resposta::Nenhuma.boa());
    }

    #[test]
    fn varios_de_uma_vez_cabem_em_um_balao() {
        let mut q = com(&["a.com", "b.com", "c.com", "d.com", "e.com"]);
        for site in &mut q.sites {
            site.respondeu(Resposta::Nenhuma, 0);
            site.respondeu(Resposta::Nenhuma, CONFIRMAR);
        }
        assert_eq!(q.recado().unwrap().1, "Saíram do ar: a.com, b.com, c.com e mais 2");
        // Um voltou antes de a pessoa ver: primeiro quem caiu, depois ele.
        q.sites[0].respondeu(OK, ENTRE);
        assert_eq!(q.recado().unwrap().1, "Saíram do ar: b.com, c.com, d.com e e.com");
        assert!(!q.sites[0].no_balao && q.sites[1].no_balao);
    }

    #[test]
    fn sem_sites_dorme_e_o_arquivo_lembra_quem_estava_fora() {
        assert_eq!(com(&[]).espera(0), None);
        let mut q = com(&["a.com"]);
        q.sites[0].fora_desde = Some(7);
        let texto = serde_json::to_string(&q.sites).unwrap();
        let lido: Vec<Site> = serde_json::from_str(&texto).unwrap();
        assert_eq!(lido[0].fora_desde, Some(7));
        assert_eq!(lido[0].proxima(), i64::MIN);
    }
}
