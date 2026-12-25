//! O aviso de que o computador está no limite: memória, disco, processador e espaço livre.
//!
//! Uma linha de execução mede de tempos em tempos. O que avisar é decidido em `contas`; quem fala
//! é o Pingo, que vem buscar o texto na hora de mostrar.

mod contas;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use contas::{Assunto, Vigia};
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDiskFreeSpaceExW,
    GetDriveTypeW, GetLogicalDrives, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

use crate::mascote::Controle;

/// Entre uma medida e outra.
const PASSO: Duration = Duration::from_secs(5);
/// O valor de `GetDriveTypeW` para discos que ficam no computador.
const DISCO_FIXO: u32 = 3;

static LIGADA: AtomicBool = AtomicBool::new(false);
static VIGIA: Mutex<Vigia> = Mutex::new(Vigia::novo());

fn vigia() -> MutexGuard<'static, Vigia> {
    VIGIA.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn ligar(ligada: bool) {
    LIGADA.store(ligada, Ordering::Relaxed);
}

/// Começa a medir o computador.
pub fn iniciar(pingo: Controle) -> std::io::Result<()> {
    std::thread::Builder::new().name("saude".into()).spawn(move || vigiar(pingo))?;
    Ok(())
}

/// O que o Pingo deve dizer agora, se o problema ainda existir.
pub fn recado() -> Option<String> {
    LIGADA.load(Ordering::Relaxed).then(|| vigia().recado()).flatten()
}

/// A pessoa viu o balão, ou teve tempo para isso.
pub fn viram() {
    vigia().viram();
}

/// Como o computador está, em duas linhas. Leva meio segundo, para medir o processador.
pub fn agora() -> (String, String) {
    let antes = tempos_do_processador();
    std::thread::sleep(Duration::from_millis(500));
    let porcento = |uso: Option<f64>| uso.map_or("?".into(), |uso| format!("{:.0}%", uso * 100.0));
    let processador = porcento(uso(antes, tempos_do_processador()));
    // No balão cabem dois discos.
    let livres: Vec<_> = discos_fixos()
        .filter_map(|letra| Some(format!("{letra}: {}", contas::espaco(espaco_livre(letra)?))))
        .take(2)
        .collect();
    (
        format!("Memória {}, processador {processador}", porcento(memoria())),
        format!("Livres: {}", livres.join(", ")),
    )
}

/// Abre a tela do Windows em que dá para resolver o que está no balão.
pub fn resolver() {
    let tela = if vigia().falta_espaco() { w!("ms-settings:storagesense") } else { w!("taskmgr.exe") };
    unsafe { ShellExecuteW(None, w!("open"), tela, None, None, SW_SHOWNORMAL) };
}

fn vigiar(pingo: Controle) {
    let (mut processador, mut discos) = (None, Vec::new());
    let mut antes = Instant::now();
    loop {
        std::thread::sleep(PASSO);
        let passou = antes.elapsed().as_secs_f64();
        antes = Instant::now();
        if !LIGADA.load(Ordering::Relaxed) {
            vigia().esquecer();
            continue;
        }

        let mut medidas = Vec::new();
        medidas.extend(memoria().map(|uso| (Assunto::Memoria, uso)));
        let agora = tempos_do_processador();
        medidas.extend(uso(processador, agora).map(|uso| (Assunto::Processador, uso)));
        processador = agora;
        let agora: Vec<_> = discos_fixos().map(|letra| (letra, tempos_do_disco(letra))).collect();
        for &(letra, tempos) in &agora {
            let antes = discos.iter().find(|(l, _)| *l == letra).and_then(|(_, tempos)| *tempos);
            medidas.extend(uso(antes, tempos).map(|uso| (Assunto::Disco(letra), uso)));
            medidas.extend(espaco_livre(letra).map(|livre| (Assunto::Espaco(letra), livre)));
        }
        discos = agora;

        let mut vigia = vigia();
        vigia.mediu(&medidas, passou);
        if vigia.recado().is_some() {
            // Repetido a cada volta: ele pode estar escondido, ou a tela, bloqueada.
            pingo.avisar();
        }
    }
}

/// Quanto tempo ficou à toa, e de quanto tempo.
type Tempos = Option<(i64, i64)>;

