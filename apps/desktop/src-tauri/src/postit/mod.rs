//! As notas como post-its na tela: atrás de todas as janelas ou por cima delas.
//!
//! São janelas simples do Windows, sem página de internet dentro. Elas vivem em uma linha de
//! execução própria, que só existe enquanto há algum papel na tela e dorme quando ninguém mexe
//! nele: quem avisa que algo mudou é o painel, por `mudou`, ou o próprio Windows.
//!
//! `folha` cuida das janelas de papel, `papel` desenha, `editor` escreve, `menu` é o do botão
//! direito, `criar` é o atalho de nota nova e `juntar` une o que foi escrito aqui e no painel.

mod criar;
mod editor;
mod folha;
pub mod juntar;
mod menu;
mod papel;

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::AppHandle;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND, FindWindowExW, GW_HWNDPREV, GWL_EXSTYLE,
    GetForegroundWindow, GetMessageW, GetShellWindow, GetWindow, GetWindowLongW, GetWindowThreadProcessId,
    HWND_BOTTOM, HWND_TOP, KillTimer, MSG, OBJID_WINDOW, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SMTO_ABORTIFHUNG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSENDCHANGING, SWP_NOSIZE,
    SendMessageTimeoutW, SetTimer, SetWindowPos, TranslateMessage, WINEVENT_OUTOFCONTEXT, WM_APP,
    WM_DISPLAYCHANGE, WM_ENDSESSION, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use windows::core::w;

use crate::banco::{Banco, Resultado};
use crate::painel::{self, Aba};
use crate::{listas, mascote};

/// Onde a nota aparece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lugar {
    App,
    /// Atrás de todas as janelas.
    Area,
    /// Por cima de todas as janelas.
    Tela,
}

impl Lugar {
    pub const TODOS: [Lugar; 3] = [Lugar::App, Lugar::Area, Lugar::Tela];

    /// O nome no banco e no painel.
    pub fn nome(self) -> &'static str {
        match self {
            Lugar::App => "app",
            Lugar::Area => "area",
            Lugar::Tela => "tela",
        }
    }

    pub fn ler(nome: &str) -> Lugar {
        Lugar::TODOS.into_iter().find(|l| l.nome() == nome).unwrap_or(Lugar::App)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cor {
    Amarelo,
    Rosa,
    Verde,
    Azul,
    Laranja,
    Roxo,
}

impl Cor {
    pub const TODAS: [Cor; 6] = [Cor::Amarelo, Cor::Rosa, Cor::Verde, Cor::Azul, Cor::Laranja, Cor::Roxo];

    /// O nome no banco e no painel.
    pub fn nome(self) -> &'static str {
        match self {
            Cor::Amarelo => "amarelo",
            Cor::Rosa => "rosa",
            Cor::Verde => "verde",
            Cor::Azul => "azul",
            Cor::Laranja => "laranja",
            Cor::Roxo => "roxo",
        }
    }

    pub fn ler(nome: &str) -> Cor {
        Cor::TODAS.into_iter().find(|c| c.nome() == nome).unwrap_or(Cor::Amarelo)
    }
}

/// Uma nota que está na tela.
#[derive(Clone, Debug, PartialEq)]
pub struct Nota {
    pub id: String,
    pub texto: String,
    pub lugar: Lugar,
    pub cor: Cor,
    /// O canto do papel, em pixels da tela. Vazio até ele aparecer pela primeira vez.
    pub canto: Option<(i32, i32)>,
    /// Largura e altura do papel, a 100% de escala.
    pub tamanho: Option<(i32, i32)>,
}

/// O que os botões e o menu de um papel pedem.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Acao {
    Lugar(Lugar),
    Cor(Cor),
    /// Abrir as notas no painel.
    Painel,
}

const MSG_MUDOU: u32 = WM_APP + 1;
const MSG_GUARDAR: u32 = WM_APP + 2;
/// Põe cada papel na altura certa entre as janelas.
const ARRUMAR: usize = 1;
/// O mesmo, depois que as janelas param de se mexer.
const CONFERIR: usize = 2;
const ACOMODAR: usize = 3;

