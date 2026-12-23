import assert from "node:assert/strict";
import { test } from "node:test";
import { entender } from "../src/listas/comando.ts";

// Uma terça-feira.
const AGORA = { dia: "2026-12-22", hora: "10:00" };
const LISTAS = [
  { id: "mercado", nome: "Mercado", ordem: 1 },
  { id: "farmacia", nome: "Farmácia", ordem: 2 },
  { id: "x1", nome: "Festa da Ana", ordem: 3 },
];
const ouvir = (frase: string, listas = LISTAS) => {
  let id = 0;
  return entender(frase, AGORA, listas, () => `id${++id}`, 1000);
};

/** Compara só os campos pedidos do primeiro registro. */
function espera(frase: string, tipo: string, campos: Record<string, unknown>) {
  const r = ouvir(frase);
  assert.ok("tipo" in r, `${frase}: ${JSON.stringify(r)}`);
  const registro = r.registros[0] as unknown as Record<string, unknown>;
  const achados = Object.fromEntries(Object.keys(campos).map((c) => [c, registro[c]]));
  assert.deepEqual([r.tipo, achados], [tipo, campos], frase);
}

test("tarefas ditas de vários jeitos", () => {
  const site = { texto: "Programar um novo site", prazo: null };
  for (const frase of [
    "Ei Pingo, adicione na lista de tarefas, programar um novo site.",
    "Ei, Pingo! Adiciona na lista de tarefas: programar um novo site.",
    "Ei Pingo, adicione na lista de tarefas programar um novo site",
    "ei pingo adicionar programar um novo site na lista de tarefas",
    "Ei Pingo, coloca nas minhas tarefas programar um novo site, por favor.",
    "Ô Pingo, você pode criar uma tarefa para programar um novo site?",
    "Oi, Pingo. Nova tarefa: programar um novo site.",
    "Ei, bingo, adicione na lista de tarefas para programar um novo site.",
    "Ei Pingo. Ei Pingo, adiciona programar um novo site.",
    "Na lista de tarefas, programar um novo site.",
  ]) espera(frase, "tarefas", site);
  espera("Ei Pingo, adicione na lista de tarefas pagar a luz amanhã.", "tarefas", { texto: "Pagar a luz", prazo: "2026-12-23" });
  espera("Ei Pingo, coloca na lista de tarefas para sexta, revisar o contrato.", "tarefas", { texto: "Revisar o contrato", prazo: "2026-12-25" });
  // Outra lista no meio da frase não confunde.
  espera("Ei Pingo, adicione na lista de tarefas, organizar a lista de compras.", "tarefas", { texto: "Organizar a lista de compras" });
  espera("Ei Pingo, adicione na lista de tarefas arrumar o carro.", "tarefas", { texto: "Arrumar o carro" });
  espera("Ei Pingo, me lembra de ligar para o João.", "tarefas", { texto: "Ligar para o João", prazo: null });
});

test("compras, uma ou várias", () => {
  espera("Ei Pingo, coloca leite na lista de compras.", "compras", { texto: "Leite", lista: "mercado", quantidade: null });
  espera("Ei Pingo, adiciona dois leites na lista de compras.", "compras", { texto: "Leites", quantidade: 2 });
  espera("Ei Pingo, coloca 1,5 kg de carne nas compras.", "compras", { texto: "Carne", quantidade: 1.5, unidade: "kg" });
  espera("Ei Pingo, comprar um sabonete.", "compras", { texto: "Sabonete", quantidade: null });
  espera("Ei Pingo, comprar uma caixa de leite.", "compras", { texto: "Leite", quantidade: 1, unidade: "caixa" });
  espera("Ei Pingo, comprar meia dúzia de ovos.", "compras", { texto: "Ovos", quantidade: 6 });
  espera("Ei Pingo, adicione dipirona na lista da farmácia.", "compras", { texto: "Dipirona", lista: "farmacia" });
  espera("Ei Pingo, adicione na lista de compras da farmácia, dipirona.", "compras", { texto: "Dipirona", lista: "farmacia" });
  espera("Ei Pingo, põe balão na lista festa da Ana.", "compras", { texto: "Balão", lista: "x1" });
  const r = ouvir("Ei Pingo, adicione na lista de compras leite, pão e três maçãs.");
  assert.ok("tipo" in r && r.tipo === "compras");
  assert.deepEqual(r.registros.map((c) => [c.id, c.texto, c.quantidade, c.ordem]), [
    ["id1", "Leite", null, 1000], ["id2", "Pão", null, 1001], ["id3", "Maçãs", 3, 1002],
  ]);
  assert.deepEqual(r.linhas, ["Leite, Pão, 3× maçãs", "Na lista Mercado"]);
  // Sem lista de compras, o pedido não se perde.
  const semListas = ouvir("Ei Pingo, comprar leite.", []);
  assert.ok("tipo" in semListas && semListas.tipo === "tarefas");
  assert.equal(semListas.registros[0]!.texto, "Comprar leite");
});

