/**
 * As listas na memória e o caminho delas até o disco.
 *
 * A tela muda na hora e a gravação vai para uma fila, em ordem. Se uma falhar, ela e as seguintes
 * ficam na fila, um aviso aparece e nada se perde enquanto o painel estiver aberto.
 */
import { invoke } from "@tauri-apps/api/core";
import { falhar, podeDesfazer } from "../avisos";
import type { Repetir } from "./leitura";

interface Registro {
  id: string;
}
export interface Tarefa extends Registro {
  texto: string;
  /** "AAAA-MM-DD" */
  prazo: string | null;
  prioridade: number;
  ordem: number;
  /** Datas com hora são milissegundos, como em `Date.now()`. */
  concluida_em: number | null;
}
export interface Compromisso extends Registro {
  texto: string;
  /** "AAAA-MM-DD". Se ele se repete, é o dia de que se contam os outros. */
  dia: string;
  /** "HH:MM"; `null` é o dia todo. */
  hora: string | null;
  repetir: Repetir;
  /** Soma de `AVISO`, de `leitura.ts`. */
  avisos: number;
}
export interface ListaDeCompras extends Registro {
  nome: string;
  ordem: number;
}
export interface Compra extends Registro {
  lista: string;
  texto: string;
  quantidade: number | null;
  unidade: string | null;
  ordem: number;
  comprado_em: number | null;
}
export interface Desejo extends Registro {
  texto: string;
  centavos: number | null;
  link: string | null;
  prioridade: number;
  ordem: number;
  realizado_em: number | null;
}
/** Só no app, ou também em um post-it: na área de trabalho, atrás das janelas, ou por cima de tudo. */
export type LugarDaNota = "app" | "area" | "tela";
export type CorDaNota = "amarelo" | "rosa" | "verde" | "azul" | "laranja" | "roxo";
export interface Nota extends Registro {
  texto: string;
  /** No topo da lista. */
  fixada: 0 | 1;
  lugar: LugarDaNota;
  cor: CorDaNota;
  alterado_em: number;
}

// As chaves são os nomes de `Tipo` em `src-tauri/src/banco.rs`.
interface Tabelas {
  tarefas: Tarefa;
  compromissos: Compromisso;
  listas: ListaDeCompras;
  compras: Compra;
  desejos: Desejo;
  notas: Nota;
}
type Tipo = keyof Tabelas;

const tabelas: { [T in Tipo]: Map<string, Tabelas[T]> } = {
  tarefas: new Map(),
  compromissos: new Map(),
  listas: new Map(),
  compras: new Map(),
  desejos: new Map(),
  notas: new Map(),
};
const mapa = <T extends Tipo>(tipo: T) => tabelas[tipo] as Map<string, Tabelas[T]>;

export const novoId = () => crypto.randomUUID();
export const todos = <T extends Tipo>(tipo: T): Tabelas[T][] => [...mapa(tipo).values()];

const ouvintes = new Set<() => void>();
/** Chama `ouvinte` a cada mudança; devolve como parar. */
export function aoMudar(ouvinte: () => void): () => void {
  ouvintes.add(ouvinte);
  return () => ouvintes.delete(ouvinte);
}
const mudou = () => ouvintes.forEach((ouvinte) => ouvinte());

let lido = false;
/** Falso até a primeira leitura terminar: é cedo para dizer que uma lista está vazia. */
export const carregado = () => lido;

export async function carregar() {
  try {
    const tudo = await invoke<{ [T in Tipo]: Tabelas[T][] }>("ler_listas");
    for (const tipo of Object.keys(tabelas) as Tipo[]) {
      const tabela = mapa(tipo);
      // O que a pessoa já escreveu enquanto carregava é mais novo.
      for (const registro of tudo[tipo]) if (!tabela.has(registro.id)) tabela.set(registro.id, registro);
    }
    lido = true;
    falhar(null);
  } catch (erro) {
    falhar(`Não consegui abrir as suas listas: ${erro}.`, { nome: "Tentar de novo", fazer: carregar });
  }
  mudou();
}

