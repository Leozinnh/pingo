//! A janela da tela de descanso, uma em cada monitor, desenhada por nós.
//!
//! O Pingo senta em uma linha de luz que atravessa a tela. Ela é o tempo que falta: apaga das
//! pontas para o meio, até chegar nele.

use std::cell::RefCell;
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, DT_CENTER, DeleteObject, EndPaint, EnumDisplayMonitors, GetDC, GetMonitorInfoW, HDC,
    HFONT, HMONITOR, MONITORINFO, PAINTSTRUCT, ReleaseDC, SRCCOPY, SetBkMode, StretchBlt, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, VK_ESCAPE, VK_F4,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetForegroundWindow, GetMessageW,
    HWND_BOTTOM, IDC_ARROW, LoadCursorW, MSG, PostQuitMessage, RegisterClassW, SPI_GETCLIENTAREAANIMATION,
    SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetForegroundWindow, SetTimer,
    SetWindowPos, ShowWindow, SystemParametersInfoW, WINDOW_EX_STYLE, WM_CAPTURECHANGED, WM_CLOSE,
    WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_SYSKEYDOWN, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{BOOL, Result, w};

use super::ciclo::{MINUTO, Ms};
use super::descanso::{SAIDA_DE_EMERGENCIA, sugestao};
use super::relogio;
use crate::mascote::{
    Anim, Area, Cor, Folha, Lado, Pincel, ROXO, TEXTO, TEXTO_FRACO, Tela, cor_da_luz, cores_rgb, fonte,
};

const FUNDO_ALTO: Cor = [36, 23, 70];
const FUNDO_BAIXO: Cor = [12, 8, 24];
const LINHA_APAGADA: Cor = [66, 48, 112];

// Medidas do quadro do meio, antes da escala do monitor.
const LARGURA: f64 = 780.0;
const ALTURA: f64 = 640.0;
/// A linha onde ele senta.
const LINHA: f64 = 310.0;
const GROSSURA: f64 = 3.0;
const BOTAO: Area = Area { x: 260.0, y: 552.0, l: 260.0, a: 46.0 };
const TAMANHO_DO_PINGO: f64 = 1.45;

/// Segundos segurando o botão ou Esc até sair.
const SEGURAR: f64 = 5.0;
const RELOGIO_MS: u32 = 50;
/// A comemoração, antes de ele sentar.
const FESTA: f64 = 4.0;

/// A saída de emergência: só vale se segurarem sem parar.
#[derive(Default)]
struct Segurar {
    desde: Option<Ms>,
}

impl Segurar {
    /// Quanto já segurou, de 0 a 1.
    fn passo(&mut self, apertado: bool, agora: Ms) -> f64 {
        if !apertado {
            self.desde = None;
            return 0.0;
        }
        let desde = *self.desde.get_or_insert(agora);
        ((agora - desde) as f64 / 1000.0 / SEGURAR).min(1.0)
    }
}

/// O que está escrito na tela agora. Só quando isto muda o texto é redesenhado.
#[derive(Clone, Copy, PartialEq)]
struct Escrito {
    /// Segundos que faltam.
    resta: u64,
    vez: u64,
    segurou: f64,
}

/// A parte que muda a cada quadro.
struct Instante {
    escrito: Escrito,
    /// Tempo que falta, de 0 a 1.
    luz: f64,
    cores: [[u8; 3]; 3],
    anim: Anim,
    quadro: usize,
}

struct Fontes {
    tempo: HFONT,
    titulo: HFONT,
    texto: HFONT,
    botao: HFONT,
}

impl Drop for Fontes {
    fn drop(&mut self) {
        for fonte in [self.tempo, self.titulo, self.texto, self.botao] {
            unsafe {
                let _ = DeleteObject(fonte.into());
            }
        }
    }
}

/// As animações em um tamanho: a festa e ele sentado.
struct Elenco {
    escala: f64,
    folhas: [(Anim, Folha); 2],
}

impl Elenco {
    fn novo(escala: f64) -> Elenco {
        let abrir = |anim| std::thread::spawn(move || (anim, Folha::abrir(anim, escala, None)));
        let folhas = [Anim::Festa, Anim::Sentado(Lado::Dir)].map(abrir);
        Elenco { escala, folhas: folhas.map(|f| f.join().expect("os sprites vão dentro do programa")) }
    }
}

