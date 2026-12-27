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

test("notas que viram post-it", () => {
  const joao = { texto: "Ligar para o João" };
  espera("Ei Pingo, anote na tela: ligar para o João.", "notas", { ...joao, lugar: "tela" });
  espera("Ei Pingo, anota aí na tela ligar para o João amanhã às 3 da tarde.", "notas", { lugar: "tela" });
  espera("Ei Pingo, coloca na área de trabalho: ligar para o João.", "notas", { ...joao, lugar: "area" });
  espera("Ei Pingo, faz um post-it: ligar para o João.", "notas", { ...joao, lugar: "tela" });
  espera("Ei Pingo, anota ligar para o João num post it.", "notas", { ...joao, lugar: "tela" });
  espera("Ei Pingo, anota ligar para o João.", "notas", { ...joao, lugar: "app", cor: "amarelo" });
  espera("Ei Pingo, me lembra de passar um pano na tela.", "tarefas", { texto: "Passar um pano na tela" });
  espera("Ei Pingo, anota tela nova para o celular.", "notas", { texto: "Tela nova para o celular", lugar: "app" });
});

test("sem um pedido claro, nada é anotado", () => {
  for (const frase of [
    "", "Ei Pingo.", "Ei, Pingo! Por favor.", "E aí ele falou que não vinha.", "Você viu o jogo de ontem?",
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

test("os comandos úteis", () => {
  const pedidos = {
    cache: [
      "Ei Pingo, limpa meu cache.", "Ei Pingo, limpe o cash.", "Ei, Pingo! Limpar o cachê do computador.",
      "Pingo, você pode apagar os arquivos temporários, por favor?", "Ei Pingo, limpa a pasta temp.",
      "Ei Pingo, limpa o cache agora.",
    ],
    dns: [
      "EI PINGO, LIMPA MEU DNS", "Ei Pingo, limpa o meu D.N.S.", "Ei Pingo, limpa meu D N S.",
      "Ei Pingo, limpa o cache do DNS.", "Ei Pingo, renova o DNS.",
    ],
    lixeira: ["Ei Pingo, esvazia a lixeira.", "Ei Pingo, esvazi a lixeira.", "Ei Pingo, limpa minha lixeira."],
    bloquear: ["Ei Pingo, bloqueia a tela.", "Ei Pingo, bloquei a tela.", "Ei Pingo, tranca o computador."],
    gerenciador: ["Ei Pingo, abre o gerenciador de tarefas."],
    estado: ["Ei Pingo, como está o computador?", "Ei Pingo, quanto tem de memória?", "Ei Pingo, quanto espaço eu tenho no disco?", "Ei Pingo, quanta memória está em uso?"],
    abracadabra: [
      "Ei Pingo, abracadabra!", "Ei Pingo, abra cadabra.", "Ei Pingo, abra-cadabra.", "Ei Pingo, a bracadabra.",
      "Ei Pingo, faz uma mágica.", "Ei Pingo, faça um truque.",
    ],
    hackear: [
      "Ei Pingo, hackeie.", "Ei Pingo, hackeia.", "Ei Pingo, hackei!", "Ei Pingo, hacker.", "Ei Pingo, raqueie.",
      "Ei Pingo, raquei.", "Ei Pingo, raqueeie.", "Ei Pingo, raquei ao computador.", "Ei Pingo, rackeie.", "Ei Pingo, hackeie o computador.", "Ei Pingo, hackeia a NASA.", "Ei Pingo, modo hacker.",
      "Ei Pingo, ativa o modo hacker.", "Ei Pingo, hack e tudo.", "Ei Pingo, Hack e tudo bem?", "Ei Pingo, hackeie tudo!", "Ei Pingo, traquei tudo.",
      "Ei Pingo, rakhiriê tudo!", "Ei Pingo, rakeria tudo.", "Ei Pingo, traqueia tudo a...", "Ei Pingo, hack.",
    ],
    piada: ["Ei Pingo, conta uma piada.", "Ei Pingo, me conta outra piada!", "Ei Pingo, manda uma piada aí."],
    danca: ["Ei Pingo, dança!", "Ei Pingo, faz uma dancinha."],
    guitarra: ["Ei Pingo, toca guitarra!", "Ei Pingo, toque uma música.", "Ei Pingo, faz um solo de guitarra."],
    selfie: ["Ei Pingo, tira uma selfie.", "Ei Pingo, selfie!"],
    malabarismo: ["Ei Pingo, faz malabarismo.", "Ei Pingo, faça um malabarismo pra mim."],
    bolhas: ["Ei Pingo, solta umas bolhas.", "Ei Pingo, faça bolhas de sabão!", "Ei Pingo, vamos brincar de estourar bolhas."],
    bola: ["Ei Pingo, joga a bola!", "Ei Pingo, vamos jogar bola.", "Ei Pingo, bola!"],
    aviao: ["Ei Pingo, solta o aviãozinho.", "Ei Pingo, faz um avião de papel."],
    pega_pega: ["Ei Pingo, vamos brincar de pega-pega.", "Ei Pingo, pega pega!"],
    pescaria: ["Ei Pingo, pesca o ponteiro!", "Ei Pingo, pesque o meu mouse.", "Ei Pingo, vamos brincar de pescaria.", "Ei Pingo, pesca o mause."],
    chute: ["Ei Pingo, chuta o ponteiro!", "Ei Pingo, chute o mouse.", "Ei Pingo, dá um chute no ponteiro."],
    surfe: ["Ei Pingo, surfa na janela!", "Ei Pingo, surfe!", "Ei Pingo, surfe em uma janela.", "Ei Pingo, vamos brincar de surfar."],
    cama_elastica: ["Ei Pingo, pula na janela!", "Ei Pingo, cama elástica!", "Ei Pingo, pule em cima da janela.", "Ei Pingo, vamos brincar de cama elástica."],
    cabecada: ["Ei Pingo, dá uma cabeçada!", "Ei Pingo, dê uma cabeçada na janela.", "Ei Pingo, bate a cabeça na janela."],
    brincar: ["Ei Pingo, vamos brincar!", "Ei Pingo, brinca comigo.", "Ei Pingo, quero jogar."],
  };
  for (const [comando, frases] of Object.entries(pedidos)) {
    for (const frase of frases) assert.deepEqual(ouvir(frase), { comando }, frase);
  }
});

test("o que parece comando mas é para anotar, ou para nada", () => {
  espera("Ei Pingo, adicione na lista de tarefas limpar o cache.", "tarefas", { texto: "Limpar o cache" });
  espera("Ei Pingo, me lembra de esvaziar a lixeira.", "tarefas", { texto: "Esvaziar a lixeira" });
  espera("Ei Pingo, anota limpar o DNS do cliente.", "notas", { texto: "Limpar o DNS do cliente" });
  espera("Ei Pingo, me lembra de ver aula de dança.", "tarefas", { texto: "Ver aula de dança" });
  espera("Ei Pingo, me lembra de comprar uma bola.", "tarefas", { texto: "Comprar uma bola" });
  espera("Ei Pingo, me lembra de marcar a pescaria.", "tarefas", { texto: "Marcar a pescaria" });
  espera("Ei Pingo, adicione na lista de tarefas ver a aula de surfe.", "tarefas", { texto: "Ver a aula de surfe" });
  for (const frase of [
    "Limpa o cache do cliente.", "Apaga tudo.", "Limpa a pasta documentos.", "Não limpa o cache.",
    "Limpa meu cache e apaga os documentos.", "Apaga a lista de compras.", "Abra a porta.", "Hackeia o vizinho.", "Aceite tudo.", "Traga tudo.", "Acabe com tudo.",
  ]) {
    assert.deepEqual(ouvir(frase), { falta: "nada" }, frase);
    // Chamando por ele, no máximo vira conversa.
    assert.deepEqual(ouvir(`Ei Pingo, ${frase}`), { conversa: frase }, frase);
  }
});

test("comandos que o transcritor escreveu errado", () => {
  const pedidos = {
    lixeira: [
      "limpe a lixeira", "limpe a lixeira pra mim", "limpe a licheira", "limpia lixeira", "lime a lixeira", "limpem a lixeira", "limpe-a lixeira",
      "Limpe a ligeira", "vazia a lixeira", "esvaziar lixeira", "limpe a lixeiro", "clumpa a lixeira",
    ],
    cache: ["limpe o cachê", "limpo meu cache", "limpe o caxe"],
    bloquear: ["bloqueie a tenda", "bloqueio a tela"],
    piada: ["conte uma piadinha", "conta uma pia da"],
    hackear: ["rack e o computador", "rakeei tudo", "hacke o computador"],
  };
  for (const [comando, frases] of Object.entries(pedidos)) {
    for (const frase of frases) assert.deepEqual(ouvir(`Ei Pingo, ${frase}.`), { comando }, frase);
  }
  for (const frase of [
    "Como limpar a lixeira?", "Não esvazia a lixeira.", "Limpe a geladeira.", "Onde fica a lixeira?", "Abre a lixeira.", "Cadê minha lixeira?", "Limpa a mesa.", "Abre a janela.", "Fecha a janela.", "Limpa a janela.", "Como se pesca?", "Chuta quantos anos eu tenho.", "Pula essa música.",
    "Como está o tempo?", "Me conta uma história.", "Qual a capital da França?", "Você gosta de mágica?", "Apaga a luz.", "Tudo bem?",
    "O que é um hacker?", "Como está a sua vida?", "Conta uma novidade.",
  ]) {
    assert.ok("conversa" in ouvir(`Ei Pingo, ${frase}`), frase);
  }
});

test("desligar o computador com hora marcada", () => {
  // Nos testes são 10:00.
  const pedidos: Record<string, number> = {
    "desligue meu computador em 90 minutos": 5400, "desligue o computador em noventa minutos": 5400,
    "desliga o computador em 30 minutos": 1800, "desliza o computador em 30 minutos": 1800,
    "desligue o PC daqui a 1h30": 5400, "desligue o PC daqui a uma hora e meia": 5400, "desligue o PC em hora e meia": 5400,
    "desligue meu computador em duas horas": 7200, "desligar o computador em quarenta e cinco minutos": 2700,
    "desliga tudo daqui a meia hora": 1800, "programe o computador para desligar em 1 hora e 20 minutos": 4800,
    "programa o computador para desligarem uma hora e vinte minutos": 4800, "desligue o computador em cento e vinte minutos": 7200,
    "desligue o computador em 1,5 hora": 5400, "desligue o computador em 5400 segundos": 5400, "desligue em 10 minutos": 600,
    "você pode desligar o meu computador em vinte minutos, por favor": 1200, "desligue o computador em vinte e cinco minutos": 1500,
    "desligue o computador às 23h": 46800, "desligue o computador às 11 e meia da noite": 48600, "desliga o computador a s11 e meia da noite": 48600,
    "desligue o computador às onze e meia": 5400, "desligue o computador às 9": 39600, "desligue o computador à meia-noite": 50400,
    "desligue o computador": 0, "desliga o PC agora": 0,
  };
  for (const [frase, segundos] of Object.entries(pedidos)) {
    assert.deepEqual(ouvir(`Ei Pingo, ${frase}.`), { comando: { desligar: { segundos } } }, frase);
  }
  for (const frase of ["cancele o desligamento", "cancela o desligamento do computador", "não desligue o computador", "não desligue mais o computador", "não precisa mais desligar"]) {
    assert.deepEqual(ouvir(`Ei Pingo, ${frase}.`), { comando: "nao_desligar" }, frase);
  }
  // Na dúvida, não desliga.
  for (const frase of [
    "Desligue a luz.", "Desligue o computador quando o download acabar.", "Desligue o computador em 30 dias.", "Como desligar o computador?",
    "Desligue o computador do João em 5 minutos.", "Desligue o computador em 1.000 minutos.", "Desligue.", "O computador vai desligar em 10 minutos.",
  ]) assert.ok("conversa" in ouvir(`Ei Pingo, ${frase}`), frase);
  espera("Ei Pingo, me lembra de desligar o computador.", "tarefas", { texto: "Desligar o computador" });
});

test("a hora e o dia ele mesmo responde", () => {
  const respostas = {
    "São 10:00.": [
      "Ei Pingo, que horas são?", "Ei Pingo, que horas agora?", "Ei Pingo, que horas são agora?", "Ei, Pingo! Quê horas são?",
      "Ei Pingo, me diz que horas são, por favor.", "Ei Pingo, você sabe que horas são?", "Ei Pingo, qual é a hora?",
      "Ei Pingo, que hora é?", "Ei Pingo, me fala as horas.", "Ei Pingo, quantas horas são?", "Que horas são?",
      "Ei Pingo, que horas que são aí?", "Ei Pingo, você pode me dizer as horas?",
    ],
    "Hoje é terça, 22 de dezembro de 2026.": [
      "Ei Pingo, que dia é hoje?", "Ei Pingo, hoje é que dia?", "Ei Pingo, que dia da semana é hoje?",
      "Ei Pingo, qual é a data de hoje?", "Ei Pingo, qual a data?", "Ei Pingo, me diz que dia é hoje.",
      "Ei Pingo, em que dia estamos?", "Ei Pingo, que ano é?", "Ei Pingo, em que mês estamos?", "Ei Pingo, que dia que é hoje?",
    ],
    "Amanhã é quarta, 23 de dezembro de 2026.": ["Ei Pingo, que dia é amanhã?"],
    "Ontem foi segunda, 21 de dezembro de 2026.": ["Ei Pingo, que dia foi ontem?"],
  };
  for (const [resposta, frases] of Object.entries(respostas)) {
    for (const frase of frases) assert.deepEqual(ouvir(frase), { resposta }, frase);
  }
  const em = (dia: string, hora: string, frase: string) => entender(frase, { dia, hora }, [], () => "x", 1);
  for (const [hora, resposta] of [
    ["00:00", "É meia-noite em ponto."], ["00:05", "É 0:05."], ["01:30", "É 1:30."], ["12:00", "É meio-dia em ponto."],
    ["22:37", "São 22:37."],
  ] as const) assert.deepEqual(em("2026-12-22", hora, "Ei Pingo, que horas são?"), { resposta });
  assert.deepEqual(em("2028-01-01", "10:00", "Ei Pingo, que dia é hoje?"), { resposta: "Hoje é sábado, 1 de janeiro de 2028." });
  // Não são perguntas para o relógio.
  for (const frase of ["Que horas começa o jogo?", "Que dia é o Natal?", "Que dia horrível.", "Quantas horas tem um ano?"]) {
    assert.deepEqual(ouvir(`Ei Pingo, ${frase}`), { conversa: frase }, frase);
  }
  espera("Ei Pingo, anota que horas são duas coisas.", "notas", {});
});

test("o que ele não conhece vira conversa, sem o nome dele e só se ele foi chamado", () => {
  assert.deepEqual(ouvir("Ei Pingo, tudo bem?"), { conversa: "Tudo bem?" });
  assert.deepEqual(ouvir("Ô Pingo, por favor, me explica o que é um pinguim."), { conversa: "Me explica o que é um pinguim." });
  assert.deepEqual(ouvir("Tudo bem com você?"), { falta: "nada" });
  // Um pedido de anotar que ficou pela metade não é conversa.
  assert.deepEqual(ouvir("Ei Pingo, coloca na agenda reunião com o João."), { falta: "dia" });
});

test("lembrete rápido", () => {
  const bolo = { texto: "Tirar o bolo", dia: "2026-12-22", hora: "10:20", avisos: 1, repetir: "nunca" };
  for (const frase of [
    "Ei Pingo, me lembra em 20 minutos de tirar o bolo.", "Ei Pingo, me lembra de tirar o bolo em 20 minutos.",
    "Ei Pingo, me lembre daqui a vinte minutos de tirar o bolo", "Ei Pingo, daqui a 20 minutos me lembra de tirar o bolo",
    "Ei Pingo, me avisa daqui 20 min pra tirar o bolo", "Ei Pingo, me lembra em 20 minutinhos de tirar o bolo",
  ]) espera(frase, "compromissos", bolo);
  espera("Ei Pingo, me lembra em vinte e cinco minutos de ligar para o João", "compromissos", { texto: "Ligar para o João", hora: "10:25", avisos: 1 });
  espera("Ei Pingo, me lembra daqui a uma hora e meia de sair", "compromissos", { texto: "Sair", hora: "11:30", avisos: 1 });
  espera("Ei Pingo, me lembra daqui a 1h30 de sair", "compromissos", { texto: "Sair", hora: "11:30", avisos: 1 });
  espera("Ei Pingo, me lembra em 3 horas de sair", "compromissos", { texto: "Sair", hora: "13:00", avisos: 1 });
  espera("Ei Pingo, me lembra em meia hora de sair", "compromissos", { texto: "Sair", hora: "10:30", avisos: 1 });
  espera("Ei Pingo, me lembra em 10 minutos", "compromissos", { texto: "Lembrete", hora: "10:10", avisos: 1 });
  espera("Ei Pingo, coloca um timer de 10 minutos", "compromissos", { texto: "Timer", hora: "10:10", avisos: 1 });
  espera("Ei Pingo, timer de cinco minutos para o macarrão", "compromissos", { texto: "O macarrão", hora: "10:05", avisos: 1 });
  const r = ouvir("Ei Pingo, me lembra em 20 minutos de tirar o bolo.");
  assert.deepEqual("linhas" in r && r.linhas, ["Tirar o bolo", "Daqui a 20 min, às 10h20"]);
});

test("o lembrete rápido nunca avisa antes da hora", () => {
  const r = entender("Ei Pingo, me lembra em 20 minutos de tirar o bolo.", { ...AGORA, segundos: 40 }, LISTAS, () => "a", 1);
  assert.equal("tipo" in r && r.tipo === "compromissos" && r.registros[0]!.hora, "10:21");
});
