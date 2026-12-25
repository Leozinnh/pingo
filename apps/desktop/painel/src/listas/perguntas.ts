/**
 * O que ele responde olhando as listas: "o que eu tenho hoje?", "o que falta comprar?", "quando é o
 * dentista?". O bom dia é a mesma conta, com uma saudação antes. Tudo fica neste computador.
 *
 * Como nos comandos, só vale a frase inteira: o que sobrar de fora é conversa, não uma pergunta às listas.
 */
import type { Compra, Compromisso, Desejo, ListaDeCompras, Tarefa } from "./dados";
import {
  diferenca, escreverHora, escreverQuantidade, lerCompromisso, momento, nomeDoDia, simplificar, somarDias, type Momento,
} from "./leitura.ts";
import { proxima, vezes } from "./repeticao.ts";
import { mesmoAssunto, palavras } from "./som.ts";

/** O que está no disco, como `ler_listas` devolve. */
export interface Guardado {
  listas: ListaDeCompras[];
  tarefas: Tarefa[];
  compromissos: Compromisso[];
  compras: Compra[];
  desejos: Desejo[];
}
export const VAZIO: Guardado = { listas: [], tarefas: [], compromissos: [], compras: [], desejos: [] };

export const ME_DIZ =
  "(?:(?:voce )?sabe(?: me)?(?: dizer| falar)?(?: ai)? |(?:me )?(?:diz|diga|dizer|fala|fale|falar|conta|informa|mostra|ve|le|leia|lista|liste|lembra|lembre)(?: ai)?(?: pra mim| para mim)? )?";
const QUE = "(?:o )?que(?: e)?(?: que)?(?: eu| a gente| nos)?";
const TENHO = "(?:tenho|tem|temos|ha|vou ter|vai ter|vamos ter)";
const MARCADO = "(?: (?:marcad[oa]s?|agendad[oa]s?|programad[oa]s?|n[ao] (?:minha |meu )?(?:agenda|calendario)))*";
const ALGO = "(?:algum(?:a coisa)?|algo|alguma|nada|muita coisa|um|uma)?(?: ?(?:compromissos?|tarefas?))?";
const FAZER = "(?:fazer|terminar|concluir|entregar|resolver)";
const COMPRAR = "(?:comprar|compra|pegar)";
const CARRINHO = "(?:n?a )?(?:minha )?(?:lista (?:de compras?|do (?:super)?mercado)|compras)";

