//! A janela transparente por cima de um monitor. Ela não recebe clique nem teclado, e nada do
//! que está atrás dela é lido: só há desenho por cima.

use std::cell::Cell;

use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR,
    MONITORINFO,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    HPOWERNOTIFY, POWERBROADCAST_SETTING, RegisterPowerSettingNotification,
    UnregisterPowerSettingNotification,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DestroyWindow, DispatchMessageW,
    MONITORINFOF_PRIMARY, MSG, PBT_POWERSETTINGCHANGE, PM_REMOVE, PeekMessageW, RegisterClassW, RemovePropW,
    SW_SHOWNOACTIVATE, SetPropW, ShowWindow, ULW_ALPHA, UPDATELAYEREDWINDOWINFO, UpdateLayeredWindowIndirect,
    WM_POWERBROADCAST, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{BOOL, GUID, PCWSTR, Result, w};

use super::cenas::{Cena, Elenco};
use super::papel::{Papel, Ret};
use crate::mascote::Tela;

/// O Windows avisa por aqui quando apaga o monitor.
const MONITOR_LIGADO: GUID = GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);
/// O nome das janelas da bagunça para o Windows.
pub const CLASSE: PCWSTR = w!("PingoBagunca");

thread_local! {
    static APAGADO: Cell<bool> = const { Cell::new(false) };
}

/// Os monitores estão desligados para economizar energia: não há quem veja.
pub fn monitor_apagado() -> bool {
    APAGADO.get()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    pub tudo: RECT,
    /// 1.0 em um monitor a 100%.
    pub escala: f64,
    pub principal: bool,
}

impl Monitor {
    pub fn pixels(&self) -> i64 {
        (self.tudo.right - self.tudo.left) as i64 * (self.tudo.bottom - self.tudo.top) as i64
    }
}

pub fn monitores() -> Vec<Monitor> {
    /// O Windows chama isto uma vez para cada monitor.
    unsafe extern "system" fn anotar(monitor: HMONITOR, _: HDC, _: *mut RECT, lista: LPARAM) -> BOOL {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dpi, mut dpi_y) = (96, 96);
        unsafe {
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
                // SAFETY: `lista` é o vetor logo abaixo, que vive até `EnumDisplayMonitors` voltar.
                (*(lista.0 as *mut Vec<Monitor>)).push(Monitor {
                    tudo: info.rcMonitor,
                    escala: dpi as f64 / 96.0,
                    principal: info.dwFlags & MONITORINFOF_PRIMARY != 0,
                });
            }
        }
        true.into()
    }
    let mut lista: Vec<Monitor> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut lista as isize));
    }
    lista.sort_by_key(|m| !m.principal);
    lista
}

pub struct Palco {
    /// `None` nas fotos dos testes.
    janela: Option<(HWND, Option<HPOWERNOTIFY>)>,
    canto: POINT,
    pub l: i32,
    pub a: i32,
    pub escala: f64,
    tela: Tela,
    /// O que fica desenhado de um quadro para o outro. O que se mexe vai só na `tela`.
    fundo: Vec<[u8; 4]>,
    /// Onde há algo que se mexe na `tela`.
    frente: Vec<Ret>,
    /// O que mudou desde a última vez em que a janela foi atualizada.
    sujos: Vec<Ret>,
    opaco: u8,
    mostrado: Option<u8>,
}

impl Palco {
    pub fn abrir(m: &Monitor) -> Result<Palco> {
        let mut palco = Palco::sem_janela(m)?;
        palco.janela = Some(unsafe { criar(palco.canto) }?);
        Ok(palco)
    }

    pub fn sem_janela(m: &Monitor) -> Result<Palco> {
        let (l, a) = (m.tudo.right - m.tudo.left, m.tudo.bottom - m.tudo.top);
        Ok(Palco {
            janela: None,
            canto: POINT { x: m.tudo.left, y: m.tudo.top },
            l,
            a,
            escala: m.escala,
            tela: Tela::nova(l as usize, a as usize)?,
            fundo: vec![[0; 4]; (l * a) as usize],
            frente: Vec::new(),
            sujos: Vec::new(),
            opaco: 255,
            mostrado: None,
        })
    }

    /// Transparência de tudo, de 0 a 1.
    pub fn opaco(&mut self, opaco: f64) {
        self.opaco = (opaco.clamp(0.0, 1.0) * 255.0) as u8;
    }

    /// Tira tudo da tela.
    pub fn limpar(&mut self) {
        self.fundo.fill([0; 4]);
        self.tela.pixels().fill(0);
        self.frente.clear();
        self.sujos.clear();
        self.sujos.push(Ret { x0: 0, y0: 0, x1: self.l, y1: self.a });
    }