/// O desenho de um monitor.
struct Quadro {
    largura: i32,
    altura: i32,
    escala: f64,
    /// Canto do quadro do meio.
    canto: POINT,
    meio: Tela,
    /// O quadro do meio com os textos, sem a linha nem o Pingo.
    pronto: Vec<u8>,
    escrito: Option<Escrito>,
    /// A linha de luz, na largura do monitor.
    linha: Tela,
    fundo: Tela,
    fontes: Fontes,
    elenco: Rc<Elenco>,
    sprite: Vec<u8>,
}

impl Quadro {
    fn novo(largura: i32, altura: i32, elencos: &mut Vec<Rc<Elenco>>) -> Result<Quadro> {
        // Do mesmo tamanho aparente em qualquer monitor, e inteiro mesmo nos pequenos.
        let escala = (largura as f64 / (LARGURA + 60.0)).min(altura as f64 / (ALTURA + 160.0)).max(0.3);
        let px = |v: f64| (v * escala).round() as i32;
        // Acima do dobro as imagens não têm mais detalhe para mostrar.
        let do_pingo = (TAMANHO_DO_PINGO * escala).min(2.0);
        let elenco = match elencos.iter().find(|e| e.escala == do_pingo) {
            Some(elenco) => elenco.clone(),
            None => {
                elencos.push(Rc::new(Elenco::novo(do_pingo)));
                elencos[elencos.len() - 1].clone()
            }
        };
        let meio = Tela::nova(px(LARGURA) as usize, px(ALTURA) as usize)?;
        unsafe { SetBkMode(meio.dc, TRANSPARENT) };
        let mut fundo = Tela::nova(4, altura.max(1) as usize)?;
        for (y, linha) in fundo.pixels().as_chunks_mut::<16>().0.iter_mut().enumerate() {
            let [r, g, b] = cor_do_fundo(y as i32, altura);
            linha.as_chunks_mut::<4>().0.fill([b, g, r, 255]);
        }
        let texto = w!("Segoe UI");
        let letreiro = w!("Bahnschrift");
        Ok(Quadro {
            largura,
            altura,
            escala,
            canto: POINT { x: (largura - px(LARGURA)) / 2, y: (altura - px(ALTURA)) / 2 },
            meio,
            pronto: Vec::new(),
            escrito: None,
            linha: Tela::nova(largura.max(1) as usize, px(GROSSURA).max(2) as usize)?,
            fundo,
            fontes: Fontes {
                tempo: fonte(92.0 * escala, 400, letreiro),
                titulo: fonte(28.0 * escala, 600, letreiro),
                texto: fonte(17.0 * escala, 400, texto),
                botao: fonte(16.0 * escala, 600, texto),
            },
            elenco,
            sprite: Vec::new(),
        })
    }

    /// O ponto da janela está no botão de sair.
    fn no_botao(&self, x: i32, y: i32) -> bool {
        BOTAO.contem((x - self.canto.x) as f64 / self.escala, (y - self.canto.y) as f64 / self.escala)
    }

    fn escrever(&mut self, e: Escrito) {
        let passo = self.meio.largura * 4;
        for (y, linha) in self.meio.pixels().chunks_exact_mut(passo).enumerate() {
            let [r, g, b] = cor_do_fundo(y as i32 + self.canto.y, self.altura);
            linha.as_chunks_mut::<4>().0.fill([b, g, r, 255]);
        }
        let mut p = Pincel { tela: &mut self.meio, escala: self.escala };
        let linha = |y: f64, a: f64| Area { x: 0.0, y, l: LARGURA, a };

        // Cada algarismo na sua casa, para o relógio não tremer.
        let tempo = format!("{}:{:02}", e.resta / 60, e.resta % 60);
        let casa = |c: char| if c == ':' { 26.0 } else { 52.0 };
        let mut x = (LARGURA - tempo.chars().map(casa).sum::<f64>()) / 2.0;
        for c in tempo.chars() {
            let area = Area { x, y: 352.0, l: casa(c), a: 100.0 };
            p.texto(c.encode_utf8(&mut [0; 4]), area, self.fontes.tempo, TEXTO, DT_CENTER);
            x += casa(c);
        }
        let (titulo, detalhe) = sugestao(e.vez);
        p.texto(titulo, linha(456.0, 36.0), self.fontes.titulo, TEXTO, DT_CENTER);
        p.texto(detalhe, linha(492.0, 28.0), self.fontes.texto, TEXTO_FRACO, DT_CENTER);

        p.caixa(BOTAO, 14.0, ROXO, ROXO, 1.0);
        p.caixa(BOTAO.encolher(1.5, 1.5), 12.5, [38, 25, 72], [38, 25, 72], 1.0);
        let cheio = Area { l: (BOTAO.l - 3.0) * e.segurou, ..BOTAO.encolher(1.5, 1.5) };
        if cheio.l > 1.0 {
            p.caixa(cheio, 12.5, ROXO, ROXO, 1.0);
        }
        let falta = (SEGURAR * (1.0 - e.segurou)).ceil();
        let texto = if e.segurou > 0.0 { format!("Saindo em {falta}…") } else { "Segure para sair".into() };
        p.texto(&texto, BOTAO, self.fontes.botao, TEXTO, DT_CENTER);
        let dica = "Precisa do PC agora? Segure o botão, ou a tecla Esc, por 5 segundos.";
        p.texto(dica, linha(604.0, 28.0), self.fontes.texto, TEXTO_FRACO, DT_CENTER);

        self.pronto.clear();
        self.pronto.extend_from_slice(self.meio.pixels());
        self.escrito = Some(e);
    }

