//! A janela transparente do Pingo, feita direto com o Windows.
//!
//! O Windows chama `ao_receber` a cada acontecimento do mouse e do menu, e `viver` avança
//! o Pingo no ritmo do monitor. Nos pontos totalmente transparentes o clique passa para
//! o que estiver atrás.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetMonitorInfoW, HBITMAP, HDC, HGDIOBJ,
    HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
    SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
    SetThreadDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetCursorPos, HWND_TOPMOST, IDC_HAND, KillTimer,
    LoadCursorW, MA_NOACTIVATE, MSG, MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, PM_REMOVE,
    PeekMessageW, PostMessageW, QS_ALLINPUT, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SetTimer, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WM_APP,
    WM_CAPTURECHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_QUIT, WM_RBUTTONUP,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    WaitMessage,
};
use windows::core::w;

use super::ajustes::Ajustes;
use super::estado::{Mundo, Pingo};
use super::fichas::{Anim, Lado};
use super::menu::{self, Escolha};
use super::sprites::{self, Acervo};

/// Relógio usado só enquanto o menu está aberto.
const RELOGIO: usize = 1;
/// Pedido da bandeja para abrir o menu.
const MSG_MENU: u32 = WM_APP + 1;
/// O mouse precisa andar isto, com o botão apertado, para ser arraste e não clique.
const LIMIAR_ARRASTE: f64 = 5.0;
/// Segundos entre as conferências da tela e da posição acima das outras janelas.
const CONFERENCIA: f64 = 1.0;
/// Segundos em que a imagem de uma ação se dissolve na da seguinte.
const DISSOLVER: f64 = 0.12;
/// O mesmo ao começar e terminar um giro, e na batida da queda. Mais que isto encobriria
/// o movimento.
const DISSOLVER_RAPIDO: f64 = 0.05;
/// A partir destes quadros por segundo, vale esperar o monitor em vez do relógio comum.
const FPS_LISO: f64 = 30.0;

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
pub fn iniciar(arquivo_ajustes: PathBuf, fechar: impl Fn() + Send + 'static) -> Result<Controle, String> {
    let (avisar, esperar) = mpsc::channel();
    std::thread::Builder::new()
        .name("mascote".into())
        .spawn(move || {
            let criada = unsafe { criar(arquivo_ajustes, Box::new(fechar)) }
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

unsafe fn criar(arquivo_ajustes: PathBuf, fechar: Box<dyn Fn()>) -> windows::core::Result<HWND> {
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
        JANELA.set(Some(Janela::nova(hwnd, arquivo_ajustes, fechar)?));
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
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let tratada = match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER => com_janela(|j| j.tique()),
        WM_MOUSEMOVE => com_janela(|j| j.mouse_moveu()),
        WM_MOUSELEAVE => com_janela(|j| j.mouse_dentro = false),
        WM_LBUTTONDOWN => com_janela(|j| j.apertou()),
        WM_LBUTTONUP => com_janela(|j| j.soltou()),
        WM_CAPTURECHANGED => com_janela(|j| j.perdeu_o_mouse()),
        WM_RBUTTONUP | MSG_MENU => {
            abrir_menu(hwnd);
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
    // Um segundo clique na bandeja com o menu aberto não abre outro.
    let Some(Some((ajustes, escondido))) = com_janela(|j| j.preparar_menu()) else { return };
    // `viver` fica parado enquanto o menu está aberto; este relógio mantém o Pingo vivo.
    unsafe { SetTimer(Some(hwnd), RELOGIO, 15, None) };
    let escolha = menu::abrir(hwnd, mouse(), ajustes, escondido);
    unsafe {
        let _ = KillTimer(Some(hwnd), RELOGIO);
    }
    com_janela(|j| {
        j.menu_aberto = false;
        if let Some(escolha) = escolha {
            j.escolheu(escolha);
        }
    });
}

/// Uma imagem em um lugar da tela, em BGRA já multiplicado pela transparência.
#[derive(Default)]
struct Imagem {
    pixels: Vec<u8>,
    x: i32,
    y: i32,
    largura: i32,
    altura: i32,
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
    ajustes: Ajustes,
    arquivo_ajustes: PathBuf,
    fechar: Box<dyn Fn()>,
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
    /// Atualizações do monitor por segundo.
    hz: f64,
    escondido: bool,
    menu_aberto: bool,
    mouse_dentro: bool,
    /// Onde o botão do mouse foi apertado, enquanto continuar apertado.
    aperto: Option<POINT>,
}

impl Janela {
    fn nova(hwnd: HWND, arquivo_ajustes: PathBuf, fechar: Box<dyn Fn()>) -> windows::core::Result<Janela> {
        let ajustes = Ajustes::ler(&arquivo_ajustes);
        let principal = unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) };
        let mundo = descrever(principal, ajustes.tamanho.fator());
        let semente = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        let agora = Instant::now();
        Ok(Janela {
            hwnd,
            pingo: Pingo::novo(mundo, ajustes.modo, semente),
            ajustes,
            arquivo_ajustes,
            fechar,
            acervo: Acervo::novo(mundo.escala),
            tela: Tela::nova(mundo.escala)?,
            atual: Imagem::default(),
            anim: None,
            anterior: None,
            inicio: agora,
            ultimo_tique: agora,
            ultima_conferencia: agora,
            hz: hz_do_monitor(),
            escondido: false,
            menu_aberto: false,
            mouse_dentro: false,
            aperto: None,
        })
    }

    fn mundo_em(&self, p: POINT) -> Mundo {
        let monitor = unsafe { MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) };
        descrever(monitor, self.ajustes.tamanho.fator())
    }

    /// Quadros por segundo de que ele precisa agora.
    fn fps(&self) -> f64 {
        let fps = self.pingo.fps();
        if self.anterior.is_some() { fps.max(60.0) } else { fps }
    }

    /// De quantas em quantas atualizações do monitor ele é redesenhado.
    fn atualizacoes_por_quadro(&self) -> f64 {
        (self.hz / self.fps()).round().max(1.0)
    }

    fn proxima_espera(&self) -> Espera {
        if self.escondido {
            Espera::Mensagem
        } else if self.fps() >= FPS_LISO {
            Espera::Monitor(self.atualizacoes_por_quadro() as u32)
        } else {
            let intervalo = Duration::from_secs_f64(1.0 / self.fps());
            Espera::Tempo(intervalo.saturating_sub(self.ultimo_tique.elapsed()))
        }
    }

    fn tique(&mut self) {
        if self.escondido {
            return;
        }
        let passou = self.ultimo_tique.elapsed().as_secs_f64();
        let mut dt = passou.min(0.1);
        if self.fps() >= FPS_LISO {
            let previsto = self.atualizacoes_por_quadro() / self.hz;
            if passou < previsto * 0.5 {
                // O monitor está desligado ou não marcou o ritmo: não acelera por isso.
                std::thread::sleep(Duration::from_secs_f64(previsto - passou));
            }
            if passou < previsto * 1.5 {
                // O tempo medido treme um pouco; o do monitor é exato.
                dt = previsto;
            }
        } else if passou + 0.002 < 1.0 / self.fps() {
            // Acordou antes da hora, por causa de uma mensagem.
            return;
        }
        self.ultimo_tique = Instant::now();

        // Se a próxima animação ainda está abrindo, espera na pose atual.
        if self.acervo.folha(self.pingo.cena().anim).is_some() {
            self.pingo.tique(dt);
        }
        if self.ultima_conferencia.elapsed().as_secs_f64() >= CONFERENCIA {
            self.ultima_conferencia = Instant::now();
            self.conferir_tela();
        }
        self.mostrar();
    }

    /// Percebe mudança de resolução, de escala, de monitor e da barra de tarefas.
    fn conferir_tela(&mut self) {
        self.hz = hz_do_monitor();
        if !self.pingo.arrastado() {
            let cena = self.pingo.cena();
            // Um pouco acima dos pés, para não cair no monitor de baixo.
            self.pingo.mudou_mundo(self.mundo_em(ponto(cena.x, cena.y - 10.0)));
        }
        self.ficar_no_topo();
    }

    /// Desenha o quadro atual.
    fn mostrar(&mut self) {
        let escala = self.pingo.mundo().escala;
        if escala != self.acervo.escala() {
            // Sem memória para a tela nova, continua com a antiga e tenta no próximo quadro.
            let Ok(tela) = Tela::nova(escala) else { return };
            self.tela = tela;
            self.acervo = Acervo::novo(escala);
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
        let ancora = &cena.anim.ficha().ancora;
        let canto = ponto(cena.x - ancora.x * escala, cena.y - ancora.y * escala);
        (self.atual.x, self.atual.y) = (canto.x, canto.y);
        (self.atual.largura, self.atual.altura) = (folha.largura as i32, folha.altura as i32);
        let cores = sprites::cores_rgb(self.inicio.elapsed().as_secs_f64());
        folha.compor(cena.quadro, cores, &mut self.atual.pixels);

        self.anterior = self.anterior.take().filter(|a| a.fracao() < 1.0);
        let (posicao, tamanho) = match &self.anterior {
            Some(anterior) => {
                let quanto = ((anterior.fracao() * 256.0) as u32).min(256);
                self.tela.misturar(&anterior.imagem, &self.atual, quanto)
            }
            None => self.tela.copiar(&self.atual),
        };
        let mistura = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        // Pode falhar com a tela bloqueada; o próximo quadro tenta de novo.
        unsafe {
            let _ = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&posicao),
                Some(&tamanho),
                Some(self.tela.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mistura),
                ULW_ALPHA,
            );
        }
    }

    /// Clicar na barra de tarefas a coloca na frente; isto traz o Pingo de volta.
    fn ficar_no_topo(&self) {
        if self.menu_aberto {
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
            if !self.menu_aberto {
                self.pingo.mouse_entrou();
            }
        }
    }

    fn apertou(&mut self) {
        let onde = mouse();
        self.aperto = Some(onde);
        self.pingo.apertou(onde.x as f64, onde.y as f64);
        // Continua recebendo o mouse mesmo que ele saia de cima do Pingo.
        unsafe { SetCapture(self.hwnd) };
    }

    fn soltou(&mut self) {
        if self.aperto.is_some() && !self.pingo.arrastado() {
            self.pingo.clicou();
        }
        self.perdeu_o_mouse();
        unsafe {
            let _ = ReleaseCapture();
        }
    }

    fn perdeu_o_mouse(&mut self) {
        self.aperto = None;
        if self.pingo.arrastado() {
            self.pingo.soltou(self.mundo_em(mouse()));
        }
    }

    fn preparar_menu(&mut self) -> Option<(Ajustes, bool)> {
        if self.menu_aberto {
            return None;
        }
        self.menu_aberto = true;
        self.pingo.esperou();
        Some((self.ajustes, self.escondido))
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
            Escolha::Esconder(esconder) => return self.esconder(esconder),
            Escolha::Fechar => return (self.fechar)(),
        }
        // Se não der para gravar, a escolha vale até fechar o programa.
        if let Err(erro) = self.ajustes.salvar(&self.arquivo_ajustes) {
            eprintln!("não consegui salvar os ajustes: {erro}");
        }
    }

    fn esconder(&mut self, esconder: bool) {
        self.escondido = esconder;
        if esconder {
            self.perdeu_o_mouse();
            self.mouse_dentro = false;
        } else {
            self.ultimo_tique = Instant::now();
        }
        unsafe {
            let _ = ShowWindow(self.hwnd, if esconder { SW_HIDE } else { SW_SHOWNOACTIVATE });
        }
    }
}

