//! O atalho "Criar nota" do menu do Pingo: pergunta a mensagem e se ela vai para a área de trabalho.
//!
//! São duas janelas. O painel é desenhado aqui, com a cara do menu. O campo é um controle de edição
//! do Windows, que não aparece dentro de uma janela transparente: por isso ele mora em outra,
//! presa por cima do painel. O teclado fica sempre no campo; a chave e o botão só ganham destaque.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DC_BRUSH, DT_CENTER, DT_LEFT, DT_NOPREFIX, DeleteObject, DrawTextW, GetDC, GetStockObject, HBRUSH, HDC,
    HFONT, InvalidateRect, ReleaseDC, RestoreDC, SaveDC, SelectObject, SetBkColor, SetBkMode,
    SetDCBrushColor, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{EM_LINESCROLL, EM_SETLIMITTEXT, EM_SETSEL};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY, VK_BACK, VK_CONTROL,
    VK_ESCAPE, VK_MENU, VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EN_CHANGE, ES_AUTOVSCROLL,
    ES_MULTILINE, GetCursorPos, GetForegroundWindow, GetMessageW, HideCaret, IDC_ARROW, IsWindow,
    LoadCursorW, MA_NOACTIVATE, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SW_SHOWNOACTIVATE,
    SetForegroundWindow, ShowCaret, ShowWindow, TranslateMessage, WA_INACTIVE, WINDOW_STYLE, WM_ACTIVATE,
    WM_APP, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WNDCLASSW,
    WNDPROC, WS_CHILD, WS_CLIPCHILDREN, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use windows::core::{PCWSTR, Result, w};

use super::editor::{apagar_palavra, do_windows, ler, pedir, vestir};
use super::menu::{SOMBRA, ao_lado, moldura};
use super::{Cor, papel};
use crate::mascote::{Area, Pincel, TEXTO, TEXTO_FRACO, Tela, fonte};

const LARGURA: f64 = 300.0;
const ALTURA: f64 = 240.0;
const PAPEL: Cor = Cor::Amarelo;
const ERRO: [u8; 3] = [255, 150, 165];
/// Quantas letras cabem em cada linha do recado de erro.
const LETRAS: usize = 30;
const MSG_FECHAR: u32 = WM_APP + 1;
const MSG_FRENTE: u32 = WM_APP + 2;
const WM_MOUSELEAVE: u32 = 0x02A3;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Parte {
    Desktop,
    Criar,
    Fechar,
}

const fn no_painel(x: f64, y: f64, l: f64, a: f64) -> Area {
    Area { x: SOMBRA + x, y: SOMBRA + y, l, a }
}

const TITULO: Area = no_painel(16.0, 10.0, 220.0, 26.0);
const CAMPO: Area = no_painel(16.0, 42.0, 268.0, 100.0);
const DICA: Area = no_painel(18.0, 194.0, 174.0, 32.0);
const PARTES: [(Parte, Area); 3] = [
    (Parte::Desktop, no_painel(8.0, 150.0, 284.0, 36.0)),
    (Parte::Criar, no_painel(200.0, 194.0, 84.0, 32.0)),
    (Parte::Fechar, no_painel(264.0, 10.0, 26.0, 26.0)),
];

type Gravar = Rc<dyn Fn(&str, bool) -> std::result::Result<(), String>>;

struct Popup {
    painel: HWND,
    /// A janela do campo, que recebe o teclado, e o campo.
    janela: HWND,
    edit: HWND,
    /// Onde a pessoa estava, para devolver o teclado.
    antes: HWND,
    gravar: Gravar,
    desktop: bool,
    vazio: bool,
    erro: Option<String>,
    mouse: Option<Parte>,
    apertada: Option<Parte>,
    /// O que o Tab destacou. `None` é o campo.
    tecla: Option<Parte>,
    escala: f64,
    canto: POINT,
    tela: Tela,
    /// Texto, título, ícone e dica.
    fontes: [HFONT; 4],
    letra: papel::Fontes,
    /// O que não muda: desenhado uma vez só.
    fundo: Vec<u8>,
}

