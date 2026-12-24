//! "Ei Pingo, abracadabra": um espetáculo com abertura, três truques e final.
//!
//! Os truques mudam a cada vez, e no fim tudo volta para o lugar.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON};
use windows::Win32::UI::Shell::{IShellDispatch, Shell};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

use super::calado;
use crate::ausencia;
use crate::mascote::{self, Anim, Controle};
use crate::voz;

/// O que ele diz depois de um truque.
pub type Fala = [&'static str; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Truque {
    /// Guarda todas as janelas e as traz de volta.
    Janelas,
    /// O Pingo fica gigante, ou bem pequeno.
    Tamanho,
    /// O ponteiro do mouse rodopia como uma varinha.
    Varinha,
    /// O Pingo some e cai do alto, em outro lugar.
    Sumico,
    /// Aparece e some pela tela, em nuvens de fumaça.
    Fumaca,
}

const TODOS: [Truque; 5] =
    [Truque::Janelas, Truque::Tamanho, Truque::Varinha, Truque::Sumico, Truque::Fumaca];
/// Truques em cada espetáculo, entre a abertura e o final.
const POR_ESPETACULO: usize = 3;
/// Segundos de confete no final.
const CONFETE: f64 = 7.0;

/// Os que ainda não saíram nesta rodada.
static SACO: Mutex<Vec<Truque>> = Mutex::new(Vec::new());

/// Faz o espetáculo inteiro e só volta com tudo no lugar.
pub fn apresentar(pingo: Controle) -> Fala {
    anunciar(pingo, "Abracadabra!", ["Sim salabim, peixe frito", "e gelatina!"]);
    voz::falar(voz::Fala::Abracadabra);
    pingo.atuar(Anim::Magica, 0.0);
    esperar(2600);
    let mut feitos = Vec::new();
    for ato in 0..POR_ESPETACULO {
        let sala = Sala::ver();
        let mut saco = SACO.lock().unwrap_or_else(PoisonError::into_inner);
        let truque = tirar(&mut saco, |t| sala.serve(t) && !feitos.contains(&t), sorte());
        drop(saco);
        let Some(truque) = truque else { break };
        feitos.push(truque);
        let (titulo, linhas) = anuncio(truque);
        anunciar(pingo, titulo, linhas);
        esperar(1900);
        let fala = fazer(truque, pingo);
        anunciar(pingo, ["E essa, hein?", "Que tal?", "Aplausos!"][ato % 3], fala);
        esperar(2600);
    }
    if feitos.is_empty() {
        return ["Hoje a mágica é invisível.", "Você não viu? Então funcionou."];
    }
    anunciar(pingo, "O grande final!", ["Não pisque. Pode piscar.", "Agora não!"]);
    pingo.atuar(Anim::Magica, 0.0);
    esperar(1700);
    ausencia::festa(CONFETE);
    pingo.dizer(None);
    pingo.comemorar();
    esperar(2200);
    ["Obrigado, obrigado! O mago", "aceita gorjeta em peixe."]
}

fn anunciar(pingo: Controle, titulo: &'static str, linhas: Fala) {
    pingo.dizer(Some(calado(titulo, linhas, 20)));
}

fn anuncio(truque: Truque) -> (&'static str, Fala) {
    match truque {
        Truque::Janelas => ("Olhe para as janelas", ["Vou fazer sumir todo o seu", "trabalho. De mentira!"]),
        Truque::Tamanho => ("O pinguim elástico", ["Este truque é do tamanho", "do meu talento."]),
        Truque::Varinha => {
            ("Preciso de uma varinha", ["Empresta o mouse? Já peguei.", "Solte um pouquinho."])
        }
        Truque::Sumico => ("O grande sumiço", ["Agora você me vê.", "Agora…"]),
        Truque::Fumaca => ("Teletransporte!", ["Tente me acompanhar.", "Valendo!"]),
    }
}

/// O que dá para fazer com a tela como está.
struct Sala {
    a_vista: bool,
    livre: bool,
    janelas: bool,
}

impl Sala {
    fn ver() -> Sala {
        Sala {
            a_vista: mascote::a_vista(),
            livre: mascote::telas_cheias().is_empty(),
            janelas: !mascote::janelas_abertas().is_empty(),
        }
    }

    fn serve(&self, truque: Truque) -> bool {
        match truque {
            Truque::Janelas => self.janelas && self.livre,
            Truque::Varinha => self.livre,
            Truque::Tamanho | Truque::Sumico | Truque::Fumaca => self.a_vista,
        }
    }
}

fn fazer(truque: Truque, pingo: Controle) -> Fala {
    match truque {
        Truque::Janelas => {
            pingo.atuar(Anim::Magica, 0.0);
            esperar(1200);
            guardar_janelas()
        }
        Truque::Tamanho => {
            pingo.crescer(true);
            esperar(3600);
            pingo.crescer(false);
            ["Era só truque de espelho.", "E muito peixe."]
        }
        Truque::Varinha => rodopiar(),
        Truque::Sumico => {
            pingo.dizer(None);
            pingo.sumir(true);
            esperar(1800);
            pingo.sumir(false);
            // Até ele cair e se levantar.
            esperar(3500);
            ["Sumir é fácil. Pousar é que", "são elas."]
        }
        Truque::Fumaca => {
            pingo.dizer(None);
            // Em frações da tela. No alto, ele cai de onde apareceu.
            let paradas = [(0.12, 1.0, 1900), (0.80, 0.55, 2500), (0.35, 0.60, 2500), (0.62, 1.0, 1900)];
            for (x, y, ms) in paradas {
                pingo.fumaca(Some((x, y)));
                esperar(ms);
            }
            ["Estive em quatro lugares.", "E cheguei atrasado em todos."]
        }
    }
}

