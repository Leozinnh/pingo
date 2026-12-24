/**
 * Entende o que a pessoa disse ao Pingo: "Ei Pingo, adicione na lista de tarefas, programar um
 * novo site." Vira o registro certo na lista certa. Não conhece a tela nem o disco, por isso é
 * testado sozinho, em `painel/testes`.
 *
 * Na dúvida não anota nada: um registro inventado atrapalha mais que repetir a frase.
 */
import type { Compra, Compromisso, Desejo, ListaDeCompras, Nota, Tarefa } from "./dados";
import {
  AVISO, diaParaConferir, diaPorExtenso, escreverHora, escreverPreco, escreverQuantidade, lerCompra, lerCompromisso, lerDesejo,
  lerTarefa, maiuscula, simplificar, somarDias, type Momento,
} from "./leitura.ts";
import { avisosDeSempre, avisosPossiveis, contarDe } from "./repeticao.ts";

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
  | "abracadabra" | "hackear" | "piada" | "danca";
/**
 * `resposta`: ele mesmo sabe responder, sem internet. `conversa`: falaram com ele, mas não é nada que ele
 * conheça; é a frase sem o nome dele. `falta: "dia"`: é da agenda, mas não disseram quando.
 */
export type Resposta =
  | Anotado
  | { comando: Comando }
  | { resposta: string }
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
const FAVOR_NO_FIM = regra("[ ,.;-]+(?:por favor|ta bom|ta|ok|obrigad[ao]|valeu|pingo)[ .!?]*$");

/** O verbo já diz para onde vai, se a pessoa não disser. */
const VERBOS: [padrao: RegExp, jeito: "agenda" | "lembrar" | "anotar" | "comprar" | "outro"][] = (
  [
    ["(?:me )?lembr(?:a|e|ar)(?:-me| me| eu)?(?: d[eo]| que)?|(?:me )?avis(?:a|e|ar)(?:-me| me| eu)?(?: d[eo]| que)?", "lembrar"],
    ["(?:agend(?:a|e|ar)|marc(?:a|ar)|marque)(?: ai)?", "agenda"],
    ["(?:anot(?:a|e|ar)|escrev(?:e|a|er))(?: ai)?", "anotar"],
    ["compr(?:a|e|ar)", "comprar"],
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
/**
 * Só vale a frase inteira: "adicione na lista de tarefas limpar o cache" continua sendo uma tarefa,
 * e "limpar o cache do cliente amanhã" não apaga nada.
 */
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
      "(?:(?:ativ|lig)(?:a|e|ar) (?:o )?)?modo (?:hacker|raquer|raker)|(?:[hr]a(?:ck|c|k|qu)(?:e{0,2}i(?:a|e|ar|o)?|e|ear|er)|a(?:ck|qu)ei[ae])(?: (?:ai|tudo|ele|(?:o |a |ao |esse |este |essa )?(?:meu |minha )?(?:computador|pc|sistema|maquina|notebook|nasa|mundo)))?",
      "hackear",
    ],
    ["(?:(?:me )?(?:cont(?:a|e|ar)|fal(?:a|e|ar)|diz|diga|mand(?:a|e|ar)|solt(?:a|e|ar))(?: ai)?(?: pra mim)? )(?:(?:uma|outra|mais uma|a) )?piadas?", "piada"],
    ["(?:danc(?:a|e|ar)|fa(?:z|ca) (?:uma )?(?:festa|danca|dancinha))(?: (?:pra mim|comigo|um pouco|um pouquinho))?", "danca"],
  ] as const
).map(([padrao, comando]) => [regra(`^(?:${padrao})(?: (?:agora|ai|hoje))?$`), comando]);

const ME_DIZ =
  "(?:(?:voce )?sabe(?: me)?(?: dizer| falar)?(?: ai)? |(?:me )?(?:diz|diga|dizer|fala|fale|falar|conta|informa|mostra|ve)(?: ai)?(?: pra mim| para mim)? )?";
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