impl Drop for Popup {
    fn drop(&mut self) {
        for fonte in self.fontes {
            unsafe {
                let _ = DeleteObject(fonte.into());
            }
        }
    }
}

thread_local! {
    static POPUP: RefCell<Option<Popup>> = const { RefCell::new(None) };
}

/// A janela do campo do popup aberto; zero enquanto ele está abrindo.
static ABERTO: Mutex<Option<isize>> = Mutex::new(None);

fn aberto() -> MutexGuard<'static, Option<isize>> {
    ABERTO.lock().unwrap_or_else(PoisonError::into_inner)
}

fn com<T>(usar: impl FnOnce(&mut Popup) -> T) -> Option<T> {
    POPUP.with(|p| p.try_borrow_mut().ok()?.as_mut().map(usar))
}

/// Abre o popup ao lado do mouse. Se ele já está aberto, vem para a frente com o que foi escrito.
pub fn abrir(gravar: impl Fn(&str, bool) -> std::result::Result<(), String> + Send + 'static) {
    let mut aberto = aberto();
    match *aberto {
        Some(0) => {}
        Some(janela) => unsafe {
            let _ = PostMessageW(Some(HWND(janela as _)), MSG_FRENTE, WPARAM(0), LPARAM(0));
        },
        None => {
            // Uma linha de execução só dele, que acaba quando ele fecha.
            let nova = std::thread::Builder::new()
                .name("criar nota".into())
                .stack_size(512 * 1024)
                .spawn(move || viver(Rc::new(gravar)));
            *aberto = nova.is_ok().then_some(0);
        }
    }
}

