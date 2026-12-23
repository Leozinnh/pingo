import { listen } from "@tauri-apps/api/event";
import * as listas from "./abas/listas";
import * as pomodoro from "./abas/pomodoro";

/** Cada aba monta a sua tela em `onde` e devolve o que fazer ao sair dela. */
export interface Aba {
  titulo: string;
  montar(onde: HTMLElement): () => void;
}

// As chaves são os nomes usados em `src-tauri/src/painel.rs`.
const abas: Record<string, Aba> = { listas, pomodoro };

const barra = document.querySelector<HTMLElement>("#abas")!;
const conteudo = document.querySelector<HTMLElement>("#conteudo")!;
let sair = () => {};

const botoes = Object.entries(abas).map(([nome, aba]) => {
  const botao = document.createElement("button");
  botao.type = "button";
  botao.role = "tab";
  botao.textContent = aba.titulo;
  botao.onclick = () => abrir(nome);
  barra.append(botao);
  return { nome, botao };
});

function abrir(nome: string) {
  const aba = abas[nome] ?? listas;
  sair();
  conteudo.replaceChildren();
  sair = aba.montar(conteudo);
  for (const b of botoes) b.botao.ariaSelected = String(abas[b.nome] === aba);
}

abrir(location.hash.slice(1));
void listen<string>("abrir-aba", (evento) => abrir(evento.payload));
