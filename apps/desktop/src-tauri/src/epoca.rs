//! As festas do ano: o Pingo se veste para cada uma delas e para o aniversário da pessoa, e dá os
//! parabéns uma vez em cada uma.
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
/// O dia do ano que é o Dia do Programador: 256 é quanto cabe em um byte.
const DIA_DO_PROGRAMADOR: u16 = 256;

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
    AnoNovo,
    Carnaval,
    Pascoa,
    Halloween,
    Programador,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aniversario {
    dia: u8,
    mes: u8,
}

/// O que fica em `epoca.json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Guardado {
    roupa: Escolha,
    aniversario: Option<Aniversario>,
    /// O ano em que ele já falou de cada festa.
    natal: Option<u16>,
    junina: Option<u16>,
    parabens: Option<u16>,
    /// O ano que estava chegando.
    ano_novo: Option<u16>,
    carnaval: Option<u16>,
    pascoa: Option<u16>,
    halloween: Option<u16>,
    programador: Option<u16>,
}

impl Guardado {
    const NOVO: Guardado = Guardado {
        roupa: Escolha::Auto,
        aniversario: None,
        natal: None,
        junina: None,
        parabens: None,
        ano_novo: None,
        carnaval: None,
        pascoa: None,
        halloween: None,
        programador: None,
    };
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

fn bissexto(ano: u16) -> bool {
    ano.is_multiple_of(4) && !ano.is_multiple_of(100) || ano.is_multiple_of(400)
}

/// Que dia do ano é: 1º de janeiro é 1.
fn dia_do_ano(ano: u16, mes: u8, dia: u8) -> u16 {
    let antes: u16 = DIAS.iter().take((mes as usize).saturating_sub(1)).map(|d| u16::from(*d)).sum();
    antes + u16::from(dia) - u16::from(mes > 2 && !bissexto(ano))
}

/// O domingo de Páscoa, como dia do ano: o primeiro depois da lua cheia da Igreja (Meeus, Jones e
/// Butcher). O Carnaval também sai daqui.
fn pascoa(ano: u16) -> u16 {
    let a = i32::from(ano);
    let (lua, seculo, resto) = (a % 19, a / 100, a % 100);
    let ajuste = (seculo - (seculo + 8) / 25 + 1) / 3;
    let cheia = (19 * lua + seculo - seculo / 4 - ajuste + 15) % 30;
    let domingo = (32 + 2 * (seculo % 4) + 2 * (resto / 4) - cheia - resto % 4) % 7;
    let tarde = (lua + 11 * cheia + 22 * domingo) / 451;
    let conta = cheia + domingo - 7 * tarde + 114;
    dia_do_ano(ano, (conta / 31) as u8, (conta % 31 + 1) as u8)
}

impl Hoje {
    fn no_ano(self) -> u16 {
        dia_do_ano(self.ano, self.mes, self.dia)
    }

    /// Quantos dias faltam para a Páscoa deste ano. Depois dela, é negativo.
    fn ate_a_pascoa(self) -> i32 {
        i32::from(pascoa(self.ano)) - i32::from(self.no_ano())
    }

    /// A festa que o calendário manda vestir.
    fn epoca(self) -> Option<Roupa> {
        match (self.mes, self.dia) {
            (12, 28..) | (1, 1..=2) => return Some(Roupa::AnoNovo),
            (12, _) => return Some(Roupa::Natal),
            (6, _) => return Some(Roupa::Junina),
            (10, 25..) => return Some(Roupa::Halloween),
            _ => {}
        }
        match self.ate_a_pascoa() {
            // Da sexta-feira até a Quarta-feira de Cinzas.
            46..=51 => Some(Roupa::Carnaval),
            // Da Quinta-feira Santa ao domingo.
            0..=3 => Some(Roupa::Pascoa),
            _ if self.no_ano() == DIA_DO_PROGRAMADOR => Some(Roupa::Programador),
            _ => None,
        }
    }

    /// A festa de que é hora de falar: no dia ou, em algumas, já na véspera de noite.
    fn hora_da_festa(self) -> Option<Roupa> {
        let de_noite = self.hora >= 18;
        let festa = self.epoca()?;
        let agora = match festa {
            Roupa::Natal => self.dia == 25 || self.dia == 24 && de_noite,
            Roupa::Junina => self.dia == 24 || self.dia == 23 && de_noite,
            Roupa::AnoNovo => (self.mes, self.dia) == (1, 1) || self.dia == 31 && de_noite,
            // Do sábado à terça: no feriado, o computador pode ficar desligado um dia ou outro.
            Roupa::Carnaval => (47..=50).contains(&self.ate_a_pascoa()),
            Roupa::Pascoa => self.ate_a_pascoa() == 0,
            Roupa::Halloween => self.dia == 31,
            Roupa::Programador => true,
            Roupa::Aniversario => false,
        };
        agora.then_some(festa)
    }

