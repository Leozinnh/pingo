//! A janela em que o Pingo senta. Só olha onde ela está: não mexe nela nem lê o que há dentro.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetClassNameW, GetForegroundWindow, GetWindowLongW, IsIconic, IsWindowVisible,
    IsZoomed, WS_CAPTION, WS_EX_TOOLWINDOW, WS_THICKFRAME,
};

use super::estado::Borda;
use super::maos::{self, SISTEMA};

/// A janela que a pessoa está usando, se for uma janela comum e solta na tela.
pub fn ativa() -> Option<isize> {
    unsafe {
        let hwnd = GetForegroundWindow();
        let estilo = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let extra = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let moldura = estilo & WS_CAPTION.0 == WS_CAPTION.0 || estilo & WS_THICKFRAME.0 != 0;
        if !moldura || extra & WS_EX_TOOLWINDOW.0 != 0 {
            return None;
        }
        let mut nome = [0u16; 64];
        let letras = GetClassNameW(hwnd, &mut nome) as usize;
        let nome = String::from_utf16_lossy(&nome[..letras]);
        let serve = !SISTEMA.contains(&nome.as_str()) && maos::olhar(hwnd).is_some();
        serve.then_some(hwnd.0 as isize)
    }
}

/// Onde está a borda de cima dela agora. `None` se fechou, foi minimizada ou maximizada.
///
/// É perguntado a cada quadro com ele em cima dela, por isso só faz perguntas baratas.
pub fn borda(id: isize) -> Option<Borda> {
    let hwnd = HWND(id as _);
    let mut r = RECT::default();
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() {
            return None;
        }
        // A parte que se vê, sem as bordas invisíveis.
        let tamanho = size_of::<RECT>() as u32;
        DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), tamanho).ok()?;
    }
    Some(Borda { esquerda: r.left as f64, direita: r.right as f64, topo: r.top as f64 })
}

/// Este ponto dela está à vista, sem outra janela na frente.
pub fn a_vista(id: isize, x: f64, y: f64) -> bool {
    let da_frente = maos::listar().into_iter().find(|v| v.id == id || v.visivel.contem(x, y));
    da_frente.is_some_and(|v| v.id == id)
}