    /// Desenha o próximo quadro da cena.
    pub fn desenhar(&mut self, cena: &mut dyn Cena, dt: f64, elenco: &mut Elenco) {
        let (l, a) = (self.l, self.a);
        // O que estava na frente sai, e volta o fundo.
        let mut mexer = std::mem::take(&mut self.frente);
        cena.avancar(dt, &mut Papel { pixels: &mut self.fundo, l, a, sujos: &mut mexer });
        let tela = self.tela.pixels().as_chunks_mut::<4>().0;
        for r in &mexer {
            for y in r.y0..r.y1 {
                let linha = (y * l + r.x0) as usize..(y * l + r.x1) as usize;
                tela[linha.clone()].copy_from_slice(&self.fundo[linha]);
            }
        }
        cena.frente(&mut Papel { pixels: tela, l, a, sujos: &mut self.frente }, elenco);
        self.sujos.append(&mut mexer);
        self.sujos.extend(&self.frente);
    }

    /// Mostra na tela o que mudou.
    pub fn mostrar(&mut self) {
        let tudo = Ret { x0: 0, y0: 0, x1: self.l, y1: self.a };
        let mudou = if self.mostrado == Some(self.opaco) {
            self.sujos.iter().copied().reduce(Ret::juntar)
        } else {
            Some(tudo)
        };
        self.sujos.clear();
        let (Some(r), Some((hwnd, _))) = (mudou, &self.janela) else { return };
        let mudou = RECT { left: r.x0, top: r.y0, right: r.x1, bottom: r.y1 };
        let mistura = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: self.opaco,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        let (tamanho, origem) = (SIZE { cx: self.l, cy: self.a }, POINT::default());
        let info = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            pptDst: &self.canto,
            psize: &tamanho,
            hdcSrc: self.tela.dc,
            pptSrc: &origem,
            crKey: COLORREF(0),
            pblend: &mistura,
            dwFlags: ULW_ALPHA,
            prcDirty: &mudou,
            ..Default::default()
        };
        // Se falhar, o próximo quadro manda tudo de novo.
        let deu = unsafe { UpdateLayeredWindowIndirect(*hwnd, &info) }.as_bool();
        self.mostrado = deu.then_some(self.opaco);
    }

    #[cfg(test)]
    pub fn pixels(&mut self) -> &[[u8; 4]] {
        self.tela.pixels().as_chunks::<4>().0
    }
}

impl Drop for Palco {
    fn drop(&mut self) {
        if let Some((hwnd, aviso)) = self.janela.take() {
            unsafe {
                if let Some(aviso) = aviso {
                    let _ = UnregisterPowerSettingNotification(aviso);
                }
                let _ = RemovePropW(hwnd, w!("NonRudeHWND"));
                let _ = DestroyWindow(hwnd);
            }
        }
    }
}

/// Entrega as mensagens que o Windows mandou para as janelas desta linha de execução.
pub fn ouvir_o_windows() {
    let mut msg = MSG::default();
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
    }
}

unsafe fn criar(canto: POINT) -> Result<(HWND, Option<HPOWERNOTIFY>)> {
    unsafe {
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            lpszClassName: CLASSE,
            ..Default::default()
        };
        // Da segunda vez em diante a classe já existe, e isso não é problema.
        RegisterClassW(&classe);
        // TRANSPARENT: o mouse passa direto. NOACTIVATE: não rouba o teclado de ninguém.
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            classe.lpszClassName,
            w!("Bagunça do Pingo"),
            WS_POPUP,
            canto.x,
            canto.y,
            0,
            0,
            None,
            None,
            Some(instancia),
            None,
        )?;
        // Sem isto o Windows acha que há um programa em tela cheia e segura as notificações.
        let _ = SetPropW(hwnd, w!("NonRudeHWND"), Some(HANDLE(1 as _)));
        APAGADO.set(false);
        let aviso =
            RegisterPowerSettingNotification(HANDLE(hwnd.0), &MONITOR_LIGADO, DEVICE_NOTIFY_WINDOW_HANDLE)
                .ok();
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        Ok((hwnd, aviso))
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_POWERBROADCAST && wparam.0 as u32 == PBT_POWERSETTINGCHANGE && lparam.0 != 0 {
        // SAFETY: neste aviso o Windows manda um `POWERBROADCAST_SETTING`.
        let mudou = unsafe { &*(lparam.0 as *const POWERBROADCAST_SETTING) };
        if mudou.PowerSetting == MONITOR_LIGADO {
            APAGADO.set(mudou.Data[0] == 0);
        }
        return LRESULT(1);
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
