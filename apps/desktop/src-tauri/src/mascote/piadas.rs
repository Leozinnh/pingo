//! O que o Pingo fala quando está brincando.

use super::estado::Acaso;
use super::fichas::Anim;
use crate::ausencia::brinquedos::{Brinquedo, Placar};

pub const OI: &str = "Oba! De vez em quando eu apronto alguma. Para me soltar, é só mexer o mouse com força.";

/// Depois de devolver o ponteiro.
pub const PONTEIRO: [&str; 12] = [
    "Pronto, devolvi! Ponteiro pesado, hein?",
    "Obrigado pela carona!",
    "Eu só queria ver a vista daqui de cima.",
    "Testado e aprovado: esse ponteiro aguenta um pinguim.",
    "Peguei! Agora ele mora aqui. Brincadeira, pode usar.",
    "Fui passear com o seu ponteiro. Ele estava precisando.",
    "Achado não é roubado! Tá bom, toma de volta.",
    "Se não estava usando, eu usei.",
    "Corridinha com ponteiro: 600 pixels rasos. Medalha de ouro!",
    "Seu mouse me seguiu até aqui, juro.",
    "Entrega expressa! Um ponteiro, assine aqui.",
    "Achei que ele fosse mais leve.",
];

/// Quando o usuário se solta.
pub const SOLTOU: [&str; 9] = [
    "Tá bom, tá bom, soltei!",
    "Opa! Que braço forte.",
    "Ei, eu estava usando!",
    "Já entendi: hora de trabalhar.",
    "Perdeu a graça. Mentira, foi ótimo.",
    "Calma! Era só emprestado.",
    "Tá, o mouse é seu. Por enquanto.",
    "Quase fugi com ele!",
    "Você ganhou esta. Eu volto.",
];

/// Depois de tentar levar uma janela.
pub const JANELA: [&str; 13] = [
    "Ufa! Quantas abas tem aí dentro?",
    "Quase! Só faltou... tudo.",
    "Essa janela está pregada na parede?",
    "Deixei onde estava. Melhor não mexer no que funciona.",
    "Amanhã eu volto com um amigo mais forte.",
    "Só estava vendo se tinha peixe atrás.",
    "Empurrei, empurrei e ela voltou. Teimosa igual a você.",
    "Mudança cancelada. O caminhão não veio.",
    "Achei que ali ficava melhor. Você é quem manda.",
    "Fiz a academia de hoje. Era dia de janela.",
    "Um pouquinho mais para lá... Não. Estava bom antes.",
    "Essa aí comeu quantos gigas no almoço?",
    "Afastei para varrer embaixo. De nada.",
];

/// Depois da cabeçada na janela.
pub const CABECADA: [&str; 8] = [
    "Achei que era porta automática.",
    "Essa janela é temperada, hein?",
    "Quem botou uma janela aqui?!",
    "Tô bem! Quantos ponteiros você está vendo?",
    "Teste de colisão: aprovado. O pinguim, nem tanto.",
    "Arrombamento cancelado. A janela venceu.",
    "Cabeça dura contra vidro duro: deu empate.",
    "Agora eu entendi por que se chama Windows.",
];

/// Depois de pular em cima da janela.
pub const CAMA_ELASTICA: [&str; 8] = [
    "Pinguim voa, sim! Por meio segundo.",
    "Melhor colchão da casa. Pode voltar a usar.",
    "Dez pulos por um peixe. Fiado, só amanhã.",
    "Essa janela tem ótimas molas!",
    "Cheguei a ver o topo da tela. Tem poeira lá.",
    "Nota dez no pouso. Nota do júri: eu.",
    "Afundou um pouco, mas já coloquei no lugar.",
    "Quem precisa de asa quando tem mola?",
];

/// Depois de surfar na janela.
pub const SURFE: [&str; 8] = [
    "Onda perfeita! Pena que era o seu trabalho.",
    "Agora sim eu sei surfar na internet.",
    "Aloha! Guarda essa janela para a próxima onda.",
    "Mar calmo de novo. Pode voltar a usar.",
    "Peguei um tubo! Quer dizer, uma aba.",
    "Prancha guardada, janela no lugar.",
    "Campeão mundial de surfe em janela. Só eu me inscrevi.",
    "Nem molhou os arquivos, juro.",
];

