//! A janela transparente do Pingo, feita direto com o Windows.
//!
//! O Windows chama `ao_receber` a cada acontecimento do mouse e do menu, e `viver` avança
//! o Pingo no ritmo do monitor. Nos pontos totalmente transparentes o clique passa para
//! o que estiver atrás.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetCursorPos, HWND_TOPMOST, IDC_HAND, LoadCursorW,
    MA_NOACTIVATE, MONITORINFOF_PRIMARY, MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx,
    PBT_APMRESUMEAUTOMATIC, PM_REMOVE, PeekMessageW, PostMessageW, QS_ALLINPUT, RegisterClassW, SW_HIDE,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, ShowWindow, WM_APP,
    WM_CAPTURECHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_POWERBROADCAST,
    WM_QUIT, WM_RBUTTONUP, WM_WTSSESSION_CHANGE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK, WaitMessage,
};
use windows::core::{BOOL, w};

use super::ajustes::Ajustes;
use super::brincadeiras::Tipo as Brincadeira;
use super::estado::{Acaso, Mundo, Papel, Pausa, Pingo};
use super::fichas::{Anim, Lado};
use super::janelas;
use super::maos::{self, Maos};
use super::menu::{self, Escolha, Vista};
use super::piadas;
use super::programador::Editores;
use super::ritmo::Ritmo;
use super::roupas::{self, Roupa};
use super::sprites::{self, Acervo};
use super::tela::{Imagem, Tela};
use super::tela_cheia;
use crate::agenda;
use crate::ausencia;
use crate::bomdia;
use crate::comandos::{self, Comando};
use crate::dev;
use crate::epoca;
use crate::inicio;
use crate::painel::Aba;
use crate::pomodoro::balao::{self, AoTocar, Aviso, Lugar, Tema, Toque};
use crate::pomodoro::{self, Acao, Jeito};
use crate::saude;
use crate::sites;
use crate::voz::{self, Fala};

/// Pedido da bandeja para abrir o menu.
const MSG_MENU: u32 = WM_APP + 1;
/// Há um recado em `RECADOS`. O `WM_APP + 2` é do menu.
const MSG_RECADO: u32 = WM_APP + 3;
/// A agenda tem algo a avisar. O texto fica com ela até a hora de mostrar.
const MSG_AVISO: u32 = WM_APP + 10;
/// O tamanho dele no truque de mágica: gigante, ou bem pequeno se já for grande.
const GIGANTE: f64 = 2.0;
const MINGUADO: f64 = 0.5;
/// De onde ele cai depois de sumir, contando do alto da tela. Desta altura ele fica tonto.
const ALTURA_DA_VOLTA: f64 = 0.22;
/// O mouse precisa andar isto, com o botão apertado, para ser arraste e não clique.
const LIMIAR_ARRASTE: f64 = 5.0;
/// Depois que a janela dele se mexe, por quanto tempo ficar atento ao próximo movimento.
const LEVADO: Duration = Duration::from_millis(500);
/// Segundos entre as conferências da tela e da posição acima das outras janelas.
const CONFERENCIA: f64 = 0.5;
/// De quanto em quanto tempo ver se há um editor de código aberto.
const VER_EDITORES: Duration = Duration::from_secs(5);
/// O menor tempo entre um comentário de programador e o seguinte.
const ENTRE_COMENTARIOS: Duration = Duration::from_secs(150);
/// Quantos segundos ele acena no bom dia.
const ACENO: f64 = 3.0;
/// Quanto dura a festa de quando ele dá os parabéns.
const FESTA: f64 = 4.0;
/// Chance de ele reclamar de um soco.
const CHANCE_DE_RECLAMAR: f64 = 0.45;
/// O tamanho do balão no modo hacker, comparado ao comum.
const BALAO_DE_HACKER: f64 = 0.85;
/// Segundos em que a imagem de uma ação se dissolve na da seguinte.
const DISSOLVER: f64 = 0.12;
/// O mesmo ao começar e terminar um giro, e na batida da queda. Mais que isto encobriria
/// o movimento.
const DISSOLVER_RAPIDO: f64 = 0.05;
/// A partir destes quadros por segundo, vale esperar o monitor em vez do relógio comum.
const FPS_LISO: f64 = 30.0;

/// O que o Pingo pede ao resto do programa.
#[derive(Clone, Copy, Debug)]
pub enum Pedido {
    Abrir(Aba),
    /// Perguntar a mensagem e se ela vai para a área de trabalho, e criar a nota.
    CriarNota,
    /// Liga ou desliga o "ei Pingo".
    Escutar(bool),
    BaixarOuvido,
    /// Desfaz o último pedido por voz.
    Desfazer,
    Atualizar,
    /// Um dos comandos úteis. Ele ainda pode perguntar antes.
    Comando(Comando),
    /// Passar a aceitar comandos, e atender este.
    LigarComandos(Comando),
    /// A pessoa confirmou este.
    Rodar(Comando),
    Fechar,
}

/// O que o menu mostra e quem sabe é o resto do programa.
#[derive(Clone, Default)]
pub struct Situacao {
    pub escutando: bool,
    pub novidade: bool,
    /// O que está sendo baixado, no lugar da linha sobre o computador.
    pub baixando: Option<String>,
}

/// Comanda o Pingo a partir de outra parte do programa.
#[derive(Clone, Copy)]
pub struct Controle(isize);

impl Controle {
    /// Abre o menu onde o mouse estiver.
    pub fn abrir_menu(self) {
        // Só falha se a janela não existir mais, e aí não há menu para abrir.
        unsafe {
            let _ = PostMessageW(Some(HWND(self.0 as _)), MSG_MENU, WPARAM(0), LPARAM(0));
        }
    }
}

/// O que o Pomodoro e o painel pedem ao Pingo.
enum Recado {
    /// `None` fecha o balão.
    Dizer(Option<Aviso>),
    Comemorar,
    Descansar(bool),
    AceitarComandos,
    /// Uma piada ou um jogo; `None` é um jogo qualquer.
    Brincar(Option<Brincadeira>),
    /// Os truques de mágica: valem até o recado contrário.
    Crescer(bool),
    Sumir(bool),
    /// Uma resposta de conversa, no balão de fala.
    Responder(String),
    /// Sai da tela enquanto a bagunça da ausência usa um desenho dele.
    DarLugar(bool),
    Hacker(bool),
    /// Encena isto, por estes segundos ou uma vez.
    Atuar(Anim, f64),
    /// Some em fumaça e volta neste ponto da tela dele, em frações, ou no mesmo lugar.
    Fumaca(Option<(f64, f64)>),
}

