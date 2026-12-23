/**
 * Entende o que a pessoa digita: datas ("pagar luz amanhã"), quantidades ("2 leite") e preços
 * ("teclado R$ 350"). Não conhece a tela, por isso é testado sozinho, em `painel/testes`.
 *
 * Os dias são textos "AAAA-MM-DD", que já se comparam em ordem e não mudam com o fuso.
 */

const SEMANA = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];
const MESES = [
  "janeiro", "fevereiro", "março", "abril", "maio", "junho",
  "julho", "agosto", "setembro", "outubro", "novembro", "dezembro",
];

const doisDigitos = (n: number) => String(n).padStart(2, "0");
const escrever = (ano: number, mes: number, dia: number) => `${ano}-${doisDigitos(mes)}-${doisDigitos(dia)}`;
const maiuscula = (texto: string) => texto.charAt(0).toUpperCase() + texto.slice(1);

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

const diferenca = (de: string, ate: string) => (abrir(ate).getTime() - abrir(de).getTime()) / 86_400_000;

/** O dia, se ele existir no calendário: 31/02 não existe. */
function montarDia(ano: number, mes: number, dia: number): string | null {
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
    `(proxim[oa] )?(domingo|segunda|terca|quarta|quinta|sexta|sabado)(?:-feira| feira)?${NAO_E_DIA}( que vem)?`,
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
  if (!comData) return { texto, prazo: null, trecho: "", prioridade };

  const simples = simplificar(texto);
  for (const { padrao, achar } of PADROES) {
    const achado = padrao.exec(simples);
    if (!achado) continue;
    let prazo = achar(achado as string[], agora);
    if (prazo?.startsWith("+")) prazo = somarDias(agora, Number(prazo));
    const fim = achado.index + achado[0].length;
    const resto = arrumar(`${texto.slice(0, achado.index)} ${texto.slice(fim)}`).replace(/^[,;:-] ?| ?[,;:-]$/g, "");
    if (prazo && resto) return { texto: resto, prazo, trecho: texto.slice(achado.index, fim), prioridade };
  }
  return { texto, prazo: null, trecho: "", prioridade };
}

const arrumar = (texto: string) => texto.replace(/\s+/g, " ").trim();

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
