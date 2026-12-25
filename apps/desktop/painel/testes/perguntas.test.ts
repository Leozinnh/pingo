import assert from "node:assert/strict";
import { test } from "node:test";
import { entender } from "../src/listas/comando.ts";
import type { Compra, Compromisso, Desejo, Tarefa } from "../src/listas/dados.ts";
import { boaNoite, bomDia, VAZIO, type Guardado } from "../src/listas/perguntas.ts";

// Uma terça-feira.
const AGORA = { dia: "2026-12-22", hora: "10:00" };
const tarefa = (texto: string, prazo: string | null = null, concluida_em: number | null = null): Tarefa =>
  ({ id: texto, texto, prazo, prioridade: 0, ordem: 1, concluida_em });
const compra = (texto: string, lista = "mercado", quantidade: number | null = null, comprado_em: number | null = null): Compra =>
  ({ id: texto, texto, lista, quantidade, unidade: null, ordem: 1, comprado_em });
const marcado = (texto: string, dia: string, hora: string | null, repetir: Compromisso["repetir"] = "nunca"): Compromisso =>
  ({ id: texto, texto, dia, hora, repetir, avisos: 1 });
const desejo = (texto: string): Desejo =>
  ({ id: texto, texto, centavos: null, link: null, prioridade: 1, ordem: 1, realizado_em: null });

const TUDO: Guardado = {
  listas: [{ id: "mercado", nome: "Mercado", ordem: 1 }, { id: "farmacia", nome: "Farmácia", ordem: 2 }],
  tarefas: [
    tarefa("Pagar a luz", "2026-12-22"),
    tarefa("Enviar o relatório", "2026-12-20"),
    tarefa("Pagar a conta de água", "2026-12-24"),
    tarefa("Ligar para o João"),
    tarefa("Trocar a lâmpada", "2026-12-01", 5),
  ],
  compromissos: [
    marcado("Dentista", "2026-12-22", "14:00"),
    marcado("Café com a Ana", "2026-12-22", "08:00"),
    marcado("Academia", "2026-12-16", "07:00", "semana"),
    marcado("Aniversário da mãe", "2026-12-25", null, "ano"),
  ],
  compras: [compra("Leite"), compra("Pão", "mercado", 2), compra("Dipirona", "farmacia"), compra("Ovos", "mercado", null, 5)],
  desejos: [desejo("Teclado mecânico")],
};
const ouvir = (frase: string, tudo = TUDO) => entender(`Ei Pingo, ${frase}`, AGORA, tudo.listas, () => "novo", 1, tudo);

function responde(resposta: string, ...frases: string[]) {
  for (const frase of frases) assert.deepEqual(ouvir(frase), { resposta }, frase);
}

test("o que tem em um dia", () => {
  const hoje = "Hoje: Dentista às 14h.\nVence hoje: Pagar a luz.\nAtrasada: Enviar o relatório.";
  responde(
    hoje, "o que eu tenho hoje?", "o que tenho hoje?", "o que eu tenho pra hoje?", "o que tem para hoje?", "hoje eu tenho o que?",
    "o que é que eu tenho hoje?", "me diz o que eu tenho hoje.", "como está o meu dia?", "como vai ser meu dia hoje?", "o que eu tenho?",
    "resumo do dia", "qual a minha agenda de hoje?", "quais são meus compromissos de hoje?", "o que tenho na agenda hoje?",
    "tenho alguma coisa hoje?", "tenho algum compromisso hoje?", "o que eu tenho que fazer hoje?", "o que eu preciso fazer hoje?",
    "o que eu tenho marcado pra hoje?", "o que eu tenho hoje à tarde?", "quais são as minhas tarefas de hoje?",
  );
  responde("Amanhã: Academia às 7h.", "o que eu tenho amanhã?", "o que tem amanhã?", "tenho algo amanhã?", "e amanhã, o que eu tenho?");
  responde("Sexta, 25/12: Aniversário da mãe.", "o que eu tenho sexta?", "o que eu tenho na sexta-feira?", "o que eu tenho dia 25?");
  responde("Sábado, 26/12 está livre: nada na agenda e nada vencendo.", "o que eu tenho no sábado?");
  responde(`Bom dia!\n${hoje}`, "bom dia!", "bom dia");
});