    /// De que ano é a festa. O Ano Novo de 31 de dezembro já é o do ano seguinte, para ele não falar de
    /// novo no dia 1º.
    fn ano_da(self, festa: Roupa) -> u16 {
        self.ano + u16::from(festa == Roupa::AnoNovo && self.mes == 12)
    }
}

impl Aniversario {
    fn vale(self) -> bool {
        DIAS.get((self.mes as usize).wrapping_sub(1)).is_some_and(|dias| (1..=*dias).contains(&self.dia))
    }

    fn e_hoje(self, hoje: Hoje) -> bool {
        // Quem nasceu em 29 de fevereiro comemora no dia 28 nos outros anos.
        let dia = if (self.dia, self.mes) == (29, 2) && !bissexto(hoje.ano) { 28 } else { self.dia };
        (dia, self.mes) == (hoje.dia, hoje.mes)
    }
}

impl Guardado {
    /// A roupa para agora.
    fn roupa(&self, hoje: Hoje) -> Option<Roupa> {
        match self.roupa {
            Escolha::Auto if self.aniversario.is_some_and(|a| a.e_hoje(hoje)) => Some(Roupa::Aniversario),
            Escolha::Auto => hoje.epoca(),
            Escolha::Nenhuma => None,
            Escolha::Natal => Some(Roupa::Natal),
            Escolha::Junina => Some(Roupa::Junina),
            Escolha::Aniversario => Some(Roupa::Aniversario),
            Escolha::AnoNovo => Some(Roupa::AnoNovo),
            Escolha::Carnaval => Some(Roupa::Carnaval),
            Escolha::Pascoa => Some(Roupa::Pascoa),
            Escolha::Halloween => Some(Roupa::Halloween),
            Escolha::Programador => Some(Roupa::Programador),
        }
    }

    /// A festa de que ele ainda não falou neste ano.
    fn falta(&self, hoje: Hoje) -> Option<Roupa> {
        let aniversario = self.aniversario.filter(|a| a.e_hoje(hoje)).map(|_| Roupa::Aniversario);
        let mut eu = *self;
        let mut falta = |festa: &Roupa| *eu.falada(*festa) != Some(hoje.ano_da(*festa));
        aniversario.filter(&mut falta).or_else(|| hoje.hora_da_festa().filter(&mut falta))
    }

