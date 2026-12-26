import assert from "node:assert/strict";
import { test } from "node:test";
import { entender } from "../src/listas/comando.ts";
import { lerPorta } from "../src/listas/dev.ts";

// Uma terça-feira.
const AGORA = { dia: "2026-12-22", hora: "10:00" };
const LISTAS = [{ id: "mercado", nome: "Mercado", ordem: 1 }];
const ouvir = (frase: string) => entender(frase, AGORA, LISTAS, () => "id", 1000);

test("o número da porta, dito de qualquer jeito", () => {
  const portas: Record<string, number | null> = {
    "3000": 3000, "80 80": 8080, "oitenta oitenta": 8080, "tres mil": 3000, "oito mil e oitenta": 8080, "mil e quinhentos": 1500,
    "cinquenta e um setenta e tres": 5173, "cinco mil cento e setenta e tres": 5173, "tres zero zero zero": 3000,
    "vinte e sete zero dezessete": 27017, "cinquenta e quatro trinta e dois": 5432, "quatro mil e duzentos": 4200,
    "tres mil e um": 3001, "oitenta": 80, "quatro quatro tres": 443, "nove mil": 9000,
    "0": null, "70000": null, "da frente": null, "3000 do vizinho": null, "": null,
  };
  for (const [dito, numero] of Object.entries(portas)) assert.equal(lerPorta(dito), numero, dito);
});

test("quem está na porta", () => {
  const pedidos: Record<number, string[]> = {
    3000: [
      "quem está na porta 3000?", "quem está na 3000?", "quem tá na porta 3.000?", "quem é que está na porta três mil?",
      "o que está usando a porta 3000?", "me diz quem está usando a porta 3000", "a porta 3000 está ocupada?", "porta 3000",
      "tem alguém na porta 3000?", "tem alguma coisa rodando na porta 3000?", "libera a porta 3000", "de quem é a porta 3000?",
      "quem está na porta 3000 agora?", "você sabe quem está na porta 3000?", "qual programa está na porta 3000?",
    ],
    5173: ["o que está rodando na porta 5173?", "que processo está usando a porta 5.173?", "o que é que tá na porta cinquenta e um setenta e três?", "o que tem na porta 5173"],
    8080: ["quem está usando a porta oitenta oitenta?", "quem está na porta 80 80?", "quem está na porta oitenta-oitenta?", "quem usa a porta oito mil e oitenta?", "quem está na localhost:8080?"],
    80: ["quem está na porta 80?", "quem está na porta oitenta?"],
  };
  for (const [numero, frases] of Object.entries(pedidos)) {
    for (const frase of frases) assert.deepEqual(ouvir(`Ei Pingo, ${frase}`), { comando: { porta: { numero: Number(numero) } } }, frase);
  }
});

test("os pedidos de quem programa", () => {
  const pedidos = {
    erro: [
      "explica esse erro", "explique este erro.", "me explica o erro que eu copiei", "que erro é esse?", "que erro é esse aqui?", "o que significa esse erro?",
      "o que é esse erro?", "o que quer dizer esse erro", "qual é o erro?", "por que deu esse erro?", "como eu resolvo esse erro?", "traduz esse erro para mim",
      "você pode me explicar esse erro, por favor?", "me ajuda com esse erro",
    ],
    daily: [
      "resumo para a daily", "me dá a daily", "me dá o resumo da daily", "faz o resumo pra daily", "daily", "minha daily", "monta a minha daily", "o que eu fiz ontem?", "me dá a deili",
      "o que foi que eu fiz ontem?", "me conta o que eu fiz ontem", "o que a gente fez ontem?", "resumo para a reunião diária", "o que eu programei ontem?", "quais foram os meus commits de ontem?",
      "me mostra a daily", "no que eu trabalhei ontem?",
    ],
    commits: [
      "falta commitar alguma coisa?", "falta comitar alguma coisa?", "falta alguma coisa pra commitar?", "o que falta commitar?", "esqueci de commitar", "eu esqueci de comitar alguma coisa?",
      "tem alguma coisa sem commit?", "tem commit esquecido?", "tenho algo para commitar?", "esqueci de dar push", "falta fazer commit?", "tem commits pendentes?", "como estão os meus projetos?",
      "falta subir alguma coisa pro GitHub?", "git status",
    ],
    deploy: [
      "posso fazer deploy?", "posso fazer o deploy hoje?", "posso dar deploy agora?", "posso fazer deploy na sexta?", "posso subir para produção?", "posso subir o site para produção?",
      "posso colocar isso em produção?", "será que eu posso fazer deploy?", "dá pra fazer deploy hoje?", "é sexta, vou fazer deploy", "hoje é sexta-feira, posso fazer deploy?", "vou fazer deploy",
      "vou fazer um deploy agora", "posso fazer de ploy?", "posso publicar o site?", "deploy na sexta",
    ],
    sexta: [
      "simula a sexta-feira", "simule a sexta", "simula uma sexta", "simular a sexta-feira", "modo sexta", "modo sexta-feira", "ativa o modo sexta", "finge que é sexta", "finge que hoje é sexta-feira",
      "simula o pânico", "simula o pânico da sexta", "simula um deploy na sexta", "pânico na sexta", "entra em pânico",
    ],
  };
  for (const [comando, frases] of Object.entries(pedidos)) {
    for (const frase of frases) assert.deepEqual(ouvir(`Ei Pingo, ${frase}`), { comando }, frase);
  }
});

