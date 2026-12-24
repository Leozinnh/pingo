//! As falhas do modo hacker: a imagem rasga, as cores se separam e o monitor "perde o sinal".
//!
//! Para entortar a imagem é preciso ter uma cópia dela. A cópia fica só na memória, é refeita a
//! cada falha e some quando a cena acaba: nada é gravado, lido por programa nenhum nem enviado.
//!
//! Piscar a tela inteira faz mal a quem tem epilepsia fotossensível. Por isso o que muda depressa
//! ocupa pouco espaço, e a tela só escurece por inteiro duas vezes, bem separadas.

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, GetDC, ReleaseDC, SRCCOPY,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::core::w;

use super::cenas::{Cena, Elenco, Lugar};
use super::palco::Monitor;
use super::papel::{Cor, Papel, Ret, Sorte, suave};
use crate::mascote::{Tela, fonte};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Falha {
    /// Faixas da imagem fogem para os lados.
    Rasgo,
    /// Quadrados da imagem aparecem no lugar errado, como em um vídeo corrompido.
    Blocos,
    /// O vermelho e o azul se separam na tela toda.
    Cores,
    /// A imagem sobe e dá a volta, como em uma TV fora de sintonia.
    Rola,
    /// Tudo preto, com o aviso que os monitores mostram sem o cabo.
    SemSinal,
    /// Tudo preto, sem aviso.
    Apagao,
}

use Falha::{Apagao, Blocos, Cores, Rasgo, Rola, SemSinal};

/// Quando cada falha começa e quanto dura, em segundos.
const ROTEIRO: [(f64, f64, Falha); 15] = [
    (0.6, 0.3, Rasgo),
    (1.9, 0.35, Blocos),
    (3.1, 0.55, Rasgo),
    (4.4, 0.35, Cores),
    (5.3, 0.4, Rasgo),
    (6.2, 0.75, Rola),
    (7.4, 0.3, Blocos),
    (7.7, 1.7, SemSinal),
    (9.4, 0.5, Rasgo),
    (10.6, 0.45, Cores),
    (11.5, 0.5, Blocos),
    (12.6, 0.8, Rola),
    (13.9, 0.45, Cores),
    (14.35, 1.05, Rasgo),
    (15.4, 1.3, Apagao),
];

/// De quanto em quanto tempo os pedaços mudam de lugar.
const PASSO: f64 = 0.12;
/// Depois de uma pausa menor que esta, a cópia antiga ainda serve, e a nova sairia já com falha.
const PAUSA: f64 = 0.2;
/// Quando as linhas coloridas aparecem, como em uma tela com defeito.
const DEFEITO: f64 = 9.4;

pub struct Falhas {
    lugar: Lugar,
    canto: (i32, i32),
    t: f64,
    semente: u64,
    foto: Option<Tela>,
    qual: Option<usize>,
    /// Quando a última falha saiu da tela.
    limpa_desde: f64,
    aviso: Option<(Vec<[u8; 4]>, i32)>,
}

impl Falhas {
    pub fn novas(lugar: Lugar, m: &Monitor, semente: u64) -> Falhas {
        Falhas {
            lugar,
            canto: (m.tudo.left, m.tudo.top),
            t: 0.0,
            semente,
            foto: None,
            qual: None,
            limpa_desde: 0.0,
            aviso: None,
        }
    }

    /// Copia o que está neste monitor agora.
    fn fotografar(&mut self) {
        let (l, a) = (self.lugar.l as i32, self.lugar.a as i32);
        if self.foto.is_none() {
            self.foto = Tela::nova(l as usize, a as usize).ok();
        }
        let Some(foto) = &self.foto else { return };
        let copiou = unsafe {
            let tela = GetDC(None);
            let copiou = BitBlt(foto.dc, 0, 0, l, a, Some(tela), self.canto.0, self.canto.1, SRCCOPY);
            ReleaseDC(None, tela);
            copiou
        };
        if copiou.is_err() {
            self.foto = None;
        }
    }

    fn atual(&self) -> Option<(f64, f64, Falha)> {
        self.qual.map(|i| ROTEIRO[i])
    }
}

