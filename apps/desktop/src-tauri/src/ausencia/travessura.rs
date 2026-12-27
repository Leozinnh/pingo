//! Os enfeites das travessuras do Pingo com o ponteiro e com as janelas: a linha de pesca, as
//! estrelas da batida, a poeira, os respingos do surfe e o rastro do ponteiro chutado.
//!
//! Aqui é só desenho. Quem mexe em alguma coisa é `mascote::travessuras`, que diz a cada instante
//! o que mostrar.

use std::f64::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::cenas::{Cena, Elenco, Lugar};
use super::palco::{self, Monitor, Palco};
use super::papel::{Cor, Papel, Sorte};
use super::{EM_SHOW, apresentar, lugar, por_monitor, sorte};
use crate::mascote;

/// Um lugar da tela, em pixels.
type Ponto = (f64, f64);

/// Da ponta da vara ao anzol.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Linha {
    pub de: Ponto,
    pub ate: Ponto,
    /// 0 é esticada; 1, bem frouxa.
    pub folga: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Enfeite {
    /// Fica na tela até a próxima.
    Linha(Option<Linha>),
    /// O clarão de uma pancada, com estrelas para todo lado.
    Batida(Ponto),
    /// Só umas estrelinhas.
    Estrelas(Ponto),
    /// Uma nuvenzinha que corre para este lado: -1 é a esquerda.
    Poeira(Ponto, f64),
    /// Gotas que pulam para este lado.
    Respingo(Ponto, f64),
    /// Por onde o ponteiro acabou de passar.
    Rastro(Ponto),
}

#[derive(Default)]
struct Pedidos {
    linha: Option<Linha>,
    novos: Vec<Enfeite>,
}

const QUADRO: Duration = Duration::from_millis(16);
/// Se ninguém pedir nada por este tempo, a brincadeira morreu sem avisar.
const ESQUECIDA: Duration = Duration::from_secs(20);

static PEDIDOS: Mutex<Pedidos> = Mutex::new(Pedidos { linha: None, novos: Vec::new() });
static NA_TELA: AtomicBool = AtomicBool::new(false);
/// Não vem mais nada: some quando o que voa acabar.
static ACABOU: AtomicBool = AtomicBool::new(false);
/// Some já.
static GUARDAR: AtomicBool = AtomicBool::new(false);

fn pedidos() -> MutexGuard<'static, Pedidos> {
    PEDIDOS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Prepara a tela em que fica este ponto. Falso se já houver outro espetáculo acontecendo.
pub fn abrir(onde: Ponto) -> bool {
    if !mascote::telas_cheias().is_empty() || EM_SHOW.swap(true, Ordering::Relaxed) {
        return false;
    }
    *pedidos() = Pedidos::default();
    ACABOU.store(false, Ordering::Relaxed);
    GUARDAR.store(false, Ordering::Relaxed);
    NA_TELA.store(true, Ordering::Relaxed);
    let fechar = || {
        EM_SHOW.store(false, Ordering::Relaxed);
        NA_TELA.store(false, Ordering::Relaxed);
    };
    let mostrar = move || {
        por_monitor();
        encenar(onde);
        fechar();
    };
    let abriu = std::thread::Builder::new().name("travessura".into()).spawn(mostrar).is_ok();
    if !abriu {
        fechar();
    }
    abriu
}

pub fn mostrar(enfeite: Enfeite) {
    if !na_tela() {
        return;
    }
    let mut pedidos = pedidos();
    match enfeite {
        Enfeite::Linha(linha) => pedidos.linha = linha,
        _ => pedidos.novos.push(enfeite),
    }
}

/// A brincadeira terminou, e o que ainda está voando pode acabar de cair.
pub fn encerrar() {
    pedidos().linha = None;
    ACABOU.store(true, Ordering::Relaxed);
}

pub fn guardar() {
    GUARDAR.store(true, Ordering::Relaxed);
}

pub fn na_tela() -> bool {
    NA_TELA.load(Ordering::Relaxed)
}

