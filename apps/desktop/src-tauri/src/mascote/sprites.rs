//! Abre os sprites, reduz para a escala do monitor e pinta os LEDs.

use std::io::Cursor;
use std::sync::mpsc::{Receiver, Sender, channel};

use image_webp::WebPDecoder;

use super::fichas::{Anim, Lado};
use super::roupas::Roupa;

/// Os arquivos estão no dobro do tamanho exibido em 100%.
const ORIGEM: f64 = 2.0;
/// LED mais fraco que isto é sobra da compressão, não luz.
const LED_MINIMO: u8 = 6;
/// Memória para as animações abertas. A 100% cabem todas as do passeio.
const LIMITE: usize = 48 * 1024 * 1024;
/// Quanto disso pode ficar com as que só aparecem de vez em quando.
const LIMITE_RARAS: usize = 8 * 1024 * 1024;

macro_rules! par {
    ($nome:literal) => {
        (
            include_bytes!(concat!("../../../../../assets/sprites/", $nome, ".webp")).as_slice(),
            include_bytes!(concat!("../../../../../assets/sprites/", $nome, ".led.webp")).as_slice(),
        )
    };
}

fn arquivos(anim: Anim) -> (&'static [u8], &'static [u8]) {
    match anim {
        Anim::Andar(Lado::Esq) => par!("andar-esq"),
        Anim::Andar(Lado::Dir) => par!("andar-dir"),
        Anim::Parado(Lado::Esq) => par!("parado-esq"),
        Anim::Parado(Lado::Dir) => par!("parado-dir"),
        Anim::Sentar(Lado::Esq) => par!("sentar-esq"),
        Anim::Sentar(Lado::Dir) => par!("sentar-dir"),
        Anim::Sentado(Lado::Esq) => par!("sentado-esq"),
        Anim::Sentado(Lado::Dir) => par!("sentado-dir"),
        Anim::Girar => par!("girar"),
        Anim::Susto => par!("susto"),
        Anim::Festa => par!("festa"),
        Anim::Arrastado => par!("arrastado"),
        Anim::Cair => par!("cair"),
        Anim::Tombo => par!("tombo"),
        Anim::Tonto => par!("tonto"),
        Anim::Recuperar => par!("recuperar"),
        Anim::Falar(Lado::Esq) => par!("falar-esq"),
        Anim::Falar(Lado::Dir) => par!("falar-dir"),
        Anim::FalarSentado(Lado::Esq) => par!("falar-sentado-esq"),
        Anim::FalarSentado(Lado::Dir) => par!("falar-sentado-dir"),
        Anim::SocoTopo => par!("soco-topo"),
        Anim::SocoRosto(Lado::Esq) => par!("soco-rosto-esq"),
        Anim::SocoRosto(Lado::Dir) => par!("soco-rosto-dir"),
        Anim::SocoBarriga => par!("soco-barriga"),
        Anim::SocoPe => par!("soco-pe"),
        Anim::Puf => par!("puf"),
        Anim::Magica => par!("magica"),
        Anim::Varrer(Lado::Esq) => par!("varrer-esq"),
        Anim::Varrer(Lado::Dir) => par!("varrer-dir"),
        Anim::Digitar(Lado::Esq) => par!("digitar-esq"),
        Anim::Digitar(Lado::Dir) => par!("digitar-dir"),
        Anim::Hacker(Lado::Esq) => par!("hacker-esq"),
        Anim::Hacker(Lado::Dir) => par!("hacker-dir"),
        Anim::HackerOlha => par!("hacker-olha"),
        Anim::Bug => par!("bug"),
        Anim::CafeMaquina => par!("cafe-maquina"),
        Anim::CafeBeber => par!("cafe-beber"),
        Anim::Ideia => par!("ideia"),
        Anim::Compilou => par!("compilou"),
        Anim::Cochilo => par!("cochilo"),
        Anim::Pato => par!("pato"),
        Anim::Acenar => par!("acenar"),
        Anim::Espreguicar => par!("espreguicar"),
        Anim::Dancar => par!("dancar"),
        Anim::Malabarismo => par!("malabarismo"),
        Anim::Selfie => par!("selfie"),
        Anim::Guitarra => par!("guitarra"),
        Anim::Espirro => par!("espirro"),
        Anim::Chiclete => par!("chiclete"),
        Anim::Bolhas(Lado::Esq) => par!("bolhas-esq"),
        Anim::Bolhas(Lado::Dir) => par!("bolhas-dir"),
        Anim::Bola => par!("bola"),
        Anim::Aviaozinho => par!("aviaozinho"),
        Anim::Pizza => par!("pizza"),
        Anim::Lupa => par!("lupa"),
        Anim::Deploy => par!("deploy"),
        Anim::Incendio => par!("incendio"),
        Anim::Pesca(Lado::Esq) => par!("pesca-esq"),
        Anim::Pesca(Lado::Dir) => par!("pesca-dir"),
        Anim::Chute => par!("chute"),
        Anim::Surfe => par!("surfe"),
    }
}

