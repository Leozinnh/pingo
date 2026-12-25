/**
 * Entende o que a pessoa digita: datas ("pagar luz amanhã"), horas ("dentista sexta 14h"),
 * quantidades ("2 leite") e preços ("teclado R$ 350"). Não conhece a tela, por isso é testado
 * sozinho, em `painel/testes`.
 *
 * Os dias são textos "AAAA-MM-DD", que já se comparam em ordem e não mudam com o fuso.
 */

const SEMANA = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];
export const MESES = [
  "janeiro", "fevereiro", "março", "abril", "maio", "junho",
  "julho", "agosto", "setembro", "outubro", "novembro", "dezembro",
];

const doisDigitos = (n: number) => String(n).padStart(2, "0");
const escrever = (ano: number, mes: number, dia: number) => `${ano}-${doisDigitos(mes)}-${doisDigitos(dia)}`;
export const maiuscula = (texto: string) => texto.charAt(0).toUpperCase() + texto.slice(1);

export function hoje(agora = new Date()): string {
  return escrever(agora.getFullYear(), agora.getMonth() + 1, agora.getDate());
}

/** Em UTC, onde todo dia tem 24 horas. */
const abrir = (dia: string) => new Date(`${dia}T00:00Z`);

export function somarDias(dia: string, quantos: number): string {
  const data = abrir(dia);
  data.setUTCDate(data.getUTCDate() + quantos);
  return data.toISOString().slice(0, 10);
}

/** Quantos dias há de um até o outro. */
export const diferenca = (de: string, ate: string) => (abrir(ate).getTime() - abrir(de).getTime()) / 86_400_000;

/** O dia, se ele existir no calendário: 31/02 não existe. */
export function montarDia(ano: number, mes: number, dia: number): string | null {
  const texto = escrever(ano, mes, dia);
  const data = abrir(texto);
  return !Number.isNaN(data.getTime()) && data.toISOString().startsWith(texto) ? texto : null;
}

/** "Hoje", "Amanhã", "Sexta, 26/12", e com o ano se não for este. */
export function nomeDoDia(dia: string, agora: string): string {
  const falta = diferenca(agora, dia);
  if (falta === 0) return "Hoje";
  if (falta === 1) return "Amanhã";
  if (falta === -1) return "Ontem";
  const [ano, mes, numero] = dia.split("-");
  if (ano !== agora.slice(0, 4)) return `${numero}/${mes}/${ano}`;
  const semana = SEMANA[abrir(dia).getUTCDay()]!;
  return falta > 0 ? `${maiuscula(semana)}, ${numero}/${mes}` : `${numero}/${mes}`;
}

/** O que foi entendido, com a data à vista para conferir: "Amanhã, quarta 23/12". */
export function diaParaConferir(dia: string, agora: string): string {
  const nome = nomeDoDia(dia, agora);
  if (nome === "Hoje" || nome.includes(", ")) return nome;
  const semana = SEMANA[abrir(dia).getUTCDay()]!;
  // "20/12" e "05/01/2027" só ganham o dia da semana.
  if (nome.includes("/")) return `${maiuscula(semana)}, ${nome}`;
  const [, mes, numero] = dia.split("-");
  return `${nome}, ${semana} ${numero}/${mes}`;
}

/** "Terça, 22 de dezembro". */
export function diaPorExtenso(dia: string): string {
  const data = abrir(dia);
  return `${maiuscula(SEMANA[data.getUTCDay()]!)}, ${data.getUTCDate()} de ${MESES[data.getUTCMonth()]}`;
}

/** Sem acentos nem maiúsculas, para comparar. O tamanho do texto não muda. */
export const simplificar = (texto: string) =>
  texto.replace(/[^\0-\x7f]/g, (letra) => letra.normalize("NFD").charAt(0)).toLowerCase();

// O `\b` das expressões regulares não conhece acentos.
const INICIO = "(?<![\\p{L}\\p{N}/])";
const FIM = "(?![\\p{L}\\p{N}/])";
/** "para sexta", "até o dia 25", "na segunda": sai junto com a data. */
const ANTES = "(?:(?:para|pra|pro|ate|em|no|na|neste|nesta|esse|essa|este|esta) )?(?:o |a )?";
/** "segunda via", "terça parte": não são dias. */
const DIAS_DA_SEMANA = "domingo|segunda|terca|quarta|quinta|sexta|sabado";
const NAO_E_DIA = "(?! (?:via|vez|parte|etapa|fase|opcao|chance|versao|serie|tentativa|mao|camada|dose|rodada)s?\\b)";