fn encenar((x, y): Ponto) -> Option<()> {
    let monitores = palco::monitores();
    let dentro = |m: &&Monitor| {
        let r = &m.tudo;
        (r.left as f64..r.right as f64).contains(&x) && (r.top as f64..=r.bottom as f64).contains(&y)
    };
    let monitor = monitores.iter().find(dentro).or(monitores.first())?;
    let canto = (monitor.tudo.left as f64, monitor.tudo.top as f64);
    let cena: Box<dyn Cena> = Box::new(Enfeites::novos(lugar(monitor), canto, sorte()));
    let palco = Palco::abrir(monitor).ok()?;
    let mut conferiu = Instant::now();
    apresentar(&mut [(palco, cena)], &mut Elenco::default(), &mut || {
        if GUARDAR.load(Ordering::Relaxed) {
            return true;
        }
        if conferiu.elapsed() < Duration::from_secs(1) {
            return false;
        }
        conferiu = Instant::now();
        !mascote::a_vista() || mascote::tela_bloqueada() || !mascote::telas_cheias().is_empty()
    });
    Some(())
}

#[derive(Clone, Copy, PartialEq)]
enum Forma {
    Estrela(Cor),
    Gota,
    Nuvem,
    Rastro,
    /// O clarão da pancada, que não sai do lugar.
    Clarao,
}

struct Pedaco {
    forma: Forma,
    onde: Ponto,
    vel: Ponto,
    /// Quanto cai, em pixels por segundo ao quadrado.
    peso: f64,
    raio: f64,
    giro: f64,
    t: f64,
    dura: f64,
}

struct Enfeites {
    lugar: Lugar,
    canto: Ponto,
    sorte: Sorte,
    linha: Option<Linha>,
    pedacos: Vec<Pedaco>,
    calado: Instant,
}

const AMARELO: Cor = [255, 206, 64];
const LARANJA: Cor = [255, 140, 50];
const ROXO: Cor = [168, 100, 255];
const BRANCO: Cor = [255, 255, 255];
const ESCURO: Cor = [38, 34, 66];

impl Enfeites {
    fn novos(lugar: Lugar, canto: Ponto, sorte: Sorte) -> Enfeites {
        Enfeites { lugar, canto, sorte, linha: None, pedacos: vec![], calado: Instant::now() }
    }

    fn receber(&mut self, Pedidos { linha, novos }: Pedidos) {
        if linha.is_some() || !novos.is_empty() {
            self.calado = Instant::now();
        }
        let canto = self.canto;
        let aqui = |p: Ponto| (p.0 - canto.0, p.1 - canto.1);
        self.linha = linha.map(|l| Linha { de: aqui(l.de), ate: aqui(l.ate), ..l });
        for enfeite in novos {
            match enfeite {
                Enfeite::Linha(_) => {}
                Enfeite::Batida(p) => {
                    self.por(Forma::Clarao, aqui(p), (0.0, 0.0), 0.0, 54.0, 0.32);
                    self.estrelas(aqui(p), 11, 430.0, 11.0);
                }
                Enfeite::Estrelas(p) => self.estrelas(aqui(p), 7, 250.0, 7.5),
                Enfeite::Poeira(p, lado) => {
                    for _ in 0..2 {
                        let vel = (lado * self.sorte.entre(30.0, 110.0), -self.sorte.entre(10.0, 50.0));
                        let raio = self.sorte.entre(6.0, 11.0);
                        self.por(Forma::Nuvem, aqui(p), vel, 0.0, raio, 0.5);
                    }
                }
                Enfeite::Respingo(p, lado) => {
                    for _ in 0..3 {
                        let vel = (lado * self.sorte.entre(60.0, 260.0), -self.sorte.entre(120.0, 330.0));
                        let raio = self.sorte.entre(2.6, 5.4);
                        self.por(Forma::Gota, aqui(p), vel, 900.0, raio, 0.7);
                    }
                }
                Enfeite::Rastro(p) => self.por(Forma::Rastro, aqui(p), (0.0, 0.0), 0.0, 8.0, 0.34),
            }
        }
    }

    fn estrelas(&mut self, onde: Ponto, quantas: usize, forca: f64, raio: f64) {
        for i in 0..quantas {
            let rumo = (i as f64 + self.sorte.fracao()) / quantas as f64 * TAU;
            let forca = forca * self.sorte.entre(0.6, 1.1);
            let vel = (rumo.cos() * forca, rumo.sin() * forca - 140.0);
            let cor = [AMARELO, AMARELO, LARANJA, ROXO][i % 4];
            let raio = raio * self.sorte.entre(0.7, 1.2);
            self.por(Forma::Estrela(cor), onde, vel, 900.0, raio, 0.75);
        }
    }