/// O que as outras linhas de execução sabem desta.
struct Quadro {
    casa: Option<(AppHandle, PathBuf)>,
    viva: bool,
    /// A janela que recebe os avisos; zero enquanto ela não existe.
    janela: isize,
    /// Alguém avisou que as notas mudaram, e elas ainda não foram lidas.
    pedido: bool,
}

static QUADRO: Mutex<Quadro> = Mutex::new(Quadro { casa: None, viva: false, janela: 0, pedido: false });

fn quadro() -> MutexGuard<'static, Quadro> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Põe na tela os post-its de antes, se houver algum.
pub fn iniciar(programa: AppHandle, arquivo: PathBuf) {
    quadro().casa = Some((programa, arquivo));
    mudou();
}

/// As notas mudaram no banco: os papéis acompanham.
pub fn mudou() {
    let mut quadro = quadro();
    if quadro.casa.is_none() {
        return;
    }
    quadro.pedido = true;
    if quadro.janela != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(quadro.janela as _)), MSG_MUDOU, WPARAM(0), LPARAM(0));
        }
    } else if !quadro.viva {
        let nova = std::thread::Builder::new().name("notas".into()).stack_size(512 * 1024).spawn(viver);
        quadro.viva = nova.is_ok();
    }
}

/// Pergunta a mensagem e se ela vai para a área de trabalho, e cria a nota.
pub fn perguntar(programa: &AppHandle) {
    let programa = programa.clone();
    criar::abrir(move |texto, desktop| listas::criar_nota(&programa, texto, desktop));
}

/// O Pingo vai fechar: o que está sendo escrito em um papel vai para o arquivo antes.
pub fn guardar() {
    let janela = quadro().janela;
    if janela != 0 {
        unsafe {
            let janela = HWND(janela as _);
            SendMessageTimeoutW(janela, MSG_GUARDAR, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 1500, None);
        }
    }
}

thread_local! {
    static CASA: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static OUVINDO: Cell<Ouvindo> = const { Cell::new(Ouvindo { frente: None, janela: None }) };
    /// O Explorer reiniciou, e com ele a área de trabalho.
    static BARRA_NOVA: Cell<u32> = const { Cell::new(0) };
}

/// Os avisos pedidos ao Windows: a janela da frente mudou, e ela mudou de tamanho.
#[derive(Clone, Copy)]
struct Ouvindo {
    frente: Option<HWINEVENTHOOK>,
    janela: Option<(HWINEVENTHOOK, u32)>,
}

fn viver() {
    loop {
        // Sem nenhum papel, nem a janela de avisos precisa existir.
        quadro().pedido = false;
        if no_banco(|banco| banco.postits()).is_some_and(|notas| !notas.is_empty()) && abrir() {
            unsafe {
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            folha::limpar();
        }
        let mut quadro = quadro();
        quadro.janela = 0;
        if !quadro.pedido {
            quadro.viva = false;
            return;
        }
    }
}

/// Cria a janela escondida que recebe os avisos. Ela não é das que só recebem mensagens: essas não
/// ficam sabendo quando um monitor é ligado.
fn abrir() -> bool {
    unsafe {
        let Ok(instancia) = GetModuleHandleW(None) else { return false };
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia.into(),
            lpszClassName: w!("PingoNotas"),
            ..Default::default()
        };
        // Da segunda vez em diante a classe já existe, e isso não é problema.
        RegisterClassW(&classe);
        BARRA_NOVA.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let nome = w!("Notas do Pingo");
        let Ok(janela) = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            classe.lpszClassName,
            nome,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instancia.into()),
            None,
        ) else {
            return false;
        };
        CASA.set(janela);
        quadro().janela = janela.0 as isize;
        reler();
        true
    }
}

