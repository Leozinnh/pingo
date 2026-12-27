//! O desenho do papel: cores, sombra, faixa de cola, canto dobrado e botões. Medidas a 100% de
//! escala, a partir do canto do papel; o que está escrito nele fica com `editor`.

use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateFontW, DEFAULT_CHARSET, DT_CENTER,
    DT_LEFT, DeleteDC, DeleteObject, FONT_QUALITY, GetTextFaceW, GetTextMetricsW, HFONT, OUT_DEFAULT_PRECIS,
    SelectObject, SetBkMode, TEXTMETRICW, TRANSPARENT,
};
use windows::core::{Result, w};

use super::{Cor, Lugar};
use crate::mascote::{self, Area, Pincel, Tela};

/// Espaço em volta do papel, para a sombra.
pub const MARGEM: f64 = 16.0;
/// A parte de cima, com a cola atrás: é por ela que se arrasta.
pub const FAIXA: f64 = 30.0;
/// O canto dobrado, que também muda o tamanho.
const DOBRA: f64 = 20.0;
/// Onde o mouse pega o canto: um pouco mais que a dobra.
const ALCA: f64 = 24.0;
pub const TAMANHO: (i32, i32) = (230, 230);
pub const MENOR: (i32, i32) = (180, 130);
pub const MAIOR: (i32, i32) = (900, 900);
const LETRA: f64 = 15.0;
/// Das bolinhas de cor, na faixa.
const PASSO: f64 = 19.0;
const BOTAO: f64 = 26.0;

pub struct Cores {
    pub papel: mascote::Cor,
    pub faixa: mascote::Cor,
    pub tinta: mascote::Cor,
}

impl Cor {
    /// As mesmas de `painel/src/listas.css`.
    pub fn cores(self) -> Cores {
        let (papel, faixa, tinta) = match self {
            Cor::Amarelo => ([255, 241, 161], [247, 217, 92], [59, 49, 18]),
            Cor::Rosa => ([255, 201, 222], [247, 157, 192], [74, 23, 48]),
            Cor::Verde => ([205, 242, 182], [162, 220, 130], [30, 58, 20]),
            Cor::Azul => ([191, 230, 251], [140, 203, 239], [15, 49, 71]),
            Cor::Laranja => ([255, 210, 161], [251, 176, 102], [74, 38, 6]),
            Cor::Roxo => ([220, 203, 255], [183, 151, 247], [44, 21, 96]),
        };
        Cores { papel, faixa, tinta }
    }
}

pub fn misturar(de: mascote::Cor, para: mascote::Cor, quanto: f64) -> mascote::Cor {
    [0, 1, 2].map(|c| (de[c] as f64 + (para[c] as f64 - de[c] as f64) * quanto).round() as u8)
}

/// O que há em um ponto do papel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Parte {
    Cor(Cor),
    Alfinete,
    Tirar,
    Faixa,
    Texto,
    Alca,
    Fora,
}

impl Parte {
    /// O recado que aparece com o mouse parado em cima.
    pub fn dica(self, lugar: Lugar) -> &'static str {
        match self {
            Parte::Cor(Cor::Amarelo) => "Amarelo",
            Parte::Cor(Cor::Rosa) => "Rosa",
            Parte::Cor(Cor::Verde) => "Verde",
            Parte::Cor(Cor::Azul) => "Azul",
            Parte::Cor(Cor::Laranja) => "Laranja",
            Parte::Cor(Cor::Roxo) => "Roxo",
            Parte::Alfinete if lugar == Lugar::Tela => "Soltar: deixar na área de trabalho",
            Parte::Alfinete => "Fixar na tela, por cima de tudo",
            Parte::Tirar => "Tirar da tela (a nota continua no Pingo)",
            Parte::Alca => "Arraste para mudar o tamanho",
            Parte::Faixa | Parte::Texto | Parte::Fora => "",
        }
    }
}

/// Onde fica o texto em um papel deste tamanho.
pub fn area_do_texto((l, a): (f64, f64)) -> Area {
    Area { x: 14.0, y: FAIXA + 7.0, l: l - 29.0, a: a - FAIXA - 7.0 - DOBRA - 4.0 }
}

