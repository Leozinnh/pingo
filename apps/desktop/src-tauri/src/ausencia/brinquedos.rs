//! Os brinquedos que o Pingo solta na tela para brincar com o ponteiro: bolhas de sabão, uma bola
//! de praia e um aviãozinho de papel.
//!
//! Só a posição do ponteiro é lida. Os cliques passam direto para o que está atrás, e quem voltar
//! a digitar vê tudo sumir.

use std::cell::Cell;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::cenas::{Cena, Elenco, Lugar};
use super::palco::{self, Monitor, Palco};
use super::papel::{Cor, Papel, Ret, Sorte};
use super::{EM_SHOW, apresentar, lugar, por_monitor, sorte};
use crate::mascote;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brinquedo {
    Bolhas,
    Bola,
    Aviao,
}

/// Como a pessoa se saiu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placar {
    pub brinquedo: Brinquedo,
    pub pontos: u32,
    pub total: u32,
}

/// Algo que acabou de sair da asa do Pingo, em pixels da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saida {
    pub x: f64,
    pub y: f64,
    /// O tamanho que tinha na asa.
    pub raio: f64,
    /// -1 se vai para a esquerda, 1 se vai para a direita.
    pub lado: f64,
}

/// O que ele soltou desde a última olhada.
#[derive(Default)]
pub struct Soltos {
    pub saidas: Vec<Saida>,
    /// Não vem mais nada.
    pub acabou: bool,
}

/// Mais liso que a bagunça da ausência: aqui há alguém olhando de perto.
const QUADRO: Duration = Duration::from_millis(16);
/// Teclas seguidas que valem como "voltei a trabalhar".
const TECLAS: u32 = 4;
/// Segundos sem sair nada até desistir de esperar.
const DESISTIR: f64 = 10.0;
/// Segundos em que o desenho do Pingo ainda mostra o que acabou de sair da asa. Até lá a bola e o
/// aviãozinho esperam no lugar, para não aparecerem dois.
const AINDA_NA_ASA: f64 = 1.0 / 24.0;

static PLACAR: Mutex<Option<Placar>> = Mutex::new(None);
static NA_TELA: AtomicBool = AtomicBool::new(false);
static GUARDAR: AtomicBool = AtomicBool::new(false);
static ASA: Mutex<Soltos> = Mutex::new(Soltos { saidas: Vec::new(), acabou: false });

fn asa() -> MutexGuard<'static, Soltos> {
    ASA.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Prepara a tela para um brinquedo, no monitor em que fica este ponto. Nada aparece até o Pingo
/// soltar alguma coisa: ver `saiu_da_asa`. `chao` é onde ele pisa. Falso se já houver outro espetáculo acontecendo.
pub fn soltar(brinquedo: Brinquedo, de: (f64, f64), chao: f64) -> bool {
    if !mascote::telas_cheias().is_empty() || EM_SHOW.swap(true, Ordering::Relaxed) {
        return false;
    }
    GUARDAR.store(false, Ordering::Relaxed);
    *asa() = Soltos::default();
    placar();
    NA_TELA.store(true, Ordering::Relaxed);
    let brincar = move || {
        por_monitor();
        let placar = encenar(brinquedo, de, chao);
        *PLACAR.lock().unwrap_or_else(PoisonError::into_inner) = placar;
        EM_SHOW.store(false, Ordering::Relaxed);
        NA_TELA.store(false, Ordering::Relaxed);
    };
    let abriu = std::thread::Builder::new().name("brinquedo".into()).spawn(brincar).is_ok();
    if !abriu {
        EM_SHOW.store(false, Ordering::Relaxed);
        NA_TELA.store(false, Ordering::Relaxed);
    }
    abriu
}

/// Isto saiu da asa agora, e daqui em diante voa sozinho.
pub fn saiu_da_asa(saida: Saida) {
    asa().saidas.push(saida);
}

/// O Pingo já soltou tudo o que ia soltar, ou foi interrompido.
pub fn parou_de_soltar() {
    asa().acabou = true;
}

/// Tira o brinquedo da tela, sem placar.
pub fn guardar() {
    GUARDAR.store(true, Ordering::Relaxed);
}

/// Ainda há um brinquedo na tela.
pub fn na_tela() -> bool {
    NA_TELA.load(Ordering::Relaxed)
}

/// O resultado do último, uma vez só.
pub fn placar() -> Option<Placar> {
    PLACAR.lock().unwrap_or_else(PoisonError::into_inner).take()
}

fn encenar(brinquedo: Brinquedo, (x, y): (f64, f64), chao: f64) -> Option<Placar> {
    let monitores = palco::monitores();
    let dentro = |m: &&Monitor| {
        let r = &m.tudo;
        (r.left as f64..r.right as f64).contains(&x) && (r.top as f64..=r.bottom as f64).contains(&y)
    };
    let monitor = monitores.iter().find(dentro).or(monitores.first())?;
    let (cx, cy) = (monitor.tudo.left as f64, monitor.tudo.top as f64);
    let mesa = Mesa {
        lugar: lugar(monitor),
        asa: Box::new(move || {
            let mut soltos = std::mem::take(&mut *asa());
            soltos.saidas.iter_mut().for_each(|s| (s.x, s.y) = (s.x - cx, s.y - cy));
            soltos
        }),
        espera: 0.0,
        fechada: false,
        chao: chao - cy,
        placar: Rc::new(Cell::new(Placar { brinquedo, pontos: 0, total: 0 })),
        ponteiro: Box::new(move || {
            let mut p = POINT::default();
            // Sem resposta, o ponteiro fica longe de tudo.
            let lido = unsafe { GetCursorPos(&mut p) }.is_ok();
            if lido { (p.x as f64 - cx, p.y as f64 - cy) } else { (-1e6, -1e6) }
        }),
    };
    let placar = mesa.placar.clone();
    let cena = nova(brinquedo, mesa, sorte());
    let palco = Palco::abrir(monitor).ok()?;
    let mut vigia = Vigia::novo();
    let interrompida = apresentar(&mut [(palco, cena)], &mut Elenco::default(), &mut || vigia.mandou_parar());
    (!interrompida).then(|| placar.get())
}