impl Cena for Falhas {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        let antes = self.t;
        self.t += dt;
        let agora = ROTEIRO.iter().position(|(de, dura, _)| (*de..de + dura).contains(&self.t));
        if self.qual.is_some() {
            self.limpa_desde = antes;
        }
        if agora != self.qual && agora.is_some() && self.t - self.limpa_desde > PAUSA {
            self.fotografar();
        }
        self.qual = agora;
        if antes < DEFEITO && self.t >= DEFEITO {
            let Lugar { l, a, e } = self.lugar;
            let mut sorte = Sorte(self.semente);
            for cor in [[255, 0, 170], [0, 255, 120], [0, 200, 255], [255, 255, 255]] as [Cor; 4] {
                let x = (sorte.entre(0.04, 0.96) * l).floor();
                fundo.encher(x, 0.0, x + (1.6 * e).round().max(1.0), a, cor, 0.85);
            }
        }
    }

    fn frente(&mut self, papel: &mut Papel, _: &mut Elenco) {
        let Some((de, dura, falha)) = self.atual() else { return };
        let (desde, e) = (self.t - de, self.lugar.e);
        let mut sorte = Sorte(self.semente ^ ((de * 1000.0) as u64) << 20 ^ ((desde / PASSO) as u64) << 8);
        match falha {
            SemSinal | Apagao => {
                papel.encher(0.0, 0.0, self.lugar.l, self.lugar.a, [0; 3], 1.0);
                if falha == SemSinal && desde > 0.35 {
                    let aviso = self.aviso.get_or_insert_with(|| aviso(e));
                    let (largura, altura) = (aviso.1, aviso.0.len() as i32 / aviso.1);
                    let (x, y) = ((papel.l - largura) / 2, (papel.a - altura) / 2);
                    papel.carimbo(aviso.0.as_flattened(), largura as usize, x, y, 1.0);
                }
                return;
            }
            _ => {}
        }
        let Some(foto) = &mut self.foto else { return };
        let foto: &[[u8; 4]] = foto.pixels().as_chunks::<4>().0;
        let (l, a) = (papel.l, papel.a);
        match falha {
            Rasgo => {
                // No máximo um quarto da tela por vez.
                for i in 0..9 {
                    let alta = if i < 3 { sorte.entre(18.0, 64.0) } else { sorte.entre(2.0, 16.0) } * e;
                    let y = sorte.fracao() * a as f64;
                    let foge = sorte.entre(-150.0, 150.0) * e;
                    let abre = sorte.entre(4.0, 20.0) * e;
                    faixa(papel, foto, y as i32..(y + alta) as i32, (foge as i32, 0), abre as i32);
                }
                for _ in 0..3 {
                    let y = (sorte.fracao() * a as f64) as i32;
                    chiado(papel, y..y + (sorte.entre(2.0, 7.0) * e) as i32, &mut sorte);
                }
            }
            Blocos => {
                let lado = (26.0 * e) as i32;
                for _ in 0..46 {
                    let (cx, cy) = (sorte.fracao() * l as f64, sorte.fracao() * a as f64);
                    let (cx, cy) = (cx as i32 / lado * lado, cy as i32 / lado * lado);
                    let largo = lado * sorte.entre(1.0, 7.0) as i32;
                    let de = (sorte.entre(-9.0, 9.0) as i32 * lado, sorte.entre(-9.0, 9.0) as i32 * lado);
                    let tinta = sorte.um_de(&[None, None, None, Some([0u8, 255, 110]), Some([255, 0, 150])]);
                    let r = Ret { x0: cx, y0: cy, x1: cx + largo, y1: cy + lado };
                    bloco(papel, foto, r, de, tinta);
                }
            }
            Cores => {
                // Abre e fecha, sem mudar de claro para escuro.
                let forca = suave(desde / 0.1) * suave((dura - desde) / 0.12);
                faixa(papel, foto, 0..a, (0, 0), (16.0 * e * forca) as i32);
                for _ in 0..4 {
                    let y = (sorte.fracao() * a as f64) as i32;
                    let foge = sorte.entre(-60.0, 60.0) * e;
                    faixa(papel, foto, y..y + (14.0 * e) as i32, (foge as i32, 0), (22.0 * e) as i32);
                }
            }
            _ => {
                // Uma volta inteira, começando e parando devagar.
                let sobe = (suave(desde / dura) * a as f64) as i32;
                faixa(papel, foto, 0..a, (0, sobe), (5.0 * e) as i32);
                let emenda = (a - sobe) as f64;
                papel.encher(0.0, emenda - 22.0 * e, l as f64, emenda + 22.0 * e, [6, 6, 8], 1.0);
                let y = emenda as i32;
                chiado(papel, y - (3.0 * e) as i32..y + (3.0 * e) as i32, &mut sorte);
            }
        }
    }

    fn acabou(&self) -> bool {
        self.t > ROTEIRO[ROTEIRO.len() - 1].0 + ROTEIRO[ROTEIRO.len() - 1].1
    }
}

