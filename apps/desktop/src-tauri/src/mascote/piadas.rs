//! O que o Pingo fala quando está brincando.

use super::estado::Acaso;

pub const OI: &str = "Oba! De vez em quando eu apronto alguma. Para me soltar, é só mexer o mouse com força.";

/// Depois de devolver o ponteiro.
pub const PONTEIRO: [&str; 4] = [
    "Pronto, devolvi! Ponteiro pesado, hein?",
    "Obrigado pela carona!",
    "Eu só queria ver a vista daqui de cima.",
    "Testado e aprovado: esse ponteiro aguenta um pinguim.",
];

/// Quando o usuário se solta.
pub const SOLTOU: [&str; 4] = [
    "Tá bom, tá bom, soltei!",
    "Opa! Que braço forte.",
    "Ei, eu estava usando!",
    "Já entendi: hora de trabalhar.",
];

/// Depois de tentar levar uma janela.
pub const JANELA: [&str; 5] = [
    "Ufa! Quantas abas tem aí dentro?",
    "Quase! Só faltou... tudo.",
    "Essa janela está pregada na parede?",
    "Deixei onde estava. Melhor não mexer no que funciona.",
    "Amanhã eu volto com um amigo mais forte.",
];

const PIADAS: [&str; 44] = [
    "Por que o programador usa óculos? Porque ele não C#.",
    "Existem 10 tipos de pessoas: as que entendem binário e as que não entendem.",
    "Na minha máquina funciona. Quer levar a minha máquina?",
    "Não é defeito. É uma função que ainda não se apresentou.",
    "Um byte entra no bar todo abatido. “Que foi?” “Acho que estou com um bit virado.”",
    "O que o pinguim programador faz antes do lançamento? Congela a versão.",
    "Eu não travo, eu congelo. Sou pinguim, é outra coisa.",
    "Qual é o prato preferido do programador? Espaguete. De código.",
    "Por que o pinguim não guarda nada na nuvem? Porque ele não voa até lá.",
    "Traje social eu já tenho de nascença. Só falta essa reunião virar um e-mail.",
    "Quem escreveu este código horrível? Ah. Fui eu, semana passada.",
    "Minha dieta é simples: peixe, café e Ctrl+S.",
    "Já tentou desligar e ligar de novo? Comigo funciona. Eu chamo de soneca.",
    "Faltam só 5 minutos. Faz duas horas que faltam só 5 minutos.",
    "99 bugs no código. Corrigi um. Agora são 117.",
    "Um SQL entra no bar, vê duas mesas e pergunta: “Posso fazer um JOIN?”",
    "Por que a cobra Python está sempre na moda? Troca de pele a cada versão.",
    "Comentário no código: “não mexer”. Adivinha quem mexeu?",
    "Publicar na sexta-feira? Eu moro no gelo e até eu senti um frio na barriga.",
    "O que um pinguim falou para o outro na reunião? Nada, estava no mudo.",
    "Reunião rápida é igual a iceberg: no começo você só vê a pontinha.",
    "Minha senha era “sardinha”. O site pediu uma mais forte, então botei “tubarão”.",
    "Estou parado aqui há horas. Igual àquela barra nos 99%.",
    "Meu plano de carreira: estagiário, júnior, pleno, sênior, pinguim.",
    "Li os termos de uso até o fim. Mentira. Nem pinguim tem esse tempo.",
    "Por que o computador foi ao médico? Porque estava com vírus.",
    "O Wi-Fi caiu? Eu caio toda hora e olha eu aqui, em pé.",
    "Eu ia contar uma piada de UDP, mas talvez ela não chegue.",
    "Piada de TCP eu repito até você confirmar que recebeu.",
    "Para entender recursão, primeiro é preciso entender recursão.",
    "Por que o CSS foi à terapia? Problemas de posicionamento.",
    "O JavaScript me disse que \"2\" + 2 é 22. Preferi não discutir.",
    "Quem tem teclado mecânico não digita, faz show.",
    "Trabalho bem sob pressão. Já mergulhei a 500 metros.",
    "Abre mais uma aba. A número 48 vai resolver tudo, confia.",
    "Tem gente que explica o bug para um pato de borracha. Eu sou a versão premium.",
    "Hoje acordei na versão 2.0. Os defeitos são os mesmos.",
    "Segunda-feira devia ter um botão de “pular introdução”.",
    "Já bebeu água hoje? De água eu entendo.",
    "O que o zero disse para o oito? “Belo cinto!”",
    "O que o servidor foi fazer na praia? Cair na rede.",
    "Meu código é igual a peixe: no terceiro dia já não cheira bem.",
    "Por que o pinguim não perde o prazo? Porque ele vai escorregando até lá.",
    "Documentação é igual a filhote: todo mundo acha lindo, ninguém quer cuidar.",
];

/// As piadas em ordem sorteada; nenhuma volta antes de todas terem saído.
#[derive(Default)]
pub struct Piadas {
    restam: Vec<usize>,
    ultima: Option<usize>,
}

impl Piadas {
    pub fn proxima(&mut self, acaso: &mut Acaso) -> &'static str {
        if self.restam.is_empty() {
            self.restam = (0..PIADAS.len()).collect();
        }
        let mut i = sortear(&self.restam, acaso);
        if self.ultima == Some(self.restam[i]) {
            // Só pode acontecer na virada de uma rodada para a outra.
            i = (i + 1) % self.restam.len();
        }
        let piada = self.restam.swap_remove(i);
        self.ultima = Some(piada);
        PIADAS[piada]
    }
}

/// Uma posição qualquer da lista.
pub fn sortear<T>(lista: &[T], acaso: &mut Acaso) -> usize {
    ((acaso.fracao() * lista.len() as f64) as usize).min(lista.len() - 1)
}

#[cfg(test)]
mod testes {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn nenhuma_piada_se_repete_antes_de_acabarem_todas() {
        let (mut piadas, mut acaso) = (Piadas::default(), Acaso(7));
        let mut ultima = "";
        for _ in 0..20 {
            let mut rodada = HashSet::new();
            for _ in 0..PIADAS.len() {
                let piada = piadas.proxima(&mut acaso);
                assert_ne!(piada, ultima);
                assert!(rodada.insert(piada), "repetiu: {piada}");
                ultima = piada;
            }
        }
    }

    #[test]
    fn sao_curtas_e_diferentes() {
        assert_eq!(PIADAS.iter().collect::<HashSet<_>>().len(), PIADAS.len());
        assert!(PIADAS.iter().all(|p| p.chars().count() <= 95));
    }
}