/// Vê se a pessoa voltou a trabalhar. Não lê que tecla foi: só que não foi o mouse.
struct Vigia {
    uso: u32,
    ponteiro: POINT,
    teclas: u32,
    conferiu: Instant,
}

impl Vigia {
    fn novo() -> Vigia {
        Vigia { uso: mascote::ultimo_uso(), ponteiro: POINT::default(), teclas: 0, conferiu: Instant::now() }
    }

    fn mandou_parar(&mut self) -> bool {
        let mut agora = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut agora);
        }
        let uso = mascote::ultimo_uso();
        if agora != self.ponteiro {
            self.teclas = 0;
        } else if uso != self.uso {
            self.teclas += 1;
        }
        (self.uso, self.ponteiro) = (uso, agora);
        if GUARDAR.load(Ordering::Relaxed) || self.teclas >= TECLAS {
            return true;
        }
        if self.conferiu.elapsed() < Duration::from_secs(1) {
            return false;
        }
        self.conferiu = Instant::now();
        !mascote::a_vista() || mascote::tela_bloqueada() || !mascote::telas_cheias().is_empty()
    }
}

/// O que todo brinquedo precisa saber, em pixels do monitor.
pub struct Mesa {
    pub lugar: Lugar,
    /// O que saiu da asa do Pingo desde a última vez.
    pub asa: Box<dyn FnMut() -> Soltos>,
    /// Segundos sem sair nada.
    espera: f64,
    /// Não sai mais nada.
    fechada: bool,
    pub chao: f64,
    pub placar: Rc<Cell<Placar>>,
    pub ponteiro: Box<dyn Fn() -> (f64, f64)>,
}

impl Mesa {
    fn receber(&mut self, dt: f64) -> Vec<Saida> {
        let Soltos { saidas, acabou } = (self.asa)();
        self.espera = if saidas.is_empty() { self.espera + dt } else { 0.0 };
        self.fechada |= acabou || self.espera > DESISTIR;
        saidas
    }

    fn marcar(&self, pontos: u32, total: u32) {
        self.placar.set(Placar { pontos, total, ..self.placar.get() });
    }
}

pub fn nova(brinquedo: Brinquedo, mesa: Mesa, sorte: Sorte) -> Box<dyn Cena> {
    match brinquedo {
        Brinquedo::Bolhas => Box::new(Bolhas::novas(mesa, sorte)),
        Brinquedo::Bola => Box::new(Bola::nova(mesa)),
        Brinquedo::Aviao => Box::new(Aviao::novo(mesa, sorte)),
    }
}

/// De 0 a 1, rápido no começo.
fn crescer(t: f64, dura: f64) -> f64 {
    1.0 - (1.0 - (t / dura).clamp(0.0, 1.0)).powi(2)
}

/// Pedacinhos que se espalham a partir de um ponto e somem.
struct Estouro {
    onde: (f64, f64),
    raio: f64,
    cor: Cor,
    t: f64,
}

const DURA_O_ESTOURO: f64 = 0.4;

impl Estouro {
    fn desenhar(&self, papel: &mut Papel, e: f64) {
        let t = (self.t / DURA_O_ESTOURO).min(1.0);
        for i in 0..9 {
            let (sen, cos) = (i as f64 * TAU / 9.0 + 0.3).sin_cos();
            let longe = self.raio * (0.8 + 0.9 * (1.0 - (1.0 - t).powi(2)));
            let (x, y) = (self.onde.0 + cos * longe, self.onde.1 + sen * longe + 26.0 * t * t * e);
            papel.disco(x, y, (3.6 - 2.4 * t) * e, self.cor, 1.0 - t);
        }
    }
}

fn passar_estouros(estouros: &mut Vec<Estouro>, dt: f64) {
    estouros.iter_mut().for_each(|s| s.t += dt);
    estouros.retain(|s| s.t < DURA_O_ESTOURO);
}

// ---------------------------------------------------------------- bolhas

/// Tamanhos em que a bolha é desenhada, do que cabe na argola ao maior.
const RAIOS: [f64; 13] = [5.0, 8.0, 10.0, 13.0, 17.0, 21.0, 24.0, 28.0, 33.0, 38.0, 43.0, 49.0, 56.0];
/// Até onde uma bolha pode crescer.
const CRESCIDAS: [f64; 4] = [24.0, 33.0, 43.0, 56.0];
/// Segundos até a brisa acabar de empurrá-la.
const PEGA_O_VENTO: f64 = 0.9;
/// Segundos que ela leva para crescer depois de se soltar.
const CRESCE_A_BOLHA: f64 = 0.45;

struct Bolha {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    raio: f64,
    /// O raio com que saiu da argola, e o que vai ter.
    cresce: (f64, f64),
    idade: f64,
    /// A brisa que a leva embora da argola.
    vento: f64,
    fase: f64,
}

struct Bolhas {
    mesa: Mesa,
    sorte: Sorte,
    t: f64,
    sopradas: u32,
    estouradas: u32,
    /// Cada tamanho é desenhado uma vez só, com a largura.
    prontas: Vec<(Vec<u8>, usize, f64)>,
    voando: Vec<Bolha>,
    estouros: Vec<Estouro>,
}