    /// Medidas a 100% de escala.
    fn por(&mut self, forma: Forma, onde: Ponto, vel: Ponto, peso: f64, raio: f64, dura: f64) {
        let e = self.lugar.e;
        let giro = self.sorte.fracao() * TAU;
        let vel = (vel.0 * e, vel.1 * e);
        self.pedacos.push(Pedaco { forma, onde, vel, peso: peso * e, raio: raio * e, giro, t: 0.0, dura });
    }
}

impl Cena for Enfeites {
    fn avancar(&mut self, dt: f64, _: &mut Papel) {
        for p in &mut self.pedacos {
            p.t += dt;
            p.vel.1 += p.peso * dt;
            p.onde = (p.onde.0 + p.vel.0 * dt, p.onde.1 + p.vel.1 * dt);
            p.giro += 5.0 * dt;
        }
        self.pedacos.retain(|p| p.t < p.dura);
        let novos = {
            let mut pedidos = pedidos();
            Pedidos { linha: pedidos.linha, novos: std::mem::take(&mut pedidos.novos) }
        };
        self.receber(novos);
    }

    fn frente(&mut self, papel: &mut Papel, _: &mut Elenco) {
        let e = self.lugar.e;
        for p in &self.pedacos {
            desenhar(p, papel, e);
        }
        if let Some(linha) = &self.linha {
            pescar(linha, papel, e);
        }
    }

    fn acabou(&self) -> bool {
        (ACABOU.load(Ordering::Relaxed) && self.pedacos.is_empty() && self.linha.is_none())
            || self.calado.elapsed() > ESQUECIDA
    }

    fn quadro(&self) -> Duration {
        QUADRO
    }
}

fn desenhar(p: &Pedaco, papel: &mut Papel, e: f64) {
    let (t, (x, y)) = (p.t / p.dura, p.onde);
    let some = 1.0 - t * t;
    match p.forma {
        Forma::Estrela(cor) => {
            // O contorno escuro faz a estrela aparecer também em cima do branco.
            papel.estrela(x, y, p.raio + 1.6 * e, p.giro, ESCURO, 0.55 * some);
            papel.estrela(x, y, p.raio, p.giro, cor, some);
        }
        Forma::Gota => {
            papel.disco(x, y, p.raio + 0.9 * e, [30, 110, 200], 0.5 * some);
            papel.disco(x, y, p.raio, [120, 208, 255], some);
            papel.disco(x - p.raio * 0.3, y - p.raio * 0.3, p.raio * 0.35, BRANCO, 0.9 * some);
        }
        Forma::Nuvem => {
            let raio = p.raio * (0.7 + 0.8 * t);
            papel.disco(x, y, raio + 0.8 * e, [150, 146, 176], 0.4 * (1.0 - t));
            papel.disco(x, y, raio, [236, 234, 246], 0.85 * (1.0 - t));
        }
        Forma::Rastro => {
            papel.disco(x, y, p.raio * (1.0 - 0.7 * t), ROXO, 0.45 * (1.0 - t));
            papel.disco(x, y, p.raio * 0.55 * (1.0 - 0.7 * t), AMARELO, 0.8 * (1.0 - t));
        }
        Forma::Clarao => {
            let cresce = 0.45 + 0.55 * (1.0 - (1.0 - (t * 2.4).min(1.0)).powi(3));
            for (raio, cor) in [(1.0, ESCURO), (0.93, LARANJA), (0.7, AMARELO), (0.42, BRANCO)] {
                papel.poligono(&estouro(p.onde, p.raio * raio * cresce, p.giro), cor, some);
            }
        }
    }
}

/// As pontas desiguais de um "POU!" de gibi.
fn estouro((x, y): Ponto, raio: f64, giro: f64) -> Vec<Ponto> {
    (0..22)
        .map(|i| {
            let r = if i % 2 == 1 { 0.6 } else { [1.0, 0.82, 0.94, 0.78][i / 2 % 4] };
            let (sen, cos) = (giro + i as f64 / 22.0 * TAU).sin_cos();
            (x + cos * raio * r, y + sen * raio * r)
        })
        .collect()
}

