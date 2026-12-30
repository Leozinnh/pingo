//! O que está escrito no papel. O texto parado e o que está sendo escrito saem do mesmo controle de
//! edição do Windows: assim nenhuma palavra muda de linha ao clicar. Só existe uma janela de
//! escrever, aberta enquanto a pessoa usa o teclado.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DC_BRUSH, GetStockObject, HBRUSH, HDC, HFONT, IntersectClipRect, InvalidateRect, RestoreDC, SaveDC,
    SetBkColor, SetDCBrushColor, SetTextColor, SetViewportOrgEx,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    EM_CANUNDO, EM_CHARFROMPOS, EM_GETFIRSTVISIBLELINE, EM_GETLINECOUNT, EM_GETSEL, EM_LINESCROLL,
    EM_REPLACESEL, EM_SCROLLCARET, EM_SETLIMITTEXT, EM_SETMARGINS, EM_SETSEL, EM_UNDO,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, SetFocus, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_ESCAPE, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EN_CHANGE, ES_AUTOVSCROLL, ES_MULTILINE, GW_HWNDPREV,
    GWL_EXSTYLE, GWLP_USERDATA, GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowLongW,
    GetWindowTextLengthW, GetWindowTextW, HWND_TOP, HWND_TOPMOST, IDC_ARROW, IsWindow, KillTimer,
    LoadCursorW, PRF_CLIENT, PostMessageW, RegisterClassW, SWP_NOACTIVATE, SWP_NOSENDCHANGING, SWP_NOZORDER,
    SWP_SHOWWINDOW, SendMessageW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos,
    SetWindowTextW, WA_INACTIVE, WINDOW_STYLE, WINDOWPOS, WM_ACTIVATE, WM_APP, WM_CHAR, WM_COMMAND,
    WM_CTLCOLOREDIT, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEWHEEL, WM_PRINTCLIENT, WM_SETFONT,
    WM_TIMER, WM_UNDO, WM_WINDOWPOSCHANGING, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use windows::core::{HSTRING, Result, w};

use super::juntar::juntar;
use super::{Cor, folha, gravar};

/// Folga de cada lado do texto, dentro do controle, em pixels.
const FOLGA: i32 = 2;
const MSG_FECHAR: u32 = WM_APP + 1;
const GUARDAR: usize = 1;
/// Depois da última letra, como no painel.
const PAUSA_MS: u32 = 400;
/// O arquivo não deixou gravar: tenta de novo mais tarde.
const OUTRA_VEZ_MS: u32 = 3000;
const PASSOS: usize = 300;

/// Quanto do texto cabe à vista, em linhas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Medida {
    pub linhas: i32,
    pub visiveis: i32,
    pub primeira: i32,
}

impl Medida {
    /// O pedaço à vista, de 0 a 1. `None` se cabe tudo.
    pub fn rolagem(self) -> Option<(f64, f64)> {
        let em = |linha: i32| linha as f64 / self.linhas as f64;
        (self.linhas > self.visiveis)
            .then(|| (em(self.primeira), em((self.primeira + self.visiveis).min(self.linhas))))
    }
}

