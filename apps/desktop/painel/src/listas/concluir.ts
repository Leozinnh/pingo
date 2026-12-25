/**
 * "Já paguei a luz", "comprei leite e pão", "risca ligar para o João": acha nas listas o que a pessoa
 * terminou e dá por feito.
 *
 * Na dúvida não risca nada: se duas coisas combinam com a frase, ele pergunta qual delas é.
 */
import type { Compra, Desejo, Tarefa } from "./dados";
import { simplificar } from "./leitura.ts";
import { emLista, type Guardado } from "./perguntas.ts";
import { mesmoAssunto, palavras, pareceVerbo } from "./som.ts";

export type Concluido =
  | { feito: "tarefas"; registros: Tarefa[]; nomes: string; detalhe: string }
  | { feito: "compras"; registros: Compra[]; nomes: string; detalhe: string }
  | { feito: "desejos"; registros: Desejo[]; nomes: string; detalhe: string };

const A_TAREFA = "(?:(?:a|essa|esta|minha) )?tarefas?(?: d[eoa])? ";
const ITEM = "(?:(?:o|esse) )?item ";
const FEITO = "(?:feit|pront|concluid|terminad|resolvid|finalizad|pag|comprad|entregue|enviad|riscad)[oae]?s?";
/** "risca o leite", "conclui a tarefa pagar a luz", "marca a luz como paga". */
const PEDIDO = [
  new RegExp(`^(?:marc|coloc|bot|deix|da|ponh|poe)(?:a|ar|e|ue)? (?<o>.+) (?:como|por) (?<como>${FEITO})$`),
  /^(?:risc(?:a|ar)|risque|da(?:r)? baixa (?:em|n?[oa]s?)|de baixa (?:em|n?[oa]s?)|conclu(?:a|ir|i)|finaliz(?:a|e|ar|ei)|termin(?:a|e|ar|ei)|complet(?:a|e|ar|ei)|acabei(?: com)?) (?!de )(?<o>.+)$/,
];
/** "já paguei a luz", "acabei de mandar o relatório". */
const CONTOU = /^(?:eu )?(?<ja>ja )?(?:eu )?(?<fiz>[a-z]+(?:ei|i)|fiz|pus|trouxe|disse|vim|tive) (?<o>.+)$/;
const ACABOU = /^(?:eu )?(?:ja )?(?:acabei|terminei) de (?<fazer>[a-z]+r) (?<o>.+)$/;
/** "a luz já está paga", "já foi pago o aluguel". */
const PASSIVA = [
  new RegExp(`^(?<o>.+?) (?<ja>ja )?(?:foi|foram|esta|estao|ta|tao) (?<como>${FEITO})$`),
  new RegExp(`^(?<ja>ja )(?:foi|foram|esta|estao|ta|tao) (?<como>${FEITO}) (?<o>.+)$`),
];
const NO_FIM = /(?: (?:hoje|ontem|agora|tambem|ja|d[ao] (?:minha )?lista(?: de (?:compras?|tarefas?))?|n[ao] (?:super)?mercado|n[ao] lista(?: de (?:compras?|tarefas?))?))+$/;

const IRREGULARES: Record<string, string> = {
  fiz: "fazer", pus: "por", trouxe: "trazer", fui: "ir", vi: "ver", li: "ler", disse: "dizer", dei: "dar", vim: "vir", tive: "ter",
};
/** Serve para qualquer tarefa: "terminei o relatório" é "Escrever o relatório". */
const QUALQUER = /^(?:termin|conclu|finaliz|complet|acab|feit|pront|riscad)/;

/** "paguei" vem de "pagar"; "resolvi", de "resolver" ou "resolvir": quem compara tenta os dois. */
function infinitivos(fiz: string): string[] {
  if (IRREGULARES[fiz]) return [IRREGULARES[fiz]];
  if (/[gq]uei$/.test(fiz)) return [fiz.replace(/guei$/, "gar").replace(/quei$/, "car")];
  if (fiz.endsWith("ei")) return [`${fiz.slice(0, -2)}ar`];
  return [`${fiz.slice(0, -1)}er`, `${fiz.slice(0, -1)}ir`];
}
const doParticipio = (como: string): string[] | null =>
  QUALQUER.test(como) ? null : /^pag/.test(como) ? ["pagar"] : [`${como.replace(/(?:ad|id|u)[oae]s?$/, "")}${/id/.test(como) ? "er" : "ar"}`];