/// Depois de pescar o ponteiro.
pub const PESCARIA: [&str; 8] = [
    "Fisguei! Era magrinho, devolvi para o mar.",
    "O maior ponteiro que eu já pesquei. Era deste tamanho!",
    "Seta não tem gosto de peixe. Eu conferi.",
    "Pesca e solta: aqui a gente respeita os ponteiros.",
    "Usei um clique como isca. Funcionou.",
    "História de pescador: ele tinha dois metros.",
    "Pensei que fosse sardinha. Desculpa aí.",
    "Hoje o mar estava para ponteiro.",
];

/// Depois de chutar o ponteiro.
pub const CHUTE: [&str; 8] = [
    "Golaço! E o goleiro nem viu.",
    "Chutei para fora? Era só para dentro da tela!",
    "Bola no lugar. Quer dizer, ponteiro.",
    "Bateu na trave, no teto e no chão. Vale três pontos?",
    "O juiz mandou devolver. Está aí.",
    "Camisa 10 do gelo: Pingo!",
    "Embaixadinha eu não prometo, mas chute é comigo.",
    "Foi de bico. Em todos os sentidos.",
];

/// Quando a pessoa pega o ponteiro no ar.
pub const DEFENDEU: &str = "Defendeu! Que goleiro!";
/// Quando pedem uma travessura e não há com o que fazer.
pub const SEM_JANELA: &str =
    "Preciso de uma janela solta na tela. As maximizadas não deixam espaço para mim!";
pub const SEM_PONTEIRO: &str = "Daqui eu não alcanço o ponteiro. Traz ele mais para o meio da tela?";

/// Quando a janela em que ele estava é sacudida até ele cair.
pub const DERRUBADO: [&str; 10] = [
    "Terremoto!",
    "Ei! Tinha gente sentada aí.",
    "Podia avisar que era montanha-russa.",
    "Ai! Eu estava quase dormindo.",
    "Homem ao mar! Digo, pinguim no chão!",
    "Reclamação anotada: janela sem cinto de segurança.",
    "Isso foi vingança por causa do mouse?",
    "Caí com estilo. Ninguém viu, né?",
    "Tá bom, eu desço. Era só pedir!",
    "Nota zero para o motorista.",
];

