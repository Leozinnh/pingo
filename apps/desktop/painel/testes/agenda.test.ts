import assert from "node:assert/strict";
import { test } from "node:test";
import { AVISO, escreverHora, lerCompromisso, somarMinutos, type Repetir } from "../src/listas/leitura.ts";
import {
  aindaAvisa, avisosDeSempre, contarDe, nomeDosAvisos, proxima, semanasDoMes, somarMeses, vezes,
} from "../src/listas/repeticao.ts";

// Uma terça-feira, às três da tarde.
const AGORA = { dia: "2026-12-22", hora: "15:00" };
const { naHora, dezMinutos, umaHora, umDia } = AVISO;

/** Compara só o que foi pedido em `certo`. */
function espera(digitado: string, certo: Partial<ReturnType<typeof lerCompromisso>>, recusados = {}) {
  const lido = lerCompromisso(digitado, AGORA, recusados);
  const partes = Object.keys(certo).map((parte) => [parte, lido[parte as keyof typeof lido]]);
  assert.deepEqual(Object.fromEntries(partes), certo, digitado);
}

test("os exemplos do pedido", () => {
  const nada = { repetir: null, avisos: null };
  espera("dentista sexta 14h", { ...nada, texto: "dentista", dia: "2026-12-25", hora: "14:00" });
  espera("virada do ano 31/12", { ...nada, texto: "virada do ano", dia: "2026-12-31", hora: null });
  espera("aniversário da mãe 12/03 todo ano", {
    texto: "aniversário da mãe", dia: "2027-03-12", hora: null, repetir: "ano", avisos: null,
  });
  espera("reunião amanhã 9:30 avisar 1h antes", {
    texto: "reunião", dia: "2026-12-23", hora: "09:30", repetir: null, avisos: umaHora,
  });
});

test("horas", () => {
  for (const [digitado, hora] of [
    ["dentista 14h", "14:00"], ["dentista às 14h30", "14:30"], ["dentista 14:30", "14:30"],
    ["dentista às 14", "14:00"], ["dentista as 9", "09:00"], ["dentista 9 horas", "09:00"],
    ["dentista às 3 da tarde", "15:00"], ["dentista 8 da noite", "20:00"], ["dentista 8h da manhã", "08:00"],
    ["dentista 7 e meia da noite", "19:30"], ["dentista meio-dia", "12:00"], ["dentista ao meio dia e meia", "12:30"],
    ["às 14h dentista", "14:00"], ["dentista 0h", "00:00"], ["dentista 14 hrs", "14:00"],
  ] as const) {
    espera(digitado, { texto: "dentista", hora });
  }
  // O que não é hora do dia continua no texto.
  for (const digitado of [
    "comprar as 14 cadeiras", "curso de 8h", "dentista 25h", "dentista 14:75", "sala 14", "avisar 2h antes",
    "tomar remédio todo dia", "festa à meia-noite",
  ]) {
    espera(digitado, { texto: digitado, hora: null, dia: null, repetir: null });
  }
  espera("dentista 14h", { texto: "dentista 14h", hora: null }, { hora: true });
  // Sem lugar para guardar o fim, o texto fica inteiro.
  espera("aula 14h às 16h amanhã", { texto: "aula 14h às 16h", hora: "14:00", dia: "2026-12-23" });
  espera("aula das 9h30 até 11h", { texto: "aula das 9h30 até 11h", hora: "09:30" });
  espera("tirar o bolo daqui a 30 min", { texto: "tirar o bolo", dia: "2026-12-22", hora: "15:30" });
  espera("ligar em 10 horas", { texto: "ligar", dia: "2026-12-23", hora: "01:00" });
  espera("ligar daqui a meia hora", { texto: "ligar", hora: "15:30" });
});

test("repetições", () => {
  espera("academia toda sexta 19h", { texto: "academia", dia: "2026-12-25", hora: "19:00", repetir: "semana" });
  espera("academia todas as sextas-feiras", { texto: "academia", dia: "2026-12-25", repetir: "semana" });
  // Hoje é terça: vale hoje, se ainda der tempo.
  espera("academia toda terça 19h", { dia: "2026-12-22" });
  espera("academia toda terça 9h", { dia: "2026-12-29" });
  espera("aluguel todo dia 5", { texto: "aluguel", dia: "2027-01-05", repetir: "mes" });
  espera("remédio todo dia 8h", { texto: "remédio todo dia", hora: "08:00", repetir: null });
  espera("reunião toda semana amanhã", { texto: "reunião", dia: "2026-12-23", repetir: "semana" });
  espera("fatura todo mês dia 10", { texto: "fatura", dia: "2027-01-10", repetir: "mes" });
  espera("academia toda sexta", { texto: "academia", dia: "2026-12-25", repetir: null }, { repetir: true });
  espera("festa todo ano 24/12", { texto: "festa todo ano", dia: "2026-12-24", repetir: null }, { repetir: true });
});

