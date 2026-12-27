/**
 * Entende o que a pessoa disse ao Pingo: "Ei Pingo, adicione na lista de tarefas, programar um
 * novo site." Vira o registro certo na lista certa. Não conhece a tela nem o disco, por isso é
 * testado sozinho, em `painel/testes`.
 *
 * Na dúvida não anota nada: um registro inventado atrapalha mais que repetir a frase.
 */
import type { Compra, Compromisso, Desejo, ListaDeCompras, LugarDaNota, Nota, Tarefa } from "./dados";
import {
  AVISO, diaParaConferir, diaPorExtenso, escreverHora, escreverPreco, escreverQuantidade, lerCompra, lerCompromisso, lerDesejo,
  lerTarefa, maiuscula, simplificar, somarDias, type Momento,
} from "./leitura.ts";
import { concluir, type Concluido } from "./concluir.ts";
import { lerDesligar, type Desligar } from "./desligar.ts";
import { lerDoDev, type DoDev } from "./dev.ts";
import { as, ME_DIZ, perguntar, VAZIO, type Guardado } from "./perguntas.ts";
import { lerDoPc } from "./pc.ts";
import { avisosDeSempre, avisosPossiveis, contarDe } from "./repeticao.ts";
import { parecenca, som } from "./som.ts";

export type Anotado = { linhas: [string, string] } & (
  | { tipo: "tarefas"; registros: Tarefa[] }
  | { tipo: "compromissos"; registros: Compromisso[] }
  | { tipo: "compras"; registros: Compra[] }
  | { tipo: "desejos"; registros: Desejo[] }
  | { tipo: "notas"; registros: Nota[] }
);
/** Como `Comando`, em `src-tauri/src/comandos/mod.rs`. */
export type Comando =
  | "cache" | "dns" | "lixeira" | "bloquear" | "gerenciador" | "estado"
  | "abracadabra" | "hackear" | "piada" | "danca" | "guitarra" | "selfie" | "malabarismo"
  | "brincar" | "bolhas" | "bola" | "aviao" | "pega_pega"
  | "pescaria" | "chute" | "surfe" | "cama_elastica" | "cabecada" | Desligar | DoDev;
/**
 * `saber` e `aniversario`: quem sabe e quem guarda é o programa, em `src-tauri/src`.
 * `feito`: algo das listas que a pessoa terminou. `resposta`: ele mesmo sabe responder, sem internet.
 * `conversa`: falaram com ele, mas não é nada que ele conheça; é a frase sem o nome dele. `falta: "dia"`: é
 * da agenda, mas não disseram quando.
 */
export type Resposta =
  | Anotado
  | (Concluido & { linhas: [string, string] })
  | { comando: Comando }
  | { resposta: string }
  | { saber: "sites" }
  | { aniversario: { dia: number; mes: number } }
  | { conversa: string }
  | { falta: "dia" | "nada" };

type Destino = Anotado["tipo"];
/** O começo e o fim de um pedaço da frase. */
type Pedaco = { de: number; ate: number };

const INICIO = "(?<![\\p{L}\\p{N}])";
const FIM = "(?![\\p{L}\\p{N}])";
const regra = (padrao: string) => new RegExp(padrao, "u");

/** O transcritor nem sempre acerta o nome dele. */
const CHAMADO = regra(
  "^(?:(?:ei|hei|hey|oi|ola|o|oh|ou|e|eu|ai|a|rei|vem|fala)[ ,.!]+)?(?:pingos?|pinguo|pingu|pinga|bingo|pigo|pinco|ping)" +
    `${FIM}[ ,.!?:;-]*`,
);
const CORTESIA = regra(
  "^(?:por favor|voce (?:pode|poderia)|(?:sera que )?(?:voce )?(?:pode|poderia)|(?:eu )?(?:quero|queria|gostaria)(?: que)?(?: voce)?|(?:eu )?preciso(?: que voce)?|entao|ai|tambem)" +
    `${FIM}[ ,.:;-]*`,
);
const FAVOR_NO_FIM = regra("[ ,.;-]+(?:por favor|pra mim|para mim|ta bom|ta|ok|obrigad[ao]|valeu|pingo)[ .!?]*$");

