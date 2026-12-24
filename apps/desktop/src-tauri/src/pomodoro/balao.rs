//! O balão ao lado do Pingo, no estilo do menu. Nunca recebe o teclado nem tira o foco de ninguém.
//!
//! Vive na mesma linha de execução do Pingo, que diz onde ele está com `acompanhar`.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, DT_CENTER, DT_LEFT, DeleteObject, HFONT, SetBkMode, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GUITHREADINFO, GetGUIThreadInfo, IDC_ARROW, LoadCursorW,
    MA_NOACTIVATE, RegisterClassW, SW_HIDE, SW_SHOWNOACTIVATE, SetTimer, ShowWindow, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{Result, w};

use super::ciclo::Acao;
use crate::mascote::{
    Area, CONTORNO, Cor, FUNDO_ALTO, FUNDO_BAIXO, Pedido, Pincel, ROXO, TEXTO, TEXTO_FRACO, Tela, cor_da_luz,
    cores_de_hacker, cores_rgb, fonte,
};

/// O que um botão faz.
#[derive(Clone, Copy, Debug)]
pub enum Toque {
    Fechar,
    Pomodoro(Acao),
    Pedir(Pedido),
}

pub type AoTocar = Rc<dyn Fn(Toque)>;

/// O que o Pingo tem a dizer.
#[derive(Clone, Debug)]
pub struct Aviso {
    pub titulo: &'static str,
    pub linhas: [String; 2],
    /// O texto e o que fazer, além de fechar o balão.
    pub botoes: Vec<(&'static str, Toque)>,
    /// Depois disto o balão vai embora sozinho.
    pub segundos: u32,
}

/// As cores do balão.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tema {
    Pingo,
    /// Verde sobre preto, como os terminais.
    Hacker,
}

struct Cores {
    contorno: Cor,
    /// O fim do contorno e o botão recomendado.
    destaque: Cor,
    alto: Cor,
    baixo: Cor,
    titulo: Cor,
    texto: Cor,
}

impl Tema {
    fn cores(self) -> Cores {
        match self {
            Tema::Pingo => Cores {
                contorno: CONTORNO,
                destaque: ROXO,
                alto: FUNDO_ALTO,
                baixo: FUNDO_BAIXO,
                titulo: TEXTO,
                texto: TEXTO_FRACO,
            },
            Tema::Hacker => Cores {
                contorno: [54, 224, 112],
                destaque: [10, 122, 52],
                alto: [6, 34, 17],
                baixo: [2, 13, 7],
                titulo: [120, 255, 160],
                texto: [92, 206, 124],
            },
        }
    }
}

/// Onde o balão deve ficar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lugar {
    /// Ao lado do Pingo, com os pés neste ponto. `tamanho` é a escala dele na tela.
    Pingo { x: f64, y: f64, tamanho: f64 },
    /// Com o Pingo escondido: no canto do relógio.
    Canto,
    /// Espera, sem aparecer: há algo em tela cheia.
    Nenhum,
}

// Medidas em pixels a 100% de escala.
/// Em volta do balão, para a sombra e as bolinhas que apontam para o Pingo.
const MARGEM: f64 = 26.0;
const LARGURA: f64 = 272.0;
const RAIO: f64 = 16.0;
const SEM_BOTOES: f64 = 92.0;
const COM_BOTOES: f64 = 138.0;
const BOTAO: f64 = 34.0;

const RELOGIO_MS: u32 = 100;
/// Logo que ele aparece, um clique ainda era para o que estava embaixo.
const CARENCIA: Duration = Duration::from_millis(600);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Lado {
    Direita,
    Esquerda,
    Cima,
    Canto,
}

struct Balao {
    hwnd: HWND,
    aviso: Aviso,
    ao_tocar: AoTocar,
    escala: f64,
    tema: Tema,
    tela: Tela,
    fontes: [HFONT; 3],
    onde: Option<(POINT, Lado)>,
    foco: Option<usize>,
    /// O botão em que o mouse foi apertado. Soltar ali o que foi arrastado de fora não é clique.
    apertado: Option<usize>,
    apareceu: Instant,
    /// Tempo já visível. Escondido por uma tela cheia, não conta.
    visto: f64,
    ultimo: Instant,
}

thread_local! {
    static BALAO: RefCell<Option<Balao>> = const { RefCell::new(None) };
}

fn com_balao<T>(usar: impl FnOnce(&mut Balao) -> T) -> Option<T> {
    BALAO.with(|b| b.try_borrow_mut().ok()?.as_mut().map(usar))
}

