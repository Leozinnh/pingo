/**
 * Em que dias um compromisso acontece e quando avisar. As mesmas contas estão em
 * `src-tauri/src/agenda/contas.rs`, que avisa com o painel fechado.
 */
import {
  AVISO, diferenca, escreverHora, montarDia, somarDias, somarMinutos, type Momento, type Repetir,
} from "./leitura.ts";

/** O que as contas precisam saber de um compromisso. */
export interface Marcado {
  /** O primeiro dia, "AAAA-MM-DD". */
  dia: string;
  /** "HH:MM"; `null` é o dia todo. */
  hora: string | null;
  repetir: Repetir;
}

const partes = (dia: string) => dia.split("-").map(Number) as [ano: number, mes: number, dia: number];

/** O último dia que existir até este número: 31 em abril é 30, e 29/02 em ano comum é 28/02. */
function dentroDoMes(ano: number, mes: number, dia: number): string {
  let achado: string | null = null;
  for (let d = dia; !achado; d--) achado = montarDia(ano, mes, d);
  return achado;
}

/** A vez de número `n`, sempre contada do primeiro dia: depois de 28/02 o dia 31 volta a ser 31. */
function vez({ dia, repetir }: Marcado, n: number): string {
  if (repetir === "semana") return somarDias(dia, n * 7);
  const [ano, mes, numero] = partes(dia);
  const meses = ano * 12 + (mes - 1) + n * (repetir === "ano" ? 12 : 1);
  return dentroDoMes(Math.floor(meses / 12), (meses % 12) + 1, numero);
}

/** Os dias em que ele acontece entre `de` e `ate`, os dois incluídos, até `limite` vezes. */
export function vezes(marcado: Marcado, de: string, ate: string, limite = Infinity): string[] {
  const { dia, repetir } = marcado;
  if (repetir === "nunca") return dia >= de && dia <= ate ? [dia] : [];
  const [ano, mes] = partes(dia);
  const [deAno, deMes] = partes(de);
  // Uma vez antes da provável, por causa dos meses curtos.
  const pular = { semana: Math.floor(diferenca(dia, de) / 7), mes: (deAno - ano) * 12 + deMes - mes, ano: deAno - ano };
  const achados: string[] = [];
  for (let n = Math.max(0, pular[repetir] - 1); achados.length < limite; n++) {
    const este = vez(marcado, n);
    if (este > ate) break;
    if (este >= de) achados.push(este);
  }
  return achados;
}

/** O próximo dia em que ele acontece, contando este; `null` se não acontece mais. */
export const proxima = (marcado: Marcado, desde: string): string | null =>
  vezes(marcado, desde, "9999-12-31", 1)[0] ?? null;

/**
 * De onde contar a repetição. "Todo dia 31", pedido em fevereiro, cai primeiro em 31/03, mas
 * contado de 31/01 vale já em 28/02. O mesmo para 29/02 todo ano.
 */
export function contarDe(dia: string, repetir: Repetir, agora: string): string {
  if (repetir !== "mes" && repetir !== "ano") return dia;
  const [ano, mes, numero] = partes(dia);
  if (numero < 29) return dia;
  const passo = repetir === "mes" ? 1 : 12;
  for (let volta = passo; volta <= 96; volta += passo) {
    const meses = ano * 12 + (mes - 1) - volta;
    const antes = montarDia(Math.floor(meses / 12), (meses % 12) + 1, numero);
    if (antes && antes < agora) return proxima({ dia: antes, hora: null, repetir }, agora)! < dia ? antes : dia;
  }
  return dia;
}

/** Um compromisso de dia todo avisa a esta hora. */
export const HORA_DE_AVISAR = "09:00";

const ANTECEDENCIAS = [
  { aviso: AVISO.umDia, minutos: 1440, nome: "1 dia" },
  { aviso: AVISO.umaHora, minutos: 60, nome: "1 hora" },
  { aviso: AVISO.dezMinutos, minutos: 10, nome: "10 min" },
  { aviso: AVISO.naHora, minutos: 0, nome: "" },
];

