//! O relógio do Pomodoro: conta desde que o PC ligou, inclusive o tempo suspenso, e não muda
//! quando alguém acerta a hora.

use std::time::Duration;

use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount64};

use super::ciclo::Ms;

/// Tempo de verdade, em milissegundos.
pub fn real() -> Ms {
    unsafe { GetTickCount64() }
}

/// Tempo do Pomodoro. Só difere do real ao acelerar em desenvolvimento.
pub fn agora() -> Ms {
    real() * pressa()
}

/// Quanto esperar de verdade para passar este tempo do Pomodoro.
pub fn espera(quanto: Ms) -> Duration {
    // Arredonda para cima: acordar um instante antes da hora faria esperar outra vez.
    Duration::from_millis(quanto.div_ceil(pressa()))
}

/// Em desenvolvimento, `PINGO_PRESSA=60` faz um minuto passar em um segundo. Vale também para o
/// tempo entre as brincadeiras.
#[cfg(debug_assertions)]
pub fn pressa() -> u64 {
    static PRESSA: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *PRESSA.get_or_init(|| {
        std::env::var("PINGO_PRESSA").ok().and_then(|v| v.parse().ok()).unwrap_or(1).clamp(1, 600)
    })
}

#[cfg(not(debug_assertions))]
pub fn pressa() -> u64 {
    1
}

/// A data de hoje, no fuso do PC.
pub fn dia() -> String {
    let d = unsafe { GetLocalTime() };
    format!("{:04}-{:02}-{:02}", d.wYear, d.wMonth, d.wDay)
}