test("os surtos em tela cheia", () => {
  const surtos: Record<string, string[]> = {
    forca: ["simula um force push", "simula o force push na main", "finge que deu force push", "simula um force puxe"],
    conflito: ["simula um conflito", "simula um conflito de merge", "finge que deu conflito"],
    de_novo: ["simula o mesmo erro", "simula um erro repetido"],
    compilou: ["finge que funcionou", "finge que compilou"],
    segredo: ["simula uma senha no commit", "simula uma chave vazando"],
    madrugada: ["simula a madrugada", "finge que são três da manhã"],
    internet: ["simula um npm install", "simula um npm install infinito"],
    sextou: ["sextou!", "simula o sextou"],
  };
  for (const [qual, frases] of Object.entries(surtos)) {
    for (const frase of frases) assert.deepEqual(ouvir(`Ei Pingo, ${frase}`), { comando: { surto: { qual } } }, frase);
  }
  for (const frase of ["surta!", "surta aí", "dá um surto", "faz um escândalo", "pode surtar"]) {
    assert.deepEqual(ouvir(`Ei Pingo, ${frase}`), { comando: { surto: {} } }, frase);
  }
  for (const frase of ["Resolver o conflito.", "Instalar a internet.", "Comprar chave de fenda.", "Funcionou.", "Que surto foi esse?"]) {
    assert.ok(!("comando" in ouvir(`Ei Pingo, ${frase}`)), frase);
  }
});

test("o que fala dessas coisas mas é para anotar", () => {
  const anotar: Record<string, [tipo: string, texto: string]> = {
    "me lembra de fazer deploy sexta": ["compromissos", "Fazer deploy"],
    "lembrar de fazer deploy sexta": ["compromissos", "Fazer deploy"],
    "me lembra que falta commitar": ["tarefas", "Falta commitar"],
    "me lembra de commitar": ["tarefas", "Commitar"],
    "comprar porta": ["compras", "Porta"],
    "marca daily amanhã às 9h": ["compromissos", "Daily"],
    "adiciona na lista de tarefas explicar o erro": ["tarefas", "Explicar o erro"],
    "anota a porta 3000 é do site": ["notas", "A porta 3000 é do site"],
    "coloca na agenda deploy na sexta às 15h": ["compromissos", "Deploy"],
    "adiciona na lista de tarefas fazer deploy": ["tarefas", "Fazer deploy"],
  };
  for (const [frase, [tipo, texto]] of Object.entries(anotar)) {
    const r = ouvir(`Ei Pingo, ${frase}`);
    assert.ok("tipo" in r, `${frase}: ${JSON.stringify(r)}`);
    assert.deepEqual([r.tipo, r.registros[0]!.texto], [tipo, texto], frase);
  }
  // Nem anotar, nem comando.
  for (const frase of [
    "Sexta tem reunião.", "Quem está na porta?", "Abre a porta.", "A porta está aberta.", "Fecha a porta 3 da sala.", "O que é um deploy?", "O que é daily?", "O que é um commit?",
    "Não posso fazer deploy.", "Cometi um erro.", "Foi um erro.", "Quem ganhou em 2002?", "Quem é o João?", "Explica esse texto.", "Sexta.", "Quem está em 1º?",
  ]) {
    assert.ok(!("comando" in ouvir(frase)), frase);
    assert.ok(!("comando" in ouvir(`Ei Pingo, ${frase}`)), frase);
  }
  // Estas continuam sendo das listas.
  for (const frase of ["O que eu fiz hoje?", "O que eu tenho sexta?", "O que falta comprar?", "O que falta fazer?"]) {
    assert.ok("resposta" in ouvir(`Ei Pingo, ${frase}`), frase);
  }
});