pub(super) fn pedir(edit: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    unsafe { SendMessageW(edit, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }.0
}

/// O controle do Windows quer `\r\n` no fim das linhas; o banco guarda `\n`.
fn para_o_windows(texto: &str) -> String {
    texto.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n")
}

pub(super) fn do_windows(texto: &str) -> String {
    texto.replace("\r\n", "\n")
}

pub(super) fn ler(edit: HWND) -> String {
    unsafe {
        let mut letras = vec![0u16; GetWindowTextLengthW(edit) as usize + 1];
        let quantas = GetWindowTextW(edit, &mut letras) as usize;
        String::from_utf16_lossy(&letras[..quantas])
    }
}

/// Os dois lados do trecho marcado; iguais, são o lugar do cursor.
fn cursor(edit: HWND) -> (u32, u32) {
    let (mut de, mut ate) = (0u32, 0u32);
    pedir(edit, EM_GETSEL, &raw mut de as usize, &raw mut ate as isize);
    (de, ate)
}

fn medir(edit: HWND, altura: i32, linha: i32) -> Medida {
    Medida {
        linhas: pedir(edit, EM_GETLINECOUNT, 0, 0) as i32,
        visiveis: (altura / linha.max(1)).max(1),
        primeira: pedir(edit, EM_GETFIRSTVISIBLELINE, 0, 0) as i32,
    }
}

/// Uma janela com o controle dentro, do tamanho dela, ainda escondida.
unsafe fn criar(cor: Cor, fixa: bool) -> Result<(HWND, HWND)> {
    unsafe {
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("PingoNotaTexto"),
            ..Default::default()
        };
        // Da segunda vez em diante a classe já existe, e isso não é problema.
        RegisterClassW(&classe);
        let extra = if fixa { WS_EX_TOOLWINDOW | WS_EX_TOPMOST } else { WS_EX_TOOLWINDOW };
        let nome = w!("Escrevendo na nota do Pingo");
        let estilo = WS_POPUP | WS_CLIPCHILDREN;
        let janela = CreateWindowExW(
            extra,
            classe.lpszClassName,
            nome,
            estilo,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instancia),
            None,
        )?;
        pintar(janela, cor);
        let estilo = WS_CHILD | WS_VISIBLE | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL) as u32);
        let edit = CreateWindowExW(
            Default::default(),
            w!("EDIT"),
            None,
            estilo,
            0,
            0,
            0,
            0,
            Some(janela),
            None,
            Some(instancia),
            None,
        )
        .inspect_err(|_| {
            let _ = DestroyWindow(janela);
        })?;
        // Sem limite de letras.
        pedir(edit, EM_SETLIMITTEXT, 0, 0);
        Ok((janela, edit))
    }
}

/// A cor do papel fica anotada na própria janela, para ela se pintar sem perguntar a ninguém.
fn pintar(janela: HWND, cor: Cor) {
    let indice = Cor::TODAS.iter().position(|c| *c == cor).unwrap_or(0);
    unsafe { SetWindowLongPtrW(janela, GWLP_USERDATA, indice as isize) };
}

pub(super) fn vestir(edit: HWND, texto: &str, fonte: HFONT, (l, a): (i32, i32)) {
    unsafe {
        let _ = SetWindowPos(edit, None, 0, 0, l, a, SWP_NOZORDER | SWP_NOACTIVATE);
        pedir(edit, WM_SETFONT, fonte.0 as usize, 0);
        // As margens voltam ao normal quando a fonte muda. 3 = a da esquerda e a da direita.
        pedir(edit, EM_SETMARGINS, 3, (FOLGA | FOLGA << 16) as isize);
        let _ = SetWindowTextW(edit, &HSTRING::from(para_o_windows(texto)));
    }
}

/// Escreve nos papéis parados. A janela dele nunca aparece.
pub struct Lapis {
    janela: HWND,
    edit: HWND,
    linha: i32,
    tamanho: (i32, i32),
}

impl Lapis {
    pub fn novo() -> Result<Lapis> {
        let (janela, edit) = unsafe { criar(Cor::Amarelo, false) }?;
        Ok(Lapis { janela, edit, linha: 1, tamanho: (0, 0) })
    }

    /// Prepara o texto e diz quanto dele cabe. Tem de vir antes de `escrever`.
    pub fn medir(
        &mut self,
        texto: &str,
        cor: Cor,
        fonte: (HFONT, i32),
        tamanho: (i32, i32),
        primeira: i32,
    ) -> Medida {
        pintar(self.janela, cor);
        vestir(self.edit, texto, fonte.0, tamanho);
        (self.linha, self.tamanho) = (fonte.1, tamanho);
        let medida = medir(self.edit, tamanho.1, self.linha);
        let primeira = primeira.min(medida.linhas - medida.visiveis).max(0);
        pedir(self.edit, EM_LINESCROLL, 0, primeira as isize);
        medir(self.edit, tamanho.1, self.linha)
    }

