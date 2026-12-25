import assert from "node:assert/strict";
import { test } from "node:test";
import { entender } from "../src/listas/comando.ts";
import { comoEstaoOsSites } from "../src/listas/pc.ts";

const ouvir = (frase: string) => entender(frase, { dia: "2026-12-22", hora: "10:00" }, [], () => "id", 1000);

test("perguntar pelos sites", () => {
  for (const frase of [
    "Ei Pingo, meus sites estão no ar?",
    "Ei Pingo, como estão os meus sites?",
    "Ei Pingo, meu site está no ar?",
    "Ei Pingo, tem algum site fora do ar?",
    "Ei Pingo, algum site caiu?",
    "Ei Pingo, os sites estão funcionando?",
  ]) assert.deepEqual(ouvir(frase), { saber: "sites" }, frase);
  for (const frase of ["Ei Pingo, sites", "Ei Pingo, me fala um site de receitas", "Ei Pingo, adicione nas tarefas arrumar o site"]) {
    assert.ok(!("saber" in ouvir(frase)), frase);
  }
  assert.equal(comoEstaoOsSites(3, []), "Os 3 sites estão no ar.");
  assert.equal(comoEstaoOsSites(3, ["a.com"]), "Fora do ar: a.com.");
  assert.equal(comoEstaoOsSites(5, ["a.com", "b.com"]), "2 fora do ar: a.com e b.com.");
});

test("perguntar pelo espaço", () => {
  for (const frase of [
    "Ei Pingo, o que está ocupando espaço?",
    "Ei Pingo, o que ocupa espaço no meu computador?",
    "Ei Pingo, o que está ocupando mais espaço?",
    "Ei Pingo, quais são as maiores pastas?",
  ]) assert.match(JSON.stringify(ouvir(frase)), /aba PC/, frase);
});

test("contar o aniversário", () => {
  const casos: [string, number, number][] = [
    ["Ei Pingo, meu aniversário é dia 5 de maio.", 5, 5],
    ["Ei Pingo, meu aniversário é cinco de maio", 5, 5],
    ["Ei Pingo, eu faço aniversário no dia 23 de outubro.", 23, 10],
    ["Ei Pingo, o meu aniversário é em 12/08", 12, 8],
    ["Ei Pingo, eu faço anos dia 22 de dezembro.", 22, 12],
    ["Ei Pingo, meu aniversário é dia 29 de fevereiro.", 29, 2],
  ];
  for (const [frase, dia, mes] of casos) assert.deepEqual(ouvir(frase), { aniversario: { dia, mes } }, frase);
  for (const frase of ["Ei Pingo, meu aniversário é legal", "Ei Pingo, adicione na agenda meu aniversário dia 5 de maio"]) {
    assert.ok(!("aniversario" in ouvir(frase)), frase);
  }
});
