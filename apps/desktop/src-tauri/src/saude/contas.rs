//! Quando avisar que o computador está no limite, e com que palavras.

/// Do que se mede. Os discos vão pela letra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assunto {
    /// De 0 a 1, assim como o disco e o processador.
    Memoria,
    /// Quanto do tempo ele passa trabalhando, como no Gerenciador de Tarefas.
    Disco(char),
    Processador,
    /// GB livres.
    Espaco(char),
}

/// Passou disto, avisa.
const CHEIO: f64 = 0.90;
/// Só abaixo disto é que passou o aperto.
const FOLGA: f64 = 0.80;
/// Com menos GB que isto, avisa.
const POUCO: f64 = 2.0;
const BASTANTE: f64 = 2.5;
/// A média do uso segue o que foi medido neste tempo, em segundos. Indo do repouso ao máximo, o
/// aviso vem uns 45 segundos depois: abrir um programa não conta.
const MEDIA: f64 = 20.0;
/// Segundos até avisar do mesmo assunto, se ele melhorou e piorou outra vez.
const DE_NOVO: f64 = 30.0 * 60.0;
/// E se não melhorou.
const LEMBRETE: f64 = 3.0 * 60.0 * 60.0;
/// Ao ligar o computador ou voltar da suspensão, ele fica no limite por um tempo mesmo.
const CARENCIA: f64 = 180.0;
/// Mais que isto entre duas medidas, em segundos: o computador estava suspenso.
const SUSPENSO: f64 = 60.0;

struct Medidor {
    assunto: Assunto,
    /// A média do uso, ou o espaço livre.
    valor: f64,
    /// Está no limite e ninguém sabe.
    pendente: bool,
    /// Há quantos segundos foi avisado, se foi.
    avisado: Option<f64>,
}

pub struct Vigia {
    medidores: Vec<Medidor>,
    ligado_ha: f64,
    /// Os que estão no balão.
    no_balao: Vec<Assunto>,
}

impl Vigia {
    pub const fn novo() -> Vigia {
        Vigia { medidores: Vec::new(), ligado_ha: 0.0, no_balao: Vec::new() }
    }

    /// Foi desligado: ao ligar de novo, começa do zero.
    pub fn esquecer(&mut self) {
        *self = Vigia::novo();
    }

    /// O que foi medido agora, `dt` segundos depois da última vez.
    pub fn mediu(&mut self, medidas: &[(Assunto, f64)], dt: f64) {
        if dt > SUSPENSO {
            self.ligado_ha = 0.0;
        }
        self.ligado_ha += dt.min(SUSPENSO);
        // Um disco que saiu do computador não tem mais o que avisar.
        self.medidores.retain(|m| medidas.iter().any(|(assunto, _)| *assunto == m.assunto));
        for &(assunto, agora) in medidas {
            let i = self.medidores.iter().position(|m| m.assunto == assunto).unwrap_or_else(|| {
                self.medidores.push(Medidor { assunto, valor: agora, pendente: false, avisado: None });
                self.medidores.len() - 1
            });
            self.medidores[i].mediu(agora, dt, self.ligado_ha < CARENCIA);
        }
    }

    /// O que dizer, com tudo o que está no limite em um balão só.
    pub fn recado(&mut self) -> Option<String> {
        let pendentes: Vec<_> = self.medidores.iter().filter(|m| m.pendente).collect();
        let espaco: Vec<_> = pendentes.iter().copied().filter(|m| m.assunto.espaco()).collect();
        // Espaço se resolve em outro lugar, então vai em um balão só dele.
        let falar = if espaco.is_empty() { pendentes } else { espaco };
        let texto = texto(&falar)?;
        self.no_balao = falar.iter().map(|m| m.assunto).collect();
        Some(texto)
    }

    pub fn viram(&mut self) {
        for assunto in std::mem::take(&mut self.no_balao) {
            if let Some(m) = self.medidores.iter_mut().find(|m| m.assunto == assunto) {
                (m.pendente, m.avisado) = (false, Some(0.0));
            }
        }
    }

    /// O balão é sobre o espaço em disco?
    pub fn falta_espaco(&self) -> bool {
        self.no_balao.iter().any(|a| a.espaco())
    }
}