/// A linha cai com o próprio peso quando está frouxa.
fn curva(linha: &Linha, t: f64) -> Ponto {
    let ((ax, ay), (bx, by)) = (linha.de, linha.ate);
    let barriga = linha.folga * f64::hypot(bx - ax, by - ay) * 0.35;
    (ax + (bx - ax) * t, ay + (by - ay) * t + barriga * 4.0 * t * (1.0 - t))
}

fn pescar(linha: &Linha, papel: &mut Papel, e: f64) {
    const PARTES: usize = 20;
    for (grossura, cor, opaco) in [(3.4, ESCURO, 0.5), (1.6, BRANCO, 1.0)] {
        for i in 0..PARTES {
            let em = |i: usize| curva(linha, i as f64 / PARTES as f64);
            papel.risco(em(i), em(i + 1), grossura * e, cor, opaco);
        }
    }
    // A boia perto da ponta, e o anzol.
    let (x, y) = linha.ate;
    let longe = f64::hypot(x - linha.de.0, y - linha.de.1).max(1.0);
    let boia = curva(linha, 1.0 - (30.0 * e / longe).min(0.5));
    papel.disco(boia.0, boia.1, 7.4 * e, ESCURO, 0.6);
    papel.disco(boia.0, boia.1, 6.2 * e, BRANCO, 1.0);
    papel.elipse(boia.0, boia.1 - 2.2 * e, 5.4 * e, 3.6 * e, [240, 70, 80], 1.0);
    for (grossura, cor) in [(4.4, ESCURO), (2.2, [214, 220, 236])] {
        let mut antes = (x, y);
        for i in 1..=8 {
            let (sen, cos) = (i as f64 / 8.0 * TAU * 0.6).sin_cos();
            let ponto = (x - (1.0 - cos) * 5.0 * e, y + 4.0 * e + sen * 6.0 * e);
            papel.risco(antes, ponto, grossura * e, cor, 0.95);
            antes = ponto;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const LUGAR: Lugar = Lugar { l: 400.0, a: 300.0, e: 1.0 };

    fn pintados(cena: &mut Enfeites) -> usize {
        let (mut pixels, mut sujos) = (vec![[0u8; 4]; 400 * 300], Vec::new());
        cena.frente(
            &mut Papel { pixels: &mut pixels, l: 400, a: 300, sujos: &mut sujos },
            &mut Elenco::default(),
        );
        pixels.iter().filter(|p| p[3] > 100).count()
    }

    #[test]
    fn desenha_no_monitor_certo_e_nada_sobra_na_tela() {
        // Um monitor à esquerda do principal.
        let mut cena = Enfeites::novos(LUGAR, (-400.0, 0.0), Sorte(7));
        assert_eq!(pintados(&mut cena), 0);
        let linha = Linha { de: (-380.0, 100.0), ate: (-60.0, 180.0), folga: 0.3 };
        let novos = vec![
            Enfeite::Batida((-200.0, 150.0)),
            Enfeite::Respingo((-100.0, 200.0), 1.0),
            Enfeite::Poeira((-100.0, 280.0), -1.0),
            Enfeite::Rastro((-300.0, 50.0)),
        ];
        cena.receber(Pedidos { linha: Some(linha), novos });
        assert!(pintados(&mut cena) > 1500);
        cena.receber(Pedidos::default());
        for _ in 0..120 {
            cena.pedacos.iter_mut().for_each(|p| p.t += 0.01);
            cena.pedacos.retain(|p| p.t < p.dura);
        }
        assert_eq!(pintados(&mut cena), 0);
    }

    #[test]
    fn a_linha_vai_da_vara_ao_anzol_e_so_pende_quando_esta_frouxa() {
        let linha = Linha { de: (10.0, 20.0), ate: (210.0, 20.0), folga: 0.5 };
        assert_eq!((curva(&linha, 0.0), curva(&linha, 1.0)), (linha.de, linha.ate));
        assert!(curva(&linha, 0.5).1 > 50.0);
        assert_eq!(curva(&Linha { folga: 0.0, ..linha }, 0.5).1, 20.0);
    }
}