    pub fn escrever(&self, dc: HDC, canto: POINT) {
        unsafe {
            let antes = SaveDC(dc);
            IntersectClipRect(dc, canto.x, canto.y, canto.x + self.tamanho.0, canto.y + self.tamanho.1);
            let _ = SetViewportOrgEx(dc, canto.x, canto.y, None);
            pedir(self.edit, WM_PRINTCLIENT, dc.0 as usize, PRF_CLIENT as isize);
            let _ = RestoreDC(dc, antes);
        }
    }
}

impl Drop for Lapis {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.janela);
        }
    }
}

/// O texto em um instante, no formato do controle, e onde estava o cursor.
#[derive(Clone, Default, PartialEq)]
struct Passo {
    texto: String,
    cursor: u32,
}

/// O controle do Windows só sabe desfazer uma vez; aqui dá para voltar até o começo.
#[derive(Default)]
struct Passos {
    atual: Passo,
    feitos: Vec<Passo>,
    desfeitos: Vec<Passo>,
    /// Quando a última letra seguida foi escrita, e se estava aumentando ou diminuindo o texto.
    seguida: Option<(Instant, bool)>,
}

impl Passos {
    fn mudou(&mut self, novo: Passo, quando: Instant) {
        if novo.texto == self.atual.texto {
            self.atual = novo;
            return;
        }
        let cresceu = novo.texto.len() > self.atual.texto.len();
        // Letras escritas uma depois da outra voltam juntas; colar ou apagar um trecho, à parte.
        let uma = novo.texto.chars().count().abs_diff(self.atual.texto.chars().count()) == 1;
        let junto = self.seguida.is_some_and(|(antes, crescia)| {
            uma && crescia == cresceu && quando - antes < Duration::from_millis(900)
        });
        if !junto {
            if self.feitos.len() >= PASSOS {
                self.feitos.remove(0);
            }
            self.feitos.push(std::mem::take(&mut self.atual));
        }
        self.seguida = uma.then_some((quando, cresceu));
        self.desfeitos.clear();
        self.atual = novo;
    }

    fn voltar(&mut self) -> Option<Passo> {
        let antes = self.feitos.pop()?;
        self.desfeitos.push(std::mem::replace(&mut self.atual, antes.clone()));
        self.seguida = None;
        Some(antes)
    }

    fn refazer(&mut self) -> Option<Passo> {
        let depois = self.desfeitos.pop()?;
        self.feitos.push(std::mem::replace(&mut self.atual, depois.clone()));
        self.seguida = None;
        Some(depois)
    }
}

/// Para onde vai o cursor quando o texto muda por fora: continua ao lado das mesmas letras.
fn levar(cursor: u32, antes: &str, agora: &str) -> u32 {
    let (antes, agora): (Vec<u16>, Vec<u16>) =
        (antes.encode_utf16().collect(), agora.encode_utf16().collect());
    let iguais = antes.iter().zip(&agora).take_while(|(a, b)| a == b).count();
    if cursor as usize <= iguais {
        return cursor;
    }
    let do_fim = antes.len().saturating_sub(cursor as usize);
    agora.len().saturating_sub(do_fim).max(iguais) as u32
}

struct Editor {
    id: String,
    janela: HWND,
    edit: HWND,
    /// Onde a pessoa estava, para o Esc devolver o teclado.
    antes: HWND,
    /// O texto como está no arquivo, até onde se sabe.
    base: String,
    sujo: bool,
    passos: Passos,
    linha: i32,
    altura: i32,
}

thread_local! {
    static EDITOR: RefCell<Option<Editor>> = const { RefCell::new(None) };
}