test("a semana, uma linha por dia", () => {
  responde(
    "Hoje: Dentista às 14h e Pagar a luz.\nAmanhã: Academia às 7h.\nQuinta, 24/12: Pagar a conta de água.\nSexta, 25/12: Aniversário da mãe.",
    "o que eu tenho essa semana?", "o que tenho esta semana?", "o que eu tenho nesta semana?", "como está a minha semana?",
    "quais são meus compromissos da semana?", "o que eu tenho para a semana?",
  );
  responde("Quarta, 30/12: Academia às 7h.", "o que eu tenho semana que vem?", "o que tenho na semana que vem?", "como está minha agenda na próxima semana?");
  const livre = ouvir("o que eu tenho essa semana?", VAZIO);
  assert.deepEqual(livre, { resposta: "Nada marcado para os próximos dias." });
});

test("tarefas, atrasos e vencimentos", () => {
  responde("Atrasada: Enviar o relatório.", "o que está atrasado?", "o que tá atrasado?", "tem alguma coisa atrasada?", "quais tarefas estão atrasadas?", "tarefas atrasadas", "o que eu tenho atrasado?", "o que está em atraso?");
  responde("Vence hoje: Pagar a luz.\nAtrasada: Enviar o relatório.", "o que vence hoje?", "o que vence?");
  responde("Vence quinta, 24/12: Pagar a conta de água.", "o que vence na quinta?");
  responde("Nada vence amanhã.", "o que vence amanhã?");
  responde(
    "Faltam 4 tarefas: Enviar o relatório (atrasada), Pagar a luz (hoje), Pagar a conta de água (quinta, 24/12) e Ligar para o João.",
    "quais são as minhas tarefas?", "quais são minhas tarefas?", "o que falta fazer?", "o que eu tenho que fazer?", "o que eu tenho pra fazer?",
    "o que tem na lista de tarefas?", "minhas tarefas", "quantas tarefas eu tenho?", "o que eu preciso fazer?",
  );
  assert.deepEqual(ouvir("o que está atrasado?", VAZIO), { resposta: "Nada atrasado. Está tudo em dia!" });
  assert.deepEqual(ouvir("quais são minhas tarefas?", VAZIO), { resposta: "Nenhuma tarefa. Está tudo feito!" });
});

test("o que falta comprar", () => {
  responde(
    "Mercado: Leite e 2× pão.\nFarmácia: Dipirona.", "o que falta comprar?", "o que eu preciso comprar?", "o que eu tenho que comprar?",
    "o que tem na lista de compras?", "o que está na minha lista de compras?", "falta comprar alguma coisa?", "lê a lista de compras",
    "minha lista de compras", "o que tem pra comprar?", "qual é a minha lista de compras?",
  );
  responde("Farmácia: Dipirona.", "o que falta comprar na farmácia?", "o que tem na lista da farmácia?", "o que falta na farmácia?", "o que eu preciso comprar na farmácia?");
  responde("Mercado: Leite e 2× pão.", "o que falta comprar no mercado?", "o que tem na lista do mercado?");
  assert.deepEqual(ouvir("o que falta comprar?", VAZIO), { resposta: "Não falta comprar nada." });
});

test("quando é", () => {
  responde("Dentista: hoje às 14h.", "quando é o dentista?", "que horas é o dentista?", "qual é o meu próximo compromisso?", "que dia é o dentista?");
  responde("Academia: amanhã às 7h.", "quando é a academia?", "a que horas é a academia?");
  responde("Aniversário da mãe: sexta, 25/12.", "quando é o aniversário da minha mãe?");
  // O que não está nas listas é conversa.
  for (const frase of ["Quando é o Natal?", "Que horas começa o jogo?", "O que é um pinguim?", "Como está o tempo?", "O que tem para jantar?"]) {
    assert.deepEqual(ouvir(frase), { conversa: frase }, frase);
  }
});

