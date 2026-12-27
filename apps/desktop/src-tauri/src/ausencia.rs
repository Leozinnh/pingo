//! A bagunça que o Pingo faz quando a pessoa some: enfeita, "apaga" ou "quebra" a tela.
//!
//! É só desenho em uma janela transparente por cima de tudo. Nada da tela é lido, copiado ou
//! mudado (só as falhas do modo hacker, em `falhas`, copiam a imagem para entortá-la), os cliques
//! passam direto e o computador dorme e bloqueia na hora de sempre. Qualquer toque no mouse ou no
//! teclado tira tudo.

pub mod brinquedos;
mod cenas;
mod falhas;
mod festa;
mod letreiro;
mod palco;
mod panico;
mod papel;
pub mod travessura;
mod visita;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cenas::{CENAS, Cena, Elenco, Lugar, Saco};
pub use palco::CLASSE;
use palco::{Monitor, Palco};
pub use panico::{Dizeres, Estilo, Luz, Turma};
use papel::Sorte;
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::System::Power::{CallNtPowerInformation, POWER_INFORMATION_LEVEL};
use windows::Win32::UI::Shell::{QUNS_ACCEPTS_NOTIFICATIONS, QUNS_QUIET_TIME, SHQueryUserNotificationState};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

use crate::mascote::{self, Controle};

/// Segundos sem mouse nem teclado até ele aprontar.
const ESPERA: f64 = 12.0 * 60.0;
/// Depois disto sem ninguém voltar, ele sossega.
const CANSA: Duration = Duration::from_secs(2 * 60 * 60);
const QUADRO: Duration = Duration::from_millis(33);
/// Segundos para uma cena aparecer e para sumir.
const TROCA: f64 = 0.8;
/// Acima disto de pixels somados, só o monitor principal entra na brincadeira.
const MUITOS_PIXELS: i64 = 6_500_000;
const FESTA_MAIS_LONGA: f64 = 30.0;
/// O pânico não fecha antes disto.
const CARENCIA: Duration = Duration::from_millis(3500);

const FALAS: [&str; 5] = [
    "Era brincadeira! Sua tela está inteirinha.",
    "Era brincadeira! Ninguém mexeu em nada.",
    "Era brincadeira! Voltou rápido, hein?",
    "Era brincadeira! Já arrumei tudo.",
    "Era brincadeira! Eu só estava desenhando.",
];

static LIGADA: AtomicBool = AtomicBool::new(false);
/// Um show está na tela: a festa, as falhas, o pânico ou uma visita. A bagunça dá lugar a ele.
static EM_SHOW: AtomicBool = AtomicBool::new(false);
static SACO: Mutex<Saco> = Mutex::new(Saco::novo());

pub fn ligar(ligada: bool) {
    LIGADA.store(ligada, Ordering::Relaxed);
}

/// Começa a esperar a pessoa sair. `descansando` diz se o Pomodoro está usando a tela.
pub fn iniciar(pingo: Controle, descansando: impl Fn() -> bool + Send + 'static) -> std::io::Result<()> {
    std::thread::Builder::new().name("ausencia".into()).spawn(move || vigiar(pingo, descansando))?;
    Ok(())
}

/// Joga confete, cartas e estrelas no monitor principal. Volta na hora.
pub fn festa(segundos: f64) {
    if !mascote::telas_cheias().is_empty() || EM_SHOW.swap(true, Ordering::Relaxed) {
        return;
    }
    let abriu = std::thread::Builder::new().name("festa".into()).spawn(move || {
        por_monitor();
        if let Some(monitor) = palco::monitores().first() {
            let dura = segundos.clamp(1.0, FESTA_MAIS_LONGA);
            let cena = festa::Festa::nova(lugar(monitor), sorte(), dura);
            if let Ok(palco) = Palco::abrir(monitor) {
                apresentar(&mut [(palco, Box::new(cena))], &mut Elenco::default(), &mut || false);
            }
        }
        EM_SHOW.store(false, Ordering::Relaxed);
    });
    if abriu.is_err() {
        EM_SHOW.store(false, Ordering::Relaxed);
    }
}