fn com<T>(usar: impl FnOnce(&mut Editor) -> T) -> Option<T> {
    EDITOR.with(|e| e.try_borrow_mut().ok()?.as_mut().map(usar))
}

/// O papel que está sendo escrito.
pub fn aberto() -> Option<String> {
    com(|e| e.id.clone())
}

pub fn janela_de(id: &str) -> Option<HWND> {
    com(|e| (e.id == id).then_some(e.janela)).flatten()
}

pub fn medida(id: &str) -> Option<Medida> {
    let (edit, altura, linha) = com(|e| (e.id == id).then_some((e.edit, e.altura, e.linha))).flatten()?;
    Some(medir(edit, altura, linha))
}

/// Como abrir o editor em um papel.
pub struct Abertura<'a> {
    pub papel: HWND,
    pub id: &'a str,
    pub texto: &'a str,
    pub cor: Cor,
    pub fixa: bool,
    /// Onde fica o texto, em pixels da tela.
    pub onde: RECT,
    pub fonte: HFONT,
    pub linha: i32,
    pub primeira: i32,
}

/// Começa a escrever, com o cursor onde a pessoa clicou.
pub fn abrir(pedido: Abertura, clique: POINT) {
    fechar(false);
    let Ok((janela, edit)) = (unsafe { criar(pedido.cor, pedido.fixa) }) else { return };
    let RECT { left, top, right, bottom } = pedido.onde;
    let tamanho = (right - left, bottom - top);
    vestir(edit, pedido.texto, pedido.fonte, tamanho);
    pedir(edit, EM_LINESCROLL, 0, pedido.primeira as isize);
    let antes = unsafe { GetForegroundWindow() };
    let atual = Passo { texto: ler(edit), cursor: 0 };
    EDITOR.set(Some(Editor {
        id: pedido.id.into(),
        janela,
        edit,
        antes,
        base: pedido.texto.into(),
        sujo: false,
        passos: Passos { atual, ..Default::default() },
        linha: pedido.linha,
        altura: tamanho.1,
    }));
    unsafe {
        let _ = SetWindowSubclass(edit, Some(no_controle), 1, 0);
        // Logo acima do papel, e não de tudo: na área de trabalho, o que está na frente continua.
        let acima = GetWindow(pedido.papel, GW_HWNDPREV)
            .ok()
            .filter(|w| pedido.fixa || GetWindowLongW(*w, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0);
        let acima = acima.unwrap_or(if pedido.fixa { HWND_TOPMOST } else { HWND_TOP });
        let modo = SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOSENDCHANGING;
        let _ = SetWindowPos(janela, Some(acima), left, top, tamanho.0, tamanho.1, modo);
        let _ = SetForegroundWindow(janela);
        let _ = SetFocus(Some(edit));
        // O controle termina o clique: assim já dá para arrastar e marcar um trecho.
        let (x, y) = (clique.x - left, clique.y - top);
        let ponto = LPARAM((x & 0xFFFF | y << 16) as isize);
        let letra = pedir(edit, EM_CHARFROMPOS, 0, ponto.0) as u32 & 0xFFFF;
        pedir(edit, EM_SETSEL, letra as usize, letra as isize);
        let _ = PostMessageW(Some(edit), WM_LBUTTONDOWN, WPARAM(1), ponto);
    }
}

/// Guarda e volta a ser só papel. `devolver` manda o teclado para onde ele estava.
pub fn fechar(devolver: bool) {
    guardar();
    let Some(editor) = EDITOR.with(|e| e.try_borrow_mut().ok()?.take()) else { return };
    let texto = do_windows(&ler(editor.edit));
    let primeira = medir(editor.edit, editor.altura, editor.linha).primeira;
    // Se nem agora deu para gravar, o papel fica com o texto e tenta mais tarde.
    folha::terminou(&editor.id, texto, editor.sujo.then_some(editor.base), primeira);
    unsafe {
        if devolver && GetForegroundWindow() == editor.janela && IsWindow(Some(editor.antes)).as_bool() {
            let _ = SetForegroundWindow(editor.antes);
        }
        let _ = DestroyWindow(editor.janela);
    }
}

/// Grava o que ainda não foi gravado.
pub fn guardar() {
    let pronto = com(|e| e.sujo.then(|| (e.id.clone(), e.base.clone(), e.janela, e.edit))).flatten();
    let Some((id, base, janela, edit)) = pronto else { return };
    let texto = do_windows(&ler(edit));
    match gravar(&id, &base, &texto) {
        Some(ficou) => {
            com(|e| (e.sujo, e.base) = (false, ficou.clone()));
            if ficou != texto {
                trocar(edit, &ficou);
            }
        }
        None => unsafe {
            SetTimer(Some(janela), GUARDAR, OUTRA_VEZ_MS, None);
        },
    }
}

/// O texto mudou no painel com o papel aberto aqui: ficam as duas mudanças.
pub fn chegou(id: &str, texto: &str) {
    let aberto =
        com(|e| (e.id == id && e.base != texto).then(|| (e.base.clone(), e.edit, e.janela))).flatten();
    let Some((base, edit, janela)) = aberto else { return };
    let meu = do_windows(&ler(edit));
    let ficou = juntar(&base, &meu, texto);
    com(|e| (e.sujo, e.base) = (ficou != texto, texto.into()));
    if ficou != meu {
        trocar(edit, &ficou);
    }
    if ficou != texto {
        unsafe { SetTimer(Some(janela), GUARDAR, PAUSA_MS, None) };
    }
}

fn trocar(edit: HWND, texto: &str) {
    let novo = para_o_windows(texto);
    let onde = levar(cursor(edit).1, &ler(edit), &novo);
    mostrar(edit, &Passo { texto: novo.clone(), cursor: onde });
    com(|e| e.passos.mudou(Passo { texto: novo, cursor: onde }, Instant::now()));
}

fn mostrar(edit: HWND, passo: &Passo) {
    let primeira = pedir(edit, EM_GETFIRSTVISIBLELINE, 0, 0);
    unsafe {
        let _ = SetWindowTextW(edit, &HSTRING::from(passo.texto.as_str()));
    }
    pedir(edit, EM_LINESCROLL, 0, primeira);
    pedir(edit, EM_SETSEL, passo.cursor as usize, passo.cursor as isize);
    pedir(edit, EM_SCROLLCARET, 0, 0);
}

/// O papel mudou de cor.
pub fn colorir(id: &str, cor: Cor) {
    if let Some((janela, edit)) = com(|e| (e.id == id).then_some((e.janela, e.edit))).flatten() {
        pintar(janela, cor);
        unsafe {
            let _ = InvalidateRect(Some(edit), None, true);
        }
    }
}

/// O papel andou, ou mudou de tamanho ou de escala.
pub fn acompanhar(id: &str, onde: RECT, fonte: HFONT, linha: i32) {
    let dados = com(|e| {
        let mudou = e.linha != linha;
        (e.id == id).then(|| {
            (e.linha, e.altura) = (linha, onde.bottom - onde.top);
            (e.janela, e.edit, mudou)
        })
    });
    let Some((janela, edit, mudou)) = dados.flatten() else { return };
    let (l, a) = (onde.right - onde.left, onde.bottom - onde.top);
    unsafe {
        let modo = SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = SetWindowPos(janela, None, onde.left, onde.top, l, a, modo);
        let _ = SetWindowPos(edit, None, 0, 0, l, a, modo);
        if mudou {
            pedir(edit, WM_SETFONT, fonte.0 as usize, 1);
            pedir(edit, EM_SETMARGINS, 3, (FOLGA | FOLGA << 16) as isize);
        }
    }
}

/// Fecha se for este o papel que está sendo escrito.
pub fn largar(id: &str) {
    if janela_de(id).is_some() {
        fechar(false);
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let cores = || Cor::TODAS[GetWindowLongPtrW(hwnd, GWLP_USERDATA) as usize % Cor::TODAS.len()].cores();
        let cor = |[r, g, b]: [u8; 3]| COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16);
        match msg {
            WM_CTLCOLOREDIT => {
                let (dc, cores) = (HDC(wparam.0 as _), cores());
                SetTextColor(dc, cor(cores.tinta));
                SetBkColor(dc, cor(cores.papel));
                SetDCBrushColor(dc, cor(cores.papel));
                return LRESULT(HBRUSH(GetStockObject(DC_BRUSH).0).0 as isize);
            }
            // O controle ocupa tudo.
            WM_ERASEBKGND => return LRESULT(1),
            WM_COMMAND if (wparam.0 >> 16) as u32 == EN_CHANGE => mudou(hwnd, HWND(lparam.0 as _)),
            WM_TIMER => {
                let _ = KillTimer(Some(hwnd), wparam.0);
                guardar();
            }
            WM_ACTIVATE if wparam.0 as u32 & 0xFFFF == WA_INACTIVE => {
                // Só depois que o Windows terminar de trocar de janela.
                let _ = PostMessageW(Some(hwnd), MSG_FECHAR, WPARAM(0), LPARAM(0));
            }
            WM_ACTIVATE => {
                if let Some(edit) = com(|e| e.edit) {
                    let _ = SetFocus(Some(edit));
                }
            }
            MSG_FECHAR if com(|e| e.janela) == Some(hwnd) && GetForegroundWindow() != hwnd => fechar(false),
            WM_WINDOWPOSCHANGING if GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 => {
                // Na área de trabalho, ganhar o teclado não traz a nota para a frente.
                (*(lparam.0 as *mut WINDOWPOS)).flags |= SWP_NOZORDER;
            }
            _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
        }
        LRESULT(0)
    }
}

