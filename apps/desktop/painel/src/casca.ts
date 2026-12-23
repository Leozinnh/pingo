/** O que as abas podem mudar em volta delas: a linha de luz e a dica do rodapé. */

const linha = document.querySelector<HTMLElement>("#luz")!;
const rodape = document.querySelector<HTMLElement>("#dica")!;
let padrao: Node[] = [];

/**
 * Acende esta parte da linha de luz, de 0 a 1: é o quanto do dia, ou da lista, já foi feito.
 * Com `correr`, a luz passa uma vez por ela.
 */
export function luz(fracao: number, correr = false) {
  linha.style.setProperty("--aceso", String(fracao));
  if (!correr) return;
  linha.classList.remove("correndo");
  // Ler uma medida faz o navegador notar a retirada e recomeçar a animação.
  void linha.offsetWidth;
  linha.classList.add("correndo");
}

/** Troca a dica do rodapé enquanto algo estiver em uso; `null` volta à de sempre. */
export function dica(texto: string | null) {
  if (texto === null) rodape.replaceChildren(...padrao);
  else rodape.textContent = texto;
}

export function dicaPadrao(...nos: Node[]) {
  padrao = nos;
  dica(null);
}