const PIADAS: [&str; 195] = [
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
    "Comecei a dieta na segunda. Na segunda sardinha eu parei.",
    "Por que o pinguim é ótimo em segurança? Porque ele já nasce com firewall de gelo.",
    "O que o pinguim pede na lanchonete? Qualquer coisa, desde que venha fria.",
    "Fui fazer backup e dei de cara com a parede. Era ré, não backup.",
    "Regex: você tinha um problema. Agora tem dois.",
    "Por que o front-end terminou o namoro? Não estava mais alinhado.",
    "O back-end é igual a encanamento: ninguém repara, até vazar.",
    "Dois threads entram num bar. Um deles pede a bebida do outro.",
    "Vírgula fora do lugar: três horas. Ponto e vírgula: a noite toda.",
    "O banco de dados não foi à festa. Perdeu a chave primária.",
    "Por que o array começou a terapia? Achava que não valia nada. Era só o índice 0.",
    "Perguntei ao booleano se ele vinha. Verdadeiro ou falso, ele respondeu na hora.",
    "A impressora sente quando você está com pressa. É aí que ela ataca.",
    "Impressora sem tinta azul não imprime em preto. Nem eu, que sou preto e branco, entendo.",
    "Senha errada. Senha errada. Nova senha: não pode ser igual à anterior.",
    "Aceitei todos os cookies. Não veio nenhum.",
    "Cadê os cookies que o site prometeu? Eu trouxe até o leite.",
    "O estagiário apagou a produção. Agora ele é sênior em pedir desculpas.",
    "Git push --force: o famoso “depois a gente conversa”.",
    "Mensagem do commit: “agora vai”. Commit seguinte: “agora vai mesmo”.",
    "versao_final. versao_final2. versao_final_agora_sim. Eu conheço a história toda.",
    "Resolvi o conflito do merge. Agora ele e eu não nos falamos.",
    "A branch se chama “teste”. Está em produção desde 2019.",
    "O cliente quer uma coisa simples. Tipo o Google, só que melhor.",
    "“É só um botãozinho.” Famosas últimas palavras.",
    "Prazo é para ontem. Ainda bem que ontem eu já estava atrasado.",
    "Trabalho em equipe: um digita, cinco dizem que falta um ponto e vírgula.",
    "Daily de 15 minutos. O primeiro já falou 20.",
    "“Vocês estão vendo a minha tela?” Eu estou. Sempre estou.",
    "“Desculpa, estava no mudo.” O hino nacional do trabalho remoto.",
    "Essa reunião podia ser um e-mail. Esse e-mail podia ser um silêncio.",
    "Vou te mandar um convite para a reunião que marca a próxima reunião.",
    "O que o teclado falou para o mouse? “Para de me rodear e clica logo.”",
    "Por que o mouse não gosta de discutir? Porque sempre acaba no clique errado.",
    "O que o monitor disse para o olho? “Pisca, por favor. Você me assusta.”",
    "O que o cabo HDMI disse para a TV? “Sem mim você não tem imagem nenhuma.”",
    "O que o Wi-Fi disse para o cabo de rede? “Você é muito apegado.”",
    "O roteador pisca, eu pisco de volta. Acho que somos amigos.",
    "Por que o notebook foi expulso da biblioteca? A ventoinha não parava de falar.",
    "A ventoinha ligou. Ou é um cálculo muito difícil, ou o navegador abriu.",
    "O navegador pediu um pouquinho de memória. Um pouquinho é toda.",
    "Minha memória é ótima. Só não lembro onde aloquei.",
    "Vazamento de memória: o único vazamento que o encanador não atende.",
    "Usei inteligência artificial para resolver. Agora tenho um problema muito bem escrito.",
    "A IA vai roubar seu emprego? Calma, primeiro ela precisa entender o que o cliente quer.",
    "Pedi para a IA uma resposta curta. Ela mandou um livro com índice.",
    "O dark mode é melhor. Digo isso como quem é metade dark mode.",
    "Tema claro às duas da manhã é o meu sol da meia-noite.",
    "Qual é o esporte favorito do pinguim? Natação. No verão, escorregão.",
    "Qual é o cúmulo do pinguim? Ter frio na barriga e no resto também.",
    "O que o pinguim faz no semáforo? Congela no vermelho.",
    "Pinguim não pega resfriado. O resfriado é que pega um pinguim.",
    "Por que pinguim não usa zíper? Já vem com a camisa costurada.",
    "O que dá um pinguim no deserto? Um pinguim com muita pressa.",
    "Minha geladeira é grande. Fica no fim do mundo e não tem porta.",
    "Fui a um casamento e me confundiram com o noivo. Saí com uma torradeira.",
    "Garçom me chamou de colega. Culpa da roupa.",
    "Meu alfaiate só sabe fazer um modelo. Uso há milhões de anos.",
    "Fui jogar xadrez e me puseram no tabuleiro.",
    "Por que o urso polar não come pinguim? Porque mora do outro lado do mundo. Ufa.",
    "Pinguim não tem joelho? Tem, sim. Só não gosta de falar sobre isso.",
    "Eu não sou gordinho. É isolamento térmico.",
    "Eu voo, sim. Debaixo d'água, mas voo.",
    "Segui meu coração e ele me levou até a peixaria.",
    "O que o peixe programador faz? Nada em bugs.",
    "O que o peixe disse quando bateu na parede? “Nada.”",
    "Qual é o peixe que caiu do décimo andar? O aaaatum.",
    "O tubarão abriu um site. Só tem um botão: “Morder para continuar”.",
    "O que a baleia disse para o servidor? “Você também vive caindo na rede?”",
    "Por que a lula foi mal na prova? Deu branco. E depois tinta.",
    "O polvo é o melhor digitador que eu conheço. Oito atalhos ao mesmo tempo.",
    "O que o caranguejo faz no código? Anda de lado do problema.",
    "O pato pediu crédito. “Põe na minha nota.” “Qual nota?” “Quá.”",
    "Por que o livro de matemática vive triste? Muitos problemas.",
    "O que o 1 falou para o 10? “Para ser como eu, só falta sumir com esse zero.”",
    "O zero à esquerda pediu respeito. Ninguém contou com ele.",
    "Paralelas se amam, mas nunca vão se encontrar. Igual a mim e ao calor.",
    "Por que o relógio foi demitido? Fazia hora demais.",
    "O café me perguntou se eu durmo bem. Respondi que ele devia saber.",
    "Café: transformando “já vou” em código desde sempre.",
    "Sem café eu sou erro 404: disposição não encontrada.",
    "Erro 418: eu sou um bule. Juro que esse existe.",
    "Erro 403: a geladeira me viu chegando.",
    "Erro 500: não é você, sou eu.",
    "O que é um terapeuta para o 404? Alguém que ajuda a se encontrar.",
    "Toc, toc. Quem é? ... ... ... Java.",
    "O que o Linux falou para mim? “Primo!”",
    "O Tux é meu parente famoso. Nunca responde as mensagens do grupo.",
    "O Windows vai reiniciar. Quando? Quando você menos salvar.",
    "Atualização: 30%. Dá para ir ali pescar e voltar.",
    "“Não desligue o computador.” Nem respirei.",
    "Salvar? Eu salvo. Salvo também depois de salvar. E mais uma, por garantia.",
    "Ctrl+C, Ctrl+V. Diploma na mão.",
    "Ctrl+Z devia funcionar em mensagem enviada para o chefe.",
    "Alt+Tab: o atalho mais rápido do mundo quando alguém chega por trás.",
    "Eu vi o Alt+Tab. Não conto para ninguém. Custa uma sardinha.",
    "O código está limpo. Escondi tudo em outro arquivo.",
    "Não é gambiarra, é arquitetura criativa.",
    "Provisório: palavra que em programação quer dizer “para sempre”.",
    "TODO: arrumar isto. Assinado: alguém que já saiu da empresa.",
    "Quem testa em produção vive emoções que o dinheiro não compra.",
    "Funcionou de primeira. Agora estou com medo.",
    "Não funcionou e não sei por quê. Funcionou e também não sei por quê.",
    "Apaguei uma linha que não fazia nada. Ela fazia tudo.",
    "Por que o desenvolvedor foi à falência? Usou todo o cache.",
    "Por que o programador não gosta da natureza? Tem muitos bugs.",
    "Por que o programador morreu no banho? O xampu dizia: aplique, enxágue, repita.",
    "Por que confundem o Halloween com o Natal? Porque OCT 31 é DEC 25.",
    "Quantos programadores trocam uma lâmpada? Nenhum. É problema de hardware.",
    "Vá ao mercado e traga um leite. Se tiver ovos, traga seis. Trouxe seis leites.",
    "A nuvem é só o computador de outra pessoa. E nela também chove.",
    "O que o firewall falou para o vírus? “Você não está na lista.”",
    "Fui ver a porta 80. Estava aberta e ninguém lavou os pés.",
    "O servidor caiu. Ajudei a levantar, mas ele é pesado.",
    "Docker é ótimo: agora o problema da minha máquina viaja numa caixinha.",
    "Instalei um pacote. Vieram 1.400 amigos dele.",
    "A pasta node_modules pesa mais que eu. E olha que eu almocei.",
    "CSS é fácil. É só centralizar uma div. Volto em três dias.",
    "“!important” é o jeito do CSS de gritar com a família.",
    "z-index: 9999. Alguém aqui estava desesperado.",
    "Tipagem é bom: descubro o erro antes. Ruim: descubro todos.",
    "“undefined” não é uma função. Também não é um bom almoço.",
    "NaN quer dizer “não é um número”. E o tipo dele é número. Vai entender.",
    "Meu horóscopo: hoje um ponto e vírgula vai mudar a sua vida.",
    "Meu signo é Peixes. Meu almoço também.",
    "Eu ia procrastinar, mas deixei para amanhã.",
    "Quem espera sempre alcança. Menos o suporte por telefone.",
    "“Sua ligação é muito importante.” Há 40 minutos.",
    "Abri um chamado. O chamado abriu outro. Já temos uma família.",
    "O suporte pediu um print. Imprimi e mandei pelo correio.",
    "Hoje é sexta? Não? Só confirmando com todo mundo.",
    "Segunda-feira também tenta. O problema é que consegue.",
    "Está frio aí? Perguntei por educação. Para mim nunca está.",
    "O ar-condicionado a 17 graus. Finalmente alguém me entende.",
    "Endireita as costas! Eu não tenho pescoço e estou melhor que você.",
    "Olha para longe por 20 segundos. Não para mim. Mais longe.",
    "Fiz um mergulho profundo no projeto. Voltei com um peixe e duas dúvidas.",
    "Dizem que o futuro é incerto. O meu tem sardinha.",
    "Sou multitarefa: consigo ficar parado e quieto ao mesmo tempo.",
    "Ganho pouco, mas o uniforme é de graça.",
    "Pedi aumento. O chefe aumentou a fonte.",
    "Promoção no trabalho: agora são dois serviços pelo preço de um.",
    "Quem ri por último tem internet lenta.",
    "Contei uma piada para o buffer. Ele só riu depois.",
    "Tenho uma piada sobre cache, mas você já ouviu.",
    "Tenho uma piada sobre loop. Tenho uma piada sobre loop. Tenho uma piada...",
    "Eu tinha uma piada sobre banco de dados, mas não achei a relação.",
    "Eu tinha uma piada sobre impressora, mas ela ficou presa no papel.",
    "Conheço uma piada de ponteiro. Ela aponta para outra piada.",
    "Estou lendo um livro sobre cola. Não consigo largar.",
    "O elevador e eu temos altos e baixos.",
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

const SOCO_NO_TOPO: [&str; 6] = [
    "Ai! Meu gorro de penas!",
    "Vi estrelas. Eram três.",
    "Bateu na memória RAM!",
    "Reiniciando… brincadeira, tô bem.",
    "Essa entrou por um lado e saiu pelo outro.",
    "Encolhi dois centímetros!",
];
const SOCO_NO_ROSTO: [&str; 6] = [
    "Ei! No bico, não!",
    "Hoje eu ia tirar foto…",
    "Cuidado com os óculos!",
    "Minha mãe pinguim vai saber disso.",
    "Isso é jeito de dar bom dia?",
    "O outro lado também quer? Não quer, não!",
];
const SOCO_NA_BARRIGA: [&str; 6] = [
    "Uff! O peixe quase voltou.",
    "Ainda bem que é tudo barriga.",
    "Ei, isso aí é meu airbag!",
    "Treinei esse abdômen a vida toda!",
    "Perdi o ar… e o almoço.",
    "Cócegas também valem, sabia?",
];
const SOCO_NO_PE: [&str; 5] = [
    "Ai, meu dedinho!",
    "Pisa no pé de alguém do seu tamanho!",
    "Agora só danço com um pé.",
    "Esse era meu pé de apoio!",
    "Pinguim já anda torto, colabora.",
];
const NOCAUTE: [&str; 4] =
    ["Nocaute! Você venceu.", "Tá, tá, eu me rendo!", "Quem apagou a luz?", "Juiz! Isso vale?!"];

/// O que ele pode reclamar depois de um soco.
pub fn de_soco(anim: Anim) -> &'static [&'static str] {
    match anim {
        Anim::SocoTopo => &SOCO_NO_TOPO,
        Anim::SocoRosto(_) => &SOCO_NO_ROSTO,
        Anim::SocoBarriga => &SOCO_NA_BARRIGA,
        Anim::SocoPe => &SOCO_NO_PE,
        Anim::Tombo => &NOCAUTE,
        _ => &[],
    }
}

