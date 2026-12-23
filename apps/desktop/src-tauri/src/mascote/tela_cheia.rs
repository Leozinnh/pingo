//! Percebe vídeo, jogo ou apresentação em tela cheia, para o Pingo não ficar na frente.

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GWL_STYLE, GetClassNameW, GetWindowLongW, GetWindowRect, IsIconic,
    IsWindowVisible, IsZoomed, WS_CAPTION, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    WS_THICKFRAME,
};
use windows::core::BOOL;

/// Janelas do próprio Windows que ocupam o monitor inteiro: a área de trabalho e a troca de janelas.
const DO_WINDOWS: [&str; 5] =
    ["Progman", "WorkerW", "XamlExplorerHostIslandWindow", "MultitaskingViewFrame", "ForegroundStaging"];

/// Os monitores em que há algo em tela cheia agora.
pub fn monitores() -> Vec<RECT> {
    // Da janela da frente para a de trás: em cada monitor, vale a primeira que o ocupa.
    let mut vistos: Vec<(HMONITOR, RECT, bool)> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(anotar), LPARAM(&raw mut vistos as isize));
    }
    vistos.into_iter().filter(|(_, _, cheia)| *cheia).map(|(_, tudo, _)| tudo).collect()
}

/// O Windows chama isto uma vez para cada janela aberta.
unsafe extern "system" fn anotar(janela: HWND, lista: LPARAM) -> BOOL {
    // SAFETY: `lista` é o vetor de `monitores`, que vive até `EnumWindows` voltar.
    let vistos = unsafe { &mut *(lista.0 as *mut Vec<(HMONITOR, RECT, bool)>) };
    if let Some((monitor, tudo, cheia)) = examinar(janela)
        && !vistos.iter().any(|v| v.0 == monitor)
    {
        vistos.push((monitor, tudo, cheia));
    }
    true.into()
}

/// O monitor que esta janela ocupa, e se é em tela cheia. Janelas menores não contam.
fn examinar(janela: HWND) -> Option<(HMONITOR, RECT, bool)> {
    unsafe {
        if !IsWindowVisible(janela).as_bool() || IsIconic(janela).as_bool() {
            return None;
        }
        let mut area = RECT::default();
        GetWindowRect(janela, &mut area).ok()?;
        let monitor = MonitorFromWindow(janela, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        let estilo = GetWindowLongW(janela, GWL_STYLE) as u32;
        let moldura = [WS_CAPTION.0, WS_THICKFRAME.0].iter().any(|m| estilo & m == *m);
        let maximizada = moldura && IsZoomed(janela).as_bool();
        let cheia = ocupa(area, info.rcWork, info.rcMonitor, maximizada)?;

        // Camadas invisíveis, como as de placas de vídeo e de gravadores de tela.
        let extra = GetWindowLongW(janela, GWL_EXSTYLE) as u32;
        if extra & (WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE).0 != 0 {
            return None;
        }
        // Aberta, mas em outra área de trabalho virtual ou suspensa.
        let mut encoberta = 0u32;
        let _ =
            DwmGetWindowAttribute(janela, DWMWA_CLOAKED, &raw mut encoberta as _, size_of::<u32>() as u32);
        let mut nome = [0u16; 64];
        let letras = GetClassNameW(janela, &mut nome) as usize;
        let nome = String::from_utf16_lossy(&nome[..letras]);
        (encoberta == 0 && !DO_WINDOWS.contains(&nome.as_str())).then_some((monitor, info.rcMonitor, cheia))
    }
}

/// `None` se a janela não ocupa o monitor; senão, se é tela cheia ou só maximizada.
/// `util` é o monitor sem a barra de tarefas.
fn ocupa(janela: RECT, util: RECT, tudo: RECT, maximizada: bool) -> Option<bool> {
    let cobre = |r: RECT| {
        janela.left <= r.left && janela.top <= r.top && janela.right >= r.right && janela.bottom >= r.bottom
    };
    // Sem barra de tarefas no monitor, a janela maximizada também o cobre todo.
    if cobre(tudo) && !maximizada {
        Some(true)
    } else if cobre(util) {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TUDO: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
    const UTIL: RECT = RECT { bottom: 1032, ..TUDO };

    #[test]
    fn separa_tela_cheia_de_maximizada() {
        let maximizada = RECT { left: -8, top: -8, right: 1928, bottom: 1040 };
        assert_eq!(ocupa(TUDO, UTIL, TUDO, false), Some(true));
        assert_eq!(ocupa(maximizada, UTIL, TUDO, true), Some(false));
        assert_eq!(ocupa(RECT { right: 1900, ..TUDO }, UTIL, TUDO, false), None);
        // Em um monitor sem barra de tarefas.
        assert_eq!(ocupa(RECT { bottom: 1088, ..maximizada }, TUDO, TUDO, true), Some(false));
        assert_eq!(ocupa(TUDO, TUDO, TUDO, false), Some(true));
    }
}