/// Memória de imagem que o Windows lê para compor a janela.
struct Tela {
    dc: HDC,
    imagem: HBITMAP,
    original: HGDIOBJ,
    bits: *mut u8,
    largura: usize,
    altura: usize,
}

impl Tela {
    /// Serve a todas as animações, com folga para duas delas se dissolvendo.
    fn nova(escala: f64) -> windows::core::Result<Tela> {
        let (largura, altura) = Anim::TODAS
            .iter()
            .map(|a| sprites::tamanho(*a, escala))
            .fold((0, 0), |m, t| (m.0.max(t.0), m.1.max(t.1)));
        let (largura, altura) = (largura * 3 / 2, altura * 3 / 2);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: largura as i32,
                // Negativo: a primeira linha é a de cima.
                biHeight: -(altura as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let mut bits = std::ptr::null_mut();
            let imagem = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let dc = CreateCompatibleDC(None);
            let original = SelectObject(dc, imagem.into());
            Ok(Tela { dc, imagem, original, bits: bits.cast(), largura, altura })
        }
    }

    fn copiar(&mut self, imagem: &Imagem) -> (POINT, SIZE) {
        let linha = imagem.largura as usize * 4;
        let passo = self.largura * 4;
        for (de, para) in imagem.pixels.chunks_exact(linha).zip(self.pixels().chunks_exact_mut(passo)) {
            para[..linha].copy_from_slice(de);
        }
        (POINT { x: imagem.x, y: imagem.y }, SIZE { cx: imagem.largura, cy: imagem.altura })
    }

