/**
 * Uma lista de linhas que se marcam, editam, apagam e reordenam, com o mouse ou só com o teclado.
 * Tarefas, agenda, compras e desejos usam a mesma; cada aba diz o que há dentro da linha.
 */
import { dica } from "../casca";
import { botaoDeIcone, el, icone } from "../dom";

export interface Grupo<T> {
  titulo?: string;
  /** Usado pela aba para saber em qual grupo a linha foi solta. */
  chave?: string;
  itens: T[];
}

export interface Editor {
  elemento: HTMLElement;
  salvar(): void;
}

interface Modelo<T> {
  rotulo: string;
  /** Nome da ação de marcar, para quem não vê o desenho. */
  nomeDeMarcar?: string;
  feito?(item: T): boolean;
  /** Sem isto, as linhas não têm onde marcar. */
  marcar?(item: T): void;
  corpo(item: T): (Node | null | false)[];
  classe?(item: T): string;
  apagar(item: T): void;
  editar(item: T): Editor;
  /** Sem isto, a lista não se reordena. `posicao` já desconta a própria linha. */
  mover?(item: T, grupo: Grupo<T>, posicao: number): void;
  /** Subir além da primeira linha, ou ficar sem nenhuma. */
  aoSair(): void;
}

/** Pixels que o mouse anda, com o botão apertado, até ser arraste e não clique. */
const LIMIAR = 5;

export class Lista<T extends { id: string }> {
  readonly elemento = el("ul", { className: "linhas" });
  private grupos: Grupo<T>[] = [];
  private itens: T[] = [];
  /** A linha que recebe o Tab. */
  private atual = "";
  private editando: { id: string; editor: Editor } | null = null;
  private nova = "";

  constructor(private modelo: Modelo<T>) {
    this.elemento.ariaLabel = modelo.rotulo;
    this.elemento.onkeydown = (e) => this.tecla(e);
    this.elemento.onpointerdown = (e) => this.apertou(e);
    // Quem usa leitor de tela aciona os botões sem o mouse, e só chega o `click`.
    this.elemento.onclick = (e) => {
      if (e.detail === 0) this.acionar(e.target as Element);
    };
    this.elemento.addEventListener("focusin", (e) => {
      const id = (e.target as Element).closest<HTMLElement>("[data-id]")?.dataset.id;
      if (id) this.atual = id;
      dica(
        this.editando
          ? "Enter salva  ·  Esc cancela"
          : `${this.modelo.marcar ? "Espaço marca  ·  " : ""}Enter edita  ·  Del apaga${this.modelo.mover ? "  ·  Alt+↑↓ move" : ""}`,
      );
    });
    this.elemento.addEventListener("focusout", () => {
      dica(null);
      // Espera saber para onde o foco foi. Se foi a janela que saiu da frente, continua editando.
      setTimeout(() => {
        const editor = this.editando?.editor.elemento;
        if (editor && document.hasFocus() && !editor.contains(document.activeElement)) this.fechar(true);
      });
    });
  }

  /** Mostra estes grupos, conservando o foco e a edição em andamento. */
  desenhar(grupos: Grupo<T>[]) {
    const foco = document.activeElement;
    const tinhaFoco = this.elemento.contains(foco);
    const indice = this.itens.findIndex((item) => item.id === this.atual);
    this.grupos = grupos;
    this.itens = grupos.flatMap((grupo) => grupo.itens);
    if (!this.itens.some((item) => item.id === this.atual)) {
      this.atual = (this.itens[Math.max(0, indice)] ?? this.itens.at(-1))?.id ?? "";
    }
    const linhas = grupos.flatMap(({ titulo, chave, itens }) => [
      ...(titulo && itens.length > 0
        ? [el("li", { className: `grupo ${chave ?? ""}` }, el("h2", { textContent: titulo }))]
        : []),
      ...itens.map((item) => this.linha(item)),
    ]);
    this.elemento.replaceChildren(...linhas);

    if (this.nova) {
      const nova = this.procurar(this.nova);
      nova?.classList.add("nova");
      nova?.scrollIntoView({ block: "nearest" });
      this.nova = "";
    }
    if (!tinhaFoco) return;
    if (this.editando?.editor.elemento.contains(foco)) (foco as HTMLElement).focus({ preventScroll: true });
    else this.focar(false);
  }

  /** Na próxima vez que desenhar, mostra e destaca esta linha. */
  destacar(id: string) {
    this.nova = id;
  }

  /** Chega à lista vindo de cima dela. */
  entrar() {
    this.atual = this.itens[0]?.id ?? "";
    for (const linha of this.elemento.querySelectorAll<HTMLElement>("[data-id]")) {
      linha.tabIndex = linha.dataset.id === this.atual ? 0 : -1;
    }
    this.focar();
  }

  focar(rolar = true) {
    const linha = this.procurar(this.atual);
    if (linha) linha.focus({ preventScroll: !rolar });
    else this.modelo.aoSair();
  }