impl Bolhas {
    fn novas(mesa: Mesa, sorte: Sorte) -> Bolhas {
        let prontas = RAIOS.map(|raio| desenhar_bolha(raio * mesa.lugar.e)).into();
        Bolhas { mesa, sorte, t: 0.0, sopradas: 0, estouradas: 0, prontas, voando: vec![], estouros: vec![] }
    }
}

/// Um filme fininho e colorido na borda, quase nada no meio, e o reflexo da janela.
fn desenhar_bolha(raio: f64) -> (Vec<u8>, usize, f64) {
    let lado = (raio * 2.0).ceil() as usize + 4;
    let mut pixels = vec![[0u8; 4]; lado * lado];
    let mut sujos = Vec::new();
    let mut papel = Papel { pixels: &mut pixels, l: lado as i32, a: lado as i32, sujos: &mut sujos };
    let c = lado as f64 / 2.0;
    let tudo = Ret { x0: 0, y0: 0, x1: lado as i32, y1: lado as i32 };
    let borda = |x: f64, y: f64, grossa: f64| {
        let d = f64::hypot(x - c, y - c);
        let corte = (raio + 0.5 - d).clamp(0.0, 1.0);
        let fundo = ((d - raio * (1.0 - grossa)) / (raio * grossa)).clamp(0.0, 1.0);
        corte * fundo * fundo
    };
    papel.disco(c, c, raio, [150, 205, 255], 0.10);
    // Um contorno escuro bem leve, para aparecer também em cima do branco.
    papel.pintar(tudo, [60, 96, 170], |x, y| borda(x, y, 0.12) * 0.5);
    for (cor, meio) in
        [([255u8, 120, 200], 0.4), ([110, 235, 255], 2.4), ([255, 225, 120], 4.1), ([150, 140, 255], 5.4)]
    {
        papel.pintar(tudo, cor, |x, y| {
            let longe = ((y - c).atan2(x - c) - meio).sin_cos().1;
            borda(x, y, 0.42) * longe.max(0.0).powi(2) * 0.85
        });
    }
    papel.elipse(c - raio * 0.36, c - raio * 0.44, raio * 0.24, raio * 0.14, [255, 255, 255], 0.9);
    papel.disco(c + raio * 0.42, c + raio * 0.46, raio * 0.07, [255, 255, 255], 0.7);
    (pixels.into_flattened(), lado, raio)
}

impl Cena for Bolhas {
    fn avancar(&mut self, dt: f64, _: &mut Papel) {
        self.t += dt;
        let Lugar { l, a, e } = self.mesa.lugar;
        let (px, py) = (self.mesa.ponteiro)();
        let mut fica = Vec::new();
        for mut b in self.voando.drain(..) {
            b.idade += dt;
            b.raio = b.cresce.0 + (b.cresce.1 - b.cresce.0) * crescer(b.idade, CRESCE_A_BOLHA);
            // O sopro perde força, e ela passa a subir devagar.
            let freio = (-dt * 0.9).exp();
            b.vx *= freio;
            if b.idade < PEGA_O_VENTO {
                b.vx += b.vento * dt / PEGA_O_VENTO;
            }
            b.vy = b.vy * freio - (1.0 - freio) * (46.0 + 900.0 / (b.raio / e)) * e;
            b.x += (b.vx + (self.t * 1.4 + b.fase).sin() * 26.0 * e * (b.idade / 0.6).min(1.0)) * dt;
            b.y += b.vy * dt;
            if b.x < b.raio || b.x > l - b.raio {
                b.vx = -b.vx * 0.6;
                b.x = b.x.clamp(b.raio, l - b.raio);
            }
            let tocou = f64::hypot(px - b.x, py - b.y) < b.raio + 6.0 * e;
            if tocou {
                self.estouradas += 1;
            }
            if tocou || b.y < b.raio * 0.8 {
                self.estouros.push(Estouro { onde: (b.x, b.y), raio: b.raio, cor: [120, 205, 255], t: 0.0 });
            } else if b.y < a + b.raio {
                fica.push(b);
            }
        }
        self.voando = fica;
        // As novas entram depois: aparecem primeiro onde a argola as deixou.
        for s in self.mesa.receber(dt) {
            self.sopradas += 1;
            let crescida = CRESCIDAS[(self.sorte.fracao() * CRESCIDAS.len() as f64) as usize] * e;
            self.voando.push(Bolha {
                x: s.x,
                y: s.y,
                vx: s.lado * 220.0 * e,
                vy: -self.sorte.entre(30.0, 90.0) * e,
                raio: s.raio,
                cresce: (s.raio, crescida),
                idade: 0.0,
                vento: s.lado * self.sorte.entre(0.02, 0.55) * l,
                fase: self.sorte.fracao() * TAU,
            });
        }
        passar_estouros(&mut self.estouros, dt);
        self.mesa.marcar(self.estouradas, self.sopradas);
    }

    fn frente(&mut self, papel: &mut Papel, _: &mut Elenco) {
        for b in &self.voando {
            let longe = |p: &&(Vec<u8>, usize, f64)| (p.2 - b.raio).abs();
            let pronta = self.prontas.iter().min_by(|p, q| longe(p).total_cmp(&longe(q)));
            let Some((imagem, lado, _)) = pronta else { continue };
            let canto = |v: f64| (v - *lado as f64 / 2.0).round() as i32;
            papel.carimbo(imagem, *lado, canto(b.x), canto(b.y), 1.0);
        }
        self.estouros.iter().for_each(|s| s.desenhar(papel, self.mesa.lugar.e));
    }