type Regra = [padrao: string, achar: (partes: string[], agora: string) => string | null];

const REGRAS: Regra[] = [
  ["depois de amanha", (_, agora) => somarDias(agora, 2)],
  ["amanha", (_, agora) => somarDias(agora, 1)],
  ["hoje(?! em dia)", (_, agora) => agora],
  [
    "(?:daqui(?: a)?|em) (\\d{1,3}) (dia|semana)s?",
    ([, quantos, unidade]) => (quantos ? unidade === "dia" ? `+${quantos}` : `+${Number(quantos) * 7}` : null),
  ],
  ["semana que vem", (_, agora) => somarDias(agora, 7 - ((abrir(agora).getUTCDay() + 6) % 7))],
  [
    `(proxim[oa] )?(${DIAS_DA_SEMANA})(?:-feira| feira)?${NAO_E_DIA}( que vem)?`,
    ([, , nome, queVem], agora) => {
      const alvo = SEMANA.findIndex((dia) => simplificar(dia) === nome);
      const semana = abrir(agora).getUTCDay();
      if (queVem) {
        // O dia pedido na semana seguinte, que começa na segunda.
        return somarDias(agora, 7 - ((semana + 6) % 7) + ((alvo + 6) % 7));
      }
      return somarDias(agora, (alvo - semana + 7) % 7 || 7);
    },
  ],
  [
    "(?:dia )?(\\d{1,2})/(\\d{1,2})(?:/(\\d{4}|\\d{2}))?(?! ?(?:kg|g|l|ml|litros?|xicaras?|metros?|m)\\b)",
    ([, dia, mes, ano], agora) => completarAno(Number(dia), Number(mes), ano, agora),
  ],
  [
    `(?:dia )?(\\d{1,2})[ºo°]? de (jan|fev|mar|abr|mai|jun|jul|ago|set|out|nov|dez)[a-z]*(?: de (\\d{4}))?`,
    ([, dia, mes, ano], agora) =>
      completarAno(Number(dia), MESES.findIndex((nome) => nome.startsWith(mes === "mar" ? "março" : mes!)) + 1, ano, agora),
  ],
  [
    "dia (\\d{1,2})(?! de)",
    ([, dia], agora) => {
      // O próximo dia com este número; pula o mês que não o tem.
      const [ano, mes] = agora.split("-").map(Number) as [number, number];
      for (let i = 0; i < 12; i++) {
        const achado = montarDia(ano + Math.floor((mes - 1 + i) / 12), ((mes - 1 + i) % 12) + 1, Number(dia));
        if (achado && achado >= agora) return achado;
      }
      return null;
    },
  ],
];

/** Sem ano, vale a próxima vez que a data acontecer. */
function completarAno(dia: number, mes: number, ano: string | undefined, agora: string): string | null {
  if (ano) return montarDia(Number(ano) + (ano.length === 2 ? 2000 : 0), mes, dia);
  const deste = Number(agora.slice(0, 4));
  // Até oito anos adiante, por causa do 29 de fevereiro.
  for (let a = deste; a <= deste + 8; a++) {
    const achado = montarDia(a, mes, dia);
    if (achado && achado >= agora) return achado;
  }
  return null;
}

const PADROES = REGRAS.map(([padrao, achar]) => ({
  padrao: new RegExp(`${INICIO}${ANTES}${padrao}${FIM}`, "u"),
  achar,
}));

export interface TarefaLida {
  texto: string;
  prazo: string | null;
  /** O pedaço do texto que virou data. */
  trecho: string;
  prioridade: number;
}

/**
 * Separa a data e os "!" do resto. Se não sobrar nada, o texto fica como está: uma tarefa
 * chamada "Hoje" é melhor que uma tarefa sem nome.
 */