const inteira = (padrao: string) => new RegExp(`^(?:${ME_DIZ})(?:${padrao})$`, "u");
const DIA = inteira(
  `${QUE} (?:${TENHO}|falta)${MARCADO}|(?:eu )?${TENHO} o que${MARCADO}|(?:eu )?${TENHO} ${ALGO}${MARCADO}` +
    "|(?:como|qual)(?: e| que)*(?: (?:esta|ta|fica|vai ser|sera|e|anda))? (?:o )?(?:meu )?dia|(?:o )?(?:meu )?(?:resumo|dia)(?: d[oe](?: meu)? dia)?",
);
const AGENDA = inteira(
  `(?:quais|quantos|que)(?: sao)?(?: os)?(?: meus)?(?: proximos)? compromissos(?: (?:que )?(?:eu )?${TENHO})?${MARCADO}|(?:os )?meus(?: proximos)? compromissos` +
    "|(?:como|qual)(?: e| que)*(?: (?:esta|ta|fica|e))? (?:a )?(?:minha )?(?:agenda|semana)|(?:a )?minha (?:agenda|semana)",
);
const PROXIMO = inteira("(?:qual(?: e)?(?: o)? )?(?:o )?(?:meu )?proximo compromisso|qual(?: e)?(?: o)? meu compromisso");
const TAREFAS = inteira(
  `${QUE} (?:tenho|tem|preciso|precisa|falta|devo|ficou|sobrou)(?: (?:que|pra|para|a|de))? ${FAZER}|(?:quais|quantas|que)(?: sao)?(?: as)?(?: minhas)? tarefas(?: (?:que )?(?:eu )?(?:tenho|tem|faltam|falta|sobraram)(?: (?:que|pra|para|a))?(?: ${FAZER})?)?` +
    "|(?:as )?minhas tarefas|(?:a )?(?:minha )?lista de tarefas" +
    `|${QUE} (?:tem|tenho|esta|ta|falta) (?:na (?:minha )?lista de tarefas|nas (?:minhas )?tarefas)`,
);
const ATRASADO = inteira(
  `(?:${QUE}|quais(?: sao)?(?: as)?(?: minhas)?(?: tarefas)?|(?:eu )?(?:tem|tenho)(?: alguma?)?(?: (?:coisa|tarefa))?(?: algo)?|(?:as )?(?:minhas )?tarefas)?(?: (?:que )?(?:eu )?(?:esta|ta|estao|tao|tenho|tem|ficou|ficaram))? ?(?:em )?(?:atras(?:o|ad[oa]s?)|vencid[oa]s?)`,
);
const VENCE = inteira(`(?:${QUE}|quais(?: (?:as )?(?:minhas )?tarefas)?|(?:quais )?tarefas(?: que)?) (?:vencem?|venc(?:e|em)r|vai vencer|vao vencer)`);
const COMPRAS = inteira(
  `${QUE} (?:tenho|tem|preciso|precisa|falta|devo|ficou|sobrou)(?: (?:que|pra|para|a|de))? ${COMPRAR}|falta(?: (?:eu )?${COMPRAR})?(?: (?:alguma coisa|algo|o que))` +
    `|${QUE} (?:tem|tenho|esta|ta|falta) ${CARRINHO}|(?:qual(?: e)? |como (?:esta|ta) )?${CARRINHO}`,
);
const FIZ = inteira(`${QUE} (?:(?:ja )?(?:fiz|terminei|conclui|resolvi|comprei|foi feito)|(?:eu )?consegui fazer)(?: (?:hoje|ate agora|no dia))*|(?:o )?(?:meu )?resumo da noite`);
const FICOU = inteira(`${QUE} (?:ficou|sobrou|ficaram|deixei)(?: (?:de|pra|para) fazer)? (?:pra|para) amanha`);
const SAUDACAO = /^(?:muito )?(bom dia|boa tarde|boa noite)$/;
const QUANDO_E = /^(?:quando|(?:a |em )?que horas|(?:em )?que dia)(?: que)?(?: (?:e|eh|vai ser|sera|cai|tenho|tem|esta marcad[oa]|ficou|comeca))? (?:que (?:e|eh|tenho|tem) )?((?:o |a |os |as )?(?:meu |minha )?.+)$/;

const SEMANA_QUE_VEM = /(?:^| )(?:(?:n?a|d?a|pra|para)(?: a)? )?(?:semana que vem|proxima semana)(?= |$)/;
const ESTA_SEMANA = /(?:^| )(?:(?:pra|para|d?n?ess[ae]|d?n?est[ae]|a|na|da) )+(?:ess[ae] |est[ae] )?semana(?: toda| inteira)?(?= |$)/;
const PARTE_DO_DIA = / (?:de|da|a|pela) (?:manha|tarde|noite)$/;

/** A resposta, se a frase for uma pergunta às listas. `pedido` vem sem acentos nem pontuação. */
export function perguntar(pedido: string, agora: Momento, tudo: Guardado): string | null {
  const saudacao = SAUDACAO.exec(pedido);
  if (saudacao) return saudacao[1] === "boa noite" ? boaNoite(agora, tudo) : bomDia(agora, tudo);
  if (FIZ.test(pedido)) return oQueFez(agora, tudo).join("\n") || "Hoje ainda não marquei nada como feito.";
  if (FICOU.test(pedido)) return oQueFicou(agora, tudo).join("\n") || "Não ficou nada: amanhã está livre.";

  const listas = achaLista(pedido, tudo.listas);
  if (COMPRAS.test(listas.resto)) return oQueFaltaComprar(tudo, listas.lista);
  const { de, ate, resto, semana } = achaPeriodo(pedido, agora);
  if (ATRASADO.test(resto) && !de) {
    const atrasadas = tarefasEntre(tudo, "", somarDias(agora.dia, -1));
    return atrasadas.length ? `${atrasado(atrasadas)}.` : "Nada atrasado. Está tudo em dia!";
  }
  if (VENCE.test(resto)) return semana ? osDias(de!, ate!, agora, tudo) : oDia(de ?? agora.dia, agora, tudo, true);
  if (PROXIMO.test(resto) && !de) return proximo(agora, tudo);
  if (TAREFAS.test(resto) && !de) return asTarefas(agora, tudo);
  if (AGENDA.test(resto) || (semana && DIA.test(resto))) {
    if (de === ate && de) return oDia(de, agora, tudo);
    return osDias(de ?? agora.dia, ate ?? somarDias(agora.dia, 7), agora, tudo);
  }
  if (DIA.test(resto) || TAREFAS.test(resto)) {
    return semana ? osDias(de!, ate!, agora, tudo) : oDia(de ?? agora.dia, agora, tudo);
  }
  const quando = QUANDO_E.exec(pedido);
  return quando ? quandoE(quando[1]!, agora, tudo) : null;
}