interface Pedido {
  /** O que foi feito, com os acentos: "a luz". */
  objeto: string;
  /** O verbo no infinitivo; `null` serve para qualquer um. */
  fazer: string[] | null;
  /** A pessoa deixou claro que terminou algo. Sem isto, só vale se a lista confirmar. */
  certeza: boolean;
}

function lerPedido(texto: string): Pedido | null {
  const fim = NO_FIM.exec(simplificar(texto));
  const limpo = fim ? texto.slice(0, fim.index) : texto;
  // Sem vírgulas para comparar, mas do mesmo tamanho.
  const simples = simplificar(limpo).replace(/[,!?.;:]/g, " ");
  const montar = (o: string, fazer: string[] | null, certeza: boolean): Pedido | null => {
    const onde = simples.lastIndexOf(o);
    let objeto = limpo.slice(onde, onde + o.length).trim();
    const tarefa = new RegExp(`^(?:${A_TAREFA}|${ITEM})`).exec(simplificar(objeto));
    if (tarefa) objeto = objeto.slice(tarefa[0].length);
    // "conclui a tarefa pagar a luz": o verbo é o da tarefa.
    const [primeira = ""] = simplificar(objeto).split(" ");
    if (tarefa) fazer = null;
    if (!fazer && pareceVerbo(primeira) && palavras(objeto).length > 1) {
      return { objeto: objeto.slice(primeira.length + 1), fazer: [primeira], certeza };
    }
    return objeto ? { objeto, fazer, certeza } : null;
  };

  for (const padrao of PEDIDO) {
    const achado = padrao.exec(simples)?.groups;
    if (achado) return montar(achado.o!, achado.como ? doParticipio(achado.como) : null, true);
  }
  for (const padrao of PASSIVA) {
    const achado = padrao.exec(simples)?.groups;
    if (achado) return montar(achado.o!, doParticipio(achado.como!), achado.ja !== undefined);
  }
  const acabou = ACABOU.exec(simples)?.groups;
  if (acabou) return montar(acabou.o!, [acabou.fazer!], true);
  const contou = CONTOU.exec(simples)?.groups;
  if (contou) return montar(contou.o!, QUALQUER.test(contou.fiz!) ? null : infinitivos(contou.fiz!), contou.ja !== undefined);
  return null;
}

type Candidato = { tipo: Concluido["feito"]; id: string; texto: string; quanto: number };
const COMPRADO = new Set(["comprar", "pegar"]);

/**
 * O que riscar das listas, ou uma resposta: não achou, ou ficou em dúvida. `null` se a frase não fala de
 * algo terminado. Com ponto de interrogação, ela pergunta se já fez.
 */