/**
 * O Pingo anotou, concluiu ou desfez algo que a pessoa pediu por voz com o painel aberto, ou ela mexeu
 * em um post-it. Os `velhos` mudaram no banco: esquecidos aqui, a leitura traz como ficaram, ou nada,
 * se foram apagados.
 */
export async function chegaram({ velhos }: { velhos: string[] }) {
  await gravar();
  for (const tipo of Object.keys(tabelas) as Tipo[]) for (const id of velhos) mapa(tipo).delete(id);
  await carregar();
}

const fila: [comando: string, dados: Record<string, unknown>][] = [];
let gravando: Promise<boolean> | null = null;

/** Grava o que estiver na fila. Responde se ficou tudo no disco. */
export function gravar(): Promise<boolean> {
  gravando ??= esvaziar().finally(() => (gravando = null));
  return gravando;
}

async function esvaziar(): Promise<boolean> {
  let falhou = false;
  while (fila.length > 0) {
    try {
      await invoke(...fila[0]!);
    } catch (erro) {
      falhar(`Não consegui salvar: ${erro}. O que você mudou só está nesta janela, não a feche.`, {
        nome: "Tentar de novo",
        fazer: gravar,
      });
      return false;
    }
    fila.shift();
    falhou ||= !document.querySelector<HTMLElement>("#falha")!.hidden;
  }
  if (falhou) falhar(null);
  return true;
}

function pedir(comando: string, dados: Record<string, unknown>) {
  fila.push([comando, dados]);
  mudou();
  void gravar();
}

export function salvar<T extends Tipo>(tipo: T, ...registros: Tabelas[T][]) {
  for (const registro of registros) mapa(tipo).set(registro.id, registro);
  pedir("salvar", { tipo, registros });
}

/**
 * Salva uma nota. O post-it dela pode ter mudado no meio-tempo: com o `antes`, a versão de que a pessoa
 * partiu aqui, o banco junta as duas em vez de ficar só com esta.
 */
export function salvarNota(antes: Nota, depois: Nota) {
  const base = mapa("notas").has(depois.id) ? antes : undefined;
  mapa("notas").set(depois.id, depois);
  pedir("salvar", { tipo: "notas", registros: [{ ...depois, base }] });
}

/** Apaga e oferece desfazer. */
export function apagar<T extends Tipo>(tipo: T, registros: Tabelas[T][], aviso: string) {
  const ids = registros.map((r) => r.id);
  for (const id of ids) mapa(tipo).delete(id);
  pedir("apagar", { tipo, ids });
  podeDesfazer(aviso, () => {
    for (const registro of registros) mapa(tipo).set(registro.id, registro);
    pedir("restaurar", { tipo, ids });
  });
}

/** Salva uma mudança que dá para desfazer. */
export function mudar<T extends Tipo>(tipo: T, antes: Tabelas[T], depois: Tabelas[T], aviso: string) {
  salvar(tipo, depois);
  podeDesfazer(aviso, () => salvar(tipo, antes));
}

/** Posição de quem entra no fim: a hora serve, e só cresce. */
export const ordemNoFim = (itens: { ordem: number }[]) =>
  itens.reduce((maior, item) => Math.max(maior, item.ordem + 1), Date.now());

export const emOrdem = <T extends { ordem: number }>(itens: T[]) => itens.sort((a, b) => a.ordem - b.ordem);

/** Coloca `item` nesta posição entre os `vizinhos` (já sem ele). Devolve quem mudou de ordem. */
export function colocar<T extends { ordem: number }>(item: T, vizinhos: T[], posicao: number): T[] {
  const antes = vizinhos[posicao - 1]?.ordem;
  const depois = vizinhos[posicao]?.ordem;
  if (antes === undefined && depois === undefined) return [item];
  const ordem = antes === undefined ? depois! - 1000 : depois === undefined ? antes + 1000 : (antes + depois) / 2;
  if (ordem !== antes && ordem !== depois) return [{ ...item, ordem }];
  // Acabou o espaço entre os dois números: conta tudo de novo.
  const inicio = vizinhos[0]!.ordem;
  return vizinhos.toSpliced(posicao, 0, item).map((vizinho, i) => ({ ...vizinho, ordem: inicio + i * 1000 }));
}