const NUMEROS: Record<string, string> = {
  um: "1", uma: "1", dois: "2", duas: "2", tres: "3", quatro: "4", cinco: "5", seis: "6", sete: "7", oito: "8", nove: "9",
  dez: "10", onze: "11", doze: "12", treze: "13", quatorze: "14", catorze: "14", quinze: "15", dezesseis: "16",
  dezessete: "17", dezoito: "18", dezenove: "19", vinte: "20", trinta: "30", quarenta: "40", cinquenta: "50",
};
const POR_EXTENSO = Object.keys(NUMEROS).join("|");

/** Letras que cabem em uma linha do balão. */
const LINHA = 32;

export function entender(
  frase: string,
  agora: Momento,
  listas: ListaDeCompras[],
  novoId: () => string,
  ordem: number,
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
  const pergunta = PERGUNTAS.find(([padrao]) => padrao.test(pedido));
  if (pergunta) return { resposta: pergunta[1](agora) };

  const dito = texto;
  let jeito: (typeof VERBOS)[number][1] | null = null;
  for (const [padrao, qual] of VERBOS) {
    if (!tirar(padrao)) continue;
    jeito = qual;
    break;
  }
  const onde = jeito === "comprar" ? null : acharLugar(texto, listas);
  if (onde) texto = juntar(texto, onde);
  // "adicione na lista de tarefas para programar um site"
  while (tirar(/^(?:(?:que|para|pra|o seguinte|a seguinte|assim|ai|um item|o item|uma tarefa|a tarefa)(?![\p{L}\p{N}])|[ ,.:;-])[ ,.:;-]*/u));
  texto = texto.replace(/[ ,.:;-]+$/, "");
  if (!jeito && !onde) {
    // Sem o nome dele, pode ser só alguém conversando por perto: a frase não vai a lugar nenhum.
    if (!chamaram || !/\p{L}{2}/u.test(dito)) return { falta: "nada" };
    return { conversa: maiuscula(dito) + (/\?\W*$/.test(frase) ? "?" : ".") };
  }
  if (!texto) return { falta: "nada" };

  const quando = lerCompromisso(numerosDaHora(texto), agora);
  const temQuando = quando.dia !== null || quando.hora !== null;
  const destino = onde?.destino ?? (
    jeito === "comprar" ? "compras"
    : jeito === "agenda" || (jeito === "lembrar" && temQuando) ? "compromissos"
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
      const nome = semComeco(quando.texto);
      if (!dia) return { falta: "dia" };
      if (!nome) return { falta: "nada" };
      const deSempre = avisosDeSempre({ dia, hora, repetir }, agora);
      const pedidos = quando.avisos ?? (jeito === "lembrar" && hora ? deSempre | AVISO.naHora : deSempre);
      const avisos = pedidos && (pedidos & avisosPossiveis(hora) || deSempre);
      const registro: Compromisso = {
        id: novoId(), texto: maiuscula(nome), dia: contarDe(dia, repetir, agora.dia), hora, repetir, avisos,
      };
      const detalhe = diaParaConferir(dia, agora.dia) + (hora ? `, ${escreverHora(hora)}` : "");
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
      const registro: Nota = { id: novoId(), texto: maiuscula(texto), fixada: 0, alterado_em: Date.now() };
      return { tipo: destino, registros: [registro], linhas: emLinhas(registro.texto, "") };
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

/** Onde anotar, se a frase disser. No começo dela vale mais que no fim. */
function acharLugar(texto: string, listas: ListaDeCompras[]): (Pedaco & { destino: Destino; lista?: ListaDeCompras }) | null {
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
    let melhor: (Pedaco & { destino: Destino; lista?: ListaDeCompras }) | null = null;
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
  trocar(`${INICIO}(?:as|para as|pras|ate as) (${POR_EXTENSO})${FIM}`);
  trocar(`${INICIO}(${POR_EXTENSO}) (?:min|minutos?|horas?|dias?|semanas?|da (?:manha|tarde|noite|madrugada))${FIM}`);
  trocar(`${INICIO}dia (${POR_EXTENSO})${FIM}`);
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