fn viver(gravar: Gravar) {
    let mut onde = POINT::default();
    let popup = unsafe {
        let _ = GetCursorPos(&mut onde);
        criar(gravar, onde)
    };
    let Ok(popup) = popup else {
        *aberto() = None;
        return;
    };
    let (painel, janela) = (popup.painel, popup.janela);
    POPUP.set(Some(popup));
    com(Popup::mostrar);
    *aberto() = Some(janela.0 as isize);
    unsafe {
        let _ = ShowWindow(painel, SW_SHOWNOACTIVATE);
        let _ = ShowWindow(janela, SW_SHOWNOACTIVATE);
        let _ = SetForegroundWindow(janela);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn fechar(devolver: bool) {
    // Sai do lugar antes de destruir: o Windows envia mensagens durante a destruição.
    let Some(popup) = POPUP.with(|p| p.try_borrow_mut().ok()?.take()) else { return };
    *aberto() = None;
    unsafe {
        if devolver && GetForegroundWindow() == popup.janela && IsWindow(Some(popup.antes)).as_bool() {
            let _ = SetForegroundWindow(popup.antes);
        }
        // A janela do campo é presa ao painel e vai junto.
        let _ = DestroyWindow(popup.painel);
    }
}

/// As duas janelas, ainda escondidas.
unsafe fn criar(gravar: Gravar, onde: POINT) -> Result<Popup> {
    unsafe {
        let antes = GetForegroundWindow();
        let instancia = GetModuleHandleW(None)?.into();
        let registrar = |nome: PCWSTR, receber: WNDPROC| -> Result<()> {
            let classe = WNDCLASSW {
                lpfnWndProc: receber,
                hInstance: instancia,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: nome,
                ..Default::default()
            };
            // Da segunda vez em diante a classe já existe, e isso não é problema.
            RegisterClassW(&classe);
            Ok(())
        };
        let (nome_painel, nome_campo) = (w!("PingoCriarNota"), w!("PingoCriarNotaTexto"));
        registrar(nome_painel, Some(no_fundo))?;
        registrar(nome_campo, Some(na_janela))?;

        let (escala, tamanho, canto) = ao_lado(onde, LARGURA + 2.0 * SOMBRA, ALTURA + 2.0 * SOMBRA)?;
        let tela = Tela::nova(tamanho.cx as usize, tamanho.cy as usize)?;
        SetBkMode(tela.dc, TRANSPARENT);
        let extra = WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        let titulo = w!("Criar nota no Pingo");
        let nova = |extra, classe: PCWSTR, estilo, (x, y, l, a), dona: Option<HWND>| {
            CreateWindowExW(extra, classe, titulo, estilo, x, y, l, a, dona, None, Some(instancia), None)
        };
        let painel = nova(extra | WS_EX_LAYERED, nome_painel, WS_POPUP, (0, 0, 0, 0), None)?;
        let px = |v: f64| (v * escala).round() as i32;
        let texto = CAMPO.encolher(8.0, 8.0);
        let (l, a) = (px(texto.l), px(texto.a));
        let lugar = (canto.x + px(texto.x), canto.y + px(texto.y), l, a);
        let campo =
            nova(extra, nome_campo, WS_POPUP | WS_CLIPCHILDREN, lugar, Some(painel)).and_then(|janela| {
                let estilo = WS_CHILD | WS_VISIBLE | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL) as u32);
                let edit = CreateWindowExW(
                    Default::default(),
                    w!("EDIT"),
                    None,
                    estilo,
                    0,
                    0,
                    l,
                    a,
                    Some(janela),
                    None,
                    Some(instancia),
                    None,
                )?;
                Ok((janela, edit))
            });
        let (janela, edit) = campo.inspect_err(|_| {
            let _ = DestroyWindow(painel);
        })?;
        let letra = papel::Fontes::novas(escala);
        // Sem limite de letras.
        pedir(edit, EM_SETLIMITTEXT, 0, 0);
        vestir(edit, "", letra.recado, (l, a));
        let _ = SetWindowSubclass(edit, Some(no_campo), 1, 0);
        let fontes = [
            fonte(14.0 * escala, 400, w!("Segoe UI")),
            fonte(11.0 * escala, 600, w!("Segoe UI")),
            fonte(15.0 * escala, 400, w!("Segoe MDL2 Assets")),
            fonte(11.0 * escala, 400, w!("Segoe UI")),
        ];
        Ok(Popup {
            painel,
            janela,
            edit,
            antes,
            gravar,
            desktop: true,
            vazio: true,
            erro: None,
            mouse: None,
            apertada: None,
            tecla: None,
            escala,
            canto,
            tela,
            fontes,
            letra,
            fundo: Vec::new(),
        })
    }
}

impl Popup {
    fn montar_fundo(&mut self) {
        let mut p = Pincel { tela: &mut self.tela, escala: self.escala };
        moldura(&mut p, LARGURA, ALTURA);
        p.texto("CRIAR NOTA", TITULO, self.fontes[1], TEXTO_FRACO, DT_LEFT);
        let papel = PAPEL.cores().papel;
        p.caixa(CAMPO, 8.0, papel, papel, 1.0);
        self.fundo.extend_from_slice(self.tela.pixels());
    }

