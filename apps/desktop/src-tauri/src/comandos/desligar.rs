//! "Ei Pingo, desligue meu computador em 90 minutos."
//!
//! Quem conta o tempo e desliga é o próprio Windows, pelo `shutdown`: vale mesmo se o Pingo fechar.
//! O `/f` fecha os programas sem perguntar, então ele avisa quando está chegando a hora.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use super::Comando;
use crate::mascote::{self, Pedido};
use crate::pomodoro::balao::{Aviso, Toque};
use crate::voz::{self, Fala};

/// Com menos tempo que isto ele pergunta antes: não daria para se arrepender.
pub const PERTO: u32 = 5 * 60;
/// "Agora" ainda deixa ler o balão e desistir.
const AGORA: u32 = 10;
const MAIS_LONGE: u32 = 24 * 60 * 60;
/// Quanto falta, em segundos, quando ele lembra.
const LEMBRETES: [u32; 2] = [5 * 60, 60];

/// Os códigos do `shutdown`.
const JA_MARCADO: i32 = 1190;
const NADA_MARCADO: i32 = 1116;

/// Muda a cada pedido, para os lembretes do anterior desistirem.
static VEZ: AtomicU32 = AtomicU32::new(0);

pub fn marcar(segundos: u32, pingo: mascote::Controle) {
    if segundos > MAIS_LONGE {
        return super::contar(pingo, "É tempo demais!", ["Eu só marco para desligar em", "até 24 horas."]);
    }
    let segundos = segundos.max(AGORA);
    let mut codigo = marcar_no_windows(segundos);
    if codigo == Some(JA_MARCADO) {
        // Vale o último pedido.
        rodar(&["/a"]);
        codigo = marcar_no_windows(segundos);
    }
    if codigo != Some(0) {
        return super::falhou(pingo, ["O Windows não me deixou", "marcar o desligamento."]);
    }
    let vez = VEZ.fetch_add(1, Ordering::Relaxed) + 1;
    let fim = Instant::now() + Duration::from_secs(segundos as u64);
    let daqui = format!("Daqui a {}, às {}.", por_extenso(segundos), hora_daqui_a(segundos));
    avisar(pingo, "Vou desligar o computador", [&daqui, "Salve tudo antes!"], 30);
    voz::falar(Fala::Pronto);
    for falta in LEMBRETES.into_iter().filter(|falta| segundos > falta + 60) {
        let quando = fim - Duration::from_secs(falta as u64);
        std::thread::sleep(quando.saturating_duration_since(Instant::now()));
        if VEZ.load(Ordering::Relaxed) != vez {
            return;
        }
        let titulo = if falta > 60 { "Faltam 5 minutos!" } else { "Falta 1 minuto!" };
        avisar(pingo, titulo, ["O computador vai desligar.", "Salve o que estiver aberto."], 55);
        voz::falar(Fala::Posso);
    }
}

pub fn cancelar(pingo: mascote::Controle) {
    match rodar(&["/a"]) {
        Some(0) => {
            VEZ.fetch_add(1, Ordering::Relaxed);
            super::contar(pingo, "Desligamento cancelado!", ["O computador continua", "ligado."]);
        }
        Some(NADA_MARCADO) => {
            super::contar(pingo, "Pode ficar tranquilo", ["Não havia nenhum", "desligamento marcado."]);
        }
        _ => super::falhou(pingo, ["O Windows não me deixou", "cancelar o desligamento."]),
    }
}

/// A pergunta para quando falta pouco: duas linhas do balão.
pub fn pergunta(segundos: u32) -> [String; 2] {
    let quando =
        if segundos == 0 { "É agora mesmo.".into() } else { format!("Daqui a {}.", por_extenso(segundos)) };
    [quando, "O que não foi salvo se perde.".into()]
}

fn avisar(pingo: mascote::Controle, titulo: &'static str, linhas: [&str; 2], segundos: u32) {
    let botoes =
        vec![("Cancelar", Toque::Pedir(Pedido::Rodar(Comando::NaoDesligar))), ("Entendi", Toque::Fechar)];
    pingo.dizer(Some(Aviso { titulo, linhas: linhas.map(Into::into), botoes, segundos }));
}

fn marcar_no_windows(segundos: u32) -> Option<i32> {
    rodar(&["/s", "/f", "/t", &segundos.to_string(), "/c", "Você pediu ao Pingo para desligar."])
}

/// O código com que o `shutdown` terminou.
fn rodar(argumentos: &[&str]) -> Option<i32> {
    // O endereço inteiro, para não rodar outro programa com o mesmo nome.
    let programa = std::env::var("SystemRoot").ok()? + "\\System32\\shutdown.exe";
    Command::new(programa).args(argumentos).creation_flags(CREATE_NO_WINDOW.0).output().ok()?.status.code()
}

/// "1h30", "45 minutos".
fn por_extenso(segundos: u32) -> String {
    let (horas, minutos) = (segundos / 3600, segundos / 60 % 60);
    match (horas, minutos) {
        (0, 0) => format!("{segundos} segundos"),
        (0, 1) => "1 minuto".into(),
        (0, _) => format!("{minutos} minutos"),
        (1, 0) => "1 hora".into(),
        (_, 0) => format!("{horas} horas"),
        _ => format!("{horas}h{minutos:02}"),
    }
}

fn hora_daqui_a(segundos: u32) -> String {
    let agora = unsafe { GetLocalTime() };
    somar(agora.wHour as u32 * 3600 + agora.wMinute as u32 * 60 + agora.wSecond as u32, segundos)
}

fn somar(agora: u32, segundos: u32) -> String {
    let minutos = (agora + segundos) / 60 % (24 * 60);
    format!("{:02}:{:02}", minutos / 60, minutos % 60)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_tempo_fica_facil_de_ler() {
        for (segundos, texto) in [
            (30, "30 segundos"),
            (60, "1 minuto"),
            (2700, "45 minutos"),
            (3600, "1 hora"),
            (5400, "1h30"),
            (7200, "2 horas"),
            (36300, "10h05"),
        ] {
            assert_eq!(por_extenso(segundos), texto);
        }
        assert_eq!(somar(23 * 3600, 5400), "00:30");
        assert_eq!(somar(10 * 3600 + 59, 5400), "11:30");
    }

    /// Marca para daqui a 10 horas e cancela na hora. Se já houver um marcado, não mexe nele.
    #[test]
    #[ignore = "marca de verdade, e cancela"]
    fn o_windows_marca_e_cancela() {
        let marcado = marcar_no_windows(36_000);
        if marcado == Some(JA_MARCADO) {
            return println!("já havia um desligamento marcado; não mexi");
        }
        let de_novo = marcar_no_windows(36_000);
        let cancelado = rodar(&["/a"]);
        assert_eq!((marcado, de_novo, cancelado), (Some(0), Some(JA_MARCADO), Some(0)));
        assert_eq!(rodar(&["/a"]), Some(NADA_MARCADO));
    }
}
