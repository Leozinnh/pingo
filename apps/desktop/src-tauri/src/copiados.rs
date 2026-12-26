//! Copiados recentes: os últimos textos que a pessoa copiou, para colar de novo.
//!
//! Vem desligado. Ligado, quem avisa que algo foi copiado é o próprio Windows, sem ficar olhando. Os
//! textos ficam **só na memória**: não vão para o disco e somem quando o Pingo fecha. O que parece
//! senha, chave ou cartão não é guardado, nem o que um gerenciador de senhas pede para esquecer.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable,
    OpenClipboard, RegisterClipboardFormatW, RemoveClipboardFormatListener, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
    PostMessageW, PostQuitMessage, RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_CLIPBOARDUPDATE,
    WM_DESTROY, WNDCLASSW,
};
use windows::core::{PCWSTR, w};

use crate::agenda;

const MAXIMO: usize = 20;
/// Em letras de 16 bits. Um texto maior que isto é um arquivo, não algo para colar de novo.
const MAIOR: usize = 50_000;
const TEXTO: u32 = 13; // CF_UNICODETEXT
const COPIAR: u32 = WM_APP + 1;
const SAIR: u32 = WM_APP + 2;

static QUADRO: Mutex<Quadro> = Mutex::new(Quadro {
    ligado: false,
    arquivo: None,
    itens: Vec::new(),
    proximo: 1,
    ignorados: 0,
    devolver: None,
});
/// A janela que recebe os avisos do Windows; zero quando está desligado.
static JANELA: AtomicIsize = AtomicIsize::new(0);

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    id: u32,
    texto: String,
    quando: i64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Guardado {
    ligado: bool,
}

struct Quadro {
    ligado: bool,
    arquivo: Option<PathBuf>,
    /// Do mais novo para o mais antigo.
    itens: Vec<Item>,
    proximo: u32,
    /// Quantos ficaram de fora por parecerem senha, para a pessoa entender por que não aparecem.
    ignorados: u32,
    /// O que a pessoa escolheu copiar de novo.
    devolver: Option<String>,
}

#[derive(Serialize)]
pub struct Retrato {
    ligado: bool,
    itens: Vec<Item>,
    ignorados: u32,
}

impl Quadro {
    fn copiou(&mut self, texto: String, quando: i64) {
        if texto.trim().is_empty() {
            return;
        }
        if secreto(&texto) {
            self.ignorados += 1;
            return;
        }
        // O repetido volta para o começo da lista.
        self.itens.retain(|i| i.texto != texto);
        self.itens.insert(0, Item { id: self.proximo, texto, quando });
        self.proximo += 1;
        self.itens.truncate(MAXIMO);
    }

    fn esquecer(&mut self) {
        self.itens.clear();
        self.ignorados = 0;
    }
}

fn quadro() -> MutexGuard<'static, Quadro> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Parece senha, chave de acesso ou cartão. Na dúvida, é: perder um texto custa pouco.
pub(crate) fn secreto(texto: &str) -> bool {
    const COMECOS: [&str; 14] = [
        "sk-",
        "pk_",
        "sk_",
        "rk_",
        "ghp_",
        "gho_",
        "ghs_",
        "github_pat_",
        "glpat-",
        "xox",
        "AKIA",
        "AIza",
        "eyJ",
        "ssh-",
    ];
    let texto = texto.trim();
    if texto.contains("-----BEGIN") || cartao(texto) {
        return true;
    }
    // Um pedaço de configuração com a senha no meio: "senha: 123", "API_KEY=abc".
    if texto.lines().any(nomeia_segredo) {
        return true;
    }
    if texto.contains(char::is_whitespace) {
        return false;
    }
    if COMECOS.iter().any(|c| texto.starts_with(c)) && texto.len() >= 16 {
        return true;
    }
    let tamanho = texto.chars().count();
    if !(6..=256).contains(&tamanho) || endereco(texto) {
        return false;
    }
    let tem = |f: fn(char) -> bool| texto.chars().any(f);
    let (minuscula, maiuscula) = (tem(char::is_lowercase), tem(char::is_uppercase));
    let numero = tem(|c| c.is_ascii_digit());
    let simbolo = tem(|c| !c.is_alphanumeric() && !"-_.,:/()[]{}<>;'\"".contains(c));
    let tipos = [minuscula, maiuscula, numero, simbolo].iter().filter(|t| **t).count();
    numero && (minuscula || maiuscula) && tipos >= 3 || simbolo && tipos >= 3
}