    /// Prepara as imagens deste instante, sem mostrar.
    fn compor(&mut self, i: &Instante) {
        if self.escrito != Some(i.escrito) {
            self.escrever(i.escrito);
        }
        self.meio.pixels().copy_from_slice(&self.pronto);

        // A linha, da largura do monitor.
        let largura = self.linha.largura;
        let pixels = self.linha.pixels();
        for x in 0..largura {
            let do_centro = ((x as f64 + 0.5) / largura as f64 * 2.0 - 1.0).abs();
            let acesa = ((i.luz - do_centro) * largura as f64 / 60.0).clamp(0.0, 1.0);
            let luz = cor_da_luz(i.cores, x as f64 / largura as f64);
            let [r, g, b] = [0, 1, 2]
                .map(|c| (LINHA_APAGADA[c] as f64 + (luz[c] as f64 - LINHA_APAGADA[c] as f64) * acesa) as u8);
            pixels[x * 4..][..4].copy_from_slice(&[b, g, r, 255]);
        }
        let (primeira, outras) = pixels.split_at_mut(largura * 4);
        outras.chunks_exact_mut(largura * 4).for_each(|l| l.copy_from_slice(primeira));

        // O mesmo trecho dela atrás do Pingo, que é desenhado por cima.
        let alto = (LINHA * self.escala).round() as usize;
        let (passo, de) = (self.meio.largura * 4, self.canto.x.max(0) as usize * 4);
        let grossura = self.linha.altura;
        let trecho = &self.linha.pixels()[de..][..passo];
        for linha in self.meio.pixels().chunks_exact_mut(passo).skip(alto).take(grossura) {
            linha.copy_from_slice(trecho);
        }

        let elenco = self.elenco.clone();
        let (_, folha) = elenco.folhas.iter().find(|(a, _)| *a == i.anim).expect("está no elenco");
        folha.compor(i.quadro, i.cores, &mut self.sprite);
        let ancora = &i.anim.ficha().ancora;
        let x0 = (LARGURA / 2.0 * self.escala - ancora.x * elenco.escala).round() as i32;
        let y0 = alto as i32 - (ancora.y * elenco.escala).round() as i32;
        let linhas = self.meio.altura as i32;
        let pixels = self.meio.pixels();
        for (n, origem) in self.sprite.chunks_exact(folha.largura * 4).enumerate() {
            let y = y0 + n as i32;
            if !(0..linhas).contains(&y) {
                continue;
            }
            let destino = &mut pixels[y as usize * passo + x0.max(0) as usize * 4..];
            for (de, para) in origem.as_chunks::<4>().0.iter().zip(destino.as_chunks_mut::<4>().0) {
                let resto = 255 - de[3] as u32;
                for c in 0..3 {
                    para[c] = (de[c] as u32 + para[c] as u32 * resto / 255).min(255) as u8;
                }
            }
        }
    }

    fn pintar_fundo(&self, dc: HDC) {
        unsafe {
            let _ = StretchBlt(
                dc,
                0,
                0,
                self.largura,
                self.altura,
                Some(self.fundo.dc),
                0,
                0,
                4,
                self.altura,
                SRCCOPY,
            );
        }
    }