/// Estas linhas da imagem fora do lugar por `foge`, com o vermelho e o azul separados por `abre`.
fn faixa(papel: &mut Papel, foto: &[[u8; 4]], linhas: std::ops::Range<i32>, foge: (i32, i32), abre: i32) {
    let r = Ret { x0: 0, y0: linhas.start, x1: papel.l, y1: linhas.end };
    let Some(r) = r.dentro_de(papel.l, papel.a) else { return };
    let l = papel.l as usize;
    // O que sai de um lado volta do outro.
    let comeco = |quanto: i32| (-quanto).rem_euclid(papel.l) as usize;
    let (azul, verde, vermelho) = (comeco(foge.0 - abre), comeco(foge.0), comeco(foge.0 + abre));
    for y in r.y0..r.y1 {
        let de = (y + foge.1).rem_euclid(papel.a) as usize * l;
        let de = &foto[de..de + l];
        let para = &mut papel.pixels[y as usize * l..(y as usize + 1) * l];
        let em = |inicio: usize| de[inicio..].iter().chain(&de[..inicio]);
        for (((p, b), g), r) in para.iter_mut().zip(em(azul)).zip(em(verde)).zip(em(vermelho)) {
            *p = [b[0], g[1], r[2], 255];
        }
    }
    papel.sujos.push(r);
}

fn bloco(papel: &mut Papel, foto: &[[u8; 4]], r: Ret, de: (i32, i32), tinta: Option<Cor>) {
    let Some(r) = r.dentro_de(papel.l, papel.a) else { return };
    for y in r.y0..r.y1 {
        let linha = (y + de.1).rem_euclid(papel.a) * papel.l;
        for x in r.x0..r.x1 {
            let [b, g, v, _] = foto[(linha + (x + de.0).rem_euclid(papel.l)) as usize];
            let p = match tinta {
                None => [b, g, v, 255],
                Some(cor) => {
                    let junta = |a: u8, b: u8| (a as u16 / 2 + b as u16 / 2) as u8;
                    [junta(b, cor[2]), junta(g, cor[1]), junta(v, cor[0]), 255]
                }
            };
            papel.pixels[(y * papel.l + x) as usize] = p;
        }
    }
    papel.sujos.push(r);
}

/// Linhas de TV fora do ar.
fn chiado(papel: &mut Papel, linhas: std::ops::Range<i32>, sorte: &mut Sorte) {
    let r = Ret { x0: 0, y0: linhas.start, x1: papel.l, y1: linhas.end };
    let Some(r) = r.dentro_de(papel.l, papel.a) else { return };
    for y in r.y0..r.y1 {
        for grupo in papel.pixels[(y * papel.l) as usize..((y + 1) * papel.l) as usize].chunks_mut(3) {
            let v = (sorte.fracao() * 235.0) as u8;
            grupo.fill([v, v, v, 255]);
        }
    }
    papel.sujos.push(r);
}