const DEU_BUG: [&str; 9] = [
    "Funcionava na minha máquina!",
    "Faltava um ponto e vírgula. UM.",
    "Eu não mexi em nada e parou!",
    "Não é bug, é comportamento inesperado.",
    "Undefined de novo?! Defina-se!",
    "O erro está na linha 42. O arquivo tem 30.",
    "Quem escreveu isto? …Ah, fui eu.",
    "Apaguei um erro e nasceram dois.",
    "O console está mais vermelho que eu.",
];
const HORA_DO_CAFE: [&str; 7] = [
    "Café: o combustível do código.",
    "Compilando… quer dizer, coando.",
    "Sem café, sem commit.",
    "Um café e já volto a errar.",
    "Expresso é o que meu código não é.",
    "Primeiro o café, depois o CSS.",
    "Reunião rápida com a cafeteira.",
];
const TEVE_IDEIA: [&str; 6] = [
    "E se eu desligar e ligar de novo?",
    "Já sei! Vou reescrever tudo do zero.",
    "Isso dá para resolver com um if.",
    "Achei a solução no banho. Não tomei banho.",
    "Uma ideia! Rápido, antes que passe!",
    "E se o problema for… um recurso?",
];
const COMPILOU: [&str; 6] = [
    "Compilou de primeira. Suspeito.",
    "Passou em todos os testes! Os dois!",
    "Ninguém encosta em mais nada!",
    "Funcionou, e eu não sei por quê.",
    "Sobe para produção! Hoje não é sexta, né?",
    "Zero erros! E 214 avisos.",
];
const COCHILOU: [&str; 5] = [
    "Zzz… while (sono) dormir()…",
    "Só estou… rodando em segundo plano…",
    "Zzz… mais cinco minutinhos de build…",
    "Modo de economia de energia…",
    "Zzz… ovelha 1, ovelha 2, ovelha null…",
];
const PATINHO: [&str; 5] = [
    "Então, patinho, a função faz assim…",
    "O pato disse que o erro é seu.",
    "Expliquei para o pato e ele achou o bug.",
    "O pato aprovou o meu código.",
    "Meu revisor é de borracha e muito exigente.",
];

