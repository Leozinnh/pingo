use windows::Win32::Foundation::RECT;

use super::*;
use crate::dev::surto::Detalhe;
use papel::{Papel, Ret};

fn monitor(l: i32, a: i32, escala: f64) -> Monitor {
    Monitor { tudo: RECT { left: 0, top: 0, right: l, bottom: a }, escala, principal: true }
}

fn livre() -> Agora {
    Agora {
        ligada: true,
        a_vista: true,
        bloqueada: false,
        tela_cheia: false,
        ocupado: false,
        assistindo: false,
        descansando: false,
    }
}

#[test]
fn so_apronta_quando_nada_impede() {
    assert!(livre().pode());
    for agora in [
        Agora { ligada: false, ..livre() },
        Agora { a_vista: false, ..livre() },
        Agora { bloqueada: true, ..livre() },
        Agora { tela_cheia: true, ..livre() },
        Agora { ocupado: true, ..livre() },
        Agora { assistindo: true, ..livre() },
        Agora { descansando: true, ..livre() },
    ] {
        assert!(!agora.pode(), "{agora:?}");
    }
}

#[test]
fn todas_as_cenas_passam_antes_de_repetir() {
    for semente in 0..40 {
        let (mut saco, mut sorte) = (Saco::novo(), Sorte(semente));
        let saidas: Vec<_> = (0..CENAS.len() * 4).map(|_| saco.tirar(&mut sorte)).collect();
        for volta in saidas.chunks(CENAS.len()) {
            let mut volta = volta.to_vec();
            volta.sort();
            assert_eq!(volta, (0..CENAS.len()).collect::<Vec<_>>());
        }
        assert!(saidas.windows(2).all(|par| par[0] != par[1]));
    }
}

#[test]
fn muitos_monitores_ficam_so_com_o_principal() {
    let cheio = monitor(1920, 1080, 1.0);
    assert_eq!(escolher(vec![cheio; 3]).len(), 3);
    assert_eq!(escolher(vec![monitor(3840, 2160, 1.5), cheio]).len(), 1);
}

#[test]
fn o_pincel_nao_sai_do_papel() {
    let (mut pixels, mut sujos) = (vec![[0; 4]; 40 * 30], Vec::new());
    let mut p = Papel { pixels: &mut pixels, l: 40, a: 30, sujos: &mut sujos };
    p.disco(-5.0, -5.0, 20.0, [255, 0, 0], 1.0);
    p.risco((-100.0, 15.0), (300.0, 15.0), 4.0, [0, 255, 0], 1.0);
    p.placa((40.0, 30.0), (30.0, 9.0), 0.7, 2.0, [0, 0, 255], 0.5);
    p.estrela(20.0, 29.0, 25.0, 0.3, [9, 9, 9], 1.0);
    p.carimbo(&[255; 50 * 50 * 4], 50, -20, 10, 0.5);
    p.encher(-9.0, -9.0, 900.0, 3.0, [1, 2, 3], 1.0);
    p.disco(500.0, 500.0, 10.0, [1, 1, 1], 1.0);
    assert!(sujos.iter().all(|r| r.dentro_de(40, 30) == Some(*r)));
    // A cor nunca passa da transparência, ou a janela mostraria cores erradas.
    assert!(pixels.iter().all(|p| p[..3].iter().all(|c| *c <= p[3])), "{pixels:?}");
}

/// Toca uma cena inteira sem janela, olhando cada quadro.
fn tocar(cena: &mut dyn Cena, palco: &mut Palco, mut olhar: impl FnMut(f64, &mut Palco)) {
    let mut elenco = Elenco::default();
    let mut t = 0.0;
    while !cena.acabou() {
        palco.desenhar(cena, 1.0 / 30.0, &mut elenco);
        t += 1.0 / 30.0;
        olhar(t, palco);
        assert!(t < 120.0, "a cena não acaba");
    }
}

