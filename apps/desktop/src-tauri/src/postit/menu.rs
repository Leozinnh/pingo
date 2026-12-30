//! O menu do botão direito em um papel, com a cara do menu do Pingo.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DT_CENTER, DT_LEFT, DeleteObject, GetMonitorInfoW, HFONT, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint, SetBkMode, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN,
    VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetForegroundWindow, IDC_ARROW, LoadCursorW,
    PostMessageW, RegisterClassW, SW_SHOW, SetForegroundWindow, ShowWindow, WA_INACTIVE, WM_ACTIVATE, WM_APP,
    WM_KEYDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use windows::core::{Result, w};

use super::{Acao, Cor, Lugar};
use crate::mascote::{
    Area, CONTORNO, FUNDO_ALTO, FUNDO_BAIXO, Pincel, ROXO, TEXTO, TEXTO_FRACO, Tela, fonte,
};

pub(super) const SOMBRA: f64 = 14.0;
const LARGURA: f64 = 236.0;
const LINHA: f64 = 34.0;
const TITULO: f64 = 26.0;
const RAIO: f64 = 14.0;
const MSG_FECHAR: u32 = WM_APP + 1;
const WM_MOUSELEAVE: u32 = 0x02A3;

struct Item {
    area: Area,
    texto: &'static str,
    icone: &'static str,
    marcado: bool,
    acao: Acao,
}