pub fn aberto() -> bool {
    BALAO.with(|b| b.try_borrow().is_ok_and(|b| b.is_some()))
}

/// Prepara o balão, no lugar do anterior. Ele aparece no próximo `acompanhar`.
pub fn mostrar(aviso: Aviso, ao_tocar: AoTocar, escala: f64, tema: Tema) {
    fechar();
    if let Ok(balao) = unsafe { criar(aviso, ao_tocar, escala, tema) } {
        let hwnd = balao.hwnd;
        BALAO.set(Some(balao));
        unsafe { SetTimer(Some(hwnd), 1, RELOGIO_MS, None) };
    }
}

pub fn fechar() {
    // Sai do lugar antes de destruir: o Windows envia mensagens durante a destruição.
    if let Some(balao) = BALAO.with(|b| b.try_borrow_mut().ok()?.take()) {
        unsafe {
            let _ = DestroyWindow(balao.hwnd);
        }
    }
}

/// Leva o balão para onde o Pingo está. `util` é o monitor dele, sem a barra de tarefas.
pub fn acompanhar(lugar: Lugar, util: RECT) {
    com_balao(|b| b.acompanhar(lugar, util));
}

unsafe fn criar(aviso: Aviso, ao_tocar: AoTocar, escala: f64, tema: Tema) -> Result<Balao> {
    unsafe {
        let instancia = GetModuleHandleW(None)?.into();
        let classe = WNDCLASSW {
            lpfnWndProc: Some(ao_receber),
            hInstance: instancia,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("PingoPomodoro"),
            ..Default::default()
        };
        // O nome não pode ser o mesmo do balão de fala, ou os cliques iriam para ele. Da segunda
        // vez em diante a classe já existe, e isso não é problema.
        RegisterClassW(&classe);
        let px = |v: f64| (v * escala).round() as usize;
        let tela = Tela::nova(px(LARGURA + 2.0 * MARGEM), px(altura(&aviso) + 2.0 * MARGEM))?;
        SetBkMode(tela.dc, TRANSPARENT);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            classe.lpszClassName,
            w!("Aviso do Pingo"),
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
        let texto = w!("Segoe UI");
        let fontes = [
            fonte(18.0 * escala, 600, w!("Bahnschrift")),
            fonte(14.0 * escala, 400, texto),
            fonte(14.0 * escala, 600, texto),
        ];
        let ultimo = Instant::now();
        Ok(Balao {
            hwnd,
            aviso,
            ao_tocar,
            escala,
            tema,
            tela,
            fontes,
            onde: None,
            foco: None,
            apertado: None,
            apareceu: ultimo,
            visto: 0.0,
            ultimo,
        })
    }
}

fn altura(aviso: &Aviso) -> f64 {
    if aviso.botoes.is_empty() { SEM_BOTOES } else { COM_BOTOES }
}

fn botao(i: usize, quantos: usize) -> Area {
    let vao = 8.0;
    let l = (LARGURA - 28.0 - vao * (quantos - 1) as f64) / quantos as f64;
    Area { x: MARGEM + 14.0 + i as f64 * (l + vao), y: MARGEM + COM_BOTOES - 14.0 - BOTAO, l, a: BOTAO }
}

