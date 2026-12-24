//! "Ei Pingo, hackeie": vários terminais verdes com um espetáculo de mentira.
//!
//! Cada terminal é um `cmd` de verdade, com `color 0a`, mas quem escreve nele é o próprio Pingo,
//! aberto com `--terminal`. Enquanto isso a imagem do monitor falha (`ausencia::falhar`). Nada é
//! guardado, enviado ou mudado no computador. Tudo some sozinho, e qualquer tecla acaba com tudo,
//! mesmo com o foco em outro programa.

mod cenas;

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::windows::io::AsRawHandle;
use std::process::exit;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE, POINT, RECT, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_EXTENDED_FLAGS,
    ENABLE_PROCESSED_OUTPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, ENABLE_WRAP_AT_EOL_OUTPUT,
    GetConsoleScreenBufferInfo, GetConsoleWindow, INPUT_RECORD, KEY_EVENT, ReadConsoleInputW, SetConsoleMode,
    SetConsoleOutputCP, SetConsoleTitleW,
};
use windows::Win32::System::Threading::{
    CREATE_NEW_CONSOLE, CreateEventW, CreateProcessW, PROCESS_INFORMATION, ResetEvent, STARTUPINFOW,
    SetEvent, WaitForSingleObject,
};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON, VK_XBUTTON1, VK_XBUTTON2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetCursorPos, GetSystemMetrics, HWND_TOPMOST, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetWindowPos, SystemParametersInfoW,
};
use windows::core::{HSTRING, PWSTR, w};

use crate::{ausencia, mascote};
use cenas::{Acaso, QUANTOS};

const ARGUMENTO: &str = "--terminal";
/// O caminho do Pingo vai por aqui, para nenhum caractere dele ser lido como parte do comando.
const PROGRAMA: &str = "PINGO_PROGRAMA";
const SHOW: Duration = Duration::from_secs(16);
const DESPEDIDA: Duration = Duration::from_millis(4500);
/// Quem estava digitando quando os terminais abriram não queria fechá-los.
const CARENCIA: Duration = Duration::from_millis(1500);
/// Um espetáculo mais curto que isto, sem ninguém apertar nada, não chegou a aparecer.
const CURTO: Duration = Duration::from_secs(5);
const ENTRE_UM_E_OUTRO: Duration = Duration::from_millis(130);

#[derive(Debug)]
pub enum Fim {
    Inteiro,
    /// Uma tecla fechou tudo.
    Interrompido,
}

/// O aviso, comum a todos os terminais, de que é hora de fechar.
struct Aviso(HANDLE);

// SAFETY: o Windows deixa usar um evento de várias linhas de execução ao mesmo tempo.
unsafe impl Send for Aviso {}
unsafe impl Sync for Aviso {}

impl Aviso {
    fn novo() -> Option<Aviso> {
        unsafe { CreateEventW(None, true, false, w!("Local\\PingoTerminais")) }.ok().map(Aviso)
    }

    fn fechar_tudo(&self) {
        unsafe {
            let _ = SetEvent(self.0);
        }
    }

    /// Espera este tempo; verdadeiro se é para fechar.
    fn esperar(&self, tempo: Duration) -> bool {
        unsafe { WaitForSingleObject(self.0, tempo.as_millis() as u32) == WAIT_OBJECT_0 }
    }
}

impl Drop for Aviso {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Quando o computador foi usado pela última vez, e onde estava o mouse antes e depois de olhar.
///
/// Serve para saber que uma tecla qualquer foi apertada em outro programa sem ler qual.
struct Uso {
    antes: POINT,
    quando: u32,
    depois: POINT,
    botao: bool,
}

impl Uso {
    fn agora() -> Uso {
        let mouse = || {
            let mut ponto = POINT::default();
            let _ = unsafe { GetCursorPos(&mut ponto) };
            ponto
        };
        let botoes = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2];
        let (antes, quando, depois) = (mouse(), mascote::ultimo_uso(), mouse());
        // O resto do valor diz se o botão foi apertado desde a última pergunta.
        let botao = botoes.map(|b| unsafe { GetAsyncKeyState(b.0 as i32) } != 0).contains(&true);
        Uso { antes, quando, depois, botao }
    }

    /// Houve uso desde `antes` e não foi o mouse.
    fn foi_o_teclado(&self, antes: &Uso) -> bool {
        self.quando != antes.quando
            && self.depois == antes.antes
            && !(self.botao || antes.botao || na_beirada(self.depois))
    }
}

/// Empurrar o mouse contra a beirada conta como uso, mas não muda a posição dele.
fn na_beirada(p: POINT) -> bool {
    let [x, y, l, a] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN]
        .map(|m| unsafe { GetSystemMetrics(m) });
    p.x <= x || p.y <= y || p.x >= x + l - 1 || p.y >= y + a - 1
}