fn mudou(janela: HWND, edit: HWND) {
    let novo = Passo { texto: ler(edit), cursor: cursor(edit).1 };
    com(|e| {
        e.passos.mudou(novo, Instant::now());
        e.sujo = true;
    });
    unsafe { SetTimer(Some(janela), GUARDAR, PAUSA_MS, None) };
}

fn desfazer(edit: HWND, refazer: bool) {
    let passo = com(|e| if refazer { e.passos.refazer() } else { e.passos.voltar() }).flatten();
    if let Some(passo) = passo {
        mostrar(edit, &passo);
        if let Some(janela) = com(|e| {
            e.sujo = true;
            e.janela
        }) {
            unsafe { SetTimer(Some(janela), GUARDAR, PAUSA_MS, None) };
        }
    }
}

/// Ctrl+Backspace apaga a palavra antes do cursor.
pub(super) fn apagar_palavra(edit: HWND) {
    let (mut de, ate) = cursor(edit);
    if de == ate {
        let letras: Vec<u16> = ler(edit).encode_utf16().take(ate as usize).collect();
        let espaco = |c: u16| char::from_u32(c as u32).is_some_and(char::is_whitespace);
        let sem_fim = letras.iter().rposition(|c| !espaco(*c)).unwrap_or(0);
        de = letras[..sem_fim].iter().rposition(|c| espaco(*c)).map_or(0, |i| i as u32 + 1);
    }
    pedir(edit, EM_SETSEL, de as usize, ate as isize);
    let nada = [0u16];
    pedir(edit, EM_REPLACESEL, 1, nada.as_ptr() as isize);
}

