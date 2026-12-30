//! As janelas de papel: aparecer, arrastar, esticar, rolar e os botões da faixa.
//!
//! Cada uma é só uma imagem que o Windows guarda; aqui ficam o texto e o lugar. Nada se move
//! sozinho, então não há relógio nenhum ligado com os papéis parados.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GdiFlush, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{TOOLTIPS_CLASSW, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_DELTOOLW, TTTOOLINFOW};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWL_EXSTYLE, GetCursorPos, GetWindowLongW,
    HWND_NOTOPMOST, HWND_TOPMOST, IDC_ARROW, IDC_HAND, IDC_IBEAM, IDC_SIZEALL, IDC_SIZENWSE, IsWindowVisible,
    LoadCursorW, MA_NOACTIVATE, RegisterClassW, SW_SHOWNOACTIVATE, SWP_HIDEWINDOW, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSENDCHANGING, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SendMessageW, SetCursor,
    SetWindowPos, ShowWindow, WINDOW_STYLE, WINDOWPOS, WM_CAPTURECHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONUP, WM_SETCURSOR, WM_WINDOWPOSCHANGING,
    WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{BOOL, HSTRING, PWSTR, Result, w};

use super::editor::{self, Lapis, Medida};
use super::papel::{self, FAIXA, Fontes, MAIOR, MARGEM, MENOR, Parte, TAMANHO, Vista};
use super::{Acao, Lugar, Nota, menu};
use crate::mascote::{Area, Tela};

/// Menos do que isto da faixa à vista, a 100%, e já não dá para pegar o papel de volta.
const PEGA: f64 = 48.0;
/// Quanto o mouse anda antes de um clique virar arrasto, em pixels.
const FIRME: i32 = 4;
/// Entre um papel novo e os outros, a 100%.
const VAO: f64 = 14.0;
const WM_MOUSELEAVE: u32 = 0x02A3;

#[derive(Clone, Copy, PartialEq)]
enum Gesto {
    /// De onde o mouse saiu, onde ele pegou no papel, o que há ali e se já andou.
    Arrastar {
        de: POINT,
        pega: (i32, i32),
        parte: Parte,
        andou: bool,
    },
    Esticar {
        de: POINT,
        tamanho: (i32, i32),
    },
}

#[derive(Clone)]
pub struct Folha {
    pub hwnd: HWND,
    pub nota: Nota,
    /// Onde o papel está. Difere de `nota.canto` se o monitor dele foi desligado.
    canto: (i32, i32),
    tamanho: (i32, i32),
    escala: f64,
    medida: Medida,
    /// Com o mouse em cima, o que há embaixo dele.
    foco: Option<Parte>,
    gesto: Option<Gesto>,
    /// O texto do arquivo que este papel conhecia, se o de agora ainda não foi gravado.
    pub por_gravar: Option<String>,
}

thread_local! {
    static FOLHAS: RefCell<Vec<Folha>> = const { RefCell::new(Vec::new()) };
    static LAPIS: RefCell<Option<Lapis>> = const { RefCell::new(None) };
    static FONTES: RefCell<Vec<(f64, Rc<Fontes>)>> = const { RefCell::new(Vec::new()) };
    static DICAS: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
}

fn com<T>(hwnd: HWND, usar: impl FnOnce(&mut Folha) -> T) -> Option<T> {
    FOLHAS.with(|f| f.try_borrow_mut().ok()?.iter_mut().find(|f| f.hwnd == hwnd).map(usar))
}

pub fn todas() -> Vec<Folha> {
    FOLHAS.with(|f| f.borrow().clone())
}

fn de_id(id: &str) -> Option<HWND> {
    FOLHAS.with(|f| f.try_borrow().ok()?.iter().find(|f| f.nota.id == id).map(|f| f.hwnd))
}

fn fontes(escala: f64) -> Rc<Fontes> {
    FONTES.with(|f| {
        let mut prontas = f.borrow_mut();
        if let Some((_, fontes)) = prontas.iter().find(|(e, _)| *e == escala) {
            return fontes.clone();
        }
        let novas = Rc::new(Fontes::novas(escala));
        prontas.push((escala, novas.clone()));
        novas
    })
}

/// Devolve ao Windows tudo o que os papéis usaram.
pub fn limpar() {
    LAPIS.take();
    FONTES.take();
    let dicas = DICAS.replace(HWND::default());
    if !dicas.is_invalid() {
        unsafe {
            let _ = DestroyWindow(dicas);
        }
    }
}

fn ponteiro() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}