    fn mostrar(&mut self) {
        if self.fundo.is_empty() {
            self.montar_fundo();
        }
        self.tela.pixels().copy_from_slice(&self.fundo);
        let [texto, _, icones, miudo] = self.fontes;
        let mut p = Pincel { tela: &mut self.tela, escala: self.escala };
        for (parte, area) in PARTES {
            let focado = self.mouse == Some(parte) || self.tecla == Some(parte);
            if parte == Parte::Criar {
                let forca = if self.vazio { 0.4 } else { 1.0 };
                p.caixa(area, 9.0, [139, 82, 246], [104, 44, 214], forca);
            }
            if focado {
                p.caixa(area, 9.0, [255; 3], [255; 3], 0.13);
            }
            let cor = if focado { TEXTO } else { TEXTO_FRACO };
            match parte {
                Parte::Desktop => {
                    let icone = Area { x: area.x + 6.0, l: 28.0, ..area };
                    p.texto("\u{E977}", icone, icones, cor, DT_CENTER);
                    let nome = Area { x: area.x + 42.0, l: 180.0, ..area };
                    p.texto("No desktop?", nome, texto, TEXTO, DT_LEFT);
                    p.chave(area, self.desktop);
                }
                Parte::Criar => {
                    p.texto("Criar", area, texto, if self.vazio { TEXTO_FRACO } else { TEXTO }, DT_CENTER)
                }
                Parte::Fechar => p.texto("\u{E711}", area, icones, cor, DT_CENTER),
            }
        }
        match &self.erro {
            Some(erro) => {
                for (i, linha) in quebrar(erro, LETRAS).iter().take(2).enumerate() {
                    let area = Area { y: DICA.y + i as f64 * 16.0, a: 16.0, ..DICA };
                    p.texto(linha, area, miudo, ERRO, DT_LEFT);
                }
            }
            None => p.texto("Shift+Enter pula linha", DICA, miudo, TEXTO_FRACO, DT_LEFT),
        }
        let tamanho = SIZE { cx: self.tela.largura as i32, cy: self.tela.altura as i32 };
        self.tela.mostrar(self.painel, self.canto, tamanho);
    }

    fn em(&self, lparam: LPARAM) -> Option<Parte> {
        let em = |v: i16| v as f64 / self.escala;
        let (x, y) = (em(lparam.0 as i16), em((lparam.0 >> 16) as i16));
        PARTES.into_iter().find(|(_, area)| area.contem(x, y)).map(|(parte, _)| parte)
    }

    fn apontar(&mut self, mouse: Option<Parte>) {
        if self.mouse != mouse {
            self.mouse = mouse;
            self.mostrar();
        }
    }

    fn destacar(&mut self, tecla: Option<Parte>) {
        if self.tecla == tecla {
            return;
        }
        // O cursor piscando só aparece quando as letras vão para o campo.
        unsafe {
            if self.tecla.is_none() {
                let _ = HideCaret(Some(self.edit));
            } else if tecla.is_none() {
                let _ = ShowCaret(Some(self.edit));
            }
        }
        self.tecla = tecla;
        self.mostrar();
    }

    fn andar(&mut self, para_tras: bool) {
        let ordem = [None, Some(Parte::Desktop), Some(Parte::Criar)];
        let agora = ordem.iter().position(|p| *p == self.tecla).unwrap_or(0);
        self.destacar(ordem[(agora + if para_tras { 2 } else { 1 }) % 3]);
    }
}

/// Separa em linhas de até `limite` letras, sem cortar palavras.
fn quebrar(texto: &str, limite: usize) -> Vec<String> {
    let mut linhas: Vec<String> = Vec::new();
    for palavra in texto.split_whitespace() {
        match linhas.last_mut() {
            Some(linha) if linha.chars().count() + 1 + palavra.chars().count() <= limite => {
                linha.push(' ');
                linha.push_str(palavra);
            }
            _ => linhas.push(palavra.into()),
        }
    }
    linhas
}

fn acionar(parte: Parte) {
    match parte {
        Parte::Fechar => fechar(true),
        Parte::Criar => confirmar(),
        Parte::Desktop => {
            com(|p| {
                p.desktop = !p.desktop;
                p.mostrar();
            });
        }
    }
}

fn confirmar() {
    let Some((edit, desktop, gravar)) = com(|p| (p.edit, p.desktop, p.gravar.clone())) else { return };
    let texto = do_windows(&ler(edit));
    let texto = texto.trim();
    if texto.is_empty() {
        return;
    }
    match gravar(texto, desktop) {
        Ok(()) => fechar(true),
        // Fica aberto, para a pessoa não perder o que escreveu.
        Err(erro) => {
            com(|p| {
                p.erro = Some(erro);
                p.mostrar();
            });
        }
    }
}

