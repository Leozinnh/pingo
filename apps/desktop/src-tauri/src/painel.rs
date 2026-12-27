//! A janela do painel, onde ficam as listas, o Pomodoro e a conversa. A tela é feita em TypeScript, em `painel/`.
//!
//! Ela só existe enquanto está aberta: cada janela destas carrega um navegador, que pesa
//! mais que o Pingo inteiro.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use tauri::window::Color;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Theme, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use windows::Win32::Foundation::COLORREF;
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWINDOWATTRIBUTE, DwmSetWindowAttribute,
};

use crate::listas::Listas;

pub const NOME: &str = "painel";
/// `--fundo-alto` e `--contorno`, de `painel/src/tema.css`.
const FUNDO: Color = Color(0x17, 0x1b, 0x38, 0xff);
const CONTORNO: Color = Color(0x4d, 0x57, 0x96, 0xff);
const LARGURA: f64 = 500.0;
const ALTURA: f64 = 720.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aba {
    Listas,
    Agenda,
    Compras,
    Desejos,
    Notas,
    Pomodoro,
    Conversa,
    Pc,
    Dev,
}

impl Aba {
    /// O nome da aba em `painel/src/main.ts`.
    fn nome(self) -> &'static str {
        match self {
            Aba::Listas => "listas",
            Aba::Agenda => "agenda",
            Aba::Compras => "compras",
            Aba::Desejos => "desejos",
            Aba::Notas => "notas",
            Aba::Pomodoro => "pomodoro",
            Aba::Conversa => "conversa",
            Aba::Pc => "pc",
            Aba::Dev => "dev",
        }
    }
}

/// O canto fica em pixels do monitor; o tamanho, em pixels a 100%, para valer em qualquer escala.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Lugar {
    x: i32,
    y: i32,
    largura: f64,
    altura: f64,
    maximizada: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Preferencias {
    atalho: bool,
    lugar: Option<Lugar>,
}

impl Default for Preferencias {
    fn default() -> Self {
        Preferencias { atalho: true, lugar: None }
    }
}

/// O que o painel lembra entre uma abertura e outra, em `painel.json`.
pub struct Painel {
    arquivo: PathBuf,
    preferencias: Mutex<Preferencias>,
    /// Onde o navegador guarda os arquivos dele; `None` é o lugar de sempre.
    navegador: Option<PathBuf>,
}

impl Painel {
    pub fn novo(dados: &Path, em_teste: bool) -> Painel {
        let arquivo = dados.join("painel.json");
        let preferencias = std::fs::read_to_string(&arquivo)
            .ok()
            .and_then(|texto| serde_json::from_str(&texto).ok())
            .unwrap_or_default();
        Painel {
            arquivo,
            preferencias: Mutex::new(preferencias),
            navegador: em_teste.then(|| dados.join("navegador")),
        }
    }

    fn preferencias(&self) -> MutexGuard<'_, Preferencias> {
        self.preferencias.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn mudar(&self, mudar: impl FnOnce(&mut Preferencias)) -> std::io::Result<()> {
        let mut preferencias = self.preferencias();
        let antes = preferencias.clone();
        mudar(&mut preferencias);
        if *preferencias == antes {
            return Ok(());
        }
        if let Some(pasta) = self.arquivo.parent() {
            std::fs::create_dir_all(pasta)?;
        }
        std::fs::write(&self.arquivo, serde_json::to_string_pretty(&*preferencias)?)
    }

    pub fn quer_atalho(&self) -> bool {
        self.preferencias().atalho
    }

    pub fn escolheu_atalho(&self, ligar: bool) -> std::io::Result<()> {
        self.mudar(|p| p.atalho = ligar)
    }

    /// Guarda onde a janela está. Se não der, na próxima vez ela abre no lugar anterior.
    fn lembrar(&self, janela: &WebviewWindow) {
        // Fora do `if let`, que seguraria a trava até o fim e travaria o `mudar`.
        let antes = self.preferencias().lugar;
        if let Ok(Some(lugar)) = lugar_de(janela, antes) {
            let _ = self.mudar(|p| p.lugar = Some(lugar));
        }
    }
}

/// Abre o painel nesta aba, ou traz para a frente o que já estiver aberto.
pub fn abrir(programa: &AppHandle, aba: Aba) {
    let programa = programa.clone();
    // Criar a janela na linha de execução que atende o Windows travaria o programa.
    std::thread::spawn(move || {
        if let Err(erro) = mostrar(&programa, aba) {
            eprintln!("não consegui abrir o painel: {erro}");
        }
    });
}