    /// O último ano em que ele falou dessa festa.
    fn falada(&mut self, festa: Roupa) -> &mut Option<u16> {
        match festa {
            Roupa::Natal => &mut self.natal,
            Roupa::Junina => &mut self.junina,
            Roupa::Aniversario => &mut self.parabens,
            Roupa::AnoNovo => &mut self.ano_novo,
            Roupa::Carnaval => &mut self.carnaval,
            Roupa::Pascoa => &mut self.pascoa,
            Roupa::Halloween => &mut self.halloween,
            Roupa::Programador => &mut self.programador,
        }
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
    let ano = hoje.ano_da(festa);
    quadro.no_balao = Some((festa, ano));
    Some(felicitacao(festa, ano))
}

/// O que ele diz em cada festa. As que não têm voz gravada ficam só no balão.
fn felicitacao(festa: Roupa, ano: u16) -> (Fala, String) {
    let (fala, texto) = match festa {
        Roupa::Natal => (Fala::Natal, "Feliz Natal!\nUm abraço do seu pinguim. O gorro fica até o dia 27."),
        Roupa::Junina => (Fala::Junina, "Viva São João!\nOlha a cobra! É mentira. Hoje tem pamonha?"),
        Roupa::Aniversario => {
            (Fala::Parabens, "Feliz aniversário!\nHoje o dia é seu. Guarda um pedaço de bolo para mim?")
        }
        Roupa::AnoNovo => {
            let texto = format!("Feliz {ano}!\nPulei sete ondinhas na pia. Pedi menos bugs e mais peixe.");
            return (Fala::Nenhuma, texto);
        }
        Roupa::Carnaval => {
            (Fala::Nenhuma, "É Carnaval!\nMeu bloco é o Unidos do Gelo. Bebe água e volta na quarta!")
        }
        Roupa::Pascoa => {
            (Fala::Nenhuma, "Feliz Páscoa!\nA orelha é falsa, mas a fome de chocolate é de verdade.")
        }
        Roupa::Halloween => {
            (Fala::Abracadabra, "Feliz Halloween!\nAbracadabra! Doces ou travessuras? Aceito em peixe.")
        }
        Roupa::Programador => (
            Fala::Compilou,
            "Feliz Dia do Programador!\nÉ o dia 256 do ano. Se compilou, ninguém encosta em mais nada!",
        ),
    };
    (fala, texto.into())
}

/// A pessoa viu o balão, ou teve tempo para isso: agora, só no ano que vem.
pub fn viram() {
    let mut quadro = quadro();
    if let Some((festa, ano)) = quadro.no_balao.take() {
        *quadro.guardado.falada(festa) = Some(ano);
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
        Some(Roupa::AnoNovo) => Escolha::AnoNovo,
        Some(Roupa::Carnaval) => Escolha::Carnaval,
        Some(Roupa::Pascoa) => Escolha::Pascoa,
        Some(Roupa::Halloween) => Escolha::Halloween,
        Some(Roupa::Programador) => Escolha::Programador,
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
        let antes = quadro.guardado;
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
        assert_eq!(g.roupa(em(27, 12, 23)), Some(Roupa::Natal));
        assert_eq!(g.roupa(em(28, 12, 0)), Some(Roupa::AnoNovo));
        assert_eq!(g.roupa(em(2, 1, 23)), Some(Roupa::AnoNovo));
        assert_eq!(g.roupa(em(3, 1, 0)), None);
        assert_eq!(g.roupa(em(24, 10, 23)), None);
        assert_eq!(g.roupa(em(25, 10, 0)), Some(Roupa::Halloween));
        assert_eq!(g.roupa(em(31, 10, 23)), Some(Roupa::Halloween));
        assert_eq!(g.roupa(em(1, 11, 0)), None);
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
        *g.falada(Roupa::Aniversario) = Some(2026);
        assert_eq!(g.falta(em(25, 12, 9)), Some(Roupa::Natal));
        *g.falada(Roupa::Natal) = Some(2026);
        assert_eq!(g.falta(em(25, 12, 9)), None);
        assert_eq!(g.falta(Hoje { ano: 2027, ..em(25, 12, 9) }), Some(Roupa::Aniversario));
        assert_eq!(g.falta(em(23, 6, 20)), Some(Roupa::Junina));
    }

    /// O primeiro e o último dia em que ele usa a roupa no ano, sem buracos no meio.
    fn quando(roupa: Roupa, ano: u16) -> ((u8, u8), (u8, u8)) {
        let mut dias = Vec::new();
        for mes in 1..=12 {
            for dia in 1..=DIAS[mes as usize - 1] - u8::from(mes == 2 && !bissexto(ano)) {
                let hoje = Hoje { ano, mes, dia, hora: 12 };
                if Guardado::NOVO.roupa(hoje) == Some(roupa) {
                    dias.push((hoje.no_ano(), (dia, mes)));
                }
            }
        }
        assert!(dias.windows(2).all(|d| d[1].0 == d[0].0 + 1), "{roupa:?} em {ano}: {dias:?}");
        (dias[0].1, dias[dias.len() - 1].1)
    }

    #[test]
    fn acha_a_pascoa_e_o_carnaval() {
        // Ano, domingo de Páscoa e terça de Carnaval.
        for (ano, (dia, mes), terca) in [
            (2024, (31, 3), (13, 2)),
            (2025, (20, 4), (4, 3)),
            (2026, (5, 4), (17, 2)),
            (2027, (28, 3), (9, 2)),
            (2028, (16, 4), (29, 2)),
            (2030, (21, 4), (5, 3)),
            (2038, (25, 4), (9, 3)),
            (2285, (22, 3), (3, 2)),
        ] {
            assert_eq!(pascoa(ano), dia_do_ano(ano, mes, dia), "Páscoa de {ano}");
            assert_eq!(quando(Roupa::Pascoa, ano).1, (dia, mes), "Páscoa de {ano}");
            assert_eq!(pascoa(ano) - 47, dia_do_ano(ano, terca.1, terca.0), "Carnaval de {ano}");
        }
        assert_eq!(quando(Roupa::Pascoa, 2026), ((2, 4), (5, 4)));
        assert_eq!(quando(Roupa::Carnaval, 2026), ((13, 2), (18, 2)));
        assert_eq!(quando(Roupa::Carnaval, 2025), ((28, 2), (5, 3)));
        assert_eq!(quando(Roupa::Carnaval, 2028), ((25, 2), (1, 3)));
    }

    #[test]
    fn o_dia_do_programador_e_o_256() {
        assert_eq!(quando(Roupa::Programador, 2026), ((13, 9), (13, 9)));
        assert_eq!(quando(Roupa::Programador, 2028), ((12, 9), (12, 9)));
        assert_eq!(dia_do_ano(2026, 12, 31), 365);
        assert_eq!(dia_do_ano(2028, 12, 31), 366);
    }

    #[test]
    fn o_ano_novo_chega_uma_vez_so() {
        let mut g = Guardado::NOVO;
        let (vespera, dia_1) = (em(31, 12, 18), Hoje { ano: 2027, ..em(1, 1, 0) });
        assert_eq!(g.falta(em(31, 12, 17)), None);
        assert_eq!(g.falta(vespera), Some(Roupa::AnoNovo));
        assert_eq!(g.falta(dia_1), Some(Roupa::AnoNovo));
        assert_eq!((vespera.ano_da(Roupa::AnoNovo), dia_1.ano_da(Roupa::AnoNovo)), (2027, 2027));
        *g.falada(Roupa::AnoNovo) = Some(2027);
        assert_eq!((g.falta(vespera), g.falta(dia_1)), (None, None));
        assert_eq!(g.falta(Hoje { ano: 2027, ..vespera }), Some(Roupa::AnoNovo));
        assert!(felicitacao(Roupa::AnoNovo, 2027).1.starts_with("Feliz 2027!"));
    }

    #[test]
    fn fala_de_cada_festa_no_dia_dela() {
        let g = Guardado::NOVO;
        for (hoje, festa) in [
            (em(13, 2, 20), None),
            (em(14, 2, 9), Some(Roupa::Carnaval)),
            (em(17, 2, 9), Some(Roupa::Carnaval)),
            (em(18, 2, 9), None),
            (em(4, 4, 20), None),
            (em(5, 4, 9), Some(Roupa::Pascoa)),
            (em(13, 9, 9), Some(Roupa::Programador)),
            (em(30, 10, 20), None),
            (em(31, 10, 9), Some(Roupa::Halloween)),
        ] {
            assert_eq!(g.falta(hoje), festa, "{}/{}", hoje.dia, hoje.mes);
            let Some(festa) = festa else { continue };
            let mut g = g;
            *g.falada(festa) = Some(hoje.ano);
            assert_eq!(g.falta(hoje), None, "{festa:?} de novo");
            *g.falada(festa) = Some(hoje.ano - 1);
            assert_eq!(g.falta(hoje), Some(festa), "{festa:?} no ano seguinte");
        }
    }

    #[test]
    fn o_aniversario_ganha_de_qualquer_festa() {
        for (dia, mes) in [(31, 12), (1, 1), (14, 2), (5, 4), (24, 6), (13, 9), (31, 10), (25, 12)] {
            let g = Guardado { aniversario: Some(Aniversario { dia, mes }), ..Guardado::NOVO };
            assert_eq!(g.roupa(em(dia, mes, 20)), Some(Roupa::Aniversario));
            assert_eq!(g.falta(em(dia, mes, 20)), Some(Roupa::Aniversario));
        }
    }

    #[test]
    fn abre_o_que_ja_estava_guardado() {
        let antigo =
            r#"{"roupa":"natal","aniversario":{"dia":3,"mes":5},"natal":2025,"junina":null,"parabens":2026}"#;
        let lido: Guardado = serde_json::from_str(antigo).unwrap();
        let esperado = Guardado {
            roupa: Escolha::Natal,
            aniversario: Some(Aniversario { dia: 3, mes: 5 }),
            natal: Some(2025),
            parabens: Some(2026),
            ..Guardado::NOVO
        };
        assert_eq!(lido, esperado);
        for (escolha, nome) in [
            (Escolha::AnoNovo, "ano-novo"),
            (Escolha::Carnaval, "carnaval"),
            (Escolha::Pascoa, "pascoa"),
            (Escolha::Halloween, "halloween"),
            (Escolha::Programador, "programador"),
        ] {
            assert_eq!(serde_json::to_value(escolha).unwrap(), nome);
        }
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