/// Encena um surto e volta quando ele acaba. Uma tecla ou um clique também o encerra, mas não logo
/// no começo: quem mandou o deploy ainda está com as mãos no teclado.
/// `false` se não dava para mostrar.
pub fn panico(dizeres: &Dizeres) -> bool {
    if !mascote::telas_cheias().is_empty() || EM_SHOW.swap(true, Ordering::Relaxed) {
        return false;
    }
    por_monitor();
    let mut palcos: Vec<(Palco, Box<dyn Cena>)> = escolher(palco::monitores())
        .iter()
        .filter_map(|m| {
            let cena = panico::Panico::novo(lugar(m), sorte(), dizeres);
            Some((Palco::abrir(m).ok()?, Box::new(cena) as Box<dyn Cena>))
        })
        .collect();
    let abriu = !palcos.is_empty();
    if abriu {
        let (comecou, mut antes) = (Instant::now(), Toque::agora());
        apresentar(&mut palcos, &mut Elenco::default(), &mut || {
            let agora = Toque::agora();
            let tocou = agora.foi_de_proposito(&antes) && comecou.elapsed() > CARENCIA;
            antes = agora;
            tocou
        });
    }
    EM_SHOW.store(false, Ordering::Relaxed);
    abriu
}

/// O Pingo de um amigo entra, entrega o recado e vai embora. `false` se não dava para mostrar.
pub fn visitar(nome: &str, recado: &str) -> bool {
    if !mascote::telas_cheias().is_empty() || EM_SHOW.swap(true, Ordering::Relaxed) {
        return false;
    }
    por_monitor();
    let mut abriu = false;
    if let Some(monitor) = palco::monitores().first()
        && let Ok(palco) = Palco::abrir(monitor)
    {
        abriu = true;
        let cena = visita::Visita::nova(lugar(monitor), chao(monitor), nome, recado);
        apresentar(&mut [(palco, Box::new(cena))], &mut Elenco::default(), &mut || false);
    }
    EM_SHOW.store(false, Ordering::Relaxed);
    abriu
}

/// Onde os pés dele ficam no monitor principal: em cima da barra de tarefas.
fn chao(m: &Monitor) -> f64 {
    let mut area = RECT::default();
    let lida = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut area).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    let fim = if lida.is_ok() { area.bottom } else { m.tudo.bottom };
    (fim - m.tudo.top) as f64
}

/// O último uso do mouse ou do teclado, e onde o mouse estava.
struct Toque {
    quando: u32,
    mouse: POINT,
}

impl Toque {
    fn agora() -> Toque {
        let mut mouse = POINT::default();
        let _ = unsafe { GetCursorPos(&mut mouse) };
        Toque { quando: mascote::ultimo_uso(), mouse }
    }

    /// Uma tecla ou um clique: só passar o mouse não vale.
    fn foi_de_proposito(&self, antes: &Toque) -> bool {
        self.quando != antes.quando && self.mouse == antes.mouse
    }
}

/// Faz a imagem dos monitores falhar, para o modo hacker, até o fim do roteiro ou até `parar`.
pub fn falhar(parar: impl Fn() -> bool + Send + 'static) -> Option<JoinHandle<()>> {
    if !mascote::telas_cheias().is_empty() || EM_SHOW.swap(true, Ordering::Relaxed) {
        return None;
    }
    let encenar = move || {
        por_monitor();
        let mut palcos: Vec<(Palco, Box<dyn Cena>)> = escolher(palco::monitores())
            .iter()
            .filter_map(|m| {
                let cena = falhas::Falhas::novas(lugar(m), m, sorte().0);
                Some((Palco::abrir(m).ok()?, Box::new(cena) as Box<dyn Cena>))
            })
            .collect();
        if !palcos.is_empty() {
            apresentar(&mut palcos, &mut Elenco::default(), &mut || parar());
        }
        EM_SHOW.store(false, Ordering::Relaxed);
    };
    let abriu = std::thread::Builder::new().name("falhas".into()).spawn(encenar);
    if abriu.is_err() {
        EM_SHOW.store(false, Ordering::Relaxed);
    }
    abriu.ok()
}

/// O que pode impedir a brincadeira.
#[derive(Clone, Copy, Debug)]
struct Agora {
    ligada: bool,
    /// O Pingo está na tela: quem o escondeu não quer vê-lo aprontando.
    a_vista: bool,
    bloqueada: bool,
    tela_cheia: bool,
    /// Apresentação, jogo ou outra coisa que o Windows não deixa interromper.
    ocupado: bool,
    /// Algum programa pediu para a tela não apagar: um vídeo ou uma chamada.
    assistindo: bool,
    descansando: bool,
}