    fn acabou(&self) -> bool {
        self.mesa.fechada && self.voando.is_empty() && self.estouros.is_empty()
    }

    fn quadro(&self) -> Duration {
        QUADRO
    }
}

// ---------------------------------------------------------------- bola

const GRAVIDADE: f64 = 1150.0;
/// Segundos de jogo, se ninguém deixar cair.
const PARTIDA: f64 = 40.0;
/// Segundos esperando o primeiro toque.
const ESPERA_ALGUEM: f64 = 12.0;
/// Quicadas no chão, depois do primeiro toque, até a bola ir embora.
const QUEDAS: u32 = 3;

struct Bola {
    mesa: Mesa,
    /// O raio com que saiu das asas. Antes disso ela não existe.
    saiu: Option<f64>,
    raio: f64,
    /// Segundos desde que saiu.
    t: f64,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    giro: f64,
    ponteiro: (f64, f64),
    /// Segundos até o próximo toque valer.
    espera: f64,
    seguidos: u32,
    melhor: u32,
    quedas: u32,
    saindo: bool,
    estouros: Vec<Estouro>,
}

impl Bola {
    fn nova(mesa: Mesa) -> Bola {
        Bola {
            saiu: None,
            raio: 0.0,
            t: -AINDA_NA_ASA,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            giro: 0.0,
            ponteiro: (mesa.ponteiro)(),
            espera: 0.0,
            seguidos: 0,
            melhor: 0,
            quedas: 0,
            saindo: false,
            estouros: vec![],
            mesa,
        }
    }

    /// O ponteiro encostou: a bola vai para o lado oposto, mais forte se ele veio com força.
    fn rebater(&mut self, dt: f64) {
        let e = self.mesa.lugar.e;
        let agora = (self.mesa.ponteiro)();
        let antes = std::mem::replace(&mut self.ponteiro, agora);
        self.espera -= dt;
        // O ponto do caminho do ponteiro mais perto da bola: rápido, ele a atravessaria.
        let (dx, dy) = (agora.0 - antes.0, agora.1 - antes.1);
        let comprimento = dx * dx + dy * dy;
        let onde = if comprimento > 0.0 {
            (((self.x - antes.0) * dx + (self.y - antes.1) * dy) / comprimento).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (px, py) = (antes.0 + dx * onde, antes.1 + dy * onde);
        let (nx, ny) = (self.x - px, self.y - py);
        let longe = f64::hypot(nx, ny);
        if self.espera > 0.0 || longe > self.raio + 8.0 * e {
            return;
        }
        let (nx, ny) = if longe > 1.0 { (nx / longe, ny / longe) } else { (0.0, -1.0) };
        let veio = f64::hypot(dx, dy) / dt.max(1e-3);
        let forca = (620.0 * e + veio * 0.45).min(1500.0 * e);
        self.vx = nx * forca;
        // Sempre com um empurrãozinho para cima, para dar para continuar.
        self.vy = (ny * forca - 330.0 * e).max(-1500.0 * e);
        self.espera = 0.16;
        self.seguidos += 1;
        self.melhor = self.melhor.max(self.seguidos);
        self.estouros.push(Estouro {
            onde: (self.x - nx * self.raio, self.y - ny * self.raio),
            raio: 14.0 * e,
            cor: [255, 206, 84],
            t: 0.0,
        });
    }
}

impl Cena for Bola {
    fn avancar(&mut self, dt: f64, _: &mut Papel) {
        let Lugar { l, e, .. } = self.mesa.lugar;
        let saida = self.mesa.receber(dt).pop();
        let Some(saiu) = self.saiu else {
            self.ponteiro = (self.mesa.ponteiro)();
            if let Some(s) = saida {
                (self.saiu, self.raio, self.x, self.y) = (Some(s.raio), s.raio, s.x, s.y);
                (self.vx, self.vy) = (s.lado * 330.0 * e, -1050.0 * e);
            }
            return;
        };
        self.t += dt;
        if self.t < 0.0 {
            return;
        }
        self.raio = saiu + (46.0 * e - saiu) * crescer(self.t, 0.35);
        let ninguem = self.melhor == 0 && self.t > ESPERA_ALGUEM;
        self.saindo |= ninguem || self.t > PARTIDA || self.quedas >= QUEDAS;
        if self.saindo {
            // Rola até sair da tela pelo lado para onde já ia.
            self.vx = self.vx.abs().max(420.0 * e).copysign(self.vx);
        } else {
            self.rebater(dt);
        }
        self.vy += GRAVIDADE * e * dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let piso = self.mesa.chao - self.raio;
        if self.y > piso {
            self.y = piso;
            // Parada no chão não conta como mais uma queda.
            if self.vy > 200.0 * e && self.melhor > 0 {
                self.quedas += 1;
            }
            self.seguidos = 0;
            self.vy = if self.vy > 120.0 * e { -self.vy * 0.74 } else { 0.0 };
            self.vx *= if self.saindo { 1.0 } else { 0.94 };
        }
        if self.y < self.raio && self.vy < 0.0 {
            (self.y, self.vy) = (self.raio, -self.vy * 0.6);
        }
        if !self.saindo && (self.x < self.raio || self.x > l - self.raio) {
            self.x = self.x.clamp(self.raio, l - self.raio);
            self.vx = -self.vx * 0.82;
        }
        self.giro += self.vx / self.raio * dt;
        passar_estouros(&mut self.estouros, dt);
        self.mesa.marcar(self.melhor, 0);
    }