    /// Mistura duas imagens, cada uma no seu lugar. `quanto` vai de 0 (só `a`) a 256 (só `b`).
    fn misturar(&mut self, a: &Imagem, b: &Imagem, quanto: u32) -> (POINT, SIZE) {
        let (x, y) = (a.x.min(b.x), a.y.min(b.y));
        let cx = (a.x + a.largura).max(b.x + b.largura) - x;
        let cy = (a.y + a.altura).max(b.y + b.altura) - y;
        if cx as usize > self.largura || cy as usize > self.altura {
            // Longe demais uma da outra, como ao pegá-lo com o mouse de repente.
            return self.copiar(b);
        }
        let passo = self.largura * 4;
        let pixels = self.pixels();
        for linha in pixels.chunks_exact_mut(passo).take(cy as usize) {
            linha[..cx as usize * 4].fill(0);
        }
        for (imagem, peso) in [(a, 256 - quanto), (b, quanto)] {
            let linha = imagem.largura as usize * 4;
            let inicio = (imagem.y - y) as usize * passo + (imagem.x - x) as usize * 4;
            for (de, para) in imagem.pixels.chunks_exact(linha).zip(pixels[inicio..].chunks_mut(passo)) {
                for (de, para) in de.iter().zip(para) {
                    *para += (*de as u32 * peso / 256) as u8;
                }
            }
        }
        (POINT { x, y }, SIZE { cx, cy })
    }

