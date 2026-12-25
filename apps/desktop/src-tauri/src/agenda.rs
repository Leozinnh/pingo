//! Os avisos da agenda, com o painel aberto ou fechado.
//!
//! Uma linha de execução dorme até o próximo aviso. Ela acorda antes se algo for salvo e, para
//! perceber suspensão e mudança de relógio, no máximo a cada minuto. O que avisar é decidido em
//! `contas`; quem fala é o Pingo, que vem buscar o texto na hora de mostrar.

pub mod contas;

use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use contas::{Agora, Compromisso, Data, MINUTO, Pendente};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

use crate::banco::{Banco, Resultado};
use crate::mascote::Controle;
use crate::voz::Fala;

/// O que a linha de execução da agenda, o painel e o Pingo dizem um ao outro.
struct Quadro {
    /// O banco mudou desde a última leitura.
    mudou: bool,
    /// Esperando o Pingo falar, e o instante em que foram conferidos.
    pendentes: Vec<Pendente>,
    conferido_em: i64,
    /// Os que estão no balão agora, com esse mesmo instante.
    no_balao: Vec<(String, i64)>,
    /// Já foram vistos, mas o banco ainda não sabe.
    vistos: Vec<(String, i64)>,
}

static QUADRO: Mutex<Quadro> = Mutex::new(Quadro {
    mudou: true,
    pendentes: Vec::new(),
    conferido_em: 0,
    no_balao: Vec::new(),
    vistos: Vec::new(),
});
static SINO: Condvar = Condvar::new();

fn quadro() -> MutexGuard<'static, Quadro> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Começa a vigiar os compromissos deste arquivo.
pub fn iniciar(arquivo: PathBuf, pingo: Controle) -> std::io::Result<()> {
    std::thread::Builder::new().name("agenda".into()).spawn(move || vigiar(&arquivo, pingo))?;
    Ok(())
}

/// Um compromisso foi criado, mudado ou apagado.
pub fn mudou() {
    quadro().mudou = true;
    SINO.notify_one();
}

/// O que o Pingo deve dizer agora. O texto é feito na hora porque ele pode ter ficado escondido.
pub fn recado() -> Option<(Fala, String)> {
    let mut quadro = quadro();
    let agora = agora();
    let texto = contas::recado(&quadro.pendentes, agora)?;
    let fala = if contas::na_hora(&quadro.pendentes, agora) { Fala::Lembrete } else { Fala::Compromisso };
    let quando = quadro.conferido_em;
    quadro.no_balao = quadro.pendentes.iter().map(|p| (p.id.clone(), quando)).collect();
    Some((fala, texto))
}

/// A pessoa viu o balão, ou teve tempo para isso: não avisa mais.
pub fn viram() {
    let mut quadro = quadro();
    let vistos = std::mem::take(&mut quadro.no_balao);
    // Até a linha de execução conferir de novo, estes não podem voltar ao balão.
    quadro.pendentes.retain(|p| vistos.iter().all(|(id, _)| *id != p.id));
    quadro.vistos.extend(vistos);
    SINO.notify_one();
}

fn vigiar(arquivo: &Path, pingo: Controle) {
    let mut compromissos = Vec::new();
    // O que falta gravar e ler. Se o arquivo não ajudar, fica para o próximo minuto.
    let (mut gravar, mut ler) = (Vec::new(), true);
    loop {
        {
            let mut quadro = quadro();
            ler |= std::mem::take(&mut quadro.mudou);
            gravar.append(&mut quadro.vistos);
        }
        let instante = agora();
        contas::anotar(&mut compromissos, &gravar);
        gravar.extend(contas::corrigir(&mut compromissos, instante));
        if ler || !gravar.is_empty() {
            match sincronizar(arquivo, &gravar) {
                Ok(lidos) => {
                    compromissos = lidos;
                    ler = false;
                    gravar.clear();
                    gravar.extend(contas::corrigir(&mut compromissos, instante));
                }
                Err(erro) => eprintln!("a agenda não conseguiu usar o arquivo: {erro}"),
            }
        }

        let (pendentes, proximo) = contas::conferir(&compromissos, instante);
        let mut quadro = quadro();
        let chamar = !pendentes.is_empty();
        (quadro.pendentes, quadro.conferido_em) = (pendentes, instante.utc);
        if chamar {
            // Repetido a cada volta: ele pode estar escondido, ou a tela, bloqueada.
            pingo.avisar();
        }
        // Sem compromissos, nem a volta de cada minuto é preciso.
        let parado = compromissos.is_empty() && !ler && gravar.is_empty();
        let sono = if parado { None } else { Some(proximo.unwrap_or(MINUTO).clamp(1, MINUTO)) };
        dormir(quadro, sono);
    }
}

/// Dorme estes milissegundos, ou até alguém chamar.
fn dormir(quadro: MutexGuard<Quadro>, ms: Option<i64>) {
    let nada = |q: &mut Quadro| !q.mudou && q.vistos.is_empty();
    match ms {
        None => drop(SINO.wait_while(quadro, nada).unwrap_or_else(PoisonError::into_inner)),
        Some(ms) => drop(
            SINO.wait_timeout_while(quadro, Duration::from_millis(ms as u64), nada)
                .unwrap_or_else(PoisonError::into_inner),
        ),
    }
}

/// Anota o que já foi avisado e lê tudo de novo. O banco só fica aberto durante isto.
fn sincronizar(arquivo: &Path, vistos: &[(String, i64)]) -> Resultado<Vec<Compromisso>> {
    if !arquivo.exists() {
        // O painel cria o arquivo na primeira vez em que é aberto.
        return Ok(Vec::new());
    }
    let mut banco = Banco::abrir(arquivo)?;
    if !vistos.is_empty() {
        banco.avisados(vistos)?;
    }
    banco.compromissos()
}

pub fn agora() -> Agora {
    let utc = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    let (greenwich, local) = unsafe { (GetSystemTime(), GetLocalTime()) };
    // Lidos um depois do outro, podem diferir por um instante; os fusos são em minutos inteiros.
    let diferenca = milissegundos(&local) - milissegundos(&greenwich);
    Agora { utc, fuso: (diferenca + MINUTO / 2).div_euclid(MINUTO) * MINUTO }
}

fn milissegundos(t: &SYSTEMTIME) -> i64 {
    let dia = Data::nova(t.wYear.into(), t.wMonth.into(), t.wDay.into()).map_or(0, Data::inicio);
    dia + ((i64::from(t.wHour) * 60 + i64::from(t.wMinute)) * 60 + i64::from(t.wSecond)) * 1000
        + i64::from(t.wMilliseconds)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hora_do_windows_bate_com_a_de_greenwich() {
        let agora = agora();
        assert!(agora.fuso.abs() <= 14 * 60 * MINUTO && agora.fuso % MINUTO == 0);
        let greenwich = milissegundos(&unsafe { GetSystemTime() });
        assert!((greenwich - agora.utc).abs() < 5_000);
    }

    #[test]
    fn sem_arquivo_nao_ha_agenda_e_ele_nao_e_criado() {
        let arquivo = std::env::temp_dir().join("pingo-agenda-que-nao-existe").join("pingo.db");
        assert_eq!(sincronizar(&arquivo, &[]).unwrap(), []);
        assert!(!arquivo.exists());
    }
}
