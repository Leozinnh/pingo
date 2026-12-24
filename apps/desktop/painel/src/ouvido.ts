/**
 * A página que ninguém vê: abre quando a pessoa pede algo ao Pingo por voz, anota e fecha. Os comandos
 * úteis ela só reconhece: quem pergunta e faz é `src-tauri/src/comandos`. A conversa também: quem fala com
 * a DeepSeek, se a pessoa ligou, é `src-tauri/src/ia.rs`.
 * Quem a abre e fecha é `src-tauri/src/ouvido/mod.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import { entender, type Anotado, type Comando } from "./listas/comando";
import { novoId, ordemNoFim, type ListaDeCompras } from "./listas/dados";
import { momento } from "./listas/leitura";

/** Como `Feito`, em `src-tauri/src/ouvido/mod.rs`. */
type Feito =
  | { fim: "anotado"; tipo: Anotado["tipo"]; ids: string[]; linhas: [string, string] }
  | { fim: "comando"; comando: Comando }
  | { fim: "resposta" | "conversa"; texto: string }
  | { fim: "sem_dia" | "nao_entendi" }
  | { fim: "erro"; motivo: string };

async function atender(): Promise<Feito> {
  const frase = await invoke<string>("ouvido_frase");
  const tudo = await invoke<{ listas: ListaDeCompras[] } & Record<string, { ordem: number }[]>>("ler_listas");
  const listas = tudo.listas.toSorted((a, b) => a.ordem - b.ordem);
  const ordens = ["tarefas", "compras", "desejos"].flatMap((tipo) => tudo[tipo]!);
  const resposta = entender(frase, momento(), listas, novoId, ordemNoFim(ordens));
  if ("comando" in resposta) return { fim: "comando", comando: resposta.comando };
  if ("resposta" in resposta) return { fim: "resposta", texto: resposta.resposta };
  if ("conversa" in resposta) return { fim: "conversa", texto: resposta.conversa };
  if ("falta" in resposta) return { fim: resposta.falta === "dia" ? "sem_dia" : "nao_entendi" };
  const { tipo, registros, linhas } = resposta;
  await invoke("salvar", { tipo, registros });
  return { fim: "anotado", tipo, ids: registros.map((r) => r.id), linhas };
}

const feito = await atender().catch((erro): Feito => ({ fim: "erro", motivo: String(erro) }));
await invoke("ouvido_feito", { feito });