export function lerTarefa(digitado: string, agora: string, comData = true): TarefaLida {
  let texto = arrumar(digitado);
  let prioridade = 0;
  const exclamacoes = /(?:^|\s)(!{1,3})(?=\s|$)/.exec(texto);
  if (exclamacoes) {
    const resto = arrumar(texto.replace(exclamacoes[0], " "));
    if (resto) [texto, prioridade] = [resto, Math.min(exclamacoes[1]!.length, 2)];
  }
  const achado = comData ? acharDia(texto, agora) : null;
  return achado
    ? { texto: achado.texto, prazo: achado.dia, trecho: achado.trecho, prioridade }
    : { texto, prazo: null, trecho: "", prioridade };
}

/** A primeira data do texto, e o que sobra dele sem ela. */
function acharDia(texto: string, agora: string, podeSobrarNada = false) {
  const simples = simplificar(texto);
  for (const { padrao, achar } of PADROES) {
    const achado = padrao.exec(simples);
    if (!achado) continue;
    let dia = achar(achado as string[], agora);
    if (dia?.startsWith("+")) dia = somarDias(agora, Number(dia));
    const { resto, trecho } = tirar(texto, achado);
    if (dia && (resto || podeSobrarNada)) return { texto: resto, dia, trecho };
  }
  return null;
}

/** Separa do texto o pedaço achado na versão simplificada dele, que tem o mesmo tamanho. */
function tirar(texto: string, achado: RegExpExecArray) {
  const fim = achado.index + achado[0].length;
  const resto = arrumar(`${texto.slice(0, achado.index)} ${texto.slice(fim)}`).replace(/^[,;:-] ?| ?[,;:-]$/g, "");
  return { resto, trecho: texto.slice(achado.index, fim) };
}

const arrumar = (texto: string) => texto.replace(/\s+/g, " ").trim();

/** Um instante no relógio da parede: "AAAA-MM-DD" e "HH:MM". */
export interface Momento {
  dia: string;
  hora: string;
  /** Só o relógio de verdade conta os segundos: "em 20 minutos" não pode avisar aos 19 e pouco. */
  segundos?: number;
}

export const momento = (agora = new Date()): Momento => ({
  dia: hoje(agora),
  hora: `${doisDigitos(agora.getHours())}:${doisDigitos(agora.getMinutes())}`,
  segundos: agora.getSeconds(),
});

export function somarMinutos({ dia, hora }: Momento, minutos: number): Momento {
  const data = new Date(`${dia}T${hora}Z`);
  data.setUTCMinutes(data.getUTCMinutes() + minutos);
  const texto = data.toISOString();
  return { dia: texto.slice(0, 10), hora: texto.slice(11, 16) };
}

/** "14h" ou "9h30". */
export const escreverHora = (hora: string) => `${Number(hora.slice(0, 2))}h${hora.endsWith("00") ? "" : hora.slice(3)}`;

export type Repetir = "nunca" | "semana" | "mes" | "ano";
/** Os avisos de um compromisso são a soma destes números, como em `src-tauri/src/agenda/contas.rs`. */
export const AVISO = { naHora: 1, dezMinutos: 2, umaHora: 4, umDia: 8 } as const;

type Parte = "dia" | "hora" | "repetir" | "avisos";

export interface CompromissoLido {
  texto: string;
  dia: string | null;
  hora: string | null;
  repetir: Repetir | null;
  avisos: number | null;
  /** "em 20 minutos": quantos minutos faltam. */
  daquiA: number | null;
  /** Os pedaços do texto que viraram cada coisa. */
  trechos: Record<Parte, string>;
}

const regra = (padrao: string) => new RegExp(`${INICIO}${padrao}${FIM}`, "u");

const ANTECEDENCIA =
  "(?:(?:10|dez) ?min(?:utos?)?(?: antes)?|(?:1|uma) ?h(?:ora)?(?: antes)?|(?:1|um) dia(?: antes)?" +
  "|na vespera|no dia anterior|na (?:mesma )?hora(?! d[aeo]s? )|no dia(?! \\d))";
const AVISAR = regra(
  `(?:(?:e |para |pra )?(?:me )?(?:avisa|avise|avisar|lembra|lembre|lembrar)(?:-me| me)? )(${ANTECEDENCIA}(?:(?:,| e|, e) ${ANTECEDENCIA})*)`,
);
const NAO_AVISAR = regra("(?:sem avisos?|nao (?:me )?avis(?:a|e|ar))(?! )");