fn bolinha(i: usize) -> Area {
    Area { x: 8.0 + i as f64 * PASSO, y: 0.0, l: PASSO, a: FAIXA }
}

/// O segundo botão a partir da direita é o alfinete; o primeiro, o de tirar.
fn botao(l: f64, da_direita: usize) -> Area {
    Area { x: l - 5.0 - BOTAO * (da_direita + 1) as f64, y: 2.0, l: BOTAO, a: FAIXA - 4.0 }
}

pub fn parte((l, a): (f64, f64), (x, y): (f64, f64)) -> Parte {
    if !(Area { x: 0.0, y: 0.0, l, a }).contem(x, y) {
        return Parte::Fora;
    }
    if y < FAIXA {
        let cor = Cor::TODAS.into_iter().enumerate().find(|(i, _)| bolinha(*i).contem(x, y));
        return match cor {
            Some((_, cor)) => Parte::Cor(cor),
            None if botao(l, 0).contem(x, y) => Parte::Tirar,
            None if botao(l, 1).contem(x, y) => Parte::Alfinete,
            None => Parte::Faixa,
        };
    }
    if x > l - ALCA && y > a - ALCA { Parte::Alca } else { Parte::Texto }
}

/// O que tem recado, e onde: os botões e o canto.
pub fn botoes((l, a): (f64, f64)) -> Vec<(Parte, Area)> {
    let cores = Cor::TODAS.into_iter().enumerate().map(|(i, cor)| (Parte::Cor(cor), bolinha(i)));
    let alca = Area { x: l - ALCA, y: a - ALCA, l: ALCA, a: ALCA };
    cores.chain([(Parte::Tirar, botao(l, 0)), (Parte::Alfinete, botao(l, 1)), (Parte::Alca, alca)]).collect()
}

/// O que muda no desenho de um papel.
pub struct Vista {
    pub tamanho: (f64, f64),
    pub cor: Cor,
    pub lugar: Lugar,
    /// Os botões, com o mouse em cima do papel, e em qual parte ele está.
    pub acoes: Option<Parte>,
    /// O pedaço do texto que está à vista, de 0 a 1, se ele não couber todo.
    pub rolagem: Option<(f64, f64)>,
    /// Ainda sem nada escrito.
    pub vazio: bool,
}

/// As letras de um papel, em uma escala.
pub struct Fontes {
    pub recado: HFONT,
    /// Altura de uma linha do recado, em pixels.
    pub linha: i32,
    icone: HFONT,
}

impl Fontes {
    pub fn novas(escala: f64) -> Fontes {
        let (recado, linha) = recado(LETRA * escala);
        Fontes { recado, linha, icone: mascote::fonte(13.0 * escala, 400, w!("Segoe MDL2 Assets")) }
    }
}

impl Drop for Fontes {
    fn drop(&mut self) {
        for fonte in [self.recado, self.icone] {
            unsafe {
                let _ = DeleteObject(fonte.into());
            }
        }
    }
}

/// A letra de recado, ou a mais parecida que este Windows tiver.
fn recado(altura: f64) -> (HFONT, i32) {
    let mut achada = (HFONT::default(), 0);
    unsafe {
        let dc = CreateCompatibleDC(None);
        for nome in [w!("Segoe Print"), w!("Ink Free"), w!("Segoe UI")] {
            let _ = DeleteObject(achada.0.into());
            let fonte = CreateFontW(
                -altura.round() as i32,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                FONT_QUALITY(ANTIALIASED_QUALITY.0),
                0,
                nome,
            );
            let antes = SelectObject(dc, fonte.into());
            // Sem a fonte pedida, o Windows entrega outra no lugar, sem avisar.
            let mut real = [0u16; 32];
            let letras = GetTextFaceW(dc, Some(&mut real)).max(1) as usize - 1;
            let mut medidas = TEXTMETRICW::default();
            let _ = GetTextMetricsW(dc, &mut medidas);
            SelectObject(dc, antes);
            achada = (fonte, medidas.tmHeight);
            if real[..letras] == *nome.as_wide() {
                break;
            }
        }
        let _ = DeleteDC(dc);
    }
    achada
}

