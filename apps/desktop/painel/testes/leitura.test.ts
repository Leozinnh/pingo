import assert from "node:assert/strict";
import { test } from "node:test";
import {
  diaParaConferir, diaPorExtenso, escreverPreco, escreverQuantidade, hoje, lerCompra, lerDesejo, lerLink,
  lerPreco, lerTarefa, nomeDoDia, simplificar,
} from "../src/listas/leitura.ts";

// Uma terça-feira.
const AGORA = "2026-12-22";

function espera(digitado: string, texto: string, prazo: string | null, agora = AGORA) {
  const lida = lerTarefa(digitado, agora);
  assert.deepEqual([lida.texto, lida.prazo], [texto, prazo], digitado);
}

test("datas perto de hoje", () => {
  espera("pagar luz amanhã", "pagar luz", "2026-12-23");
  espera("Pagar luz AMANHA", "Pagar luz", "2026-12-23");
  espera("amanhã pagar luz", "pagar luz", "2026-12-23");
  espera("reunião amanhã com João", "reunião com João", "2026-12-23");
  espera("ligar hoje", "ligar", "2026-12-22");
  espera("ligar depois de amanhã", "ligar", "2026-12-24");
  espera("renovar em 10 dias", "renovar", "2027-01-01");
  espera("renovar daqui a 2 semanas", "renovar", "2027-01-05");
  espera("planejar semana que vem", "planejar", "2026-12-28");
});

test("dias da semana são sempre os próximos", () => {
  espera("academia sexta", "academia", "2026-12-25");
  espera("entregar até sexta-feira", "entregar", "2026-12-25");
  espera("entregar na segunda feira", "entregar", "2026-12-28");
  espera("sexta reunião com João", "reunião com João", "2026-12-25");
  espera("feira sábado cedo", "feira cedo", "2026-12-26");
  espera("médico terça", "médico", "2026-12-29");
  espera("médico próxima sexta", "médico", "2026-12-25");
  espera("médico sexta que vem", "médico", "2027-01-01");
  espera("médico terça que vem", "médico", "2026-12-29");
  // Domingo ainda é da semana que começou na segunda.
  espera("médico segunda que vem", "médico", "2026-12-28", "2026-12-27");
});

test("datas escritas", () => {
  espera("natal 25/12", "natal", "2026-12-25");
  espera("natal dia 25/12", "natal", "2026-12-25");
  espera("festa 20/12", "festa", "2027-12-20");
  espera("festa 5/1/27", "festa", "2027-01-05");
  espera("festa 05/01/2028", "festa", "2028-01-05");
  espera("aluguel dia 5", "aluguel", "2027-01-05");
  espera("aluguel no dia 31", "aluguel", "2026-12-31");
  espera("aluguel dia 30", "aluguel", "2027-03-30", "2027-01-31");
  espera("aniversário 3 de março", "aniversário", "2027-03-03");
  espera("aniversário dia 3 de maio de 2028", "aniversário", "2028-05-03");
  espera("bissexto 29/02", "bissexto", "2028-02-29");
});

test("o que não é data fica no texto", () => {
  for (const texto of [
    "pedir segunda via do boleto", "a terça parte", "31/02 não existe", "comprar 1/2 kg de carne",
    "hoje em dia", "Hoje", "sexta", "amanhã", "sextavado", "ler capítulo 12", "nota 25/12/3000x", "diagrama",
  ]) espera(texto, texto, null);
  assert.equal(lerTarefa("pagar luz amanhã", AGORA, false).texto, "pagar luz amanhã");
});

test("prioridade com exclamação solta", () => {
  const ler = (t: string) => { const l = lerTarefa(t, AGORA); return [l.texto, l.prioridade, l.prazo]; };
  assert.deepEqual(ler("pagar luz !"), ["pagar luz", 1, null]);
  assert.deepEqual(ler("!! pagar luz amanhã"), ["pagar luz", 2, "2026-12-23"]);
  assert.deepEqual(ler("pagar luz sexta !!!"), ["pagar luz", 2, "2026-12-25"]);
  assert.deepEqual(ler("Que legal!"), ["Que legal!", 0, null]);
  assert.deepEqual(ler("!"), ["!", 0, null]);
});