/** O verbo já diz para onde vai, se a pessoa não disser. */
const VERBOS: [padrao: RegExp, jeito: "agenda" | "lembrar" | "timer" | "anotar" | "comprar" | "outro"][] = (
  [
    ["(?:me )?lembr(?:a|e|ar)(?:-me| me| eu)?(?: d[eo]| que)?|(?:me )?avis(?:a|e|ar)(?:-me| me| eu)?(?: d[eo]| que)?", "lembrar"],
    ["(?:agend(?:a|e|ar)|marc(?:a|ar)|marque)(?: ai)?", "agenda"],
    ["(?:anot(?:a|e|ar)|escrev(?:e|a|er))(?: ai)?", "anotar"],
    ["compr(?:a|e|ar)", "comprar"],
    // "um timer de 10 minutos para o macarrão"
    [
      "(?:(?:coloca|coloque|bota|bote|poe|ponha|cri[ae]|faz|faca|lig(?:a|ue)|ativ[ae]|marc?a|marque|inici[ae]|comec[ae])(?: ai)? )?(?:um |o |meu )?(?:timer|taimer|temporizador|cronometro|alarme|despertador)(?= (?:de|para|pra|em|daqui)(?![\\p{L}]))",
      "timer",
    ],
    [
      "(?:adicion|acrescent|coloc|bot|registr|salv|cri|guard)(?:a|e|ar)|coloque|poe|ponha?|por|inclu(?:i|a|ir)|faz(?:er)?|faca|insir[ae]|inser(?:e|ir)",
      "outro",
    ],
  ] as const
).map(([padrao, jeito]) => [regra(`^(?:${padrao})${FIM}[ ,.:;-]*`), jeito]);

const LIMPAR =
  "(?:(?:da|de|faz|faca|fazer) uma (?:limpada|limpeza|faxina) (?:em|n?[oa]s?|d[eoa]s?)|(?:limp|apag|delet)(?:a|e|ar|ue)|esvazi(?:a|e|ar)?|exclu(?:i|a|ir)|zer(?:a|e|ar))";
const O = "(?: tod[oa]s?)?(?: (?:[oa]s?|d[eoa]s?))?(?: (?:meus?|minhas?))?";
const NO_PC = "(?: d[eo](?:st?e|ss?e)?(?: meu)? (?:computador|pc|windows|sistema|maquina|notebook))?";
/** O transcritor nem sempre conhece "cache" e "DNS", e escreve o que ouviu. */
const CACHE = "(?:memoria )?(?:caches?|cash|cashe|cache[st]?|caixe|caxe|cachi|quech[ei]|kesh|cach)";
const DNS = "(?:d ?[.-]? ?n ?[.-]? ?s\\.?|dnis|denis|de ?ene ?esse|dene ?esse)";
/** "Hackeie" não é palavra que ele conheça: vira "hack e", "traquei", "rakeria". Assim solto, só com um alvo depois. */
const HACKEIE = "(?:h|r|tr)a(?:ck|kh?|qu|c(?![ei]))(?:[rh]{0,2}[ei][a-z]{0,4})?(?: ?(?:e|i|ei|ai|em))?";
const ALVO = "(?:ai|ele|(?:a )?tudo(?: bem| ai| a| ja)?|(?:o |a |ao |esse |este |essa )?(?:meu |minha )?(?:computador|pc|sistema|maquina|notebook|nasa|mundo))";
/**
 * Só vale a frase inteira: "adicione na lista de tarefas limpar o cache" continua sendo uma tarefa,
 * e "limpar o cache do cliente amanhã" não apaga nada.
 */