  /** Salva a edição em andamento, sem fechá-la. */
  salvar() {
    this.editando?.editor.salvar();
  }

  private procurar(id: string) {
    return this.elemento.querySelector<HTMLElement>(`[data-id="${CSS.escape(id)}"]`);
  }

  private linha(item: T): HTMLElement {
    const { modelo } = this;
    if (this.editando?.id === item.id) {
      return el("li", { className: "linha editando" }, this.editando.editor.elemento);
    }
    const feito = modelo.feito?.(item) ?? false;
    const marca = el(
      "button",
      { type: "button", className: "marca", role: "checkbox", tabIndex: -1, ariaChecked: String(feito) },
      icone("feito"),
    );
    marca.ariaLabel = marca.title = feito ? "Desmarcar" : (modelo.nomeDeMarcar ?? "");
    const lixo = botaoDeIcone("lixo", "Apagar", () => {}, "apagar");
    lixo.tabIndex = -1;
    const linha = el(
      "li",
      { className: `linha ${feito ? "feita" : ""} ${modelo.classe?.(item) ?? ""}`, tabIndex: item.id === this.atual ? 0 : -1 },
      modelo.marcar && marca,
      el("div", { className: "corpo" }, ...modelo.corpo(item)),
      lixo,
      modelo.mover && el("span", { className: "pega", title: "Arraste para mudar a ordem" }, icone("pega")),
    );
    linha.dataset.id = item.id;
    return linha;
  }

  private editar(id: string) {
    this.fechar(true);
    const item = this.itens.find((i) => i.id === id);
    if (!item) return;
    this.atual = id;
    this.editando = { id, editor: this.modelo.editar(item) };
    this.desenhar(this.grupos);
    const { elemento } = this.editando.editor;
    elemento.querySelector<HTMLElement>("input")?.focus();
    // Só depois de desenhadas as linhas têm a altura certa.
    requestAnimationFrame(() => elemento.parentElement?.scrollIntoView({ block: "nearest" }));
  }

  /** Fecha a edição, se houver uma. */
  fechar(salvar: boolean) {
    const { editando } = this;
    if (!editando) return;
    // O foco vai para a linha antes de o editor sair da tela.
    const tinhaFoco = editando.editor.elemento.contains(document.activeElement);
    this.editando = null;
    if (salvar) editando.editor.salvar();
    this.desenhar(this.grupos);
    if (tinhaFoco) this.focar(false);
  }

  private tecla(e: KeyboardEvent) {
    if (this.editando) {
      const { target } = e;
      if (e.key === "Escape" || (e.key === "Enter" && target instanceof HTMLInputElement)) {
        e.preventDefault();
        this.fechar(e.key === "Enter");
      }
      return;
    }
    const indice = this.itens.findIndex((item) => item.id === this.atual);
    const item = this.itens[indice];
    if (!item || e.ctrlKey || e.metaKey) return;
    // Em um link da linha, estas teclas são dele.
    if ((e.key === "Enter" || e.key === " ") && (e.target as Element).closest(".corpo button")) return;
    const ir = (para: number) => {
      const destino = this.itens[para];
      if (!destino) return para < 0 && this.modelo.aoSair();
      const [antes, depois] = [this.procurar(item.id), this.procurar(destino.id)];
      if (antes) antes.tabIndex = -1;
      if (depois) depois.tabIndex = 0;
      depois?.focus();
    };
    if (e.altKey) {
      if (e.key === "ArrowUp") this.empurrar(item, -1);
      else if (e.key === "ArrowDown") this.empurrar(item, 1);
      else return;
    } else if (e.key === "ArrowUp") ir(indice - 1);
    else if (e.key === "ArrowDown") ir(Math.min(indice + 1, this.itens.length - 1));
    else if (e.key === "Home") ir(0);
    else if (e.key === "End") ir(this.itens.length - 1);
    else if (e.key === " ") this.modelo.marcar?.(item);
    else if (e.key === "Enter" || e.key === "F2") this.editar(item.id);
    else if (e.key === "Delete") this.modelo.apagar(item);
    else return;
    e.preventDefault();
  }

  /** Uma posição para cima ou para baixo, passando para o grupo vizinho no fim do seu. */
  private empurrar(item: T, passo: 1 | -1) {
    const g = this.grupos.findIndex((grupo) => grupo.itens.includes(item));
    const grupo = this.grupos[g]!;
    const posicao = grupo.itens.indexOf(item) + passo;
    const vizinho = this.grupos[g + passo];
    if (posicao >= 0 && posicao < grupo.itens.length) this.modelo.mover?.(item, grupo, posicao);
    else if (vizinho) this.modelo.mover?.(item, vizinho, passo > 0 ? 0 : vizinho.itens.length);
    this.procurar(item.id)?.scrollIntoView({ block: "nearest" });
  }