unsafe extern "system" fn ao_receber(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ponto = || (lparam.0 as i16 as f64, (lparam.0 >> 16) as i16 as f64);
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => {
            com_balao(|b| b.mouse_moveu(Some(ponto())));
        }
        WM_MOUSELEAVE => {
            com_balao(|b| b.mouse_moveu(None));
        }
        WM_LBUTTONDOWN => {
            com_balao(|b| {
                b.apertado = b.botao_em(ponto()).filter(|_| b.apareceu.elapsed() > CARENCIA);
            });
        }
        WM_LBUTTONUP => {
            let clicado = com_balao(|b| {
                let i = b.apertado.take().filter(|i| b.botao_em(ponto()) == Some(*i))?;
                Some((b.aviso.botoes[i].1, b.ao_tocar.clone()))
            });
            if let Some((toque, ao_tocar)) = clicado.flatten() {
                fechar();
                ao_tocar(toque);
            }
        }
        WM_TIMER => {
            if com_balao(|b| b.tique()) == Some(false) {
                fechar();
            }
        }
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

impl Balao {
    fn botao_em(&self, (x, y): (f64, f64)) -> Option<usize> {
        let quantos = self.aviso.botoes.len();
        (0..quantos).find(|i| botao(*i, quantos).contem(x / self.escala, y / self.escala))
    }

    fn mouse_moveu(&mut self, onde: Option<(f64, f64)>) {
        if onde.is_some() {
            let mut pedido = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: self.hwnd,
                dwHoverTime: 0,
            };
            unsafe {
                let _ = TrackMouseEvent(&mut pedido);
            }
        }
        let foco = onde.and_then(|p| self.botao_em(p));
        if foco != self.foco {
            self.foco = foco;
            self.desenhar();
        }
    }

    /// Avança o tempo. `false` quando ele já ficou o bastante.
    fn tique(&mut self) -> bool {
        let passou = self.ultimo.elapsed().as_secs_f64();
        self.ultimo = Instant::now();
        // Com o mouse em um botão, espera a pessoa decidir.
        if self.onde.is_some() && self.foco.is_none() {
            self.visto += passou;
        }
        self.desenhar();
        self.visto < self.aviso.segundos as f64
    }

    fn acompanhar(&mut self, lugar: Lugar, util: RECT) {
        let antes = self.onde;
        let tamanho = SIZE { cx: self.tela.largura as i32, cy: self.tela.altura as i32 };
        let folga = (MARGEM * self.escala) as i32;
        self.onde = escolher(lugar, util, tamanho, folga, self.escala, antes.map(|o| o.1), digitando());
        if self.onde == antes {
            return;
        }
        if self.onde.is_some() {
            self.desenhar();
        }
        if self.onde.is_some() != antes.is_some() {
            self.apareceu = Instant::now();
            let como = if self.onde.is_some() { SW_SHOWNOACTIVATE } else { SW_HIDE };
            unsafe {
                let _ = ShowWindow(self.hwnd, como);
            }
        }
    }

    fn desenhar(&mut self) {
        let Some((onde, lado)) = self.onde else { return };
        self.pintar(lado);
        let tamanho = SIZE { cx: self.tela.largura as i32, cy: self.tela.altura as i32 };
        self.tela.mostrar(self.hwnd, onde, tamanho);
    }

    fn pintar(&mut self, lado: Lado) {
        let (a, cores) = (altura(&self.aviso), self.tema.cores());
        let painel = Area { x: MARGEM, y: MARGEM, l: LARGURA, a };
        let mut p = Pincel { tela: &mut self.tela, escala: self.escala };
        p.tela.pixels().fill(0);
        for i in 0..10 {
            let sobra = 10.0 - i as f64;
            p.caixa(painel.encolher(-sobra, -sobra), RAIO + sobra, [0; 3], [0; 3], 0.03);
        }
        // Duas bolinhas a caminho da cabeça dele.
        let bolas = match lado {
            Lado::Direita => Some([(-8.0, a - 34.0), (-19.0, a - 24.0)]),
            Lado::Esquerda => Some([(LARGURA + 8.0, a - 34.0), (LARGURA + 19.0, a - 24.0)]),
            Lado::Cima => Some([(LARGURA / 2.0, a + 8.0), (LARGURA / 2.0, a + 19.0)]),
            Lado::Canto => None,
        };
        for ((x, y), raio) in bolas.into_iter().flatten().zip([6.0, 3.5]) {
            let bola = Area { x: MARGEM + x - raio, y: MARGEM + y - raio, l: raio * 2.0, a: raio * 2.0 };
            p.caixa(bola, raio, cores.contorno, cores.destaque, 1.0);
            p.caixa(bola.encolher(1.0, 1.0), raio - 1.0, cores.alto, cores.baixo, 1.0);
        }
        p.caixa(painel, RAIO, cores.contorno, cores.destaque, 1.0);
        p.caixa(painel.encolher(1.0, 1.0), RAIO - 1.0, cores.alto, cores.baixo, 1.0);

        let linha = |y: f64, a: f64| Area { x: MARGEM + 16.0, y: MARGEM + y, l: LARGURA - 32.0, a };
        p.texto(self.aviso.titulo, linha(12.0, 26.0), self.fontes[0], cores.titulo, DT_LEFT);
        for (i, texto) in self.aviso.linhas.iter().enumerate() {
            let area = linha(39.0 + i as f64 * 20.0, 20.0);
            p.texto(texto, area, self.fontes[1], cores.texto, DT_LEFT);
        }
        let quantos = self.aviso.botoes.len();
        for (i, (texto, _)) in self.aviso.botoes.iter().enumerate() {
            let area = botao(i, quantos);
            // O primeiro é o que o Pingo recomenda.
            let (cor, forca) = if i == 0 { (cores.destaque, 1.0) } else { ([255; 3], 0.10) };
            p.caixa(area, 10.0, cor, cor, forca);
            if self.foco == Some(i) {
                p.caixa(area, 10.0, [255; 3], [255; 3], 0.14);
            }
            p.texto(texto, area, self.fontes[2], cores.titulo, DT_CENTER);
        }

        // A linha de luz é o tempo do balão: apaga das pontas para o meio.
        let resta = (1.0 - self.visto / self.aviso.segundos.max(1) as f64).clamp(0.0, 1.0);
        let luz = match self.tema {
            Tema::Pingo => cores_rgb(self.visto * 2.0),
            Tema::Hacker => cores_de_hacker(self.visto),
        };
        let px = |v: f64| (v * self.escala).round() as usize;
        let (meio, metade) = (MARGEM + LARGURA / 2.0, (LARGURA / 2.0 - RAIO) * resta);
        let largura = self.tela.largura;
        let (inicio, fim) = (px(meio - metade), px(meio + metade));
        for y in px(MARGEM)..px(MARGEM + 2.0) {
            for x in inicio..fim {
                let [r, g, b] = cor_da_luz(luz, x as f64 / largura as f64);
                self.tela.pixels()[(y * largura + x) * 4..][..4].copy_from_slice(&[b, g, r, 255]);
            }
        }
    }
}