fn mostrar(programa: &AppHandle, aba: Aba) -> tauri::Result<()> {
    if let Some(janela) = programa.get_webview_window(NOME) {
        janela.emit("abrir-aba", aba.nome())?;
        janela.unminimize()?;
        janela.show()?;
        return janela.set_focus();
    }
    let painel = programa.state::<Painel>();
    let pagina = WebviewUrl::App(format!("index.html#{}", aba.nome()).into());
    let mut nova = WebviewWindowBuilder::new(programa, NOME, pagina)
        .title("Pingo")
        .theme(Some(Theme::Dark))
        // Sem isto a janela pisca em branco antes de a página aparecer.
        .background_color(FUNDO)
        .min_inner_size(400.0, 400.0)
        .visible(false);
    if let Some(pasta) = &painel.navegador {
        nova = nova.data_directory(pasta.clone());
    }
    let janela = nova.build()?;
    pintar_moldura(&janela);
    let lugar = painel.preferencias().lugar;
    colocar(&janela, lugar)?;

    let programa = programa.clone();
    let observada = janela.clone();
    janela.on_window_event(move |evento| match evento {
        // Perder o foco também conta: fechar o Pingo pelo menu não passa pelo fechar da janela.
        WindowEvent::Focused(false) | WindowEvent::CloseRequested { .. } => {
            programa.state::<Painel>().lembrar(&observada);
        }
        WindowEvent::Destroyed => programa.state::<Listas>().fechar(),
        _ => {}
    });
    janela.show()?;
    janela.set_focus()
}

pub fn aberto(programa: &AppHandle) -> bool {
    programa.get_webview_window(NOME).is_some()
}

/// Uma janela que nunca aparece, para usar o código do painel por um instante. Quem pede, fecha.
pub fn escondida(programa: &AppHandle, nome: &str, pagina: &str) -> tauri::Result<WebviewWindow> {
    let mut nova = WebviewWindowBuilder::new(programa, nome, WebviewUrl::App(pagina.into()))
        .visible(false)
        .focused(false)
        .skip_taskbar(true);
    if let Some(pasta) = &programa.state::<Painel>().navegador {
        nova = nova.data_directory(pasta.clone());
    }
    nova.build()
}

/// Barra de título e borda nas cores do Pingo. Antes do Windows 11 elas ficam só escuras.
fn pintar_moldura(janela: &WebviewWindow) {
    let Ok(hwnd) = janela.hwnd() else { return };
    let pintar = |parte: DWMWINDOWATTRIBUTE, Color(r, g, b, _): Color| {
        let cor = COLORREF(u32::from_le_bytes([r, g, b, 0]));
        unsafe {
            let _ = DwmSetWindowAttribute(hwnd, parte, (&raw const cor).cast(), size_of_val(&cor) as u32);
        }
    };
    pintar(DWMWA_CAPTION_COLOR, FUNDO);
    pintar(DWMWA_BORDER_COLOR, CONTORNO);
}

/// Onde a janela está agora. Minimizada ela não tem lugar, e maximizada vale o de `antes`.
fn lugar_de(janela: &WebviewWindow, antes: Option<Lugar>) -> tauri::Result<Option<Lugar>> {
    if janela.is_minimized()? {
        return Ok(None);
    }
    if janela.is_maximized()? {
        return Ok(antes.map(|lugar| Lugar { maximizada: true, ..lugar }));
    }
    let canto = janela.outer_position()?;
    let LogicalSize { width: largura, height: altura } =
        janela.inner_size()?.to_logical(janela.scale_factor()?);
    Ok(Some(Lugar { x: canto.x, y: canto.y, largura, altura, maximizada: false }))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    x: i32,
    y: i32,
    l: i32,
    a: i32,
}

