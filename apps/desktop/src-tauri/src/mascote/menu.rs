//! O menu do Pingo: um painel desenhado por nós, aberto pelo botão direito nele ou pelo
//! ícone ao lado do relógio.
//!
//! Comportamento e tamanho mudam na hora e o painel continua aberto. Ele fecha ao clicar
//! fora, com Esc ou depois de uma ação. As setas e o Enter também funcionam.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CLEARTYPE_NATURAL_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET, DRAW_TEXT_FORMAT,
    DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW,
    FONT_QUALITY, GdiFlush, GetMonitorInfoW, HFONT, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextCharacterExtra, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_DOWN, VK_ESCAPE, VK_LBUTTON, VK_LEFT, VK_RBUTTON, VK_RETURN, VK_RIGHT,
    VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetForegroundWindow, IDC_ARROW,
    LoadCursorW, PostMessageW, RegisterClassW, SW_SHOW, SetForegroundWindow, SetTimer, ShowWindow,
    WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_KEYDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, Result, w};

use super::ajustes::{Ajustes, Tamanho};
use super::estado::Modo;
use super::sprites::{self, cores_rgb};
use super::tela::Tela;
use crate::comandos::Comando;
use crate::painel::Aba;

/// Avisa a janela do Pingo que há uma escolha em `escolhida`.
pub const MSG_ESCOLHA: u32 = WM_APP + 2;

/// O que o menu está mostrando. Sempre abre na principal.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pagina {
    Principal,
    Comandos,
    Desligar,
    Brincar,
    Dev,
    Ajustes,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Escolha {
    Pagina(Pagina),
    Comando(Comando),
    Abrir(Aba),
    /// Escrever uma nota sem abrir o painel.
    CriarNota,
    /// Liga ou desliga o Pomodoro.
    Pomodoro(bool),
    Modo(Modo),
    Tamanho(Tamanho),
    Brincar(bool),
    /// Atender quando a pessoa disser "ei Pingo".
    Escutar(bool),
    /// Dizer em voz alta.
    Falar(bool),
    /// Avisar que o computador está no limite.
    Vigiar(bool),
    /// Atender os comandos úteis.
    Comandos(bool),
    /// Programar junto quando há um editor de código aberto.
    Programador(bool),
    /// Bagunçar a tela quando ninguém está usando.
    Ausencia(bool),
    /// Contar como está o dia, uma vez por dia.
    BomDia(bool),
    /// Abrir junto com o Windows.
    Inicio(bool),
    Atualizar,
    Esconder(bool),
    Fechar,
}

impl Escolha {
    /// Ajustes deixam o menu aberto, para ver o resultado e trocar de novo.
    fn mantem_aberto(self) -> bool {
        matches!(
            self,
            Escolha::Modo(_)
                | Escolha::Tamanho(_)
                | Escolha::Brincar(_)
                | Escolha::Falar(_)
                | Escolha::Vigiar(_)
                | Escolha::Comandos(_)
                | Escolha::Programador(_)
                | Escolha::Ausencia(_)
                | Escolha::BomDia(_)
                | Escolha::Inicio(_)
                | Escolha::Pomodoro(_)
        )
    }
}

/// O que o menu mostra.
#[derive(Clone, PartialEq, Debug)]
pub struct Vista {
    pub ajustes: Ajustes,
    pub escondido: bool,
    /// Abre junto com o Windows.
    pub inicio: bool,
    /// A fase e o tempo que falta, se ele estiver ligado.
    pub pomodoro: Option<String>,
    pub escutando: bool,
    /// Há uma versão nova para instalar.
    pub novidade: bool,
    /// Uma linha abaixo do nome, sobre o computador.
    pub resumo: String,
}

// Medidas em pixels a 100% de escala.
const SOMBRA: f64 = 18.0;
const LARGURA: f64 = 268.0;
const TOPO: f64 = 80.0;
const LINHA: f64 = 38.0;
const TITULO: f64 = 28.0;
const TAMANHOS_ALTURA: f64 = 66.0;
const BORDA: f64 = 10.0;
const RAIO: f64 = 16.0;
/// O espaço da chave que liga o Pomodoro, no fim da linha dele.
const CHAVE: f64 = 54.0;

pub type Cor = [u8; 3];
pub const FUNDO_ALTO: Cor = [49, 32, 89];
pub const FUNDO_BAIXO: Cor = [24, 17, 46];
pub const CONTORNO: Cor = [118, 82, 206];
pub const ROXO: Cor = [124, 58, 237];
pub const TEXTO: Cor = [245, 242, 255];
pub const TEXTO_FRACO: Cor = [183, 170, 222];
const AZUL: Cor = [96, 205, 255];
const VERMELHO: Cor = [225, 62, 96];

const RELOGIO: usize = 1;
/// Milissegundos entre os quadros da linha de luz.
const RELOGIO_MS: u32 = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub l: f64,
    pub a: f64,
}

impl Area {
    pub fn contem(&self, x: f64, y: f64) -> bool {
        (self.x..self.x + self.l).contains(&x) && (self.y..self.y + self.a).contains(&y)
    }

    pub fn encolher(&self, dx: f64, dy: f64) -> Area {
        Area { x: self.x + dx, y: self.y + dy, l: self.l - 2.0 * dx, a: self.a - 2.0 * dy }
    }
}

struct Item {
    area: Area,
    texto: &'static str,
    /// Desenho da fonte de ícones do Windows. Os tamanhos usam o rosto do Pingo.
    icone: &'static str,
    marcado: bool,
    escolha: Escolha,
}