/** O que ele conta na primeira vez do dia em que a pessoa mexe no computador. */
export function bomDia(agora: Momento, tudo: Guardado): string {
  const oi = agora.hora < "12:00" ? "Bom dia!" : agora.hora < "18:00" ? "Boa tarde!" : "Boa noite!";
  return `${oi}\n${oDia(agora.dia, agora, tudo)}`;
}

/** Antes das quatro da manhã, para quem está acordado ainda é o dia anterior. Como em `src-tauri/src/bomdia.rs`. */
const VIROU = "04:00";
const diaDe = (ms: number) => momento(new Date(ms - 4 * 3_600_000)).dia;
const diaDaPessoa = ({ dia, hora }: Momento) => (hora < VIROU ? somarDias(dia, -1) : dia);

/** O que ele conta no fim do dia: o que foi feito, o que ficou e o que já está marcado para amanhã. */
export function boaNoite(agora: Momento, tudo: Guardado): string {
  const [fez, ficou] = [oQueFez(agora, tudo), oQueFicou(agora, tudo)];
  const fim = ficou.length ? [] : [fez.length ? "Não ficou nada para trás. Descanse bem!" : "Nada pendente, e amanhã está livre. Descanse bem!"];
  return ["Boa noite!", ...fez, ...ficou, ...fim].join("\n");
}

function oQueFez(agora: Momento, { tarefas, compras, desejos }: Guardado): string[] {
  const hoje = diaDaPessoa(agora);
  const nomes = <T extends { texto: string }>(coisas: T[], quando: (coisa: T) => number | null) =>
    coisas
      .filter((c) => quando(c) !== null && diaDe(quando(c)!) === hoje)
      .sort((a, b) => quando(a)! - quando(b)!)
      .map((c) => curto(c.texto));
  const [fez, comprou, ganhou] = [
    nomes(tarefas, (t) => t.concluida_em), nomes(compras, (c) => c.comprado_em), nomes(desejos, (d) => d.realizado_em),
  ];
  return [
    fez.length && `Hoje você fez: ${emLista(fez)}.`,
    comprou.length && `Comprou: ${emLista(comprou)}.`,
    ganhou.length && `Realizou: ${emLista(ganhou)}.`,
  ].filter((linha) => linha !== 0);
}

function oQueFicou(agora: Momento, tudo: Guardado): string[] {
  const hoje = diaDaPessoa(agora);
  const amanha = somarDias(hoje, 1);
  const ficaram = tarefasEntre(tudo, "", hoje).map((t) => curto(t.texto));
  const marcados = [...compromissosDe(tudo, amanha, agora).map(comHora), ...tarefasEntre(tudo, amanha, amanha).map((t) => curto(t.texto))];
  return [
    ficaram.length && `${ficaram.length > 1 ? "Ficaram" : "Ficou"} para amanhã: ${emLista(ficaram)}.`,
    marcados.length && `${ficaram.length ? "Já marcado para amanhã" : "Amanhã"}: ${emLista(marcados)}.`,
  ].filter((linha) => linha !== 0);
}

/** Tira da frase o dia ou a semana. Sem nenhum dos dois, `de` é `null`. */
function achaPeriodo(pedido: string, { dia }: Momento): { de: string | null; ate: string | null; resto: string; semana: boolean } {
  const domingo = somarDias(dia, 6 - ((new Date(`${dia}T00:00Z`).getUTCDay() + 6) % 7));
  const sem = (padrao: RegExp) => pedido.replace(padrao, " ").replace(/ (?:de|pra|para)\s*$/, "").replace(/\s+/g, " ").trim();
  if (SEMANA_QUE_VEM.test(pedido)) {
    return { de: somarDias(domingo, 1), ate: somarDias(domingo, 7), resto: sem(SEMANA_QUE_VEM) || "minha agenda", semana: true };
  }
  if (ESTA_SEMANA.test(pedido)) return { de: dia, ate: domingo, resto: sem(ESTA_SEMANA) || "minha agenda", semana: true };
  const lido = lerCompromisso(pedido.replace(PARTE_DO_DIA, ""), { dia, hora: "00:00" }, { hora: true, avisos: true, repetir: true });
  return { de: lido.dia, ate: lido.dia, resto: (lido.dia ? lido.texto : pedido).replace(/^e | (?:de|d[ao]|pra|para)$/g, ""), semana: false };
}