/// Tamanho de um quadro na tela.
pub fn tamanho(anim: Anim, escala: f64, roupa: Option<Roupa>) -> (usize, usize) {
    Area::de(anim, roupa).na_tela(escala)
}

/// Quanto o desenho sobe acima dos pés, em 100%.
pub fn topo(anim: Anim, roupa: Option<Roupa>) -> f64 {
    anim.ficha().ancora.y - Area::de(anim, roupa).y as f64
}

/// O espaço de um quadro, em 100%. Com roupa ele cresce, e o canto pode ficar antes do zero.
struct Area {
    x: i32,
    y: i32,
    largura: i32,
    altura: i32,
}

impl Area {
    fn de(anim: Anim, roupa: Option<Roupa>) -> Area {
        let f = anim.ficha();
        let (largura, altura) = (f.largura as i32, f.altura as i32);
        let Some(p) = roupa.and_then(|r| r.peca(anim)) else { return Area { x: 0, y: 0, largura, altura } };
        let (x, y) = (p.x.min(0), p.y.min(0));
        let (fim_x, fim_y) = (largura.max(p.x + p.largura), altura.max(p.y + p.altura));
        Area { x, y, largura: fim_x - x, altura: fim_y - y }
    }

    fn na_tela(&self, escala: f64) -> (usize, usize) {
        let px = |v: i32| (v as f64 * escala).round().max(1.0) as usize;
        (px(self.largura), px(self.altura))
    }
}

/// A folha da roupa de uma animação, aberta: a peça e as luzes dela.
struct Vestido {
    /// Onde a peça entra na área, e o tamanho dela, nos pixels dos arquivos.
    canto: (usize, usize),
    celula: (usize, usize),
    colunas: usize,
    peca: Imagem,
    luzes: Imagem,
}

impl Vestido {
    fn abrir(anim: Anim, roupa: Option<Roupa>, area: &Area) -> Option<Vestido> {
        let roupa = roupa?;
        let p = roupa.peca(anim)?;
        let px = |v: i32| v as usize * ORIGEM as usize;
        let [peca, luzes] = roupa.imagens(p).map(Imagem::abrir);
        Some(Vestido {
            canto: (px(p.x - area.x), px(p.y - area.y)),
            celula: (px(p.largura), px(p.altura)),
            colunas: p.colunas,
            peca,
            luzes,
        })
    }

    /// Põe a roupa por cima do quadro `q`. Onde a peça é quase transparente ela só apaga: é o topete
    /// que ficou embaixo do gorro.
    fn vestir(&self, q: usize, destino: &mut Imagem, luzes: bool) {
        let folha = if luzes { &self.luzes } else { &self.peca };
        let origem = (q % self.colunas * self.celula.0, q / self.colunas * self.celula.1);
        for y in 0..self.celula.1 {
            for x in 0..self.celula.0 {
                let de = ((origem.1 + y) * self.peca.largura + origem.0 + x) * 4;
                let alfa = self.peca.rgba[de + 3];
                if alfa == 0 {
                    continue;
                }
                let para = ((self.canto.1 + y) * destino.largura + self.canto.0 + x) * 4;
                let novo = if alfa == 1 { &[0; 4] } else { &folha.rgba[de..de + 4] };
                destino.rgba[para..para + 4].copy_from_slice(novo);
            }
        }
    }
}

