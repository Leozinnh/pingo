//! Que aviso dar agora, qual é o próximo e com que palavras. Só contas: a hora chega por
//! parâmetro e nada aqui fala com o Windows nem com o banco.
//!
//! As mesmas regras de repetição estão em `painel/src/listas/repeticao.ts`, que as desenha.

pub const MINUTO: i64 = 60_000;
const HORA: i64 = 60 * MINUTO;
const DIA: i64 = 24 * HORA;

/// Um compromisso de dia todo avisa a esta hora. É a mesma de `repeticao.ts`.
const HORA_DE_AVISAR: i64 = 9 * HORA;
/// Até aqui depois do começo, ainda é "agora".
const AINDA_AGORA: i64 = 5 * MINUTO;
/// O relógio do computador pode ser corrigido um pouco para trás sem os avisos se repetirem.
pub const AJUSTE_DO_RELOGIO: i64 = 5 * MINUTO;

/// Um dia do calendário, contado desde 01/01/1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data(i64);

impl Data {
    /// O dia, se ele existir: 31/02 não existe.
    pub fn nova(ano: i64, mes: i64, dia: i64) -> Option<Data> {
        if !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
            return None;
        }
        // Conta os anos a partir de março, para o dia a mais do ano bissexto ficar no fim.
        let ano_de_marco = if mes <= 2 { ano - 1 } else { ano };
        let ciclo = ano_de_marco.div_euclid(400);
        let ano_no_ciclo = ano_de_marco.rem_euclid(400);
        let dia_no_ano = (153 * ((mes + 9) % 12) + 2) / 5 + dia - 1;
        let dia_no_ciclo = ano_no_ciclo * 365 + ano_no_ciclo / 4 - ano_no_ciclo / 100 + dia_no_ano;
        let data = Data(ciclo * 146_097 + dia_no_ciclo - 719_468);
        (data.partes() == (ano, mes, dia)).then_some(data)
    }

    /// "AAAA-MM-DD".
    pub fn ler(texto: &str) -> Option<Data> {
        let mut partes = texto.split('-').map(|p| p.parse().ok());
        Data::nova(partes.next()??, partes.next()??, partes.next()??)
    }

    /// Ano, mês e dia.
    pub fn partes(self) -> (i64, i64, i64) {
        let dias = self.0 + 719_468;
        let ciclo = dias.div_euclid(146_097);
        let no_ciclo = dias.rem_euclid(146_097);
        let ano = (no_ciclo - no_ciclo / 1460 + no_ciclo / 36_524 - no_ciclo / 146_096) / 365;
        let no_ano = no_ciclo - (365 * ano + ano / 4 - ano / 100);
        let mes_de_marco = (5 * no_ano + 2) / 153;
        let dia = no_ano - (153 * mes_de_marco + 2) / 5 + 1;
        let mes = if mes_de_marco < 10 { mes_de_marco + 3 } else { mes_de_marco - 9 };
        (ano + ciclo * 400 + i64::from(mes <= 2), mes, dia)
    }

    /// De 0, no domingo, a 6, no sábado.
    pub fn semana(self) -> i64 {
        // 01/01/1970 foi uma quinta-feira.
        (self.0 + 4).rem_euclid(7)
    }

    pub fn mais(self, dias: i64) -> Data {
        Data(self.0 + dias)
    }

    /// O começo do dia, em milissegundos no relógio da parede.
    pub fn inicio(self) -> i64 {
        self.0 * DIA
    }
}