/// A caixinha que os monitores mostram quando o cabo sai.
fn aviso(e: f64) -> (Vec<[u8; 4]>, i32) {
    let (l, a) = ((430.0 * e) as i32, (150.0 * e) as i32);
    let Ok(mut tela) = Tela::nova(l as usize, a as usize) else { return (vec![[0, 0, 0, 255]], 1) };
    let borda = (2.0 * e).round().max(1.0) as i32;
    for (i, p) in tela.pixels().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i as i32 % l, i as i32 / l);
        let na_borda = x < borda || y < borda || x >= l - borda || y >= a - borda;
        *p = if na_borda { [150, 150, 150, 0] } else { [58, 30, 16, 0] };
    }
    unsafe {
        SetBkMode(tela.dc, TRANSPARENT);
        for (texto, altura, cor, de, ate) in [
            ("SEM SINAL", 40.0, 0x00FF_FFFF, 22.0, 88.0),
            ("HDMI 1   fora de alcance", 20.0, 0x00C8_C8C8, 88.0, 128.0),
        ] {
            let letra = fonte(altura * e, 600, w!("Segoe UI"));
            let antes = SelectObject(tela.dc, letra.into());
            SetTextColor(tela.dc, COLORREF(cor));
            let mut texto: Vec<u16> = texto.encode_utf16().collect();
            let mut onde = RECT { left: 0, top: (de * e) as i32, right: l, bottom: (ate * e) as i32 };
            DrawTextW(tela.dc, &mut texto, &mut onde, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(tela.dc, antes);
            let _ = DeleteObject(letra.into());
        }
    }
    // O Windows escreve sem marcar os pontos como opacos.
    (tela.pixels().as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2], 255]).collect(), l)
}

#[cfg(test)]
mod testes {
    use super::super::palco::Palco;
    use super::*;

    const L: i32 = 480;
    const A: i32 = 270;

    /// Uma cena com uma foto inventada, sem olhar a tela de quem roda os testes.
    fn ensaiar(cor: fn(i32, i32) -> [u8; 4], mut ver: impl FnMut(f64, Option<Falha>, &[[u8; 4]])) {
        let m = Monitor { tudo: RECT { left: 0, top: 0, right: L, bottom: A }, escala: 0.5, principal: true };
        let mut palco = Palco::sem_janela(&m).unwrap();
        let mut cena = Falhas::novas(super::super::lugar(&m), &m, 77);
        let mut elenco = Elenco::default();
        // Nunca fica limpa por tempo bastante para tirar outra foto.
        while !cena.acabou() {
            cena.limpa_desde = f64::MAX;
            let mut foto = Tela::nova(L as usize, A as usize).unwrap();
            for (i, p) in foto.pixels().as_chunks_mut::<4>().0.iter_mut().enumerate() {
                *p = cor(i as i32 % L, i as i32 / L);
            }
            cena.foto = Some(foto);
            palco.desenhar(&mut cena, 1.0 / 30.0, &mut elenco);
            ver(cena.t, cena.atual().map(|f| f.2), palco.pixels());
        }
    }

    #[test]
    fn entre_uma_falha_e_outra_a_tela_fica_livre() {
        let mut vistas = Vec::new();
        ensaiar(
            |x, y| [x as u8, y as u8, 90, 0],
            |t, falha, pixels| {
                let cobertos = pixels.iter().filter(|p| p[3] > 0).count() as f64 / (L * A) as f64;
                match falha {
                    None => assert!(cobertos < 0.02, "{t}: {cobertos}"),
                    Some(Rasgo | Blocos) => assert!((0.02..0.45).contains(&cobertos), "{t}: {cobertos}"),
                    Some(_) => assert_eq!(cobertos, 1.0, "{t}"),
                }
                vistas.extend(falha.filter(|f| !vistas.contains(f)));
            },
        );
        assert_eq!(vistas.len(), 6);
    }

    /// O limite de segurança é de três clarões por segundo.
    #[test]
    fn a_tela_nao_pisca() {
        let mut claro = true;
        let mut trocas = Vec::new();
        ensaiar(
            |_, _| [240, 240, 240, 0],
            |t, _, pixels| {
                // Por cima de uma tela branca, que é o pior caso.
                let luz = |p: &[u8; 4]| if p[3] == 0 { 240.0 } else { p[1] as f64 };
                let media = pixels.iter().map(luz).sum::<f64>() / pixels.len() as f64;
                let agora = media > 190.0;
                if agora != claro {
                    trocas.push(t);
                    claro = agora;
                }
            },
        );
        assert!((2..=4).contains(&trocas.len()), "{trocas:?}");
        assert!(trocas.windows(2).all(|t| t[1] - t[0] > 1.0), "{trocas:?}");
    }

    #[test]
    fn as_falhas_nao_se_atropelam() {
        assert!(ROTEIRO.windows(2).all(|f| f[0].0 + f[0].1 <= f[1].0 + 1e-9));
    }
}