/// Ele está na tela: nem escondido, nem dando lugar a algo em tela cheia.
static A_VISTA: AtomicBool = AtomicBool::new(true);

pub fn a_vista() -> bool {
    A_VISTA.load(Ordering::Relaxed)
}

static RECADOS: Mutex<Vec<Recado>> = Mutex::new(Vec::new());

impl Controle {
    /// Mostra um balão ao lado do Pingo, no lugar do que estiver aberto.
    pub fn dizer(self, aviso: Option<Aviso>) {
        self.mandar(Recado::Dizer(aviso));
    }

    /// Faz festa, como em um clique, se ele estiver à vista e não estiver caindo nem no arraste.
    pub fn comemorar(self) {
        self.mandar(Recado::Comemorar);
    }

    /// Liga a chave "Aceitar comandos". Vale já, e fica salvo.
    pub fn aceitar_comandos(self) {
        comandos::ligar(true);
        self.mandar(Recado::AceitarComandos);
    }

    /// Conta uma piada ou começa um jogo assim que der, mesmo com "Brincar comigo" desligado.
    /// `None` sorteia um jogo.
    pub fn brincar(self, brincadeira: Option<Brincadeira>) {
        self.mandar(Recado::Brincar(brincadeira));
    }

    /// Fica gigante, ou bem pequeno se já for grande. O tamanho escolhido no menu não muda.
    pub fn crescer(self, crescer: bool) {
        self.mandar(Recado::Crescer(crescer));
    }

    /// Some e, na volta, cai do alto em outro lugar da tela.
    pub fn sumir(self, sumir: bool) {
        self.mandar(Recado::Sumir(sumir));
    }

    pub fn descansar(self, descansar: bool) {
        self.mandar(Recado::Descansar(descansar));
    }

    /// Diz um texto de qualquer tamanho no balão de fala, mexendo a boca.
    pub fn responder(self, texto: String) {
        self.mandar(Recado::Responder(texto));
    }

    /// Some sem fumaça e volta para o mesmo lugar.
    pub fn dar_lugar(self, dar: bool) {
        self.mandar(Recado::DarLugar(dar));
    }

    /// Veste a roupa de hacker e vai para o canto, sem falar nada em voz alta. Os balões ficam
    /// verdes.
    pub fn hacker(self, ligar: bool) {
        self.mandar(Recado::Hacker(ligar));
    }

    /// Toca a animação uma vez, ou a repete por este tempo.
    pub fn atuar(self, anim: Anim, segundos: f64) {
        self.mandar(Recado::Atuar(anim, segundos));
    }

    /// Some em uma nuvem de fumaça e reaparece neste ponto da tela em que está, com (0, 0) no
    /// alto à esquerda e (1, 1) no chão à direita. No alto, ele cai.
    pub fn fumaca(self, para: Option<(f64, f64)>) {
        self.mandar(Recado::Fumaca(para));
    }

    fn mandar(self, recado: Recado) {
        RECADOS.lock().unwrap_or_else(PoisonError::into_inner).push(recado);
        unsafe {
            let _ = PostMessageW(Some(HWND(self.0 as _)), MSG_RECADO, WPARAM(0), LPARAM(0));
        }
    }

    /// A janela dele, para quem precisa de uma.
    pub fn janela(self) -> HWND {
        HWND(self.0 as _)
    }

    /// Mostra o recado da agenda assim que der: escondido, ele espera para voltar.
    pub fn avisar(self) {
        unsafe {
            let _ = PostMessageW(Some(HWND(self.0 as _)), MSG_AVISO, WPARAM(0), LPARAM(0));
        }
    }
}

thread_local! {
    static JANELA: RefCell<Option<Janela>> = const { RefCell::new(None) };
}

/// Usa a janela, se ela existir e não estiver em uso.
///
/// Algumas chamadas ao Windows enviam outra mensagem antes de voltar. Nesse caso a janela
/// já está em uso, e a resposta é `None`.
fn com_janela<T>(usar: impl FnOnce(&mut Janela) -> T) -> Option<T> {
    JANELA.with(|janela| janela.try_borrow_mut().ok()?.as_mut().map(usar))
}

/// Abre a janela em uma linha de execução própria e espera ela existir.
pub fn iniciar(
    arquivo_ajustes: PathBuf,
    pomodoro: pomodoro::Controle,
    situacao: impl Fn() -> Situacao + Send + 'static,
    pedir: impl Fn(Pedido) + Send + 'static,
) -> Result<Controle, String> {
    let (avisar, esperar) = mpsc::channel();
    std::thread::Builder::new()
        .name("mascote".into())
        .spawn(move || {
            let criada = unsafe { criar(arquivo_ajustes, pomodoro, Box::new(situacao), Rc::new(pedir)) }
                .map_err(|e| format!("não consegui criar a janela do Pingo: {e}"));
            let abriu = criada.is_ok();
            let _ = avisar.send(criada.map(|hwnd| Controle(hwnd.0 as isize)));
            if abriu {
                unsafe { viver() };
            }
        })
        .map_err(|e| e.to_string())?;
    esperar.recv().map_err(|e| e.to_string())?
}

unsafe fn criar(
    arquivo_ajustes: PathBuf,
    pomodoro: pomodoro::Controle,
    situacao: Box<dyn Fn() -> Situacao>,
    pedir: Rc<dyn Fn(Pedido)>,
) -> windows::core::Result<HWND> {
    unsafe {
        // Posições em pixels reais de cada monitor, sem o Windows esticar a imagem.
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            hCursor: LoadCursorW(None, IDC_HAND)?,
            lpszClassName: w!("PingoMascote"),
            ..Default::default()
        };
        if RegisterClassW(&classe) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        // LAYERED: transparência por pixel. TOPMOST: sempre no topo.
        // TOOLWINDOW: fora da barra de tarefas e do Alt+Tab. NOACTIVATE: não rouba o teclado.
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            classe.lpszClassName,
            w!("Pingo"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instancia),
            None,
        )?;
        JANELA.set(Some(Janela::nova(hwnd, arquivo_ajustes, pomodoro, situacao, pedir)?));
        // Para o Pomodoro saber que a tela foi bloqueada. Sem isto, ele só não conta a ausência.
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        Ok(hwnd)
    }
}