    fn frente(&mut self, papel: &mut Papel, _: &mut Elenco) {
        if self.saiu.is_none() {
            return;
        }
        let (e, r) = (self.mesa.lugar.e, self.raio);
        let alto = ((self.mesa.chao - r - self.y) / (600.0 * e)).clamp(0.0, 1.0);
        let sombra = r * (0.85 - 0.45 * alto);
        papel.elipse(self.x, self.mesa.chao - 3.0 * e, sombra, 6.0 * e, [0, 0, 0], 0.28 * (1.0 - alto));
        const GOMOS: [Cor; 6] = [
            [240, 74, 80],
            [250, 250, 252],
            [255, 196, 56],
            [250, 250, 252],
            [52, 146, 240],
            [250, 250, 252],
        ];
        let (sen, cos) = self.giro.sin_cos();
        // O meio dos gomos fica fora do centro, como em uma bola vista um pouco de cima.
        let polo = (0.22 * r * cos + 0.3 * r * sen, 0.22 * r * sen - 0.3 * r * cos);
        let (cx, cy) = (self.x, self.y);
        for (i, cor) in GOMOS.into_iter().enumerate() {
            let quadrado = Ret::em_volta(cx - r, cy - r, cx + r, cy + r);
            papel.pintar(quadrado, cor, |x, y| {
                let (dx, dy) = (x - cx, y - cy);
                let dentro = (r + 0.5 - f64::hypot(dx, dy)).clamp(0.0, 1.0);
                if dentro == 0.0 {
                    return 0.0;
                }
                let (ux, uy) = (dx - polo.0, dy - polo.1);
                let angulo = (uy.atan2(ux) - self.giro).rem_euclid(TAU) / (TAU / 6.0);
                // Quanto falta até a costura, em pixels.
                let borda = (angulo - i as f64 - 0.5).abs().min(6.0 - (angulo - i as f64 - 0.5).abs());
                let costura = (0.5 - borda) * (TAU / 6.0) * f64::hypot(ux, uy);
                dentro * (costura + 0.75).clamp(0.0, 1.0)
            });
        }
        papel.disco(cx + polo.0, cy + polo.1, r * 0.13, [250, 250, 252], 1.0);
        // Luz de cima e sombra embaixo não giram com ela.
        papel.pintar(Ret::em_volta(cx - r, cy - r, cx + r, cy + r), [20, 24, 60], |x, y| {
            let (dx, dy) = ((x - cx) / r, (y - cy) / r);
            let dentro = ((1.0 - f64::hypot(dx, dy)) * r + 0.5).clamp(0.0, 1.0);
            dentro * (f64::hypot(dx + 0.3, dy + 0.4) - 0.75).max(0.0) * 0.62
        });
        papel.elipse(cx - r * 0.34, cy - r * 0.46, r * 0.24, r * 0.14, [255, 255, 255], 0.75);
        self.estouros.iter().for_each(|s| s.desenhar(papel, e));
    }

    fn acabou(&self) -> bool {
        if self.saiu.is_none() {
            return self.mesa.fechada;
        }
        self.saindo && (self.x < -2.0 * self.raio || self.x > self.mesa.lugar.l + 2.0 * self.raio)
    }

    fn quadro(&self) -> Duration {
        QUADRO
    }
}

// ---------------------------------------------------------------- aviãozinho

/// Segundos voando até ir embora.
const VOO: f64 = 22.0;
/// Quantas vezes ele consegue escapar do ponteiro.
const FOLEGO: u32 = 4;
const DURA_O_DRIBLE: f64 = 0.55;
/// Do meio ao bico do aviãozinho.
const BICO_DO_AVIAO: f64 = 33.0 * 1.25;
/// Para onde aponta o bico quando sai da asa: para cima, um pouco para a esquerda.
const SAI_DA_ASA: f64 = -PI / 2.0 - 0.45;

struct Aviao {
    mesa: Mesa,
    sorte: Sorte,
    /// O tamanho com que saiu da asa, em relação ao normal. Antes disso ele não existe.
    saiu: Option<f64>,
    /// Segundos desde que saiu.
    t: f64,
    x: f64,
    y: f64,
    rumo: f64,
    /// Para onde está indo.
    meta: (f64, f64),
    folego: u32,
    /// Segundos que faltam do drible, e para que lado ele vira.
    drible: (f64, f64),
    rastro: Vec<(f64, f64)>,
    andou: f64,
    pego: Option<f64>,
    estouros: Vec<Estouro>,
}

impl Aviao {
    fn novo(mesa: Mesa, sorte: Sorte) -> Aviao {
        mesa.marcar(0, 1);
        Aviao {
            mesa,
            sorte,
            saiu: None,
            t: -AINDA_NA_ASA,
            x: 0.0,
            y: 0.0,
            rumo: SAI_DA_ASA,
            meta: (0.0, 0.0),
            folego: FOLEGO,
            drible: (0.0, 1.0),
            rastro: vec![],
            andou: 0.0,
            pego: None,
            estouros: vec![],
        }
    }