test("agenda precisa de um dia", () => {
  espera("Ei Pingo, marca dentista sexta às 14h.", "compromissos", { texto: "Dentista", dia: "2026-12-25", hora: "14:00" });
  espera("Ei Pingo, adiciona reunião na agenda amanhã às três da tarde.", "compromissos", { texto: "Reunião", dia: "2026-12-23", hora: "15:00" });
  espera("Ei Pingo, me lembra de tomar o remédio às 20 horas.", "compromissos", { texto: "Tomar o remédio", dia: "2026-12-22", hora: "20:00" });
  espera("Ei Pingo, me lembra daqui a dez minutos de tirar o bolo do forno.", "compromissos", { texto: "Tirar o bolo do forno", dia: "2026-12-22", hora: "10:10" });
  espera("Ei Pingo, me lembre que amanhã tem reunião.", "compromissos", { texto: "Tem reunião", dia: "2026-12-23", hora: null });
  espera("Ei Pingo, coloca na agenda academia toda segunda às 7h.", "compromissos", { texto: "Academia", hora: "07:00", repetir: "semana" });
  assert.deepEqual(ouvir("Ei Pingo, coloca na agenda reunião com o João."), { falta: "dia" });
});

test("quem pede para lembrar em uma hora é avisado nela", () => {
  const r = ouvir("Ei Pingo, me lembra de tomar o remédio às 20h.");
  assert.ok("tipo" in r && r.tipo === "compromissos");
  assert.equal(r.registros[0]!.avisos & 1, 1);
});

test("desejos e notas", () => {
  espera("Ei Pingo, adicione na lista de desejos um teclado de 350 reais.", "desejos", { centavos: 35000 });
  espera("Ei Pingo, coloca um monitor novo na lista de desejos.", "desejos", { texto: "Um monitor novo", centavos: null });
  espera("Ei Pingo, anota aí: a senha do portão mudou.", "notas", { texto: "A senha do portão mudou" });
  espera("Ei Pingo, anote no bloco de notas ideia de nome para o projeto.", "notas", { texto: "Ideia de nome para o projeto" });
});

test("sem um pedido claro, nada é anotado", () => {
  for (const frase of [
    "", "Ei Pingo.", "Ei Pingo, tudo bem?", "Ei Pingo, que horas são?", "E aí ele falou que não vinha.",
    "Ei Pingo, adicione na lista de tarefas.", "Ei Pingo, adicione", "...",
  ]) assert.deepEqual(ouvir(frase), { falta: "nada" }, frase);
});

test("as linhas cabem no balão", () => {
  const r = ouvir("Ei Pingo, adicione na lista de tarefas escrever o relatório completo das vendas de novembro para a diretoria");
  assert.ok("tipo" in r);
  assert.deepEqual(r.linhas, ["Escrever o relatório completo", "das vendas de novembro para a d…"]);
  const comPrazo = ouvir("Ei Pingo, adicione na lista de tarefas pagar a luz amanhã");
  assert.ok("tipo" in comPrazo);
  assert.deepEqual(comPrazo.linhas, ["Pagar a luz", "Amanhã, quarta 23/12"]);
});