/** Os avisos possíveis: sem hora marcada, só no dia ou um dia antes. */
export const avisosPossiveis = (hora: string | null) =>
  hora === null ? AVISO.umDia | AVISO.naHora : AVISO.umDia | AVISO.umaHora | AVISO.dezMinutos | AVISO.naHora;

const texto = ({ dia, hora }: Momento) => `${dia} ${hora}`;

/** Dos avisos deste dia, os que ainda não passaram. */
export function aindaAvisa(avisos: number, dia: string, hora: string | null, agora: Momento): number {
  return ANTECEDENCIAS.filter(({ aviso }) => avisos & avisosPossiveis(hora) & aviso)
    .filter(({ minutos }) => texto(somarMinutos({ dia, hora: hora ?? HORA_DE_AVISAR }, -minutos)) > texto(agora))
    .reduce((soma, { aviso }) => soma | aviso, 0);
}

/**
 * Sem a pessoa escolher: um dia antes e, com hora marcada, também uma hora antes. Se já for tarde
 * para os dois, o próximo que ainda der tempo.
 */
export function avisosDeSempre({ dia, hora, repetir }: Marcado, agora: Momento): number {
  const sempre = hora === null ? AVISO.umDia : AVISO.umDia | AVISO.umaHora;
  const quando = proxima({ dia, hora, repetir }, agora.dia) ?? dia;
  const aTempo = aindaAvisa(sempre, quando, hora, agora);
  const emCimaDaHora = aTempo
    ? 0
    : aindaAvisa(AVISO.dezMinutos, quando, hora, agora) || aindaAvisa(AVISO.naHora, quando, hora, agora);
  // O que se repete ainda vai ter os avisos de sempre nas próximas vezes.
  return (repetir === "nunca" ? aTempo : sempre) | emCimaDaHora;
}

/** "Avisa 1 dia e 1 hora antes", "Avisa 1 dia antes e no dia". */
export function nomeDosAvisos(avisos: number, hora: string | null): string {
  const antes = ANTECEDENCIAS.filter(({ aviso, nome }) => nome && avisos & avisosPossiveis(hora) & aviso).map((a) => a.nome);
  const junto = antes.length > 1 ? `${antes.slice(0, -1).join(", ")} e ${antes.at(-1)}` : antes[0];
  const nomes = [junto && `${junto} antes`, avisos & AVISO.naHora && (hora === null ? "no dia" : "na hora")];
  const tudo = nomes.filter(Boolean).join(" e ");
  return tudo ? `Avisa ${tudo}` : "Sem aviso";
}

export const nomeDoAviso = (aviso: number, hora: string | null): string => {
  const { nome } = ANTECEDENCIAS.find((a) => a.aviso === aviso)!;
  return nome ? `${nome} antes` : hora === null ? `No dia, às ${escreverHora(HORA_DE_AVISAR)}` : "Na hora";
};

/** As semanas de um mês ("AAAA-MM"), do domingo ao sábado, com as pontas dos meses vizinhos. */
export function semanasDoMes(mes: string): string[][] {
  const primeiro = `${mes}-01`;
  const domingo = somarDias(primeiro, -new Date(`${primeiro}T00:00Z`).getUTCDay());
  const semanas: string[][] = [];
  for (let dia = domingo; dia.slice(0, 7) <= mes; dia = somarDias(dia, 7)) {
    semanas.push(Array.from({ length: 7 }, (_, i) => somarDias(dia, i)));
  }
  return semanas;
}

/** O mesmo dia `quantos` meses adiante, ou o último do mês, se ele for mais curto. */
export function somarMeses(dia: string, quantos: number): string {
  const [ano, mes, numero] = partes(dia);
  const meses = ano * 12 + (mes - 1) + quantos;
  return dentroDoMes(Math.floor(meses / 12), (meses % 12) + 1, numero);
}