/// O painel desenhado: só o mouse passa por aqui.
unsafe extern "system" fn no_fundo(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        // Clicar no painel não tira o teclado do campo.
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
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
            com(|p| p.apontar(p.em(lparam)));
        }
        WM_MOUSELEAVE => {
            com(|p| {
                p.apertada = None;
                p.apontar(None);
            });
        }
        WM_LBUTTONDOWN => {
            let janela = com(|p| {
                p.apertada = p.em(lparam);
                p.janela
            });
            if let Some(janela) = janela {
                unsafe {
                    let _ = SetForegroundWindow(janela);
                }
            }
        }
        WM_LBUTTONUP => {
            let parte = com(|p| p.apertada.take().filter(|parte| p.em(lparam) == Some(*parte))).flatten();
            if let Some(parte) = parte {
                acionar(parte);
            }
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

fn colorref([r, g, b]: [u8; 3]) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

/// A janela em volta do campo.
unsafe extern "system" fn na_janela(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CTLCOLOREDIT => {
                let (dc, cores) = (HDC(wparam.0 as _), PAPEL.cores());
                SetTextColor(dc, colorref(cores.tinta));
                SetBkColor(dc, colorref(cores.papel));
                SetDCBrushColor(dc, colorref(cores.papel));
                return LRESULT(HBRUSH(GetStockObject(DC_BRUSH).0).0 as isize);
            }
            // O campo ocupa tudo.
            WM_ERASEBKGND => return LRESULT(1),
            WM_COMMAND if (wparam.0 >> 16) as u32 == EN_CHANGE => {
                let edit = HWND(lparam.0 as _);
                let vazio = ler(edit).trim().is_empty();
                com(|p| {
                    if p.vazio != vazio || p.erro.is_some() {
                        (p.vazio, p.erro) = (vazio, None);
                        p.mostrar();
                    }
                });
                // O "Escreva aqui…" some ou volta.
                let _ = InvalidateRect(Some(edit), None, true);
            }
            WM_ACTIVATE if wparam.0 as u32 & 0xFFFF == WA_INACTIVE => {
                // Só depois que o Windows terminar de trocar de janela.
                let _ = PostMessageW(Some(hwnd), MSG_FECHAR, WPARAM(0), LPARAM(0));
            }
            WM_ACTIVATE => {
                let edit = com(|p| {
                    // O cursor piscando volta sozinho com o teclado.
                    p.tecla = None;
                    p.mostrar();
                    p.edit
                });
                if let Some(edit) = edit {
                    let _ = SetFocus(Some(edit));
                }
            }
            // Com algo escrito ele fica, para um clique fora não jogar a mensagem no lixo.
            MSG_FECHAR if com(|p| p.vazio) == Some(true) && GetForegroundWindow() != hwnd => fechar(false),
            MSG_FECHAR => {}
            MSG_FRENTE => {
                let _ = SetForegroundWindow(hwnd);
            }
            WM_CLOSE => fechar(true),
            _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
        }
        LRESULT(0)
    }
}

/// O campo vazio convida a escrever, como nos papéis.
fn convidar(edit: HWND, dc: HDC) {
    let Some((letra, escala)) = com(|p| (p.letra.recado, p.escala)) else { return };
    let cores = PAPEL.cores();
    let clara = [0, 1, 2].map(|i| ((cores.papel[i] as u16 + cores.tinta[i] as u16) / 2) as u8);
    let mut area = RECT { left: 3, top: 0, right: (252.0 * escala) as i32, bottom: (84.0 * escala) as i32 };
    let mut texto: Vec<u16> = "Escreva aqui…".encode_utf16().collect();
    unsafe {
        // Sem isto, o cursor piscando deixaria um risco.
        let _ = HideCaret(Some(edit));
        let antes = SaveDC(dc);
        SelectObject(dc, letra.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, colorref(clara));
        DrawTextW(dc, &mut texto, &mut area, DT_LEFT | DT_NOPREFIX);
        let _ = RestoreDC(dc, antes);
        let _ = ShowCaret(Some(edit));
    }
}