struct Led {
    pixel: u32,
    grupos: [u8; 3],
}

struct Quadro {
    /// BGRA já multiplicado pela transparência, compactado em QOI: ocupa bem menos
    /// memória e abre em uma fração de milissegundo.
    base: Vec<u8>,
    /// Só os pixels com luz.
    leds: Vec<Led>,
}

/// Uma animação pronta para a tela.
pub struct Folha {
    pub largura: usize,
    pub altura: usize,
    /// O ponto dos pés, em 100%, a partir do canto do quadro.
    pub ancora: (f64, f64),
    quadros: Vec<Quadro>,
}

impl Folha {
    pub fn abrir(anim: Anim, escala: f64, roupa: Option<Roupa>) -> Folha {
        let f = anim.ficha();
        let (base, led) = arquivos(anim);
        let area = Area::de(anim, roupa);
        let (largura, altura) = area.na_tela(escala);
        let vestido = Vestido::abrir(anim, roupa, &area);
        let celula = ((f.largura * ORIGEM) as usize, (f.altura * ORIGEM) as usize);
        let mut quadros = Vec::with_capacity(f.quadros);
        let mut pixels = Vec::with_capacity(largura * altura * 4);
        let mut compacto = vec![0; qoi::encode_max_len(largura as u32, altura as u32, 4)];
        let mut reduzir = |folha: &Imagem, q: usize, luzes: bool, usar: &mut dyn FnMut(&mut [[u8; 4]])| {
            let canto = (q % f.colunas * celula.0, q / f.colunas * celula.1);
            pixels.clear();
            if let Some(vestido) = &vestido {
                let px = |v: i32| v as usize * ORIGEM as usize;
                let mut quadro = Imagem::vazia(px(area.largura), px(area.altura));
                quadro.colar(folha, canto, celula, (px(-area.x), px(-area.y)));
                vestido.vestir(q, &mut quadro, luzes);
                quadro.reduzir((0, 0), (px(area.largura), px(area.altura)), (largura, altura), &mut pixels);
            } else {
                folha.reduzir(canto, celula, (largura, altura), &mut pixels);
            }
            usar(pixels.as_chunks_mut().0);
        };
        // Uma folha de cada vez: aberta ela é grande, e só vive até ser reduzida.
        let folha = Imagem::abrir(base);
        for q in 0..f.quadros {
            reduzir(&folha, q, false, &mut |pixels| {
                pixels.iter_mut().for_each(|p| p.swap(0, 2));
                let bytes =
                    qoi::encode_to_buf(&mut compacto, pixels.as_flattened(), largura as u32, altura as u32)
                        .expect("quadro com o tamanho da ficha");
                // Copia só o que foi usado: o espaço do pior caso é várias vezes maior.
                quadros.push(Quadro { base: compacto[..bytes].to_vec(), leds: Vec::new() });
            });
        }
        drop(folha);
        let folha = Imagem::abrir(led);
        for (q, quadro) in quadros.iter_mut().enumerate() {
            reduzir(&folha, q, true, &mut |pixels| {
                quadro.leds = pixels
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p[..3].iter().any(|&v| v >= LED_MINIMO))
                    .map(|(i, p)| Led { pixel: i as u32, grupos: [p[0], p[1], p[2]] })
                    .collect();
                quadro.leds.shrink_to_fit();
            });
        }
        let ancora = (f.ancora.x - area.x as f64, f.ancora.y - area.y as f64);
        Folha { largura, altura, ancora, quadros }
    }

    /// Monta um quadro com os LEDs acesos: linhas seguidas, em BGRA.
    pub fn compor(&self, quadro: usize, cores: [[u8; 3]; 3], saida: &mut Vec<u8>) {
        let quadro = &self.quadros[quadro];
        saida.resize(self.largura * self.altura * 4, 0);
        qoi::decode_to_buf(&mut *saida, &quadro.base).expect("quadro compactado por nós mesmos");
        for led in &quadro.leds {
            let p = &mut saida[led.pixel as usize * 4..][..4];
            // `cores` está em RGB e a saída em BGR.
            for (canal, rgb) in [(0, 2), (1, 1), (2, 0)] {
                let luz: u32 = (0..3).map(|g| led.grupos[g] as u32 * cores[g][rgb] as u32 / 255).sum();
                p[canal] = (p[canal] as u32 + luz).min(p[3] as u32) as u8;
            }
        }
    }

    fn bytes(&self) -> usize {
        self.quadros.iter().map(|q| q.base.capacity() + q.leds.capacity() * size_of::<Led>()).sum()
    }
}