fn esperar(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn sorte() -> usize {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() / 100) as usize
}

/// Um truque que sirva agora, sem repetir até todos terem saído.
fn tirar(saco: &mut Vec<Truque>, serve: impl Fn(Truque) -> bool, sorte: usize) -> Option<Truque> {
    // Com o PINGO_TRUQUE dá para ver um truque escolhido.
    #[cfg(debug_assertions)]
    if let Some(qual) = std::env::var("PINGO_TRUQUE").ok().and_then(|v| v.parse::<usize>().ok()) {
        return TODOS.get(qual).copied();
    }
    if !saco.iter().any(|t| serve(*t)) {
        *saco = TODOS.into();
    }
    let servem: Vec<usize> = (0..saco.len()).filter(|i| serve(saco[*i])).collect();
    let i = *servem.get(sorte % servem.len().max(1))?;
    Some(saco.swap_remove(i))
}

/// Como Windows+M e depois Windows+Shift+M: quem guarda e devolve é o próprio Windows.
fn guardar_janelas() -> Fala {
    unsafe {
        let ligado = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let feito = CoCreateInstance::<_, IShellDispatch>(&Shell, None, CLSCTX_ALL).and_then(|windows| {
            windows.MinimizeAll()?;
            std::thread::sleep(Duration::from_millis(2500));
            windows.UndoMinimizeALL()
        });
        if ligado {
            CoUninitialize();
        }
        match feito {
            Ok(()) => ["Sumi com o trabalho todo.", "Pena que ele voltou."],
            Err(_) => ["Era para sumir com as janelas,", "mas elas não acreditam em mim."],
        }
    }
}

/// Uma espiral que abre, fecha e acaba onde começou. Quem mexer no mouse fica com ele na hora.
fn rodopiar() -> Fala {
    const DURACAO: f64 = 2.6;
    const VOLTAS: f64 = 4.0;
    const RAIO: f64 = 170.0;
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let (origem, comecou) = (ponteiro(), Instant::now());
    let mut posto = origem;
    loop {
        let fracao = comecou.elapsed().as_secs_f64() / DURACAO;
        let (onde, clicou) = (ponteiro(), apertado());
        // Alguns pixels de folga: na beirada da tela o Windows não obedece à risca.
        let na_beirada =
            fracao > 0.0 && f64::hypot((onde.x - posto.x) as f64, (onde.y - posto.y) as f64) > 12.0;
        if clicou || na_beirada {
            return ["Ei! Não se tira a varinha", "da mão de um mágico."];
        }
        let fim = fracao >= 1.0;
        let (x, y) = if fim { (0.0, 0.0) } else { espiral(fracao, VOLTAS, RAIO) };
        let alvo = POINT { x: origem.x + x.round() as i32, y: origem.y + y.round() as i32 };
        unsafe {
            let _ = SetCursorPos(alvo.x, alvo.y);
        }
        if fim {
            return ["Seu mouse é uma varinha.", "Só falta aprender a usar."];
        }
        posto = ponteiro();
        std::thread::sleep(Duration::from_millis(8));
    }
}

fn espiral(fracao: f64, voltas: f64, raio: f64) -> (f64, f64) {
    use std::f64::consts::{PI, TAU};
    let (raio, angulo) = (raio * (fracao * PI).sin(), fracao * voltas * TAU);
    (raio * angulo.cos(), raio * angulo.sin())
}

fn ponteiro() -> POINT {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    p
}

fn apertado() -> bool {
    // O bit mais alto (negativo) é "apertado agora".
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().any(|b| unsafe { GetAsyncKeyState(b.0 as i32) } < 0)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nenhum_truque_se_repete_antes_de_sairem_todos() {
        let mut saco = Vec::new();
        for rodada in 0..5 {
            let mut saiu: Vec<Truque> = Vec::new();
            for vez in 0..TODOS.len() {
                let truque = tirar(&mut saco, |_| true, rodada * 7 + vez * 3).unwrap();
                assert!(!saiu.contains(&truque));
                saiu.push(truque);
            }
        }
    }

    #[test]
    fn so_sai_truque_que_serve_agora() {
        let mut saco = Vec::new();
        for sorte in 0..20 {
            assert_eq!(tirar(&mut saco, |t| t == Truque::Varinha, sorte), Some(Truque::Varinha));
        }
        assert_eq!(tirar(&mut saco, |_| false, 3), None);
    }

    #[test]
    fn a_varinha_sai_e_volta_sem_pulos() {
        let mut antes = (0.0, 0.0);
        for passo in 0..=325 {
            let agora = espiral(passo as f64 / 325.0, 4.0, 170.0);
            assert!(f64::hypot(agora.0 - antes.0, agora.1 - antes.1) < 16.0);
            antes = agora;
        }
        assert!(f64::hypot(antes.0, antes.1) < 0.01);
    }
}