impl Drop for Balao {
    fn drop(&mut self) {
        for fonte in self.fontes {
            unsafe {
                let _ = DeleteObject(fonte.into());
            }
        }
    }
}

/// O melhor canto para a janela: ao lado da cabeça dele, inteira na tela e, se der, sem ficar
/// em cima do que está sendo digitado.
fn escolher(
    lugar: Lugar,
    util: RECT,
    tamanho: SIZE,
    folga: i32,
    escala: f64,
    atual: Option<Lado>,
    digitando: Option<RECT>,
) -> Option<(POINT, Lado)> {
    let (l, a) = (tamanho.cx - 2 * folga, tamanho.cy - 2 * folga);
    let encaixar = |x: i32, y: i32| POINT {
        x: x.min(util.right - l - 4).max(util.left + 4) - folga,
        y: y.min(util.bottom - a - 4).max(util.top + 4) - folga,
    };
    let (x, y, t) = match lugar {
        Lugar::Nenhum => return None,
        Lugar::Canto => return Some((encaixar(util.right, util.bottom), Lado::Canto)),
        Lugar::Pingo { x, y, tamanho } => (x, y, tamanho),
    };
    let vao = 22.0 * escala;
    // A última bolinha fica na altura da cabeça, a uns 110 px dos pés.
    let (alto, corpo) = ((y - 112.0 * t + 24.0 * escala) as i32 - a, 58.0 * t + vao);
    let opcao = |lado| match lado {
        Lado::Direita => ((x + corpo) as i32, alto),
        Lado::Esquerda => ((x - corpo) as i32 - l, alto),
        Lado::Cima | Lado::Canto => (x as i32 - l / 2, (y - 176.0 * t - vao) as i32 - a),
    };
    let meio = (util.left + util.right) as f64 / 2.0;
    let lados = if x < meio { [Lado::Direita, Lado::Esquerda] } else { [Lado::Esquerda, Lado::Direita] };
    let cabe = |lado: Lado| {
        let (x, _) = opcao(lado);
        x >= util.left + 4 && x + l <= util.right - 4
    };
    let livre = |lado: Lado| {
        let p = encaixar(opcao(lado).0, opcao(lado).1);
        let (x, y) = (p.x + folga, p.y + folga);
        digitando.is_none_or(|d| x + l <= d.left || x >= d.right || y + a <= d.top || y >= d.bottom)
    };
    // Primeiro o lado em que já está, para não ficar pulando de um para o outro.
    let ordem = atual.into_iter().chain(lados).chain([Lado::Cima]);
    let bons = ordem.filter(|lado| *lado != Lado::Canto && cabe(*lado));
    let lado = bons.clone().find(|lado| livre(*lado)).or(bons.into_iter().next()).unwrap_or(Lado::Cima);
    let (x, y) = opcao(lado);
    Some((encaixar(x, y), lado))
}

