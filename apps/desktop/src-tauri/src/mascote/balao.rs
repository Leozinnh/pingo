//! O balão de fala do Pingo: uma janelinha transparente que aparece em cima dele, não
//! recebe cliques nem o teclado e some sozinha.
//!
//! Serve a qualquer texto: `dizer` mostra, `seguir` mantém o balão junto do Pingo e
//! `calar` o tira da tela. `avisar` é para o que não pode passar batido: fica bem mais tempo.
//! Calado, ele não ocupa memória nem processador.

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, CreateFontIndirectW, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER,
    DT_LEFT, DT_NOPREFIX, DT_WORDBREAK, DeleteDC, DeleteObject, DrawTextW, FW_MEDIUM, HBITMAP, HDC, HFONT,
    HGDIOBJ,
    LOGFONTW, MONITOR_DEFAULTTONEAREST, MonitorFromPoint, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SW_SHOWNOACTIVATE, ShowWindow, ULW_ALPHA,
    UpdateLayeredWindow, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Result, w};

// Medidas a 100% de escala do monitor. O tamanho do Pingo não conta: a letra é para ler.
const LETRA: f64 = 16.0;
const LARGURA_DO_TEXTO: f64 = 250.0;
const MARGEM: (f64, f64) = (18.0, 13.0);
const CANTO: f64 = 16.0;
const PONTA: f64 = 12.0;
const SOMBRA: f64 = 13.0;
/// Entre a ponta do balão e a cabeça do Pingo.
const FOLGA: f64 = 2.0;
/// Grossura da borda roxa, a 100%.
const LINHA: f64 = 2.0;

// Em RGB. O fundo é a barriga do Pingo num leve degradê; a borda, o roxo do moletom.
const FUNDO_ALTO: [f64; 3] = [251.0, 250.0, 255.0];
const FUNDO_BAIXO: [f64; 3] = [237.0, 231.0, 252.0];
const BORDA: [f64; 3] = [150.0, 112.0, 236.0];
const TEXTO: [f64; 3] = [29.0, 33.0, 69.0];
/// A sombra puxa para o roxo do Pingo, não para o cinza.
const SOMBRA_COR: [f64; 3] = [82.0, 60.0, 140.0];

/// Segundos para aparecer e para sumir.
const APARECER: f64 = 0.18;
const SUMIR: f64 = 0.25;
/// Segundos que um aviso espera por um clique.
pub const AVISO: f64 = 30.0;
/// Os que contam uma novidade e não pedem nada ficam menos.
pub const NOVIDADE: f64 = 14.0;

/// Onde o balão pode ficar: a tela sem a barra de tarefas.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub esquerda: f64,
    pub topo: f64,
    pub direita: f64,
    pub base: f64,
}

#[derive(Default)]
pub struct Balao {
    fala: Option<Fala>,
}

struct Fala {
    texto: String,
    passou: f64,
    dura: f64,
    aviso: bool,
    janela: Option<Janela>,
}

impl Balao {
    /// Troca o que ele está dizendo e devolve por quantos segundos o balão fica.
    pub fn dizer(&mut self, texto: &str) -> f64 {
        let dura = tempo_de_leitura(texto);
        self.fala = Some(Fala { texto: texto.into(), passou: 0.0, dura, aviso: false, janela: None });
        dura
    }

    /// Mostra um aviso por estes segundos, no lugar do que ele estiver dizendo.
    pub fn avisar(&mut self, texto: &str, dura: f64) {
        self.fala = Some(Fala { texto: texto.into(), passou: 0.0, dura, aviso: true, janela: None });
    }

    /// Já deu tempo de ler o que está nele.
    pub fn lido(&self) -> bool {
        self.fala.as_ref().is_some_and(|f| f.passou >= tempo_de_leitura(&f.texto))
    }

    pub fn avisando(&self) -> bool {
        self.fala.as_ref().is_some_and(|f| f.aviso)
    }

    pub fn aberto(&self) -> bool {
        self.fala.is_some()
    }

    /// Ainda está dizendo o texto, e não só esperando alguém ler.
    pub fn falando(&self) -> bool {
        self.fala.as_ref().is_some_and(|f| f.passou < tempo_de_fala(f.texto.chars().count()))
    }

    pub fn calar(&mut self) {
        self.fala = None;
    }

    /// Está aparecendo ou sumindo, e precisa de mais quadros por segundo.
    pub fn animando(&self) -> bool {
        self.fala.as_ref().is_some_and(|f| f.passou < APARECER || f.passou > f.dura - SUMIR)
    }