impl Agora {
    fn ver(descansando: bool) -> Agora {
        let livre = unsafe { SHQueryUserNotificationState() }
            .is_ok_and(|estado| [QUNS_ACCEPTS_NOTIFICATIONS, QUNS_QUIET_TIME].contains(&estado));
        Agora {
            ligada: LIGADA.load(Ordering::Relaxed),
            a_vista: mascote::a_vista(),
            bloqueada: mascote::tela_bloqueada(),
            tela_cheia: !mascote::telas_cheias().is_empty(),
            ocupado: !livre,
            assistindo: tela_presa(),
            descansando,
        }
    }

    fn pode(self) -> bool {
        self.ligada
            && self.a_vista
            && !(self.bloqueada || self.tela_cheia || self.ocupado || self.assistindo || self.descansando)
    }
}

/// Algum programa está segurando a tela acesa.
fn tela_presa() -> bool {
    const SYSTEM_EXECUTION_STATE: POWER_INFORMATION_LEVEL = POWER_INFORMATION_LEVEL(16);
    const ES_DISPLAY_REQUIRED: u32 = 2;
    let mut estado = 0u32;
    let resposta = unsafe {
        CallNtPowerInformation(
            SYSTEM_EXECUTION_STATE,
            None,
            0,
            Some((&raw mut estado).cast()),
            size_of::<u32>() as u32,
        )
    };
    resposta.is_ok() && estado & ES_DISPLAY_REQUIRED != 0
}

fn vigiar(pingo: Controle, descansando: impl Fn() -> bool) {
    por_monitor();
    #[cfg_attr(not(debug_assertions), expect(unused_mut, reason = "só o teste encurta a espera"))]
    let mut espera = ESPERA;
    #[cfg(debug_assertions)]
    match pedido_de_teste() {
        Some(Teste::Espera(segundos)) => espera = segundos,
        Some(Teste::Cena(cena, segundos)) => {
            std::thread::sleep(Duration::from_secs(4));
            let comeco = Instant::now();
            return aprontar(pingo, cena, &mut || comeco.elapsed().as_secs_f64() > segundos);
        }
        None => {}
    }
    loop {
        let falta = espera - mascote::sem_uso();
        if falta > 0.0 || !LIGADA.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_secs_f64(falta.clamp(1.0, 30.0)));
            continue;
        }
        if !Agora::ver(descansando()).pode() {
            std::thread::sleep(Duration::from_secs(15));
            continue;
        }
        let comeco = Instant::now();
        let mut conferiu = Instant::now();
        aprontar(pingo, None, &mut || {
            if EM_SHOW.load(Ordering::Relaxed) {
                return true;
            }
            if conferiu.elapsed() < Duration::from_secs(1) {
                return false;
            }
            conferiu = Instant::now();
            // Escondido por nós, ele continua contando como à vista.
            comeco.elapsed() > CANSA || !Agora::ver(descansando()).pode()
        });
        // Uma vez por ausência: só recomeça a contar depois que alguém voltar.
        while mascote::sem_uso() >= espera {
            std::thread::sleep(Duration::from_secs(5));
        }
    }
}

/// Troca de cena até alguém voltar ou até `parar`.
fn aprontar(pingo: Controle, forcada: Option<usize>, parar: &mut dyn FnMut() -> bool) {
    let comeco = Instant::now();
    let mut voltou = false;
    let mut chega = || {
        // O último toque foi depois do começo: alguém mexeu.
        voltou = mascote::sem_uso() + 0.1 < comeco.elapsed().as_secs_f64();
        voltou || parar()
    };
    let mut sorte = sorte();
    let mut elenco = Elenco::default();
    let monitores = escolher(palco::monitores());
    let mut palcos: Vec<Palco> = monitores.iter().filter_map(|m| Palco::abrir(m).ok()).collect();
    if palcos.is_empty() {
        return;
    }
    pingo.dar_lugar(true);
    loop {
        let qual = forcada.unwrap_or_else(|| {
            SACO.lock().unwrap_or_else(std::sync::PoisonError::into_inner).tirar(&mut sorte)
        });
        let mut elencados: Vec<(Palco, Box<dyn Cena>)> = palcos
            .drain(..)
            .map(|p| {
                let lugar = Lugar { l: p.l as f64, a: p.a as f64, e: p.escala };
                (p, CENAS[qual].1(lugar, Sorte((sorte.fracao() * 1e15) as u64)))
            })
            .collect();
        let interrompida = apresentar(&mut elencados, &mut elenco, &mut chega);
        if interrompida {
            // As janelas somem aqui, antes de qualquer outra coisa.
            break;
        }
        palcos.extend(elencados.into_iter().map(|(p, _)| p));
        elenco.arrumar();
    }
    pingo.dar_lugar(false);
    if voltou {
        pingo.responder(sorte.um_de(&FALAS).to_owned());
    }
}