/** "toda sexta" e "todo dia 5" dizem de uma vez o dia e a repetição. */
const TODA_SEXTA = regra(`tod[ao]s?(?: [ao]s)? (${DIAS_DA_SEMANA})s?(?:-feiras?| feiras?)?`);
const TODO_DIA_5 = regra("todo(?: o)? dia (\\d{1,2})(?! ?(?:h|:))");
const REPETICOES: [padrao: RegExp, repetir: Repetir][] = [
  [regra("(?:tod[ao]s?(?: as)? semanas?|semanalmente|a cada semana)"), "semana"],
  [regra("(?:todo(?:s os)? (?:mes|meses)|mensalmente|a cada mes)"), "mes"],
  [regra("(?:todo(?:s os)? anos?|anualmente|a cada ano)"), "ano"],
];

// O "às" com crase vira "@s" antes de comparar: ele anuncia uma hora, e "as 14 cadeiras" não.
const AS = "(?:(?:a partir d|d|para |pra |ate )?[@a]s )?";
const PERIODO = "(?: (?:da|de) (manha|tarde|noite|madrugada))?";
/** "curso de 8h" e "por 2h" são duração. "2h antes" é de um aviso que não existe. */
const NAO_E_DURACAO = "(?<!(?:de|por|durante|cada) )";
const HORAS = [
  `${NAO_E_DURACAO}${AS}(\\d{1,2})(?:h|:)(\\d{2})(?: ?(?:hs?|hrs|min))?${PERIODO}`,
  `${NAO_E_DURACAO}${AS}(\\d{1,2}) ?(?:hs?|hrs?|horas?)(?: e (meia))?${PERIODO}(?! antes)`,
  `(?:a partir d|d)?@s (\\d{1,2})(?: e (meia))?${PERIODO}`,
  `as (\\d{1,2})(?: e (meia))?${PERIODO}$`,
  `(\\d{1,2})(?: e (meia))? da (manha|tarde|noite|madrugada)`,
  "(?:ao )?(meio)[- ]dia(?: e (meia))?",
].map(regra);
/** "14h às 16h": só o começo vira hora, e o texto fica inteiro para não perder o fim. */
const ATE = /^ ?(?:-|ate|a|[@a]s)(?: [@a]s)? ?\d{1,2}(?:[:h]| |$)/;
/** "em 20 minutos", "daqui a uma hora e meia", "daqui a 1h30". */
const DAQUI_A = regra(
  "(?:(?:daqui(?: a)?|em|dentro de) (\\d{1,3}|uma?|meia) ?(seg(?:undos?)?|min(?:ut(?:o|inho)s?)?|h(?:oras?|rs?|s)?)(?: e (?:(meia)|(\\d{1,2}) ?min(?:utos?)?))?" +
    "|daqui(?: a)? (\\d{1,2})h(\\d{2}))",
);
/** Até aqui, quem disse "em 20 minutos" quer ser chamado na hora, e não antes. */
const LOGO = 60;

const comCrase = (texto: string) => simplificar(texto.replace(/às /gi, "@s "));

/**
 * Separa a data, a hora, a repetição e os avisos do nome do compromisso. O que estiver em
 * `recusados` não é procurado, e continua no texto. Sem nada além da data, o texto sai vazio.
 */