test("nomes dos dias", () => {
  assert.equal(hoje(new Date(2026, 0, 5, 23, 59)), "2026-01-05");
  assert.equal(nomeDoDia("2026-12-21", AGORA), "Ontem");
  assert.equal(nomeDoDia("2026-12-25", AGORA), "Sexta, 25/12");
  assert.equal(nomeDoDia("2026-12-01", AGORA), "01/12");
  assert.equal(nomeDoDia("2027-01-05", AGORA), "05/01/2027");
  assert.equal(diaParaConferir("2026-12-22", AGORA), "Hoje");
  assert.equal(diaParaConferir("2026-12-23", AGORA), "Amanhã, quarta 23/12");
  assert.equal(diaParaConferir("2026-12-25", AGORA), "Sexta, 25/12");
  assert.equal(diaParaConferir("2027-01-05", AGORA), "Terça, 05/01/2027");
  assert.equal(diaParaConferir("2026-12-20", AGORA), "Domingo, 20/12");
  assert.equal(diaPorExtenso(AGORA), "Terça, 22 de dezembro");
  assert.equal(simplificar("Ação É ÜBER 👍"), "acao e uber 👍");
});

test("quantidades", () => {
  const ler = (t: string) => { const c = lerCompra(t); return [c.texto, c.quantidade, c.unidade]; };
  assert.deepEqual(ler("2 leite"), ["leite", 2, null]);
  assert.deepEqual(ler("leite 2x"), ["leite", 2, null]);
  assert.deepEqual(ler("2x leite"), ["leite", 2, null]);
  assert.deepEqual(ler("leite x3"), ["leite", 3, null]);
  assert.deepEqual(ler("1,5 kg de carne"), ["carne", 1.5, "kg"]);
  assert.deepEqual(ler("arroz 2kg"), ["arroz", 2, "kg"]);
  assert.deepEqual(ler("500g queijo"), ["queijo", 500, "g"]);
  assert.deepEqual(ler("1 dúzia de ovos"), ["ovos", 1, "dúzia"]);
  assert.deepEqual(ler("2 latas de atum"), ["atum", 2, "latas"]);
  for (const texto of ["leite", "2", "shampoo 3 em 1", "3 em 1", "0 leite", "pilha AA", "Coca 2"]) {
    assert.deepEqual(ler(texto), [texto, null, null]);
  }
  assert.equal(escreverQuantidade(2, null), "2×");
  assert.equal(escreverQuantidade(1.5, "kg"), "1,5 kg");
});

test("preços e links", () => {
  assert.equal(lerPreco("1.299,90"), 129990);
  assert.equal(lerPreco("1299.90"), 129990);
  assert.equal(lerPreco("R$ 350"), 35000);
  assert.equal(lerPreco("1.299"), 129900);
  assert.equal(lerPreco("abc"), null);
  assert.equal(escreverPreco(129990).replace(/\s/, " "), "R$ 1.299,90");
  assert.deepEqual(lerDesejo("teclado novo R$ 350"), { texto: "teclado novo", centavos: 35000, link: null });
  assert.deepEqual(lerDesejo("monitor 1.299,90 reais"), { texto: "monitor", centavos: 129990, link: null });
  assert.deepEqual(lerDesejo("fone https://loja.com/x?a=1 R$99,9"), {
    texto: "fone", centavos: 9990, link: "https://loja.com/x?a=1",
  });
  assert.deepEqual(lerDesejo("www.loja.com/x"), { texto: "loja.com", centavos: null, link: "https://www.loja.com/x" });
  assert.deepEqual(lerDesejo("iPhone 15"), { texto: "iPhone 15", centavos: null, link: null });
  assert.equal(lerLink("loja.com"), "https://loja.com/");
  for (const ruim of ["javascript:alert(1)", "file:///C:/x", "não é link", "loja", ""]) assert.equal(lerLink(ruim), null);
});
