/**
 * Entende "desligue meu computador em 90 minutos", "daqui a uma hora e meia" e "às 23h".
 *
 * Um tempo mal entendido desligaria na hora errada: se sobrar qualquer palavra, não é um pedido.
 */
import { lerCompromisso, simplificar, type Momento } from "./leitura.ts";

/** `segundos: 0` é sem tempo: quem recebe pergunta antes. */
export type Desligar = { desligar: { segundos: number } } | "nao_desligar";

const NUMEROS: Record<string, number> = {
  um: 1, uma: 1, dois: 2, duas: 2, tres: 3, quatro: 4, cinco: 5, seis: 6, sete: 7, oito: 8, nove: 9, dez: 10, onze: 11,
  doze: 12, treze: 13, quatorze: 14, catorze: 14, quinze: 15, dezesseis: 16, dezessete: 17, dezoito: 18, dezenove: 19,
  vinte: 20, trinta: 30, quarenta: 40, cinquenta: 50, sessenta: 60, setenta: 70, oitenta: 80, noventa: 90,
  cem: 100, cento: 100, duzentos: 200, trezentos: 300, quatrocentos: 400, quinhentos: 500, seiscentos: 600,
  setecentos: 700, oitocentos: 800, novecentos: 900,
};
const PC = "(?:(?:o |a |meu |minha |esse |este |essa |esta )*(?:computador|pc|p c|maquina|notebook|windows|sistema)|tudo)(?: (?:ai|todo|inteiro|pra mim|para mim))?";
/** O transcritor às vezes ouve "desliza" ou "desgliza". */
const DESLIGA = "desg?li(?:g|z|s)(?:a|ue|ui|ar|e|arem)";
const PEDIDO = new RegExp(`^(?:programe?a? ${PC} (?:para|pra) (?:se )?${DESLIGA}|${DESLIGA}(?: ${PC})?)(?: |$)`);
const SEM_TEMPO = new RegExp(`^${DESLIGA} ${PC}(?: (?:agora|ja|logo|imediatamente))*$`);
const CANCELAR = new RegExp(
  `^(?:(?:cancel|suspend|abort|interromp|desmarc|desativ|par)(?:a|e|ar|er|que)(?: com)?(?: o| os)? (?:desligamentos?|deslig(?:a|ar)|shutdown)(?: d?${PC}| programado| automatico)*` +
    `|nao (?:precisa |quero |e para |e pra )?(?:mais )?(?:que )?(?:voce )?deslig(?:a|ue|ar)(?: mais)?(?: ${PC})?(?: mais| agora| nao)*)$`,
);

/** `null` se a frase não é sobre desligar o computador. */
export function lerDesligar(frase: string, agora: Momento): Desligar | null {
  const simples = simplificar(frase).replace(/(\d)[.,](\d{1,2})(?!\d)/g, "$1.$2").replace(/,(?!\d)|[!?;]|\.(?!\d)/g, " ").replace(/\s+/g, " ").trim();
  if (CANCELAR.test(simples)) return "nao_desligar";
  if (SEM_TEMPO.test(simples)) return { desligar: { segundos: 0 } };
  const pedido = PEDIDO.exec(simples);
  if (!pedido) return null;
  const quando = simples.slice(pedido[0].length).replace(/ (?:por favor|ta bom|ta|ok)$/, "");
  const segundos = ateLa(quando) ?? ateAHora(quando, agora);
  return segundos ? { desligar: { segundos } } : null;
}

/** "em 90 minutos", "daqui a 1h30". */
function ateLa(texto: string): number | null {
  const achado = /^(?:(?:em|daqui(?: a| na| ha)?|dentro de|depois de|apos)(?: em)? )?(.+)$/.exec(texto);
  return achado && lerDuracao(achado[1]!);
}

export function lerDuracao(texto: string): number | null {
  const t = emAlgarismos(texto);
  if (t === "meia hora") return 1800;
  if (t === "hora e meia") return 5400;
  const horas = /^(\d{1,3}(?:\.\d{1,2})?) ?(?:horas?|hrs?|h)(?: ?(?:e )?(?:(meia)|(\d{1,3}) ?(?:minutos?|mins?|m)?))?$/.exec(t);
  if (horas) return Math.round(Number(horas[1]) * 3600) + (horas[2] ? 1800 : Number(horas[3] ?? 0) * 60);
  const minutos = /^(\d{1,4}(?:\.\d{1,2})?) ?(?:minutos?|minutinhos?|mins?|m)( e meio)?$/.exec(t);
  if (minutos) return Math.round(Number(minutos[1]) * 60) + (minutos[2] ? 30 : 0);
  const segundos = /^(\d{1,5}) ?(?:segundos?|segs?|s)$/.exec(t);
  return segundos ? Number(segundos[1]) : null;
}

/** "quarenta e cinco" vira "45". */
export function emAlgarismos(texto: string): string {
  const saida: string[] = [];
  let soma: number | null = null;
  let menor = 0;
  const palavras = texto.split(" ");
  palavras.forEach((palavra, i) => {
    const valor = Object.hasOwn(NUMEROS, palavra) ? NUMEROS[palavra]! : null;
    if (valor !== null && soma !== null && valor < menor) soma += valor;
    else if (valor !== null) {
      if (soma !== null) saida.push(String(soma));
      soma = valor;
    } else {
      const proxima = NUMEROS[palavras[i + 1] ?? ""];
      // O "e" no meio de um número faz parte dele.
      if (palavra === "e" && soma !== null && proxima !== undefined && proxima < menor) return;
      if (soma !== null) saida.push(String(soma));
      soma = null;
      saida.push(palavra);
    }
    // Depois de "vinte" cabe "um" a "nove"; depois de "cento", até "noventa".
    if (valor !== null) menor = valor >= 100 ? 100 : valor >= 20 ? 10 : 0;
  });
  if (soma !== null) saida.push(String(soma));
  return saida.join(" ");
}

/** "às 23h", "às onze e meia da noite", "à meia-noite". */
function ateAHora(texto: string, agora: Momento): number | null {
  const minutos = (h: string) => Number(h.slice(0, 2)) * 60 + Number(h.slice(3));
  const agorinha = minutos(agora.hora);
  if (/^(?:n?a |as )?meia[ -]?noite$/.test(texto)) return (1440 - agorinha) * 60;
  if (/^(?:ao )?meio[ -]?dia$/.test(texto)) return ((720 - agorinha + 1440) % 1440 || 1440) * 60;
  const horas = emAlgarismos(texto.replace(/^(?:quando (?:for|der) |la )?(?:(?:pras|para as|as|a|an|on|ate as) ?)?s?(?=\d)/, "as ").replace(/(\d)\.(\d\d)/, "$1:$2"))
    .replace(/^as (\d{1,2}) e (\d{1,2})(?= |$)/, (_, h: string, m: string) => `as ${h}:${m.padStart(2, "0")}`);
  const { hora, dia, texto: resto } = lerCompromisso(horas, agora);
  if (!hora || dia || resto.trim()) return null;
  const doPeriodo = /da (?:manha|tarde|noite|madrugada)/.test(horas);
  let falta = minutos(hora) - agorinha;
  // "às 11", dito às dez da noite, é às 23h.
  if (falta <= 0 && !doPeriodo && minutos(hora) < 720) falta += 720;
  if (falta <= 0) falta += 1440;
  return falta * 60;
}