    fn pixels(&mut self) -> &mut [u8] {
        // SAFETY: `bits` aponta para `largura * altura` pixels de 4 bytes que vivem até `drop`.
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.largura * self.altura * 4) }
    }
}

impl Drop for Tela {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.original);
            let _ = DeleteObject(self.imagem.into());
            let _ = DeleteDC(self.dc);
        }
    }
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

/// `tamanho` é a escolha do usuário, multiplicada pela escala do monitor.
fn descrever(monitor: HMONITOR, tamanho: f64) -> Mundo {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi_x, mut dpi_y) = (96, 96);
    unsafe {
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            // Acontece por um instante quando um monitor é desligado; a próxima conferência corrige.
            info.rcWork = RECT { left: 0, top: 0, right: 1280, bottom: 720 };
            info.rcMonitor = info.rcWork;
        }
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
    }
    let escala = dpi_x as f64 / 96.0 * tamanho;
    let sentado = Anim::Sentado(Lado::Dir).ficha();
    let pernas = (sentado.altura - sentado.ancora.y) * escala;
    let (util, tudo) = (info.rcWork, info.rcMonitor);
    Mundo {
        esquerda: util.left as f64,
        direita: util.right as f64,
        topo: util.top as f64,
        chao: util.bottom as f64,
        pode_sentar: (tudo.bottom - util.bottom) as f64 >= pernas,
        escala,
    }
}