test("o bom dia muda com a hora e com o que há para contar", () => {
  const as = (hora: string, tudo = VAZIO) => bomDia({ dia: AGORA.dia, hora }, tudo);
  const livre = "Hoje está livre: nada na agenda, nada vencendo e nada atrasado.";
  assert.equal(as("08:00"), `Bom dia!\n${livre}`);
  assert.equal(as("12:00"), `Boa tarde!\n${livre}`);
  assert.equal(as("18:30"), `Boa noite!\n${livre}`);
  assert.match(as("07:00", TUDO), /^Bom dia!\nHoje: Café com a Ana às 8h e Dentista às 14h\./);
  const cheio = { ...VAZIO, tarefas: ["A", "B", "C", "D", "E", "F"].map((t) => tarefa(t, "2026-12-20")) };
  assert.equal(as("08:00", cheio), "Bom dia!\nAtrasadas: A, B, C e mais 3.");
});

/** O que ele riscou: o tipo e os nomes. */
function risca(tipo: string, ids: string[], ...frases: string[]) {
  for (const frase of frases) {
    const r = ouvir(frase);
    assert.ok("feito" in r, `${frase}: ${JSON.stringify(r)}`);
    assert.deepEqual([r.feito, r.registros.map((x) => x.id)], [tipo, ids], frase);
    const quando = r.registros.map((x) => ("comprado_em" in x ? x.comprado_em : "realizado_em" in x ? x.realizado_em : x.concluida_em));
    assert.ok(quando.every((x) => typeof x === "number" && x > 0), frase);
  }
}

test("conclui uma tarefa dita de vários jeitos", () => {
  risca(
    "tarefas", ["Pagar a luz"], "já paguei a luz.", "eu já paguei a luz", "paguei a luz", "já paguei a conta de luz", "paguei a luz hoje",
    "risca pagar a luz", "risca pagar a luz da lista", "marca pagar a luz como feita", "marca a luz como paga", "conclui a tarefa pagar a luz",
    "concluí a tarefa pagar a luz", "marca a tarefa pagar a luz como concluída", "acabei de pagar a luz", "a luz já está paga", "já foi paga a luz",
    "a luz está paga", "terminei a tarefa de pagar a luz", "dá baixa em pagar a luz", "já paguei a Luz!",
  );
  risca("tarefas", ["Enviar o relatório"], "já enviei o relatório", "terminei o relatório", "concluí o relatório", "acabei o relatório", "o relatório está pronto");
  risca("tarefas", ["Ligar para o João"], "já liguei pro João", "liguei para o João", "acabei de ligar pro João");
  risca("tarefas", ["Pagar a conta de água"], "já paguei a água", "já paguei a conta de água");
  const r = ouvir("já paguei a luz");
  assert.ok("feito" in r);
  assert.deepEqual(r.linhas, ["Pagar a luz", "Ainda faltam 3."]);
});

test("risca as compras, uma ou várias", () => {
  risca("compras", ["Leite"], "já comprei o leite", "comprei leite", "comprei os dois leites", "risca o leite", "peguei o leite", "já comprei leite no mercado");
  risca("compras", ["Leite", "Pão"], "já comprei leite e pão", "comprei leite, pão.", "já comprei o leite e o pão");
  risca("compras", ["Leite", "Pão", "Dipirona"], "já comprei tudo");
  risca("compras", ["Dipirona"], "já comprei tudo da farmácia", "comprei a dipirona");
  risca("desejos", ["Teclado mecânico"], "já comprei o teclado");
  const r = ouvir("já comprei leite, pão e queijo");
  assert.ok("feito" in r);
  assert.deepEqual(r.linhas, ["Leite e Pão", "Não achei: queijo"]);
});