    fn pintar(&self, dc: HDC) {
        let POINT { x, y } = self.canto;
        let (l, a) = (self.meio.largura as i32, self.meio.altura as i32);
        let (alto, grossura) = (y + (LINHA * self.escala).round() as i32, self.linha.altura as i32);
        let depois = x + l;
        unsafe {
            let _ = BitBlt(dc, 0, alto, x, grossura, Some(self.linha.dc), 0, 0, SRCCOPY);
            let resto = self.largura - depois;
            let _ = BitBlt(dc, depois, alto, resto, grossura, Some(self.linha.dc), depois, 0, SRCCOPY);
            let _ = BitBlt(dc, x, y, l, a, Some(self.meio.dc), 0, 0, SRCCOPY);
        }
    }
}

fn cor_do_fundo(y: i32, altura: i32) -> Cor {
    let t = (y as f64 / altura.max(1) as f64).clamp(0.0, 1.0);
    [0, 1, 2]
        .map(|c| (FUNDO_ALTO[c] as f64 + (FUNDO_BAIXO[c] as f64 - FUNDO_ALTO[c] as f64) * t).round() as u8)
}

struct Janela {
    hwnd: HWND,
    area: RECT,
    quadro: Quadro,
}

struct Cobertura {
    /// Dona das outras, nunca aparece. Com ela, as da frente ficam fora da barra de tarefas.
    dona: HWND,
    janelas: Vec<Janela>,
    elencos: Vec<Rc<Elenco>>,
    inicio: Ms,
    fim: Ms,
    /// O Windows está ajustado para não animar.
    parada: bool,
    pequena: bool,
    apertado: bool,
    segurar: Segurar,
    tiques: u32,
}

thread_local! {
    static COBERTURA: RefCell<Option<Cobertura>> = const { RefCell::new(None) };
}

fn com_cobertura<T>(usar: impl FnOnce(&mut Cobertura) -> T) -> Option<T> {
    COBERTURA.with(|c| c.try_borrow_mut().ok()?.as_mut().map(usar))
}

/// Em desenvolvimento, `PINGO_DESCANSO=pequeno` abre uma janela pequena, atrás das outras.
fn pequena() -> bool {
    cfg!(debug_assertions) && std::env::var_os("PINGO_DESCANSO").is_some_and(|v| v == "pequeno")
}

