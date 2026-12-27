import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import * as agenda from "./abas/agenda";
import * as compras from "./abas/compras";
import * as conversa from "./abas/conversa";
import * as desejos from "./abas/desejos";
import * as dev from "./abas/dev";
import * as notas from "./abas/notas";
import * as pc from "./abas/pc";
import * as pomodoro from "./abas/pomodoro";
import * as tarefas from "./abas/tarefas";
import { abrirAjuda, ajudaAberta, lerAtalho } from "./ajuda";
import { desfazer, falhar } from "./avisos";
import { luz } from "./casca";
import { el, icone, type NomeDoIcone } from "./dom";
import { carregar, chegaram, gravar } from "./listas/dados";
import { entrarEmCena } from "./palco";

/** Cada aba monta a sua tela em `onde` e devolve o que fazer ao sair dela. */
export interface Aba {
  titulo: string;
  montar(onde: HTMLElement): () => void;
}

const abas: { nome: string; aba: Aba; desenho: NomeDoIcone }[] = [
  { nome: "tarefas", aba: tarefas, desenho: "tarefas" },
  { nome: "agenda", aba: agenda, desenho: "data" },
  { nome: "compras", aba: compras, desenho: "compras" },
  { nome: "desejos", aba: desejos, desenho: "coracaoCheio" },
  { nome: "notas", aba: notas, desenho: "notas" },
  { nome: "pomodoro", aba: pomodoro, desenho: "relogio" },
  { nome: "conversa", aba: conversa, desenho: "conversa" },
  { nome: "pc", aba: pc, desenho: "computador" },
  { nome: "dev", aba: dev, desenho: "codigo" },
];

const barra = document.querySelector<HTMLElement>("#abas")!;
const conteudo = document.querySelector<HTMLElement>("#conteudo")!;
let aberta = "";
let sair = () => {};

const botoes = abas.map(({ nome, aba, desenho }, i) => {
  const botao = el(
    "button",
    { type: "button", role: "tab", title: `${aba.titulo} (Ctrl+${i + 1})`, onclick: () => abrir(nome) },
    icone(desenho),
    el("span", { textContent: aba.titulo }),
  );
  barra.append(botao);
  return botao;
});

/** `nome` pode vir de `src-tauri/src/painel.rs`, que chama as listas todas de "listas". */
function abrir(nome: string) {
  const i = Math.max(0, abas.findIndex((a) => a.nome === nome));
  aberta = abas[i]!.nome;
  sair();
  conteudo.replaceChildren();
  conteudo.scrollTop = 0;
  luz(1);
  entrarEmCena(aberta);
  sair = abas[i]!.aba.montar(conteudo);
  botoes.forEach((botao, j) => {
    botao.ariaSelected = String(i === j);
    botao.tabIndex = i === j ? 0 : -1;
  });
  conteudo.ariaLabel = abas[i]!.aba.titulo;
}

barra.onkeydown = (e) => {
  const passo = { ArrowUp: -1, ArrowDown: 1 }[e.key];
  if (!passo) return;
  e.preventDefault();
  const i = (abas.findIndex((a) => a.nome === aberta) + passo + abas.length) % abas.length;
  abrir(abas[i]!.nome);
  botoes[i]!.focus();
};

/** Onde a pessoa mexeu no texto, o Ctrl+Z é do próprio campo, mesmo que ela tenha apagado tudo. */
const escrevendo = (alvo: EventTarget | null) =>
  alvo instanceof HTMLTextAreaElement ||
  (alvo instanceof HTMLInputElement && (alvo.type === "search" ? alvo.value !== "" : !("intocado" in alvo.dataset)));

addEventListener("keydown", (e) => {
  const tecla = e.key.toLowerCase();
  // Recarregar e imprimir são do navegador, e aqui só atrapalham.
  if (tecla === "f5" || (e.ctrlKey && ["r", "p", "g", "j", "u"].includes(tecla) && !e.altKey)) return e.preventDefault();
  if (ajudaAberta()) return;
  if (tecla === "f1") abrirAjuda();
  else if (e.ctrlKey && !e.altKey && !e.shiftKey && abas[Number(e.key) - 1]) abrir(abas[Number(e.key) - 1]!.nome);
  else if (e.ctrlKey && tecla === "n") {
    conteudo.querySelector<HTMLElement>(".campo input")?.focus();
    dispatchEvent(new Event("criar"));
  } else if (e.ctrlKey && tecla === "z" && !e.shiftKey && !escrevendo(e.target)) desfazer();
  else {
    // Espera a aba dizer se o Esc era dela.
    if (tecla === "escape" && aberta !== "pomodoro") {
      setTimeout(() => {
        if (!e.defaultPrevented) void getCurrentWindow().close();
      });
    }
    return;
  }
  e.preventDefault();
});
// O menu do navegador (recarregar, imprimir...) só serve em campos de texto, para colar.
addEventListener("contextmenu", (e) => {
  if (!(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) e.preventDefault();
});

abrir(location.hash.slice(1));
void carregar();
void lerAtalho();
void listen<string>("abrir-aba", (evento) => abrir(evento.payload));
void listen<{ velhos: string[] }>("listas-mudaram", (evento) => chegaram(evento.payload));
void getCurrentWindow().onCloseRequested(async (evento) => {
  // Sair da aba salva a edição que estiver aberta.
  sair();
  sair = () => {};
  if (await gravar()) return;
  evento.preventDefault();
  abrir(aberta);
  falhar(
    "Não consegui salvar o que você mudou por último, por isso o painel continua aberto.",
    { nome: "Tentar de novo", fazer: gravar },
    { nome: "Fechar sem salvar", fazer: () => void getCurrentWindow().destroy() },
  );
});