struct Desenho {
    altura: f64,
    itens: Vec<Item>,
    titulos: [(f64, &'static str); 2],
    divisoria: f64,
}

fn montar(lugar: Lugar, cor: Cor) -> Desenho {
    let x = SOMBRA + 8.0;
    let l = LARGURA - 16.0;
    let mut y = SOMBRA + 8.0;
    let onde = y;
    y += TITULO;
    let mut itens = Vec::new();
    for (este, texto, icone) in [
        (Lugar::App, "Só no app", "\u{E70B}"),
        (Lugar::Area, "Área de trabalho", "\u{E977}"),
        (Lugar::Tela, "Fixa na tela", "\u{E718}"),
    ] {
        let area = Area { x, y, l, a: LINHA };
        itens.push(Item { area, texto, icone, marcado: este == lugar, acao: Acao::Lugar(este) });
        y += LINHA;
    }
    y += 4.0;
    let cores = y;
    y += TITULO;
    for (i, esta) in Cor::TODAS.into_iter().enumerate() {
        let lado = l / 6.0;
        let area = Area { x: x + i as f64 * lado, y, l: lado, a: LINHA };
        itens.push(Item { area, texto: "", icone: "", marcado: esta == cor, acao: Acao::Cor(esta) });
    }
    y += LINHA + 7.0;
    let divisoria = y;
    y += 7.0;
    let area = Area { x, y, l, a: LINHA };
    itens.push(Item { area, texto: "Abrir no Pingo", icone: "\u{E8A7}", marcado: false, acao: Acao::Painel });
    y += LINHA + 8.0;
    Desenho {
        altura: y + SOMBRA,
        itens,
        titulos: [(onde, "ONDE A NOTA FICA"), (cores, "COR DO PAPEL")],
        divisoria,
    }
}

struct Menu {
    hwnd: HWND,
    antes: HWND,
    id: String,
    desenho: Desenho,
    escala: f64,
    canto: POINT,
    tela: Tela,
    foco: Option<usize>,
    /// Texto, título e ícone.
    fontes: [HFONT; 3],
    /// O fundo fixo (sombra, títulos): desenhado uma vez, não a cada passada do mouse.
    fundo: Vec<u8>,
}

thread_local! {
    static MENU: RefCell<Option<Menu>> = const { RefCell::new(None) };
}

fn com<T>(usar: impl FnOnce(&mut Menu) -> T) -> Option<T> {
    MENU.with(|menu| menu.try_borrow_mut().ok()?.as_mut().map(usar))
}

pub fn abrir(id: String, lugar: Lugar, cor: Cor, onde: POINT) {
    fechar(false);
    let antes = unsafe { GetForegroundWindow() };
    let Ok(menu) = (unsafe { criar(id, antes, montar(lugar, cor), onde) }) else { return };
    let hwnd = menu.hwnd;
    MENU.set(Some(menu));
    com(Menu::mostrar);
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub fn fechar(devolver: bool) {
    // Sai do lugar antes de destruir: o Windows envia mensagens durante a destruição.
    let Some(menu) = MENU.with(|m| m.try_borrow_mut().ok()?.take()) else { return };
    unsafe {
        if devolver && GetForegroundWindow() == menu.hwnd {
            let _ = SetForegroundWindow(menu.antes);
        }
        let _ = DestroyWindow(menu.hwnd);
        for fonte in menu.fontes {
            let _ = DeleteObject(fonte.into());
        }
    }
}

/// A escala do monitor, o tamanho e o canto de uma janela ao lado do mouse, sempre inteira dentro da
/// tela. As medidas são a 100% e já contam a folga da sombra.
pub(super) fn ao_lado(onde: POINT, largura: f64, altura: f64) -> Result<(f64, SIZE, POINT)> {
    unsafe {
        let monitor = MonitorFromPoint(onde, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetMonitorInfoW(monitor, &mut info).ok()?;
        let (mut dpi, mut dpi_y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
        let escala = dpi as f64 / 96.0;
        let px = |v: f64| (v * escala).round() as i32;
        let tamanho = SIZE { cx: px(largura), cy: px(altura) };
        let util = info.rcWork;
        let encaixar = |mouse: i32, tamanho: i32, inicio: i32, fim: i32| {
            let canto = if mouse + tamanho <= fim { mouse } else { mouse - tamanho };
            canto.min(fim - tamanho).max(inicio)
        };
        let folga = px(SOMBRA);
        let canto = POINT {
            x: encaixar(onde.x, tamanho.cx - 2 * folga, util.left, util.right) - folga,
            y: encaixar(onde.y, tamanho.cy - 2 * folga, util.top, util.bottom) - folga,
        };
        Ok((escala, tamanho, canto))
    }
}

/// A sombra e o painel vazio, na cara do menu do Pingo.
pub(super) fn moldura(p: &mut Pincel, largura: f64, altura: f64) {
    let painel = Area { x: SOMBRA, y: SOMBRA, l: largura, a: altura };
    p.tela.pixels().fill(0);
    for i in 0..SOMBRA as i32 - 2 {
        let sobra = SOMBRA - 2.0 - i as f64;
        let camada = painel.encolher(-sobra, -sobra);
        let camada = Area { y: camada.y + 3.0, a: camada.a - 3.0, ..camada };
        p.caixa(camada, RAIO + sobra, [0; 3], [0; 3], 0.022);
    }
    p.caixa(painel, RAIO, CONTORNO, ROXO, 1.0);
    p.caixa(painel.encolher(1.0, 1.0), RAIO - 1.0, FUNDO_ALTO, FUNDO_BAIXO, 1.0);
}

unsafe fn criar(id: String, antes: HWND, desenho: Desenho, onde: POINT) -> Result<Menu> {
    unsafe {
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("PingoNotaMenu"),
            ..Default::default()
        };
        // Da segunda vez em diante a classe já existe, e isso não é problema.
        RegisterClassW(&classe);
        let (escala, tamanho, canto) = ao_lado(onde, LARGURA + 2.0 * SOMBRA, desenho.altura)?;
        let tela = Tela::nova(tamanho.cx as usize, tamanho.cy as usize)?;
        SetBkMode(tela.dc, TRANSPARENT);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            classe.lpszClassName,
            w!("Menu da nota"),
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
        let fontes = [
            fonte(14.0 * escala, 400, w!("Segoe UI")),
            fonte(11.0 * escala, 600, w!("Segoe UI")),
            fonte(15.0 * escala, 400, w!("Segoe MDL2 Assets")),
        ];
        Ok(Menu { hwnd, antes, id, desenho, escala, canto, tela, foco: None, fontes, fundo: Vec::new() })
    }
}

impl Menu {
    /// O fundo fixo da nota — sombra, painel, títulos e a divisória. Caro (a sombra é pixel a
    /// pixel), mas só roda uma vez; o mouse não passa por aqui.
    fn montar_fundo(&mut self) {
        let [_, titulo, _] = self.fontes;
        let mut p = Pincel { tela: &mut self.tela, escala: self.escala };
        moldura(&mut p, LARGURA, self.desenho.altura - 2.0 * SOMBRA);
        for (y, nome) in self.desenho.titulos {
            let area = Area { x: SOMBRA + 18.0, y, l: LARGURA - 36.0, a: TITULO };
            p.texto(nome, area, titulo, TEXTO_FRACO, DT_LEFT);
        }
        let linha = Area { x: SOMBRA + 16.0, y: self.desenho.divisoria, l: LARGURA - 32.0, a: 1.0 };
        p.caixa(linha, 0.0, CONTORNO, CONTORNO, 0.45);
        self.fundo.clear();
        self.fundo.extend_from_slice(self.tela.pixels());
    }

    fn mostrar(&mut self) {
        if self.fundo.is_empty() {
            self.montar_fundo();
        }
        self.tela.pixels().copy_from_slice(&self.fundo);
        let [texto, _, icones] = self.fontes;
        let mut p = Pincel { tela: &mut self.tela, escala: self.escala };
        for (i, item) in self.desenho.itens.iter().enumerate() {
            let focado = self.foco == Some(i);
            let fundo = item.area.encolher(1.0, 1.0);
            if focado {
                p.caixa(fundo, 9.0, [255; 3], [255; 3], 0.13);
            }
            if let Acao::Cor(cor) = item.acao {
                let (cx, cy) = (item.area.x + item.area.l / 2.0, item.area.y + item.area.a / 2.0);
                let circulo = |r: f64| Area { x: cx - r, y: cy - r, l: 2.0 * r, a: 2.0 * r };
                if item.marcado {
                    p.caixa(circulo(12.0), 12.0, TEXTO, TEXTO, 1.0);
                    p.caixa(circulo(10.5), 10.5, FUNDO_BAIXO, FUNDO_BAIXO, 1.0);
                }
                p.caixa(circulo(8.5), 8.5, cor.cores().papel, cor.cores().faixa, 1.0);
                continue;
            }
            let forte = item.marcado || focado;
            let icone = Area { x: item.area.x + 6.0, l: 28.0, ..item.area };
            p.texto(item.icone, icone, icones, if forte { TEXTO } else { TEXTO_FRACO }, DT_CENTER);
            let nome = Area { x: item.area.x + 42.0, l: item.area.l - 72.0, ..item.area };
            p.texto(item.texto, nome, texto, TEXTO, DT_LEFT);
            if item.marcado {
                let marca = Area { x: item.area.x + item.area.l - 30.0, l: 24.0, ..item.area };
                p.texto("\u{E73E}", marca, icones, TEXTO, DT_CENTER);
            }
        }
        let tamanho = SIZE { cx: self.tela.largura as i32, cy: self.tela.altura as i32 };
        self.tela.mostrar(self.hwnd, self.canto, tamanho);
    }

    fn em(&self, lparam: LPARAM) -> Option<usize> {
        let em = |v: i16| v as f64 / self.escala;
        let (x, y) = (em(lparam.0 as i16), em((lparam.0 >> 16) as i16));
        self.desenho.itens.iter().position(|i| i.area.contem(x, y))
    }

    fn focar(&mut self, foco: Option<usize>) {
        if self.foco != foco {
            self.foco = foco;
            self.mostrar();
        }
    }

    fn andar(&mut self, passo: isize) {
        let quantos = self.desenho.itens.len() as isize;
        let novo = match self.foco {
            Some(i) => (i as isize + passo).rem_euclid(quantos),
            None if passo > 0 => 0,
            None => quantos - 1,
        };
        self.focar(Some(novo as usize));
    }
}

fn escolher(item: Option<usize>) {
    let Some((id, acao)) = item.and_then(|i| com(|m| (m.id.clone(), m.desenho.itens[i].acao))) else {
        return;
    };
    fechar(acao != Acao::Painel);
    super::agir(&id, acao);
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            let mut aviso = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            unsafe {
                let _ = TrackMouseEvent(&mut aviso);
            }
            com(|m| m.focar(m.em(lparam)));
        }
        WM_MOUSELEAVE => {
            com(|m| m.focar(None));
        }
        WM_LBUTTONUP => escolher(com(|m| m.em(lparam)).flatten()),
        WM_KEYDOWN => match VIRTUAL_KEY(wparam.0 as u16) {
            VK_ESCAPE => fechar(true),
            VK_DOWN | VK_RIGHT | VK_TAB => {
                com(|m| m.andar(1));
            }
            VK_UP | VK_LEFT => {
                com(|m| m.andar(-1));
            }
            VK_RETURN | VK_SPACE => escolher(com(|m| m.foco).flatten()),
            _ => {}
        },
        WM_ACTIVATE if wparam.0 as u32 & 0xFFFF == WA_INACTIVE => unsafe {
            // Só depois que o Windows terminar de trocar de janela.
            let _ = PostMessageW(Some(hwnd), MSG_FECHAR, WPARAM(0), LPARAM(0));
        },
        MSG_FECHAR if com(|m| m.hwnd) == Some(hwnd) => fechar(false),
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

#[cfg(test)]
pub fn foto(arquivo: &std::path::Path) {
    let desenho = montar(Lugar::Tela, Cor::Rosa);
    let mut menu = unsafe { criar("n".into(), HWND::default(), desenho, POINT::default()) }.unwrap();
    menu.foco = Some(1);
    menu.mostrar();
    menu.tela.salvar(arquivo);
    unsafe {
        let _ = DestroyWindow(menu.hwnd);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mostra_o_lugar_e_a_cor_de_agora() {
        let desenho = montar(Lugar::Tela, Cor::Verde);
        let marcados: Vec<Acao> = desenho.itens.iter().filter(|i| i.marcado).map(|i| i.acao).collect();
        assert_eq!(marcados, [Acao::Lugar(Lugar::Tela), Acao::Cor(Cor::Verde)]);
        for (i, a) in desenho.itens.iter().enumerate() {
            assert!(
                a.area.x + a.area.l <= SOMBRA + LARGURA && a.area.y + a.area.a <= desenho.altura - SOMBRA
            );
            for b in &desenho.itens[i + 1..] {
                assert!(a.area.x + a.area.l <= b.area.x + 1e-6 || a.area.y + a.area.a <= b.area.y + 1e-6);
            }
        }
    }
}