struct Desenho {
    altura: f64,
    itens: Vec<Item>,
    titulos: Vec<(f64, &'static str)>,
    divisoria: f64,
}

/// Coloca tudo no lugar. As posições já contam a folga da sombra.
fn montar(vista: &Vista, pagina: Pagina) -> Desenho {
    match pagina {
        Pagina::Principal => principal(vista),
        Pagina::Comandos => lista(
            "COMANDOS",
            &[
                ("Limpar o cache", "\u{E74D}", false, Escolha::Comando(Comando::Cache)),
                ("Limpar o DNS", "\u{E774}", false, Escolha::Comando(Comando::Dns)),
                ("Esvaziar a lixeira", "\u{E107}", false, Escolha::Comando(Comando::Lixeira)),
                ("Como está o computador", "\u{E9D9}", false, Escolha::Comando(Comando::Estado)),
                ("Gerenciador de Tarefas", "\u{E9F5}", false, Escolha::Comando(Comando::Gerenciador)),
                ("Bloquear a tela", "\u{E72E}", false, Escolha::Comando(Comando::Bloquear)),
                ("Abracadabra", "\u{E734}", false, Escolha::Comando(Comando::Abracadabra)),
                ("Hackear (de mentira)", "\u{E7F4}", false, Escolha::Comando(Comando::Hackear)),
                ("Para quem programa…", "\u{E943}", false, Escolha::Pagina(Pagina::Dev)),
                ("Brincar agora…", "\u{E7FC}", false, Escolha::Pagina(Pagina::Brincar)),
                ("Desligar daqui a…", "\u{E823}", false, Escolha::Pagina(Pagina::Desligar)),
            ],
        ),
        Pagina::Brincar => lista(
            "BRINCAR AGORA",
            &[
                ("Estourar bolhas", "\u{EA3A}", false, Escolha::Comando(Comando::Bolhas)),
                ("Bater bola", "\u{E805}", false, Escolha::Comando(Comando::Bola)),
                ("Pegar o aviãozinho", "\u{E709}", false, Escolha::Comando(Comando::Aviao)),
                ("Pega-pega", "\u{E7C9}", false, Escolha::Comando(Comando::PegaPega)),
                ("Pescar o ponteiro", "\u{E8B0}", false, Escolha::Comando(Comando::Pescaria)),
                ("Chutar o ponteiro", "\u{E8AD}", false, Escolha::Comando(Comando::Chute)),
                ("Surfar em uma janela", "\u{E8A7}", false, Escolha::Comando(Comando::Surfe)),
                ("Pular em uma janela", "\u{E74A}", false, Escolha::Comando(Comando::CamaElastica)),
                ("Dar uma cabeçada", "\u{E945}", false, Escolha::Comando(Comando::Cabecada)),
                ("Contar uma piada", "\u{E76E}", false, Escolha::Comando(Comando::Piada)),
                ("Dançar", "\u{E8D6}", false, Escolha::Comando(Comando::Danca)),
                ("Tocar guitarra", "\u{E767}", false, Escolha::Comando(Comando::Guitarra)),
                ("Tirar uma selfie", "\u{E722}", false, Escolha::Comando(Comando::Selfie)),
                ("Fazer malabarismo", "\u{E734}", false, Escolha::Comando(Comando::Malabarismo)),
            ],
        ),
        Pagina::Dev => lista(
            "PARA QUEM PROGRAMA",
            &[
                ("Explicar o erro copiado", "\u{E9CE}", false, Escolha::Comando(Comando::Erro)),
                ("Resumo para a daily", "\u{E8C8}", false, Escolha::Comando(Comando::Daily)),
                ("O que falta commitar", "\u{E74E}", false, Escolha::Comando(Comando::Commits)),
                ("Posso fazer deploy?", "\u{E7B5}", false, Escolha::Comando(Comando::Deploy)),
                ("Simular deploy na sexta", "\u{E7BA}", false, Escolha::Comando(Comando::Sexta)),
                ("Quem está na 3000?", "\u{E968}", false, Escolha::Comando(Comando::Porta { numero: 3000 })),
                ("Abrir a aba Dev", "\u{E713}", false, Escolha::Abrir(Aba::Dev)),
            ],
        ),
        Pagina::Desligar => {
            let em = |minutos: u32| Escolha::Comando(Comando::Desligar { segundos: minutos * 60 });
            lista(
                "DESLIGAR DAQUI A",
                &[
                    ("15 minutos", "\u{E823}", false, em(15)),
                    ("30 minutos", "\u{E823}", false, em(30)),
                    ("1 hora", "\u{E823}", false, em(60)),
                    ("1 hora e meia", "\u{E823}", false, em(90)),
                    ("2 horas", "\u{E823}", false, em(120)),
                    ("Cancelar o desligamento", "\u{E711}", false, Escolha::Comando(Comando::NaoDesligar)),
                ],
            )
        }
        Pagina::Ajustes => {
            let Ajustes { brincar, falar, vigiar, comandos, programador, ausencia, bom_dia, .. } =
                vista.ajustes;
            let (escutando, inicio) = (vista.escutando, vista.inicio);
            lista(
                "AJUSTES",
                &[
                    ("Brincar comigo", "\u{E7FC}", brincar, Escolha::Brincar(!brincar)),
                    ("Escutar “ei Pingo”", "\u{E720}", escutando, Escolha::Escutar(!escutando)),
                    ("Falar em voz alta", "\u{E767}", falar, Escolha::Falar(!falar)),
                    ("Bom dia e boa noite", "\u{E706}", bom_dia, Escolha::BomDia(!bom_dia)),
                    ("Avisar do computador", "\u{E9D9}", vigiar, Escolha::Vigiar(!vigiar)),
                    ("Aceitar comandos", "\u{E756}", comandos, Escolha::Comandos(!comandos)),
                    ("Programar comigo", "\u{E943}", programador, Escolha::Programador(!programador)),
                    ("Bagunça quando eu saio", "\u{E771}", ausencia, Escolha::Ausencia(!ausencia)),
                    ("Conversar com a IA…", "\u{E8BD}", false, Escolha::Abrir(Aba::Conversa)),
                    ("Sites, espaço e roupa…", "\u{E977}", false, Escolha::Abrir(Aba::Pc)),
                    ("Abrir com o Windows", "\u{E7B5}", inicio, Escolha::Inicio(!inicio)),
                ],
            )
        }
    }
}

/// Uma página com um item por linha e a volta no fim.
fn lista(titulo: &'static str, linhas: &[(&'static str, &'static str, bool, Escolha)]) -> Desenho {
    let mut y = SOMBRA + TOPO + 6.0;
    let titulos = vec![(y, titulo)];
    y += TITULO;
    let linha = |y| Area { x: SOMBRA + BORDA, y, l: LARGURA - 2.0 * BORDA, a: LINHA };
    let mut itens = Vec::new();
    for &(texto, icone, marcado, escolha) in linhas {
        itens.push(Item { area: linha(y), texto, icone, marcado, escolha });
        y += LINHA;
    }
    y += 8.0;
    let divisoria = y;
    y += 8.0;
    let escolha = Escolha::Pagina(Pagina::Principal);
    itens.push(Item { area: linha(y), texto: "Voltar", icone: "\u{E72B}", marcado: false, escolha });
    Desenho { altura: y + LINHA + BORDA + SOMBRA, itens, titulos, divisoria }
}

fn principal(vista: &Vista) -> Desenho {
    let esquerda = SOMBRA + BORDA;
    let util = LARGURA - 2.0 * BORDA;
    let mut itens = Vec::new();
    let mut titulos = Vec::new();
    let mut y = SOMBRA + TOPO + 6.0;

    titulos.push((y, "ABRIR"));
    y += TITULO;
    for (texto, icone, aba) in [
        ("Minhas listas", "\u{E8FD}", Aba::Listas),
        ("Agenda", "\u{E787}", Aba::Agenda),
        ("Pomodoro", "\u{E916}", Aba::Pomodoro),
    ] {
        let area = Area { x: esquerda, y, l: util, a: LINHA };
        let l = if aba == Aba::Pomodoro { util - CHAVE } else { util };
        let area = Area { l, ..area };
        itens.push(Item { area, texto, icone, marcado: false, escolha: Escolha::Abrir(aba) });
        y += LINHA;
    }
    let ligado = vista.pomodoro.is_some();
    itens.push(Item {
        area: Area { x: esquerda + util - CHAVE, y: y - LINHA, l: CHAVE, a: LINHA },
        texto: "",
        icone: "",
        marcado: ligado,
        escolha: Escolha::Pomodoro(!ligado),
    });
    itens.push(Item {
        area: Area { x: esquerda, y, l: util, a: LINHA },
        texto: "Criar nota",
        icone: "\u{E70B}",
        marcado: false,
        escolha: Escolha::CriarNota,
    });
    y += LINHA;

    y += 4.0;
    titulos.push((y, "COMPORTAMENTO"));
    y += TITULO;
    for (texto, icone, modo) in [
        ("Passear pela tela", "\u{E805}", Modo::Passear),
        ("Ficar parado onde está", "\u{E718}", Modo::Parado),
        ("Ficar no cantinho", "\u{E80F}", Modo::Cantinho),
    ] {
        let area = Area { x: esquerda, y, l: util, a: LINHA };
        let marcado = vista.ajustes.modo == modo;
        itens.push(Item { area, texto, icone, marcado, escolha: Escolha::Modo(modo) });
        y += LINHA;
    }

    y += 4.0;
    titulos.push((y, "TAMANHO"));
    y += TITULO;
    let tamanhos = [
        ("Mini", Tamanho::Mini),
        ("P", Tamanho::Pequeno),
        ("M", Tamanho::Medio),
        ("G", Tamanho::Grande),
        ("GG", Tamanho::MuitoGrande),
    ];
    let passo = util / tamanhos.len() as f64;
    for (i, (texto, tamanho)) in tamanhos.into_iter().enumerate() {
        let area = Area { x: esquerda + i as f64 * passo, y, l: passo, a: TAMANHOS_ALTURA };
        let marcado = vista.ajustes.tamanho == tamanho;
        itens.push(Item { area, texto, icone: "", marcado, escolha: Escolha::Tamanho(tamanho) });
    }
    y += TAMANHOS_ALTURA + 8.0;

    let divisoria = y;
    y += 8.0;
    if vista.novidade {
        itens.push(Item {
            area: Area { x: esquerda, y, l: util, a: LINHA },
            texto: "Atualizar o Pingo",
            icone: "\u{E896}",
            marcado: false,
            escolha: Escolha::Atualizar,
        });
        y += LINHA;
    }
    let (texto, icone) = if vista.escondido { ("Mostrar", "\u{E7B3}") } else { ("Esconder", "\u{ED1A}") };
    for (texto, icone, escolha) in [
        ("Comandos", "\u{E756}", Escolha::Pagina(Pagina::Comandos)),
        ("Ajustes", "\u{E713}", Escolha::Pagina(Pagina::Ajustes)),
        (texto, icone, Escolha::Esconder(!vista.escondido)),
        ("Fechar o Pingo", "\u{E7E8}", Escolha::Fechar),
    ] {
        let area = Area { x: esquerda, y, l: util, a: LINHA };
        itens.push(Item { area, texto, icone, marcado: false, escolha });
        y += LINHA;
    }
    Desenho { altura: y + BORDA + SOMBRA, itens, titulos, divisoria }
}

/// Canto do painel: ao lado do mouse, sempre inteiro dentro da tela.
fn posicionar(mouse: POINT, tamanho: SIZE, folga: i32, util: RECT) -> POINT {
    let encaixar = |mouse: i32, tamanho: i32, inicio: i32, fim: i32| {
        // Abre para o outro lado do mouse se não couber.
        let canto = if mouse + tamanho - 2 * folga <= fim { mouse } else { mouse - tamanho + 2 * folga };
        canto.min(fim - tamanho + 2 * folga).max(inicio) - folga
    };
    POINT {
        x: encaixar(mouse.x, tamanho.cx, util.left, util.right),
        y: encaixar(mouse.y, tamanho.cy, util.top, util.bottom),
    }
}

/// Onde fica o alto do painel que mudou de altura: o fim dele não sai do lugar, porque é lá que
/// estão os itens que viram a página.
fn ao_redor(topo: i32, antes: i32, agora: i32, folga: i32, util: RECT) -> i32 {
    (topo + antes - agora).min(util.bottom - agora + folga).max(util.top - folga)
}

/// Uma fonte do Windows, com a altura em pixels. Quem pede deve apagar com `DeleteObject`.
pub fn fonte(altura: f64, peso: i32, nome: PCWSTR) -> HFONT {
    unsafe {
        CreateFontW(
            // Negativo: a altura é a da letra, sem as folgas da linha.
            -altura.round() as i32,
            0,
            0,
            0,
            peso,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            FONT_QUALITY(CLEARTYPE_NATURAL_QUALITY as u8),
            0,
            nome,
        )
    }
}

struct Fontes {
    nome: HFONT,
    texto: HFONT,
    miudo: HFONT,
    titulo: HFONT,
    icone: HFONT,
}

impl Fontes {
    fn novas(escala: f64) -> Fontes {
        let fonte = |altura: f64, peso, icones: bool| {
            fonte(altura * escala, peso, if icones { w!("Segoe MDL2 Assets") } else { w!("Segoe UI") })
        };
        Fontes {
            nome: fonte(20.0, 700, false),
            texto: fonte(14.0, 400, false),
            miudo: fonte(12.0, 400, false),
            titulo: fonte(11.0, 600, false),
            icone: fonte(16.0, 400, true),
        }
    }
}

impl Drop for Fontes {
    fn drop(&mut self) {
        for fonte in [self.nome, self.texto, self.miudo, self.titulo, self.icone] {
            unsafe {
                let _ = DeleteObject(fonte.into());
            }
        }
    }
}

struct Menu {
    hwnd: HWND,
    dono: HWND,
    /// Janela em que o usuário estava, para devolver o teclado a ela.
    antes: HWND,
    vista: Vista,
    pagina: Pagina,
    desenho: Desenho,
    escala: f64,
    canto: POINT,
    /// O monitor, sem a barra de tarefas.
    util: RECT,
    tela: Tela,
    /// O fundo fixo (sombra, cabeçalho, títulos): só muda ao trocar de página, não com o mouse.
    fundo: Vec<u8>,
    /// O painel pronto, sem a linha de luz, que muda a cada quadro.
    pronto: Vec<u8>,
    fontes: Fontes,
    foco: Option<usize>,
    foco_do_mouse: bool,
    /// Onde o mouse estava na última vez em que andou.
    mouse: POINT,
    inicio: Instant,
}

thread_local! {
    static MENU: RefCell<Option<Menu>> = const { RefCell::new(None) };
    static ESCOLHIDA: Cell<Option<Escolha>> = const { Cell::new(None) };
    static FECHOU: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn com_menu<T>(usar: impl FnOnce(&mut Menu) -> T) -> Option<T> {
    MENU.with(|menu| menu.try_borrow_mut().ok()?.as_mut().map(usar))
}

pub fn aberto() -> bool {
    MENU.with(|menu| menu.try_borrow().is_ok_and(|m| m.is_some()))
}

/// O clique na bandeja primeiro fecha o menu aberto, e só depois chega aqui.
pub fn acabou_de_fechar() -> bool {
    aberto() || FECHOU.get().is_some_and(|quando| quando.elapsed() < Duration::from_millis(400))
}

/// A escolha ainda não atendida.
pub fn escolhida() -> Option<Escolha> {
    ESCOLHIDA.take()
}

/// Abre o painel perto de `onde`. Se não for possível, nada acontece.
pub fn abrir(dono: HWND, onde: POINT, vista: Vista) {
    fechar(false);
    let antes = unsafe { GetForegroundWindow() };
    let Ok(menu) = (unsafe { criar(dono, antes, onde, vista) }) else { return };
    let hwnd = menu.hwnd;
    MENU.set(Some(menu));
    com_menu(|m| {
        m.refazer_tudo();
        m.mostrar();
    });
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        SetTimer(Some(hwnd), RELOGIO, RELOGIO_MS, None);
    }
}

/// Mostra o estado novo, se o painel estiver aberto.
pub fn atualizar(vista: Vista) {
    com_menu(|m| {
        if m.vista != vista {
            m.vista = vista;
            m.arrumar();
            m.refazer_tudo();
            m.mostrar();
        }
    });
}

fn fechar(devolver_teclado: bool) {
    // Sai do lugar antes de destruir: o Windows envia mensagens durante a destruição.
    let Some(menu) = MENU.with(|m| m.try_borrow_mut().ok()?.take()) else { return };
    FECHOU.set(Some(Instant::now()));
    unsafe {
        if devolver_teclado && GetForegroundWindow() == menu.hwnd {
            let _ = SetForegroundWindow(menu.antes);
        }
        let _ = DestroyWindow(menu.hwnd);
    }
}

fn tela(tamanho: SIZE) -> Result<Tela> {
    let tela = Tela::nova(tamanho.cx as usize, tamanho.cy as usize)?;
    unsafe { SetBkMode(tela.dc, TRANSPARENT) };
    Ok(tela)
}

unsafe fn criar(dono: HWND, antes: HWND, onde: POINT, vista: Vista) -> Result<Menu> {
    unsafe {
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("PingoMenu"),
            ..Default::default()
        };
        // Da segunda vez em diante a classe já existe, e isso não é problema.
        RegisterClassW(&classe);

        let monitor = MonitorFromPoint(onde, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetMonitorInfoW(monitor, &mut info).ok()?;
        let (mut dpi, mut dpi_y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
        let escala = dpi as f64 / 96.0;

        let desenho = montar(&vista, Pagina::Principal);
        let px = |v: f64| (v * escala).round() as i32;
        let tamanho = SIZE { cx: px(LARGURA + 2.0 * SOMBRA), cy: px(desenho.altura) };
        let tela = tela(tamanho)?;
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            classe.lpszClassName,
            w!("Menu do Pingo"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            Some(dono),
            None,
            Some(instancia),
            None,
        )?;
        Ok(Menu {
            hwnd,
            dono,
            antes,
            vista,
            pagina: Pagina::Principal,
            desenho,
            escala,
            util: info.rcWork,
            canto: posicionar(onde, tamanho, px(SOMBRA), info.rcWork),
            tela,
            fundo: Vec::new(),
            pronto: Vec::new(),
            fontes: Fontes::novas(escala),
            foco: None,
            foco_do_mouse: false,
            mouse: ponteiro(),
            inicio: Instant::now(),
        })
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ponto = || (lparam.0 as i16 as f64, (lparam.0 >> 16) as i16 as f64);
    match msg {
        WM_MOUSEMOVE => {
            com_menu(|m| m.mouse_moveu(ponto()));
        }
        WM_LBUTTONUP => {
            let escolha = com_menu(|m| m.item_em(ponto()).map(|i| m.desenho.itens[i].escolha));
            escolher(escolha.flatten());
        }
        WM_KEYDOWN => tecla(VIRTUAL_KEY(wparam.0 as u16)),
        WM_TIMER if com_menu(|m| m.clicou_fora()) == Some(true) => fechar(false),
        WM_TIMER => {
            com_menu(|m| m.animar());
        }
        WM_ACTIVATE if wparam.0 as u32 & 0xFFFF == WA_INACTIVE => fechar(false),
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

/// Onde o mouse está na tela.
fn ponteiro() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}

fn escolher(escolha: Option<Escolha>) {
    let Some(escolha) = escolha else { return };
    let Some(dono) = com_menu(|m| m.dono) else { return };
    if let Escolha::Pagina(pagina) = escolha {
        com_menu(|m| m.virar(pagina));
        return;
    }
    ESCOLHIDA.set(Some(escolha));
    if !escolha.mantem_aberto() {
        fechar(true);
    }
    unsafe {
        let _ = PostMessageW(Some(dono), MSG_ESCOLHA, WPARAM(0), LPARAM(0));
    }
}

fn tecla(tecla: VIRTUAL_KEY) {
    match tecla {
        VK_ESCAPE => fechar(true),
        VK_DOWN | VK_RIGHT | VK_TAB => {
            com_menu(|m| m.mover_foco(1));
        }
        VK_UP | VK_LEFT => {
            com_menu(|m| m.mover_foco(-1));
        }
        VK_RETURN | VK_SPACE => {
            escolher(com_menu(|m| m.foco.map(|i| m.desenho.itens[i].escolha)).flatten());
        }
        _ => {}
    }
}

impl Menu {
    fn virar(&mut self, pagina: Pagina) {
        self.pagina = pagina;
        self.arrumar();
        // Pelo teclado, já aponta para a primeira linha.
        self.foco = (!self.foco_do_mouse).then_some(0);
        self.refazer_tudo();
        self.mostrar();
    }

    /// Refaz o desenho e, se a altura mudou, troca de tamanho em volta do mouse.
    fn arrumar(&mut self) {
        self.desenho = montar(&self.vista, self.pagina);
        let altura = (self.desenho.altura * self.escala).round() as i32;
        if altura == self.tela.altura as i32 {
            return;
        }
        // Sem memória para a tela nova, fica a que havia: o que sobrar é cortado.
        let Ok(tela) = tela(SIZE { cx: self.tela.largura as i32, cy: altura }) else { return };
        let folga = (SOMBRA * self.escala).round() as i32;
        self.canto.y = ao_redor(self.canto.y, self.tela.altura as i32, altura, folga, self.util);
        self.tela = tela;
    }

    fn item_em(&self, (x, y): (f64, f64)) -> Option<usize> {
        let (x, y) = (x / self.escala, y / self.escala);
        self.desenho.itens.iter().position(|item| item.area.contem(x, y))
    }

    fn mouse_moveu(&mut self, onde: (f64, f64)) {
        // O Windows também avisa quando é o menu que muda embaixo de um mouse parado, e isso não
        // pode tirar a escolha de quem está usando o teclado.
        let agora = ponteiro();
        if !self.foco_do_mouse && agora == self.mouse {
            return;
        }
        self.mouse = agora;
        let item = self.item_em(onde);
        self.foco_do_mouse = true;
        self.focar(item);
    }

    fn mover_foco(&mut self, passo: isize) {
        let quantos = self.desenho.itens.len() as isize;
        let novo = match self.foco {
            Some(i) => (i as isize + passo).rem_euclid(quantos),
            None if passo > 0 => 0,
            None => quantos - 1,
        };
        self.foco_do_mouse = false;
        self.focar(Some(novo as usize));
    }

    fn focar(&mut self, item: Option<usize>) {
        if self.foco != item {
            self.foco = item;
            self.redesenhar();
            self.mostrar();
        }
    }

    fn mouse_dentro(&self) -> bool {
        let p = ponteiro();
        let (x, y) = ((p.x - self.canto.x) as f64 / self.escala, (p.y - self.canto.y) as f64 / self.escala);
        self.painel().contem(x, y)
    }

    /// Garante que o painel feche mesmo se o Windows não tiver dado o teclado a ele.
    fn clicou_fora(&self) -> bool {
        let apertado = |tecla: VIRTUAL_KEY| unsafe { GetAsyncKeyState(tecla.0 as i32) } < 0;
        // O botão que abriu o menu pode ainda estar apertado por um instante.
        self.inicio.elapsed() > Duration::from_millis(300)
            && (apertado(VK_LBUTTON) || apertado(VK_RBUTTON))
            && !self.mouse_dentro()
    }

    fn animar(&mut self) {
        if self.foco_do_mouse && self.foco.is_some() && !self.mouse_dentro() {
            self.foco = None;
            self.redesenhar();
        }
        self.mostrar();
    }

    fn painel(&self) -> Area {
        Area { x: SOMBRA, y: SOMBRA, l: LARGURA, a: self.desenho.altura - 2.0 * SOMBRA }
    }

    /// Refaz o fundo fixo — sombra, painel, cabeçalho, títulos e a linha divisória — e o guarda em
    /// `fundo`. Caro (a sombra é pixel a pixel), mas só roda ao abrir ou ao trocar de página, nunca
    /// quando o mouse passa pelas opções.
    fn montar_fundo(&mut self) {
        let painel = self.painel();
        let mut p = Pincel { tela: &mut self.tela, escala: self.escala };
        p.tela.pixels().fill(0);

        // Sombra: camadas quase invisíveis, cada uma um pouco menor que a anterior.
        for i in 0..SOMBRA as i32 - 2 {
            let sobra = SOMBRA - 2.0 - i as f64;
            let camada = painel.encolher(-sobra, -sobra);
            let camada = Area { y: camada.y + 4.0, a: camada.a - 4.0, ..camada };
            p.caixa(camada, RAIO + sobra, [0; 3], [0; 3], 0.022);
        }
        p.caixa(painel, RAIO, CONTORNO, ROXO, 1.0);
        p.caixa(painel.encolher(1.0, 1.0), RAIO - 1.0, FUNDO_ALTO, FUNDO_BAIXO, 1.0);

        // Cabeçalho.
        let rosto = Area { x: SOMBRA + 16.0, y: SOMBRA + 14.0, l: 52.0, a: 52.0 };
        p.caixa(rosto.encolher(-2.0, -2.0), 28.0, AZUL, ROXO, 1.0);
        p.caixa(rosto, 26.0, [150, 222, 255], [92, 108, 230], 1.0);
        p.rosto(rosto, true);
        let ao_lado = |y: f64, a: f64| Area { x: SOMBRA + 82.0, y: SOMBRA + y, l: 170.0, a };
        p.texto("Pingo", ao_lado(14.0, 28.0), self.fontes.nome, TEXTO, DT_LEFT);
        p.texto(&self.vista.resumo, ao_lado(42.0, 20.0), self.fontes.miudo, TEXTO_FRACO, DT_LEFT);

        // Só os títulos em maiúsculas precisam de respiro entre as letras.
        unsafe { SetTextCharacterExtra(p.tela.dc, self.escala.round() as i32) };
        for (y, titulo) in &self.desenho.titulos {
            let area = Area { x: SOMBRA + BORDA + 10.0, y: *y, l: 200.0, a: TITULO };
            p.texto(titulo, area, self.fontes.titulo, TEXTO_FRACO, DT_LEFT);
        }
        unsafe { SetTextCharacterExtra(p.tela.dc, 0) };
        let linha = Area { x: SOMBRA + 20.0, y: self.desenho.divisoria, l: LARGURA - 40.0, a: 1.0 };
        p.caixa(linha, 0.0, CONTORNO, CONTORNO, 0.45);

        self.fundo.clear();
        self.fundo.extend_from_slice(self.tela.pixels());
    }

    /// O fundo e, por cima, os itens. Ao abrir e ao trocar de página.
    fn refazer_tudo(&mut self) {
        self.montar_fundo();
        self.redesenhar();
    }

    /// Redesenha só os itens, sobre o fundo já pronto. É o caminho do mouse, por isso é barato:
    /// nada de sombra nem de rosto de novo.
    fn redesenhar(&mut self) {
        self.tela.pixels().copy_from_slice(&self.fundo);
        let mut p = Pincel { tela: &mut self.tela, escala: self.escala };

        for (i, item) in self.desenho.itens.iter().enumerate() {
            let focado = self.foco == Some(i);
            let fundo = item.area.encolher(2.0, 2.0);
            // Ligam e desligam à parte dos modos, por isso são chaves.
            if let Escolha::Pomodoro(_) = item.escolha {
                // Só a chave: o nome ao lado dela abre a aba.
                if focado {
                    p.caixa(fundo, 10.0, [255; 3], [255; 3], 0.13);
                }
                p.chave(item.area, item.marcado);
                continue;
            }
            let chave = matches!(
                item.escolha,
                Escolha::Brincar(_)
                    | Escolha::Escutar(_)
                    | Escolha::Falar(_)
                    | Escolha::Vigiar(_)
                    | Escolha::Comandos(_)
                    | Escolha::Programador(_)
                    | Escolha::Ausencia(_)
                    | Escolha::BomDia(_)
                    | Escolha::Inicio(_)
            );
            if item.marcado && !chave {
                p.caixa(fundo, 10.0, [139, 82, 246], [104, 44, 214], 1.0);
            }
            if focado {
                match item.escolha {
                    Escolha::Fechar => p.caixa(fundo, 10.0, VERMELHO, VERMELHO, 0.85),
                    _ => p.caixa(fundo, 10.0, [255; 3], [255; 3], 0.11),
                }
            }
            let forte = item.marcado && !chave || focado;
            if let Escolha::Tamanho(tamanho) = item.escolha {
                let lado = 17.0 + (tamanho.fator() - 0.5) * 18.0;
                let area = item.area;
                p.rosto(
                    Area { x: area.x + (area.l - lado) / 2.0, y: area.y + 44.0 - lado, l: lado, a: lado },
                    false,
                );
                let nome = Area { y: area.y + 43.0, a: 18.0, ..area };
                let cor = if forte { TEXTO } else { TEXTO_FRACO };
                p.texto(item.texto, nome, self.fontes.miudo, cor, DT_CENTER);
            } else {
                let cor = if forte { TEXTO } else { AZUL };
                let icone = Area { x: item.area.x + 8.0, l: 28.0, ..item.area };
                p.texto(item.icone, icone, self.fontes.icone, cor, DT_CENTER);
                let nome = Area { x: item.area.x + 44.0, l: item.area.l - 74.0, ..item.area };
                p.texto(item.texto, nome, self.fontes.texto, TEXTO, DT_LEFT);
                if let (Escolha::Abrir(Aba::Pomodoro), Some(tempo)) = (item.escolha, &self.vista.pomodoro) {
                    let fim = Area { x: nome.x + 68.0, l: item.area.l - 116.0, ..item.area };
                    p.texto(tempo, fim, self.fontes.miudo, AZUL, DT_RIGHT);
                }
                if chave {
                    p.chave(item.area, item.marcado);
                } else if item.marcado {
                    let marca = Area { x: item.area.x + item.area.l - 34.0, l: 24.0, ..item.area };
                    p.texto("\u{E73E}", marca, self.fontes.icone, TEXTO, DT_CENTER);
                }
            }
        }
        self.pronto.clear();
        self.pronto.extend_from_slice(self.tela.pixels());
    }

    /// Mostra o painel com a linha de luz do instante, nas cores do headset.
    fn mostrar(&mut self) {
        self.tela.pixels().copy_from_slice(&self.pronto);
        let cores = cores_rgb(self.inicio.elapsed().as_secs_f64() * 2.0);
        let px = |v: f64| (v * self.escala).round() as usize;
        let (inicio, fim) = (px(SOMBRA + 1.0), px(SOMBRA + LARGURA - 1.0));
        let (alto, baixo) = (px(SOMBRA + TOPO - 1.0), px(SOMBRA + TOPO + 1.0));
        let largura = self.tela.largura;
        let pixels = self.tela.pixels();
        for x in inicio..fim {
            let [r, g, b] = cor_da_luz(cores, (x - inicio) as f64 / (fim - inicio) as f64);
            for y in alto..baixo {
                pixels[(y * largura + x) * 4..][..4].copy_from_slice(&[b, g, r, 255]);
            }
        }
        let tamanho = SIZE { cx: self.tela.largura as i32, cy: self.tela.altura as i32 };
        self.tela.mostrar(self.hwnd, self.canto, tamanho);
    }
}

/// A cor neste ponto da linha de luz, de 0 a 1.
pub fn cor_da_luz(cores: [Cor; 3], ponto: f64) -> Cor {
    let onde = ponto * 3.0;
    let (a, b) = (cores[onde as usize % 3], cores[(onde as usize + 1) % 3]);
    [0, 1, 2].map(|c| (a[c] as f64 + (b[c] as f64 - a[c] as f64) * onde.fract()) as u8)
}

/// Desenha em uma tela, com medidas a 100% de escala.
pub struct Pincel<'a> {
    pub tela: &'a mut Tela,
    pub escala: f64,
}

impl Pincel<'_> {
    /// Retângulo de cantos redondos, com a cor mudando de cima para baixo.
    pub fn caixa(&mut self, area: Area, raio: f64, alto: Cor, baixo: Cor, opacidade: f64) {
        let e = self.escala;
        let (x0, y0, l, a) = (area.x * e, area.y * e, area.l * e, area.a * e);
        let raio = (raio * e).min(l / 2.0).min(a / 2.0);
        let (largura, altura) = (self.tela.largura, self.tela.altura);
        let pixels = self.tela.pixels();
        let ate = |v: f64, limite: usize| (v.max(0.0).ceil() as usize).min(limite);
        for y in y0.max(0.0) as usize..ate(y0 + a, altura) {
            let t = ((y as f64 - y0) / a).clamp(0.0, 1.0);
            let cor = [0, 1, 2].map(|c| alto[c] as f64 + (baixo[c] as f64 - alto[c] as f64) * t);
            for x in x0.max(0.0) as usize..ate(x0 + l, largura) {
                // Distância até a borda; no meio pixel dela, a cor entra pela metade.
                let dx = (x as f64 + 0.5 - x0 - l / 2.0).abs() - l / 2.0 + raio;
                let dy = (y as f64 + 0.5 - y0 - a / 2.0).abs() - a / 2.0 + raio;
                let fora = f64::hypot(dx.max(0.0), dy.max(0.0)) + dx.max(dy).min(0.0) - raio;
                let forca = (0.5 - fora).clamp(0.0, 1.0) * opacidade;
                if forca > 0.0 {
                    let [r, g, b] = cor.map(|v| v * forca);
                    sobrepor(&mut pixels[(y * largura + x) * 4..][..4], [b, g, r], forca);
                }
            }
        }
    }

    /// Chave de ligar e desligar, no fim da linha.
    pub fn chave(&mut self, linha: Area, ligada: bool) {
        let trilho =
            Area { x: linha.x + linha.l - 46.0, y: linha.y + (linha.a - 18.0) / 2.0, l: 34.0, a: 18.0 };
        let (alto, baixo) = if ligada { (AZUL, ROXO) } else { ([86, 70, 128], [70, 56, 108]) };
        self.caixa(trilho, 9.0, alto, baixo, 1.0);
        let x = trilho.x + if ligada { 18.0 } else { 2.0 };
        self.caixa(Area { x, y: trilho.y + 2.0, l: 14.0, a: 14.0 }, 7.0, [255; 3], [235, 230, 250], 1.0);
    }

    /// O rosto do Pingo, do ícone do programa. Em um círculo, as pontas são cortadas.
    fn rosto(&mut self, area: Area, circulo: bool) {
        static ROSTO: OnceLock<(sprites::Imagem, usize)> = OnceLock::new();
        let (imagem, altura) = ROSTO.get_or_init(|| {
            let icone = tauri::image::Image::from_bytes(include_bytes!("../../icons/128x128.png"))
                .expect("o ícone vai dentro do programa");
            let (largura, altura) = (icone.width() as usize, icone.height() as usize);
            (sprites::Imagem { largura, rgba: icone.rgba().to_vec() }, altura)
        });
        let e = self.escala;
        let lado = ((area.l * e).round() as usize).max(1);
        let (x0, y0) = ((area.x * e).round() as usize, (area.y * e).round() as usize);
        let mut reduzido = Vec::with_capacity(lado * lado * 4);
        imagem.reduzir((0, 0), (imagem.largura, *altura), (lado, lado), &mut reduzido);
        let largura = self.tela.largura;
        let pixels = self.tela.pixels();
        for (i, p) in reduzido.as_chunks::<4>().0.iter().enumerate() {
            let onde = ((y0 + i / lado) * largura + x0 + i % lado) * 4;
            let do_centro = |v: usize| v as f64 + 0.5 - lado as f64 / 2.0;
            let fora = f64::hypot(do_centro(i % lado), do_centro(i / lado)) - lado as f64 / 2.0;
            let recorte = if circulo { (0.5 - fora).clamp(0.0, 1.0) } else { 1.0 };
            let [r, g, b, alfa] = p.map(|v| v as f64 * recorte);
            sobrepor(&mut pixels[onde..][..4], [b, g, r], alfa / 255.0);
        }
    }

    pub fn texto(&mut self, texto: &str, area: Area, fonte: HFONT, cor: Cor, alinhar: DRAW_TEXT_FORMAT) {
        // Sem letras não há o que apontar, e o `DrawTextW` lê o endereço mesmo assim.
        if texto.is_empty() {
            return;
        }
        let px = |v: f64| (v * self.escala).round() as i32;
        let mut caixa = RECT {
            left: px(area.x),
            top: px(area.y),
            right: px(area.x + area.l),
            bottom: px(area.y + area.a),
        };
        let onde = caixa;
        let mut letras: Vec<u16> = texto.encode_utf16().collect();
        let [r, g, b] = cor.map(u32::from);
        unsafe {
            let anterior = SelectObject(self.tela.dc, fonte.into());
            SetTextColor(self.tela.dc, COLORREF(r | g << 8 | b << 16));
            let formato = alinhar | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
            DrawTextW(self.tela.dc, &mut letras, &mut caixa, formato);
            SelectObject(self.tela.dc, anterior);
            // Espera o Windows terminar antes de mexer nos mesmos pixels.
            let _ = GdiFlush();
        }
        // O texto do Windows apaga a transparência; todo texto fica sobre fundo opaco.
        let largura = self.tela.largura;
        for linha in self
            .tela
            .pixels()
            .chunks_exact_mut(largura * 4)
            .take(onde.bottom as usize)
            .skip(onde.top as usize)
        {
            for p in linha[onde.left as usize * 4..onde.right as usize * 4].as_chunks_mut::<4>().0 {
                p[3] = 255;
            }
        }
    }
}

/// Coloca uma cor, já multiplicada pela opacidade, por cima do pixel.
fn sobrepor(pixel: &mut [u8], cor: [f64; 3], opacidade: f64) {
    for (p, c) in pixel.iter_mut().zip([cor[0], cor[1], cor[2], opacidade * 255.0]) {
        *p = (*p as f64 * (1.0 - opacidade) + c).round().min(255.0) as u8;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn vista() -> Vista {
        Vista {
            ajustes: Ajustes::default(),
            escondido: false,
            inicio: false,
            pomodoro: None,
            escutando: false,
            novidade: false,
            resumo: "PC forte · 60 FPS".into(),
        }
    }

    #[test]
    fn itens_dentro_do_painel_e_sem_se_sobrepor() {
        for pagina in [
            Pagina::Principal,
            Pagina::Comandos,
            Pagina::Desligar,
            Pagina::Brincar,
            Pagina::Dev,
            Pagina::Ajustes,
        ] {
            sem_se_sobrepor(montar(&Vista { novidade: true, ..vista() }, pagina));
        }
    }

    fn sem_se_sobrepor(desenho: Desenho) {
        // Tem de caber em um notebook de 1366 por 768.
        assert!(desenho.altura - 2.0 * SOMBRA <= 728.0, "{}", desenho.altura);
        for (i, a) in desenho.itens.iter().enumerate() {
            assert!(a.area.x >= SOMBRA && a.area.x + a.area.l <= SOMBRA + LARGURA + 1e-6, "{}", a.texto);
            assert!(
                a.area.y >= SOMBRA + TOPO && a.area.y + a.area.a <= desenho.altura - SOMBRA,
                "{}",
                a.texto
            );
            for b in &desenho.itens[i + 1..] {
                let separados =
                    a.area.x + a.area.l <= b.area.x + 1e-6 || a.area.y + a.area.a <= b.area.y + 1e-6;
                assert!(separados, "{} em cima de {}", a.texto, b.texto);
            }
        }
    }

    #[test]
    fn marca_o_que_esta_valendo_e_troca_esconder_por_mostrar() {
        let ajustes = Ajustes {
            modo: Modo::Cantinho,
            tamanho: Tamanho::Mini,
            brincar: true,
            falar: false,
            vigiar: false,
            comandos: false,
            programador: false,
            ausencia: false,
            bom_dia: false,
        };
        let vista = Vista { ajustes, escondido: true, ..vista() };
        let ligadas = montar(&vista, Pagina::Ajustes).itens.into_iter().filter(|i| i.marcado);
        assert_eq!(ligadas.map(|i| i.escolha).collect::<Vec<_>>(), [Escolha::Brincar(false)]);
        let desenho = montar(&vista, Pagina::Principal);
        let marcados: Vec<_> = desenho.itens.iter().filter(|i| i.marcado).map(|i| i.escolha).collect();
        assert_eq!(marcados, [Escolha::Modo(Modo::Cantinho), Escolha::Tamanho(Tamanho::Mini)]);
        assert!(desenho.itens.iter().any(|i| i.escolha == Escolha::Esconder(false) && i.texto == "Mostrar"));
    }

    /// Desenha sem abrir janela. `PINGO_FOTOS` é a pasta de destino.
    #[test]
    #[ignore = "só para ver como ficou"]
    fn fotos() {
        let pasta = std::path::PathBuf::from(std::env::var("PINGO_FOTOS").unwrap());
        let vista = Vista { inicio: true, novidade: true, pomodoro: Some("24:10".into()), ..vista() };
        let mut menu = unsafe { criar(HWND::default(), HWND::default(), POINT::default(), vista) }.unwrap();
        menu.refazer_tudo();
        menu.tela.salvar(&pasta.join("menu.bmp"));
        menu.virar(Pagina::Comandos);
        menu.tela.salvar(&pasta.join("menu-comandos.bmp"));
        menu.virar(Pagina::Desligar);
        menu.tela.salvar(&pasta.join("menu-desligar.bmp"));
        menu.virar(Pagina::Brincar);
        menu.tela.salvar(&pasta.join("menu-brincar.bmp"));
        menu.virar(Pagina::Dev);
        menu.tela.salvar(&pasta.join("menu-dev.bmp"));
        menu.virar(Pagina::Ajustes);
        menu.tela.salvar(&pasta.join("menu-ajustes.bmp"));
        unsafe {
            let _ = DestroyWindow(menu.hwnd);
        }
    }

    /// Quanto custa passar o mouse pelas opções, em todas as páginas.
    #[test]
    #[ignore = "mede o tempo"]
    fn peso_do_mouse() {
        let mut menu = unsafe { criar(HWND::default(), HWND::default(), POINT::default(), vista()) }.unwrap();
        for pagina in [Pagina::Principal, Pagina::Comandos, Pagina::Ajustes] {
            let inicio = Instant::now();
            menu.virar(pagina);
            let virar = inicio.elapsed().as_secs_f64() * 1000.0;
            let (voltas, itens) = (10, menu.desenho.itens.len());
            let inicio = Instant::now();
            for i in 0..voltas * itens {
                menu.focar(Some(i % itens));
            }
            let trocar = inicio.elapsed().as_secs_f64() * 1000.0 / (voltas * itens) as f64;
            let inicio = Instant::now();
            for _ in 0..100 {
                menu.mostrar();
            }
            let luz = inicio.elapsed().as_secs_f64() * 10.0;
            println!("{pagina:?}: abrir {virar:.2} ms, trocar de opção {trocar:.3} ms, luz {luz:.3} ms");
        }
        unsafe {
            let _ = DestroyWindow(menu.hwnd);
        }
    }

    #[test]
    fn abre_sempre_inteiro_dentro_da_tela() {
        let util = RECT { left: -1920, top: 0, right: 0, bottom: 1040 };
        let tamanho = SIZE { cx: 304, cy: 500 };
        for x in (-1920..0).step_by(97) {
            for y in (0..1080).step_by(53) {
                let canto = posicionar(POINT { x, y }, tamanho, 18, util);
                assert!(canto.x + 18 >= util.left && canto.x + tamanho.cx - 18 <= util.right, "x={x}");
                assert!(canto.y + 18 >= util.top && canto.y + tamanho.cy - 18 <= util.bottom, "y={y}");
            }
        }
    }
}