    /// Avança `dt` segundos, com a ponta em cima deste lugar.
    pub fn seguir(&mut self, x: f64, y: f64, area: Area, dt: f64) {
        let Some(fala) = &mut self.fala else { return };
        if fala.janela.is_none() {
            // Sem memória para o balão, ele só não fala.
            fala.janela = Janela::nova(&fala.texto, x, y).ok();
        } else {
            fala.passou += dt;
        }
        match &mut fala.janela {
            Some(janela) if fala.passou < fala.dura => {
                let entrada = (fala.passou / APARECER).min(1.0);
                let opaco = entrada.min((fala.dura - fala.passou) / SUMIR);
                let sobe = (1.0 - entrada).powi(2) * 8.0 * janela.escala;
                janela.mostrar(x, y, sobe, opaco, area);
            }
            // Um aviso não se perde: tenta de novo no próximo quadro.
            None if fala.aviso => {}
            _ => self.fala = None,
        }
    }
}

/// Segundos para dizer tantas letras em voz alta. Um texto longo cansa o bico antes do fim.
pub fn tempo_de_fala(letras: usize) -> f64 {
    (letras as f64 * 0.055).min(8.0)
}

fn tempo_de_leitura(texto: &str) -> f64 {
    (2.0 + texto.chars().count() as f64 * 0.06).clamp(3.0, 14.0)
}

/// Uma imagem em que o Windows desenha e de que ele compõe a janela.
struct Papel {
    dc: HDC,
    imagem: HBITMAP,
    original: HGDIOBJ,
    bits: *mut u8,
    largura: usize,
    altura: usize,
}

impl Papel {
    fn novo(largura: usize, altura: usize) -> Result<Papel> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: largura as i32,
                // Negativo: a primeira linha é a de cima.
                biHeight: -(altura as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let mut bits = std::ptr::null_mut();
            let imagem = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let dc = CreateCompatibleDC(None);
            let original = SelectObject(dc, imagem.into());
            Ok(Papel { dc, imagem, original, bits: bits.cast(), largura, altura })
        }
    }

    fn pixels(&mut self) -> &mut [[u8; 4]] {
        // SAFETY: `bits` aponta para `largura * altura` pixels de 4 bytes que vivem até `drop`.
        unsafe { std::slice::from_raw_parts_mut(self.bits.cast(), self.largura * self.altura) }
    }
}