/** "na farmácia", "da lista do mercado": tira da frase o nome de uma lista da pessoa. */
function achaLista(pedido: string, listas: ListaDeCompras[]): { resto: string; lista: ListaDeCompras | null } {
  for (const lista of listas) {
    const nome = simplificar(lista.nome).replace(/[^\p{L}\p{N} ]/gu, ".");
    const achado = new RegExp(` ((?:pra|para|d|n)?[ao]?s? ?(?:lista (?:de compras )?(?:d[aeo]s? )?)?)${nome}$`, "u").exec(pedido);
    if (!achado) continue;
    const resto = pedido.slice(0, achado.index);
    // "o que tem na lista da farmácia" e "o que falta na farmácia" ficam sem o fim.
    return { resto: COMPRAS.test(resto) ? resto : `${resto} comprar`, lista };
  }
  return { resto: pedido, lista: null };
}

const porPrazo = (a: Tarefa, b: Tarefa) =>
  (a.prazo ?? "9").localeCompare(b.prazo ?? "9") || b.prioridade - a.prioridade || a.ordem - b.ordem;

/** As tarefas abertas com prazo entre estes dias, os dois incluídos. */
const tarefasEntre = ({ tarefas }: Guardado, de: string, ate: string) =>
  tarefas.filter((t) => t.concluida_em === null && t.prazo !== null && t.prazo >= de && t.prazo <= ate).sort(porPrazo);

/** Os compromissos deste dia, na ordem. Os de hoje que já passaram ficam de fora. */
const compromissosDe = ({ compromissos }: Guardado, dia: string, agora: Momento) =>
  compromissos
    .filter((c) => vezes(c, dia, dia).length > 0 && (dia !== agora.dia || c.hora === null || c.hora >= agora.hora))
    .sort((a, b) => (a.hora ?? "").localeCompare(b.hora ?? ""));

export const as = (hora: string) => `${hora.startsWith("01") ? "à" : "às"} ${escreverHora(hora)}`;
const comHora = ({ texto, hora }: Compromisso) => (hora ? `${curto(texto)} ${as(hora)}` : curto(texto));
const atrasado = (tarefas: Tarefa[]) => `${tarefas.length > 1 ? "Atrasadas" : "Atrasada"}: ${emLista(tarefas.map((t) => curto(t.texto)))}`;

/** Um dia: a agenda, o que vence e, se for hoje, o que já passou do prazo. */
function oDia(dia: string, agora: Momento, tudo: Guardado, soTarefas = false): string {
  const eHoje = dia === agora.dia;
  const nome = nomeDoDia(dia, agora.dia);
  const marcados = soTarefas ? [] : compromissosDe(tudo, dia, agora);
  const vencem = tarefasEntre(tudo, dia, dia);
  const atrasadas = eHoje ? tarefasEntre(tudo, "", somarDias(dia, -1)) : [];
  const partes = [
    marcados.length && `${nome}: ${emLista(marcados.map(comHora))}`,
    vencem.length && `${vencem.length > 1 ? "Vencem" : "Vence"} ${/^\d/.test(nome) ? "em " : ""}${nome.toLowerCase()}: ${emLista(vencem.map((t) => curto(t.texto)))}`,
    atrasadas.length && atrasado(atrasadas),
  ].filter(Boolean);
  if (partes.length) return `${partes.join(".\n")}.`;
  if (soTarefas) return `Nada vence ${/^\d/.test(nome) ? "em " : ""}${nome.toLowerCase()}.`;
  return eHoje ? "Hoje está livre: nada na agenda, nada vencendo e nada atrasado." : `${nome} está livre: nada na agenda e nada vencendo.`;
}

/** Vários dias, uma linha para cada um que tiver alguma coisa. */
function osDias(de: string, ate: string, agora: Momento, tudo: Guardado): string {
  const linhas: string[] = [];
  let sobraram = 0;
  for (let i = 0; i <= diferenca(de, ate); i++) {
    const dia = somarDias(de, i);
    const coisas = [...compromissosDe(tudo, dia, agora).map(comHora), ...tarefasEntre(tudo, dia, dia).map((t) => curto(t.texto))];
    if (coisas.length === 0) continue;
    if (linhas.length < 5) linhas.push(`${nomeDoDia(dia, agora.dia)}: ${emLista(coisas)}`);
    else sobraram += coisas.length;
  }
  if (linhas.length === 0) return de > agora.dia ? "Semana que vem está livre por enquanto." : "Nada marcado para os próximos dias.";
  return `${linhas.join(".\n")}.${sobraram ? `\nE mais ${sobraram} depois.` : ""}`;
}