/// Memória de imagem do tamanho deste papel, com a sombra.
pub fn tela((l, a): (f64, f64), escala: f64) -> Result<Tela> {
    let px = |v: f64| ((v + 2.0 * MARGEM) * escala).round() as usize;
    let tela = Tela::nova(px(l), px(a))?;
    unsafe { SetBkMode(tela.dc, TRANSPARENT) };
    Ok(tela)
}

/// Desenha tudo menos o que está escrito.
pub fn desenhar(tela: &mut Tela, escala: f64, vista: &Vista, fontes: &Fontes) {
    folha(tela, escala, vista);
    let cores = vista.cor.cores();
    let (l, a) = vista.tamanho;
    // O `Pincel` mede a partir do canto da janela, e as áreas daqui, do papel.
    let na_janela = |area: Area| Area { x: area.x + MARGEM, y: area.y + MARGEM, ..area };
    let mut p = Pincel { tela, escala };

    if let Some(foco) = vista.acoes {
        for (i, cor) in Cor::TODAS.into_iter().enumerate() {
            let area = na_janela(bolinha(i));
            let raio = if foco == Parte::Cor(cor) { 7.5 } else { 6.0 };
            let (cx, cy) = (area.x + area.l / 2.0, area.y + area.a / 2.0);
            let circulo = |r: f64| Area { x: cx - r, y: cy - r, l: 2.0 * r, a: 2.0 * r };
            let borda =
                if cor == vista.cor { cores.tinta } else { misturar(cor.cores().faixa, cores.tinta, 0.45) };
            let larga = if cor == vista.cor { 1.8 } else { 1.0 };
            p.caixa(circulo(raio + larga), raio + larga, borda, borda, 0.9);
            let claro = misturar(cor.cores().papel, [255; 3], 0.25);
            p.caixa(circulo(raio), raio, claro, cor.cores().faixa, 1.0);
        }
        let fixa = if vista.lugar == Lugar::Tela { "\u{E842}" } else { "\u{E718}" };
        for (i, parte, icone) in [(0, Parte::Tirar, "\u{E711}"), (1, Parte::Alfinete, fixa)] {
            let area = na_janela(botao(l, i));
            if foco == parte {
                p.caixa(area.encolher(1.0, 1.0), 6.0, cores.tinta, cores.tinta, 0.16);
            }
            p.texto(icone, area, fontes.icone, cores.tinta, DT_CENTER);
        }
    }
    let texto = area_do_texto(vista.tamanho);
    if let Some((de, ate)) = vista.rolagem {
        let trilho = Area { x: l - 9.0, y: texto.y, l: 3.0, a: texto.a };
        let altura = ((ate - de) * trilho.a).max(18.0);
        let y = trilho.y + de / (1.0 - (ate - de)).max(1e-6) * (trilho.a - altura);
        p.caixa(na_janela(trilho), 1.5, cores.tinta, cores.tinta, 0.08);
        p.caixa(na_janela(Area { y, a: altura, ..trilho }), 1.5, cores.tinta, cores.tinta, 0.38);
    }
    if vista.vazio {
        let linha = fontes.linha as f64 / escala;
        let dica = Area { x: texto.x + 1.0, a: linha.min(a), ..texto };
        let clara = misturar(cores.papel, cores.tinta, 0.5);
        p.texto("Escreva aqui…", na_janela(dica), fontes.recado, clara, DT_LEFT);
    }
}

