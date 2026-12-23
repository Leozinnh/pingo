//! Memória de imagem que o Windows usa para mostrar uma janela transparente.

use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::Result;

/// Uma imagem em um lugar da tela, em BGRA já multiplicado pela transparência.
#[derive(Default)]
pub struct Imagem {
    pub pixels: Vec<u8>,
    pub x: i32,
    pub y: i32,
    pub largura: i32,
    pub altura: i32,
}

/// Memória de imagem que o Windows lê para compor a janela.
pub struct Tela {
    pub dc: HDC,
    imagem: HBITMAP,
    original: HGDIOBJ,
    bits: *mut u8,
    pub largura: usize,
    pub altura: usize,
}

impl Tela {
    pub fn nova(largura: usize, altura: usize) -> Result<Tela> {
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
            Ok(Tela { dc, imagem, original, bits: bits.cast(), largura, altura })
        }
    }

    pub fn copiar(&mut self, imagem: &Imagem) -> (POINT, SIZE) {
        let linha = imagem.largura as usize * 4;
        let passo = self.largura * 4;
        for (de, para) in imagem.pixels.chunks_exact(linha).zip(self.pixels().chunks_exact_mut(passo)) {
            para[..linha].copy_from_slice(de);
        }
        (POINT { x: imagem.x, y: imagem.y }, SIZE { cx: imagem.largura, cy: imagem.altura })
    }

    /// Mistura duas imagens, cada uma no seu lugar. `quanto` vai de 0 (só `a`) a 256 (só `b`).
    pub fn misturar(&mut self, a: &Imagem, b: &Imagem, quanto: u32) -> (POINT, SIZE) {
        let (x, y) = (a.x.min(b.x), a.y.min(b.y));
        let cx = (a.x + a.largura).max(b.x + b.largura) - x;
        let cy = (a.y + a.altura).max(b.y + b.altura) - y;
        if cx as usize > self.largura || cy as usize > self.altura {
            // Longe demais uma da outra, como ao pegá-lo com o mouse de repente.
            return self.copiar(b);
        }
        let passo = self.largura * 4;
        let pixels = self.pixels();
        for linha in pixels.chunks_exact_mut(passo).take(cy as usize) {
            linha[..cx as usize * 4].fill(0);
        }
        for (imagem, peso) in [(a, 256 - quanto), (b, quanto)] {
            let linha = imagem.largura as usize * 4;
            let inicio = (imagem.y - y) as usize * passo + (imagem.x - x) as usize * 4;
            for (de, para) in imagem.pixels.chunks_exact(linha).zip(pixels[inicio..].chunks_mut(passo)) {
                for (de, para) in de.iter().zip(para) {
                    *para += (*de as u32 * peso / 256) as u8;
                }
            }
        }
        (POINT { x, y }, SIZE { cx, cy })
    }

    /// Mostra em uma janela transparente o que está na memória.
    pub fn mostrar(&self, hwnd: HWND, posicao: POINT, tamanho: SIZE) {
        let mistura = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        // Pode falhar com a tela bloqueada; o próximo quadro tenta de novo.
        unsafe {
            let _ = UpdateLayeredWindow(
                hwnd,
                None,
                Some(&posicao),
                Some(&tamanho),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mistura),
                ULW_ALPHA,
            );
        }
    }

    pub fn pixels(&mut self) -> &mut [u8] {
        // SAFETY: `bits` aponta para `largura * altura` pixels de 4 bytes que vivem até `drop`.
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.largura * self.altura * 4) }
    }
}

#[cfg(test)]
impl Tela {
    /// Grava como BMP, para conferir um desenho sem abrir janela.
    pub fn salvar(&mut self, arquivo: &std::path::Path) {
        let (largura, altura) = (self.largura as u32, self.altura as u32);
        let mut dados = b"BM".to_vec();
        for v in [54 + largura * altura * 4, 0, 54, 40, largura, altura.wrapping_neg(), 1 | 32 << 16] {
            dados.extend(v.to_le_bytes());
        }
        dados.extend([0; 24]);
        dados.extend_from_slice(self.pixels());
        std::fs::write(arquivo, dados).unwrap();
    }
}

impl Drop for Tela {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.original);
            let _ = DeleteObject(self.imagem.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
