//! A janela em que o Pingo senta. Só olha onde ela está: não mexe nela nem lê o que há dentro.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible, IsZoomed};

use super::brincadeiras::{Retangulo, Vista};
use super::estado::Borda;
use super::maos;

/// A primeira janela, da frente para trás, em que há lugar para ele: `cabe` diz se ele cabe acima
/// da borda. Com `pes`, vale a que estiver logo abaixo deles.
pub fn escolher(cabe: impl Fn(&Borda) -> bool, pes: Option<(f64, f64)>) -> Option<(isize, Borda)> {
    let lista = maos::listar();
    let mut servem = lista.iter().enumerate().filter(|(_, v)| v.assento).filter_map(|(i, v)| {
        let r = &v.visivel;
        let mut borda = Borda::inteira(r.esquerda as f64, r.direita as f64, r.topo as f64);
        borda.livre = maior_vao(r, &lista[..i]);
        cabe(&borda).then_some((v.id, borda))
    });
    let Some((x, y)) = pes else { return servem.next() };
    servem
        .filter(|(_, b)| (b.livre.0..b.livre.1).contains(&x) && b.topo >= y)
        .min_by(|a, b| a.1.topo.total_cmp(&b.1.topo))
}

/// O maior pedaço da borda de cima sem nenhuma destas janelas na frente.
fn maior_vao(r: &Retangulo, na_frente: &[Vista]) -> (f64, f64) {
    let y = r.topo + 4;
    let mut tapados: Vec<(i32, i32)> = na_frente
        .iter()
        .map(|v| &v.visivel)
        .filter(|f| f.topo <= y && y < f.base)
        .map(|f| (f.esquerda, f.direita))
        .collect();
    tapados.sort_unstable();
    tapados.push((r.direita, r.direita));
    let (mut melhor, mut inicio) = ((r.esquerda, r.esquerda), r.esquerda);
    for (esquerda, direita) in tapados {
        let fim = esquerda.min(r.direita);
        if fim - inicio > melhor.1 - melhor.0 {
            melhor = (inicio, fim);
        }
        inicio = inicio.max(direita);
    }
    (melhor.0 as f64, melhor.1 as f64)
}

/// Onde está a borda de cima dela agora. `None` se fechou, foi minimizada ou maximizada.
///
/// É perguntado a cada quadro com ele em cima dela, por isso só faz perguntas baratas.
pub fn borda(id: isize) -> Option<Borda> {
    let hwnd = HWND(id as _);
    let mut r = RECT::default();
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() {
            return None;
        }
        // A parte que se vê, sem as bordas invisíveis.
        let tamanho = size_of::<RECT>() as u32;
        DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), tamanho).ok()?;
    }
    Some(Borda::inteira(r.left as f64, r.right as f64, r.top as f64))
}

/// Este ponto dela está à vista, sem outra janela na frente.
pub fn a_vista(id: isize, x: f64, y: f64) -> bool {
    let da_frente = maos::listar().into_iter().find(|v| v.id == id || v.visivel.contem(x, y));
    da_frente.is_some_and(|v| v.id == id)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_o_maior_pedaco_da_borda_que_aparece() {
        let r = |esquerda, topo, direita, base| Retangulo { esquerda, topo, direita, base };
        let dela = r(100, 300, 1100, 900);
        let vao = |frente: &[Retangulo]| {
            let vista = |v: &Retangulo| Vista {
                id: 0,
                inteira: *v,
                visivel: *v,
                comum: true,
                maximizada: false,
                assento: true,
            };
            maior_vao(&dela, &frente.iter().map(vista).collect::<Vec<_>>())
        };
        assert_eq!(vao(&[]), (100.0, 1100.0));
        assert_eq!(vao(&[r(0, 400, 1920, 900)]), (100.0, 1100.0), "abaixo da borda não conta");
        assert_eq!(vao(&[r(0, 0, 500, 900)]), (500.0, 1100.0));
        assert_eq!(vao(&[r(600, 0, 700, 900), r(0, 0, 200, 900)]), (200.0, 600.0));
        assert_eq!(vao(&[r(300, 0, 900, 900), r(400, 0, 500, 900)]), (100.0, 300.0));
        let tapada = vao(&[r(0, 0, 1920, 1080)]);
        assert_eq!(tapada.0, tapada.1);
    }
}