const JOGAR = "(?:(?:(?:vamos|bora|vem|quero) )?(?:brincar|brinca|jogar|joga|brinque) (?:de |com )?)?";
const PONTEIRO = "(?:(?:o|a|meu|minha|esse|essa|o meu|a minha|no|na|no meu|na minha) )?(?:ponteiro|mouse|cursor|seta|setinha)";
const NA_JANELA = "(?:n?a|em|numa|em uma|em cima d[ae]|em cima de uma)(?: minha| sua)? janela";
const COMANDOS: [padrao: RegExp, comando: Comando][] = (
  [
    [`${LIMPAR}${O} (?:${CACHE}|(?:arquivos? |pasta )?(?:temporarios?|temp))${NO_PC}`, "cache"],
    [`(?:${LIMPAR}|(?:reset|renov|atualiz)(?:a|e|ar))${O} (?:cache d[eo] )?${DNS}${NO_PC}`, "dns"],
    [`${LIMPAR}${O} lixeira${NO_PC}`, "lixeira"],
    ["(?:bloque(?:ia|ie|ar|i|io)|tranc(?:a|ar)|tranque)(?: (?:a|o))?(?: (?:meu|minha))? (?:tela|computador|pc|windows|notebook)", "bloquear"],
    ["(?:abr(?:e|a|ir)|mostr(?:a|e|ar))(?: o)? gerenciador(?: de tarefas?)?", "gerenciador"],
    [
      "(?:me )?(?:(?:diz|diga|fala|conta|mostra)(?: ai)?(?: pra mim)? )?como (?:(?:e que )?(?:es)?ta|anda|vai)(?: indo)?(?: o| a)?(?: meu| minha)? (?:computador|pc|maquina|notebook|memoria|processador|disco)",
      "estado",
    ],
    [
      "(?:me )?(?:(?:diz|diga|fala|conta|mostra)(?: ai)?(?: pra mim)? )?quant[oa](?: (?:eu )?(?:tem|tenho|sobrou|resta))?(?: de)? (?:memoria|ram|espaco|disco)(?: (?:eu )?(?:tem|tenho|ainda|livre|sobrou|sobra|resta|falta|usando|estou|to|esta|ta|no|do|em|uso|disco|computador|pc))*",
      "estado",
    ],
    ["a ?bra[ -]?[ck]a[ -]?d?abra|(?:(?:faz|faca|fazer|mostra|mostre)(?: ai)?(?: uma?| a| o)? )?(?:magicas?|truques?(?: de magica)?)", "abracadabra"],
    [
      `(?:(?:ativ|lig)(?:a|e|ar) (?:o )?)?modo (?:hacker|raquer|raker)|(?:hack|[hr]a(?:ck|c|k|qu)(?:e{0,2}i(?:a|e|ar|o)?|e|ear|er)|a(?:ck|qu)ei[ae])(?: ai)?|(?:${HACKEIE}|a(?:ck|qu)ei[ae]) ${ALVO}`,
      "hackear",
    ],
    ["(?:(?:me )?(?:cont(?:a|e|ar)|fal(?:a|e|ar)|diz|diga|mand(?:a|e|ar)|solt(?:a|e|ar))(?: ai)?(?: pra mim)? )(?:(?:uma|outra|mais uma|a) )?piadas?", "piada"],
    ["(?:danc(?:a|e|ar)|fa(?:z|ca) (?:uma )?(?:festa|danca|dancinha))(?: (?:pra mim|comigo|um pouco|um pouquinho))?", "danca"],
    ["(?:toc(?:a|ar)|toque)(?: ai)?(?: (?:a|uma|sua|na))? (?:guitarra|musica)(?: (?:ai|pra mim))?|(?:da|de|faz|faca|manda|mande)(?: um)? (?:solo|show)(?: de guitarra)?", "guitarra"],
    ["(?:(?:tir(?:a|e|ar)|faz|faca|bat(?:e|a|er))(?: ai)?(?: (?:uma?|a))? )?(?:selfie|self|foto)(?: (?:comigo|sua|pra mim))?", "selfie"],
    ["(?:(?:faz|faca|fazer)(?: (?:um|uns))? )?malabarismos?(?: pra mim)?", "malabarismo"],
    [`${JOGAR}(?:estour(?:a|e|ar) |sopr(?:a|e|ar) |faz(?:er)? |faca |solt(?:a|e|ar) )?(?:(?:as|umas|com) )?(?:bolhas?|bolinhas?)(?: (?:de|com) sabao)?`, "bolhas"],
    [`${JOGAR}(?:jog(?:a|ue|ar) |bat(?:e|a|er) |solt(?:a|e|ar) )?(?:(?:a|uma|com a|de) )?bola(?: (?:comigo|pra mim))?`, "bola"],
    [`${JOGAR}(?:jog(?:a|ue|ar) |faz(?:er)? |faca |solt(?:a|e|ar) |lanc(?:a|e|ar) )?(?:(?:o|um|com o) )?avia(?:o|ozinho)(?: de papel)?`, "aviao"],
    [`${JOGAR}(?:(?:de|o) )?pega(?: |-)?pega(?: comigo)?`, "pega_pega"],
    [`${JOGAR}(?:pescaria|(?:pesc(?:a|ar)|pesque|fisg(?:a|ar|ue))(?: ${PONTEIRO})?)`, "pescaria"],
    [`${JOGAR}(?:chut(?:a|e|ar)|(?:da|de|dar) um chute)(?: ${PONTEIRO})?`, "chute"],
    [`${JOGAR}(?:surf(?:a|e|ar)|peg(?:a|ue|ar) (?:uma )?onda)(?: ${NA_JANELA})?`, "surfe"],
    [`${JOGAR}(?:(?:pul(?:a|e|ar) )?(?:(?:em|na|numa|em uma|de) )?cama elastica|pul(?:a|e|ar) ${NA_JANELA})`, "cama_elastica"],
    [`${JOGAR}(?:(?:da|de|dar) )?(?:uma )?cabecada(?: ${NA_JANELA})?|bat(?:e|a|er) (?:a|de|com a) cabeca ${NA_JANELA}`, "cabecada"],
    ["(?:(?:vamos|bora|vem|quero|quer) )?(?:brincar|brinca|brinque|jogar)(?: (?:comigo|um pouco|um pouquinho|de alguma coisa))*", "brincar"],
  ] as const
).map(([padrao, comando]) => [regra(`^(?:${padrao})(?: (?:agora|ai|hoje))?$`), comando]);