test("avisos", () => {
  for (const [digitado, avisos] of [
    ["prova amanhã avisar 10 min antes", dezMinutos], ["prova amanhã, me avisa um dia antes", umDia],
    ["prova amanhã avisar 1 dia e 1 hora antes", umDia | umaHora], ["prova amanhã avisar na hora", naHora],
    ["prova amanhã me lembre 1 dia antes, 10 minutos antes e na hora", umDia | dezMinutos | naHora],
    ["prova amanhã avisar na véspera", umDia], ["prova amanhã avisar no dia", naHora], ["prova amanhã sem aviso", 0],
  ] as const) {
    espera(digitado, { texto: "prova", dia: "2026-12-23", avisos });
  }
  espera("avisar no dia 25 o João", { texto: "avisar o João", dia: "2026-12-25", avisos: null });
  espera("avisar a mãe amanhã", { texto: "avisar a mãe", avisos: null });
  espera("chegar 10 min antes amanhã", { texto: "chegar 10 min antes", avisos: null });
  espera("prova avisar 1 dia antes", { texto: "prova avisar 1 dia antes", avisos: null }, { avisos: true });
});

test("só a data deixa o nome vazio, para a aba pedir", () => {
  espera("sexta 14h", { texto: "", dia: "2026-12-25", hora: "14:00" });
  espera("sexta 14h", { texto: "sexta", dia: null, hora: "14:00" }, { dia: true });
});

const marcado = (dia: string, repetir: Repetir) => ({ dia, repetir, hora: null });

test("31 em mês curto, 29/02 em ano comum e virada de ano", () => {
  assert.deepEqual(vezes(marcado("2026-10-31", "mes"), "2026-10-01", "2027-04-30"), [
    "2026-10-31", "2026-11-30", "2026-12-31", "2027-01-31", "2027-02-28", "2027-03-31", "2027-04-30",
  ]);
  assert.deepEqual(vezes(marcado("2024-02-29", "ano"), "2025-01-01", "2028-12-31"), [
    "2025-02-28", "2026-02-28", "2027-02-28", "2028-02-29",
  ]);
  assert.deepEqual(vezes(marcado("2026-12-28", "semana"), "2026-12-29", "2027-01-15"), ["2027-01-04", "2027-01-11"]);
  assert.equal(proxima(marcado("2026-12-31", "ano"), "2027-01-01"), "2027-12-31");
  assert.equal(proxima(marcado("2026-12-31", "nunca"), "2027-01-01"), null);
  // Antes de começar, ainda não acontece.
  assert.deepEqual(vezes(marcado("2027-03-31", "mes"), "2026-01-01", "2027-03-30"), []);
  // Nenhum dia escapa nem se repete em muitos anos.
  assert.equal(vezes(marcado("2020-01-31", "mes"), "2020-01-01", "2039-12-31").length, 240);
});

test("o que se repete começa no mês curto", () => {
  assert.equal(contarDe("2027-03-31", "mes", "2027-02-02"), "2027-01-31");
  assert.equal(proxima(marcado("2027-01-31", "mes"), "2027-02-02"), "2027-02-28");
  assert.equal(contarDe("2028-02-29", "ano", "2026-12-22"), "2024-02-29");
  assert.equal(contarDe("2026-12-31", "mes", "2026-12-22"), "2026-12-31");
  assert.equal(contarDe("2026-12-31", "nunca", "2026-12-22"), "2026-12-31");
});

test("avisos de sempre, e o que ainda dá tempo", () => {
  const sempre = (dia: string, hora: string | null, repetir: Repetir = "nunca") =>
    avisosDeSempre({ dia, hora, repetir }, AGORA);
  assert.equal(sempre("2026-12-31", null), umDia);
  assert.equal(sempre("2026-12-25", "14:00"), umDia | umaHora);
  // Agora são 15h: o aviso de um dia antes seria às 14h de hoje, ou às 9h.
  assert.equal(sempre("2026-12-23", "14:00"), umaHora);
  assert.equal(sempre("2026-12-23", null), naHora);
  assert.equal(sempre("2026-12-22", "15:30"), dezMinutos);
  assert.equal(sempre("2026-12-22", "15:05"), naHora);
  assert.equal(sempre("2026-12-22", "14:00"), 0);
  assert.equal(sempre("2026-12-22", null), 0);
  assert.equal(sempre("2026-12-23", null, "ano"), umDia | naHora);
  assert.equal(aindaAvisa(15, "2026-12-22", "15:30", AGORA), dezMinutos | naHora);
  // Sem hora marcada não existe "uma hora antes".
  assert.equal(aindaAvisa(15, "2026-12-24", null, AGORA), umDia | naHora);
});

test("nomes", () => {
  assert.equal(nomeDosAvisos(umDia | umaHora, "14:00"), "Avisa 1 dia e 1 hora antes");
  assert.equal(nomeDosAvisos(15, "14:00"), "Avisa 1 dia, 1 hora e 10 min antes e na hora");
  assert.equal(nomeDosAvisos(naHora, null), "Avisa no dia");
  assert.equal(nomeDosAvisos(umaHora, null), "Sem aviso");
  assert.equal(escreverHora("09:30"), "9h30");
  assert.equal(escreverHora("14:00"), "14h");
  assert.deepEqual(somarMinutos({ dia: "2026-12-31", hora: "23:50" }, 15), { dia: "2027-01-01", hora: "00:05" });
});

test("o mês no calendário", () => {
  const dezembro = semanasDoMes("2026-12");
  assert.deepEqual([dezembro.length, dezembro[0]![0], dezembro.at(-1)!.at(-1)], [5, "2026-11-29", "2027-01-02"]);
  // Fevereiro de 2026 cabe em quatro semanas certas.
  assert.deepEqual([semanasDoMes("2026-02").length, semanasDoMes("2026-02")[0]![0]], [4, "2026-02-01"]);
  assert.equal(somarMeses("2027-01-31", 1), "2027-02-28");
  assert.equal(somarMeses("2027-01-15", -1), "2026-12-15");
});