impl Assunto {
    fn espaco(self) -> bool {
        matches!(self, Assunto::Espaco(_))
    }
}

impl Medidor {
    fn mediu(&mut self, agora: f64, dt: f64, carencia: bool) {
        let (apertado, folgado) = if self.assunto.espaco() {
            self.valor = agora;
            (agora < POUCO, agora >= BASTANTE)
        } else {
            self.valor += (agora - self.valor) * (1.0 - (-dt / MEDIA).exp());
            (self.valor > CHEIO, self.valor < FOLGA)
        };
        if let Some(ha) = &mut self.avisado {
            *ha += dt;
            let espera = if folgado { DE_NOVO } else { LEMBRETE };
            if *ha >= espera {
                self.avisado = None;
            }
        }
        if folgado {
            self.pendente = false;
        } else if apertado && self.avisado.is_none() && (!carencia || self.assunto.espaco()) {
            self.pendente = true;
        }
    }
}

fn texto(falar: &[&Medidor]) -> Option<String> {
    let porcento = |m: &Medidor| format!("{}%", (m.valor * 100.0).round());
    Some(match falar {
        [] => return None,
        [m] => match m.assunto {
            Assunto::Memoria => format!(
                "A memória do computador está em {}! Fechar uns programas ou abas ajuda. Clique em mim para ver quem é.",
                porcento(m)
            ),
            Assunto::Disco(letra) => format!(
                "O disco {letra}: está em {} de uso, sem parar. Clique em mim para ver qual programa é.",
                porcento(m)
            ),
            Assunto::Processador => format!(
                "O processador está em {}! Se não é você, é algum programa. Clique em mim para ver qual.",
                porcento(m)
            ),
            Assunto::Espaco(letra) => format!(
                "O disco {letra}: só tem {} livres! Clique em mim para ver o que dá para apagar.",
                espaco(m.valor)
            ),
        },
        varios if varios.iter().all(|m| m.assunto.espaco()) => {
            let quais: Vec<_> =
                varios.iter().map(|m| format!("{} com {}", nome(m), espaco(m.valor))).collect();
            format!("Pouco espaço livre: {}. Clique em mim para ver o que dá para apagar.", juntar(&quais))
        }
        varios => {
            let quais: Vec<_> = varios.iter().map(|m| format!("{} em {}", nome(m), porcento(m))).collect();
            format!("O computador está no limite: {}. Clique em mim para ver o motivo.", juntar(&quais))
        }
    })
}

fn nome(m: &Medidor) -> String {
    match m.assunto {
        Assunto::Memoria => "memória".into(),
        Assunto::Processador => "processador".into(),
        Assunto::Disco(letra) | Assunto::Espaco(letra) => format!("disco {letra}:"),
    }
}

/// Arredonda para baixo: com 1,99 GB, dizer "2 GB" pareceria engano.
pub fn espaco(gb: f64) -> String {
    if gb < 1.0 {
        return format!("{} MB", (gb * 1024.0).floor());
    }
    if gb >= 100.0 {
        return format!("{} GB", gb.floor());
    }
    format!("{:.1} GB", (gb * 10.0).floor() / 10.0).replace('.', ",")
}

fn juntar(partes: &[String]) -> String {
    match partes {
        [comeco @ .., fim] if !comeco.is_empty() => format!("{} e {fim}", comeco.join(", ")),
        _ => partes.concat(),
    }
}

#[cfg(test)]
mod testes {
    use super::Assunto::*;
    use super::*;

    const DT: f64 = 5.0;

    /// Um computador folgado, com a carência já cumprida.
    fn ligado() -> Vigia {
        let mut v = Vigia::novo();
        medir(&mut v, &[(Memoria, 0.5), (Processador, 0.1)], CARENCIA);
        v
    }

    fn medir(v: &mut Vigia, medidas: &[(Assunto, f64)], segundos: f64) {
        for _ in 0..(segundos / DT) as usize {
            v.mediu(medidas, DT);
        }
    }