/// Deixa os papéis iguais ao que está no banco.
fn reler() {
    quadro().pedido = false;
    for papel in folha::todas() {
        if let Some(base) = papel.por_gravar
            && let Some(texto) = gravar(&papel.nota.id, &base, &papel.nota.texto)
        {
            folha::gravou(&papel.nota.id, texto);
        }
    }
    // Se não deu para ler, os papéis continuam como estão.
    let Some(notas) = no_banco(|banco| banco.postits()) else { return };
    let abertos = folha::todas();
    for papel in &abertos {
        if !notas.iter().any(|n| n.id == papel.nota.id) {
            folha::tirar(&papel.nota.id);
        }
    }
    for nota in notas {
        if abertos.iter().any(|p| p.nota.id == nota.id) {
            folha::chegou(nota);
        } else if let Ok(Some(nova)) = folha::criar(nota)
            && let Some((canto, tamanho)) = nova.nota.canto.zip(nova.nota.tamanho)
        {
            guardar_posicao(&nova.nota.id, canto, tamanho);
        }
    }
    if folha::todas().is_empty() {
        calar();
        unsafe {
            let _ = DestroyWindow(CASA.replace(HWND::default()));
            quadro().janela = 0;
            PostQuitMessage(0);
        }
        return;
    }
    ouvir();
    arrumar();
}

fn no_banco<T>(usar: impl FnOnce(&mut Banco) -> Resultado<T>) -> Option<T> {
    let arquivo = quadro().casa.as_ref()?.1.clone();
    Banco::abrir(&arquivo).and_then(|mut banco| usar(&mut banco)).ok()
}

fn programa() -> Option<AppHandle> {
    quadro().casa.as_ref().map(|c| c.0.clone())
}

/// Grava o texto de um papel e devolve o que ficou. `None` se o arquivo não deixou.
fn gravar(id: &str, base: &str, texto: &str) -> Option<String> {
    let ficou = no_banco(|banco| banco.escrever_nota(id, base, texto))?;
    avisar(id);
    Some(ficou)
}

fn guardar_posicao(id: &str, canto: (i32, i32), tamanho: (i32, i32)) {
    no_banco(|banco| banco.guardar_postit(id, canto, tamanho));
}

fn avisar(id: &str) {
    if let Some(programa) = programa() {
        listas::avisar_painel(&programa, &[id.into()]);
    }
}

/// Faz o que um botão ou o menu pediu.
fn agir(id: &str, acao: Acao) {
    let Some(papel) = folha::todas().into_iter().find(|f| f.nota.id == id) else { return };
    let (lugar, cor) = match acao {
        Acao::Painel => {
            if let Some(programa) = programa() {
                painel::abrir(&programa, Aba::Notas);
            }
            return;
        }
        Acao::Lugar(lugar) => (lugar, papel.nota.cor),
        Acao::Cor(cor) => (papel.nota.lugar, cor),
    };
    if (lugar, cor) == (papel.nota.lugar, papel.nota.cor) {
        return;
    }
    if lugar == Lugar::App {
        // Antes de tirar o papel, o que estava sendo escrito nele é guardado.
        editor::largar(id);
    }
    if no_banco(|banco| banco.mudar_postit(id, lugar, cor)).is_some() {
        avisar(id);
        reler();
    }
}

/// Pede ao Windows só os avisos que servem para os papéis de agora.
fn ouvir() {
    let mut ouvindo = OUVINDO.get();
    unsafe {
        if ouvindo.frente.is_none() {
            let evento = EVENT_SYSTEM_FOREGROUND;
            let novo = SetWinEventHook(evento, evento, None, Some(ao_mudar), 0, 0, WINEVENT_OUTOFCONTEXT);
            ouvindo.frente = (!novo.is_invalid()).then_some(novo);
        }
        // Um vídeo que vai para a tela cheia não troca de janela: só muda de tamanho.
        let na_tela = folha::todas().iter().any(|f| f.nota.lugar == Lugar::Tela);
        let mut processo = 0;
        let linha = GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut processo));
        if ouvindo.janela.is_some_and(|(_, antes)| !na_tela || antes != linha) {
            let (velho, _) = ouvindo.janela.take().unwrap_or_default();
            let _ = UnhookWinEvent(velho);
        }
        if na_tela && ouvindo.janela.is_none() && linha != 0 && processo != std::process::id() {
            let evento = EVENT_OBJECT_LOCATIONCHANGE;
            let modo = WINEVENT_OUTOFCONTEXT;
            let novo = SetWinEventHook(evento, evento, None, Some(ao_mudar), processo, linha, modo);
            ouvindo.janela = (!novo.is_invalid()).then_some((novo, linha));
        }
    }
    OUVINDO.set(ouvindo);
}