/// O papel e a sombra, pixel por pixel.
fn folha(tela: &mut Tela, escala: f64, vista: &Vista) {
    let (l, a) = vista.tamanho;
    let Cores { papel, faixa, tinta } = vista.cor.cores();
    let largura = tela.largura;
    // O verso da dobra pega luz perto do vinco e escurece na ponta.
    let (vinco, ponta) = (misturar(papel, [255; 3], 0.55), misturar(faixa, papel, 0.25));
    let alto = misturar(faixa, tinta, 0.07);
    for (i, pixel) in tela.pixels().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = ((i % largura) as f64 + 0.5) / escala - MARGEM;
        let y = ((i / largura) as f64 + 0.5) / escala - MARGEM;

        // Quanto falta até a borda mais próxima; a terceira é a diagonal do canto dobrado.
        let canto = (l + a - DOBRA - x - y) / std::f64::consts::SQRT_2;
        let dentro = arredondado(x, y, l, a, 2.0).min(canto);
        let cobre = (dentro * escala + 0.5).clamp(0.0, 1.0);

        // Presa pela cola no alto, a folha se afasta da parede embaixo: a sombra cresce.
        let sombra = if cobre < 1.0 {
            let desce = (y / a).clamp(0.0, 1.0);
            let longe = -arredondado(x, y - 1.0 - 3.0 * desce, l, a, 4.0).min(canto + DOBRA * 0.45);
            let alcance = 5.0 + 7.0 * desce;
            let forca = (1.0 - longe.max(0.0) / alcance).clamp(0.0, 1.0);
            (0.16 + 0.2 * desce) * forca * forca
        } else {
            0.0
        };

        let cor = if x >= l - DOBRA && y >= a - DOBRA {
            misturar(vinco, ponta, (canto / DOBRA * std::f64::consts::SQRT_2).clamp(0.0, 1.0).powf(0.7))
        } else if y < FAIXA {
            misturar(alto, faixa, y / FAIXA)
        } else {
            let perto = f64::hypot((l - DOBRA - x).max(0.0), (a - DOBRA - y).max(0.0));
            let da_dobra = 0.2 * (1.0 - perto / 4.0).max(0.0);
            let da_faixa = 0.1 * (1.0 - (y - FAIXA) / 4.0).max(0.0);
            misturar(papel, tinta, da_dobra + da_faixa)
        };
        let [r, g, b] = cor.map(|c| (c as f64 * cobre).round() as u8);
        let opaco = cobre + sombra * (1.0 - cobre);
        *pixel = [b, g, r, (opaco * 255.0).round() as u8];
    }
}

/// Distância até a borda de um retângulo de cantos redondos: positiva dentro dele.
fn arredondado(x: f64, y: f64, l: f64, a: f64, raio: f64) -> f64 {
    let dx = (x - l / 2.0).abs() - l / 2.0 + raio;
    let dy = (y - a / 2.0).abs() - a / 2.0 + raio;
    raio - f64::hypot(dx.max(0.0), dy.max(0.0)) - dx.max(dy).min(0.0)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn claridade(cor: mascote::Cor) -> f64 {
        let [r, g, b] = cor.map(|c| {
            let c = c as f64 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn da_para_ler_em_todas_as_cores() {
        for cor in Cor::TODAS {
            let Cores { papel, faixa, tinta } = cor.cores();
            // Sete vezes é o contraste mais exigente da WCAG; a faixa só tem ícones.
            for (fundo, minimo) in [(papel, 7.0), (faixa, 4.5)] {
                let contraste = (claridade(fundo) + 0.05) / (claridade(tinta) + 0.05);
                assert!(contraste >= minimo, "{cor:?}: {contraste}");
            }
        }
    }

    #[test]
    fn no_menor_papel_as_partes_nao_se_misturam() {
        let menor = (MENOR.0 as f64, MENOR.1 as f64);
        let (ultima, alfinete) = (bolinha(5), botao(menor.0, 1));
        assert!(ultima.x + ultima.l <= alfinete.x);
        assert!(area_do_texto(menor).a >= 2.0 * 27.0);
        assert_eq!(parte(menor, (15.0, 15.0)), Parte::Cor(Cor::Amarelo));
        assert_eq!(parte(menor, (menor.0 - 10.0, 15.0)), Parte::Tirar);
        assert_eq!(parte(menor, (menor.0 - 40.0, 15.0)), Parte::Alfinete);
        assert_eq!(parte(menor, (60.0, 60.0)), Parte::Texto);
        assert_eq!(parte(menor, (menor.0 - 5.0, menor.1 - 5.0)), Parte::Alca);
        assert_eq!(parte(menor, (-3.0, 10.0)), Parte::Fora);
        let grande = (300.0, 200.0);
        assert_eq!(parte(grande, (180.0, 15.0)), Parte::Faixa);
    }
}
