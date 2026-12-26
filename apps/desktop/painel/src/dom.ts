type Filho = Node | string | null | undefined | false;
/** O texto da pessoa entra sempre como texto: por aqui não dá para passar HTML. */
type Propriedades<T> = Omit<Partial<T>, "innerHTML" | "outerHTML">;

/** Cria um elemento com estas propriedades e estes filhos. */
export function el<K extends keyof HTMLElementTagNameMap>(
  nome: K,
  propriedades?: Propriedades<HTMLElementTagNameMap[K]>,
  ...filhos: Filho[]
): HTMLElementTagNameMap[K] {
  const elemento = Object.assign(document.createElement(nome), propriedades);
  elemento.append(...filhos.filter((f) => f !== null && f !== undefined && f !== false));
  return elemento;
}

/** Desenhos da fonte de ícones do Windows, a mesma do menu do Pingo. */
export const ICONES = {
  mais: "\u{E710}",
  feito: "\u{E73E}",
  fechar: "\u{E711}",
  lixo: "\u{E74D}",
  data: "\u{E787}",
  lapis: "\u{E70F}",
  menos: "\u{E738}",
  abrir: "\u{E8A7}",
  fixar: "\u{E718}",
  solto: "\u{E77A}",
  buscar: "\u{E721}",
  voltar: "\u{E72B}",
  seta: "\u{E76C}",
  coracao: "\u{EB51}",
  coracaoCheio: "\u{EB52}",
  pega: "\u{E76F}",
  teclado: "\u{E765}",
  desfazer: "\u{E7A7}",
  preco: "\u{E8EC}",
  tarefas: "\u{E9D5}",
  compras: "\u{E7BF}",
  notas: "\u{E70B}",
  relogio: "\u{E916}",
  sino: "\u{EA8F}",
  repetir: "\u{E8EE}",
  conversa: "\u{E8BD}",
  computador: "\u{E977}",
  codigo: "\u{E943}",
  copiar: "\u{E8C8}",
} as const;

export type NomeDoIcone = keyof typeof ICONES;

export const icone = (nome: NomeDoIcone) =>
  el("span", { className: "icone", ariaHidden: "true", textContent: ICONES[nome] });

/** Botão só com desenho: o rótulo aparece ao passar o mouse e é lido em voz alta. */
export const botaoDeIcone = (nome: NomeDoIcone, rotulo: string, onclick: () => void, className = "") =>
  el("button", { type: "button", className: `so-icone ${className}`, title: rotulo, ariaLabel: rotulo, onclick }, icone(nome));