/// Uma folha inteira aberta, em RGBA.
pub struct Imagem {
    pub largura: usize,
    pub rgba: Vec<u8>,
}

impl Imagem {
    fn abrir(arquivo: &[u8]) -> Imagem {
        // Os arquivos vão dentro do programa; se um deles falhar, o programa foi montado errado.
        let mut leitor = WebPDecoder::new(Cursor::new(arquivo)).expect("sprite inválido");
        let mut dados = vec![0; leitor.output_buffer_size().expect("sprite grande demais")];
        leitor.read_image(&mut dados).expect("sprite corrompido");
        let rgba = if leitor.has_alpha() {
            dados
        } else {
            dados.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect()
        };
        Imagem { largura: leitor.dimensions().0 as usize, rgba }
    }

    fn vazia(largura: usize, altura: usize) -> Imagem {
        Imagem { largura, rgba: vec![0; largura * altura * 4] }
    }

    /// Copia para `onde` o pedaço de `folha` que começa em `canto`.
    fn colar(&mut self, folha: &Imagem, canto: (usize, usize), celula: (usize, usize), onde: (usize, usize)) {
        for y in 0..celula.1 {
            let de = ((canto.1 + y) * folha.largura + canto.0) * 4;
            let para = ((onde.1 + y) * self.largura + onde.0) * 4;
            self.rgba[para..para + celula.0 * 4].copy_from_slice(&folha.rgba[de..de + celula.0 * 4]);
        }
    }

    /// Reduz um quadro pela média da área que cada pixel final cobre.
    pub fn reduzir(
        &self,
        canto: (usize, usize),
        de: (usize, usize),
        para: (usize, usize),
        saida: &mut Vec<u8>,
    ) {
        let colunas = faixas(de.0, para.0);
        let linhas = faixas(de.1, para.1);
        for linha in &linhas {
            for coluna in &colunas {
                let mut soma = [0f32; 4];
                for &(y, py) in linha {
                    for &(x, px) in coluna {
                        let i = ((canto.1 + y) * self.largura + canto.0 + x) * 4;
                        let p = &self.rgba[i..i + 4];
                        let alfa = p[3] as f32 * px * py;
                        for c in 0..3 {
                            soma[c] += p[c] as f32 * alfa / 255.0;
                        }
                        soma[3] += alfa;
                    }
                }
                saida.extend(soma.map(|v| v.round() as u8));
            }
        }
    }
}

/// Para cada pixel final, quais pixels de origem entram e com que peso.
fn faixas(de: usize, para: usize) -> Vec<Vec<(usize, f32)>> {
    let razao = de as f64 / para as f64;
    (0..para)
        .map(|i| {
            let (a, b) = (i as f64 * razao, (i + 1) as f64 * razao);
            (a as usize..de.min(b.ceil() as usize))
                .map(|j| (j, ((b.min(j as f64 + 1.0) - a.max(j as f64)) / razao) as f32))
                .filter(|(_, peso)| *peso > 0.0)
                .collect()
        })
        .collect()
}