export function concluir(texto: string, pergunta: boolean, tudo: Guardado, instante: number): Concluido | { resposta: string } | null {
  const pedido = lerPedido(texto);
  if (!pedido) return null;
  const { objeto, fazer, certeza } = pedido;
  const comprou = fazer?.some((verbo) => COMPRADO.has(verbo)) ?? false;

  const procurar = (o_que: string, abertos = true): Candidato[] => {
    const dito = palavras(o_que);
    const candidatos: Candidato[] = [];
    const ver = (tipo: Candidato["tipo"], itens: { id: string; texto: string }[], verbo: string[] | null) => {
      for (const { id, texto } of itens) candidatos.push({ tipo, id, texto, quanto: mesmoAssunto(dito, verbo, texto) });
    };
    if (comprou || !fazer) ver("compras", tudo.compras.filter((c) => (c.comprado_em === null) === abertos), null);
    // Sem um "já", "vi o jogo" só vale para a tarefa "Ver o jogo", com o mesmo verbo.
    const tarefas = tudo.tarefas
      .filter((t) => (t.concluida_em === null) === abertos)
      .filter((t) => certeza || !fazer || pareceVerbo(palavras(t.texto)[0]))
      .toSorted((a, b) => (a.prazo ?? "9").localeCompare(b.prazo ?? "9") || a.ordem - b.ordem);
    ver("tarefas", tarefas, fazer);
    if (comprou) ver("desejos", tudo.desejos.filter((d) => (d.realizado_em === null) === abertos), null);
    const servem = candidatos.filter((c) => c.quanto > 0);
    // O nome igualzinho vence os que só contêm o que ela disse.
    const iguais = servem.filter((c) => c.quanto === 1);
    return iguais.length ? iguais.slice(0, 1) : servem;
  };

  if (simplificar(objeto) === "tudo" && !comprou) return null;
  if (pergunta) {
    const [aberto] = procurar(objeto);
    if (aberto) return { resposta: `Ainda não: “${aberto.texto}” está em aberto.` };
    const [feito] = procurar(objeto, false);
    return feito ? { resposta: `Já, sim! “${feito.texto}” está riscado.` } : null;
  }

  if (comprou && /^tudo(?: (?:d|n)[ao] )?/.test(simplificar(objeto))) {
    const onde = palavras(objeto).slice(1);
    const listas = tudo.listas.filter((l) => onde.length === 0 || mesmoAssunto(onde, null, l.nome) > 0).map((l) => l.id);
    const itens = tudo.compras.filter((c) => c.comprado_em === null && listas.includes(c.lista));
    if (itens.length) return riscar(itens.map((c) => ({ tipo: "compras", id: c.id, texto: c.texto, quanto: 1 })), []);
    return certeza ? { resposta: "Não tinha nada para comprar." } : null;
  }

  const achados = procurar(objeto);
  if (achados.length === 1 && achados[0]!.quanto === 1) return riscar(achados, []);
  // "leite, pão e ovos" são três coisas; "pão e leite" pode ser uma tarefa só, já procurada acima.
  const partes = objeto.split(/\s*,\s*(?:e )?| e /i).filter(Boolean);
  if (partes.length > 1) {
    const cada = partes.map((parte) => ({ parte, itens: procurar(parte) }));
    const duvida = cada.find(({ itens }) => itens.length > 1);
    if (duvida) return qual(duvida.itens);
    const certos = cada.flatMap(({ itens }) => itens);
    // Uma mesma lista por vez, para um "Desfazer" só.
    const juntos = certos.filter((c, i) => c.tipo === certos[0]!.tipo && certos.findIndex((d) => d.id === c.id) === i);
    if (juntos.length) {
      return riscar(juntos, cada.filter(({ itens }) => !itens.some((c) => c.tipo === juntos[0]!.tipo)).map(({ parte }) => parte));
    }
  }
  if (achados.length > 1) return qual(achados);
  if (achados.length) return riscar(achados, []);
  return certeza ? { resposta: `Não achei “${objeto.replace(/^(?:para|pra|com|de|em) /i, "")}” no que está em aberto.` } : null;

  function riscar(itens: Candidato[], faltaram: string[]): Concluido {
    const ids = new Set(itens.map((c) => c.id));
    const nomes = emLista(itens.map((c) => c.texto));
    const detalhe = (sobram: number) => (faltaram.length ? `Não achei: ${faltaram.join(", ")}` : sobram ? `Ainda falta${sobram > 1 ? "m" : ""} ${sobram}.` : "Era o que faltava!");
    const { tipo } = itens[0]!;
    if (tipo === "tarefas") {
      const abertas = tudo.tarefas.filter((t) => t.concluida_em === null && !ids.has(t.id)).length;
      const registros = tudo.tarefas.filter((t) => ids.has(t.id)).map((t) => ({ ...t, concluida_em: instante }));
      return { feito: tipo, registros, nomes, detalhe: detalhe(abertas) };
    }
    if (tipo === "compras") {
      const registros = tudo.compras.filter((c) => ids.has(c.id)).map((c) => ({ ...c, comprado_em: instante }));
      const listas = new Set(registros.map((c) => c.lista));
      const abertas = tudo.compras.filter((c) => c.comprado_em === null && listas.has(c.lista) && !ids.has(c.id)).length;
      return { feito: tipo, registros, nomes, detalhe: detalhe(abertas) };
    }
    const registros = tudo.desejos.filter((d) => ids.has(d.id)).map((d) => ({ ...d, realizado_em: instante }));
    return { feito: tipo, registros, nomes, detalhe: faltaram.length ? detalhe(0) : "" };
  }
}

const qual = (itens: Candidato[]) => ({
  resposta: `Qual deles? ${emLista(itens.map((c) => `“${c.texto}”`))}. Diga o nome inteiro.`,
});
