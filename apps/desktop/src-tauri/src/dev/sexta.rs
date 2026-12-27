//! Deploy na sexta-feira. O Pingo não impede nada: só entra em pânico, bem alto.

use std::time::Duration;

use crate::agenda::{self, contas::Agora};
use crate::ausencia::{Dizeres, Estilo, Luz, Turma};
use crate::mascote::{Anim, Controle};
use crate::voz::Fala;

use super::surto;

/// Um deploy costuma ter várias partes: todas contam como um susto só.
const FOLEGO: Duration = Duration::from_secs(4 * 60);
/// Para o relógio de quem ficou esperando para ver se quebrou.
const DEPOIS: Duration = Duration::from_secs(25 * 60);

static ESTILO: Estilo = Estilo {
    fundo: [34, 4, 10],
    forte: [232, 28, 44],
    faixa: [255, 204, 0],
    luz: Luz::Sirenes,
    turma: Turma::Correndo,
    cantos: Some(Anim::Incendio),
    caindo: &[],
    confete: false,
};

/// O dia da semana, com o domingo em 0, e a hora e o minuto na parede.
pub(super) fn relogio(agora: Agora) -> (i64, i64, i64) {
    let minutos = agora.local().div_euclid(60_000).rem_euclid(1440);
    (agora.hoje().semana(), minutos / 60, minutos % 60)
}

pub fn e_sexta() -> bool {
    relogio(agenda::agora()).0 == 5
}

/// A pessoa mandou um deploy agora. `false` se não é sexta ou se o susto deste já passou.
pub fn deploy(pingo: Controle, nome: &str) -> bool {
    if !e_sexta() || !surto::tomar_folego(FOLEGO) {
        return false;
    }
    let nome = nome.to_string();
    std::thread::spawn(move || {
        encenar(pingo, Some(&nome));
        std::thread::sleep(DEPOIS);
        pingo.atuar(Anim::Lupa, 0.0);
        pingo.responder(
            "Já faz 25 minutos do deploy de sexta. Ainda está no ar? Olhei os logs três vezes. Estou suando."
                .into(),
        );
    });
    true
}

/// A pessoa abriu um PR agora. Na sexta, um susto mais leve que o do deploy: ninguém revisa hoje.
pub fn pr(pingo: Controle, nome: &str) -> bool {
    if !e_sexta() || !surto::tomar_folego(FOLEGO) {
        return false;
    }
    let nome = nome.to_string();
    std::thread::spawn(move || {
        let dizeres = dizeres_pr(&nome, relogio(agenda::agora()));
        surto::encenar(pingo, &dizeres, Fala::Sexta, Anim::Incendio);
        pingo.responder(
            "PR aberto na SEXTA. Quem revisa isso hoje? Vai dormir aberto até segunda. Eu avisei."
                .into(),
        );
    });
    true
}

/// O show, também para mostrar aos amigos em qualquer dia.
pub fn encenar(pingo: Controle, nome: Option<&str>) {
    let agora = relogio(agenda::agora());
    let dizeres = dizeres(nome, agora);
    surto::encenar(pingo, &dizeres, Fala::Sexta, Anim::Incendio);
    let fim = match nome {
        Some(_) => {
            "Você fez deploy na SEXTA. Está feito. Ninguém encosta em mais nada até segunda. Vou dormir com o notebook ligado."
        }
        None => "Era só um ensaio. Mas eu falei sério: na sexta, deploy NÃO!",
    };
    pingo.responder(fim.into());
}

pub fn dizeres(nome: Option<&str>, (dia, hora, minuto): (i64, i64, i64)) -> Dizeres {
    let mut frases = Vec::new();
    match nome {
        Some(nome) => {
            let nome: String = nome.chars().take(40).collect();
            frases.push(format!("VOCÊ RODOU \u{201c}{nome}\u{201d}"));
        }
        None => frases.push("ALGUÉM FALOU EM DEPLOY".to_string()),
    }
    frases.push("NUMA SEXTA-FEIRA!!!".into());
    if dia == 5 && hora >= 12 {
        frases.push(format!("ÀS {hora}:{minuto:02} DA TARDE!"));
    }
    for frase in [
        "CADÊ O ROLLBACK?!",
        "QUEM VAI ATENDER NO SÁBADO?",
        "ADEUS, CHURRASCO…",
        "\u{201c}MAS NA MINHA MÁQUINA FUNCIONA\u{201d}",
        "AGORA É REZAR.",
    ] {
        frases.push(frase.into());
    }
    Dizeres {
        estilo: &ESTILO,
        titulo: "HOJE É SEXTA!".into(),
        frases,
        faixa: "  NÃO FAÇA DEPLOY NA SEXTA   •   PERIGO   •".into(),
    }
}