/// "HH:MM" em minutos desde a meia-noite.
pub fn ler_hora(texto: &str) -> Option<i64> {
    let (hora, minuto) = texto.split_once(':')?;
    let (hora, minuto) = (hora.parse::<i64>().ok()?, minuto.parse::<i64>().ok()?);
    ((0..24).contains(&hora) && (0..60).contains(&minuto)).then_some(hora * 60 + minuto)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repetir {
    Nunca,
    Semana,
    Mes,
    Ano,
}

impl Repetir {
    pub fn ler(nome: &str) -> Repetir {
        match nome {
            "semana" => Repetir::Semana,
            "mes" => Repetir::Mes,
            "ano" => Repetir::Ano,
            _ => Repetir::Nunca,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Compromisso {
    pub id: String,
    pub texto: String,
    /// O primeiro dia.
    pub dia: Data,
    /// Em minutos desde a meia-noite; `None` é o dia todo.
    pub hora: Option<i64>,
    pub repetir: Repetir,
    /// A soma de `ANTECEDENCIAS`.
    pub avisos: i64,
    /// Até quando já foi avisado, em milissegundos desde 1970 em Greenwich.
    pub avisado_ate: i64,
}

/// O número de cada aviso no banco, e quanto antes ele vem.
const ANTECEDENCIAS: [(i64, i64); 4] = [(1, 0), (2, 10 * MINUTO), (4, HORA), (8, DIA)];

/// Um instante, nos dois relógios de que as contas precisam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Agora {
    /// Milissegundos desde 1970 em Greenwich. Só anda para a frente, mesmo no horário de verão.
    pub utc: i64,
    /// Quanto o relógio da parede está adiante de Greenwich; no Brasil, atrás.
    pub fuso: i64,
}

impl Agora {
    /// Milissegundos no relógio da parede.
    pub fn local(self) -> i64 {
        self.utc + self.fuso
    }

    pub fn hoje(self) -> Data {
        Data(self.local().div_euclid(DIA))
    }
}

/// Uma vez de um compromisso que precisa de aviso.
#[derive(Clone, Debug, PartialEq)]
pub struct Pendente {
    pub id: String,
    texto: String,
    dia: Data,
    hora: Option<i64>,
}

impl Compromisso {
    /// A vez de número `n`, sempre contada do primeiro dia: depois de 28/02, o dia 31 volta a
    /// ser 31. Em mês mais curto, vale o último dia dele.
    fn vez(&self, n: i64) -> Data {
        let meses = match self.repetir {
            Repetir::Nunca => return self.dia,
            Repetir::Semana => return Data(self.dia.0 + n * 7),
            Repetir::Mes => n,
            Repetir::Ano => n * 12,
        };
        let (ano, mes, dia) = self.dia.partes();
        let meses = ano * 12 + mes - 1 + meses;
        let (ano, mes) = (meses.div_euclid(12), meses.rem_euclid(12) + 1);
        (28..=dia).rev().find_map(|d| Data::nova(ano, mes, d)).unwrap_or_else(|| {
            // Até o dia 28, todo mês tem.
            Data::nova(ano, mes, dia).unwrap_or(self.dia)
        })
    }

    /// Os dias em que ele acontece a partir deste, sem fim se ele se repete.
    fn vezes(&self, desde: Data) -> impl Iterator<Item = Data> {
        let (ano, mes, _) = self.dia.partes();
        let (ano_desde, mes_desde, _) = desde.partes();
        let pular = match self.repetir {
            Repetir::Nunca => 0,
            Repetir::Semana => (desde.0 - self.dia.0).div_euclid(7),
            Repetir::Mes => (ano_desde - ano) * 12 + mes_desde - mes,
            Repetir::Ano => ano_desde - ano,
        };
        let limite = if self.repetir == Repetir::Nunca { 1 } else { usize::MAX };
        // Uma vez antes da provável, por causa dos meses curtos.
        let inicio = (pular - 1).max(0);
        (inicio..).take(limite).map(|n| self.vez(n)).skip_while(move |dia| *dia < desde)
    }

    /// Quando avisar desta vez, no relógio da parede.
    fn avisos_de(&self, dia: Data) -> impl Iterator<Item = i64> {
        let (avisos, hora) = (self.avisos, self.hora);
        ANTECEDENCIAS.into_iter().filter_map(move |(numero, antes)| {
            let cabe = hora.is_some() || antes == 0 || antes == DIA;
            let quando = hora.map_or(HORA_DE_AVISAR, |h| h * MINUTO);
            (avisos & numero != 0 && cabe).then_some(dia.inicio() + quando - antes)
        })
    }
}

/// O que precisa de aviso agora, na ordem em que acontece, e daqui a quantos milissegundos vem o
/// próximo.
///
/// Um aviso perdido ainda vale enquanto o compromisso não passou, e até um dia depois dele.
pub fn conferir(compromissos: &[Compromisso], agora: Agora) -> (Vec<Pendente>, Option<i64>) {
    let mut pendentes = Vec::new();
    let mut proximo = None;
    for c in compromissos {
        for dia in c.vezes(Data(agora.hoje().0 - 1)) {
            let (mut perdido, mut falta) = (false, None);
            for quando in c.avisos_de(dia) {
                let daqui = quando - agora.local();
                if daqui > 0 {
                    falta = Some(falta.map_or(daqui, |f: i64| f.min(daqui)));
                } else if quando - agora.fuso > c.avisado_ate {
                    perdido = true;
                }
            }
            let pendente = Pendente { id: c.id.clone(), texto: c.texto.clone(), dia, hora: c.hora };
            if perdido && pendente.ainda_interessa(agora) {
                pendentes.push(pendente);
            }
            if let Some(falta) = falta {
                proximo = Some(proximo.map_or(falta, |p: i64| p.min(falta)));
                // Os das próximas vezes vêm depois deste.
                break;
            }
            if c.avisos_de(dia).next().is_none() {
                break;
            }
        }
    }
    pendentes.sort_by_key(|p| (p.comeca(), p.texto.clone()));
    (pendentes, proximo)
}

/// Anota nos compromissos o que já foi avisado.
pub fn anotar(compromissos: &mut [Compromisso], vistos: &[(String, i64)]) {
    for c in compromissos {
        for (_, ate) in vistos.iter().filter(|(id, _)| *id == c.id) {
            c.avisado_ate = c.avisado_ate.max(*ate);
        }
    }
}

/// Se o relógio esteve adiantado, o que foi anotado com ele calaria os avisos até lá. Passa a
/// valer de agora em diante; devolve o que precisa ser gravado.
pub fn corrigir(compromissos: &mut [Compromisso], agora: Agora) -> Vec<(String, i64)> {
    let adiantados = compromissos.iter_mut().filter(|c| c.avisado_ate > agora.utc + AJUSTE_DO_RELOGIO);
    adiantados
        .map(|c| {
            c.avisado_ate = agora.utc;
            (c.id.clone(), agora.utc)
        })
        .collect()
}

impl Pendente {
    /// No relógio da parede. O de dia todo vem antes dos que têm hora no mesmo dia.
    fn comeca(&self) -> i64 {
        self.dia.inicio() + self.hora.unwrap_or(0) * MINUTO
    }

    fn ainda_interessa(&self, agora: Agora) -> bool {
        match self.hora {
            Some(_) => agora.local() - self.comeca() < DIA,
            None => self.dia.0 >= agora.hoje().0 - 1,
        }
    }

    /// "Amanhã às 14h: dentista".
    fn frase(&self, agora: Agora) -> String {
        let hoje = agora.hoje();
        let dia = match self.dia.0 - hoje.0 {
            0 => "Hoje".into(),
            1 => "Amanhã".into(),
            -1 => "Ontem".into(),
            _ => {
                let (_, mes, dia) = self.dia.partes();
                format!("{dia:02}/{mes:02}")
            }
        };
        let nome = encurtar(&self.texto);
        let Some(hora) = self.hora else { return format!("{dia}: {nome}") };
        let hora = escrever_hora(hora);
        let falta = self.comeca() - agora.local();
        if falta < -AINDA_AGORA {
            return format!("Era {} às {hora}: {nome}", dia.to_lowercase());
        }
        // O aviso sai um instante depois da hora certa.
        match (falta + MINUTO / 2).div_euclid(MINUTO) {
            ..=0 => format!("Agora, às {hora}: {nome}"),
            1 => format!("Daqui a 1 minuto, às {hora}: {nome}"),
            minutos @ 2..60 => format!("Daqui a {minutos} minutos, às {hora}: {nome}"),
            60 => format!("Daqui a 1 hora, às {hora}: {nome}"),
            _ => format!("{dia} às {hora}: {nome}"),
        }
    }
}

/// O que o Pingo diz: um aviso, ou o resumo de vários. Vazio se nada mais interessa.
pub fn recado(pendentes: &[Pendente], agora: Agora) -> Option<String> {
    /// Mais que isto não cabe em um balão que se lê de relance.
    const LINHAS: usize = 3;
    let valem: Vec<&Pendente> = pendentes.iter().filter(|p| p.ainda_interessa(agora)).collect();
    match valem.as_slice() {
        [] => None,
        [um] => Some(um.frase(agora)),
        varios => {
            let mut linhas = vec![format!("Você tem {} avisos da agenda", varios.len())];
            linhas.extend(varios.iter().take(LINHAS).map(|p| p.frase(agora)));
            match varios.len() - LINHAS.min(varios.len()) {
                0 => {}
                1 => linhas.push("e mais 1".into()),
                resto => linhas.push(format!("e mais {resto}")),
            }
            Some(linhas.join("\n"))
        }
    }
}

/// Se tudo o que há para dizer é que chegou a hora, como em "me lembra em 20 minutos".
pub fn na_hora(pendentes: &[Pendente], agora: Agora) -> bool {
    let mut valem = pendentes.iter().filter(|p| p.ainda_interessa(agora)).peekable();
    valem.peek().is_some()
        && valem.all(|p| p.hora.is_some() && (p.comeca() - agora.local()).abs() <= AINDA_AGORA)
}

/// "14h" ou "9h30".
fn escrever_hora(minutos: i64) -> String {
    match minutos % 60 {
        0 => format!("{}h", minutos / 60),
        resto => format!("{}h{resto:02}", minutos / 60),
    }
}

/// Um nome muito comprido encheria a tela.
fn encurtar(texto: &str) -> String {
    const LETRAS: usize = 80;
    let texto = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if texto.chars().count() <= LETRAS {
        return texto;
    }
    let inicio: String = texto.chars().take(LETRAS - 1).collect();
    format!("{}…", inicio.trim_end())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Horário de Brasília.
    const FUSO: i64 = -3 * HORA;

    fn em(dia: &str, hora: &str) -> Agora {
        let local = Data::ler(dia).unwrap().inicio() + ler_hora(hora).unwrap() * MINUTO;
        Agora { utc: local - FUSO, fuso: FUSO }
    }

    /// Marcado muito antes, sem nenhum aviso dado.
    fn novo(texto: &str, dia: &str, hora: &str, repetir: Repetir, avisos: i64) -> Compromisso {
        Compromisso {
            id: texto.into(),
            texto: texto.into(),
            dia: Data::ler(dia).unwrap(),
            hora: ler_hora(hora),
            repetir,
            avisos,
            avisado_ate: 0,
        }
    }

    fn dentista() -> Compromisso {
        novo("dentista", "2026-12-25", "14:00", Repetir::Nunca, 8 | 4)
    }

    fn diz(c: &Compromisso, agora: Agora) -> Option<String> {
        recado(&conferir(std::slice::from_ref(c), agora).0, agora)
    }

    fn dias(c: &Compromisso, desde: &str, quantos: usize) -> Vec<String> {
        let escrever = |d: Data| {
            let (ano, mes, dia) = d.partes();
            format!("{ano}-{mes:02}-{dia:02}")
        };
        c.vezes(Data::ler(desde).unwrap()).take(quantos).map(escrever).collect()
    }

    #[test]
    fn calendario_vai_e_volta_e_recusa_dia_que_nao_existe() {
        assert_eq!(Data::nova(1970, 1, 1), Some(Data(0)));
        assert_eq!(Data::ler("2026-12-31").unwrap().inicio(), 1_798_675_200_000);
        for dias in -200_000..200_000 {
            let (ano, mes, dia) = Data(dias).partes();
            assert_eq!(Data::nova(ano, mes, dia), Some(Data(dias)));
        }
        for ruim in ["2026-02-29", "2100-02-29", "2026-04-31", "2026-13-01", "2026-00-10", "2026-01", "x"] {
            assert_eq!(Data::ler(ruim), None, "{ruim}");
        }
        assert!(Data::ler("2028-02-29").is_some());
        assert_eq!((ler_hora("23:59"), ler_hora("24:00"), ler_hora("9")), (Some(1439), None, None));
    }

    #[test]
    fn repete_em_mes_curto_ano_comum_e_virada_de_ano() {
        let mes = novo("x", "2026-10-31", "", Repetir::Mes, 8);
        assert_eq!(
            dias(&mes, "2026-11-01", 6),
            ["2026-11-30", "2026-12-31", "2027-01-31", "2027-02-28", "2027-03-31", "2027-04-30"]
        );
        let ano = novo("x", "2024-02-29", "", Repetir::Ano, 8);
        assert_eq!(dias(&ano, "2025-01-01", 4), ["2025-02-28", "2026-02-28", "2027-02-28", "2028-02-29"]);
        let semana = novo("x", "2026-12-28", "", Repetir::Semana, 8);
        assert_eq!(dias(&semana, "2026-12-29", 2), ["2027-01-04", "2027-01-11"]);
        assert_eq!(dias(&semana, "2026-01-01", 1), ["2026-12-28"]);
        let nunca = novo("x", "2026-12-28", "", Repetir::Nunca, 8);
        assert!(dias(&nunca, "2026-12-29", 5).is_empty());
        assert_eq!(dias(&nunca, "2026-12-28", 5), ["2026-12-28"]);
    }

    #[test]
    fn avisa_um_dia_antes_uma_hora_antes_e_so_uma_vez() {
        let mut c = dentista();
        let (nada, falta) = conferir(std::slice::from_ref(&c), em("2026-12-24", "13:50"));
        assert_eq!((nada.len(), falta), (0, Some(10 * MINUTO)));
        let agora = em("2026-12-24", "14:00");
        assert_eq!(diz(&c, agora).unwrap(), "Amanhã às 14h: dentista");
        // O próximo é o de uma hora antes, no dia seguinte.
        assert_eq!(conferir(std::slice::from_ref(&c), agora).1, Some(23 * HORA));
        c.avisado_ate = agora.utc;
        assert_eq!(diz(&c, agora), None);
        assert_eq!(diz(&c, em("2026-12-25", "12:59")), None);
        assert_eq!(diz(&c, em("2026-12-25", "13:00")).unwrap(), "Daqui a 1 hora, às 14h: dentista");
        c.avisado_ate = em("2026-12-25", "13:00").utc;
        assert_eq!(conferir(&[c], em("2026-12-25", "13:01")), (vec![], None));
    }

    #[test]
    fn dia_todo_avisa_as_nove() {
        let c = novo("Virada do ano", "2026-12-31", "", Repetir::Nunca, 8 | 1);
        assert_eq!(diz(&c, em("2026-12-30", "08:59")), None);
        assert_eq!(diz(&c, em("2026-12-30", "09:00")).unwrap(), "Amanhã: Virada do ano");
        assert_eq!(diz(&c, em("2026-12-31", "20:00")).unwrap(), "Hoje: Virada do ano");
        // Sem hora marcada, "uma hora antes" não quer dizer nada.
        let c = novo("x", "2026-12-31", "", Repetir::Nunca, 4 | 2);
        assert_eq!(conferir(&[c], em("2026-12-30", "09:00")), (vec![], None));
    }

    #[test]
    fn perdido_com_o_computador_desligado_vale_ate_um_dia_depois() {
        let c = dentista();
        assert_eq!(diz(&c, em("2026-12-25", "08:00")).unwrap(), "Hoje às 14h: dentista");
        assert_eq!(diz(&c, em("2026-12-25", "13:35")).unwrap(), "Daqui a 25 minutos, às 14h: dentista");
        assert_eq!(diz(&c, em("2026-12-25", "14:03")).unwrap(), "Agora, às 14h: dentista");
        assert_eq!(diz(&c, em("2026-12-25", "18:00")).unwrap(), "Era hoje às 14h: dentista");
        assert_eq!(diz(&c, em("2026-12-26", "13:59")).unwrap(), "Era ontem às 14h: dentista");
        assert_eq!(diz(&c, em("2026-12-26", "14:00")), None);
        let dia_todo = novo("Natal", "2026-12-25", "", Repetir::Nunca, 8);
        assert_eq!(diz(&dia_todo, em("2026-12-26", "23:59")).unwrap(), "Ontem: Natal");
        assert_eq!(diz(&dia_todo, em("2026-12-27", "00:00")), None);
    }

    #[test]
    fn marcado_ja_dentro_do_prazo_so_ouve_o_que_ainda_vem() {
        // Marcado às 15h da véspera: o aviso de um dia antes já tinha passado.
        let c = Compromisso { avisado_ate: em("2026-12-24", "15:00").utc, ..dentista() };
        assert_eq!(conferir(std::slice::from_ref(&c), em("2026-12-24", "15:00")), (vec![], Some(22 * HORA)));
        assert!(diz(&c, em("2026-12-25", "13:00")).is_some());
        // Marcado com atraso, para algo que já foi: silêncio.
        let c = Compromisso { avisado_ate: em("2026-12-25", "15:00").utc, ..dentista() };
        assert_eq!(conferir(&[c], em("2026-12-25", "15:00")), (vec![], None));
    }

    #[test]
    fn o_que_se_repete_avisa_de_novo_na_proxima_vez() {
        let mut c = novo("academia", "2026-12-04", "19:00", Repetir::Semana, 8 | 4);
        c.avisado_ate = em("2026-12-25", "18:00").utc;
        assert_eq!(conferir(std::slice::from_ref(&c), em("2026-12-25", "19:00")).1, Some(6 * DIA));
        assert_eq!(diz(&c, em("2026-12-31", "19:00")).unwrap(), "Amanhã às 19h: academia");
        // Dois meses desligado: só a vez mais próxima interessa.
        let agora = em("2027-03-04", "20:00");
        assert_eq!(diz(&c, agora).unwrap(), "Amanhã às 19h: academia");
        let aniversario = novo("mãe", "2024-02-29", "", Repetir::Ano, 8);
        assert_eq!(diz(&aniversario, em("2027-02-27", "09:00")).unwrap(), "Amanhã: mãe");
        assert_eq!(diz(&aniversario, em("2028-02-28", "09:00")).unwrap(), "Amanhã: mãe");
        // Virada de ano no aviso.
        let c = novo("viagem", "2027-01-01", "00:30", Repetir::Nunca, 4);
        assert_eq!(diz(&c, em("2026-12-31", "23:30")).unwrap(), "Daqui a 1 hora, às 0h30: viagem");
    }

    #[test]
    fn relogio_mudado_nao_perde_nem_repete_avisos() {
        // O relógio estava um ano adiantado quando ele foi marcado.
        let mut errado = [Compromisso { avisado_ate: em("2027-12-01", "10:00").utc, ..dentista() }];
        let agora = em("2026-12-25", "12:00");
        assert_eq!(corrigir(&mut errado, agora), [("dentista".into(), agora.utc)]);
        assert_eq!(corrigir(&mut errado, agora), []);
        assert_eq!(conferir(&errado, agora).1, Some(HORA));
        assert!(diz(&errado[0], em("2026-12-25", "13:00")).is_some());
        // Avisou às 13h e o horário de verão acabou: na parede são 12h outra vez.
        let as_13 = em("2026-12-25", "13:00");
        let c = Compromisso { avisado_ate: as_13.utc, ..dentista() };
        let atrasado = Agora { utc: as_13.utc + 30 * MINUTO, fuso: FUSO - HORA };
        assert_eq!(diz(&c, atrasado), None);
        // Uma correção de segundos não faz avisar de novo.
        let mut c = [dentista()];
        anotar(&mut c, &[("dentista".into(), as_13.utc + 2_000), ("outro".into(), i64::MAX)]);
        assert_eq!(corrigir(&mut c, as_13), []);
        assert_eq!(diz(&c[0], as_13), None);
    }

    #[test]
    fn varios_viram_um_resumo() {
        let agora = em("2026-12-25", "08:00");
        let mut todos: Vec<_> = (1..=5)
            .map(|n| novo(&format!("reunião {n}"), "2026-12-25", &format!("1{n}:30"), Repetir::Nunca, 8))
            .collect();
        todos.reverse();
        todos.push(novo("Natal", "2026-12-25", "", Repetir::Nunca, 8));
        let (pendentes, _) = conferir(&todos, agora);
        assert_eq!(
            recado(&pendentes, agora).unwrap(),
            "Você tem 6 avisos da agenda\nHoje: Natal\nHoje às 11h30: reunião 1\nHoje às 12h30: reunião 2\ne mais 3"
        );
        assert_eq!(recado(&pendentes[..2], agora).unwrap().lines().count(), 3);
        // Guardado enquanto o Pingo estava escondido: fala do que ainda interessa.
        assert_eq!(recado(&pendentes, em("2026-12-28", "08:00")), None);
        assert!(recado(&pendentes, em("2026-12-25", "20:00")).unwrap().contains("Era hoje às 11h30"));
        let longo = novo(&"palavra ".repeat(60), "2026-12-25", "", Repetir::Nunca, 8);
        assert!(diz(&longo, agora).unwrap().chars().count() < 90);
    }
}