/// O que o controle do Windows não faz sozinho.
unsafe extern "system" fn no_controle(
    edit: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let apertada = |tecla: VIRTUAL_KEY| unsafe { GetKeyState(tecla.0 as i32) } < 0;
    match msg {
        WM_KEYDOWN if apertada(VK_CONTROL) && !apertada(VK_MENU) => match wparam.0 as u8 {
            b'Z' => desfazer(edit, apertada(VK_SHIFT)),
            b'Y' => desfazer(edit, true),
            b'A' => {
                pedir(edit, EM_SETSEL, 0, -1);
            }
            tecla if tecla as u16 == VK_BACK.0 => apagar_palavra(edit),
            _ => return seguir(edit, msg, wparam, lparam),
        },
        WM_KEYDOWN if wparam.0 as u16 == VK_ESCAPE.0 => {
            fechar(true);
        }
        // As letras que os atalhos acima também mandam: Ctrl+A, Y, Z, Backspace e Esc.
        WM_CHAR if [0x01, 0x19, 0x1A, 0x1B, 0x7F].contains(&wparam.0) => {}
        EM_UNDO | WM_UNDO => {
            desfazer(edit, false);
            return LRESULT(1);
        }
        EM_CANUNDO => return LRESULT(com(|e| !e.passos.feitos.is_empty()).unwrap_or(false) as isize),
        WM_MOUSEWHEEL => {
            let linhas = -((wparam.0 >> 16) as i16 as isize) * 3 / 120;
            pedir(edit, EM_LINESCROLL, 0, linhas);
            folha::rolou();
        }
        _ => return seguir(edit, msg, wparam, lparam),
    }
    LRESULT(0)
}