/// Guarda as animações abertas, com um limite de memória.
///
/// Abrir uma animação leva até alguns décimos de segundo em um PC fraco. Isso acontece
/// em outra linha de execução, para o Pingo não travar enquanto espera.
pub struct Acervo {
    escala: f64,
    roupa: Option<Roupa>,
    /// Da usada há mais tempo para a mais recente.
    prontas: Vec<(Anim, Folha)>,
    /// Já pedidas e ainda não recebidas.
    pedidas: Vec<Anim>,
    pedir: Sender<Anim>,
    receber: Receiver<(Anim, Folha)>,
}

impl Acervo {
    /// `primeira` é a que está na tela: abre antes, para a troca de tamanho aparecer logo.
    pub fn novo(escala: f64, roupa: Option<Roupa>, primeira: Anim) -> Acervo {
        let (pedir, pedidos) = channel::<Anim>();
        let (entregar, receber) = channel();
        // Termina sozinha quando o acervo deixa de existir e os canais fecham.
        std::thread::spawn(move || {
            for anim in pedidos {
                if entregar.send((anim, Folha::abrir(anim, escala, roupa))).is_err() {
                    break;
                }
            }
        });
        let mut acervo = Acervo { escala, roupa, prontas: Vec::new(), pedidas: Vec::new(), pedir, receber };
        acervo.pedir(primeira);
        for anim in Anim::COMUNS {
            acervo.pedir(anim);
        }
        acervo
    }

    pub fn escala(&self) -> f64 {
        self.escala
    }

    pub fn roupa(&self) -> Option<Roupa> {
        self.roupa
    }

    /// A animação, se já estiver aberta. Se não estiver, fica pedida.
    pub fn folha(&mut self, anim: Anim) -> Option<&Folha> {
        while let Ok(nova) = self.receber.try_recv() {
            self.guardar(nova);
        }
        let Some(i) = self.prontas.iter().position(|(a, _)| *a == anim) else {
            self.pedir(anim);
            return None;
        };
        let usada = self.prontas.remove(i);
        self.prontas.push(usada);
        self.prontas.last().map(|(_, folha)| folha)
    }

    /// Já vai abrindo estas, que podem ser usadas daqui a pouco.
    pub fn preparar(&mut self, anims: &[Anim]) {
        for anim in anims {
            if !self.prontas.iter().any(|(a, _)| a == anim) {
                self.pedir(*anim);
            }
        }
    }

    fn pedir(&mut self, anim: Anim) {
        if !self.pedidas.contains(&anim) && self.pedir.send(anim).is_ok() {
            self.pedidas.push(anim);
        }
    }

    fn guardar(&mut self, nova: (Anim, Folha)) {
        self.pedidas.retain(|a| *a != nova.0);
        self.prontas.push(nova);
        // A última é a que vai para a tela agora, e fica de qualquer jeito.
        while self.bytes(rara) > self.limite_raras() {
            let antigas = &self.prontas[..self.prontas.len() - 1];
            let Some(i) = antigas.iter().position(|(a, _)| rara(*a)) else { break };
            self.prontas.remove(i);
        }
        while self.bytes(|_| true) > LIMITE && self.prontas.len() > 1 {
            self.prontas.remove(0);
        }
    }

    /// Os quadros crescem com o tamanho dele, e os socos precisam caber todos juntos.
    fn limite_raras(&self) -> usize {
        ((LIMITE_RARAS as f64 * self.escala.powi(2).max(1.0)) as usize).min(LIMITE / 2)
    }

    fn bytes(&self, conta: impl Fn(Anim) -> bool) -> usize {
        self.prontas.iter().filter(|(a, _)| conta(*a)).map(|(_, f)| f.bytes()).sum()
    }
}

fn rara(anim: Anim) -> bool {
    !Anim::COMUNS.contains(&anim)
}

/// Cores dos LEDs no modo hacker: só verde, pulsando.
pub fn cores_de_hacker(segundos: f64) -> [[u8; 3]; 3] {
    [0.0, 1.0, 2.0].map(|grupo| hsl(0.36, 1.0, 0.45 + 0.17 * (segundos * 5.0 - grupo * 1.6).sin()))
}