export function lerCompromisso(
  digitado: string,
  agora: Momento,
  recusados: Partial<Record<Parte, boolean>> = {},
): CompromissoLido {
  const lido: CompromissoLido = {
    texto: arrumar(digitado),
    dia: null,
    hora: null,
    repetir: null,
    avisos: null,
    daquiA: null,
    trechos: { dia: "", hora: "", repetir: "", avisos: "" },
  };
  /** Procura no que ainda não foi entendido. Se `usar` recusar o que foi achado, o texto não muda. */
  const procurar = (padrao: RegExp, usar: (partes: string[]) => Parte[] | null) => {
    const achado = padrao.exec(comCrase(lido.texto));
    const partes = achado && usar(achado as string[]);
    if (!partes) return false;
    const { resto, trecho } = tirar(lido.texto, achado);
    lido.texto = resto;
    for (const parte of partes) lido.trechos[parte] = trecho;
    return true;
  };

  // Os avisos primeiro: "avisar 1h antes" não é uma hora do dia.
  if (!recusados.avisos) {
    procurar(NAO_AVISAR, () => ((lido.avisos = 0), ["avisos"])) ||
      procurar(AVISAR, ([, quais]) => ((lido.avisos = lerAvisos(quais!)), ["avisos"]));
  }
  if (!recusados.dia && !recusados.hora) {
    procurar(DAQUI_A, ([, quantos, unidade, meia, minutos, horas, resto]) => {
      const numero = quantos?.startsWith("um") ? 1 : quantos === "meia" ? 0.5 : Number(quantos);
      const porUnidade = { h: 60, m: 1, s: 1 / 60 }[unidade?.[0] ?? "h"]!;
      const faltam = horas ? Number(horas) * 60 + Number(resto) : numero * porUnidade + (meia ? porUnidade / 2 : Number(minutos ?? 0));
      if (!(faltam > 0)) return null;
      lido.daquiA = Math.ceil(faltam);
      // A agenda só conhece minutos inteiros: arredonda para depois, nunca para antes.
      Object.assign(lido, somarMinutos(agora, Math.ceil(faltam + (agora.segundos ?? 0) / 60)));
      if (faltam <= LOGO && !recusados.avisos) lido.avisos ??= AVISO.naHora;
      return ["dia", "hora"];
    });
  }
  if (!recusados.hora && !lido.hora) {
    const simples = comCrase(lido.texto);
    for (const padrao of HORAS) {
      const achado = padrao.exec(simples);
      const hora = achado && lerHora(achado as string[]);
      if (!hora) continue;
      lido.hora = hora;
      const { resto, trecho } = tirar(lido.texto, achado);
      lido.trechos.hora = trecho;
      if (!ATE.test(simples.slice(achado.index + achado[0].length))) lido.texto = resto;
      break;
    }
  }
  if (!recusados.dia && !lido.dia) {
    const repete = (repetir: Repetir): Parte[] => {
      if (recusados.repetir) return ["dia"];
      lido.repetir = repetir;
      return ["dia", "repetir"];
    };
    procurar(TODA_SEXTA, ([, nome]) => {
      const alvo = SEMANA.findIndex((dia) => simplificar(dia) === nome);
      const falta = (alvo - abrir(agora.dia).getUTCDay() + 7) % 7;
      // Hoje também vale, se a hora ainda não passou.
      const passou = falta === 0 && lido.hora !== null && lido.hora <= agora.hora;
      lido.dia = somarDias(agora.dia, passou ? 7 : falta);
      return repete("semana");
    }) ||
      procurar(TODO_DIA_5, ([, numero]) => {
        lido.dia = acharDia(`dia ${numero}`, agora.dia, true)?.dia ?? null;
        return lido.dia ? repete("mes") : null;
      });
  }
  if (!recusados.repetir && !lido.repetir) {
    REPETICOES.some(([padrao, repetir]) => procurar(padrao, () => ((lido.repetir = repetir), ["repetir"])));
  }
  if (!recusados.dia && !lido.dia) {
    const achado = acharDia(lido.texto, agora.dia, true);
    if (achado) {
      lido.dia = achado.dia;
      lido.texto = achado.texto;
      lido.trechos.dia = achado.trecho;
    }
  }
  return lido;
}

const lerAvisos = (quais: string) =>
  (/na (?:mesma )?hora|no dia(?! anterior)/.test(quais) ? AVISO.naHora : 0) |
  (/min/.test(quais) ? AVISO.dezMinutos : 0) |
  (/(?:1|uma) ?h/.test(quais) ? AVISO.umaHora : 0) |
  (/(?:1|um) dia|vespera|anterior/.test(quais) ? AVISO.umDia : 0);

function lerHora([, numero, minutos, periodo]: string[]): string | null {
  let hora = numero === "meio" ? 12 : Number(numero);
  // "8 da noite" são 20h. "Meio-dia" não tem período.
  if (/tarde|noite/.test(periodo ?? "") && hora < 12) hora += 12;
  const minuto = minutos === "meia" ? 30 : Number(minutos ?? 0);
  return hora < 24 && minuto < 60 ? `${doisDigitos(hora)}:${doisDigitos(minuto)}` : null;
}

