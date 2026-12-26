//! As mãos do Pingo fora da janela dele: o ponteiro do mouse, as outras janelas e o balão.
//!
//! O que fazer e quando é decidido em `brincadeiras`. Daqui nenhum programa é aberto,
//! fechado, clicado ou digitado, e nenhum título é lido.

use std::ffi::c_void;

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON, VK_XBUTTON1,
    VK_XBUTTON2,
};
use windows::Win32::UI::Shell::{
    QUNS_ACCEPTS_NOTIFICATIONS, QUNS_NOT_PRESENT, QUNS_QUIET_TIME, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSORINFO, EnumWindows, GUI_INMOVESIZE, GUITHREADINFO, GW_OWNER, GWL_EXSTYLE, GWL_STYLE,
    GetClassNameW, GetCursorInfo, GetCursorPos, GetGUIThreadInfo, GetWindow, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsHungAppWindow, IsIconic, IsWindow, IsWindowArranged, IsWindowVisible,
    IsZoomed, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SetCursorPos,
    SetWindowPos, WS_CAPTION, WS_DISABLED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_THICKFRAME,
};
use windows::core::BOOL;

use super::balao::{Area, Balao};
use super::brincadeiras::{Agora, Brincadeiras, Computador, Retangulo, Tipo, Vista};
use super::estado::Pingo;
use super::tela_cheia;
use super::{roupas, sprites};
use crate::ausencia::brinquedos::{self, Brinquedo, Placar};

/// O papel de parede e os ícones: não contam como janela.
const FUNDO: [&str; 2] = ["Progman", "WorkerW"];
/// Partes do Windows em que não se mexe.
const SISTEMA: [&str; 4] =
    ["Shell_TrayWnd", "Shell_SecondaryTrayWnd", "NotifyIconOverflowWindow", "Windows.UI.Core.CoreWindow"];

pub struct Maos {
    brincadeiras: Brincadeiras,
    windows: Windows,
}

impl Maos {
    pub fn novas(brincar: bool, semente: u64) -> Maos {
        Maos {
            brincadeiras: Brincadeiras::nova(brincar, semente),
            windows: Windows { balao: Balao::default() },
        }
    }

    pub fn ligar(&mut self, brincar: bool, pingo: &mut Pingo) {
        self.brincadeiras.ligar(brincar, pingo, &mut self.windows);
    }

    /// Larga tudo, devolve o que pegou e se cala, na hora.
    pub fn parar(&mut self, pingo: &mut Pingo) {
        self.brincadeiras.parar(pingo, &mut self.windows);
    }

    /// Diz um aviso e fica parado ao lado dele.
    pub fn avisar(&mut self, texto: &str, dura: f64, pingo: &mut Pingo) {
        self.parar(pingo);
        self.windows.balao.avisar(texto, dura);
        pingo.ficar_quieto(dura);
    }

    /// Alguém pediu esta brincadeira, ou uma qualquer. Começa assim que der.
    pub fn pedir(&mut self, tipo: Option<Tipo>) {
        self.brincadeiras.pedir(tipo);
    }

    /// Diz este texto uma vez e fica parado até acabar.
    pub fn dizer(&mut self, texto: &str, pingo: &mut Pingo) {
        self.parar(pingo);
        pingo.ficar_quieto(self.windows.balao.dizer(texto));
    }

    /// Diz este texto sem parar o que está fazendo.
    pub fn comentar(&mut self, texto: &str) {
        self.windows.balao.dizer(texto);
    }

    /// Já deu tempo de ler o que há no balão.
    pub fn lido(&self) -> bool {
        self.windows.balao.lido()
    }

    /// Ainda está dizendo o que há no balão.
    pub fn falando(&self) -> bool {
        self.windows.balao.falando()
    }

    /// Há alguma coisa no balão.
    pub fn ocupadas(&self) -> bool {
        self.windows.balao.aberto()
    }

    /// Há um aviso no balão.
    pub fn avisando(&self) -> bool {
        self.windows.balao.avisando()
    }

    pub fn tirar_aviso(&mut self) {
        self.windows.balao.calar();
    }

    pub fn tique(&mut self, dt: f64, pingo: &mut Pingo) {
        if !self.avisando() {
            self.brincadeiras.tique(dt, pingo, &mut self.windows);
        }
        let (cena, mundo) = (pingo.cena(), pingo.mundo());
        let cabeca = cena.y - sprites::topo(cena.anim, roupas::atual()) * mundo.escala;
        let area =
            Area { esquerda: mundo.esquerda, topo: mundo.topo, direita: mundo.direita, base: mundo.chao };
        self.windows.balao.seguir(cena.x, cabeca, area, dt);
    }