fn calar() {
    let ouvindo = OUVINDO.replace(Ouvindo { frente: None, janela: None });
    for aviso in ouvindo.frente.into_iter().chain(ouvindo.janela.map(|j| j.0)) {
        unsafe {
            let _ = UnhookWinEvent(aviso);
        }
    }
}

unsafe extern "system" fn ao_mudar(
    _: HWINEVENTHOOK,
    evento: u32,
    janela: HWND,
    objeto: i32,
    filho: i32,
    _: u32,
    _: u32,
) {
    // O cursor de texto e o mouse também mudam de lugar; só interessa a janela.
    if objeto != OBJID_WINDOW.0 || filho != CHILDID_SELF as i32 {
        return;
    }
    if evento == EVENT_SYSTEM_FOREGROUND {
        ouvir();
        marcar(ARRUMAR, 10);
        marcar(CONFERIR, 350);
    } else if janela == unsafe { GetForegroundWindow() } {
        marcar(CONFERIR, 200);
    }
}

/// Toca uma vez só. Marcar de novo antes disso adia.
fn marcar(relogio: usize, daqui_a: u32) {
    if !CASA.get().is_invalid() {
        unsafe { SetTimer(Some(CASA.get()), relogio, daqui_a, None) };
    }
}

/// Os da área de trabalho logo acima dela, e os da tela fora do caminho de vídeos e jogos.
fn arrumar() {
    let papeis = folha::todas();
    if papeis.iter().any(|f| f.nota.lugar == Lugar::Tela) {
        folha::dar_passagem(&mascote::telas_cheias());
    }
    unsafe {
        let mut abaixo = area_de_trabalho();
        let modo = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOSENDCHANGING;
        for papel in papeis.iter().filter(|f| f.nota.lugar == Lugar::Area) {
            let Some(chao) = abaixo else {
                let _ = SetWindowPos(papel.hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, modo);
                continue;
            };
            // "Mostrar área de trabalho" traz a área de trabalho para a frente das janelas comuns; os
            // papéis sobem junto, e descem junto depois.
            let acima = GetWindow(chao, GW_HWNDPREV).ok();
            if acima != Some(papel.hwnd) {
                let comum = |w: &HWND| GetWindowLongW(*w, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0;
                let depois = acima.filter(comum).unwrap_or(HWND_TOP);
                let _ = SetWindowPos(papel.hwnd, Some(depois), 0, 0, 0, 0, modo);
            }
            abaixo = Some(editor::janela_de(&papel.nota.id).unwrap_or(papel.hwnd));
        }
    }
}

/// A janela do Windows que mostra os ícones da área de trabalho.
fn area_de_trabalho() -> Option<HWND> {
    unsafe {
        let icones = |janela: HWND| FindWindowExW(Some(janela), None, w!("SHELLDLL_DefView"), None).is_ok();
        let concha = GetShellWindow();
        if !concha.is_invalid() && icones(concha) {
            return Some(concha);
        }
        // Com papel de parede animado, alguns Windows passam os ícones para outra janela.
        let mut outra = None;
        while let Ok(janela) = FindWindowExW(None, outra, w!("WorkerW"), None) {
            if icones(janela) {
                return Some(janela);
            }
            outra = Some(janela);
        }
        (!concha.is_invalid()).then_some(concha)
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        MSG_MUDOU => reler(),
        MSG_GUARDAR => editor::fechar(false),
        WM_ENDSESSION if wparam.0 != 0 => editor::fechar(false),
        WM_TIMER => {
            unsafe {
                let _ = KillTimer(Some(hwnd), wparam.0);
            }
            if wparam.0 == ACOMODAR {
                folha::acomodar();
            }
            arrumar();
        }
        // Os monitores ou a barra de tarefas mudaram; o Windows ainda está arrumando a casa.
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => marcar(ACOMODAR, 600),
        _ if msg == BARRA_NOVA.get() && msg != 0 => marcar(ACOMODAR, 1500),
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}