const UNIDADE = "(kg|quilos?|g|gramas?|l|litros?|ml|cx|caixas?|pct|pacotes?|d[uú]zias?|un|unidades?|latas?|garrafas?)";
const NUMERO = "(\\d{1,4}(?:[.,]\\d{1,3})?)";
/** "2 leite", "2x leite", "2 kg de arroz". */
const QUANTIDADE_ANTES = new RegExp(`^${NUMERO}(?: ?${UNIDADE}(?: de)?| ?x)? (?!em |por )(.+)$`, "iu");
/** "leite 2x", "leite x2", "arroz 2kg". */
const QUANTIDADE_DEPOIS = new RegExp(`^(.+?) (?:${NUMERO} ?(?:x|${UNIDADE})|x ?${NUMERO})$`, "iu");

export interface CompraLida {
  texto: string;
  quantidade: number | null;
  unidade: string | null;
}

export function lerCompra(digitado: string): CompraLida {
  const texto = arrumar(digitado);
  const antes = QUANTIDADE_ANTES.exec(texto);
  const depois = antes ? null : QUANTIDADE_DEPOIS.exec(texto);
  const [nome, numero, unidade] = antes
    ? [antes[3], antes[1], antes[2]]
    : [depois?.[1], depois?.[2] ?? depois?.[4], depois?.[3]];
  const quantidade = Number(numero?.replace(",", "."));
  if (!nome || !(quantidade > 0)) return { texto, quantidade: null, unidade: null };
  return { texto: nome, quantidade, unidade: unidade?.toLowerCase() ?? null };
}

export const escreverQuantidade = (quantidade: number, unidade: string | null) => {
  const numero = quantidade.toLocaleString("pt-BR", { maximumFractionDigits: 3, useGrouping: false });
  return unidade ? `${numero} ${unidade}` : `${numero}×`;
};

export interface DesejoLido {
  texto: string;
  centavos: number | null;
  link: string | null;
}

const VALOR = "(\\d{1,3}(?:\\.\\d{3})+(?:,\\d{1,2})?|\\d{1,9}(?:[.,]\\d{1,2})?)";
const PRECO = new RegExp(`(?:por )?(?:R\\$ ?${VALOR}|${INICIO}${VALOR} (?:reais|real|conto|pila)s?)${FIM}`, "iu");

export function lerDesejo(digitado: string): DesejoLido {
  let texto = arrumar(digitado);
  let link: string | null = null;
  let centavos: number | null = null;
  const endereco = /(?:^|\s)((?:https?:\/\/|www\.)\S+)/i.exec(texto);
  if (endereco) {
    link = lerLink(endereco[1]!);
    if (link) texto = arrumar(texto.replace(endereco[0], " "));
  }
  const preco = PRECO.exec(texto);
  if (preco) {
    const resto = arrumar(texto.replace(preco[0], " "));
    if (resto) [texto, centavos] = [resto, lerPreco(preco[1] ?? preco[2]!)];
  }
  // Só o link: o nome do site é melhor que nada.
  return { texto: texto || (link ? nomeDoSite(link) : ""), centavos, link };
}

/** "1.299,90", "1299.90" ou "R$ 350" em centavos. */
export function lerPreco(digitado: string): number | null {
  let texto = digitado.replace(/[R$\s]/gi, "");
  if (!/^\d[\d.]*(,\d{1,2})?$/.test(texto)) return null;
  // Um ponto seguido de três números separa os milhares; de um ou dois, os centavos.
  texto = /\.\d{1,2}$/.test(texto) ? texto : texto.replaceAll(".", "").replace(",", ".");
  const valor = Math.round(Number(texto) * 100);
  return Number.isSafeInteger(valor) ? valor : null;
}

export const escreverPreco = (centavos: number) =>
  (centavos / 100).toLocaleString("pt-BR", { style: "currency", currency: "BRL" });

/** O endereço completo, se for de um site. "www." e "loja.com/x" ganham o https. */
export function lerLink(digitado: string): string | null {
  const texto = digitado.trim();
  if (!texto || /\s/.test(texto)) return null;
  const url = URL.parse(/^[a-z][a-z\d+.-]*:/i.test(texto) ? texto : `https://${texto}`);
  return url && /^https?:$/.test(url.protocol) && url.hostname.includes(".") ? url.href : null;
}

export const nomeDoSite = (link: string) => new URL(link).hostname.replace(/^www\./, "");
