//! Letras para carimbar em uma cena, com contorno. O Windows desenha; nós damos a cor.

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET, DT_CALCRECT, DT_CENTER,
    DT_NOPREFIX, DT_WORDBREAK, DeleteObject, DrawTextW, GdiFlush, OUT_DEFAULT_PRECIS, SelectObject,
    SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::core::w;

use super::papel::{Cor, Papel};
use crate::mascote::Tela;

/// Um texto pronto para aparecer em qualquer lugar.
pub struct Letreiro {
    pixels: Vec<u8>,
    pub l: usize,
    pub a: usize,
}

pub struct Letra {
    /// A altura, em pixels da tela.
    pub altura: f64,
    pub cor: Cor,
    /// A cor e a grossura do contorno.
    pub borda: Option<(Cor, f64)>,
    /// Quebra em mais de uma linha para caber aqui.
    pub cabe: f64,
}

impl Letreiro {
    pub fn novo(texto: &str, letra: &Letra) -> Option<Letreiro> {
        let folga = letra.borda.map_or(0.0, |(_, g)| g).ceil() as i32 + 2;
        let mut letras: Vec<u16> = texto.encode_utf16().collect();
        if letras.is_empty() {
            return None;
        }
        let formato = DT_CENTER | DT_NOPREFIX | DT_WORDBREAK;
        // Só para medir; a de verdade nasce do tamanho certo.
        let medida = Tela::nova(1, 1).ok()?;
        let fonte = unsafe {
            CreateFontW(
                -letra.altura.round() as i32,
                0,
                0,
                0,
                900,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                0,
                w!("Segoe UI"),
            )
        };
        let mut caixa = RECT { right: letra.cabe.max(1.0) as i32, ..Default::default() };
        unsafe {
            let antes = SelectObject(medida.dc, fonte.into());
            DrawTextW(medida.dc, &mut letras, &mut caixa, formato | DT_CALCRECT);
            SelectObject(medida.dc, antes);
        }
        let (l, a) = ((caixa.right + 2 * folga).max(1) as usize, (caixa.bottom + 2 * folga).max(1) as usize);
        let mut tela = Tela::nova(l, a).ok()?;
        let mut onde =
            RECT { left: folga, top: folga, right: folga + caixa.right, bottom: folga + caixa.bottom };
        unsafe {
            let antes = SelectObject(tela.dc, fonte.into());
            SetBkMode(tela.dc, TRANSPARENT);
            SetTextColor(tela.dc, COLORREF(0xFF_FF_FF));
            DrawTextW(tela.dc, &mut letras, &mut onde, formato);
            SelectObject(tela.dc, antes);
            let _ = GdiFlush();
            let _ = DeleteObject(fonte.into());
        }
        // Branco no preto: o brilho de cada ponto é quanto a letra o cobre.
        let letras: Vec<u8> = tela.pixels().as_chunks::<4>().0.iter().map(|p| p[1]).collect();
        let contorno = letra.borda.map(|(cor, grossura)| (cor, engrossar(&letras, l, a, grossura)));
        let mut pixels = vec![0u8; l * a * 4];
        for (i, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let dentro = letras[i] as f32 / 255.0;
            let (fora, tras) =
                contorno.as_ref().map_or((0.0, [0; 3]), |(cor, c)| (c[i] as f32 / 255.0, *cor));
            let fora = fora * (1.0 - dentro);
            for (c, (frente, tras)) in letra.cor.into_iter().rev().zip(tras.into_iter().rev()).enumerate() {
                p[c] = (frente as f32 * dentro + tras as f32 * fora) as u8;
            }
            p[3] = ((dentro + fora) * 255.0) as u8;
        }
        Some(Letreiro { pixels, l, a })
    }

    /// Com o meio em `(x, y)`.
    pub fn carimbar(&self, papel: &mut Papel, x: f64, y: f64, opaco: f64) {
        let (x, y) = (x - self.l as f64 / 2.0, y - self.a as f64 / 2.0);
        papel.carimbo(&self.pixels, self.l, x.round() as i32, y.round() as i32, opaco);
    }
}

/// O maior valor em volta de cada ponto, até esta distância.
fn engrossar(letras: &[u8], l: usize, a: usize, raio: f64) -> Vec<u8> {
    let passos: Vec<(i32, i32)> = (0..24)
        .map(|i| {
            let (sen, cos) = (i as f64 * std::f64::consts::TAU / 24.0).sin_cos();
            ((cos * raio).round() as i32, (sen * raio).round() as i32)
        })
        .collect();
    let mut fora = letras.to_vec();
    for y in 0..a as i32 {
        for x in 0..l as i32 {
            let v = letras[(y * l as i32 + x) as usize];
            if v == 0 {
                continue;
            }
            for (dx, dy) in &passos {
                let (x, y) = (x + dx, y + dy);
                if (0..l as i32).contains(&x) && (0..a as i32).contains(&y) {
                    let p = &mut fora[(y * l as i32 + x) as usize];
                    *p = (*p).max(v);
                }
            }
        }
    }
    fora
}