function asTarefas(agora: Momento, { tarefas }: Guardado): string {
  const abertas = tarefas.filter((t) => t.concluida_em === null).sort(porPrazo);
  if (abertas.length === 0) return "Nenhuma tarefa. Está tudo feito!";
  const nomes = abertas.map(({ texto, prazo }) => {
    if (!prazo) return curto(texto);
    return `${curto(texto)} (${prazo < agora.dia ? "atrasada" : nomeDoDia(prazo, agora.dia).toLowerCase()})`;
  });
  return `${abertas.length === 1 ? "Falta 1 tarefa" : `Faltam ${abertas.length} tarefas`}: ${emLista(nomes, 5)}.`;
}

function oQueFaltaComprar({ listas, compras }: Guardado, so: ListaDeCompras | null): string {
  const linhas = listas
    .filter((lista) => !so || lista.id === so.id)
    .toSorted((a, b) => a.ordem - b.ordem)
    .map(({ id, nome }) => ({ nome, itens: compras.filter((c) => c.lista === id && c.comprado_em === null).sort((a, b) => a.ordem - b.ordem) }))
    .filter(({ itens }) => itens.length > 0)
    .map(({ nome, itens }) =>
      `${nome}: ${emLista(itens.map((c) => (c.quantidade === null ? curto(c.texto) : `${escreverQuantidade(c.quantidade, c.unidade)} ${curto(c.texto).toLowerCase()}`)), 8)}.`);
  if (linhas.length === 0) return so ? `Nada na lista ${so.nome}.` : "Não falta comprar nada.";
  return linhas.join("\n");
}

/** Quando cada compromisso acontece de novo, do mais perto para o mais longe. */
const daquiPraFrente = (agora: Momento, { compromissos }: Guardado) =>
  compromissos
    .flatMap((c) => {
      const passou = c.hora !== null && c.hora < agora.hora;
      const dia = proxima(c, passou ? somarDias(agora.dia, 1) : agora.dia);
      return dia ? [{ ...c, dia }] : [];
    })
    .sort((a, b) => a.dia.localeCompare(b.dia) || (a.hora ?? "").localeCompare(b.hora ?? ""));

const contarQuando = ({ texto, dia, hora }: { texto: string; dia: string; hora: string | null }, agora: Momento) =>
  `${curto(texto)}: ${nomeDoDia(dia, agora.dia).toLowerCase()}${hora ? ` ${as(hora)}` : ""}.`;

function proximo(agora: Momento, tudo: Guardado): string {
  const [este] = daquiPraFrente(agora, tudo);
  return este ? contarQuando(este, agora) : "Nada marcado na agenda.";
}

/** "quando é o dentista?" Se não for nada dele, é conversa: "que dia é o Natal?" */
function quandoE(assunto: string, agora: Momento, tudo: Guardado): string | null {
  const procurado = palavras(assunto);
  const prazos = tudo.tarefas.filter((t) => t.concluida_em === null && t.prazo !== null)
    .map(({ texto, prazo }) => ({ texto, dia: prazo!, hora: null }));
  const este = [...daquiPraFrente(agora, tudo), ...prazos].find(({ texto }) => mesmoAssunto(procurado, null, texto) > 0);
  return este ? contarQuando(este, agora) : null;
}

/** "A, B e C" ou "A, B, C e mais 4". */
export function emLista(nomes: string[], limite = 4): string {
  const [primeiros, resto] = nomes.length > limite ? [nomes.slice(0, limite - 1), nomes.length - limite + 1] : [nomes, 0];
  if (resto) return `${primeiros.join(", ")} e mais ${resto}`;
  return primeiros.length < 2 ? (primeiros[0] ?? "") : `${primeiros.slice(0, -1).join(", ")} e ${primeiros.at(-1)}`;
}

/** Um nome comprido demais encheria o balão sozinho. */
const curto = (texto: string) => (texto.length <= 44 ? texto : `${texto.slice(0, 43).trimEnd()}…`);