/** Como a pessoa costuma pedir, para comparar pelo som com o que o transcritor escreveu. */
const JEITOS: [Comando, string[]][] = [
  ["cache", ["limpe o cache", "limpa meu cache", "limpar o cache", "limpe a memória cache", "limpe os arquivos temporários"]],
  ["dns", ["limpe o dns", "limpa meu dns", "limpar o dns", "limpe o cache do dns"]],
  ["lixeira", ["limpe a lixeira", "limpa minha lixeira", "limpar a lixeira", "esvazie a lixeira", "esvazia minha lixeira", "apague a lixeira"]],
  ["bloquear", ["bloqueie a tela", "bloqueia o computador", "tranque o computador", "trava a tela"]],
  ["gerenciador", ["abra o gerenciador", "abre o gerenciador de tarefas"]],
  ["estado", ["como está o computador", "como está o meu computador", "como este ano computador", "quanto tem de memória"]],
  ["abracadabra", ["abracadabra", "faça uma mágica", "faz um truque"]],
  ["hackear", ["hackeie", "hackeie tudo", "hackeia tudo", "hackeie o computador", "hackeia o meu computador", "modo hacker"]],
  ["piada", ["conte uma piada", "conta uma piada", "me conta uma piada", "conta outra piada"]],
  ["danca", ["dance comigo", "faz uma dancinha", "dança pra mim"]],
  ["guitarra", ["toque guitarra", "toca guitarra", "faz um solo de guitarra"]],
  ["selfie", ["tire uma selfie", "tira uma selfie"]],
  ["malabarismo", ["faça malabarismo", "faz malabarismo"]],
  ["bolhas", ["solte as bolhas", "solta bolhas de sabão", "faça bolhas de sabão"]],
  ["bola", ["vamos jogar bola", "jogue a bola"]],
  ["aviao", ["solte o aviãozinho", "faz um aviãozinho de papel"]],
  ["pega_pega", ["vamos brincar de pega-pega", "pega-pega"]],
  ["pescaria", ["pesque o ponteiro", "pesca o mouse", "vamos brincar de pescaria"]],
  ["chute", ["chute o ponteiro", "chuta o mouse"]],
  ["surfe", ["surfe na janela", "surfa na janela"]],
  ["cama_elastica", ["pule na cama elástica", "pula em cima da janela"]],
  ["cabecada", ["dê uma cabeçada", "dá uma cabeçada na janela"]],
  ["brincar", ["vamos brincar", "brinque comigo", "brinca comigo"]],
];
/** Menos parecido que isto é outra coisa. Medido com frases que não são comandos. */
const PARECIDO = 0.77;
/** Curto demais para errar tanto: "aceite tudo" soa quase como "hackeie tudo". */
const PARECIDO_HACKEAR = 0.85;

/** O comando que soa como esta frase. Os que apagam algo ainda pedem confirmação antes. */
function comandoPeloSom(pedido: string): Comando | null {
  // Uma negação ou uma pergunta sobre o assunto não é um pedido.
  if (/(?<![a-z])(?:nao|nunca|nem)(?![a-z])|^(?:como|por ?que|o que|quando|onde|quem|qual|quais|posso|devo) (?!(?:e que )?(?:es)?ta )/.test(pedido)) return null;
  // A lixeira ele escreve certo; o verbo, nem sempre: "clumpa a lixeira".
  if (/^(?!abr|mostr|ve|olh|cade)\S+ (?:a |minha |a minha )?li(?:x|ch|c)eira$/.test(pedido)) return "lixeira";
  const ouvido = som(pedido);
  let melhor: { comando: Comando; quanto: number } | null = null;
  for (const [comando, jeitos] of JEITOS) {
    for (const jeito of jeitos) {
      const quanto = parecenca(ouvido, som(jeito));
      if (quanto >= (comando === "hackear" ? PARECIDO_HACKEAR : PARECIDO) && quanto > (melhor?.quanto ?? 0)) melhor = { comando, quanto };
    }
  }
  return melhor?.comando ?? null;
}

const JA = "(?: (?:agora|ai|hoje|ja|neste momento|nesse momento|por ai))*";
/** O que ele responde olhando o relógio. Também só vale a frase inteira. */
const PERGUNTAS = (
  [
    [
      `(?:q(?:ue|uais|uantas) horas?(?: que)?(?: (?:sao|e|eh|tem|temos|deu|ta|esta|marca))?|(?:qual (?:e |eh )?)?(?:a |as )?(?:hora(?: certa| atual)?|horas))${JA}`,
      ({ hora }) => dizerHora(hora),
    ],
    [
      `(?:(?:em )?(?:que|qual(?: e| eh)?(?: o)?) (?:dia|data)(?: (?:da semana|do mes))?(?: que)?(?: (?:e|eh|sao|estamos|esta|ta|foi))?|(?:hoje|agora) (?:e|eh) (?:que|qual) (?:dia|data)(?: da semana| do mes)?|(?:qual (?:e |eh )?)?a data(?: atual| de hoje)?)${JA}`,
      ({ dia }) => `Hoje é ${oDia(dia)}.`,
    ],
    [
      "(?:que|qual) dia(?: da semana)?(?: que)?(?: (?:e|eh|vai ser|sera|cai))? amanha",
      ({ dia }) => `Amanhã é ${oDia(somarDias(dia, 1))}.`,
    ],
    [
      "(?:que|qual) dia(?: da semana)?(?: que)?(?: (?:foi|era|e))? ontem",
      ({ dia }) => `Ontem foi ${oDia(somarDias(dia, -1))}.`,
    ],
    [
      `(?:em )?(?:que|qual(?: e| eh)?(?: o)?) (?:mes|ano)(?: que)?(?: (?:e|eh|estamos|esta|ta))?${JA}`,
      ({ dia }) => `Hoje é ${oDia(dia)}.`,
    ],
  ] satisfies [string, (agora: Momento) => string][]
).map(([padrao, responder]) => [regra(`^${ME_DIZ}(?:${padrao})$`), responder] as const);