unsafe extern "system" fn no_campo(
    edit: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let apertada = |tecla: VIRTUAL_KEY| unsafe { GetKeyState(tecla.0 as i32) } < 0;
    let seguir = || unsafe { DefSubclassProc(edit, msg, wparam, lparam) };
    let destaque = com(|p| p.tecla).flatten();
    match msg {
        WM_PAINT => {
            let resposta = seguir();
            if ler(edit).is_empty() {
                unsafe {
                    let dc = GetDC(Some(edit));
                    convidar(edit, dc);
                    ReleaseDC(Some(edit), dc);
                }
            }
            return resposta;
        }
        WM_KEYDOWN => {
            // Segurar a tecla não fica ligando e desligando, nem cria duas vezes.
            let repetida = lparam.0 & 1 << 30 != 0;
            let atalho = apertada(VK_CONTROL) && !apertada(VK_MENU);
            match (VIRTUAL_KEY(wparam.0 as u16), destaque) {
                (VK_ESCAPE, _) => fechar(true),
                (VK_TAB, _) => {
                    com(|p| p.andar(apertada(VK_SHIFT)));
                }
                (VK_RETURN | VK_SPACE, Some(parte)) => {
                    if !repetida {
                        acionar(parte);
                    }
                }
                (VK_RETURN, None) if !apertada(VK_SHIFT) => {
                    if !repetida {
                        confirmar();
                    }
                }
                (VK_SHIFT | VK_CONTROL | VK_MENU, _) => return seguir(),
                (tecla, _) => {
                    // Qualquer outra tecla volta para o campo.
                    com(|p| p.destacar(None));
                    match tecla {
                        VK_BACK if atalho => apagar_palavra(edit),
                        VIRTUAL_KEY(0x41) if atalho => {
                            pedir(edit, EM_SETSEL, 0, -1);
                        }
                        _ => return seguir(),
                    }
                }
            }
        }
        // As letras que as teclas acima também mandam: Ctrl+A, Tab, Ctrl+Enter, Esc e Ctrl+Backspace.
        WM_CHAR if destaque.is_some() || [0x01, 0x09, 0x0A, 0x1B, 0x7F].contains(&wparam.0) => {}
        WM_CHAR if wparam.0 == 0x0D && !apertada(VK_SHIFT) => {}
        WM_LBUTTONDOWN => {
            com(|p| p.destacar(None));
            return seguir();
        }
        WM_MOUSEWHEEL => {
            let linhas = -((wparam.0 >> 16) as i16 as isize) * 3 / 120;
            pedir(edit, EM_LINESCROLL, 0, linhas);
        }
        _ => return seguir(),
    }
    LRESULT(0)
}