#[test]
fn a_faxina_nao_esquece_nenhum_pixel() {
    let m = monitor(800, 450, 0.5);
    let mut palco = Palco::sem_janela(&m).unwrap();
    let mut cena = CENAS[0].1(lugar(&m), Sorte(5));
    tocar(cena.as_mut(), &mut palco, |_, _| {});
    assert!(palco.pixels().iter().all(|p| p[3] == 255));
}

#[test]
fn no_fim_a_tv_e_o_aquario_devolvem_a_tela() {
    let m = monitor(800, 450, 0.5);
    for nome in ["tv", "aquario"] {
        let mut palco = Palco::sem_janela(&m).unwrap();
        let qual = CENAS.iter().position(|(n, _)| *n == nome).unwrap();
        let mut cena = CENAS[qual].1(lugar(&m), Sorte(5));
        tocar(cena.as_mut(), &mut palco, |_, _| {});
        let limpos = palco.pixels()[..800 * 200].iter().filter(|p| p[3] == 0).count();
        assert!(limpos > 800 * 195, "{nome}: {limpos}");
    }
}

/// As cenas que mostram um texto escolhido na hora.
fn com_dizeres(m: &Monitor, sorte: u64) -> Vec<(&'static str, Box<dyn Cena>)> {
    let dizeres = crate::dev::sexta::dizeres(Some("npm run deploy"), (5, 17, 45));
    let chao = lugar(m).a - 48.0 * lugar(m).e;
    let mut lista: Vec<(&'static str, Box<dyn Cena>)> = vec![
        ("panico", Box::new(panico::Panico::novo(lugar(m), Sorte(sorte), &dizeres))),
        (
            "visita",
            Box::new(visita::Visita::nova(lugar(m), chao, "Ana", "Bora almoçar? O deploy pode esperar!")),
        ),
    ];
    for surto in crate::dev::surto::TODOS {
        let detalhe = Detalhe { nome: "npm run build".into(), projeto: "loja".into(), quanto: 187 };
        let dizeres = surto.dizeres(&detalhe, (5, 3, 12));
        let nome = format!("surto-{surto:?}").to_lowercase().leak();
        lista.push((nome, Box::new(panico::Panico::novo(lugar(m), Sorte(sorte), &dizeres))));
    }
    lista
}

/// Epilepsia fotossensível: nenhuma parte grande da tela pode clarear e escurecer mais de 3
/// vezes em um segundo.
#[test]
fn nada_pisca() {
    let m = monitor(640, 360, 0.4);
    let mut lista: Vec<(&str, Box<dyn Cena>)> =
        CENAS.iter().map(|(nome, criar)| (*nome, criar(lugar(&m), Sorte(11)))).collect();
    lista.push(("festa", Box::new(festa::Festa::nova(lugar(&m), Sorte(11), 12.0))));
    conferir_piscadas(&m, lista);
}

/// Separado do outro para os dois rodarem ao mesmo tempo.
#[test]
fn nenhum_surto_pisca() {
    let m = monitor(640, 360, 0.4);
    conferir_piscadas(&m, com_dizeres(&m, 11));
}

fn conferir_piscadas(m: &Monitor, lista: Vec<(&str, Box<dyn Cena>)>) {
    const LADO: usize = 8;
    for (nome, mut cena) in lista {
        let mut palco = Palco::sem_janela(m).unwrap();
        // Para cada pedaço da tela: o último extremo de luz, o sentido e quando inverteu.
        let mut pedacos = vec![(0.5f64, 0i32, Vec::<f64>::new()); LADO * LADO];
        tocar(cena.as_mut(), &mut palco, |t, palco| {
            let mut somas = [0u64; LADO * LADO];
            for (i, p) in palco.pixels().iter().enumerate() {
                let (x, y) = (i % 640, i / 640);
                // Sobre um fundo cinza.
                let fundo = 128 * (255 - p[3] as u64) / 255;
                somas[y * LADO / 360 * LADO + x * LADO / 640] += fundo + p[1] as u64;
            }
            for (soma, (extremo, sentido, viradas)) in somas.iter().zip(&mut pedacos) {
                let luz = *soma as f64 / (640.0 * 360.0 / (LADO * LADO) as f64) / 255.0;
                let mudou = luz - *extremo;
                if mudou.signum() as i32 == *sentido {
                    *extremo = luz;
                } else if mudou.abs() > 0.1 {
                    (*extremo, *sentido) = (luz, mudou.signum() as i32);
                    viradas.push(t);
                }
            }
        });
        // Uma piscada é ir e voltar: duas viradas.
        for (_, _, viradas) in &pedacos {
            assert!(viradas.windows(7).all(|v| v[6] - v[0] > 1.0), "{nome}: {viradas:?}");
        }
    }
}