/// Os monitores sem a barra de tarefas.
pub fn uteis() -> Vec<RECT> {
    unsafe extern "system" fn anotar(monitor: HMONITOR, _: HDC, _: *mut RECT, lista: LPARAM) -> BOOL {
        // SAFETY: `lista` é o vetor de `uteis`, que vive até `EnumDisplayMonitors` voltar.
        let lista = unsafe { &mut *(lista.0 as *mut Vec<RECT>) };
        lista.extend(info(monitor).map(|i| i.rcWork));
        true.into()
    }
    let mut lista: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut lista as isize));
    }
    lista
}

fn info(monitor: HMONITOR) -> Option<MONITORINFO> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool().then_some(info)
}

fn escala_em(ponto: POINT) -> f64 {
    let (mut dpi, mut dpi_y) = (96, 96);
    unsafe {
        let monitor = MonitorFromPoint(ponto, MONITOR_DEFAULTTONEAREST);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
    }
    dpi as f64 / 96.0
}

fn em_pixels((l, a): (i32, i32), escala: f64) -> (i32, i32) {
    ((l as f64 * escala).round() as i32, (a as f64 * escala).round() as i32)
}

/// Traz de volta um papel que ficou fora das telas, ou com quase nada da faixa à vista.
fn caber((x, y): (i32, i32), (l, a): (i32, i32), escala: f64, uteis: &[RECT]) -> (i32, i32) {
    let faixa = (FAIXA * escala) as i32;
    let da_para_pegar = |u: &RECT| {
        let l = (x + l).min(u.right) - x.max(u.left);
        let a = (y + faixa).min(u.bottom) - y.max(u.top);
        l >= (PEGA * escala) as i32 && a >= faixa / 2
    };
    if uteis.iter().any(da_para_pegar) {
        return (x, y);
    }
    let (cx, cy) = (x as i64 + l as i64 / 2, y as i64 + a as i64 / 2);
    let longe = |u: &&RECT| {
        let dx = (u.left as i64 - cx).max(cx - u.right as i64).max(0);
        let dy = (u.top as i64 - cy).max(cy - u.bottom as i64).max(0);
        dx * dx + dy * dy
    };
    let Some(u) = uteis.iter().min_by_key(longe) else { return (x, y) };
    (x.min(u.right - l).max(u.left), y.min(u.bottom - a).max(u.top))
}

/// Lugar para um papel novo: em colunas, a partir do alto à direita, sem cobrir os outros.
fn vaga(util: RECT, (l, a): (i32, i32), vao: i32, ocupados: &[RECT]) -> (i32, i32) {
    let mut x = util.right - vao - l;
    while x >= util.left {
        let mut y = util.top + vao;
        while y + a <= util.bottom {
            let livre = |o: &RECT| x + l <= o.left || o.right <= x || y + a <= o.top || o.bottom <= y;
            match ocupados.iter().find(|o| !livre(o)) {
                None => return (x, y),
                Some(o) => y = o.bottom + vao,
            }
        }
        x -= l + vao;
    }
    // Tudo cheio: em escadinha, para nenhum tapar a faixa do outro.
    let degrau = (ocupados.len() % 8) as i32 * vao * 2;
    ((util.right - vao - l - degrau).max(util.left), util.top + vao + degrau)
}

impl Folha {
    fn medidas(&self) -> (f64, f64) {
        (self.tamanho.0 as f64, self.tamanho.1 as f64)
    }

    fn margem(&self) -> i32 {
        (MARGEM * self.escala).round() as i32
    }

    /// Onde fica o texto, em pixels da janela.
    fn texto(&self) -> RECT {
        let Area { x, y, l, a } = papel::area_do_texto(self.medidas());
        let px = |v: f64| ((v + MARGEM) * self.escala).round() as i32;
        RECT { left: px(x), top: px(y), right: px(x + l), bottom: px(y + a) }
    }

    fn texto_na_tela(&self) -> RECT {
        let (r, m) = (self.texto(), self.margem());
        let (x, y) = (self.canto.0 - m, self.canto.1 - m);
        RECT { left: r.left + x, top: r.top + y, right: r.right + x, bottom: r.bottom + y }
    }

    /// O ponto que decide em que monitor o papel está.
    fn pino(&self) -> POINT {
        let (l, _) = em_pixels(self.tamanho, self.escala);
        POINT { x: self.canto.0 + l / 2, y: self.canto.1 + (FAIXA * self.escala / 2.0) as i32 }
    }