impl Drop for Papel {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.original);
            let _ = DeleteObject(self.imagem.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Quanto de tinta há em cada pixel do texto, de 0 a 255.
struct Escrito {
    largura: usize,
    altura: usize,
    tinta: Vec<u8>,
}

fn escrever(texto: &str, escala: f64) -> Result<Escrito> {
    let mut letras: Vec<u16> = texto.encode_utf16().collect();
    let mut fonte = LOGFONTW {
        lfHeight: -(LETRA * escala).round() as i32,
        lfWeight: FW_MEDIUM.0 as i32,
        lfQuality: ANTIALIASED_QUALITY,
        ..Default::default()
    };
    for (para, de) in fonte.lfFaceName.iter_mut().zip("Segoe UI".encode_utf16()) {
        *para = de;
    }
    let base = DT_WORDBREAK | DT_NOPREFIX;
    unsafe {
        let fonte: HFONT = CreateFontIndirectW(&fonte);
        let desenhar = |papel: &Papel, r: &mut RECT, letras: &mut [u16], formato| {
            let antes = SelectObject(papel.dc, fonte.into());
            SetBkMode(papel.dc, TRANSPARENT);
            SetTextColor(papel.dc, COLORREF(0xFF_FFFF));
            DrawTextW(papel.dc, letras, r, formato);
            SelectObject(papel.dc, antes);
        };
        // Primeiro mede, depois desenha em uma imagem do tamanho certo.
        let escrito = (|| {
            let mut r = RECT { right: (LARGURA_DO_TEXTO * escala) as i32, ..Default::default() };
            desenhar(&Papel::novo(1, 1)?, &mut r, &mut letras, DT_CENTER | base | DT_CALCRECT);
            let (largura, altura) = (r.right.max(1) as usize, r.bottom.max(1) as usize);
            // Uma linha só fica centralizada; o texto comprido lê melhor alinhado à esquerda.
            let uma_linha = altura as f64 <= LETRA * escala * 1.8;
            let formato = if uma_linha { DT_CENTER } else { DT_LEFT } | base;
            let mut papel = Papel::novo(largura, altura)?;
            desenhar(&papel, &mut r, &mut letras, formato);
            let tinta = papel.pixels().iter().map(|p| p[1]).collect();
            Ok(Escrito { largura, altura, tinta })
        })();
        let _ = DeleteObject(fonte.into());
        escrito
    }
}

/// O balão com a janela dele, já com o texto pronto.
struct Janela {
    hwnd: HWND,
    escala: f64,
    escrito: Escrito,
    papel: Papel,
    /// Onde a ponta está desenhada.
    ponta: Option<Option<i32>>,
    mostrado: Option<(i32, i32, u8)>,
}

impl Janela {
    fn nova(texto: &str, x: f64, y: f64) -> Result<Janela> {
        let (mut dpi, mut dpi_y) = (96, 96);
        unsafe {
            let monitor = MonitorFromPoint(POINT { x: x as i32, y: y as i32 }, MONITOR_DEFAULTTONEAREST);
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
        }
        let escala = dpi as f64 / 96.0;
        let escrito = escrever(texto, escala)?;
        let (largura, altura) = tamanho(&escrito, escala);
        let papel = Papel::novo(largura, altura)?;
        Ok(Janela { hwnd: criar_janela()?, escala, escrito, papel, ponta: None, mostrado: None })
    }

    fn mostrar(&mut self, x: f64, y: f64, sobe: f64, opaco: f64, area: Area) {
        let lugar =
            posicionar(x, y, (self.papel.largura as f64, self.papel.altura as f64), self.escala, area);
        if self.ponta != Some(lugar.ponta) {
            self.ponta = Some(lugar.ponta);
            let largura = self.papel.largura;
            pintar(self.papel.pixels(), largura, &self.escrito, lugar.ponta, self.escala);
            self.mostrado = None;
        }
        let novo = (lugar.x, lugar.y + sobe.round() as i32, (opaco.clamp(0.0, 1.0) * 255.0) as u8);
        if self.mostrado == Some(novo) {
            return;
        }
        let mistura = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: novo.2,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        // Pode falhar com a tela bloqueada; o próximo quadro tenta de novo.
        let mostrou = unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT { x: novo.0, y: novo.1 }),
                Some(&SIZE { cx: self.papel.largura as i32, cy: self.papel.altura as i32 }),
                Some(self.papel.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mistura),
                ULW_ALPHA,
            )
        };
        self.mostrado = mostrou.is_ok().then_some(novo);
    }
}

impl Drop for Janela {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn criar_janela() -> Result<HWND> {
    unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }
    unsafe {
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            lpszClassName: w!("PingoBalao"),
            ..Default::default()
        };
        // Da segunda vez em diante a classe já existe, e o registro só não faz nada.
        RegisterClassW(&classe);
        // TRANSPARENT: o clique passa para o que estiver atrás.
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            classe.lpszClassName,
            w!("Pingo"),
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
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        Ok(hwnd)
    }
}

/// Da imagem inteira, com a sombra em volta e a ponta embaixo.
fn tamanho(escrito: &Escrito, escala: f64) -> (usize, usize) {
    let mais = |texto: usize, folga: f64| (texto as f64 + folga * escala).ceil() as usize;
    (
        mais(escrito.largura, 2.0 * (MARGEM.0 + SOMBRA)),
        mais(escrito.altura, 2.0 * (MARGEM.1 + SOMBRA) + PONTA),
    )
}

#[derive(Debug, PartialEq)]
struct Lugar {
    x: i32,
    y: i32,
    /// Onde sai a ponta, dentro da imagem. Sem espaço em cima do Pingo, não há ponta.
    ponta: Option<i32>,
}

/// Em cima de (`x`, `y`), mas sempre inteiro dentro da área.
fn posicionar(x: f64, y: f64, imagem: (f64, f64), escala: f64, area: Area) -> Lugar {
    let prender = |v: f64, min: f64, max: f64| v.clamp(min, max.max(min));
    let sombra = SOMBRA * escala;
    // A sombra pode passar da tela; o balão, não.
    let esquerda =
        prender(x - imagem.0 / 2.0, area.esquerda - sombra, area.direita - imagem.0 + sombra).round();
    let ideal = y - FOLGA * escala - (imagem.1 - sombra);
    let topo = prender(ideal, area.topo - sombra, area.base - imagem.1 + sombra);
    let beirada = sombra + (CANTO + PONTA) * escala;
    let cabe = (topo - ideal).abs() < 1.0;
    let ponta = cabe.then(|| prender(x - esquerda, beirada, imagem.0 - beirada).round() as i32);
    Lugar { x: esquerda as i32, y: topo.round() as i32, ponta }
}