/// O que esperar antes do próximo quadro.
enum Espera {
    /// Escondido: nada a fazer até chegar uma mensagem.
    Mensagem,
    Tempo(Duration),
    /// Tantas atualizações do monitor. É o que deixa o movimento liso.
    Monitor(u32),
}

/// Atende as mensagens e avança o Pingo, até o programa fechar.
unsafe fn viver() {
    let mut msg = MSG::default();
    loop {
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return;
                }
                DispatchMessageW(&msg);
            }
            match com_janela(|j| j.proxima_espera()).unwrap_or(Espera::Mensagem) {
                Espera::Mensagem => {
                    let _ = WaitMessage();
                }
                Espera::Tempo(tempo) => {
                    let ms = tempo.as_millis() as u32;
                    MsgWaitForMultipleObjectsEx(None, ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                }
                Espera::Monitor(vezes) => {
                    for _ in 0..vezes {
                        if DwmFlush().is_err() {
                            // Sem o compositor (raro, em acesso remoto), vale o relógio comum.
                            std::thread::sleep(Duration::from_millis(8));
                        }
                    }
                }
            }
        }
        com_janela(|j| j.tique());
        if menu::aberto()
            && let Some(vista) = com_janela(|j| j.vista())
        {
            // O tempo do Pomodoro anda com o menu aberto.
            menu::atualizar(vista);
        }
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let tratada = match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => com_janela(|j| j.mouse_moveu()),
        WM_MOUSELEAVE => com_janela(|j| j.mouse_dentro = false),
        WM_LBUTTONDOWN => com_janela(|j| j.apertou()),
        WM_LBUTTONUP => com_janela(|j| j.soltou()),
        WM_CAPTURECHANGED => com_janela(|j| j.perdeu_o_mouse()),
        WM_RBUTTONUP => {
            abrir_menu(hwnd);
            Some(())
        }
        MSG_MENU => {
            // Clicar de novo na bandeja fecha o menu em vez de reabrir.
            if !menu::acabou_de_fechar() {
                abrir_menu(hwnd);
            }
            Some(())
        }
        MSG_RECADO => com_janela(|j| j.ler_recados()),
        WM_WTSSESSION_CHANGE => com_janela(|j| match wparam.0 as u32 {
            WTS_SESSION_LOCK => j.pomodoro.bloquearam_a_tela(),
            WTS_SESSION_UNLOCK => j.pomodoro.desbloquearam_a_tela(),
            _ => {}
        }),
        WM_POWERBROADCAST if wparam.0 as u32 == PBT_APMRESUMEAUTOMATIC => {
            com_janela(|j| j.pomodoro.acordou())
        }
        MSG_AVISO => com_janela(|j| {
            j.tem_aviso = true;
            j.maos.parar(&mut j.pingo);
        }),
        menu::MSG_ESCOLHA => {
            escolheram();
            Some(())
        }
        _ => None,
    };
    match tratada {
        Some(()) => LRESULT(0),
        None => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn abrir_menu(hwnd: HWND) {
    let vista = com_janela(|j| {
        j.maos.parar(&mut j.pingo);
        j.pingo.esperou();
        // Pode ter mudado por fora, no Gerenciador de Tarefas ou no desinstalador.
        j.com_windows = inicio::ligado();
        j.vista()
    });
    if let Some(vista) = vista {
        menu::abrir(hwnd, mouse(), vista);
    }
}

/// Aplica o que foi escolhido no menu e atualiza o que ele mostra.
fn escolheram() {
    let Some(escolha) = menu::escolhida() else { return };
    let vista = com_janela(|j| {
        j.escolheu(escolha);
        j.vista()
    });
    if let Some(vista) = vista {
        menu::atualizar(vista);
    }
}

/// A imagem da ação que acabou, enquanto dá lugar à nova.
struct Anterior {
    imagem: Imagem,
    desde: Instant,
    duracao: f64,
}

impl Anterior {
    /// Quanto da troca já passou; 1 ou mais é o fim.
    fn fracao(&self) -> f64 {
        self.desde.elapsed().as_secs_f64() / self.duracao
    }
}

struct Janela {
    hwnd: HWND,
    pingo: Pingo,
    maos: Maos,
    ajustes: Ajustes,
    arquivo_ajustes: PathBuf,
    pomodoro: pomodoro::Controle,
    /// Abre junto com o Windows.
    com_windows: bool,
    /// O Pomodoro está no descanso.
    descansando: bool,
    /// A janela em que ele pode sentar, ou em que já está.
    poleiro: Option<isize>,
    /// Até quando acompanhar de perto a janela que se mexeu.
    levado: Option<Instant>,
    situacao: Box<dyn Fn() -> Situacao>,
    pedir: Rc<dyn Fn(Pedido)>,
    acervo: Acervo,
    tela: Tela,
    /// O último quadro mostrado e a animação dele.
    atual: Imagem,
    anim: Option<Anim>,
    /// A imagem da ação anterior, enquanto se dissolve.
    anterior: Option<Anterior>,
    inicio: Instant,
    ultimo_tique: Instant,
    ultima_conferencia: Instant,
    ritmo: Ritmo,
    /// Atualizações do monitor pedidas para o quadro atual.
    vezes: u32,
    /// Escolhido no menu.
    escondido: bool,
    /// Sumiu sozinho, por causa de um vídeo ou jogo em tela cheia.
    tela_cheia: bool,
    mouse_dentro: bool,
    /// Onde o botão do mouse foi apertado, enquanto continuar apertado.
    aperto: Option<POINT>,
    /// A agenda, o vigia do computador ou o bom dia estão esperando ele falar.
    tem_aviso: bool,
    /// De quem é o aviso que está no balão.
    de_quem: DeQuem,
    /// O que ele vai encenar foi pedido pela pessoa, e merece um comentário.
    pediram: bool,
    /// Os truques de mágica.
    crescido: bool,
    sumido: bool,
    /// Outra janela está desenhando o Pingo no lugar desta.
    deu_lugar: bool,
    /// No meio do espetáculo dos terminais.
    hacker: bool,
    editores: Editores,
    /// Há um editor de código aberto.
    programando: bool,
    viu_editores: Instant,
    comentou: Instant,
    acaso: Acaso,
}

#[derive(Clone, Copy, PartialEq)]
enum DeQuem {
    Agenda,
    Saude,
    Sites,
    Epoca,
    BomDia,
    Dev,
}

impl Janela {
    fn nova(
        hwnd: HWND,
        arquivo_ajustes: PathBuf,
        pomodoro: pomodoro::Controle,
        situacao: Box<dyn Fn() -> Situacao>,
        pedir: Rc<dyn Fn(Pedido)>,
    ) -> windows::core::Result<Janela> {
        let ajustes = Ajustes::ler(&arquivo_ajustes);
        let mut telas = listar_telas(ajustes.tamanho.fator());
        if telas.is_empty() {
            // Todos os monitores estão desligados; quando um voltar, a conferência corrige.
            let tudo = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
            telas.push(medir_tela(tudo, tudo, ajustes.tamanho.fator()));
        }
        voz::ligar(ajustes.falar);
        saude::ligar(ajustes.vigiar);
        comandos::ligar(ajustes.comandos);
        ausencia::ligar(ajustes.ausencia);
        bomdia::ligar(ajustes.bom_dia);
        let mundo = telas[0];
        let semente = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let agora = Instant::now();
        Ok(Janela {
            hwnd,
            pingo: Pingo::novo(telas, ajustes.modo, semente),
            maos: Maos::novas(ajustes.brincar, semente),
            ajustes,
            arquivo_ajustes,
            pomodoro,
            com_windows: inicio::ligado(),
            descansando: false,
            poleiro: None,
            levado: None,
            situacao,
            pedir,
            acervo: Acervo::novo(mundo.escala, roupas::atual(), Anim::COMUNS[0]),
            tela: tela_para(mundo.escala, roupas::atual())?,
            atual: Imagem::default(),
            anim: None,
            anterior: None,
            inicio: agora,
            ultimo_tique: agora,
            ultima_conferencia: agora,
            ritmo: Ritmo::novo(hz_do_monitor()),
            vezes: 1,
            escondido: false,
            tela_cheia: false,
            mouse_dentro: false,
            aperto: None,
            tem_aviso: false,
            de_quem: DeQuem::Agenda,
            pediram: false,
            crescido: false,
            sumido: false,
            deu_lugar: false,
            hacker: false,
            editores: Editores::default(),
            programando: false,
            viu_editores: agora,
            comentou: agora,
            acaso: Acaso(semente.rotate_left(17) | 1),
        })
    }

    /// O tamanho dele agora.
    fn fator(&self) -> f64 {
        match self.ajustes.tamanho.fator() {
            normal if !self.crescido => normal,
            normal if normal > 1.0 => MINGUADO,
            _ => GIGANTE,
        }
    }

    /// Quadros por segundo de que ele precisa agora, até o que o computador aguenta.
    fn fps(&self) -> f64 {
        let teto = self.ritmo.teto();
        let sendo_levado = self.levado.is_some_and(|ate| Instant::now() < ate);
        if self.anterior.is_some() || self.maos.animando() || sendo_levado {
            teto
        } else {
            self.pingo.fps().min(teto)
        }
    }

    fn proxima_espera(&mut self) -> Espera {
        let fps = self.fps();
        if self.escondido && balao::aberto() {
            Espera::Tempo(Duration::from_secs(1))
        } else if self.escondido {
            Espera::Mensagem
        } else if self.tela_cheia {
            Espera::Tempo(Duration::from_secs_f64(CONFERENCIA))
        } else if fps >= FPS_LISO {
            self.vezes = self.ritmo.esperar(fps);
            Espera::Monitor(self.vezes)
        } else {
            let intervalo = Duration::from_secs_f64(1.0 / fps);
            Espera::Tempo(intervalo.saturating_sub(self.ultimo_tique.elapsed()))
        }
    }

    fn tique(&mut self) {
        if self.escondido {
            if balao::aberto() {
                self.levar_balao();
            }
            return;
        }
        if self.tela_cheia {
            // Invisível, só confere de vez em quando se já pode voltar.
            if self.ultima_conferencia.elapsed().as_secs_f64() >= CONFERENCIA * 0.9 {
                self.ultima_conferencia = Instant::now();
                self.conferir_tela();
            }
            return;
        }
        let passou = self.ultimo_tique.elapsed().as_secs_f64();
        let mut dt = passou.min(0.1);
        if self.fps() >= FPS_LISO {
            let previsto = self.vezes as f64 / self.ritmo.hz;
            if passou < previsto * 0.5 {
                // O monitor está desligado ou não marcou o ritmo: não acelera por isso.
                std::thread::sleep(Duration::from_secs_f64(previsto - passou));
            }
            let atrasou = passou >= previsto * 1.5;
            self.ritmo.anotar(atrasou);
            if !atrasou {
                // O tempo medido treme um pouco; o do monitor é exato.
                dt = previsto;
            }
        } else if passou + 0.002 < 1.0 / self.fps() {
            // Acordou antes da hora, por causa de uma mensagem.
            return;
        }
        self.ultimo_tique = Instant::now();
        let pausa = match self.descansando {
            _ if balao::aberto() => Pausa::Conversa,
            true => Pausa::Descanso,
            false => Pausa::Nenhuma,
        };
        if pausa != Pausa::Nenhuma {
            // Conversa e descanso não são hora de brincar.
            self.maos.parar(&mut self.pingo);
        }
        self.pingo.pausar(pausa);

        if self.pingo.na_janela() {
            self.seguir_janela(dt);
        }

        if voz::falando() || self.maos.falando() {
            self.pingo.falar(0.3);
        }

        // Se a próxima animação ainda está abrindo, espera na pose atual.
        if self.acervo.folha(self.pingo.cena().anim).is_some() {
            self.pingo.tique(dt);
        }
        self.comentar(pausa);
        // No modo hacker ele fica calado, e os avisos esperam o espetáculo acabar.
        if !menu::aberto() && !self.hacker {
            self.dar_aviso();
            let avisava = self.maos.avisando();
            if avisava || pausa == Pausa::Nenhuma {
                self.maos.tique(dt, &mut self.pingo);
            }
            if avisava && !self.maos.avisando() {
                self.viram_aviso();
            } else if avisava && self.pingo.sossegado() {
                // Depois de acenar, também espera parado até a pessoa ler.
                self.pingo.ficar_quieto(1.0);
            }
        }
        if self.ultima_conferencia.elapsed().as_secs_f64() >= CONFERENCIA {
            self.ultima_conferencia = Instant::now();
            self.conferir_tela();
        }
        self.mostrar();
    }

    /// Às vezes diz alguma coisa sobre o que começou a encenar. Se foi a pessoa que pediu, sempre.
    fn comentar(&mut self, pausa: Pausa) {
        let Some(ato) = self.pingo.novo_ato() else { return };
        let pediram = std::mem::take(&mut self.pediram);
        let calado = menu::aberto() || pausa != Pausa::Nenhuma || self.maos.ocupadas();
        let conversa = self.ajustes.brincar || self.pingo.qual_papel() == Papel::Programador;
        if calado || !(conversa || pediram) {
            return;
        }
        let falas = piadas::de_ato(ato);
        if !falas.is_empty() && (pediram || self.comentou.elapsed() >= ENTRE_COMENTARIOS) {
            self.comentou = Instant::now();
            self.maos.comentar(falas[piadas::sortear(falas, &mut self.acaso)]);
        }
    }

    /// O que ele faz da vida agora.
    fn vestir(&mut self) {
        self.pingo.papel(if self.hacker {
            Papel::Hacker
        } else if self.programando && self.ajustes.programador {
            Papel::Programador
        } else {
            Papel::Nenhum
        });
    }

    fn vestir_hacker(&mut self, ligar: bool) {
        self.hacker = ligar;
        voz::ligar(self.ajustes.falar && !ligar);
        if ligar {
            self.adiar_aviso();
            self.maos.parar(&mut self.pingo);
        }
        self.vestir();
    }

    /// O que estava no balão não precisa ser dito de novo.
    fn viram_aviso(&mut self) {
        match self.de_quem {
            DeQuem::Agenda => agenda::viram(),
            DeQuem::Saude => saude::viram(),
            DeQuem::Sites => sites::viram(),
            DeQuem::Epoca => epoca::viram(),
            DeQuem::BomDia => bomdia::viram(),
            DeQuem::Dev => dev::viram(),
        }
        // Se outro também queria falar, é a vez dele.
        self.tem_aviso = true;
    }

    /// Fala o que a agenda, os vigias, a festa ou o bom dia pediram, se estiver em condições.
    fn dar_aviso(&mut self) {
        // Um balão de cada vez: o do Pomodoro tem botões e pode estar esperando a pessoa.
        let ocupado = self.maos.avisando() || balao::aberto() || !self.pingo.sossegado();
        if !self.tem_aviso || ocupado || self.coberto() {
            return;
        }
        self.tem_aviso = false;
        // Com a tela bloqueada ninguém leria. Quem pediu pede de novo em um minuto.
        if maos::tela_bloqueada() {
            return;
        }
        let recado = None
            .or_else(|| Some((DeQuem::Agenda, agenda::recado()?)))
            .or_else(|| Some((DeQuem::Saude, (Fala::Socorro, saude::recado()?))))
            .or_else(|| Some((DeQuem::Dev, dev::recado()?)))
            .or_else(|| Some((DeQuem::Sites, sites::recado()?)))
            .or_else(|| Some((DeQuem::Epoca, epoca::recado()?)))
            .or_else(|| Some((DeQuem::BomDia, bomdia::recado()?)));
        let Some((de_quem, (fala, texto))) = recado else { return };
        self.de_quem = de_quem;
        let novidade = de_quem == DeQuem::Dev && fala != Fala::Segredo;
        let dura = if novidade { super::balao::NOVIDADE } else { super::balao::AVISO };
        self.maos.avisar(&texto, dura, &mut self.pingo);
        match de_quem {
            DeQuem::BomDia => self.pingo.atuar(Anim::Acenar, ACENO),
            DeQuem::Epoca => self.pingo.atuar(Anim::Festa, FESTA),
            DeQuem::Dev => dev::ato().is_some_and(|anim| self.pingo.atuar(anim, 0.0)),
            DeQuem::Agenda | DeQuem::Saude | DeQuem::Sites => false,
        };
        voz::falar(fala);
    }

    /// Tira o aviso da tela, para falar de novo assim que der.
    fn adiar_aviso(&mut self) {
        if self.maos.avisando() {
            // Que o build terminou só é novidade uma vez.
            if self.de_quem == DeQuem::Dev && self.maos.lido() {
                self.viram_aviso();
            }
            self.maos.tirar_aviso();
            self.tem_aviso = true;
        }
    }

    /// A tela de descanso está na frente de tudo, e um balão passaria sem ninguém ver.
    fn coberto(&self) -> bool {
        self.descansando && self.pomodoro.retrato().ajustes.jeito == Jeito::Obrigar
    }

    /// Percebe mudança de resolução, de escala, de monitor e da barra de tarefas.
    fn conferir_tela(&mut self) {
        self.ritmo.hz = hz_do_monitor();
        self.ritmo.conferir_bateria();
        self.pingo.mudaram_telas(listar_telas(self.fator()));
        let ocupados = tela_cheia::monitores();
        let ocupada = |t: &Mundo| {
            let meio = ((t.esquerda + t.direita) / 2.0, (t.topo + t.chao) / 2.0);
            ocupados.iter().any(|r| {
                (r.left as f64..r.right as f64).contains(&meio.0)
                    && (r.top as f64..r.bottom as f64).contains(&meio.1)
            })
        };
        let ocupadas = self.pingo.telas().iter().copied().filter(ocupada).collect();
        self.pingo.ocuparam(ocupadas);
        if self.pingo.atrapalha() != self.tela_cheia {
            self.tela_cheia = !self.tela_cheia;
            self.aparecer_ou_sumir();
        }
        if !self.tela_cheia {
            self.procurar_janela();
            self.ficar_no_topo();
        }
        if self.ajustes.programador && self.viu_editores.elapsed() >= VER_EDITORES {
            self.viu_editores = Instant::now();
            self.programando = self.editores.algum_aberto();
            self.vestir();
        }
    }

    /// Vê em que janela ele pode sentar, ou se a dele continua à vista.
    fn procurar_janela(&mut self) {
        if !self.pingo.na_janela() {
            let borda = if self.pingo.subindo() {
                // Já escolheu uma e está a caminho.
                self.poleiro.and_then(janelas::borda)
            } else {
                let cena = self.pingo.cena();
                let pes = self.pingo.no_ar().then_some((cena.x, cena.y));
                let escolhida = janelas::escolher(|b| self.pingo.cabe(b), pes);
                self.poleiro = escolhida.map(|e| e.0);
                escolhida.map(|e| e.1)
            };
            return self.pingo.viu_janela(borda, 0.0);
        }
        let cena = self.pingo.cena();
        if !self.pingo.pulando() && !self.poleiro.is_some_and(|id| janelas::a_vista(id, cena.x, cena.y + 4.0))
        {
            self.pingo.descer();
        }
    }

    /// Vai junto com a janela em que está.
    fn seguir_janela(&mut self, dt: f64) {
        let antes = self.pingo.cena();
        self.pingo.viu_janela(self.poleiro.and_then(janelas::borda), dt);
        let agora = self.pingo.cena();
        if (antes.x, antes.y) != (agora.x, agora.y) {
            self.levado = Some(Instant::now() + LEVADO);
        }
    }

    /// Desenha o quadro atual.
    fn mostrar(&mut self) {
        let escala = self.pingo.mundo().escala;
        let roupa = roupas::atual();
        if (escala, roupa) != (self.acervo.escala(), self.acervo.roupa()) {
            // Sem memória para a tela nova, continua com a antiga e tenta no próximo quadro.
            let Ok(tela) = tela_para(escala, roupa) else { return };
            self.tela = tela;
            self.acervo = Acervo::novo(escala, roupa, self.pingo.cena().anim);
        }

        let cena = self.pingo.cena();
        let Some(folha) = self.acervo.folha(cena.anim) else { return };
        if self.anim != Some(cena.anim) {
            if let Some(antes) = self.anim {
                let rapido = [antes, cena.anim].iter().any(|a| matches!(a, Anim::Girar | Anim::Tombo));
                self.anterior = Some(Anterior {
                    imagem: std::mem::take(&mut self.atual),
                    desde: Instant::now(),
                    duracao: if rapido { DISSOLVER_RAPIDO } else { DISSOLVER },
                });
            }
            self.anim = Some(cena.anim);
        }
        let canto = ponto(cena.x - folha.ancora.0 * escala, cena.y - folha.ancora.1 * escala);
        (self.atual.x, self.atual.y) = (canto.x, canto.y);
        (self.atual.largura, self.atual.altura) = (folha.largura as i32, folha.altura as i32);
        let segundos = self.inicio.elapsed().as_secs_f64();
        let cores =
            if self.hacker { sprites::cores_de_hacker(segundos) } else { sprites::cores_rgb(segundos) };
        folha.compor(cena.quadro, cores, &mut self.atual.pixels);

        self.anterior = self.anterior.take().filter(|a| a.fracao() < 1.0);
        let (posicao, tamanho) = match &self.anterior {
            Some(anterior) => {
                let quanto = ((anterior.fracao() * 256.0) as u32).min(256);
                self.tela.misturar(&anterior.imagem, &self.atual, quanto)
            }
            None => self.tela.copiar(&self.atual),
        };
        self.tela.mostrar(self.hwnd, posicao, tamanho);
        if balao::aberto() {
            self.levar_balao();
        }
    }

    /// Põe o balão ao lado do Pingo ou, com ele escondido, no canto do relógio.
    fn levar_balao(&self) {
        let cena = self.pingo.cena();
        let (lugar, m) = if self.escondido {
            // O principal é sempre o primeiro.
            let m = &self.pingo.telas()[0];
            (if tela_cheia::monitores().is_empty() { Lugar::Canto } else { Lugar::Nenhum }, m)
        } else if self.tela_cheia {
            (Lugar::Nenhum, self.pingo.mundo())
        } else {
            let m = self.pingo.mundo();
            (Lugar::Pingo { x: cena.x, y: cena.y, tamanho: m.escala }, m)
        };
        let (de, ate) = (ponto(m.esquerda, m.topo), ponto(m.direita, m.chao));
        balao::acompanhar(lugar, RECT { left: de.x, top: de.y, right: ate.x, bottom: ate.y });
    }

    /// O que os botões do balão fazem.
    fn ao_tocar(&self) -> AoTocar {
        let (pomodoro, pedir) = (self.pomodoro.clone(), self.pedir.clone());
        Rc::new(move |toque| match toque {
            Toque::Fechar => {}
            Toque::Pomodoro(acao) => pomodoro.pedir(acao),
            Toque::Pedir(pedido) => pedir(pedido),
        })
    }

    fn ler_recados(&mut self) {
        let recados = std::mem::take(&mut *RECADOS.lock().unwrap_or_else(PoisonError::into_inner));
        for recado in recados {
            match recado {
                Recado::Dizer(Some(aviso)) => {
                    self.adiar_aviso();
                    let escala = self.pingo.mundo().escala / self.fator();
                    let (escala, tema) = match self.hacker {
                        true => (escala * BALAO_DE_HACKER, Tema::Hacker),
                        false => (escala, Tema::Pingo),
                    };
                    let letras: usize = aviso.linhas.iter().map(|l| l.chars().count()).sum();
                    self.pingo.falar(super::balao::tempo_de_fala(letras));
                    balao::mostrar(aviso, self.ao_tocar(), escala, tema);
                    self.levar_balao();
                }
                Recado::Dizer(None) => {
                    self.pingo.calar();
                    balao::fechar();
                }
                Recado::Comemorar if self.escondido || self.tela_cheia => {}
                Recado::Comemorar => {
                    self.maos.parar(&mut self.pingo);
                    self.pingo.festejar();
                }
                Recado::Hacker(ligar) => self.vestir_hacker(ligar),
                Recado::Atuar(..) | Recado::Fumaca(_) if self.escondido || self.tela_cheia => {}
                Recado::Atuar(anim, segundos) => {
                    self.maos.parar(&mut self.pingo);
                    self.pediram = self.pingo.atuar(anim, segundos);
                }
                Recado::Fumaca(para) => {
                    self.maos.parar(&mut self.pingo);
                    let m = *self.pingo.mundo();
                    self.pingo.sumir_em_fumaca(para.map(|(x, y)| {
                        (m.esquerda + (m.direita - m.esquerda) * x, m.topo + (m.chao - m.topo) * y)
                    }));
                }
                Recado::Brincar(brincadeira) => self.maos.pedir(brincadeira),
                Recado::Crescer(crescer) => {
                    self.crescido = crescer;
                    self.conferir_tela();
                }
                Recado::Sumir(sumir) => self.sumir(sumir),
                Recado::Responder(texto) => {
                    balao::fechar();
                    self.adiar_aviso();
                    self.maos.dizer(&texto, &mut self.pingo);
                }
                Recado::DarLugar(dar) => {
                    self.deu_lugar = dar;
                    self.aparecer_ou_sumir();
                }
                Recado::AceitarComandos => self.escolheu(Escolha::Comandos(true)),
                Recado::Descansar(descansar) => {
                    self.descansando = descansar;
                    if self.coberto() {
                        self.adiar_aviso();
                    }
                }
            }
        }
    }

    /// Clicar na barra de tarefas a coloca na frente; isto traz o Pingo de volta.
    fn ficar_no_topo(&self) {
        if menu::aberto() {
            return;
        }
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    fn mouse_moveu(&mut self) {
        if let Some(inicio) = self.aperto {
            let agora = mouse();
            let distancia = f64::hypot((agora.x - inicio.x) as f64, (agora.y - inicio.y) as f64);
            let comecou = distancia > LIMIAR_ARRASTE * self.pingo.mundo().escala;
            // A posição nova aparece no próximo quadro, no ritmo do monitor.
            if self.pingo.arrastado() || comecou {
                self.pingo.arrastou(agora.x as f64, agora.y as f64);
            }
        } else if !self.mouse_dentro {
            self.mouse_dentro = true;
            let mut pedido = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: self.hwnd,
                dwHoverTime: 0,
            };
            // Pede ao Windows para avisar quando o mouse sair.
            unsafe {
                let _ = TrackMouseEvent(&mut pedido);
            }
            // Com o mouse em cima, um soco pode vir a qualquer momento.
            self.acervo.preparar(&Anim::SOCOS);
            if !menu::aberto() {
                self.pingo.mouse_entrou();
            }
        }
    }

    fn apertou(&mut self) {
        self.maos.parar(&mut self.pingo);
        let onde = mouse();
        self.aperto = Some(onde);
        self.pingo.apertou(onde.x as f64, onde.y as f64);
        // Continua recebendo o mouse mesmo que ele saia de cima do Pingo.
        unsafe { SetCapture(self.hwnd) };
    }

    fn soltou(&mut self) {
        if let Some(onde) = self.aperto
            && !self.pingo.arrastado()
        {
            self.levou_soco(onde);
        }
        self.perdeu_o_mouse();
        unsafe {
            let _ = ReleaseCapture();
        }
    }

    /// Um clique nele: mostra que doeu e, se havia um aviso no balão, dá o recado por lido.
    fn levou_soco(&mut self, onde: POINT) {
        let pegou = self.pingo.levou_soco(onde.x as f64, onde.y as f64);
        if self.maos.avisando() {
            self.maos.tirar_aviso();
            if self.de_quem == DeQuem::Saude {
                saude::resolver();
            }
            return self.viram_aviso();
        }
        let falas = pegou.map_or(&[][..], piadas::de_soco);
        if !falas.is_empty() && !self.hacker && !balao::aberto() && self.acaso.fracao() < CHANCE_DE_RECLAMAR {
            self.maos.comentar(falas[piadas::sortear(falas, &mut self.acaso)]);
        }
    }

    fn perdeu_o_mouse(&mut self) {
        self.aperto = None;
        if self.pingo.arrastado() {
            let onde = mouse();
            self.pingo.soltou(onde.x as f64, onde.y as f64);
            // A janela de baixo dele pode não ser a de meio segundo atrás.
            self.procurar_janela();
        }
    }

    /// O que o menu precisa mostrar.
    fn vista(&self) -> Vista {
        let Situacao { escutando, novidade, baixando } = (self.situacao)();
        Vista {
            ajustes: self.ajustes,
            escondido: self.escondido,
            inicio: self.com_windows,
            pomodoro: self.pomodoro.retrato().resumo(),
            escutando,
            novidade,
            resumo: baixando.unwrap_or_else(|| self.ritmo.resumo()),
        }
    }

    fn escolheu(&mut self, escolha: Escolha) {
        match escolha {
            Escolha::Modo(modo) => {
                self.ajustes.modo = modo;
                self.pingo.escolheu_modo(modo);
            }
            Escolha::Tamanho(tamanho) => {
                self.ajustes.tamanho = tamanho;
                self.conferir_tela();
            }
            Escolha::Brincar(brincar) => {
                self.ajustes.brincar = brincar;
                self.maos.ligar(brincar, &mut self.pingo);
            }
            Escolha::Falar(falar) => {
                self.ajustes.falar = falar;
                voz::ligar(falar && !self.hacker);
                // Para a pessoa ouvir o que acabou de ligar.
                voz::falar(Fala::Oi);
            }
            Escolha::Vigiar(vigiar) => {
                self.ajustes.vigiar = vigiar;
                saude::ligar(vigiar);
            }
            Escolha::Comandos(aceitar) => {
                self.ajustes.comandos = aceitar;
                comandos::ligar(aceitar);
            }
            Escolha::Programador(ligar) => {
                self.ajustes.programador = ligar;
                self.programando = ligar && self.editores.algum_aberto();
                self.vestir();
            }
            Escolha::Ausencia(ligar) => {
                self.ajustes.ausencia = ligar;
                ausencia::ligar(ligar);
            }
            Escolha::BomDia(ligar) => {
                self.ajustes.bom_dia = ligar;
                bomdia::ligar(ligar);
            }
            Escolha::Inicio(ligar) => {
                if let Err(erro) = inicio::ligar(ligar) {
                    eprintln!("não consegui mudar a abertura com o Windows: {erro}");
                }
                self.com_windows = inicio::ligado();
                return;
            }
            Escolha::Esconder(esconder) => return self.esconder(esconder),
            Escolha::Pomodoro(ligar) => {
                return self.pomodoro.pedir(if ligar { Acao::Ligar } else { Acao::Desligar });
            }
            Escolha::Escutar(ligar) => return (self.pedir)(Pedido::Escutar(ligar)),
            Escolha::Atualizar => return (self.pedir)(Pedido::Atualizar),
            Escolha::Comando(comando) => return (self.pedir)(Pedido::Comando(comando)),
            // O próprio menu cuida das páginas dele.
            Escolha::Pagina(_) => return,
            Escolha::Abrir(aba) => return (self.pedir)(Pedido::Abrir(aba)),
            Escolha::CriarNota => return (self.pedir)(Pedido::CriarNota),
            Escolha::Fechar => return (self.pedir)(Pedido::Fechar),
        }
        // Se não der para gravar, a escolha vale até fechar o programa.
        if let Err(erro) = self.ajustes.salvar(&self.arquivo_ajustes) {
            eprintln!("não consegui salvar os ajustes: {erro}");
        }
    }

    fn esconder(&mut self, esconder: bool) {
        self.escondido = esconder;
        self.aparecer_ou_sumir();
    }

    /// O truque de sumir. Na volta, é como se alguém o tivesse soltado lá do alto.
    fn sumir(&mut self, sumir: bool) {
        self.sumido = sumir;
        if !sumir {
            let (cena, m) = (self.pingo.cena(), *self.pingo.mundo());
            // Do outro lado da tela.
            let meio = (m.esquerda + m.direita) / 2.0;
            let x = meio + (meio - cena.x) * 0.6;
            let y = m.topo + (m.chao - m.topo) * ALTURA_DA_VOLTA;
            self.pingo.apertou(cena.x, cena.y);
            self.pingo.arrastou(x, y);
            self.pingo.soltou(x, y);
        }
        self.aparecer_ou_sumir();
    }

    fn aparecer_ou_sumir(&mut self) {
        A_VISTA.store(!self.escondido && !self.tela_cheia, Ordering::Relaxed);
        let sumir = self.escondido || self.tela_cheia || self.sumido || self.deu_lugar;
        if balao::aberto() {
            self.levar_balao();
        }
        if sumir {
            self.adiar_aviso();
            self.maos.parar(&mut self.pingo);
            self.perdeu_o_mouse();
            self.mouse_dentro = false;
        } else {
            self.ultimo_tique = Instant::now();
        }
        unsafe {
            let _ = ShowWindow(self.hwnd, if sumir { SW_HIDE } else { SW_SHOWNOACTIVATE });
        }
    }
}

/// Serve a todas as animações, com folga para duas delas se dissolvendo.
fn tela_para(escala: f64, roupa: Option<Roupa>) -> windows::core::Result<Tela> {
    let (largura, altura) = Anim::todas()
        .map(|a| sprites::tamanho(a, escala, roupa))
        .fold((0, 0), |m, t| (m.0.max(t.0), m.1.max(t.1)));
    Tela::nova(largura * 3 / 2, altura * 3 / 2)
}

fn ponto(x: f64, y: f64) -> POINT {
    POINT { x: x.round() as i32, y: y.round() as i32 }
}

fn mouse() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}