/** "terça, 22 de dezembro de 2026". */
const oDia = (dia: string) => `${diaPorExtenso(dia).toLowerCase()} de ${dia.slice(0, 4)}`;

/** "São 22:37." À uma e à meia-noite o verbo é outro. */
function dizerHora(hora: string): string {
  if (hora === "00:00") return "É meia-noite em ponto.";
  if (hora === "12:00") return "É meio-dia em ponto.";
  const [horas, minutos] = hora.split(":") as [string, string];
  return `${Number(horas) < 2 ? "É" : "São"} ${Number(horas)}:${minutos}.`;
}

/** Só com "em", "na", "para a": sem isto, "estudar a agenda" perderia o fim. */
const PREPOSICAO = "(?:n[ao]s?|em|pr[ao]s?|para(?: [ao]s?)?|dentro d[ao]s?)(?: minh[ao]s?| meus?)?(?: propri[ao])? ";
const LUGARES: [padrao: string, destino: Destino][] = [
  ["(?:lista|aba) d[eoa]s? (?:tarefas?|afazeres|coisas (?:para|pra|a) fazer)|tarefas|afazeres", "tarefas"],
  ["(?:lista|aba) d[eoa]s? desejos?|desejos", "desejos"],
  ["(?:lista|aba) d[eoa]s? compras?|compras|lista d[eoa] (?:super)?mercado|carrinho", "compras"],
  ["(?:bloco|aba|lista) d[eoa]s? (?:notas?|anotac(?:ao|oes))|notas|anotacoes|bloquinho", "notas"],
  ["agenda|calendario|(?:lista|aba) d[eoa]s? (?:compromissos?|agenda)|compromissos", "compromissos"],
];
/** "uma tarefa: ligar para o João", "um compromisso sexta às 14h". */
const COISAS: [padrao: string, destino: Destino][] = [
  ["tarefas?", "tarefas"],
  ["(?:compromissos?|eventos?|lembretes?)", "compromissos"],
  ["desejos?", "desejos"],
  ["(?:notas?|anotac(?:ao|oes))", "notas"],
];
/**
 * "anote na tela: ligar para o João". Só logo depois do verbo: em "me lembra de passar um pano na tela",
 * a tela é outra. Já "post-it" não deixa dúvida em lugar nenhum.
 */
const POSTIT = "(?:post?|pos)[ -]?it[es]?";
const NO_POSTIT: [padrao: RegExp, lugar: LugarDaNota][] = [
  [regra(`^(?:(?:um |n?um |em um |no )?(?:${POSTIT}) )?na area de trabalho(?: d[oe] (?:computador|pc|windows))?${FIM}`), "area"],
  [regra(`^(?:(?:um |n?um |em um |no )?(?:${POSTIT}) )?(?:fix[oa] )?na tela(?: d[oe] (?:computador|pc))?${FIM}`), "tela"],
  [regra(`^(?:um |num |em um |no )(?:nov[oa] )?${POSTIT}(?: (?:de|para|pra|que|dizendo|escrito))?${FIM}`), "tela"],
  [regra(`${INICIO}(?:num |em um |no )${POSTIT}$`), "tela"],
];

const NUMEROS: Record<string, string> = {
  um: "1", uma: "1", dois: "2", duas: "2", tres: "3", quatro: "4", cinco: "5", seis: "6", sete: "7", oito: "8", nove: "9",
  dez: "10", onze: "11", doze: "12", treze: "13", quatorze: "14", catorze: "14", quinze: "15", dezesseis: "16",
  dezessete: "17", dezoito: "18", dezenove: "19", vinte: "20", trinta: "30", quarenta: "40", cinquenta: "50",
};
const POR_EXTENSO = Object.keys(NUMEROS).join("|");

const MESES = "janeiro|fevereiro|marco|abril|maio|junho|julho|agosto|setembro|outubro|novembro|dezembro";

/** Letras que cabem em uma linha do balão. */
const LINHA = 32;