test("na dúvida não risca nada", () => {
  const contas = { ...VAZIO, tarefas: [tarefa("Pagar conta de luz"), tarefa("Pagar conta de água")] };
  assert.deepEqual(ouvir("já paguei a conta", contas), { resposta: "Qual deles? “Pagar conta de luz” e “Pagar conta de água”. Diga o nome inteiro." });
  responde("Não achei “a conta de gás” no que está em aberto.", "já paguei a conta de gás");
  responde("Não achei “o carro” no que está em aberto.", "já lavei o carro");
  responde("Não achei “o Pedro” no que está em aberto.", "já liguei para o Pedro");
  // O verbo é outro.
  assert.deepEqual(ouvir("já paguei a luz", { ...VAZIO, tarefas: [tarefa("Trocar a luz da cozinha")] }), { resposta: "Não achei “a luz” no que está em aberto." });
  // "Já" com interrogação é pergunta, não aviso.
  responde("Ainda não: “Pagar a luz” está em aberto.", "já paguei a luz?");
  responde("Já, sim! “Trocar a lâmpada” está riscado.", "já troquei a lâmpada?");
  // Só estava contando alguma coisa, ou dizendo que não fez.
  for (const frase of ["Ainda não paguei a luz.", "Vi um filme ontem.", "Já almocei.", "Não comprei o leite.", "Gostei da luz.", "Fui ao mercado."]) {
    const r = ouvir(frase);
    assert.ok("conversa" in r, `${frase}: ${JSON.stringify(r)}`);
  }
});

test("anotar continua sendo anotar", () => {
  for (const [frase, tipo] of [
    ["marca dentista sexta às 14h", "compromissos"], ["comprar leite", "compras"], ["me lembra de pagar a luz amanhã", "tarefas"],
    ["adiciona nas tarefas ver o que falta comprar", "tarefas"], ["anota que já paguei a luz", "notas"],
    ["coloca nas tarefas terminar o relatório", "tarefas"], ["marca reunião como combinado amanhã às 10h", "compromissos"],
  ] as const) {
    const r = ouvir(frase);
    assert.ok("tipo" in r, `${frase}: ${JSON.stringify(r)}`);
    if (frase !== "me lembra de pagar a luz amanhã") assert.equal(r.tipo, tipo, frase);
  }
});

test("boa noite: o que foi feito, o que ficou e o que já tem amanhã", () => {
  const as = (dia: number, hora: number) => new Date(2026, 11, dia, hora).getTime();
  const tudo: Guardado = {
    ...TUDO,
    tarefas: [
      ...TUDO.tarefas, tarefa("Lavar o carro", null, as(22, 9)), tarefa("Passear com o cachorro", null, as(22, 7)),
      tarefa("Coisa de ontem", null, as(21, 20)), tarefa("Madrugada de ontem", null, as(22, 2)),
    ],
    compras: [...TUDO.compras, compra("Café", "mercado", null, as(22, 11))],
  };
  const noite =
    "Boa noite!\nHoje você fez: Passear com o cachorro e Lavar o carro.\nComprou: Café.\n" +
    "Ficaram para amanhã: Enviar o relatório e Pagar a luz.\nJá marcado para amanhã: Academia às 7h.";
  responde2(noite, tudo, { dia: "2026-12-22", hora: "22:00" }, "boa noite!", "Boa noite.");
  // À uma da manhã ainda é a noite de terça.
  assert.equal(boaNoite({ dia: "2026-12-23", hora: "01:00" }, tudo), noite);
  assert.equal(boaNoite({ dia: "2026-12-22", hora: "22:00" }, VAZIO), "Boa noite!\nNada pendente, e amanhã está livre. Descanse bem!");
  responde2("Hoje você fez: Passear com o cachorro e Lavar o carro.\nComprou: Café.", tudo, AGORA, "o que eu fiz hoje?", "o que eu já fiz?");
  responde2("Ficaram para amanhã: Enviar o relatório e Pagar a luz.\nJá marcado para amanhã: Academia às 7h.", tudo, AGORA, "o que ficou para amanhã?");
});

function responde2(resposta: string, tudo: Guardado, agora: { dia: string; hora: string }, ...frases: string[]) {
  for (const frase of frases) assert.deepEqual(entender(`Ei Pingo, ${frase}`, agora, tudo.listas, () => "novo", 1, tudo), { resposta }, frase);
}
