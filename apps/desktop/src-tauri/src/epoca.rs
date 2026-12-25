//! As festas do ano: o Pingo se veste para o Natal, para as festas juninas e para o aniversário da
//! pessoa, e dá os parabéns uma vez em cada uma.
//!
//! Sozinho, ele segue o calendário. A pessoa também pode escolher uma roupa, ou nenhuma.

use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::mascote::{self, Controle, Roupa};
use crate::voz::Fala;

/// De quanto em quanto tempo olhar o calendário.
const PASSO: Duration = Duration::from_secs(5 * 60);
/// Mexeu há menos segundos que isto: está no computador, e vai ver a festa.
const MEXEU: f64 = 5.0 * 60.0;
/// Quantos dias tem cada mês, com o 29 de fevereiro.
const DIAS: [u8; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

static QUADRO: Mutex<Quadro> = Mutex::new(Quadro { guardado: Guardado::NOVO, arquivo: None, no_balao: None });
/// Acorda quem olha o calendário quando a pessoa muda alguma coisa.
static MUDOU: Condvar = Condvar::new();

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Escolha {
    /// Conforme a época do ano.
    #[default]
    Auto,
    Nenhuma,
    Natal,
    Junina,
    Aniversario,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aniversario {
    dia: u8,
    mes: u8,
}

/// O que fica em `epoca.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Guardado {
    roupa: Escolha,
    aniversario: Option<Aniversario>,
    /// O ano em que ele já falou de cada festa.
    natal: Option<u16>,
    junina: Option<u16>,
    parabens: Option<u16>,
}

impl Guardado {
    const NOVO: Guardado =
        Guardado { roupa: Escolha::Auto, aniversario: None, natal: None, junina: None, parabens: None };
}

struct Quadro {
    guardado: Guardado,
    arquivo: Option<PathBuf>,
    no_balao: Option<(Roupa, u16)>,
}

#[derive(Serialize)]
pub struct Retrato {
    roupa: Escolha,
    aniversario: Option<Aniversario>,
    /// O que ele está vestindo agora.
    vestindo: Escolha,
}

#[derive(Clone, Copy)]
struct Hoje {
    ano: u16,
    mes: u8,
    dia: u8,
    hora: u8,
}

impl Aniversario {
    fn vale(self) -> bool {
        DIAS.get((self.mes as usize).wrapping_sub(1)).is_some_and(|dias| (1..=*dias).contains(&self.dia))
    }

    fn e_hoje(self, hoje: Hoje) -> bool {
        let bissexto =
            hoje.ano.is_multiple_of(4) && !hoje.ano.is_multiple_of(100) || hoje.ano.is_multiple_of(400);
        // Quem nasceu em 29 de fevereiro comemora no dia 28 nos outros anos.
        let dia = if (self.dia, self.mes) == (29, 2) && !bissexto { 28 } else { self.dia };
        (dia, self.mes) == (hoje.dia, hoje.mes)
    }
}

impl Guardado {
    /// A roupa para agora.
    fn roupa(&self, hoje: Hoje) -> Option<Roupa> {
        match self.roupa {
            Escolha::Nenhuma => None,
            Escolha::Natal => Some(Roupa::Natal),
            Escolha::Junina => Some(Roupa::Junina),
            Escolha::Aniversario => Some(Roupa::Aniversario),
            Escolha::Auto if self.aniversario.is_some_and(|a| a.e_hoje(hoje)) => Some(Roupa::Aniversario),
            Escolha::Auto => match (hoje.mes, hoje.dia) {
                (12, _) | (1, 1..=6) => Some(Roupa::Natal),
                (6, _) => Some(Roupa::Junina),
                _ => None,
            },
        }
    }

    /// A festa de que ele ainda não falou neste ano.
    fn falta(&self, hoje: Hoje) -> Option<Roupa> {
        if self.aniversario.is_some_and(|a| a.e_hoje(hoje)) && self.parabens != Some(hoje.ano) {
            return Some(Roupa::Aniversario);
        }
        let de_noite = hoje.hora >= 18;
        match (hoje.mes, hoje.dia) {
            (12, 25) if self.natal != Some(hoje.ano) => Some(Roupa::Natal),
            (12, 24) if de_noite && self.natal != Some(hoje.ano) => Some(Roupa::Natal),
            (6, 24) if self.junina != Some(hoje.ano) => Some(Roupa::Junina),
            (6, 23) if de_noite && self.junina != Some(hoje.ano) => Some(Roupa::Junina),
            _ => None,
        }
    }

    fn falou(&mut self, festa: Roupa, ano: u16) {
        *match festa {
            Roupa::Natal => &mut self.natal,
            Roupa::Junina => &mut self.junina,
            Roupa::Aniversario => &mut self.parabens,
        } = Some(ano);
    }
}

fn quadro() -> MutexGuard<'static, Quadro> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

fn hoje() -> Hoje {
    let SYSTEMTIME { wYear, wMonth, wDay, wHour, .. } = unsafe { GetLocalTime() };
    Hoje { ano: wYear, mes: wMonth as u8, dia: wDay as u8, hora: wHour as u8 }
}

/// Lê o que foi escolhido, veste o Pingo e passa a olhar o calendário. É chamada antes de ele aparecer,
/// para já aparecer vestido.
pub fn preparar(arquivo: PathBuf) {
    let texto = std::fs::read_to_string(&arquivo).unwrap_or_default();
    let mut quadro = quadro();
    quadro.guardado = serde_json::from_str(&texto).unwrap_or_default();
    quadro.arquivo = Some(arquivo);
    mascote::vestir(quadro.guardado.roupa(hoje()));
}

pub fn iniciar(pingo: Controle) -> std::io::Result<()> {
    std::thread::Builder::new().name("epoca".into()).stack_size(256 * 1024).spawn(move || {
        let mut quadro = quadro();
        loop {
            let hoje = hoje();
            mascote::vestir(quadro.guardado.roupa(hoje));
            // Repetido a cada volta: ele pode estar ocupado, ou a pessoa longe.
            if quadro.guardado.falta(hoje).is_some()
                && mascote::sem_uso() < MEXEU
                && !mascote::tela_bloqueada()
                && mascote::a_vista()
            {
                pingo.avisar();
            }
            quadro = MUDOU.wait_timeout(quadro, PASSO).unwrap_or_else(PoisonError::into_inner).0;
        }
    })?;
    Ok(())
}

/// O que o Pingo deve dizer agora, em voz alta e no balão.
pub fn recado() -> Option<(Fala, String)> {
    let mut quadro = quadro();
    let hoje = hoje();
    let festa = quadro.guardado.falta(hoje)?;
    quadro.no_balao = Some((festa, hoje.ano));
    let (fala, texto) = match festa {
        Roupa::Natal => {
            (Fala::Natal, "Feliz Natal!\nUm abraço do seu pinguim. O gorro fica até o dia de Reis.")
        }
        Roupa::Junina => (Fala::Junina, "Viva São João!\nOlha a cobra! É mentira. Hoje tem pamonha?"),
        Roupa::Aniversario => {
            (Fala::Parabens, "Feliz aniversário!\nHoje o dia é seu. Guarda um pedaço de bolo para mim?")
        }
    };
    Some((fala, texto.into()))
}

/// A pessoa viu o balão, ou teve tempo para isso: agora, só no ano que vem.
pub fn viram() {
    let mut quadro = quadro();
    if let Some((festa, ano)) = quadro.no_balao.take() {
        quadro.guardado.falou(festa, ano);
        if let Err(erro) = guardar(&quadro) {
            eprintln!("não consegui lembrar da festa: {erro}");
        }
    }
}

fn guardar(quadro: &Quadro) -> std::io::Result<()> {
    let Some(arquivo) = &quadro.arquivo else { return Ok(()) };
    if let Some(pasta) = arquivo.parent().filter(|p| *p != Path::new("")) {
        std::fs::create_dir_all(pasta)?;
    }
    std::fs::write(arquivo, serde_json::to_string_pretty(&quadro.guardado)?)
}

#[tauri::command]
pub fn epoca() -> Retrato {
    let quadro = quadro();
    let vestindo = match quadro.guardado.roupa(hoje()) {
        None => Escolha::Nenhuma,
        Some(Roupa::Natal) => Escolha::Natal,
        Some(Roupa::Junina) => Escolha::Junina,
        Some(Roupa::Aniversario) => Escolha::Aniversario,
    };
    Retrato { roupa: quadro.guardado.roupa, aniversario: quadro.guardado.aniversario, vestindo }
}

#[tauri::command]
pub fn epoca_vestir(roupa: Escolha) -> Result<Retrato, String> {
    mudar(|g| g.roupa = roupa)
}

/// Guarda o dia do aniversário ou, sem dia nenhum, o esquece.
#[tauri::command]
pub fn epoca_aniversario(quando: Option<Aniversario>) -> Result<Retrato, String> {
    if quando.is_some_and(|a| !a.vale()) {
        return Err("Esse dia não existe no calendário.".into());
    }
    mudar(|g| {
        if g.aniversario != quando {
            // Um dia novo merece os parabéns, mesmo que ele já os tenha dado no dia errado.
            (g.aniversario, g.parabens) = (quando, None);
        }
    })
}

fn mudar(como: impl FnOnce(&mut Guardado)) -> Result<Retrato, String> {
    {
        let mut quadro = quadro();
        let antes = quadro.guardado.clone();
        como(&mut quadro.guardado);
        if let Err(erro) = guardar(&quadro) {
            quadro.guardado = antes;
            return Err(format!("Não consegui guardar: {erro}"));
        }
        mascote::vestir(quadro.guardado.roupa(hoje()));
        MUDOU.notify_all();
    }
    Ok(epoca())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn em(dia: u8, mes: u8, hora: u8) -> Hoje {
        Hoje { ano: 2026, mes, dia, hora }
    }

    #[test]
    fn veste_conforme_o_calendario() {
        let mut g = Guardado { aniversario: Some(Aniversario { dia: 10, mes: 6 }), ..Guardado::NOVO };
        assert_eq!(g.roupa(em(30, 11, 12)), None);
        assert_eq!(g.roupa(em(1, 12, 0)), Some(Roupa::Natal));
        assert_eq!(g.roupa(em(6, 1, 23)), Some(Roupa::Natal));
        assert_eq!(g.roupa(em(7, 1, 0)), None);
        assert_eq!(g.roupa(em(9, 6, 12)), Some(Roupa::Junina));
        assert_eq!(g.roupa(em(10, 6, 12)), Some(Roupa::Aniversario));
        g.roupa = Escolha::Nenhuma;
        assert_eq!(g.roupa(em(10, 6, 12)), None);
        g.roupa = Escolha::Junina;
        assert_eq!(g.roupa(em(25, 12, 12)), Some(Roupa::Junina));
    }

    #[test]
    fn da_os_parabens_uma_vez_por_ano() {
        let mut g = Guardado { aniversario: Some(Aniversario { dia: 25, mes: 12 }), ..Guardado::NOVO };
        assert_eq!(g.falta(em(24, 12, 17)), None);
        assert_eq!(g.falta(em(24, 12, 18)), Some(Roupa::Natal));
        assert_eq!(g.falta(em(25, 12, 9)), Some(Roupa::Aniversario));
        g.falou(Roupa::Aniversario, 2026);
        assert_eq!(g.falta(em(25, 12, 9)), Some(Roupa::Natal));
        g.falou(Roupa::Natal, 2026);
        assert_eq!(g.falta(em(25, 12, 9)), None);
        assert_eq!(g.falta(Hoje { ano: 2027, ..em(25, 12, 9) }), Some(Roupa::Aniversario));
        assert_eq!(g.falta(em(23, 6, 20)), Some(Roupa::Junina));
    }

    #[test]
    fn so_aceita_dias_que_existem() {
        let a = |dia, mes| Aniversario { dia, mes };
        assert!(a(29, 2).vale() && a(31, 12).vale());
        assert!(
            !a(30, 2).vale() && !a(31, 4).vale() && !a(0, 1).vale() && !a(1, 0).vale() && !a(1, 13).vale()
        );
        assert!(a(29, 2).e_hoje(em(28, 2, 9)));
        assert!(!a(29, 2).e_hoje(Hoje { ano: 2028, ..em(28, 2, 9) }));
    }
}
