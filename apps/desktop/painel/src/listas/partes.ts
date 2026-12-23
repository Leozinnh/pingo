/** Pedaços de tela que tarefas, compras e desejos têm em comum. */
import festa from "../imagens/festa.webp";
import digitando from "../imagens/digitando.webp";
import sentado from "../imagens/sentado.webp";
import { el, icone } from "../dom";

const POSES = { festa, digitando, sentado };

/** Tela vazia: o Pingo, o que falta e um exemplo que a pessoa pode experimentar com um clique. */
export function vazio(pose: keyof typeof POSES, titulo: string, texto: string, exemplo?: { texto: string; usar(): void }) {
  return el(
    "div",
    { className: `vazio ${pose}` },
    el("img", { src: POSES[pose], alt: "" }),
    el("h2", { textContent: titulo }),
    el("p", { textContent: texto }),
    exemplo && el("button", { type: "button", className: "exemplo", textContent: exemplo.texto, onclick: exemplo.usar }),
  );
}

const PAGINA = 100;

/** O que já foi feito: começa recolhido e mostra aos poucos, porque só cresce. */
export function gaveta(nome: string, aoMudar: () => void) {
  let aberta = false;
  let limite = PAGINA;
  const quantos = el("span", { className: "quantos" });
  const botao = el(
    "button",
    {
      type: "button",
      className: "gaveta",
      ariaExpanded: "false",
      onclick: () => {
        aberta = !aberta;
        limite = PAGINA;
        botao.ariaExpanded = String(aberta);
        aoMudar();
      },
    },
    icone("seta"),
    el("span", { textContent: nome }),
    quantos,
  );
  const mais = el("button", {
    type: "button",
    className: "discreto",
    textContent: "Mostrar mais",
    onclick: () => {
      limite += PAGINA;
      aoMudar();
    },
  });
  return {
    botao,
    mais,
    /** Os itens que cabem mostrar agora. */
    atender<T>(itens: T[]): T[] {
      quantos.textContent = String(itens.length);
      botao.hidden = itens.length === 0;
      mais.hidden = !aberta || itens.length <= limite;
      return aberta ? itens.slice(0, limite) : [];
    },
  };
}

/** Milissegundos em que a linha recém-marcada continua no lugar, para a pessoa ver o que fez. */
const DESPEDIDA = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 550;

/** Quem acabou de ser marcado e ainda não saiu do lugar. */
export function despedidas(acabou: () => void) {
  const saindo = new Set<string>();
  return {
    tem: (id: string) => saindo.has(id),
    comecar(id: string) {
      saindo.add(id);
      setTimeout(() => {
        saindo.delete(id);
        acabou();
      }, DESPEDIDA);
    },
    desistir: (id: string) => saindo.delete(id),
  };
}