  /** O que fazer com um clique nesta parte da linha. */
  private acionar(alvo: Element) {
    const id = alvo.closest<HTMLElement>("[data-id]")?.dataset.id;
    const item = this.itens.find((i) => i.id === id);
    if (!item) return;
    this.atual = item.id;
    if (alvo.closest(".marca")) this.modelo.marcar?.(item);
    else if (alvo.closest(".apagar")) this.modelo.apagar(item);
    else if (!alvo.closest("button, .pega")) this.editar(item.id);
  }

  /**
   * Clique ou arraste. O clique é decidido aqui, e não no evento `click`, porque sair de uma
   * edição redesenha a lista no meio dele e o `click` se perderia.
   */
  private apertou(inicio: PointerEvent) {
    const alvo = inicio.target as Element;
    const linha = alvo.closest<HTMLElement>("[data-id]");
    if (!linha || inicio.button !== 0) return;
    const item = this.itens.find((i) => i.id === linha.dataset.id);
    // No toque, arrastar a linha rola a página; quem reordena é só a pega.
    const move = item && this.modelo.mover && !alvo.closest("button") && (inicio.pointerType === "mouse" || alvo.closest(".pega"));
    let arraste: Arraste<T> | null = null;
    const ouvir = new AbortController();
    const mexeu = (e: PointerEvent) => {
      const longe = Math.hypot(e.clientX - inicio.clientX, e.clientY - inicio.clientY) >= LIMIAR;
      if (!arraste && longe && move) {
        arraste = new Arraste(this.elemento, this.procurar(item.id) ?? linha, this.grupos, item, inicio.clientY);
      }
      arraste?.mexeu(e.clientY);
    };
    const acabou = (soltou: boolean) => {
      ouvir.abort();
      const destino = arraste?.acabou();
      if (!soltou) return;
      if (destino) this.modelo.mover?.(item!, destino.grupo, destino.posicao);
      else this.acionar(alvo);
    };
    const { signal } = ouvir;
    addEventListener("pointermove", mexeu, { signal });
    addEventListener("pointerup", () => acabou(true), { signal });
    addEventListener("pointercancel", () => acabou(false), { signal });
    addEventListener("keydown", (e) => {
      if (e.key !== "Escape" || !arraste) return;
      e.preventDefault();
      acabou(false);
    }, { signal, capture: true });
  }
}

interface Destino<T> {
  y: number;
  grupo: Grupo<T>;
  posicao: number;
}

/** Uma linha sendo levada pelo mouse, e a marca de onde ela vai cair. */
class Arraste<T extends { id: string }> {
  private destinos: Destino<T>[] = [];
  private marca = el("li", { className: "destino", ariaHidden: "true" });
  private rolagem: HTMLElement;
  private rolagemInicial: number;
  private quadro = 0;
  private y: number;

  constructor(private lista: HTMLElement, private linha: HTMLElement, grupos: Grupo<T>[], item: T, private inicio: number) {
    this.y = inicio;
    const alturas = new Map([...lista.querySelectorAll<HTMLElement>("[data-id]")].map((l) => [l.dataset.id!, l]));
    for (const grupo of grupos) {
      const outros = grupo.itens.filter((i) => i !== item);
      outros.forEach((outro, posicao) => this.destinos.push({ y: alturas.get(outro.id)!.offsetTop, grupo, posicao }));
      const ultimo = alturas.get(outros.at(-1)?.id ?? item.id)!;
      // O grupo que ficaria vazio também aceita a linha de volta, no lugar em que ela estava.
      const fim = outros.length > 0 ? ultimo.offsetTop + ultimo.offsetHeight : ultimo.offsetTop;
      if (grupo.itens.length > 0) this.destinos.push({ y: fim, grupo, posicao: outros.length });
    }
    this.rolagem = lista.closest<HTMLElement>("#conteudo")!;
    this.rolagemInicial = this.rolagem.scrollTop;
    linha.classList.add("arrastando");
    document.body.classList.add("arrastando");
    lista.append(this.marca);
    this.rolar();
  }

  private destino(): Destino<T> {
    const y = this.y - this.lista.getBoundingClientRect().top;
    return this.destinos.reduce((melhor, d) => (Math.abs(d.y - y) < Math.abs(melhor.y - y) ? d : melhor));
  }

  mexeu(y: number) {
    this.y = y;
    this.linha.style.translate = `0 ${y - this.inicio + this.rolagem.scrollTop - this.rolagemInicial}px`;
    this.marca.style.top = `${this.destino().y}px`;
  }

  /** Perto das bordas, a lista anda sozinha. */
  private rolar = () => {
    const { top, bottom } = this.rolagem.getBoundingClientRect();
    const passo = this.y < top + 40 ? -8 : this.y > bottom - 40 ? 8 : 0;
    if (passo) {
      this.rolagem.scrollBy(0, passo);
      this.mexeu(this.y);
    }
    this.quadro = requestAnimationFrame(this.rolar);
  };

  acabou(): Destino<T> {
    cancelAnimationFrame(this.quadro);
    this.marca.remove();
    this.linha.classList.remove("arrastando");
    this.linha.style.translate = "";
    document.body.classList.remove("arrastando");
    return this.destino();
  }
}