export function entender(
  frase: string,
  agora: Momento,
  listas: ListaDeCompras[],
  novoId: () => string,
  ordem: number,
  guardado: Guardado = VAZIO,
): Resposta {
  let texto = frase.replace(/["“”«»]/g, "").replace(/\s+/g, " ").trim();
  const tirar = (padrao: RegExp) => {
    const achado = padrao.exec(simplificar(texto));
    if (achado) texto = juntar(texto, { de: achado.index, ate: achado.index + achado[0].length });
    return achado !== null;
  };
  texto = texto.replace(/[ .,!?;:]+$/, "");
  let chamaram = false;
  for (;;) {
    if (tirar(CHAMADO)) chamaram = true;
    else if (!tirar(CORTESIA)) break;
  }
  while (tirar(FAVOR_NO_FIM));

  const pedido = simplificar(texto).replace(/[,!?]/g, "");
  const comando = COMANDOS.find(([padrao]) => padrao.test(pedido));
  if (comando) return { comando: comando[1] };
  const doDev = lerDoDev(pedido);
  if (doDev) return { comando: doDev };
  const desligar = lerDesligar(texto, agora);
  if (desligar) return { comando: desligar };
  const pergunta = PERGUNTAS.find(([padrao]) => padrao.test(pedido));
  if (pergunta) return { resposta: pergunta[1](agora) };
  const doPc = lerDoPc(numerosDaHora(texto), agora);
  if (doPc) return doPc;
  const dasListas = perguntar(pedido, agora, guardado);
  if (dasListas) return { resposta: dasListas };
  const concluido = concluir(texto, /\?\W*$/.test(frase), guardado, Date.now());
  // Só reclama de não ter achado com quem falou com ele.
  if (concluido && "resposta" in concluido && chamaram) return concluido;
  if (concluido && "feito" in concluido) return { ...concluido, linhas: emLinhas(concluido.nomes, concluido.detalhe) };

  const dito = texto;
  // "daqui a 20 minutos me lembra de tirar o bolo": a hora veio antes do pedido.
  const antes = /^(.{3,40}?)[ ,]+(?=(?:me )?(?:lembr|avis)(?:a|e|ar) )/u.exec(simplificar(texto));
  if (antes) {
    const hora = numerosDaHora(texto.slice(0, antes[1]!.length));
    if (!lerCompromisso(hora, agora).texto) texto = `${texto.slice(antes[0].length)} ${hora}`;
  }
  let jeito: (typeof VERBOS)[number][1] | null = null;
  for (const [padrao, qual] of VERBOS) {
    if (!tirar(padrao)) continue;
    jeito = qual;
    break;
  }
  const onde = jeito === "comprar" ? null : acharPostit(texto, jeito) ?? acharLugar(texto, listas);
  if (onde) texto = juntar(texto, onde);
  // "adicione na lista de tarefas para programar um site"
  while (tirar(/^(?:(?:que|para|pra|o seguinte|a seguinte|assim|ai|um item|o item|uma tarefa|a tarefa)(?![\p{L}\p{N}])|[ ,.:;-])[ ,.:;-]*/u));
  texto = texto.replace(/[ ,.:;-]+$/, "");
  if (!jeito && !onde) {
    // Sem o nome dele, pode ser só alguém conversando por perto: a frase não vai a lugar nenhum.
    if (!chamaram || !/\p{L}{2}/u.test(dito)) return { falta: "nada" };
    const soa = comandoPeloSom(pedido);
    if (soa) return { comando: soa };
    return { conversa: maiuscula(dito) + (/\?\W*$/.test(frase) ? "?" : ".") };
  }
  if (!texto) return { falta: "nada" };

  texto = numerosDaHora(texto);
  if (jeito === "timer") {
    const comEm = texto.replace(/^(?:de|para|pra) (?=(?:\d|uma? |meia ))/i, "em ");
    if (lerCompromisso(comEm, agora).daquiA !== null) texto = comEm;
  }
  const quando = lerCompromisso(texto, agora);
  const temQuando = quando.dia !== null || quando.hora !== null;
  const destino = onde?.destino ?? (
    jeito === "comprar" ? "compras"
    : jeito === "agenda" || ((jeito === "lembrar" || jeito === "timer") && temQuando) ? "compromissos"
    : jeito === "anotar" && !temQuando ? "notas"
    : "tarefas"
  );

  switch (destino) {
    case "compromissos": {
      const { hora } = quando;
      const repetir = quando.repetir ?? "nunca";
      // Só a hora já diz o dia: a próxima vez em que ela chegar.
      const pelaHora = hora && (hora > agora.hora ? agora.dia : somarDias(agora.dia, 1));
      const dia = quando.dia ?? pelaHora;
      const nome = semComeco(quando.texto) || (jeito === "timer" ? "Timer" : quando.daquiA !== null ? "Lembrete" : "");
      if (!dia) return { falta: "dia" };
      if (!nome) return { falta: "nada" };
      const deSempre = avisosDeSempre({ dia, hora, repetir }, agora);
      const pedidos = quando.avisos ?? (
        jeito !== "lembrar" && jeito !== "timer" || !hora ? deSempre
        : quando.daquiA === null ? deSempre | AVISO.naHora
        : AVISO.naHora
      );
      const avisos = pedidos && (pedidos & avisosPossiveis(hora) || deSempre);
      const registro: Compromisso = {
        id: novoId(), texto: maiuscula(nome), dia: contarDe(dia, repetir, agora.dia), hora, repetir, avisos,
      };
      const detalhe = quando.daquiA !== null && hora
        ? `Daqui a ${duracao(quando.daquiA)}, ${as(hora)}`
        : diaParaConferir(dia, agora.dia) + (hora ? `, ${escreverHora(hora)}` : "");
      return { tipo: destino, registros: [registro], linhas: emLinhas(registro.texto, detalhe) };
    }
    case "compras": {
      const lista = onde?.lista ?? listas.find((l) => l.id === "mercado") ?? listas[0];
      // Sem nenhuma lista de compras, ainda dá para não perder o pedido.
      if (!lista) return tarefa(`Comprar ${texto}`);
      const registros = separar(texto).map((item, i): Compra => {
        const { texto: nome, ...resto } = lerCompra(numeroNoComeco(item));
        return { id: novoId(), lista: lista.id, texto: maiuscula(nome), ...resto, ordem: ordem + i, comprado_em: null };
      });
      const nomes = registros.map((r) =>
        r.quantidade === null ? r.texto : `${escreverQuantidade(r.quantidade, r.unidade)} ${r.texto.toLowerCase()}`);
      return { tipo: destino, registros, linhas: emLinhas(nomes.join(", "), `Na lista ${lista.nome}`) };
    }
    case "desejos": {
      const { texto: nome, ...resto } = lerDesejo(texto);
      const registro: Desejo = {
        id: novoId(), texto: maiuscula(nome), ...resto, prioridade: 1, ordem, realizado_em: null,
      };
      const preco = resto.centavos === null ? "" : escreverPreco(resto.centavos).replace(/\s/, " ");
      return { tipo: destino, registros: [registro], linhas: emLinhas(registro.texto, preco) };
    }
    case "notas": {
      const lugar = onde?.postit ?? "app";
      const registro: Nota = {
        id: novoId(), texto: maiuscula(texto), fixada: 0, lugar, cor: "amarelo", alterado_em: Date.now(),
      };
      const detalhe = { app: "", area: "Na área de trabalho", tela: "Fixa na tela" }[lugar];
      return { tipo: destino, registros: [registro], linhas: emLinhas(registro.texto, detalhe) };
    }
    default:
      return tarefa(texto);
  }

  function tarefa(digitado: string): Anotado {
    const { texto: nome, prazo, prioridade } = lerTarefa(digitado, agora.dia);
    const registro: Tarefa = {
      id: novoId(), texto: maiuscula(semComeco(nome) || nome), prazo, prioridade, ordem, concluida_em: null,
    };
    return {
      tipo: "tarefas",
      registros: [registro],
      linhas: emLinhas(registro.texto, prazo ? diaParaConferir(prazo, agora.dia) : ""),
    };
  }
}

/** O que sobra da frase sem este pedaço. */
function juntar(texto: string, { de, ate }: Pedaco): string {
  const antes = texto.slice(0, de).replace(/[ ,.:;-]+$/, "");
  const depois = texto.slice(ate).replace(/^[ ,.:;-]+/, "");
  return `${antes} ${depois}`.trim();
}

type Onde = Pedaco & { destino: Destino; lista?: ListaDeCompras; postit?: LugarDaNota };

function acharPostit(texto: string, jeito: string | null): Onde | null {
  if (jeito !== "anotar" && jeito !== "outro") return null;
  const simples = simplificar(texto).replace(/[ .!?]+$/, "");
  for (const [padrao, postit] of NO_POSTIT) {
    const achado = padrao.exec(simples);
    if (achado) return { de: achado.index, ate: achado.index + achado[0].length, destino: "notas", postit };
  }
  return null;
}

/** Onde anotar, se a frase disser. No começo dela vale mais que no fim. */
function acharLugar(texto: string, listas: ListaDeCompras[]): Onde | null {
  const simples = simplificar(texto);
  const daPessoa = listas.map((lista) => {
    const nome = simplificar(lista.nome).replace(/[^\p{L}\p{N} ]/gu, ".");
    return { padrao: `lista (?:(?:de compras )?d[eoa]s? )?${nome}`, destino: "compras" as const, lista };
  });
  const lugares: { padrao: string; destino: Destino; lista?: ListaDeCompras }[] = [
    ...LUGARES.map(([padrao, destino]) => ({ padrao, destino })),
    ...daPessoa,
  ];
  const procurar = (montar: (padrao: string) => string, onde: typeof lugares) => {
    let melhor: Onde | null = null;
    for (const { padrao, ...resto } of onde) {
      const achado = regra(montar(padrao)).exec(simples);
      if (!achado) continue;
      const pedaco = { de: achado.index, ate: achado.index + achado[0].length, ...resto };
      // O mais comprido sabe mais: "lista de compras da farmácia" vence "lista de compras".
      if (!melhor || pedaco.de < melhor.de || (pedaco.de === melhor.de && pedaco.ate > melhor.ate)) melhor = pedaco;
    }
    return melhor;
  };
  const coisas = COISAS.map(([padrao, destino]) => ({ padrao, destino }));
  return (
    procurar((p) => `^(?:${PREPOSICAO})?(?:${p})${FIM}`, lugares) ??
    procurar((p) => `^(?:(?:uma?|a|o|esta|este|essa|esse) )?(?:nov[ao] )?(?:${p})${FIM}(?: (?:de|para|pra|que))?${FIM}`, coisas) ??
    procurar((p) => `${INICIO}${PREPOSICAO}(?:${p})${FIM}`, lugares)
  );
}

/** "de pagar a luz", "que tem reunião": o que sobra depois de tirar a data. */
const semComeco = (texto: string) => texto.replace(/^(?:(?:de|que|para|pra|e|eu)(?![\p{L}\p{N}])|[ ,.:;-])+[ ,]*/iu, "").trim();

/** "20 min", "1h30". */
const duracao = (minutos: number) =>
  minutos < 60 ? `${minutos} min` : `${Math.floor(minutos / 60)}h${minutos % 60 ? String(minutos % 60).padStart(2, "0") : ""}`;

/** "às três da tarde" e "daqui a dez minutos" com o número em algarismos. */
function numerosDaHora(texto: string): string {
  const trocar = (padrao: string) => {
    for (;;) {
      const achado = regra(padrao).exec(simplificar(texto));
      if (!achado) return;
      const numero = achado[1]!;
      const de = achado.index + achado[0].indexOf(numero);
      texto = texto.slice(0, de) + NUMEROS[numero] + texto.slice(de + numero.length);
    }
  };
  // "vinte e cinco minutos", "vinte e cinco de maio"
  const composto = regra(`${INICIO}(vinte|trinta|quarenta|cinquenta) e (um|uma|dois|duas|tres|quatro|cinco|seis|sete|oito|nove)(?= ?(?:min|seg|h|dias?|de (?:${MESES})))`);
  for (let achado; (achado = composto.exec(simplificar(texto))); ) {
    const numero = Number(NUMEROS[achado[1]!]) + Number(NUMEROS[achado[2]!]);
    texto = texto.slice(0, achado.index) + numero + texto.slice(achado.index + achado[0].length);
  }
  trocar(`${INICIO}(?:as|para as|pras|ate as) (${POR_EXTENSO})${FIM}`);
  trocar(`${INICIO}(${POR_EXTENSO}) (?:min|minut(?:o|inho)s?|segundos?|horas?|dias?|semanas?|da (?:manha|tarde|noite|madrugada))${FIM}`);
  trocar(`${INICIO}dia (${POR_EXTENSO})${FIM}`);
  trocar(`${INICIO}(${POR_EXTENSO}) de (?:${MESES})${FIM}`);
  return texto;
}

/** "dois leites", "meio quilo de carne", "meia dúzia de ovos". */
function numeroNoComeco(item: string): string {
  const simples = simplificar(item);
  if (/^meia duzia de /.test(simples)) return `6 ${item.slice(14)}`;
  if (/^mei[ao] /.test(simples)) return `0,5 ${item.slice(5)}`;
  // "um leite" é só leite; "uma caixa de leite" tem unidade.
  const [primeira = ""] = simples.split(" ");
  const numero = Object.hasOwn(NUMEROS, primeira) ? NUMEROS[primeira] : undefined;
  if (!numero) return item;
  const resto = item.slice(primeira.length + 1);
  const comNumero = `${numero} ${resto}`;
  return numero === "1" && lerCompra(comNumero).unidade === null ? resto : comNumero;
}

/** "leite, pão e ovos" são três compras. */
const separar = (texto: string) => {
  // Entre números a vírgula é decimal: "1,5 kg de carne".
  const partes = texto.split(/,(?!\d)\s*(?:e )?|(?<=\S) e (?=\S)/iu).map((p) => semComeco(p.trim())).filter(Boolean);
  return partes.length > 0 ? partes : [texto];
};

/** As duas linhas do balão. Sem detalhe, um texto comprido usa as duas. */
function emLinhas(texto: string, detalhe: string): [string, string] {
  if (detalhe || texto.length <= LINHA) return [cortar(texto), cortar(detalhe)];
  const espaco = texto.lastIndexOf(" ", LINHA);
  const quebra = espaco > 0 ? espaco : LINHA;
  return [texto.slice(0, quebra), cortar(texto.slice(quebra).trim())];
}

const cortar = (texto: string) => (texto.length <= LINHA ? texto : `${texto.slice(0, LINHA - 1).trimEnd()}…`);