/// Pinta o balão inteiro, em BGRA já multiplicado pela transparência.
fn pintar(pixels: &mut [[u8; 4]], largura: usize, escrito: &Escrito, ponta: Option<i32>, escala: f64) {
    let altura = pixels.len() / largura;
    let (sombra, canto) = (SOMBRA * escala, CANTO * escala);
    let (direita, base) = (largura as f64 - sombra, altura as f64 - sombra - PONTA * escala);
    let (cx, cy) = ((sombra + direita) / 2.0, (sombra + base) / 2.0);
    let (meia_l, meia_a) = (direita - cx - canto, base - cy - canto);
    // Distância até a borda do balão: negativa do lado de dentro.
    let distancia = |x: f64, y: f64| {
        let (dx, dy) = ((x - cx).abs() - meia_l, (y - cy).abs() - meia_a);
        let caixa = f64::hypot(dx.max(0.0), dy.max(0.0)) + dx.max(dy).min(0.0) - canto;
        let Some(ponta) = ponta else { return caixa };
        let desce = y - base;
        // Um triângulo de lados inclinados, que começa dentro do corpo para emendar.
        let lado = ((x - ponta as f64).abs() + desce * 0.8 - PONTA * escala * 0.8) * 0.78;
        caixa.min(lado.max(-desce - 6.0 * escala))
    };
    let linha = LINHA * escala;
    let texto =
        ((largura - escrito.largura) / 2, ((sombra + base - escrito.altura as f64) / 2.0).round() as usize);
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let (coluna, fila) = (i % largura, i / largura);
        let (x, y) = (coluna as f64 + 0.5, fila as f64 + 0.5);
        let d = distancia(x, y);
        let dentro = (0.5 - d).clamp(0.0, 1.0);
        let miolo = (0.5 - d - linha).clamp(0.0, 1.0);
        // A sombra cai um pouco para baixo, como a de um balão flutuando.
        let longe = (distancia(x, y - 3.0 * escala).max(0.0) / (sombra - 3.0 * escala)).min(1.0);
        let escuro = 0.22 * (1.0 - longe).powi(2) * (1.0 - dentro);
        // Degradê de cima (claro) para baixo (lilás), pela altura do corpo.
        let g = ((y - sombra) / (base - sombra)).clamp(0.0, 1.0);
        let (tx, ty) = (coluna.wrapping_sub(texto.0), fila.wrapping_sub(texto.1));
        let tinta = if tx < escrito.largura && ty < escrito.altura {
            escrito.tinta[ty * escrito.largura + tx] as f64 / 255.0
        } else {
            0.0
        };
        // Tudo em RGB e o pixel em BGR. Dentro: borda → fundo → texto. Fora: a sombra roxa.
        for (canal, c) in [(0, 2), (1, 1), (2, 0)] {
            let fundo = FUNDO_ALTO[c] + (FUNDO_BAIXO[c] - FUNDO_ALTO[c]) * g;
            let corpo = BORDA[c] + (fundo - BORDA[c]) * miolo;
            let corpo = corpo + (TEXTO[c] - corpo) * tinta;
            pixel[canal] = (corpo * dentro + SOMBRA_COR[c] * escuro).round() as u8;
        }
        pixel[3] = ((dentro + escuro) * 255.0).round() as u8;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const AREA: Area = Area { esquerda: 0.0, topo: 0.0, direita: 1920.0, base: 1032.0 };

    #[test]
    fn fica_sempre_dentro_da_tela_e_aponta_para_o_pingo() {
        for escala in [1.0, 1.5, 2.0] {
            let imagem = (300.0 * escala, 110.0 * escala);
            let sombra = SOMBRA * escala;
            for x in (0..=1920).step_by(20) {
                for y in (0..=1032).step_by(24) {
                    let l = posicionar(x as f64, y as f64, imagem, escala, AREA);
                    assert!(l.x as f64 + sombra >= -1.0 && l.y as f64 + sombra >= -1.0);
                    assert!(l.x as f64 + imagem.0 - sombra <= 1921.0);
                    assert!(l.y as f64 + imagem.1 - sombra <= 1033.0);
                    if let Some(ponta) = l.ponta
                        && (100..=1820).contains(&x)
                    {
                        assert!((l.x + ponta - x).abs() <= 1, "a ponta saiu de cima dele em {x}");
                    }
                }
            }
        }
        assert!(posicionar(900.0, 860.0, (300.0, 110.0), 1.0, AREA).ponta.is_some());
        assert!(posicionar(900.0, 20.0, (300.0, 110.0), 1.0, AREA).ponta.is_none());
    }

    #[test]
    fn texto_quebra_em_linhas_e_o_desenho_e_valido() {
        let curto = escrever("Oi!", 1.0).unwrap();
        let longo = escrever(&"palavra ".repeat(20), 1.0).unwrap();
        assert!(longo.altura >= curto.altura * 3 && longo.largura <= LARGURA_DO_TEXTO as usize);
        assert!(curto.tinta.iter().any(|t| *t > 200), "nada foi escrito");
        let (largura, altura) = tamanho(&longo, 1.0);
        let mut pixels = vec![[0; 4]; largura * altura];
        pintar(&mut pixels, largura, &longo, Some(largura as i32 / 2), 1.0);
        // Pré-multiplicado por alpha: nenhum canal de cor passa do alpha.
        assert!(pixels.iter().all(|p| p[..3].iter().all(|c| *c <= p[3])));
        // O canto de cima é transparente (nem balão, nem sombra).
        assert_eq!(pixels[0][3], 0);
        // Logo depois da borda, à esquerda do texto, o fundo é opaco e bem claro.
        let fundo = pixels[altura / 2 * largura + 18];
        assert_eq!(fundo[3], 255, "o fundo do balão deve ser opaco: {fundo:?}");
        assert!(fundo[..3].iter().all(|c| *c >= 225), "o fundo deve ser claro: {fundo:?}");
    }

    #[test]
    fn da_tempo_de_ler() {
        assert_eq!(tempo_de_leitura("Oi!"), 3.0);
        assert!(tempo_de_leitura(&"a".repeat(90)) > 7.0);
        assert_eq!(tempo_de_leitura(&"a".repeat(5000)), 14.0);
    }

    /// Desenha o balão em alguns exemplos e grava BMPs em `PINGO_FOTOS` para conferir à vista.
    #[test]
    #[ignore = "gera imagens para olhar, não é verificação automática"]
    fn retrato() {
        use std::io::Write;
        let pasta = std::env::var_os("PINGO_FOTOS")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("pingo-balao"));
        std::fs::create_dir_all(&pasta).unwrap();
        let exemplos = [
            ("curto", "Oi! Tudo pronto?", true),
            ("medio", "Comece pela mais chata. O resto do dia fica fácil.", true),
            (
                "longo",
                "Não é bug, é surpresa. Já deu git pull hoje? Deixa eu ver o que tem aqui dentro, pode ser rápido.",
                true,
            ),
            ("sem_ponta", "Sem espaço em cima: o balão vem sem rabicho.", false),
        ];
        for (nome, texto, com_ponta) in exemplos {
            let escrito = escrever(texto, 1.0).unwrap();
            let (largura, altura) = tamanho(&escrito, 1.0);
            let mut pixels = vec![[0u8; 4]; largura * altura];
            let ponta = com_ponta.then_some(largura as i32 / 2);
            pintar(&mut pixels, largura, &escrito, ponta, 1.0);
            let bmp = bmp_sobre_fundo(&pixels, largura, altura, [224, 228, 240]);
            let caminho = pasta.join(format!("balao-{nome}.bmp"));
            std::fs::File::create(&caminho).unwrap().write_all(&bmp).unwrap();
            println!("salvei {} ({largura}x{altura})", caminho.display());
        }
    }

    /// Junta o balão pré-multiplicado sobre um fundo opaco e devolve um BMP de 24 bits.
    fn bmp_sobre_fundo(pixels: &[[u8; 4]], largura: usize, altura: usize, fundo: [u8; 3]) -> Vec<u8> {
        let pad = (4 - (largura * 3) % 4) % 4;
        let dados = (largura * 3 + pad) * altura;
        let mut bmp = Vec::with_capacity(54 + dados);
        bmp.extend_from_slice(b"BM");
        bmp.extend_from_slice(&((54 + dados) as u32).to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&54u32.to_le_bytes());
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&(largura as i32).to_le_bytes());
        bmp.extend_from_slice(&(altura as i32).to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&24u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&(dados as u32).to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&2835i32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        // BMP vai de baixo para cima; os pixels estão BGR e pré-multiplicados.
        for fila in (0..altura).rev() {
            for coluna in 0..largura {
                let p = pixels[fila * largura + coluna];
                let fora = 1.0 - p[3] as f64 / 255.0;
                for canal in 0..3 {
                    let v = p[canal] as f64 + fundo[2 - canal] as f64 * fora;
                    bmp.push(v.round().min(255.0) as u8);
                }
            }
            bmp.resize(bmp.len() + pad, 0);
        }
        bmp
    }
}