    #[test]
    fn avisa_so_quando_passa_de_90_por_um_tempo() {
        for assunto in [Memoria, Processador] {
            let mut v = ligado();
            medir(&mut v, &[(assunto, 1.0)], 15.0);
            assert_eq!(v.recado(), None, "um pico não conta");
            medir(&mut v, &[(assunto, 1.0)], 60.0);
            assert!(v.recado().is_some());
        }
        let mut v = ligado();
        medir(&mut v, &[(Memoria, 0.89)], 3600.0);
        assert_eq!(v.recado(), None);
        medir(&mut v, &[(Memoria, 0.92)], 120.0);
        assert!(v.recado().unwrap().contains("92%"));
    }

    #[test]
    fn nao_repete_enquanto_nao_fizer_sentido() {
        let mut v = ligado();
        let (cheia, vazia) = ([(Memoria, 0.95)], [(Memoria, 0.4)]);
        medir(&mut v, &cheia, 120.0);
        assert!(v.recado().is_some());
        v.viram();
        medir(&mut v, &cheia, LEMBRETE - 60.0);
        assert_eq!(v.recado(), None, "já avisou");
        medir(&mut v, &cheia, 120.0);
        assert!(v.recado().is_some(), "depois de horas, lembra");
        v.viram();
        // Melhorou e piorou: só avisa depois da meia hora.
        medir(&mut v, &vazia, 300.0);
        medir(&mut v, &cheia, 300.0);
        assert_eq!(v.recado(), None);
        medir(&mut v, &vazia, DE_NOVO);
        medir(&mut v, &cheia, 300.0);
        assert!(v.recado().is_some());
    }

    #[test]
    fn se_o_aperto_passou_antes_de_falar_nao_fala() {
        let mut v = ligado();
        medir(&mut v, &[(Processador, 1.0)], 120.0);
        assert!(v.recado().is_some());
        medir(&mut v, &[(Processador, 0.1)], 60.0);
        assert_eq!(v.recado(), None);
    }

    #[test]
    fn ao_ligar_e_ao_voltar_da_suspensao_espera() {
        let mut v = Vigia::novo();
        medir(&mut v, &[(Processador, 1.0)], CARENCIA - DT);
        assert_eq!(v.recado(), None);
        medir(&mut v, &[(Processador, 1.0)], 10.0);
        assert!(v.recado().is_some());

        let mut v = ligado();
        v.mediu(&[(Processador, 1.0)], 8.0 * 3600.0);
        medir(&mut v, &[(Processador, 1.0)], 90.0);
        assert_eq!(v.recado(), None);
    }

    #[test]
    fn pouco_espaco_avisa_na_hora_e_no_seu_proprio_balao() {
        let mut v = Vigia::novo();
        v.mediu(&[(Espaco('C'), 2.01), (Espaco('D'), 50.0)], DT);
        assert_eq!(v.recado(), None);
        v.mediu(&[(Espaco('C'), 1.99), (Espaco('D'), 50.0)], DT);
        assert!(v.recado().unwrap().starts_with("O disco C: só tem 1,9 GB livres"));
        assert!(v.falta_espaco());

        medir(&mut v, &[(Espaco('C'), 0.5), (Espaco('D'), 1.0), (Memoria, 0.97)], CARENCIA + 60.0);
        assert!(v.recado().unwrap().contains("disco C: com 512 MB e disco D: com 1,0 GB"));
        v.viram();
        assert!(v.recado().unwrap().contains("memória"), "o outro vem depois");
        assert!(!v.falta_espaco());
    }

    #[test]
    fn junta_o_que_estiver_no_limite() {
        let mut v = ligado();
        medir(&mut v, &[(Memoria, 1.0), (Processador, 1.0), (Disco('C'), 1.0)], 300.0);
        let texto = v.recado().unwrap();
        assert!(texto.contains("memória em 100%, processador em 100% e disco C: em 100%"), "{texto}");
        v.viram();
        assert_eq!(v.recado(), None);
    }

    #[test]
    fn disco_que_saiu_do_computador_nao_avisa() {
        let mut v = Vigia::novo();
        v.mediu(&[(Espaco('E'), 0.1)], DT);
        assert!(v.recado().is_some());
        v.mediu(&[(Memoria, 0.5)], DT);
        assert_eq!(v.recado(), None);
        v.viram();
    }
}
