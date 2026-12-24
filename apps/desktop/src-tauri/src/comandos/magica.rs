//! "Ei Pingo, abracadabra": um truque por vez, e no fim tudo volta para o lugar.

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

use crate::mascote::{self, Controle};

/// O que ele diz no fim.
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
}

const TODOS: [Truque; 4] = [Truque::Janelas, Truque::Tamanho, Truque::Varinha, Truque::Sumico];

/// Os que ainda não saíram nesta rodada.
static SACO: Mutex<Vec<Truque>> = Mutex::new(Vec::new());

/// Faz um truque e só volta quando tudo estiver no lugar.
pub fn fazer(pingo: Controle) -> Fala {
    let janelas = !mascote::janelas_abertas().is_empty() && mascote::telas_cheias().is_empty();
    let serve = |truque: Truque| match truque {
        Truque::Janelas => janelas,
        Truque::Varinha => mascote::telas_cheias().is_empty(),
        Truque::Tamanho | Truque::Sumico => mascote::a_vista(),
    };
    let sorte = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() / 100) as usize;
    let mut saco = SACO.lock().unwrap_or_else(PoisonError::into_inner);
    let truque = tirar(&mut saco, serve, sorte);
    drop(saco);
    match truque {
        Some(Truque::Janelas) => guardar_janelas(),
        Some(Truque::Tamanho) => {
            pingo.crescer(true);
            std::thread::sleep(Duration::from_secs(4));
            pingo.crescer(false);
            ["Era só truque de espelho.", "E muito peixe."]
        }
        Some(Truque::Varinha) => rodopiar(),
        Some(Truque::Sumico) => {
            pingo.sumir(true);
            std::thread::sleep(Duration::from_millis(1800));
            pingo.sumir(false);
            // Até ele cair e se levantar.
            std::thread::sleep(Duration::from_millis(3500));
            ["Sumir é fácil. Pousar é que", "são elas."]
        }
        None => ["Hoje a mágica é invisível.", "Você não viu? Então funcionou."],
    }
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