    pub fn monitor(&self) -> Option<RECT> {
        info(unsafe { MonitorFromPoint(self.pino(), MONITOR_DEFAULTTONEAREST) }).map(|i| i.rcMonitor)
    }

    fn area(&self) -> RECT {
        let (l, a) = em_pixels(self.tamanho, self.escala);
        let (x, y) = self.canto;
        RECT { left: x, top: y, right: x + l, bottom: y + a }
    }

    fn parte_em(&self, lparam: LPARAM) -> Parte {
        let em = |v: i16| v as f64 / self.escala - MARGEM;
        papel::parte(self.medidas(), (em(lparam.0 as i16), em((lparam.0 >> 16) as i16)))
    }
}

/// Põe na tela o papel de uma nota. A posição nova, se ele ainda não tinha uma, é devolvida para
/// ser guardada.
pub fn criar(nota: Nota) -> Result<Option<Folha>> {
    let tamanho = nota.tamanho.unwrap_or(TAMANHO);
    let tamanho = (tamanho.0.clamp(MENOR.0, MAIOR.0), tamanho.1.clamp(MENOR.1, MAIOR.1));
    let nova = nota.canto.is_none();
    let (canto, escala) = match nota.canto {
        Some(canto) => {
            // A escala do monitor onde ele vai ficar, que pode não ser mais o de antes.
            let (l, a) = em_pixels(tamanho, 1.0);
            let canto = caber(canto, (l, a), 1.0, &uteis());
            let escala = escala_em(POINT { x: canto.0 + l / 2, y: canto.1 + FAIXA as i32 / 2 });
            (caber(canto, em_pixels(tamanho, escala), escala, &uteis()), escala)
        }
        None => {
            let mouse = ponteiro();
            let escala = escala_em(mouse);
            let monitor = unsafe { MonitorFromPoint(mouse, MONITOR_DEFAULTTONEAREST) };
            let util = info(monitor).map(|i| i.rcWork).unwrap_or_default();
            let ocupados: Vec<RECT> = todas().iter().map(Folha::area).collect();
            (vaga(util, em_pixels(tamanho, escala), (VAO * escala) as i32, &ocupados), escala)
        }
    };
    let hwnd = unsafe { janela(nota.lugar) }?;
    let mut folha = Folha {
        hwnd,
        nota,
        canto,
        tamanho,
        escala,
        medida: Medida { linhas: 1, visiveis: 1, primeira: 0 },
        foco: None,
        gesto: None,
        por_gravar: None,
    };
    if nova {
        folha.nota.canto = Some(canto);
    }
    folha.nota.tamanho = Some(tamanho);
    FOLHAS.with(|f| f.borrow_mut().push(folha.clone()));
    redesenhar(hwnd);
    dicas(hwnd);
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    Ok(nova.then_some(folha))
}

unsafe fn janela(lugar: Lugar) -> Result<HWND> {
    unsafe {
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("PingoNota"),
            ..Default::default()
        };
        // Da segunda vez em diante a classe já existe, e isso não é problema.
        RegisterClassW(&classe);
        let mut extra = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        if lugar == Lugar::Tela {
            extra |= WS_EX_TOPMOST;
        }
        let nome = w!("Nota do Pingo");
        CreateWindowExW(
            extra,
            classe.lpszClassName,
            nome,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instancia),
            None,
        )
    }
}

pub fn tirar(id: &str) {
    editor::largar(id);
    let folha = FOLHAS.with(|f| {
        let mut folhas = f.borrow_mut();
        let onde = folhas.iter().position(|f| f.nota.id == id)?;
        Some(folhas.remove(onde))
    });
    if let Some(folha) = folha {
        unsafe {
            let _ = DestroyWindow(folha.hwnd);
        }
    }
}

/// Refaz a imagem do papel e a põe no lugar.
fn redesenhar(hwnd: HWND) {
    let Some(folha) = com(hwnd, |f| f.clone()) else { return };
    // Sem memória para o desenho, fica o de antes.
    let Some((tela, medida)) = pintar(&folha, editor::medida(&folha.nota.id)) else { return };
    com(hwnd, |f| f.medida = medida);
    let canto = POINT { x: folha.canto.0 - folha.margem(), y: folha.canto.1 - folha.margem() };
    tela.mostrar(hwnd, canto, SIZE { cx: tela.largura as i32, cy: tela.altura as i32 });
}

