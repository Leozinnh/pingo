import { botaoDeIcone, el, icone, type NomeDoIcone } from "../dom";

interface Opcoes {
  rotulo: string;
  exemplo: string;
  /** Vive fora da tela, para o que foi digitado sobreviver à troca de aba. */
  rascunho: { texto: string };
  /** As fichas do que foi entendido no texto. */
  fichas(): HTMLElement[];
  /** Cria o item. Se responder falso, o texto continua no campo. */
  criar(): boolean;
}

/** O campo de criar: Enter cria e deixa pronto para o próximo. */
export function criarCampo({ rotulo, exemplo, rascunho, fichas, criar }: Opcoes) {
  const entrada = el("input", {
    type: "text",
    placeholder: exemplo,
    ariaLabel: rotulo,
    autocomplete: "off",
    spellcheck: true,
    value: rascunho.texto,
  });
  const entendido = el("div", { className: "fichas" });
  const atualizar = () => entendido.replaceChildren(...fichas());

  // Logo depois de criar, o Ctrl+Z desfaz a última ação, e não o texto. Veja `escrevendo` em `main.ts`.
  const intocado = () => (entrada.dataset.intocado = "");
  if (!entrada.value) intocado();
  entrada.oninput = () => {
    delete entrada.dataset.intocado;
    rascunho.texto = entrada.value;
    atualizar();
  };
  entrada.onkeydown = (e) => {
    if (e.key !== "Escape" || !entrada.value) return;
    e.preventDefault();
    // Apagar assim, e não pelo `value`, deixa o Ctrl+Z trazer o texto de volta.
    entrada.select();
    document.execCommand("delete");
  };
  const elemento = el(
    "form",
    {
      className: "campo",
      onsubmit: (e) => {
        e.preventDefault();
        if (rascunho.texto.trim() && criar()) {
          entrada.value = rascunho.texto = "";
          intocado();
          atualizar();
        }
        entrada.focus();
      },
    },
    el("div", { className: "entrada" }, icone("mais"), entrada, el("button", { type: "submit", textContent: "Criar" })),
    entendido,
  );
  atualizar();
  return {
    elemento,
    focar: () => entrada.focus(),
    /** Mostra o novo estado sem tirar o foco de onde ele está. */
    renovar: atualizar,
    /** Depois de mexer em uma ficha: mostra o novo estado e volta para o texto. */
    atualizar: () => {
      atualizar();
      entrada.focus();
    },
    escrever: (texto: string) => {
      entrada.value = rascunho.texto = texto;
      delete entrada.dataset.intocado;
      atualizar();
      entrada.focus();
    },
  };
}

interface Ficha {
  icone?: NomeDoIcone;
  texto: string;
  titulo?: string;
  ativa?: boolean;
  tom?: string;
  aoClicar(): void;
  /** Com isto, a ficha ganha um X que recusa o que foi entendido. */
  recusar?: { rotulo: string; fazer(): void } | false;
}

export function ficha({ icone: desenho, texto, titulo, ativa, tom, aoClicar, recusar }: Ficha): HTMLElement {
  const botao = el(
    "button",
    { type: "button", title: titulo ?? "", ariaPressed: String(!!ativa), onclick: aoClicar },
    desenho && icone(desenho),
    el("span", { textContent: texto }),
  );
  return el(
    "span",
    { className: `ficha ${ativa ? "ativa" : ""} ${tom ?? ""}` },
    botao,
    recusar && botaoDeIcone("fechar", recusar.rotulo, recusar.fazer),
  );
}

/** Abre o calendário do Windows ao lado de quem o contém. Devolve o elemento e como abri-lo. */
export function calendario(escolheu: (dia: string | null) => void) {
  const entrada = el("input", { type: "date", className: "calendario", tabIndex: -1, ariaHidden: "true", max: "9999-12-31" });
  entrada.onchange = () => escolheu(entrada.value || null);
  return {
    elemento: entrada,
    abrir(dia: string | null) {
      entrada.value = dia ?? "";
      entrada.showPicker();
    },
  };
}

/**
 * Abre o relógio do Windows embaixo de um botão. Diferente do calendário, ele avisa a cada número
 * escolhido e continua aberto: por isso o elemento não pode sair do lugar enquanto isso.
 * Quando ele se fecha, a próxima tecla é de quem `voltar` puser em uso.
 */
export function relogio(escolheu: (hora: string | null) => void, voltar: () => void) {
  const entrada = el("input", { type: "time", className: "calendario relogio", tabIndex: -1, ariaHidden: "true" });
  entrada.onchange = () => escolheu(entrada.value || null);
  entrada.onkeydown = (e) => {
    if (e.key === "Escape") e.preventDefault();
    voltar();
  };
  return {
    elemento: entrada,
    abrir(hora: string | null, botao: Element) {
      const lugar = entrada.offsetParent!.getBoundingClientRect();
      const { left, top } = botao.getBoundingClientRect();
      entrada.style.left = `${left - lugar.left}px`;
      entrada.style.top = `${top - lugar.top}px`;
      entrada.value = hora ?? "";
      entrada.focus();
      entrada.showPicker();
    },
  };
}