/// Deixa o controle trabalhar e, se o texto rolou, atualiza o risquinho do papel.
fn seguir(edit: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let resposta = unsafe { DefSubclassProc(edit, msg, wparam, lparam) };
    if matches!(msg, WM_KEYDOWN | WM_CHAR) {
        folha::rolou();
    }
    resposta
}

#[cfg(test)]
mod testes {
    use super::*;

    fn passo(texto: &str) -> Passo {
        Passo { texto: texto.into(), cursor: texto.encode_utf16().count() as u32 }
    }

    #[test]
    fn desfaz_por_trechos_ate_o_comeco() {
        let mut passos = Passos { atual: passo("a"), ..Default::default() };
        let inicio = Instant::now();
        let em = |ms| inicio + Duration::from_millis(ms);
        // Escreveu "a bc" de uma vez, parou, escreveu "d" e colou um trecho.
        for (i, texto) in ["a ", "a b", "a bc"].iter().enumerate() {
            passos.mudou(passo(texto), em(i as u64 * 100));
        }
        passos.mudou(passo("a bcd"), em(5000));
        passos.mudou(passo("a bcd e mais"), em(5100));
        let texto = |p: Option<Passo>| p.map(|p| p.texto);
        assert_eq!(texto(passos.voltar()).as_deref(), Some("a bcd"));
        assert_eq!(texto(passos.voltar()).as_deref(), Some("a bc"));
        assert_eq!(texto(passos.refazer()).as_deref(), Some("a bcd"));
        assert_eq!(texto(passos.voltar()).as_deref(), Some("a bc"));
        assert_eq!(texto(passos.voltar()).as_deref(), Some("a"));
        assert_eq!(texto(passos.voltar()), None);
        // Escrever depois de voltar esquece o que tinha sido desfeito.
        passos.mudou(passo("x"), em(9000));
        assert_eq!(texto(passos.refazer()), None);
    }

    #[test]
    fn cursor_continua_ao_lado_das_mesmas_letras() {
        assert_eq!(levar(3, "pão", "pão e café"), 3);
        assert_eq!(levar(3, "pão", "comprar pão"), 11);
        assert_eq!(levar(2, "pão", "pão"), 2);
        assert_eq!(levar(9, "ação curta", ""), 0);
    }

    #[test]
    fn linhas_vao_e_voltam_iguais() {
        assert_eq!(para_o_windows("a\nb\r\nc\rd"), "a\r\nb\r\nc\r\nd");
        assert_eq!(do_windows(&para_o_windows("a\n\nção")), "a\n\nção");
    }
}