    fn voar(&mut self, dt: f64) {
        let Lugar { l, e, .. } = self.mesa.lugar;
        let (px, py) = (self.mesa.ponteiro)();
        let longe = f64::hypot(px - self.x, py - self.y);
        if longe < 36.0 * e && self.t > 0.7 {
            self.pego = Some(0.0);
            self.mesa.marcar(1, 1);
            self.estouros.push(Estouro {
                onde: (self.x, self.y),
                raio: 40.0 * e,
                cor: [255, 206, 84],
                t: 0.0,
            });
            return;
        }
        let indo_embora = self.t > VOO;
        if longe < 170.0 * e && self.folego > 0 && self.drible.0 <= 0.0 && self.t > 1.0 {
            self.folego -= 1;
            let lado = (self.rumo - (py - self.y).atan2(px - self.x)).sin();
            self.drible = (DURA_O_DRIBLE, if lado >= 0.0 { 1.0 } else { -1.0 });
        }
        self.drible.0 -= dt;
        if indo_embora {
            self.meta = (if self.meta.0 > l / 2.0 { l * 2.0 } else { -l }, self.mesa.lugar.a * 0.2);
        } else if f64::hypot(self.meta.0 - self.x, self.meta.1 - self.y) < 130.0 * e {
            self.meta = destino(&self.mesa.lugar, &mut self.sorte);
        }
        // Sai com o impulso do arremesso.
        let mut velocidade = 330.0 * e * (1.0 + 0.9 * (-2.5 * self.t).exp());
        if self.drible.0 > 0.0 {
            velocidade *= 1.9;
            self.rumo += self.drible.1 * 4.6 * dt;
        } else {
            let quer = (self.meta.1 - self.y).atan2(self.meta.0 - self.x);
            let falta = (quer - self.rumo + PI).rem_euclid(TAU) - PI;
            self.rumo += falta.clamp(-1.9 * dt, 1.9 * dt);
        }
        // Balança como papel no vento.
        let rumo = self.rumo + (self.t * 3.1).sin() * 0.13;
        self.x += rumo.cos() * velocidade * dt;
        self.y += rumo.sin() * velocidade * dt;
        self.andou += velocidade * dt;
        if self.andou > 26.0 * e {
            self.andou = 0.0;
            self.rastro.push((self.x, self.y));
            if self.rastro.len() > 16 {
                self.rastro.remove(0);
            }
        }
    }
}

fn destino(lugar: &Lugar, sorte: &mut Sorte) -> (f64, f64) {
    (sorte.entre(0.12, 0.88) * lugar.l, sorte.entre(0.12, 0.72) * lugar.a)
}

impl Cena for Aviao {
    fn avancar(&mut self, dt: f64, _: &mut Papel) {
        let saida = self.mesa.receber(dt).pop();
        if self.saiu.is_none() {
            if let Some(s) = saida {
                let Lugar { l, a, e } = self.mesa.lugar;
                self.saiu = Some(s.raio / (BICO_DO_AVIAO * e));
                (self.x, self.y) = (s.x, s.y);
                let longe = self.sorte.entre(0.25, 0.4) * l;
                let x = (s.x + s.lado * longe).clamp(0.12 * l, 0.88 * l);
                self.meta = (x, self.sorte.entre(0.15, 0.4) * a);
            }
            return;
        }
        self.t += dt;
        if self.t < 0.0 {
            return;
        }
        match &mut self.pego {
            // Pego, ele cai girando devagar.
            Some(t) => {
                *t += dt;
                self.rumo += 5.0 * dt;
                self.y += 160.0 * *t * self.mesa.lugar.e * dt;
            }
            None => self.voar(dt),
        }
        passar_estouros(&mut self.estouros, dt);
    }

    fn frente(&mut self, papel: &mut Papel, _: &mut Elenco) {
        let Some(saiu) = self.saiu else { return };
        let e = self.mesa.lugar.e;
        if self.pego.is_none() {
            for (i, &(x, y)) in self.rastro.iter().enumerate().filter(|(i, _)| i % 2 == 0) {
                let forca = i as f64 / self.rastro.len() as f64;
                papel.disco(x, y, 3.4 * e, [70, 110, 180], 0.4 * forca);
                papel.disco(x, y, 2.2 * e, [240, 246, 255], 0.9 * forca);
            }
        }
        let some = self.pego.map_or(1.0, |t| 1.0 - (t / 0.7).min(1.0));
        let (sen, cos) = self.rumo.sin_cos();
        let tamanho = 1.25 * e * (saiu + (1.0 - saiu) * crescer(self.t, 0.4));
        // Nunca de cabeça para baixo.
        let vira = if self.rumo.cos() < 0.0 { -1.0 } else { 1.0 };
        let ponto = |(u, v): (f64, f64)| {
            let (u, v) = (u * tamanho, v * tamanho * vira);
            (self.x + u * cos - v * sen, self.y + u * sen + v * cos)
        };
        // Uma beirada azul por baixo separa o papel branco de um fundo branco.
        papel.poligono(
            &[(38.0, 0.0), (-31.0, -21.0), (-20.0, 1.0), (-25.0, 17.0)].map(ponto),
            [44, 70, 128],
            some,
        );
        papel.poligono(&[(33.0, 0.0), (-19.0, 1.0), (-22.0, 13.0)].map(ponto), [164, 190, 226], some);
        papel.poligono(&[(33.0, -1.0), (-27.0, -17.5), (-18.0, 0.0)].map(ponto), [250, 252, 255], some);
        papel.poligono(&[(33.0, -0.5), (-18.0, -1.0), (-20.5, 5.0)].map(ponto), [214, 226, 244], some);
        self.estouros.iter().for_each(|s| s.desenhar(papel, e));
    }

    fn acabou(&self) -> bool {
        if self.saiu.is_none() {
            return self.mesa.fechada;
        }
        let folga = 80.0 * self.mesa.lugar.e;
        match self.pego {
            Some(t) => t > 0.8,
            None => self.t > VOO && (self.x < -folga || self.x > self.mesa.lugar.l + folga),
        }
    }