/// Mostra uma cena até o fim, ao mesmo tempo em cada palco. Devolve se foi interrompida.
fn apresentar(
    palcos: &mut [(Palco, Box<dyn Cena>)],
    elenco: &mut Elenco,
    chega: &mut dyn FnMut() -> bool,
) -> bool {
    let (mut entrou, mut saindo) = (0.0, 0.0);
    for (palco, _) in palcos.iter_mut() {
        palco.limpar();
        palco.opaco(0.0);
    }
    let quadro = palcos.iter().map(|(_, cena)| cena.quadro()).min().unwrap_or(QUADRO);
    let mut antes = Instant::now();
    loop {
        palco::ouvir_o_windows();
        if chega() {
            return true;
        }
        if palco::monitor_apagado() {
            std::thread::sleep(Duration::from_millis(250));
            antes = Instant::now();
            continue;
        }
        let comeco = Instant::now();
        // Depois de um engasgo a cena continua de onde estava, em vez de pular.
        let dt = (comeco - antes).as_secs_f64().min(0.1);
        antes = comeco;
        entrou += dt;
        elenco.relogio += dt;
        if palcos.iter().all(|(_, cena)| cena.acabou()) {
            saindo += dt;
        }
        if saindo > TROCA {
            return false;
        }
        for (palco, cena) in palcos.iter_mut() {
            palco.desenhar(cena.as_mut(), dt, elenco);
            palco.opaco(f64::min(entrou, TROCA - saindo) / TROCA);
            palco.mostrar();
        }
        std::thread::sleep(quadro.saturating_sub(comeco.elapsed()));
    }
}

/// Todos os monitores, ou só o principal se juntos eles forem grandes demais.
fn escolher(mut monitores: Vec<Monitor>) -> Vec<Monitor> {
    if monitores.iter().map(Monitor::pixels).sum::<i64>() > MUITOS_PIXELS {
        monitores.truncate(1);
    }
    monitores
}

fn lugar(m: &Monitor) -> Lugar {
    let (l, a) = (m.tudo.right - m.tudo.left, m.tudo.bottom - m.tudo.top);
    Lugar { l: l as f64, a: a as f64, e: m.escala }
}

fn sorte() -> Sorte {
    Sorte(SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64))
}

/// As medidas desta linha de execução passam a ser em pixels de verdade de cada monitor.
fn por_monitor() {
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
    };
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

#[cfg(debug_assertions)]
enum Teste {
    /// Encurta a espera; o resto é como na versão final.
    Espera(f64),
    /// Mostra uma cena, ou todas, por alguns segundos.
    Cena(Option<usize>, f64),
}

/// `PINGO_AUSENCIA=giz:10` mostra uma cena, `todas:60` mostra todas, `festa:5` joga confete e
/// `espera:20` espera só 20 segundos. Não existe na versão final.
#[cfg(debug_assertions)]
fn pedido_de_teste() -> Option<Teste> {
    let pedido = std::env::var("PINGO_AUSENCIA").ok()?;
    let (nome, segundos) = pedido.split_once(':').unwrap_or((&pedido, "10"));
    let segundos = segundos.parse().unwrap_or(10.0);
    match nome {
        "espera" => Some(Teste::Espera(segundos)),
        "festa" => {
            std::thread::sleep(Duration::from_secs(4));
            festa(segundos);
            None
        }
        _ => Some(Teste::Cena(CENAS.iter().position(|(cena, _)| *cena == nome), segundos)),
    }
}

#[cfg(test)]
mod testes;