    /// O balão está aparecendo ou sumindo.
    pub fn animando(&self) -> bool {
        self.windows.balao.animando()
    }
}

struct Windows {
    balao: Balao,
}

impl Computador for Windows {
    fn mouse(&self) -> (i32, i32) {
        let mut p = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut p);
        }
        (p.x, p.y)
    }

    fn levar_mouse(&mut self, x: i32, y: i32) -> bool {
        unsafe { SetCursorPos(x, y).is_ok() }
    }

    fn ponteiro_visivel(&self) -> bool {
        let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
        unsafe { GetCursorInfo(&mut info).is_ok() && info.flags == CURSOR_SHOWING }
    }

    fn botao_apertado(&self) -> bool {
        // O bit mais alto (negativo) é "apertado agora".
        [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2]
            .iter()
            .any(|b| unsafe { GetAsyncKeyState(b.0 as i32) } < 0)
    }

    fn ocioso(&self) -> f64 {
        sem_uso()
    }

    fn ultimo_uso(&self) -> u32 {
        ultimo_uso()
    }

    fn ocupado(&self) -> bool {
        let livre = unsafe { SHQueryUserNotificationState() }
            .is_ok_and(|estado| [QUNS_ACCEPTS_NOTIFICATIONS, QUNS_QUIET_TIME].contains(&estado));
        !livre || !tela_cheia::monitores().is_empty()
    }

    fn janelas(&self) -> Vec<Vista> {
        listar()
    }

    fn janela(&self, id: isize, maximizada: bool) -> Agora {
        let hwnd = HWND(id as _);
        let mut r = RECT::default();
        unsafe {
            let linha = GetWindowThreadProcessId(hwnd, None);
            let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            let levando = GetGUIThreadInfo(linha, &mut info).is_ok() && info.flags.contains(GUI_INMOVESIZE);
            if !IsWindow(Some(hwnd)).as_bool()
                || !IsWindowVisible(hwnd).as_bool()
                || levando
                || GetWindowRect(hwnd, &mut r).is_err()
            {
                Agora::Fora
            } else if IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() != maximizada {
                Agora::Guardada
            } else if IsHungAppWindow(hwnd).as_bool() {
                Agora::Travada(retangulo(&r))
            } else {
                Agora::Livre(retangulo(&r))
            }
        }
    }

    fn levar_janela(&mut self, id: isize, x: i32, y: i32) {
        // ASYNC: só deixa o pedido na fila da outra janela, sem esperar por ela.
        let como = SWP_ASYNCWINDOWPOS | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE;
        unsafe {
            let _ = SetWindowPos(HWND(id as _), None, x, y, 0, 0, como);
        }
    }

    fn dizer(&mut self, texto: &str) -> f64 {
        self.balao.dizer(texto)
    }

    fn calar(&mut self) {
        // As brincadeiras não apagam um aviso.
        if !self.balao.avisando() {
            self.balao.calar();
        }
    }

    fn soltar_brinquedo(&mut self, brinquedo: Brinquedo, de: (f64, f64), chao: f64) -> bool {
        brinquedos::soltar(brinquedo, de, chao)
    }

    fn guardar_brinquedo(&mut self) {
        brinquedos::guardar();
    }

    fn brinquedo_na_tela(&self) -> bool {
        brinquedos::na_tela()
    }

    fn placar(&mut self) -> Option<Placar> {
        brinquedos::placar()
    }
}

/// As janelas que aparecem na tela, da frente para trás.
pub fn listar() -> Vec<Vista> {
    unsafe extern "system" fn anotar(hwnd: HWND, lista: LPARAM) -> BOOL {
        // SAFETY: `lista` é o vetor logo abaixo, vivo durante toda a chamada.
        unsafe { (*(lista.0 as *mut Vec<Vista>)).extend(olhar(hwnd)) };
        true.into()
    }
    let mut lista = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(anotar), LPARAM(&raw mut lista as isize));
    }
    lista
}

fn retangulo(r: &RECT) -> Retangulo {
    Retangulo { esquerda: r.left, topo: r.top, direita: r.right, base: r.bottom }
}

