import { el } from "./dom";

const TEMPO = 7000;
const LIMITE = 50;

const lugar = document.querySelector<HTMLElement>("#avisos")!;
const faixa = document.querySelector<HTMLElement>("#falha")!;
const passado: (() => void)[] = [];
let relogio = 0;

/** Um recado curto no rodapé, com um botão opcional. O novo toma o lugar do anterior. */
export function avisar(texto: string, acao?: { nome: string; fazer: () => void }) {
  const sumir = () => lugar.replaceChildren();
  const botao = acao && el("button", {
    type: "button",
    textContent: acao.nome,
    onclick: () => {
      sumir();
      acao.fazer();
    },
  });
  lugar.replaceChildren(el("div", { className: "aviso" }, el("span", { textContent: texto }), botao));
  clearTimeout(relogio);
  relogio = setTimeout(sumir, TEMPO);
}

/** Avisa o que foi feito e guarda como voltar atrás, pelo botão ou com Ctrl+Z. */
export function podeDesfazer(texto: string, voltar: () => void) {
  passado.push(voltar);
  if (passado.length > LIMITE) passado.shift();
  avisar(texto, {
    nome: "Desfazer",
    // Só este: se a pessoa já voltou com Ctrl+Z, ele não está mais na pilha.
    fazer: () => {
      const i = passado.lastIndexOf(voltar);
      if (i >= 0) passado.splice(i, 1)[0]!();
    },
  });
}

export function desfazer() {
  const voltar = passado.pop();
  if (!voltar) return;
  voltar();
  avisar("Desfeito");
}

/** Faixa fixa no alto: fica até o problema se resolver. Sem `texto`, some. */
export function falhar(texto: string | null, ...botoes: { nome: string; fazer: () => void }[]) {
  faixa.hidden = texto === null;
  faixa.replaceChildren(
    el("span", { textContent: texto ?? "" }),
    ...botoes.map((b) => el("button", { type: "button", textContent: b.nome, onclick: b.fazer })),
  );
}