/// Abre os terminais e volta quando o último fechar. `None` se eles não puderam abrir.
pub fn apresentar() -> Option<Fim> {
    let aviso = Aviso::novo()?;
    unsafe { ResetEvent(aviso.0) }.ok()?;
    let sistema = std::env::var("SystemRoot").ok()? + "\\System32\\";
    let pingo = std::env::current_exe().ok()?;
    // SAFETY: no Windows, mudar uma variável é seguro com outras linhas de execução rodando.
    unsafe { std::env::set_var(PROGRAMA, format!("\"\" \"{}\"", pingo.display())) };
    let comecou = Instant::now();
    let falhas = Aviso::novo().and_then(|aviso| ausencia::falhar(move || aviso.esperar(Duration::ZERO)));
    let mut terminais = Vec::new();
    for terminal in 0..QUANTOS {
        // O `conhost` garante o terminal clássico: no novo, o `color` e as posições não valem.
        match abrir(&format!(
            "\"{sistema}conhost.exe\" {sistema}cmd.exe /d /c \
             color 0a & start /b /wait %{PROGRAMA}% {ARGUMENTO} {terminal}"
        )) {
            Ok(processo) => terminais.push(processo),
            Err(erro) => eprintln!("não consegui abrir um terminal: {erro}"),
        }
        if aviso.esperar(ENTRE_UM_E_OUTRO) {
            break;
        }
    }
    let mut uso = Uso::agora();
    for processo in terminais {
        while unsafe { WaitForSingleObject(processo, 60) } == WAIT_TIMEOUT {
            let antes = std::mem::replace(&mut uso, Uso::agora());
            if comecou.elapsed() > CARENCIA && uso.foi_o_teclado(&antes) {
                aviso.fechar_tudo();
            }
        }
        unsafe {
            let _ = CloseHandle(processo);
        }
    }
    let interrompido = aviso.esperar(Duration::ZERO);
    // Se os terminais sumiram antes da hora, a imagem volta ao normal com eles.
    aviso.fechar_tudo();
    if let Some(falhas) = falhas {
        let _ = falhas.join();
    }
    if interrompido { Some(Fim::Interrompido) } else { (comecou.elapsed() > CURTO).then_some(Fim::Inteiro) }
}

/// Abre um programa sem passar a ele nenhuma entrada ou saída do Pingo.
///
/// O `Command` sempre passa, e o `conhost` que recebe uma não abre a janela.
fn abrir(linha: &str) -> windows::core::Result<HANDLE> {
    let mut linha: Vec<u16> = linha.encode_utf16().chain([0]).collect();
    let como = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
    let mut aberto = PROCESS_INFORMATION::default();
    unsafe {
        CreateProcessW(
            None,
            Some(PWSTR(linha.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_NEW_CONSOLE,
            None,
            None,
            &como,
            &mut aberto,
        )?;
        let _ = CloseHandle(aberto.hThread);
    }
    Ok(aberto.hProcess)
}

/// Qual terminal este processo é, se foi aberto para ser um.
pub fn pedido() -> Option<usize> {
    let mut argumentos = std::env::args().skip(1);
    if argumentos.next()? != ARGUMENTO {
        return None;
    }
    Some(argumentos.next().and_then(|v| v.parse().ok()).unwrap_or(0) % QUANTOS)
}

/// A vida do processo que escreve em um terminal.
pub fn viver(terminal: usize) -> ! {
    // Sem terminal, não há o que mostrar.
    let _ = encenar(terminal);
    exit(0)
}

fn encenar(terminal: usize) -> std::io::Result<()> {
    unsafe {
        // Na versão final o programa nasce sem terminal; na de desenvolvimento já está neste.
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        let _ = SetConsoleOutputCP(65001);
        let _ = SetConsoleTitleW(&HSTRING::from(cenas::TITULOS[terminal]));
    }
    let abrir = |nome| OpenOptions::new().read(true).write(true).open(nome);
    let (mut tela, teclado) = (abrir("CONOUT$")?, abrir("CONIN$")?);
    unsafe {
        let como = ENABLE_PROCESSED_OUTPUT | ENABLE_WRAP_AT_EOL_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        SetConsoleMode(cabo(&tela), como)?;
        // Sem a seleção de texto, que congela o terminal quando alguém clica nele.
        SetConsoleMode(cabo(&teclado), ENABLE_EXTENDED_FLAGS)?;
    }
    arrumar(terminal);
    let aviso = std::sync::Arc::new(Aviso::novo().ok_or_else(std::io::Error::last_os_error)?);
    let comecou = Instant::now();
    let de_la = aviso.clone();
    std::thread::spawn(move || vigiar_teclado(teclado, comecou, &de_la));

    write!(tela, "{}", cenas::LIMPAR)?;
    let mut acaso = Acaso(0x9E37_79B9_7F4A_7C15 ^ (std::process::id() as u64) << 7 | 1);
    // Todos terminam juntos, mesmo tendo aberto um depois do outro.
    let show = SHOW.saturating_sub(ENTRE_UM_E_OUTRO * terminal as u32);
    for passo in 0.. {
        if comecou.elapsed() >= show {
            break;
        }
        let (texto, espera) = cenas::pedaco(terminal, passo, largura(&tela), &mut acaso);
        tela.write_all(texto.as_bytes())?;
        if aviso.esperar(Duration::from_millis(espera as u64)) {
            return Ok(());
        }
    }
    write!(tela, "{}", cenas::fim())?;
    aviso.esperar(DESPEDIDA);
    Ok(())
}

fn cabo(arquivo: &File) -> HANDLE {
    HANDLE(arquivo.as_raw_handle())
}

/// Espalha os terminais pela tela, uns por cima dos outros.
fn arrumar(terminal: usize) {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mut area = RECT::default();
        let lida = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut area).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        if lida.is_err() {
            return;
        }
        let lugar = lugar(terminal, area);
        let (largura, altura) = (lugar.right - lugar.left, lugar.bottom - lugar.top);
        // Por cima dos programas, senão ele abriria atrás da janela em uso.
        let (janela, por_cima) = (GetConsoleWindow(), Some(HWND_TOPMOST));
        let _ = SetWindowPos(janela, por_cima, lugar.left, lugar.top, largura, altura, SWP_NOACTIVATE);
        // Mas por baixo das falhas da imagem e, sem elas, do Pingo.
        let falhas = std::iter::successors(FindWindowW(ausencia::CLASSE, None).ok(), |acima| {
            FindWindowExW(None, Some(*acima), ausencia::CLASSE, None).ok()
        });
        if let Some(falhas) = falhas.last().or_else(|| FindWindowW(w!("PingoMascote"), None).ok()) {
            let como = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;
            let _ = SetWindowPos(janela, Some(falhas), 0, 0, 0, 0, como);
        }
    }
    // O terminal refaz as linhas um pouco depois de mudar de tamanho.
    std::thread::sleep(Duration::from_millis(60));
}