/// Em volta do cursor de texto da janela em uso, quando o programa diz onde ele está.
fn digitando() -> Option<RECT> {
    let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    unsafe {
        GetGUIThreadInfo(0, &mut info).ok()?;
        if info.hwndCaret.is_invalid() {
            return None;
        }
        let mut p = POINT { x: info.rcCaret.left, y: info.rcCaret.top };
        ClientToScreen(info.hwndCaret, &mut p).ok().ok()?;
        Some(RECT { left: p.x - 300, top: p.y - 30, right: p.x + 120, bottom: p.y + 50 })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const UTIL: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1032 };
    const TAMANHO: SIZE = SIZE { cx: 324, cy: 190 };

    fn onde(lugar: Lugar, atual: Option<Lado>, digitando: Option<RECT>) -> Option<(POINT, Lado)> {
        escolher(lugar, UTIL, TAMANHO, 26, 1.0, atual, digitando)
    }

    fn pingo(x: f64) -> Lugar {
        Lugar::Pingo { x, y: 1032.0, tamanho: 1.0 }
    }

    #[test]
    fn fica_ao_lado_inteiro_na_tela_e_sem_cobrir_o_pingo() {
        for x in (60..1860).step_by(50) {
            let (p, lado) = onde(pingo(x as f64), None, None).unwrap();
            let (esquerda, direita) = (p.x + 26, p.x + 26 + 272);
            assert!(esquerda >= 0 && direita <= 1920 && p.y + 26 >= 0 && p.y + 26 + 138 <= 1032, "x={x}");
            assert!(esquerda >= x + 58 || direita <= x - 58, "em cima dele em x={x}, {lado:?}");
        }
    }

    #[test]
    fn sai_de_cima_do_que_esta_sendo_digitado() {
        let (_, lado) = onde(pingo(900.0), None, None).unwrap();
        assert_eq!(lado, Lado::Direita);
        let texto = RECT { left: 960, top: 850, right: 1300, bottom: 1000 };
        assert_eq!(onde(pingo(900.0), None, Some(texto)).unwrap().1, Lado::Esquerda);
        // E não volta enquanto não precisar.
        assert_eq!(onde(pingo(900.0), Some(Lado::Esquerda), None).unwrap().1, Lado::Esquerda);
    }

    #[test]
    fn escondido_vai_para_o_canto_e_na_tela_cheia_espera() {
        let (p, lado) = onde(Lugar::Canto, None, None).unwrap();
        assert_eq!((p.x + 26 + 272, p.y + 26 + 138, lado), (1916, 1028, Lado::Canto));
        assert_eq!(onde(Lugar::Nenhum, None, None), None);
    }

    #[test]
    fn desenha_um_aviso_de_uma_linha_so() {
        let linhas = ["Tirei da lista.".into(), String::new()];
        let aviso = Aviso { titulo: "Desfeito", linhas, botoes: vec![], segundos: 4 };
        let mut b = unsafe { criar(aviso, Rc::new(|_| {}), 1.0, Tema::Pingo) }.unwrap();
        b.pintar(Lado::Canto);
        unsafe { DestroyWindow(b.hwnd) }.unwrap();
    }

    /// Desenha sem abrir janela. `PINGO_FOTOS` é a pasta de destino.
    #[test]
    #[ignore = "só para ver como ficou"]
    fn fotos() {
        use super::super::{Fato, Volta, falar};
        let pasta = std::path::PathBuf::from(std::env::var("PINGO_FOTOS").unwrap());
        let controle = super::super::Controle::novo(pasta.join("nada.json"));
        let r = controle.retrato();
        for (nome, fato, lado, visto) in [
            ("hora", Fato::HoraDeDescansar, Lado::Direita, 10.0),
            ("falta", Fato::FaltaPouco { pode_adiar: true }, Lado::Esquerda, 20.0),
            ("tela-cheia", Fato::TelaCheia, Lado::Cima, 5.0),
            ("bom-descanso", Fato::Descansando { longo: false }, Lado::Direita, 0.0),
            ("feito", Fato::DeVolta(Volta::Descansou), Lado::Esquerda, 2.0),
            ("fora", Fato::DeVolta(Volta::EsteveFora), Lado::Canto, 2.0),
            ("emergencia", Fato::DeVolta(Volta::Emergencia), Lado::Direita, 2.0),
        ] {
            let aviso = falar(fato, &r).unwrap();
            let mut b = unsafe { criar(aviso, Rc::new(|_| {}), 1.5, Tema::Pingo) }.unwrap();
            b.visto = visto;
            b.pintar(lado);
            b.tela.salvar(&pasta.join(format!("balao-{nome}.bmp")));
            unsafe {
                let _ = DestroyWindow(b.hwnd);
            }
        }
    }
}