/// O surto para um PR aberto na sexta: o mesmo estilo, outra ladainha.
fn dizeres_pr(nome: &str, (dia, hora, minuto): (i64, i64, i64)) -> Dizeres {
    let nome: String = nome.chars().take(40).collect();
    let mut frases = vec![format!("VOCÊ ABRIU \u{201c}{nome}\u{201d}"), "NUMA SEXTA-FEIRA!!!".into()];
    if dia == 5 && hora >= 12 {
        frases.push(format!("ÀS {hora}:{minuto:02} DA TARDE!"));
    }
    for frase in [
        "QUEM VAI REVISAR HOJE?",
        "VAI FICAR PARADO ATÉ SEGUNDA…",
        "NINGUÉM APROVA SEXTA À TARDE.",
        "DEIXA PRA SEGUNDA, VAI.",
    ] {
        frases.push(frase.into());
    }
    Dizeres {
        estilo: &ESTILO,
        titulo: "PR NA SEXTA?!".into(),
        frases,
        faixa: "  PR DE SEXTA DORME ATÉ SEGUNDA   •   SEM REVISÃO   •".into(),
    }
}

/// O que ele responde para "posso fazer deploy?".
pub fn conselho(agora: Agora) -> &'static str {
    match relogio(agora) {
        (5, _, _) => "Hoje é SEXTA. A resposta é NÃO. Nem pense. Feche o terminal devagar.",
        (4, hora, _) if hora >= 17 => {
            "É quinta no fim do dia. Tecnicamente pode… mas amanhã é sexta. Eu esperaria."
        }
        (0 | 6, _, _) => "É fim de semana! Quem faz deploy no fim de semana? Vá descansar.",
        (_, hora, _) if hora >= 17 => {
            "Já passou das 17h. Se quebrar, é você quem fica. Amanhã cedo é melhor."
        }
        (1, _, _) => "Pode! Segunda é o melhor dia: a semana inteira para consertar.",
        _ => "Pode! Mas rode os testes antes e deixe o rollback pronto.",
    }
}

/// Como acabou o deploy de sexta.
pub fn acabou(certo: bool) -> &'static str {
    if certo {
        "O deploy subiu. Na SEXTA. Ninguém respira perto do servidor até segunda."
    } else {
        "O deploy QUEBROU. Na SEXTA. Eu avisei. Eu gritei. Eu corri em círculos."
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn em(texto: &str, hora: i64) -> Agora {
        let dia = agenda::contas::Data::ler(texto).unwrap().inicio();
        // No fuso do Brasil: a parede está três horas atrás de Greenwich.
        let fuso = -3 * 3_600_000;
        Agora { utc: dia + hora * 3_600_000 - fuso, fuso }
    }

    #[test]
    fn sabe_que_dia_e_no_relogio_da_parede() {
        assert_eq!(relogio(em("2026-12-25", 17)), (5, 17, 0));
        // Sexta às 23h já é sábado em Greenwich, mas aqui ainda é sexta.
        assert_eq!(relogio(em("2026-12-25", 23)).0, 5);
        assert_eq!(relogio(em("2026-12-27", 0)).0, 0);
    }

    #[test]
    fn so_na_sexta_e_um_nao_redondo() {
        assert!(conselho(em("2026-12-25", 9)).contains("NÃO"));
        assert!(conselho(em("2026-12-28", 9)).starts_with("Pode"));
        assert!(conselho(em("2026-12-29", 17)).contains("17h"));
        assert!(conselho(em("2026-12-26", 9)).contains("fim de semana"));
    }

    #[test]
    fn diz_o_que_foi_rodado_e_a_hora() {
        let d = dizeres(Some("git push origin main"), (5, 17, 5));
        assert_eq!(d.titulo, "HOJE É SEXTA!");
        assert!(d.frases[0].contains("git push origin main"));
        assert!(d.frases.contains(&"ÀS 17:05 DA TARDE!".to_string()));
        assert!(!dizeres(None, (2, 17, 5)).frases.iter().any(|f| f.starts_with("ÀS")));
    }

    #[test]
    fn o_pr_de_sexta_tem_seu_proprio_susto() {
        let d = dizeres_pr("gh pr create", (5, 16, 30));
        assert_eq!(d.titulo, "PR NA SEXTA?!");
        assert!(d.frases[0].contains("gh pr create"));
        assert!(d.frases.iter().any(|f| f.contains("REVISAR")));
        assert!(d.frases.contains(&"ÀS 16:30 DA TARDE!".to_string()));
    }
}