/// Cobre todos os monitores por este tempo. Só volta quando acabar.
pub fn cobrir(resta: Ms) -> Result<()> {
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: GetModuleHandleW(None)?.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("PingoDescanso"),
            ..Default::default()
        };
        RegisterClassW(&classe);
        let dona = janela(RECT::default(), None, WINDOW_EX_STYLE(0))?;
        let mut animar = BOOL(1);
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(&raw mut animar as _),
            Default::default(),
        );
        let inicio = relogio::agora();
        let mut cobertura = Cobertura {
            dona,
            janelas: Vec::new(),
            elencos: Vec::new(),
            inicio,
            fim: inicio + resta,
            parada: !animar.as_bool(),
            pequena: pequena(),
            apertado: false,
            segurar: Segurar::default(),
            tiques: 0,
        };
        cobertura.acompanhar_monitores()?;
        COBERTURA.set(Some(cobertura));
        SetTimer(Some(dona), 1, RELOGIO_MS, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

unsafe fn janela(area: RECT, dona: Option<HWND>, extra: WINDOW_EX_STYLE) -> Result<HWND> {
    unsafe {
        CreateWindowExW(
            extra,
            w!("PingoDescanso"),
            w!("Descanso do Pingo"),
            WS_POPUP,
            area.left,
            area.top,
            area.right - area.left,
            area.bottom - area.top,
            dona,
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )
    }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ponto = || (lparam.0 as i16 as i32, (lparam.0 >> 16) as i16 as i32);
    match msg {
        WM_TIMER => match com_cobertura(|c| c.tique()) {
            Some(Continua::Sim) | None => {}
            Some(Continua::Acabou) => unsafe { PostQuitMessage(0) },
            // Não espera por mais nada: quem segurou precisa do PC agora.
            Some(Continua::Emergencia) => std::process::exit(SAIDA_DE_EMERGENCIA),
        },
        WM_LBUTTONDOWN if com_cobertura(|c| c.no_botao(hwnd, ponto())) == Some(true) => {
            com_cobertura(|c| c.apertado = true);
            unsafe { SetCapture(hwnd) };
        }
        WM_MOUSEMOVE => {
            com_cobertura(|c| c.apertado &= c.no_botao(hwnd, ponto()));
        }
        WM_LBUTTONUP => {
            com_cobertura(|c| c.apertado = false);
            unsafe {
                let _ = ReleaseCapture();
            }
        }
        WM_CAPTURECHANGED => {
            com_cobertura(|c| c.apertado = false);
        }
        WM_PAINT => unsafe {
            let mut pintura = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut pintura);
            com_cobertura(|c| {
                if let Some(j) = c.janelas.iter().find(|j| j.hwnd == hwnd) {
                    j.quadro.pintar_fundo(dc);
                    j.quadro.pintar(dc);
                }
            });
            let _ = EndPaint(hwnd, &pintura);
        },
        WM_ERASEBKGND => return LRESULT(1),
        // Alt+F4 sairia sem segurar. Nenhuma outra tecla é tratada, nem aqui nem no sistema.
        WM_SYSKEYDOWN if wparam.0 == VK_F4.0 as usize => {}
        // Vindo de fora, como do Gerenciador de Tarefas, sai na hora.
        WM_CLOSE => std::process::exit(SAIDA_DE_EMERGENCIA),
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

enum Continua {
    Sim,
    Acabou,
    Emergencia,
}

impl Cobertura {
    fn no_botao(&self, hwnd: HWND, (x, y): (i32, i32)) -> bool {
        self.janelas.iter().any(|j| j.hwnd == hwnd && j.quadro.no_botao(x, y))
    }

    fn tique(&mut self) -> Continua {
        self.tiques += 1;
        if self.tiques.is_multiple_of(1000 / RELOGIO_MS) {
            // Se um monitor novo não puder ser coberto agora, tenta de novo em um segundo.
            let _ = self.acompanhar_monitores();
        }
        let agora = relogio::agora();
        if agora >= self.fim {
            return Continua::Acabou;
        }
        // Consulta a tecla em vez de esperar por ela: funciona mesmo sem o teclado estar aqui.
        let esc = unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0
            && (!self.pequena || self.janelas.iter().any(|j| j.hwnd == unsafe { GetForegroundWindow() }));
        let segurou = self.segurar.passo(self.apertado || esc, relogio::real());
        if segurou >= 1.0 {
            return Continua::Emergencia;
        }
        let instante = self.instante(agora, segurou);
        for j in &mut self.janelas {
            j.quadro.compor(&instante);
            unsafe {
                let dc = GetDC(Some(j.hwnd));
                j.quadro.pintar(dc);
                ReleaseDC(Some(j.hwnd), dc);
            }
        }
        Continua::Sim
    }

    fn instante(&self, agora: Ms, segurou: f64) -> Instante {
        let resta = self.fim.saturating_sub(agora);
        let passou = (agora - self.inicio) as f64 / 1000.0;
        let (anim, passou) = match passou {
            _ if self.parada => (Anim::Sentado(Lado::Dir), 0.0),
            p if p < FESTA => (Anim::Festa, p),
            p => (Anim::Sentado(Lado::Dir), p - FESTA),
        };
        let ficha = anim.ficha();
        Instante {
            escrito: Escrito {
                resta: resta.div_ceil(1000),
                vez: (agora - self.inicio) / MINUTO + self.fim,
                segurou,
            },
            luz: resta as f64 / (self.fim - self.inicio).max(1) as f64,
            cores: cores_rgb(passou),
            anim,
            quadro: (passou * ficha.fps) as usize % ficha.quadros,
        }
    }

    /// Uma janela por monitor. Refaz todas quando um deles é ligado, desligado ou muda.
    fn acompanhar_monitores(&mut self) -> Result<()> {
        let areas = if self.pequena {
            vec![RECT { left: 30, top: 30, right: 870, bottom: 670 }]
        } else {
            monitores()
        };
        // Sem nenhum monitor (todos desligados), espera um voltar.
        if areas.is_empty() || self.janelas.iter().map(|j| j.area).eq(areas.iter().copied()) {
            return Ok(());
        }
        let extra = if self.pequena { WS_EX_NOACTIVATE } else { WS_EX_TOPMOST };
        let instante = self.instante(relogio::agora(), 0.0);
        let mut novas = Vec::new();
        for area in areas {
            let (largura, altura) = (area.right - area.left, area.bottom - area.top);
            let mut quadro = Quadro::novo(largura, altura, &mut self.elencos)?;
            quadro.compor(&instante);
            novas.push(Janela { hwnd: unsafe { janela(area, Some(self.dona), extra)? }, area, quadro });
        }
        let antigas = std::mem::replace(&mut self.janelas, novas);
        self.apertado = false;
        unsafe {
            for j in &self.janelas {
                if self.pequena {
                    let como = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
                    let _ = SetWindowPos(j.hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, como);
                } else {
                    let _ = ShowWindow(j.hwnd, SW_SHOW);
                }
            }
            if !self.pequena {
                // Para o que estiver sendo digitado não ir para uma janela que ninguém vê.
                let _ = SetForegroundWindow(self.janelas[0].hwnd);
            }
            for j in antigas {
                let _ = DestroyWindow(j.hwnd);
            }
        }
        Ok(())
    }
}

/// A área inteira de cada monitor ligado.
fn monitores() -> Vec<RECT> {
    unsafe extern "system" fn anotar(monitor: HMONITOR, _: HDC, _: *mut RECT, lista: LPARAM) -> BOOL {
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: `lista` é o vetor logo abaixo, que vive até `EnumDisplayMonitors` voltar.
        unsafe {
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                (*(lista.0 as *mut Vec<RECT>)).push(info.rcMonitor);
            }
        }
        true.into()
    }
    let mut areas: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(anotar), LPARAM(&raw mut areas as isize));
    }
    areas
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_sai_segurando_cinco_segundos_seguidos() {
        let mut s = Segurar::default();
        // Quase: solta antes da hora, e tem de começar de novo.
        for agora in (0..4900).step_by(50) {
            assert!(s.passo(true, agora) < 1.0);
        }
        assert_eq!(s.passo(false, 4950), 0.0);
        let saiu = (5000..).step_by(50).find(|&agora| s.passo(true, agora) >= 1.0);
        assert_eq!(saiu, Some(10_000));
    }

    #[test]
    fn cabe_e_tem_saida_visivel_em_qualquer_monitor() {
        let mut elencos = vec![];
        for (l, a) in [(640, 480), (1366, 768), (1920, 1080), (1080, 1920), (3440, 1440)] {
            let q = Quadro::novo(l, a, &mut elencos).unwrap();
            assert!(q.canto.x >= 0 && q.canto.y >= 0, "{l}x{a}");
            let centro = |v: f64| (v * q.escala) as i32;
            let (x, y) = (centro(BOTAO.x + BOTAO.l / 2.0), centro(BOTAO.y + BOTAO.a / 2.0));
            assert!(q.no_botao(q.canto.x + x, q.canto.y + y) && !q.no_botao(5, 5), "{l}x{a}");
        }
    }

    /// Desenha sem abrir janela. `PINGO_FOTOS` é a pasta de destino.
    #[test]
    #[ignore = "só para ver como ficou"]
    fn fotos() {
        let pasta = std::path::PathBuf::from(std::env::var("PINGO_FOTOS").unwrap());
        let mut elencos = vec![];
        for (nome, l, a, resta, segurou, anim, quadro) in [
            ("inicio", 1920, 1080, 298, 0.0, Anim::Festa, 14),
            ("meio", 1920, 1080, 154, 0.0, Anim::Sentado(Lado::Dir), 10),
            ("saindo", 1920, 1080, 151, 0.45, Anim::Sentado(Lado::Dir), 30),
            ("pequeno", 1366, 768, 65, 0.0, Anim::Sentado(Lado::Dir), 50),
            ("em-pe", 1080, 1920, 200, 0.0, Anim::Sentado(Lado::Dir), 50),
        ] {
            let mut q = Quadro::novo(l, a, &mut elencos).unwrap();
            q.compor(&Instante {
                escrito: Escrito { resta, vez: resta, segurou },
                luz: resta as f64 / 300.0,
                cores: cores_rgb(1.0),
                anim,
                quadro,
            });
            let mut foto = Tela::nova(l as usize, a as usize).unwrap();
            q.pintar_fundo(foto.dc);
            q.pintar(foto.dc);
            foto.salvar(&pasta.join(format!("descanso-{nome}.bmp")));
        }
    }
}