#[cfg(test)]
pub fn fotos(pasta: &std::path::Path) {
    use windows::Win32::Graphics::Gdi::SetViewportOrgEx;
    use windows::Win32::UI::WindowsAndMessaging::{PRF_CLIENT, WM_PRINTCLIENT};

    for (nome, texto, erro) in [
        ("vazio", "", None),
        ("escrito", "Ligar para o João\nàs 15h", None),
        ("erro", "Comprar pão", Some("Não consegui guardar a mudança. Tente de novo.")),
    ] {
        POPUP.set(Some(unsafe { criar(Rc::new(|_: &str, _: bool| Ok(())), POINT::default()) }.unwrap()));
        let (edit, letra) = com(|p| (p.edit, p.letra.recado)).unwrap();
        let area = CAMPO.encolher(8.0, 8.0);
        let escala = com(|p| p.escala).unwrap();
        let px = |v: f64| (v * escala).round() as i32;
        vestir(edit, texto, letra, (px(area.l), px(area.a)));
        let dc = com(|p| {
            p.vazio = texto.is_empty();
            p.erro = erro.map(Into::into);
            p.tecla = p.vazio.then_some(Parte::Desktop);
            p.mostrar();
            p.tela.dc
        })
        .unwrap();
        unsafe {
            let antes = SaveDC(dc);
            let _ = SetViewportOrgEx(dc, px(area.x), px(area.y), None);
            pedir(edit, WM_PRINTCLIENT, dc.0 as usize, PRF_CLIENT as isize);
            if texto.is_empty() {
                convidar(edit, dc);
            }
            let _ = RestoreDC(dc, antes);
        }
        com(|p| p.tela.salvar(&pasta.join(format!("criar-{nome}.bmp"))));
        fechar(false);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn partes_cabem_no_painel_sem_se_cobrir() {
        let mut areas = PARTES.map(|(_, area)| area).to_vec();
        areas.extend([TITULO, CAMPO, DICA]);
        for (i, a) in areas.iter().enumerate() {
            assert!(a.x >= SOMBRA && a.x + a.l <= SOMBRA + LARGURA, "{i}");
            assert!(a.y >= SOMBRA && a.y + a.a <= SOMBRA + ALTURA, "{i}");
            for b in &areas[i + 1..] {
                let separados = a.x + a.l <= b.x || b.x + b.l <= a.x || a.y + a.a <= b.y || b.y + b.a <= a.y;
                assert!(separados, "{i}");
            }
        }
    }

    #[test]
    fn recado_quebra_entre_palavras() {
        assert_eq!(quebrar("não consegui guardar agora", 13), ["não consegui", "guardar agora"]);
        assert_eq!(quebrar("palavracomprida oi", 5), ["palavracomprida", "oi"]);
        assert!(quebrar("", 5).is_empty());
    }

    /// Com as janelas de verdade, mas escondidas: não tira o teclado de ninguém.
    #[test]
    fn teclado_escreve_escolhe_e_cria() {
        let criadas = Rc::new(RefCell::new(Vec::new()));
        let falhar = Rc::new(RefCell::new(true));
        let gravar: Gravar = {
            let (criadas, falhar) = (criadas.clone(), falhar.clone());
            Rc::new(move |texto: &str, desktop: bool| {
                if falhar.replace(false) {
                    return Err("sem espaço no disco".into());
                }
                criadas.borrow_mut().push((texto.to_string(), desktop));
                Ok(())
            })
        };
        POPUP.set(Some(unsafe { criar(gravar, POINT::default()) }.unwrap()));
        let edit = com(|p| p.edit).unwrap();
        let tecla = |tecla: VIRTUAL_KEY, letra: usize| {
            pedir(edit, WM_KEYDOWN, tecla.0 as usize, 1);
            pedir(edit, WM_CHAR, letra, 1);
        };
        // Vazio, o Enter não cria nada nem pula linha.
        tecla(VK_RETURN, 0x0D);
        assert_eq!(ler(edit), "");
        for letra in " Oi, João ".encode_utf16() {
            pedir(edit, WM_CHAR, letra as usize, 1);
        }
        assert_eq!(com(|p| p.vazio), Some(false));
        // Tab vai para a chave, e o espaço a desliga sem escrever um espaço.
        tecla(VK_TAB, 0x09);
        assert_eq!(com(|p| p.tecla), Some(Some(Parte::Desktop)));
        tecla(VK_SPACE, 0x20);
        assert_eq!(com(|p| p.desktop), Some(false));
        assert_eq!(ler(edit), " Oi, João ");
        // Se não deu para guardar, continua aberto com o texto.
        tecla(VK_TAB, 0x09);
        tecla(VK_RETURN, 0x0D);
        assert_eq!(com(|p| p.erro.clone()), Some(Some("sem espaço no disco".into())));
        assert!(criadas.borrow().is_empty());
        tecla(VK_RETURN, 0x0D);
        assert_eq!(*criadas.borrow(), [("Oi, João".to_string(), false)]);
        assert!(com(|_| ()).is_none());
        assert!(!unsafe { IsWindow(Some(edit)) }.as_bool());
    }
}