fn lugar(terminal: usize, area: RECT) -> RECT {
    let (l, a) = (area.right - area.left, area.bottom - area.top);
    let (largura, altura) = (l * 36 / 100, a * 43 / 100);
    let (sobra_x, sobra_y) = (l - largura, a - altura);
    let (x, y) = if terminal == QUANTOS - 1 {
        // O principal, no meio de tudo.
        (sobra_x / 2, sobra_y / 2)
    } else {
        // Quatro por linha. As de baixo começam um pouco para o lado, para não virar uma tabela.
        let (coluna, linha) = ((terminal % 4) as i32, (terminal / 4) as i32);
        let desvio = [0, sobra_x / 16, 0][linha as usize];
        let degrau = sobra_y * coluna / 24;
        ((sobra_x * coluna / 3 + desvio).min(sobra_x), (sobra_y * linha / 2 + degrau).min(sobra_y))
    };
    RECT {
        left: area.left + x,
        top: area.top + y,
        right: area.left + x + largura,
        bottom: area.top + y + altura,
    }
}

/// Letras em uma linha do terminal.
fn largura(tela: &File) -> usize {
    let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
    match unsafe { GetConsoleScreenBufferInfo(cabo(tela), &mut info) } {
        Ok(()) => (info.srWindow.Right - info.srWindow.Left + 1).max(20) as usize,
        Err(_) => 60,
    }
}

fn vigiar_teclado(teclado: File, comecou: Instant, aviso: &Aviso) {
    loop {
        let (mut lidos, mut quantos) = ([INPUT_RECORD::default()], 0);
        if unsafe { ReadConsoleInputW(cabo(&teclado), &mut lidos, &mut quantos) }.is_err() {
            return;
        }
        // SAFETY: `KeyEvent` é o que vale quando o tipo é `KEY_EVENT`.
        let apertou = quantos == 1
            && lidos[0].EventType as u32 == KEY_EVENT
            && unsafe { lidos[0].Event.KeyEvent.bKeyDown }.as_bool();
        if apertou && comecou.elapsed() > CARENCIA {
            return aviso.fechar_tudo();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_o_teclado_encerra() {
        let uso = |x, quando, botao| {
            let mouse = POINT { x, y: 300 };
            Uso { antes: mouse, quando, depois: mouse, botao }
        };
        assert!(uso(300, 2, false).foi_o_teclado(&uso(300, 1, false)));
        assert!(!uso(300, 1, false).foi_o_teclado(&uso(300, 1, false)), "ninguém mexeu");
        assert!(!uso(301, 2, false).foi_o_teclado(&uso(300, 1, false)), "o mouse andou");
        assert!(!uso(300, 2, true).foi_o_teclado(&uso(300, 1, false)), "apertou o mouse");
        assert!(!uso(300, 2, false).foi_o_teclado(&uso(300, 1, true)), "soltou o mouse");
    }

    #[test]
    fn os_terminais_cabem_na_tela_e_todos_aparecem() {
        let area = RECT { left: 0, top: 0, right: 1366, bottom: 728 };
        let lugares: Vec<RECT> = (0..QUANTOS).map(|t| lugar(t, area)).collect();
        for (i, a) in lugares.iter().enumerate() {
            assert!(a.left >= 0 && a.top >= 0 && a.right <= area.right && a.bottom <= area.bottom);
            assert!(a.right - a.left > 350 && a.bottom - a.top > 280);
            for b in &lugares[i + 1..] {
                // Mesmo com outros por cima, sobra um bom pedaço de cada um.
                assert!((a.left - b.left).abs() >= 40 || (a.top - b.top).abs() >= 40);
            }
        }
    }
}