    fn quadro(&self) -> Duration {
        QUADRO
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::mascote::{Anim, Folha, Lado, cores_rgb};

    const DT: f64 = 1.0 / 60.0;
    /// Onde o Pingo pisa.
    const PES: (f64, f64) = (1700.0, 1032.0);

    /// O gesto de cada brinquedo, e quantas vezes ele o repete.
    fn gesto(brinquedo: Brinquedo) -> (Anim, usize) {
        match brinquedo {
            Brinquedo::Bolhas => (Anim::Bolhas(Lado::Esq), 3),
            Brinquedo::Bola => (Anim::Bola, 1),
            Brinquedo::Aviao => (Anim::Aviaozinho, 1),
        }
    }

    /// Um Pingo de mentira, que encena o gesto desde o começo.
    fn asa_do_gesto(brinquedo: Brinquedo, relogio: Rc<Cell<f64>>) -> impl FnMut() -> Soltos {
        let (anim, voltas) = gesto(brinquedo);
        let mut proximo = 0;
        move || {
            let ficha = anim.ficha();
            // O quadro que está na tela agora também conta.
            let ate = ((relogio.get() * ficha.fps) as usize + 1).min(voltas * ficha.quadros);
            let agora = std::mem::replace(&mut proximo, ate)..ate;
            let saidas = agora
                .flat_map(|q| ficha.solta.iter().filter(move |p| p.quadro == q % ficha.quadros))
                .map(|p| Saida { x: PES.0 + p.x, y: PES.1 + p.y, raio: p.raio, lado: -1.0 })
                .collect();
            Soltos { saidas, acabou: ate == voltas * ficha.quadros }
        }
    }

    fn mesa_de_teste(
        brinquedo: Brinquedo,
        m: &Monitor,
        asa: impl FnMut() -> Soltos + 'static,
        ponteiro: impl Fn() -> (f64, f64) + 'static,
    ) -> Mesa {
        Mesa {
            lugar: lugar(m),
            asa: Box::new(asa),
            espera: 0.0,
            fechada: false,
            chao: PES.1,
            placar: Rc::new(Cell::new(Placar { brinquedo, pontos: 0, total: 0 })),
            ponteiro: Box::new(ponteiro),
        }
    }

    fn monitor() -> Monitor {
        Monitor {
            tudo: windows::Win32::Foundation::RECT { left: 0, top: 0, right: 1920, bottom: 1080 },
            escala: 1.0,
            principal: true,
        }
    }

    /// Joga até o fim com este ponteiro. Devolve o placar e quantos segundos durou.
    fn jogar(
        brinquedo: Brinquedo,
        ponteiro: impl Fn(f64) -> (f64, f64) + 'static,
        mut ver: impl FnMut(f64, &mut Palco),
    ) -> (Placar, f64) {
        let m = monitor();
        let relogio = Rc::new(Cell::new(0.0));
        let hora = relogio.clone();
        let asa = asa_do_gesto(brinquedo, relogio.clone());
        let mesa = mesa_de_teste(brinquedo, &m, asa, move || ponteiro(hora.get()));
        let placar = mesa.placar.clone();
        let mut cena = nova(brinquedo, mesa, Sorte(5));
        let mut palco = Palco::sem_janela(&m).unwrap();
        let mut elenco = Elenco::default();
        while !cena.acabou() {
            palco.desenhar(cena.as_mut(), DT, &mut elenco);
            relogio.set(relogio.get() + DT);
            ver(relogio.get(), &mut palco);
            assert!(relogio.get() < 90.0, "{brinquedo:?} não acaba");
        }
        (placar.get(), relogio.get())
    }

    /// Um ponteiro que varre a tela.
    fn varrendo(t: f64) -> (f64, f64) {
        (960.0 + 900.0 * (t * 2.3).sin(), 540.0 + 430.0 * (t * 1.7).sin())
    }

    const LONGE: fn(f64) -> (f64, f64) = |_| (-1e6, -1e6);

    #[test]
    fn sozinhos_acabam_sem_pontos() {
        for brinquedo in [Brinquedo::Bolhas, Brinquedo::Bola, Brinquedo::Aviao] {
            let (placar, durou) = jogar(brinquedo, LONGE, |_, _| {});
            assert_eq!(placar.pontos, 0, "{brinquedo:?}");
            assert!((8.0..60.0).contains(&durou), "{brinquedo:?} durou {durou:.0} s");
        }
    }

    /// Solta uma coisa só, aos 2 s, e devolve onde e com que largura ela é vista em cada quadro.
    fn vista(brinquedo: Brinquedo, saida: Option<Saida>) -> Vec<Option<(f64, f64, f64)>> {
        let m = monitor();
        let mut n = 0;
        let asa = move || {
            n += 1;
            Soltos { saidas: saida.filter(|_| n == 120).into_iter().collect(), acabou: n > 120 }
        };
        let mut cena = nova(brinquedo, mesa_de_teste(brinquedo, &m, asa, || LONGE(0.0)), Sorte(5));
        let mut palco = Palco::sem_janela(&m).unwrap();
        let mut elenco = Elenco::default();
        let mut visto = vec![];
        while visto.len() < 180 && !cena.acabou() {
            palco.desenhar(cena.as_mut(), DT, &mut elenco);
            let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
            // Acima da sombra no chão.
            for (y, linha) in palco.pixels().as_chunks::<1920>().0.iter().take(1000).enumerate() {
                for (x, _) in linha.iter().enumerate().filter(|(_, p)| p[3] > 0) {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                }
            }
            visto.push((x1 > 0).then(|| {
                ((x0 + x1) as f64 / 2.0 + 0.5, (y0 + y1) as f64 / 2.0 + 0.5, (x1 - x0) as f64 + 1.0)
            }));
        }
        visto
    }

    #[test]
    fn nada_aparece_antes_de_sair_da_asa_e_tudo_nasce_no_lugar_dela() {
        for (brinquedo, raio) in
            [(Brinquedo::Bolhas, 10.4), (Brinquedo::Bola, 28.0), (Brinquedo::Aviao, 23.0)]
        {
            let saida = Saida { x: 1650.0, y: 890.0, raio, lado: -1.0 };
            let visto = vista(brinquedo, Some(saida));
            let primeiro = visto.iter().position(Option::is_some);
            assert_eq!(primeiro, Some(119), "{brinquedo:?}");
            let (x, y, largura) = visto[119].unwrap();
            let longe = f64::hypot(x - saida.x, y - saida.y);
            // O meio da caixa do avião não é o meio dele: as abas são tortas.
            assert!(longe < raio * 0.5, "{brinquedo:?} nasceu a {longe:.1} px da asa");
            assert!(largura < raio * 2.0 + 6.0, "{brinquedo:?} nasceu com {largura} px");
            // E vai para o lado certo, sem pular.
            let (x2, y2, _) = visto[122].unwrap();
            assert!(x2 < x + 1.0 && f64::hypot(x2 - x, y2 - y) < 80.0, "{brinquedo:?} foi a {x2}, {y2}");
            assert!(visto[150].unwrap().0 < x - 20.0, "{brinquedo:?}: {:?}", visto[150]);
        }
    }

    #[test]
    fn acaba_quando_ele_para_sem_soltar_nada_ou_some_sem_avisar() {
        for brinquedo in [Brinquedo::Bolhas, Brinquedo::Bola, Brinquedo::Aviao] {
            assert_eq!(vista(brinquedo, None), vec![None; 121], "{brinquedo:?}");
            let mesa = mesa_de_teste(brinquedo, &monitor(), Soltos::default, || LONGE(0.0));
            let mut cena = nova(brinquedo, mesa, Sorte(5));
            let mut palco = Palco::sem_janela(&monitor()).unwrap();
            let mut t = 0.0;
            while !cena.acabou() {
                palco.desenhar(cena.as_mut(), 0.1, &mut Elenco::default());
                t += 0.1;
                assert!(t < DESISTIR + 1.0, "{brinquedo:?} esperou {t:.0} s");
            }
        }
    }

    #[test]
    fn o_ponteiro_estoura_bolhas_e_rebate_a_bola() {
        let (bolhas, _) = jogar(Brinquedo::Bolhas, varrendo, |_, _| {});
        assert!(bolhas.pontos > 0 && bolhas.pontos <= bolhas.total, "{bolhas:?}");
        assert_eq!(bolhas.total, 18, "seis por sopro");
        let (bola, durou) = jogar(Brinquedo::Bola, varrendo, |_, _| {});
        assert!(bola.pontos > 0 && durou < PARTIDA + 20.0, "{bola:?} em {durou:.0} s");
    }

    #[test]
    fn da_para_pegar_o_aviaozinho() {
        let (aviao, _) = jogar(Brinquedo::Aviao, varrendo, |_, _| {});
        assert_eq!((aviao.pontos, aviao.total), (1, 1));
    }

    /// `PINGO_FOTOS=pasta cargo test fotos_dos_brinquedos -- --ignored`
    #[test]
    #[ignore = "grava imagens"]
    fn fotos_dos_brinquedos() {
        let pasta =
            std::path::PathBuf::from(std::env::var("PINGO_FOTOS").expect("diga a pasta em PINGO_FOTOS"));
        for brinquedo in [Brinquedo::Bolhas, Brinquedo::Bola, Brinquedo::Aviao] {
            let (anim, voltas) = gesto(brinquedo);
            let ficha = anim.ficha();
            let folha = Folha::abrir(anim, 1.0, None);
            // Em volta de cada saída, e depois com mais calma.
            let sai = ficha.solta[0].quadro as f64 / ficha.fps;
            let horas = [-0.05, 0.03, 0.1, 0.25, 0.45, 0.8, 3.6, 6.5].map(|t| sai + t);
            let (mut quadros, mut n) = (0, 0);
            let comeco = Instant::now();
            jogar(brinquedo, varrendo, |t, palco| {
                quadros += 1;
                if n == horas.len() || t < horas[n] {
                    return;
                }
                n += 1;
                let mut foto = mascote::Tela::nova(1920, 1080).unwrap();
                let mut sujos = Vec::new();
                let pixels = foto.pixels().as_chunks_mut::<4>().0;
                let mut papel = Papel { pixels, l: 1920, a: 1080, sujos: &mut sujos };
                papel.encher(0.0, 0.0, 960.0, 1080.0, [255, 255, 255], 1.0);
                papel.encher(960.0, 0.0, 1920.0, 1080.0, [30, 32, 40], 1.0);
                let q = (((t * ficha.fps) as usize).min(voltas * ficha.quadros - 1)) % ficha.quadros;
                let mut pingo = Vec::new();
                folha.compor(q, cores_rgb(t), &mut pingo);
                let canto = (PES.0 - folha.ancora.0, PES.1 - folha.ancora.1);
                papel.carimbo(&pingo, folha.largura, canto.0.round() as i32, canto.1.round() as i32, 1.0);
                papel.carimbo(palco.pixels().as_flattened(), 1920, 0, 0, 1.0);
                foto.salvar(&pasta.join(format!("brinquedo-{brinquedo:?}-{n}.bmp")));
            });
            println!(
                "{brinquedo:?}: {quadros} quadros, {:.2} ms cada",
                comeco.elapsed().as_secs_f64() * 1e3 / quadros as f64
            );
        }
    }
}