const PROCURANDO: [&str; 5] = [
    "Cadê você, ponto e vírgula?",
    "Elementar: o erro está na linha 1.",
    "Achei uma pista: um console.log esquecido.",
    "O suspeito fugiu para a produção.",
    "Investigando quem escreveu isto. Fui eu.",
];
const SUBIU: [&str; 6] = [
    "3… 2… 1… foi para produção!",
    "Deploy na sexta? Eu gosto do perigo!",
    "Subiu! Agora ninguém respira.",
    "Lançamento autorizado pelo pinguim.",
    "Foi! E o plano de volta? Que plano?",
    "Houston, temos um deploy.",
];
const PEGOU_FOGO: [&str; 6] = [
    "Produção pegando fogo! Literalmente!",
    "Calma, está tudo sob controle… mais ou menos.",
    "Foi só um loop infinito. Muito infinito.",
    "Quem abriu 80 abas do Chrome?",
    "Apaguei o incêndio. Volto às 18h com outro.",
    "Está tudo bem. (Não está.)",
];
const COM_FOME: [&str; 5] = [
    "Pizza: a única entrega que não atrasa.",
    "Pausa para o rodízio.",
    "Pinguim que se preze pede de sardinha.",
    "Uma fatia por bug resolvido.",
    "Quer um pedaço? Tarde demais.",
];
const COM_SONO: [&str; 5] = [
    "Estica também! Suas costas agradecem.",
    "Uaaah… que horas são?",
    "Hora de alongar as nadadeiras.",
    "Levanta um pouquinho, vai. Eu espero.",
    "Crec. Foi a minha coluna ou a cadeira?",
];
const DANDO_OI: [&str; 6] = [
    "Oi! Eu estou aqui, viu?",
    "Psiu! Aqui embaixo!",
    "Só passei para dar um oi.",
    "Oi! Quanto tempo! Já faz cinco minutos?",
    "Tudo certo por aí?",
    "Bebeu água hoje?",
];
const DANCANDO: [&str; 5] = [
    "Essa é a minha música!",
    "Ninguém me segura na pista.",
    "O passo se chama “pinguim com pressa”.",
    "Vem dançar! Ou mexe só a cadeira.",
    "Aprendi com um tutorial de dois minutos.",
];
const JOGANDO_BOLINHAS: [&str; 4] = [
    "Três bolinhas, duas nadadeiras, zero medo.",
    "É assim que eu cuido das suas tarefas.",
    "Olha, sem as mãos! Eu nem tenho mãos.",
    "Se cair, foi o vento.",
];
const NA_FOTO: [&str; 5] = [
    "Diga xis! Ou sardinha.",
    "Saí de olho fechado. De novo.",
    "Esse é o meu melhor lado. O outro também é.",
    "Foto nova de perfil!",
    "Sem filtro, só frio.",
];
const TOCANDO: [&str; 5] = [
    "Solo de guitarra! Os vizinhos que lutem.",
    "Rock no gelo!",
    "Aceito pedidos. Só sei esta.",
    "Obrigado, obrigado! Fico até sábado.",
    "Cuidado: som pesado e pinguim leve.",
];
const ESPIRROU: [&str; 4] = [
    "Atchim! Um pinguim resfriado, que vergonha.",
    "Saúde para mim!",
    "É alergia a planilha.",
    "Alguém deixou a janela aberta? Qual delas?",
];
const COM_CHICLETE: [&str; 4] = [
    "Ploc!",
    "Meu recorde é uma bola maior que eu.",
    "Grudou no bico. De novo.",
    "Tutti-frutti com um toque de sardinha.",
];