/// Coloca a janela no lugar da última vez ou, na primeira, no meio da tela.
fn colocar(janela: &WebviewWindow, lugar: Option<Lugar>) -> tauri::Result<()> {
    let monitores = janela.available_monitors()?;
    let areas: Vec<Area> = monitores
        .iter()
        .map(|m| {
            let util = m.work_area();
            Area {
                x: util.position.x,
                y: util.position.y,
                l: util.size.width as i32,
                a: util.size.height as i32,
            }
        })
        .collect();
    let guardado = lugar.and_then(|l| Some((l, monitor_de(l.x, l.y, &areas)?)));
    // Vai primeiro para o monitor certo, porque a escala dele decide o tamanho.
    if let Some((lugar, _)) = guardado {
        janela.set_position(PhysicalPosition::new(lugar.x, lugar.y))?;
    }
    let (largura, altura) = lugar.map_or((LARGURA, ALTURA), |l| (l.largura, l.altura));
    janela.set_size(LogicalSize::new(largura, altura))?;

    let principal = janela.primary_monitor()?;
    let i = guardado.map(|(_, i)| i).or_else(|| {
        monitores.iter().position(|m| principal.as_ref().is_some_and(|p| p.position() == m.position()))
    });
    let Some(area) = i.or(Some(0)).and_then(|i| areas.get(i)) else { return Ok(()) };
    let (fora, dentro) = (janela.outer_size()?, janela.inner_size()?);
    let moldura = (fora.width - dentro.width, fora.height - dentro.height);
    let tamanho = (fora.width as i32, fora.height as i32);
    let certa = encaixar(guardado.map(|(l, _)| (l.x, l.y)), tamanho, *area);
    janela.set_size(PhysicalSize::new(certa.l as u32 - moldura.0, certa.a as u32 - moldura.1))?;
    janela.set_position(PhysicalPosition::new(certa.x, certa.y))?;
    if lugar.is_some_and(|l| l.maximizada) {
        janela.maximize()?;
    }
    Ok(())
}

/// O monitor em que está o começo da barra de título, por onde se arrasta a janela.
fn monitor_de(x: i32, y: i32, monitores: &[Area]) -> Option<usize> {
    // Um pouco para dentro: encostada na lateral, a borda invisível da janela passa da tela.
    let (x, y) = (x + 60, y + 10);
    monitores.iter().position(|m| (m.x..m.x + m.l).contains(&x) && (m.y..m.y + m.a).contains(&y))
}

/// A janela inteira dentro do monitor, no meio dele se não houver `canto`.
fn encaixar(canto: Option<(i32, i32)>, (l, a): (i32, i32), monitor: Area) -> Area {
    /// A borda invisível que o Windows põe dos lados da janela pode sair da tela.
    const BORDA: i32 = 12;
    let (l, a) = (l.min(monitor.l), a.min(monitor.a));
    let (x, y) = canto.unwrap_or((monitor.x + (monitor.l - l) / 2, monitor.y + (monitor.a - a) / 2));
    Area {
        x: x.min(monitor.x + monitor.l - l + BORDA).max(monitor.x - BORDA),
        y: y.min(monitor.y + monitor.a - a).max(monitor.y),
        l,
        a,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const PRINCIPAL: Area = Area { x: 0, y: 0, l: 1920, a: 1032 };
    const ESQUERDA: Area = Area { x: -1280, y: 100, l: 1280, a: 672 };

    #[test]
    fn volta_ao_mesmo_lugar_se_o_monitor_ainda_existe() {
        assert_eq!(monitor_de(-1000, 200, &[PRINCIPAL, ESQUERDA]), Some(1));
        assert_eq!(
            encaixar(Some((-1000, 200)), (480, 500), ESQUERDA),
            Area { x: -1000, y: 200, l: 480, a: 500 }
        );
        // Encostada na esquerda da tela, com a borda invisível para fora.
        assert_eq!(monitor_de(-8, 0, &[PRINCIPAL]), Some(0));
        assert_eq!(encaixar(Some((-8, 0)), (480, 700), PRINCIPAL).x, -8);
    }

    #[test]
    fn sem_o_monitor_abre_no_meio_e_nunca_maior_que_a_tela() {
        assert_eq!(monitor_de(-1000, 200, &[PRINCIPAL]), None);
        assert_eq!(encaixar(None, (480, 700), PRINCIPAL), Area { x: 720, y: 166, l: 480, a: 700 });
        // Um PC de 1366x768 a 150%.
        let pequeno = Area { x: 0, y: 0, l: 1366, a: 696 };
        assert_eq!(encaixar(Some((900, 300)), (690, 1050), pequeno), Area { x: 688, y: 0, l: 690, a: 696 });
    }

    #[test]
    fn lembra_as_preferencias_e_ignora_arquivo_estragado() {
        let pasta = std::env::temp_dir().join(format!("pingo-painel-{}", std::process::id()));
        let painel = Painel::novo(&pasta, true);
        assert!(painel.quer_atalho());
        painel.escolheu_atalho(false).unwrap();
        assert!(!Painel::novo(&pasta, true).quer_atalho());
        std::fs::write(pasta.join("painel.json"), "{ quebrado").unwrap();
        assert!(Painel::novo(&pasta, true).quer_atalho());
        std::fs::remove_dir_all(pasta).unwrap();
    }
}