fn nomeia_segredo(linha: &str) -> bool {
    const NOMES: [&str; 9] =
        ["senha", "password", "passwd", "pwd", "secret", "token", "api_key", "apikey", "api-key"];
    let Some((nome, valor)) = linha.split_once([':', '=']) else { return false };
    let (nome, valor) = (nome.trim().to_lowercase(), valor.trim());
    // "Esqueci minha senha: o que fazer agora" é conversa; o segredo é uma palavra só.
    nome.len() <= 40
        && valor.chars().count() >= 4
        && !valor.contains(char::is_whitespace)
        && NOMES.iter().any(|n| nome.ends_with(n))
}

/// Site, e-mail, arquivo ou pasta: tem de tudo dentro e não é senha.
fn endereco(texto: &str) -> bool {
    let arquivo = texto.rsplit_once('.').is_some_and(|(antes, fim)| {
        !antes.is_empty() && (1..=5).contains(&fim.len()) && fim.chars().all(|c| c.is_ascii_lowercase())
    });
    let email = texto.split_once('@').is_some_and(|(eu, onde)| {
        !eu.is_empty() && onde.contains('.') && onde.chars().all(|c| c.is_alphanumeric() || ".-".contains(c))
    });
    let pasta = texto.get(1..3) == Some(":\\") || texto.starts_with("\\\\") || texto.starts_with("./");
    texto.contains("://") || arquivo || email || pasta
}

/// Treze a dezenove números que passam na conta dos cartões.
fn cartao(texto: &str) -> bool {
    if !texto.chars().all(|c| c.is_ascii_digit() || c == ' ' || c == '-') {
        return false;
    }
    let numeros: Vec<u32> = texto.chars().filter_map(|c| c.to_digit(10)).collect();
    let soma: u32 = numeros
        .iter()
        .rev()
        .enumerate()
        .map(|(i, n)| match (i % 2, n * 2) {
            (0, _) => *n,
            (_, dobro) if dobro > 9 => dobro - 9,
            (_, dobro) => dobro,
        })
        .sum();
    (13..=19).contains(&numeros.len()) && soma.is_multiple_of(10)
}

/// Lê a escolha da pessoa e, se estiver ligado, começa a ouvir.
pub fn iniciar(arquivo: PathBuf) {
    let texto = std::fs::read_to_string(&arquivo).unwrap_or_default();
    let ligado = serde_json::from_str::<Guardado>(&texto).unwrap_or_default().ligado;
    let mut quadro = quadro();
    quadro.arquivo = Some(arquivo);
    if ligado {
        quadro.ligado = true;
        ouvir();
    }
}

fn ouvir() {
    let vida = std::thread::Builder::new().name("copiados".into()).stack_size(256 * 1024).spawn(|| {
        if let Err(erro) = viver() {
            eprintln!("não consegui acompanhar o que é copiado: {erro}");
        }
        JANELA.store(0, Ordering::Release);
    });
    if let Err(erro) = vida {
        eprintln!("não consegui acompanhar o que é copiado: {erro}");
    }
}