/// Uma área de trabalho de mentira, para ver o desenho por cima sem fotografar a tela de ninguém.
fn mesa(p: &mut Papel) {
    let (l, a) = (p.l as f64, p.a as f64);
    p.encher(0.0, 0.0, l, a, [58, 110, 165], 1.0);
    for (x, y, w, h, cor) in [
        (0.06, 0.1, 0.5, 0.62, [250, 250, 250]),
        (0.45, 0.3, 0.48, 0.58, [30, 32, 40]),
        (0.0, 0.96, 1.0, 0.04, [32, 32, 36]),
    ] {
        p.encher(x * l, y * a, (x + w) * l, (y + h) * a, cor, 1.0);
        for i in 0..(h * 24.0) as usize {
            let v = y * a + 20.0 + i as f64 * a / 26.0;
            let ate = 0.5 + 0.45 * papel::espalhar(i as u64, w.to_bits());
            let cinza = if cor[0] > 100 { [120, 124, 132] } else { [130, 220, 150] };
            p.encher(x * l + 16.0, v, (x + w * ate) * l - 16.0, v + 8.0, cinza, 1.0);
        }
    }
}

/// `PINGO_FOTOS=pasta cargo test fotos_da_ausencia -- --ignored`
#[test]
#[ignore = "grava imagens"]
fn fotos_da_ausencia() {
    let pasta = std::path::PathBuf::from(std::env::var("PINGO_FOTOS").expect("diga a pasta em PINGO_FOTOS"));
    let m = monitor(1920, 1080, 1.0);
    let mut lista: Vec<(&str, Box<dyn Cena>)> =
        CENAS.iter().map(|(nome, criar)| (*nome, criar(lugar(&m), Sorte(3)))).collect();
    lista.push(("festa", Box::new(festa::Festa::nova(lugar(&m), Sorte(3), 9.0))));
    lista.extend(com_dizeres(&m, 3));
    if let Ok(so) = std::env::var("PINGO_CENA") {
        lista.retain(|(nome, _)| so.split(',').any(|s| s == *nome));
    }
    for (nome, mut cena) in lista {
        let mut palco = Palco::sem_janela(&m).unwrap();
        let mut proxima = 1.0;
        let comeco = Instant::now();
        let mut quadros = 0;
        tocar(cena.as_mut(), &mut palco, |t, palco| {
            quadros += 1;
            if t < proxima {
                return;
            }
            proxima += if ["tv", "festa", "panico", "visita"].contains(&nome) || nome.starts_with("surto") {
                2.0
            } else {
                4.0
            };
            let mut foto = mascote::Tela::nova(1920, 1080).unwrap();
            let mut sujos: Vec<Ret> = Vec::new();
            let pixels = foto.pixels().as_chunks_mut::<4>().0;
            let mut papel = Papel { pixels, l: 1920, a: 1080, sujos: &mut sujos };
            mesa(&mut papel);
            papel.carimbo(palco.pixels().as_flattened(), 1920, 0, 0, 1.0);
            foto.salvar(&pasta.join(format!("ausencia-{nome}-{:03}.bmp", t as u32)));
        });
        println!(
            "{nome}: {quadros} quadros, {:.1} ms cada",
            comeco.elapsed().as_secs_f64() * 1e3 / quadros as f64
        );
    }
}