/// O que ele pode dizer ao começar uma cena.
pub fn de_ato(anim: Anim) -> &'static [&'static str] {
    match anim {
        Anim::Bug => &DEU_BUG,
        Anim::CafeMaquina => &HORA_DO_CAFE,
        Anim::Ideia => &TEVE_IDEIA,
        Anim::Compilou => &COMPILOU,
        Anim::Cochilo => &COCHILOU,
        Anim::Pato => &PATINHO,
        Anim::Lupa => &PROCURANDO,
        Anim::Deploy => &SUBIU,
        Anim::Incendio => &PEGOU_FOGO,
        Anim::Pizza => &COM_FOME,
        Anim::Espreguicar => &COM_SONO,
        Anim::Acenar => &DANDO_OI,
        Anim::Dancar => &DANCANDO,
        Anim::Malabarismo => &JOGANDO_BOLINHAS,
        Anim::Selfie => &NA_FOTO,
        Anim::Guitarra => &TOCANDO,
        Anim::Espirro => &ESPIRROU,
        Anim::Chiclete => &COM_CHICLETE,
        _ => &[],
    }
}

/// Ao soltar cada brinquedo na tela.
pub const BOLHAS: [&str; 3] = [
    "Bolhas de sabão! Estoure com o mouse antes que elas fujam!",
    "Olha as bolhas! Quantas você consegue estourar?",
    "Soprei! Passe o mouse nelas, rápido!",
];
pub const BOLA: [&str; 3] = [
    "Bola na área! Bata nela com o mouse e não deixe cair!",
    "Pensa rápido! Rebata com o mouse!",
    "Altinha! Três quedas e a bola vai embora.",
];
pub const AVIAO: [&str; 3] = [
    "Decolou! Tente pegar o aviãozinho com o mouse!",
    "Fiz com um relatório velho. Pega ele com o mouse!",
    "Atenção, senhores passageiros! Quem alcança?",
];
pub const PEGA_PEGA: [&str; 3] = [
    "Pega-pega! Duvido você encostar o mouse em mim três vezes!",
    "Está com você! Encoste o mouse em mim, se conseguir!",
    "Você não me pega! Três vezes e eu admito que perdi.",
];