/// Quantas vezes por segundo o monitor atualiza a imagem.
fn hz_do_monitor() -> f64 {
    let mut info = DWM_TIMING_INFO { cbSize: size_of::<DWM_TIMING_INFO>() as u32, ..Default::default() };
    let lido = unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut info) };
    let (vezes, por) = (info.rateRefresh.uiNumerator, info.rateRefresh.uiDenominator);
    if lido.is_ok() && vezes > 0 && por > 0 { (vezes as f64 / por as f64).clamp(24.0, 1000.0) } else { 60.0 }
}

/// Os monitores ligados, com o principal primeiro. `tamanho` é a escolha do usuário,
/// multiplicada pela escala de cada monitor.
fn listar_telas(tamanho: f64) -> Vec<Mundo> {
    /// O Windows chama isto uma vez para cada monitor.
    unsafe extern "system" fn anotar(monitor: HMONITOR, _: HDC, _: *mut RECT, lista: LPARAM) -> BOOL {
        // SAFETY: `lista` é o vetor logo abaixo, que vive até `EnumDisplayMonitors` voltar.
        unsafe { &mut *(lista.0 as *mut Vec<HMONITOR>) }.push(monitor);
        true.into()
    }
    let mut monitores: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut monitores as isize));
    }
    let mut telas = Vec::with_capacity(monitores.len());
    for monitor in monitores {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dpi_x, mut dpi_y) = (96, 96);
        unsafe {
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                // Foi desligado neste instante.
                continue;
            }
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        }
        let mundo = medir_tela(info.rcWork, info.rcMonitor, dpi_x as f64 / 96.0 * tamanho);
        let principal = info.dwFlags & MONITORINFOF_PRIMARY != 0;
        telas.insert(if principal { 0 } else { telas.len() }, mundo);
    }
    telas
}

/// `util` é o monitor sem a barra de tarefas.
fn medir_tela(util: RECT, tudo: RECT, escala: f64) -> Mundo {
    let sentado = Anim::Sentado(Lado::Dir).ficha();
    let pernas = (sentado.altura - sentado.ancora.y) * escala;
    Mundo {
        esquerda: util.left as f64,
        direita: util.right as f64,
        topo: util.top as f64,
        chao: util.bottom as f64,
        fundo: tudo.bottom as f64,
        pode_sentar: (tudo.bottom - util.bottom) as f64 >= pernas,
        escala,
    }
}