/// Uma janela que ninguém vê, só para receber o aviso.
fn viver() -> windows::core::Result<()> {
    let classe = w!("PingoCopiados");
    unsafe {
        let modulo = GetModuleHandleW(None)?;
        // Da segunda vez a classe já existe, e está tudo bem.
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(tratar),
            hInstance: modulo.into(),
            lpszClassName: classe,
            ..Default::default()
        });
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            classe,
            w!("Pingo"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(modulo.into()),
            None,
        )?;
        AddClipboardFormatListener(hwnd)?;
        JANELA.store(hwnd.0 as isize, Ordering::Release);
        // Pode ter sido desligado antes de a janela existir para receber o aviso.
        if !quadro().ligado {
            let _ = DestroyWindow(hwnd);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

unsafe extern "system" fn tratar(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CLIPBOARDUPDATE => {
            if let Some(texto) = ler(hwnd) {
                let mut quadro = quadro();
                if quadro.ligado {
                    quadro.copiou(texto, agenda::agora().utc);
                }
            }
        }
        COPIAR => {
            let texto = quadro().devolver.take();
            if let Some(texto) = texto {
                escrever(hwnd, &texto);
            }
        }
        SAIR => unsafe {
            let _ = DestroyWindow(hwnd);
        },
        WM_DESTROY => unsafe {
            let _ = RemoveClipboardFormatListener(hwnd);
            PostQuitMessage(0);
        },
        _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
    LRESULT(0)
}

/// Fecha a área de transferência mesmo que algo dê errado no meio.
struct Aberta;

impl Aberta {
    /// Quem copiou pode ainda estar com ela aberta: tenta algumas vezes.
    fn nova(hwnd: HWND) -> Option<Aberta> {
        for _ in 0..8 {
            if unsafe { OpenClipboard(Some(hwnd)) }.is_ok() {
                return Some(Aberta);
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        None
    }
}

impl Drop for Aberta {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

fn formato(nome: PCWSTR) -> u32 {
    unsafe { RegisterClipboardFormatW(nome) }
}

/// Os gerenciadores de senhas marcam o que copiam com um destes, para ninguém guardar.
fn pediram_segredo() -> bool {
    let tem = |f: u32| f != 0 && unsafe { IsClipboardFormatAvailable(f) }.is_ok();
    if tem(formato(w!("ExcludeClipboardContentFromMonitorProcessing")))
        || tem(formato(w!("Clipboard Viewer Ignore")))
    {
        return true;
    }
    // Este vem com um número: zero é "não guarde".
    let historico = formato(w!("CanIncludeInClipboardHistory"));
    tem(historico) && dados(historico).is_none_or(|d| d.iter().take(4).all(|b| *b == 0))
}

/// Uma cópia do que está lá. Só vale com a área de transferência aberta.
fn dados(formato: u32) -> Option<Vec<u8>> {
    unsafe {
        let global = HGLOBAL(GetClipboardData(formato).ok()?.0);
        let tamanho = GlobalSize(global);
        if tamanho > (MAIOR + 1) * 2 {
            return None;
        }
        let inicio = GlobalLock(global) as *const u8;
        if inicio.is_null() {
            return None;
        }
        // SAFETY: o bloco tem `tamanho` bytes e está travado até a linha de baixo.
        let copia = std::slice::from_raw_parts(inicio, tamanho).to_vec();
        let _ = GlobalUnlock(global);
        Some(copia)
    }
}

/// O texto que está copiado agora.
pub(crate) fn ler(hwnd: HWND) -> Option<String> {
    let _aberta = Aberta::nova(hwnd)?;
    if unsafe { IsClipboardFormatAvailable(TEXTO) }.is_err() || pediram_segredo() {
        return None;
    }
    let letras: Vec<u16> = dados(TEXTO)?.as_chunks::<2>().0.iter().map(|p| u16::from_le_bytes(*p)).collect();
    let fim = letras.iter().position(|l| *l == 0).unwrap_or(letras.len());
    Some(String::from_utf16_lossy(&letras[..fim]))
}

/// Deixa este texto copiado. Precisa de uma janela, que passa a ser a dona dele.
pub(crate) fn escrever(hwnd: HWND, texto: &str) {
    let letras: Vec<u16> = texto.encode_utf16().chain([0]).collect();
    let Some(_aberta) = Aberta::nova(hwnd) else { return };
    unsafe {
        let Ok(global) = GlobalAlloc(GMEM_MOVEABLE, letras.len() * 2) else { return };
        let destino = GlobalLock(global) as *mut u16;
        if destino.is_null() {
            return;
        }
        // SAFETY: o bloco foi pedido com este tamanho.
        std::ptr::copy_nonoverlapping(letras.as_ptr(), destino, letras.len());
        let _ = GlobalUnlock(global);
        let _ = EmptyClipboard();
        // Daqui em diante o bloco é do Windows.
        let _ = SetClipboardData(TEXTO, Some(HANDLE(global.0)));
    }
}

fn mandar(mensagem: u32) -> bool {
    let janela = JANELA.load(Ordering::Acquire);
    janela != 0
        && unsafe { PostMessageW(Some(HWND(janela as *mut _)), mensagem, WPARAM(0), LPARAM(0)) }.is_ok()
}

fn guardar(arquivo: &Path, ligado: bool) -> std::io::Result<()> {
    if let Some(pasta) = arquivo.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    std::fs::write(arquivo, serde_json::to_string(&Guardado { ligado })?)
}

#[tauri::command]
pub fn copiados() -> Retrato {
    let quadro = quadro();
    Retrato { ligado: quadro.ligado, itens: quadro.itens.clone(), ignorados: quadro.ignorados }
}

#[tauri::command]
pub fn copiados_ligar(ligado: bool) -> Result<Retrato, String> {
    {
        let mut quadro = quadro();
        if let Some(arquivo) = &quadro.arquivo {
            guardar(arquivo, ligado).map_err(|erro| format!("Não consegui guardar: {erro}"))?;
        }
        if ligado != quadro.ligado {
            quadro.ligado = ligado;
            if ligado {
                ouvir();
            } else {
                quadro.esquecer();
                mandar(SAIR);
            }
        }
    }
    Ok(copiados())
}

/// Copia de novo um dos textos.
#[tauri::command]
pub fn copiados_usar(id: u32) -> Result<(), String> {
    let mut quadro = quadro();
    let Some(item) = quadro.itens.iter().find(|i| i.id == id) else {
        return Err("Esse texto já saiu da lista.".into());
    };
    quadro.devolver = Some(item.texto.clone());
    if mandar(COPIAR) { Ok(()) } else { Err("Não consegui copiar.".into()) }
}

/// Esquece um dos textos ou, sem dizer qual, todos.
#[tauri::command]
pub fn copiados_esquecer(id: Option<u32>) -> Retrato {
    let mut quadro = quadro();
    match id {
        Some(id) => quadro.itens.retain(|i| i.id != id),
        None => quadro.esquecer(),
    }
    drop(quadro);
    copiados()
}

#[cfg(test)]
mod testes {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{PM_REMOVE, PeekMessageW};

    fn vazio() -> Quadro {
        Quadro { ligado: true, arquivo: None, itens: Vec::new(), proximo: 1, ignorados: 0, devolver: None }
    }

    #[test]
    #[ignore = "usa a área de transferência de verdade: rodar em outra estação de janelas"]
    fn acompanha_o_que_e_copiado_e_copia_de_novo() {
        // Quem copiou precisa atender o Windows, ou ninguém mais consegue copiar.
        let espera = || {
            for _ in 0..40 {
                let mut msg = MSG::default();
                while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
                    unsafe { DispatchMessageW(&msg) };
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        let outra = || unsafe {
            let (nada, estilo) = (PCWSTR::null(), WINDOW_EX_STYLE(0));
            let mensagens = Some(HWND_MESSAGE);
            CreateWindowExW(
                estilo,
                w!("Static"),
                nada,
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                mensagens,
                None,
                None,
                None,
            )
        };
        let programa = outra().unwrap();
        let textos = || copiados().itens.into_iter().map(|i| i.texto).collect::<Vec<_>>();

        escrever(programa, "antes de ligar");
        copiados_ligar(true).unwrap();
        espera();
        for texto in ["Rua das Palmeiras, 120", "aB3$kP9!xQ2z", "olá, coração"] {
            escrever(programa, texto);
            espera();
        }
        assert_eq!(textos(), ["olá, coração", "Rua das Palmeiras, 120"]);
        assert_eq!(copiados().ignorados, 1);

        copiados_usar(copiados().itens[1].id).unwrap();
        espera();
        assert_eq!(ler(programa).as_deref(), Some("Rua das Palmeiras, 120"));

        copiados_ligar(false).unwrap();
        espera();
        escrever(programa, "depois de desligar");
        espera();
        assert_eq!(textos(), [""; 0]);
        copiados_ligar(true).unwrap();
        espera();
        escrever(programa, "de novo");
        espera();
        assert_eq!(textos(), ["de novo"]);
    }

    #[test]
    fn senhas_chaves_e_cartoes_ficam_de_fora() {
        for texto in [
            "Abc12345",
            "minha$enha9",
            "S3nh@F0rte!",
            "sk-1234567890abcdef1234",
            "ghp_abcdefghijklmnop1234",
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.abc",
            "-----BEGIN PRIVATE KEY-----\nabc",
            "4111 1111 1111 1111",
            "5555-5555-5555-4444",
            "DB_PASSWORD=uvaverde",
            "usuario: leo\nsenha: abacaxi",
            "  Tr0ub4dor&3  ",
        ] {
            assert!(secreto(texto), "{texto}");
        }
    }

    #[test]
    fn o_que_se_copia_todo_dia_e_guardado() {
        for texto in [
            "Bom dia, tudo bem?",
            "https://github.com/Leozinnh/pingo?tab=1&Q=2#Topo",
            "C:\\Users\\Leo\\Projeto2\\Arquivo.txt",
            "contato2@Exemplo.com.br",
            "Relatorio_Final2024.pdf",
            "npm install three@0.180",
            "const total = itens.length;",
            "a005407",
            "3fa85f64-5717-4562-b3fc-2c963f66afa6",
            "11999998888",
            "123.456.789-00",
            "Esqueci minha senha: o que fazer agora?",
            "useState",
            "minha_variavel",
            "192.168.0.10:3000",
        ] {
            assert!(!secreto(texto), "{texto}");
        }
    }

    #[test]
    fn repetido_volta_para_o_comeco_e_a_lista_tem_fim() {
        let mut q = vazio();
        for n in 0..30 {
            q.copiou(format!("texto {n}"), n);
        }
        assert_eq!(q.itens.len(), MAXIMO);
        assert_eq!(q.itens[0].texto, "texto 29");
        q.copiou("texto 15".into(), 99);
        assert_eq!((q.itens.len(), q.itens[0].texto.as_str()), (MAXIMO, "texto 15"));
        q.copiou("   \n".into(), 100);
        q.copiou("Abc12345".into(), 101);
        assert_eq!((q.itens[0].quando, q.ignorados), (99, 1));
        q.esquecer();
        assert!(q.itens.is_empty() && q.ignorados == 0);
    }
}