/// Como a pessoa se saiu com o brinquedo, e se ele faz festa.
pub fn placar(Placar { brinquedo, pontos, total }: Placar) -> (String, bool) {
    match (brinquedo, pontos) {
        (Brinquedo::Bolhas, 0) => ("Nenhuma bolha estourada. Elas agradecem!".into(), false),
        (Brinquedo::Bolhas, _) if pontos == total => {
            (format!("Todas as {total}! Não sobrou uma bolha para contar história!"), true)
        }
        (Brinquedo::Bolhas, _) => (format!("Você estourou {pontos} de {total} bolhas!"), pontos * 2 >= total),
        (Brinquedo::Bola, 0) => ("Ninguém quis jogar… Guardei a bola.".into(), false),
        (Brinquedo::Bola, 1) => ("Um toque só? Eu sei que você joga mais que isso!".into(), false),
        (Brinquedo::Bola, _) => (format!("Foram {pontos} toques seguidos sem deixar cair!"), pontos >= 4),
        (Brinquedo::Aviao, 0) => ("Escapou! Próxima parada: Polo Sul.".into(), false),
        (Brinquedo::Aviao, _) => ("Pegou! Que reflexo!".into(), true),
    }
}

/// O fim do pega-pega. `None` se ninguém veio atrás dele.
pub fn pegadas(quantas: Option<u32>, bastam: u32) -> (String, bool) {
    match quantas {
        None => ("Ninguém veio atrás de mim. Ganhei sem suar!".into(), false),
        Some(0) => ("Ufa! Não me pegou nenhuma vez!".into(), true),
        Some(vezes) if vezes >= bastam => ("Tá bom, você me pegou! Cansei as perninhas.".into(), true),
        Some(1) => ("Tempo! Você me pegou só uma vez.".into(), false),
        Some(vezes) => (format!("Tempo! Você me pegou {vezes} vezes. Quase!"), false),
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