/// Cores dos três grupos de LEDs em um instante, girando pelo arco-íris.
pub fn cores_rgb(segundos: f64) -> [[u8; 3]; 3] {
    [0.0, 1.0, 2.0].map(|grupo| hsl((segundos * 0.15 + grupo / 3.0).fract(), 0.95, 0.6))
}

fn hsl(matiz: f64, saturacao: f64, luz: f64) -> [u8; 3] {
    let croma = (1.0 - (2.0 * luz - 1.0).abs()) * saturacao;
    [0.0, 8.0, 4.0].map(|n| {
        let k = (n + matiz * 12.0) % 12.0;
        let v = luz - croma / 2.0 * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (v * 255.0).round() as u8
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn todas_as_folhas_batem_com_a_ficha() {
        for anim in Anim::todas() {
            let f = anim.ficha();
            let (base, led) = arquivos(anim);
            for arquivo in [base, led] {
                let (l, a) = WebPDecoder::new(Cursor::new(arquivo)).unwrap().dimensions();
                assert_eq!(l as f64, f.largura * ORIGEM * f.colunas as f64, "{anim:?}");
                assert_eq!(a as f64, f.altura * ORIGEM * f.quadros.div_ceil(f.colunas) as f64, "{anim:?}");
            }
        }
    }

    #[test]
    fn reducao_preserva_cor_e_soma_dos_pesos() {
        let img = Imagem { largura: 10, rgba: [200, 100, 50, 255].repeat(100) };
        for lado in [5, 7, 10] {
            let mut saida = Vec::new();
            img.reduzir((0, 0), (10, 10), (lado, lado), &mut saida);
            assert_eq!(saida, [200, 100, 50, 255].repeat(lado * lado));
        }
    }

    #[test]
    fn pixel_transparente_nao_suja_a_borda() {
        // Metade branca opaca, metade verde invisível: o resultado é branco a 50%.
        let img = Imagem { largura: 2, rgba: vec![255, 255, 255, 255, 0, 255, 0, 0] };
        let mut saida = Vec::new();
        img.reduzir((0, 0), (2, 1), (1, 1), &mut saida);
        assert_eq!(saida, [128, 128, 128, 128]);
    }

    #[test]
    fn a_roupa_muda_a_cabeca_e_nao_tira_os_pes_do_lugar() {
        let anim = Anim::Parado(Lado::Dir);
        let pinta = |roupa| {
            let folha = Folha::abrir(anim, 1.0, roupa);
            let mut saida = Vec::new();
            folha.compor(0, [[255; 3]; 3], &mut saida);
            (folha, saida)
        };
        let (sem, nu) = pinta(None);
        for roupa in Roupa::TODAS {
            let (com, vestido) = pinta(Some(roupa));
            assert_eq!((com.largura, com.altura), tamanho(anim, 1.0, Some(roupa)));
            assert!(com.altura > sem.altura, "{roupa:?} passa do topo da cabeça");
            assert!(vestido.as_chunks::<4>().0.iter().all(|p| p[..3].iter().all(|v| *v <= p[3])));
            // Os pés são os mesmos pixels, a partir da âncora.
            let dx = (com.ancora.0 - sem.ancora.0) as usize;
            let dy = (com.ancora.1 - sem.ancora.1) as usize;
            let pe = sem.ancora.1 as usize - 4;
            let linha = |img: &[u8], largura: usize, x: usize, y: usize| {
                img[(y * largura + x) * 4..][..sem.largura * 4].to_vec()
            };
            assert_eq!(
                linha(&nu, sem.largura, 0, pe),
                linha(&vestido, com.largura, dx, pe + dy),
                "{roupa:?}"
            );
            assert!(linha(&nu, sem.largura, 0, pe).iter().any(|v| *v > 0));
        }
    }

    #[test]
    fn todas_as_roupas_abrem_em_todas_as_animacoes() {
        std::thread::scope(|s| {
            for roupa in Roupa::TODAS {
                s.spawn(move || {
                    let vestidas: Vec<_> = Anim::todas().filter(|a| roupa.peca(*a).is_some()).collect();
                    assert!(vestidas.len() >= 45, "{roupa:?} só tem {}", vestidas.len());
                    for anim in vestidas {
                        let (p, f) = (roupa.peca(anim).unwrap(), anim.ficha());
                        for imagem in roupa.imagens(p) {
                            let (l, a) = WebPDecoder::new(Cursor::new(imagem)).unwrap().dimensions();
                            let linhas = f.quadros.div_ceil(p.colunas);
                            let cabe = (p.largura as usize * 2 * p.colunas, p.altura as usize * 2 * linhas);
                            assert_eq!((l as usize, a as usize), cabe, "{roupa:?} {anim:?}");
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn compor_nunca_passa_da_transparencia_e_acende_os_leds() {
        let folha = Folha::abrir(Anim::Susto, 1.25, None);
        let pinta = |cores| {
            let mut saida = Vec::new();
            folha.compor(3, cores, &mut saida);
            saida
        };
        let (apagado, aceso) = (pinta([[0; 3]; 3]), pinta([[255; 3]; 3]));
        assert_ne!(apagado, aceso);
        assert!(aceso.as_chunks::<4>().0.iter().all(|p| p[..3].iter().all(|v| *v <= p[3])));
        assert!(apagado.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
        assert_eq!(apagado[3], 0, "o canto do quadro deve ser transparente");
    }

    fn esperar(acervo: &mut Acervo, anim: Anim) {
        for _ in 0..3000 {
            if acervo.folha(anim).is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("{anim:?} não abriu");
    }

    #[test]
    fn a_100_por_cento_cabem_todas_as_do_passeio_e_as_raras_vao_embora() {
        let mut acervo = Acervo::novo(1.0, None, Anim::COMUNS[0]);
        for anim in Anim::todas() {
            esperar(&mut acervo, anim);
        }
        println!("abertas: {:.1} MB", acervo.bytes(|_| true) as f64 / 1048576.0);
        println!("raras: {:.1} MB", acervo.bytes(rara) as f64 / 1048576.0);
        assert!(acervo.bytes(rara) <= LIMITE_RARAS);
        assert!(Anim::COMUNS.iter().all(|c| acervo.prontas.iter().any(|(a, _)| a == c)));
    }

    #[test]
    fn os_socos_cabem_juntos_na_memoria() {
        // A roupa junina é a maior das três.
        for (escala, roupa) in
            [(0.5, None), (1.0, Some(Roupa::Junina)), (1.4, None), (1.8, Some(Roupa::Junina))]
        {
            let mut acervo = Acervo::novo(escala, roupa, Anim::COMUNS[0]);
            acervo.preparar(&Anim::SOCOS);
            for anim in Anim::SOCOS {
                esperar(&mut acervo, anim);
            }
            println!("socos em {escala}: {:.1} MB", acervo.bytes(rara) as f64 / 1048576.0);
            assert!(Anim::SOCOS.iter().all(|s| acervo.prontas.iter().any(|(a, _)| a == s)), "{escala}");
        }
    }

    #[test]
    fn acima_do_limite_sai_a_mais_antiga_e_volta_quando_pedida() {
        let mut acervo = Acervo::novo(2.0, None, Anim::COMUNS[0]);
        for anim in Anim::todas() {
            esperar(&mut acervo, anim);
            assert!(acervo.bytes(|_| true) <= LIMITE);
        }
        assert!(acervo.prontas.len() < Anim::todas().count());
        esperar(&mut acervo, Anim::COMUNS[0]);
    }

    #[test]
    fn cores_conhecidas() {
        assert_eq!(hsl(0.0, 1.0, 0.5), [255, 0, 0]);
        assert_eq!(hsl(1.0 / 3.0, 1.0, 0.5), [0, 255, 0]);
        assert_eq!(hsl(2.0 / 3.0, 1.0, 0.5), [0, 0, 255]);
    }
}