/// A imagem do papel. Com `escrevendo`, quem mostra o texto é o editor, por cima.
fn pintar(folha: &Folha, escrevendo: Option<Medida>) -> Option<(Tela, Medida)> {
    let (escala, tamanho, nota) = (folha.escala, folha.medidas(), &folha.nota);
    let mut tela = papel::tela(tamanho, escala).ok()?;
    let fontes = fontes(escala);
    let onde = folha.texto();
    let area = (onde.right - onde.left, onde.bottom - onde.top);
    LAPIS.with(|lapis| {
        let mut lapis = lapis.try_borrow_mut().ok()?;
        if lapis.is_none() {
            *lapis = Lapis::novo().ok();
        }
        let lapis = lapis.as_mut()?;
        let medida = escrevendo.unwrap_or_else(|| {
            let fonte = (fontes.recado, fontes.linha);
            lapis.medir(&nota.texto, nota.cor, fonte, area, folha.medida.primeira)
        });
        let vazio = nota.texto.is_empty() && escrevendo.is_none();
        let (cor, lugar) = (nota.cor, nota.lugar);
        let vista = Vista { tamanho, cor, lugar, acoes: folha.foco, rolagem: medida.rolagem(), vazio };
        papel::desenhar(&mut tela, escala, &vista, &fontes);
        if escrevendo.is_none() && !vazio {
            lapis.escrever(tela.dc, POINT { x: onde.left, y: onde.top });
            unsafe {
                let _ = GdiFlush();
            }
            // O texto do Windows apaga a transparência. E, se ainda há o que rolar, a última linha
            // some aos poucos em vez de aparecer cortada.
            let [r, g, b] = cor.cores().papel.map(f64::from);
            let some = (14.0 * escala).round();
            let continua = medida.rolagem().is_some_and(|(_, ate)| ate < 1.0);
            let largura = tela.largura;
            let linhas = tela.pixels().chunks_exact_mut(largura * 4);
            for (y, linha) in linhas.enumerate().take(onde.bottom as usize).skip(onde.top as usize) {
                let resta = (onde.bottom as usize - y) as f64 / some;
                for p in linha[onde.left as usize * 4..onde.right as usize * 4].as_chunks_mut::<4>().0 {
                    if continua && resta < 1.0 {
                        for (c, papel) in p.iter_mut().zip([b, g, r]) {
                            *c = (papel + (*c as f64 - papel) * resta).round() as u8;
                        }
                    }
                    p[3] = 255;
                }
            }
        }
        Some((tela, medida))
    })
}

/// Os recados dos botões, que aparecem com o mouse parado em cima deles.
fn dicas(hwnd: HWND) {
    let Some(folha) = com(hwnd, |f| f.clone()) else { return };
    unsafe {
        if DICAS.get().is_invalid() {
            let nova = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                TOOLTIPS_CLASSW,
                None,
                // Sempre, mesmo com outro programa em uso.
                WS_POPUP | WINDOW_STYLE(1),
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            );
            DICAS.set(nova.unwrap_or_default());
        }
        let quadro = DICAS.get();
        if quadro.is_invalid() {
            return;
        }
        for (i, (parte, area)) in papel::botoes(folha.medidas()).into_iter().enumerate() {
            let px = |v: f64| ((v + MARGEM) * folha.escala).round() as i32;
            let mut texto: Vec<u16> = HSTRING::from(parte.dica(folha.nota.lugar)).to_vec();
            texto.push(0);
            let dica = TTTOOLINFOW {
                // Sem o último campo, serve para todas as versões do controle.
                cbSize: std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32,
                uFlags: TTF_SUBCLASS,
                hwnd,
                uId: i,
                rect: RECT {
                    left: px(area.x),
                    top: px(area.y),
                    right: px(area.x + area.l),
                    bottom: px(area.y + area.a),
                },
                lpszText: PWSTR(texto.as_mut_ptr()),
                ..Default::default()
            };
            let dica = LPARAM(&raw const dica as isize);
            SendMessageW(quadro, TTM_DELTOOLW, None, Some(dica));
            SendMessageW(quadro, TTM_ADDTOOLW, None, Some(dica));
        }
    }
}