/// A parte do tempo em que trabalhou, de 0 a 1, entre duas leituras.
fn uso(antes: Tempos, agora: Tempos) -> Option<f64> {
    let ((toa_antes, antes), (toa, agora)) = (antes?, agora?);
    let total = agora - antes;
    (total > 0).then(|| (1.0 - (toa - toa_antes) as f64 / total as f64).clamp(0.0, 1.0))
}

fn memoria() -> Option<f64> {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    (m.ullTotalPhys > 0).then(|| 1.0 - m.ullAvailPhys as f64 / m.ullTotalPhys as f64)
}

fn tempos_do_processador() -> Tempos {
    let (mut toa, mut sistema, mut programas) =
        (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { GetSystemTimes(Some(&mut toa), Some(&mut sistema), Some(&mut programas)) }.ok()?;
    let numero = |t: FILETIME| ((t.dwHighDateTime as i64) << 32) | t.dwLowDateTime as i64;
    // O tempo à toa já está dentro do tempo do sistema.
    Some((numero(toa), numero(sistema) + numero(programas)))
}

fn discos_fixos() -> impl Iterator<Item = char> {
    let existem = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(move |i| existem & (1 << i) != 0)
        .map(|i| (b'A' + i) as char)
        .filter(|letra| unsafe { GetDriveTypeW(&HSTRING::from(format!("{letra}:\\"))) } == DISCO_FIXO)
}

/// O disco é aberto e fechado a cada vez, para não atrapalhar quem quiser removê-lo com segurança.
fn tempos_do_disco(letra: char) -> Tempos {
    let nome = HSTRING::from(format!("\\\\.\\{letra}:"));
    let mut d = DISK_PERFORMANCE::default();
    let mut lidos = 0;
    // SAFETY: a resposta cabe em `d`, e o disco só é fechado depois dela. Sem pedir acesso de leitura
    // (o zero), o Windows só responde sobre o disco e não exige administrador.
    unsafe {
        let disco = CreateFileW(
            &nome,
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
        .ok()?;
        let resposta = DeviceIoControl(
            disco,
            IOCTL_DISK_PERFORMANCE,
            None,
            0,
            Some((&raw mut d).cast()),
            size_of::<DISK_PERFORMANCE>() as u32,
            Some(&mut lidos),
            None,
        );
        let _ = CloseHandle(disco);
        resposta.ok()?;
    }
    Some((d.IdleTime, d.QueryTime))
}

/// Em GB, do jeito que o Windows mostra.
fn espaco_livre(letra: char) -> Option<f64> {
    Some(tamanhos(letra)?.1 as f64 / (1u64 << 30) as f64)
}

/// O total do disco e o que está livre, em bytes.
fn tamanhos(letra: char) -> Option<(u64, u64)> {
    let (mut livre, mut total) = (0, 0);
    let raiz = HSTRING::from(format!("{letra}:\\"));
    unsafe { GetDiskFreeSpaceExW(&raiz, Some(&mut livre), Some(&mut total), None) }.ok()?;
    Some((total, livre))
}

/// A letra, o total e o espaço livre de cada disco fixo, em bytes.
pub fn discos() -> impl Iterator<Item = (char, u64, u64)> {
    discos_fixos().filter_map(|letra| tamanhos(letra).map(|(total, livre)| (letra, total, livre)))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_este_computador() {
        assert!((0.01..1.0).contains(&memoria().unwrap()));
        let discos: Vec<_> = discos_fixos().collect();
        assert!(discos.contains(&'C'), "{discos:?}");
        assert!(espaco_livre('C').unwrap() > 0.0);
        let antes = (tempos_do_processador(), tempos_do_disco('C'));
        std::thread::sleep(Duration::from_millis(300));
        assert!(uso(antes.0, tempos_do_processador()).is_some());
        assert!(uso(antes.1, tempos_do_disco('C')).is_some());
    }

    #[test]
    fn o_resumo_cabe_no_balao() {
        let (uso, livres) = agora();
        assert!(uso.contains('%') && livres.contains("C: "), "{uso} / {livres}");
        assert!([uso, livres].iter().all(|l| l.chars().count() <= 34));
    }

    #[test]
    fn uso_e_a_parte_do_tempo_que_nao_ficou_a_toa() {
        assert_eq!(uso(Some((0, 0)), Some((25, 100))), Some(0.75));
        assert_eq!(uso(Some((0, 0)), Some((101, 100))), Some(0.0));
        assert_eq!(uso(Some((5, 100)), Some((5, 100))), None);
        assert_eq!(uso(None, Some((1, 2))), None);
    }
}