/// Descreve uma janela, se ela aparece na tela e não é do Pingo.
///
/// Nada aqui espera resposta da outra janela: tudo é perguntado ao próprio Windows.
unsafe fn olhar(hwnd: HWND) -> Option<Vista> {
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        let estilo = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let extra = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let moldura = estilo & WS_CAPTION.0 == WS_CAPTION.0 || estilo & WS_THICKFRAME.0 != 0;
        // Camadas invisíveis por cima de tudo, como as da placa de vídeo e os contadores de FPS.
        if extra & WS_EX_TRANSPARENT.0 != 0 || (extra & WS_EX_NOACTIVATE.0 != 0 && !moldura) {
            return None;
        }
        // Escondida em outra área de trabalho, ou um aplicativo suspenso.
        let mut oculta = 0u32;
        let lida = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut oculta).cast(), 4);
        if lida.is_ok() && oculta != 0 {
            return None;
        }
        let mut nome = [0u16; 64];
        let letras = GetClassNameW(hwnd, &mut nome) as usize;
        let classe = String::from_utf16_lossy(&nome[..letras]);
        let mut processo = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut processo));
        if FUNDO.contains(&classe.as_str()) || processo == std::process::id() {
            return None;
        }
        let mut inteira = RECT::default();
        GetWindowRect(hwnd, &mut inteira).ok()?;
        let mut visivel = inteira;
        // Se falhar, vale a janela inteira.
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut visivel).cast::<c_void>(),
            size_of::<RECT>() as u32,
        );
        if visivel.right <= visivel.left || visivel.bottom <= visivel.top {
            return None;
        }
        let especial = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let comum = moldura
            && estilo & WS_DISABLED.0 == 0
            && extra & especial.0 == 0
            && !SISTEMA.contains(&classe.as_str())
            && GetWindow(hwnd, GW_OWNER).is_err()
            // Encaixada em um lado da tela: movê-la desfaria o encaixe.
            && !IsWindowArranged(hwnd).as_bool()
            && !IsHungAppWindow(hwnd).as_bool()
            && !protegido(processo);
        let maximizada = IsZoomed(hwnd).as_bool();
        let assento =
            moldura && !maximizada && extra & WS_EX_TOOLWINDOW.0 == 0 && !SISTEMA.contains(&classe.as_str());
        Some(Vista {
            id: hwnd.0 as isize,
            inteira: retangulo(&inteira),
            visivel: retangulo(&visivel),
            comum,
            maximizada,
            assento,
        })
    }
}

/// Ninguém vê a tela agora.
pub fn tela_bloqueada() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|estado| estado == QUNS_NOT_PRESENT)
}

/// Segundos sem mouse nem teclado até valer como ausência.
const AUSENTE: f64 = 600.0;

/// A pessoa não está no computador: a tela está bloqueada ou nada é tocado há um bom tempo.
pub fn ausente() -> bool {
    // O teste com som gravado roda sem ninguém no computador.
    #[cfg(debug_assertions)]
    if std::env::var_os("PINGO_MICROFONE").is_some() {
        return false;
    }
    tela_bloqueada() || sem_uso() > AUSENTE
}

/// Segundos desde a última vez que o mouse ou o teclado foram usados.
pub fn sem_uso() -> f64 {
    unsafe { GetTickCount() }.wrapping_sub(ultimo_uso()) as f64 / 1000.0
}

/// A hora do último uso do mouse ou do teclado, no relógio do `GetTickCount`.
pub fn ultimo_uso() -> u32 {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe {
        // Sem resposta, conta como "usado agora", e ele não brinca.
        if GetLastInputInfo(&mut info).as_bool() { info.dwTime } else { GetTickCount() }
    }
}

/// O programa roda como administrador. Na dúvida, sim.
fn protegido(processo: u32) -> bool {
    let mut elevado = TOKEN_ELEVATION { TokenIsElevated: 1 };
    unsafe {
        let Ok(programa) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, processo) else {
            return true;
        };
        let mut credencial = HANDLE::default();
        if OpenProcessToken(programa, TOKEN_QUERY, &mut credencial).is_ok() {
            let mut lidos = 0;
            let tamanho = size_of::<TOKEN_ELEVATION>() as u32;
            let destino = Some((&raw mut elevado).cast());
            if GetTokenInformation(credencial, TokenElevation, destino, tamanho, &mut lidos).is_err() {
                elevado.TokenIsElevated = 1;
            }
            let _ = CloseHandle(credencial);
        }
        let _ = CloseHandle(programa);
    }
    elevado.TokenIsElevated != 0
}