/// O banco tem outra versão desta nota.
pub fn chegou(nova: Nota) {
    let Some(hwnd) = de_id(&nova.id) else { return };
    let escrevendo = editor::janela_de(&nova.id).is_some();
    if escrevendo {
        editor::chegou(&nova.id, &nova.texto);
    }
    let Some((texto, cor, lugar)) = com(hwnd, |f| {
        let texto = f.por_gravar.is_none() && f.nota.texto != nova.texto;
        if texto {
            f.nota.texto = nova.texto;
        }
        let (cor, lugar) = (f.nota.cor != nova.cor, f.nota.lugar != nova.lugar);
        (f.nota.cor, f.nota.lugar) = (nova.cor, nova.lugar);
        (texto, cor, lugar)
    }) else {
        return;
    };
    if cor {
        editor::colorir(&nova.id, nova.cor);
    }
    if lugar {
        trocar_de_lugar(hwnd, &nova.id, nova.lugar);
    }
    if texto || cor || lugar {
        redesenhar(hwnd);
    }
}

fn trocar_de_lugar(hwnd: HWND, id: &str, lugar: Lugar) {
    editor::largar(id);
    let onde = if lugar == Lugar::Tela { HWND_TOPMOST } else { HWND_NOTOPMOST };
    unsafe {
        let modo = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOSENDCHANGING;
        let _ = SetWindowPos(hwnd, Some(onde), 0, 0, 0, 0, modo);
        if lugar == Lugar::Area {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
    }
    dicas(hwnd);
    super::arrumar();
}

/// O editor fechou: o papel volta a mostrar o texto.
pub fn terminou(id: &str, texto: String, por_gravar: Option<String>, primeira: i32) {
    let Some(hwnd) = de_id(id) else { return };
    com(hwnd, |f| {
        f.nota.texto = texto;
        f.por_gravar = por_gravar;
        f.medida.primeira = primeira;
    });
    redesenhar(hwnd);
}

/// O texto que não tinha sido gravado agora foi.
pub fn gravou(id: &str, texto: String) {
    if let Some(hwnd) = de_id(id) {
        com(hwnd, |f| (f.nota.texto, f.por_gravar) = (texto, None));
        redesenhar(hwnd);
    }
}

/// O texto do editor pode ter rolado ou mudado de tamanho.
pub fn rolou() {
    let Some(id) = editor::aberto() else { return };
    let (Some(hwnd), Some(agora)) = (de_id(&id), editor::medida(&id)) else { return };
    if com(hwnd, |f| f.medida != agora && (f.medida.rolagem().is_some() || agora.rolagem().is_some()))
        == Some(true)
    {
        redesenhar(hwnd);
    }
}

/// As telas mudaram: quem ficou de fora entra, e quem tinha entrado volta para onde estava.
pub fn acomodar() {
    let uteis = uteis();
    for folha in todas() {
        let Some(canto) = folha.nota.canto else { continue };
        let mut nova = Folha { canto, ..folha.clone() };
        nova.canto = caber(canto, em_pixels(nova.tamanho, nova.escala), nova.escala, &uteis);
        nova.escala = escala_em(nova.pino());
        nova.canto = caber(canto, em_pixels(nova.tamanho, nova.escala), nova.escala, &uteis);
        if (nova.canto, nova.escala) != (folha.canto, folha.escala) {
            com(folha.hwnd, |f| (f.canto, f.escala) = (nova.canto, nova.escala));
            redesenhar(folha.hwnd);
            dicas(folha.hwnd);
            levar_editor(folha.hwnd);
        }
    }
}

/// Sai da frente de vídeos e jogos em tela cheia, e volta depois.
pub fn dar_passagem(cheias: &[RECT]) {
    for folha in todas().iter().filter(|f| f.nota.lugar == Lugar::Tela) {
        let esconder = folha.monitor().is_some_and(|m| cheias.contains(&m));
        unsafe {
            if esconder == IsWindowVisible(folha.hwnd).as_bool() {
                if esconder {
                    editor::largar(&folha.nota.id);
                }
                // Volta na mesma altura: as cenas do Pingo com o computador parado passam por cima.
                let altura = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSENDCHANGING;
                let ver = if esconder { SWP_HIDEWINDOW } else { SWP_SHOWWINDOW };
                let _ = SetWindowPos(folha.hwnd, None, 0, 0, 0, 0, altura | ver);
            }
        }
    }
}

fn levar_editor(hwnd: HWND) {
    if let Some(folha) = com(hwnd, |f| f.clone()) {
        let fontes = fontes(folha.escala);
        editor::acompanhar(&folha.nota.id, folha.texto_na_tela(), fontes.recado, fontes.linha);
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_WINDOWPOSCHANGING => {
            // Na área de trabalho, nada a traz para a frente das janelas.
            if unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 == 0 {
                // SAFETY: nesta mensagem, `lparam` aponta para a posição que o Windows vai usar.
                unsafe { (*(lparam.0 as *mut WINDOWPOS)).flags |= SWP_NOZORDER };
            }
        }
        WM_MOUSEMOVE => moveu(hwnd, lparam),
        WM_MOUSELEAVE => focar(hwnd, None),
        WM_LBUTTONDOWN => apertou(hwnd, lparam),
        WM_LBUTTONUP => {
            let gesto = soltou(hwnd);
            unsafe {
                let _ = ReleaseCapture();
            }
            if let Some(Gesto::Arrastar { parte, andou: false, .. }) = gesto {
                clicou(hwnd, parte);
            }
        }
        // Outra janela tomou o mouse no meio do arrasto.
        WM_CAPTURECHANGED => {
            soltou(hwnd);
        }
        WM_MOUSEWHEEL => {
            let linhas = -((wparam.0 >> 16) as i16 as i32) * 3 / 120;
            let mudou = com(hwnd, |f| {
                let m = &mut f.medida;
                let nova = (m.primeira + linhas).min(m.linhas - m.visiveis).max(0);
                std::mem::replace(&mut m.primeira, nova) != nova
            });
            if mudou == Some(true) {
                redesenhar(hwnd);
            }
        }
        WM_RBUTTONUP => {
            if let Some(folha) = com(hwnd, |f| f.clone()) {
                editor::largar(&folha.nota.id);
                menu::abrir(folha.nota.id, folha.nota.lugar, folha.nota.cor, ponteiro());
            }
        }
        WM_SETCURSOR => {
            let parte = com(hwnd, |f| {
                let (p, m) = (ponteiro(), f.margem());
                let (x, y) = (p.x - f.canto.0 + m, p.y - f.canto.1 + m);
                f.parte_em(LPARAM((x & 0xFFFF | y << 16) as isize))
            });
            let cursor = match parte {
                Some(Parte::Texto) => IDC_IBEAM,
                Some(Parte::Faixa) => IDC_SIZEALL,
                Some(Parte::Alca) => IDC_SIZENWSE,
                Some(Parte::Fora) | None => IDC_ARROW,
                Some(_) => IDC_HAND,
            };
            unsafe { SetCursor(LoadCursorW(None, cursor).ok()) };
            return LRESULT(1);
        }
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

fn focar(hwnd: HWND, foco: Option<Parte>) {
    // Só os botões mudam de cara; passear pelo texto não redesenha nada.
    let aceso = |f: Option<Parte>| {
        f.map(|p| if matches!(p, Parte::Cor(_) | Parte::Alfinete | Parte::Tirar) { p } else { Parte::Faixa })
    };
    let foco = aceso(foco);
    let mudou = com(hwnd, |f| std::mem::replace(&mut f.foco, foco) != foco);
    if mudou == Some(true) {
        redesenhar(hwnd);
    }
}

fn moveu(hwnd: HWND, lparam: LPARAM) {
    let Some(folha) = com(hwnd, |f| f.clone()) else { return };
    let mouse = ponteiro();
    match folha.gesto {
        None => {
            if folha.foco.is_none() {
                let mut aviso = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                unsafe {
                    let _ = TrackMouseEvent(&mut aviso);
                }
            }
            let parte = folha.parte_em(lparam);
            focar(hwnd, (parte != Parte::Fora).then_some(parte));
        }
        Some(Gesto::Arrastar { de, pega, parte, andou }) => {
            if !andou && (mouse.x - de.x).abs().max((mouse.y - de.y).abs()) < FIRME {
                return;
            }
            let mut nova = Folha { canto: (mouse.x - pega.0, mouse.y - pega.1), ..folha.clone() };
            let escala = escala_em(nova.pino());
            if escala != folha.escala {
                // Em outro monitor o papel muda de tamanho, mas não escapa do mouse.
                let pega = em_pixels(pega, escala / folha.escala);
                nova = Folha { canto: (mouse.x - pega.0, mouse.y - pega.1), escala, ..nova };
                com(hwnd, |f| f.gesto = Some(Gesto::Arrastar { de, pega, parte, andou: true }));
            } else {
                com(hwnd, |f| f.gesto = Some(Gesto::Arrastar { de, pega, parte, andou: true }));
            }
            com(hwnd, |f| (f.canto, f.escala) = (nova.canto, nova.escala));
            if escala != folha.escala {
                redesenhar(hwnd);
            } else {
                let (x, y) = (nova.canto.0 - nova.margem(), nova.canto.1 - nova.margem());
                unsafe {
                    let modo = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
                    let _ = SetWindowPos(hwnd, None, x, y, 0, 0, modo);
                }
            }
            levar_editor(hwnd);
        }
        Some(Gesto::Esticar { de, tamanho }) => {
            let mais = |agora: i32, antes: i32| ((agora - antes) as f64 / folha.escala).round() as i32;
            let l = (tamanho.0 + mais(mouse.x, de.x)).clamp(MENOR.0, MAIOR.0);
            let a = (tamanho.1 + mais(mouse.y, de.y)).clamp(MENOR.1, MAIOR.1);
            if (l, a) != folha.tamanho {
                com(hwnd, |f| f.tamanho = (l, a));
                levar_editor(hwnd);
                redesenhar(hwnd);
            }
        }
    }
}

fn apertou(hwnd: HWND, lparam: LPARAM) {
    let Some(folha) = com(hwnd, |f| f.clone()) else { return };
    let mouse = ponteiro();
    let gesto = match folha.parte_em(lparam) {
        Parte::Fora => return,
        Parte::Texto => return escrever(folha, mouse),
        Parte::Alca => Gesto::Esticar { de: mouse, tamanho: folha.tamanho },
        parte => {
            let pega = (mouse.x - folha.canto.0, mouse.y - folha.canto.1);
            Gesto::Arrastar { de: mouse, pega, parte, andou: false }
        }
    };
    com(hwnd, |f| f.gesto = Some(gesto));
    unsafe { SetCapture(hwnd) };
}

fn escrever(folha: Folha, clique: POINT) {
    let fontes = fontes(folha.escala);
    let pedido = editor::Abertura {
        papel: folha.hwnd,
        id: &folha.nota.id,
        texto: &folha.nota.texto,
        cor: folha.nota.cor,
        fixa: folha.nota.lugar == Lugar::Tela,
        onde: folha.texto_na_tela(),
        fonte: fontes.recado,
        linha: fontes.linha,
        primeira: folha.medida.primeira,
    };
    editor::abrir(pedido, clique);
}

/// Termina o arrasto e guarda onde o papel ficou.
fn soltou(hwnd: HWND) -> Option<Gesto> {
    let (gesto, folha) = com(hwnd, |f| {
        let gesto = f.gesto.take()?;
        if !matches!(gesto, Gesto::Arrastar { andou: false, .. }) {
            (f.nota.canto, f.nota.tamanho) = (Some(f.canto), Some(f.tamanho));
        }
        Some((gesto, f.clone()))
    })??;
    if !matches!(gesto, Gesto::Arrastar { andou: false, .. }) {
        super::guardar_posicao(&folha.nota.id, folha.canto, folha.tamanho);
        dicas(hwnd);
        super::arrumar();
    }
    Some(gesto)
}

fn clicou(hwnd: HWND, parte: Parte) {
    let Some(nota) = com(hwnd, |f| f.nota.clone()) else { return };
    let acao = match parte {
        Parte::Cor(cor) => Acao::Cor(cor),
        Parte::Alfinete if nota.lugar == Lugar::Tela => Acao::Lugar(Lugar::Area),
        Parte::Alfinete => Acao::Lugar(Lugar::Tela),
        Parte::Tirar => Acao::Lugar(Lugar::App),
        _ => return,
    };
    super::agir(&nota.id, acao);
}

#[cfg(test)]
mod testes {
    use super::super::Cor;
    use super::*;

    const TELA: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
    const OUTRA: RECT = RECT { left: -2560, top: -200, right: 0, bottom: 1200 };

    fn exemplo(texto: &str, cor: Cor, escala: f64, foco: Option<Parte>) -> Folha {
        let nota = Nota {
            id: "n".into(),
            texto: texto.into(),
            lugar: Lugar::Tela,
            cor,
            canto: Some((0, 0)),
            tamanho: Some(TAMANHO),
        };
        let medida = Medida { linhas: 1, visiveis: 1, primeira: 0 };
        let hwnd = HWND::default();
        Folha {
            hwnd,
            nota,
            canto: (0, 0),
            tamanho: TAMANHO,
            escala,
            medida,
            foco,
            gesto: None,
            por_gravar: None,
        }
    }

    #[test]
    fn texto_aparece_no_papel_e_o_comprido_rola() {
        let limpo = |folha: &Folha| {
            let (mut tela, medida) = pintar(folha, None).unwrap();
            let r = folha.texto();
            let [r_, g, b] = folha.nota.cor.cores().papel;
            let mut tinta = 0;
            for y in r.top as usize..r.bottom as usize {
                for x in r.left as usize..r.right as usize {
                    let i = (y * tela.largura + x) * 4;
                    let p = &tela.pixels()[i..i + 4];
                    assert_eq!(p[3], 255);
                    tinta += (p[..3] != [b, g, r_]) as usize;
                }
            }
            (tinta, medida)
        };
        let (curto, medida) = limpo(&exemplo("ligar para o João", Cor::Rosa, 1.0, None));
        assert!(curto > 200 && medida.rolagem().is_none(), "{curto} {medida:?}");
        let mut longo = exemplo(&"uma linha de texto\n".repeat(40), Cor::Azul, 1.5, None);
        let (_, medida) = limpo(&longo);
        assert_eq!((medida.linhas, medida.primeira), (41, 0));
        assert!((4..10).contains(&medida.visiveis));
        longo.medida = Medida { primeira: 500, ..medida };
        // Rolar demais para no fim do texto.
        assert_eq!(limpo(&longo).1.primeira, 41 - medida.visiveis);
    }

    /// Desenha sem abrir janela. `PINGO_FOTOS` é a pasta de destino.
    #[test]
    #[ignore = "só para ver como ficou"]
    fn fotos() {
        let pasta = std::path::PathBuf::from(std::env::var("PINGO_FOTOS").unwrap());
        let textos = [
            "Ligar para o João\nàs 15h",
            "Mercado:\n- leite\n- pão\n- café\n- açúcar",
            "",
            "Ideia: fazer um bolo de cenoura com cobertura de chocolate no domingo, chamar a família toda e \
             não esquecer das velas, dos pratinhos e do refrigerante. Levar também o jogo de cartas.",
            "Senha do wi-fi da vó:\nperguntar para ela",
            "Regar as plantas",
        ];
        for (i, (cor, texto)) in Cor::TODAS.into_iter().zip(textos).enumerate() {
            for (nome, escala, foco) in [
                ("", 1.0, None),
                (
                    "-mouse",
                    1.0,
                    Some([Parte::Cor(Cor::Azul), Parte::Alfinete, Parte::Tirar, Parte::Faixa][i % 4]),
                ),
                ("-150", 1.5, Some(Parte::Faixa)),
            ] {
                let (mut tela, _) = pintar(&exemplo(texto, cor, escala, foco), None).unwrap();
                tela.salvar(&pasta.join(format!("papel{i}{nome}.bmp")));
            }
        }
        menu::foto(&pasta.join("menu.bmp"));
        super::super::criar::fotos(&pasta);
    }

    #[test]
    fn papel_perdido_volta_para_dentro_e_o_visivel_nao_se_mexe() {
        let caber = |canto, telas: &[RECT]| caber(canto, (230, 230), 1.0, telas);
        assert_eq!(caber((100, 100), &[TELA]), (100, 100));
        // Pela metade na beirada ainda dá para pegar.
        assert_eq!(caber((1800, 1000), &[TELA]), (1800, 1000));
        assert_eq!(caber((-1500, 300), &[TELA, OUTRA]), (-1500, 300));
        // O monitor da esquerda foi desligado.
        assert_eq!(caber((-1500, 300), &[TELA]), (0, 300));
        assert_eq!(caber((5000, 5000), &[TELA, OUTRA]), (1690, 810));
        // A faixa escondida em cima não dá para pegar, mesmo com o resto à vista.
        assert_eq!(caber((300, -40), &[TELA]), (300, 0));
        assert_eq!(caber((300, 1035), &[TELA]), (300, 810));
        assert_eq!(caber((7, 7), &[]), (7, 7));
    }

    #[test]
    fn papeis_novos_nao_cobrem_os_outros() {
        let mut ocupados: Vec<RECT> = Vec::new();
        for i in 0..40 {
            let (x, y) = vaga(TELA, (230, 230), 14, &ocupados);
            let novo = RECT { left: x, top: y, right: x + 230, bottom: y + 230 };
            assert!(x >= 0 && y >= 0 && novo.right <= 1920 && novo.bottom <= 1040, "{i}");
            let cobre = |o: &RECT| {
                novo.left < o.right && o.left < novo.right && novo.top < o.bottom && o.top < novo.bottom
            };
            // Quatro por coluna, sete colunas.
            assert_eq!(ocupados.iter().any(cobre), i >= 28, "{i}");
            ocupados.push(novo);
        }
        // Em uma tela menor que o papel, encosta na borda.
        let minima = RECT { right: 200, bottom: 100, ..TELA };
        assert_eq!(vaga(minima, (230, 230), 14, &[]).0, 0);
    }
}
