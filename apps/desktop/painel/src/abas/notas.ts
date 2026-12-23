import { luz } from "../casca";
import { botaoDeIcone, el, icone } from "../dom";
import { aoMudar, apagar, carregado, gravar, novoId, salvar, todos, type Nota } from "../listas/dados";
import { hoje, nomeDoDia, simplificar } from "../listas/leitura";
import { vazio } from "../listas/partes";

export const titulo = "Notas";

/** Milissegundos sem digitar até gravar. */
const PAUSA = 400;

// Ficam entre uma visita à aba e outra.
let aberta: string | null = null;
let busca = "";

export function montar(onde: HTMLElement): () => void {
  /** A nota no editor. Pode ainda não estar salva, se estiver em branco. */
  let nota: Nota | null = todos("notas").find((n) => n.id === aberta) ?? null;
  let relogio = 0;

  const procura = el("input", {
    type: "search",
    placeholder: "Buscar nas notas",
    ariaLabel: "Buscar nas notas",
    value: busca,
    oninput() {
      busca = procura.value;
      desenhar();
    },
  });
  const lista = el("ul", { className: "cartoes", ariaLabel: "Notas" });
  const texto = el("textarea", {
    ariaLabel: "Texto da nota",
    placeholder: "Escreva à vontade. A primeira linha vira o título, e tudo se salva sozinho.",
    spellcheck: true,
    oninput() {
      situacao.textContent = "Salvando...";
      clearTimeout(relogio);
      relogio = setTimeout(guardar, PAUSA);
    },
  });
  const situacao = el("span", { className: "situacao", role: "status" });
  const fixar = botaoDeIcone("fixar", "Fixar no topo", () => {
    if (!nota) return;
    guardar();
    nota = { ...nota, fixada: nota.fixada ? 0 : 1 };
    if (nota.texto) salvar("notas", nota);
    mostrarFixada();
  });
  const folha = el(
    "div",
    { className: "folha" },
    el(
      "div",
      { className: "ferramentas" },
      botaoDeIcone("voltar", "Voltar para as notas (Esc)", () => fechar(), "voltar"),
      situacao,
      fixar,
      botaoDeIcone("lixo", "Apagar esta nota", () => nota && jogarFora(nota)),
    ),
    texto,
  );
  const semFolha = el("p", { className: "sem-folha", textContent: "Escolha uma nota ao lado ou crie uma nova." });
  const secao = el(
    "section",
    { className: "listas notas" },
    el(
      "div",
      { className: "indice" },
      el(
        "div",
        { className: "entrada" },
        icone("buscar"),
        procura,
        el("button", { type: "button", title: "Ctrl+N", onclick: () => nova() }, "Nova nota"),
      ),
      lista,
    ),
    folha,
    semFolha,
  );

  function mostrarFixada() {
    fixar.ariaPressed = String(!!nota?.fixada);
    fixar.title = fixar.ariaLabel = nota?.fixada ? "Soltar do topo" : "Fixar no topo";
  }

  /** Grava o que está no editor. Em branco não grava: a versão anterior continua no disco. */
  function guardar() {
    clearTimeout(relogio);
    if (nota && texto.value.trim() && texto.value !== nota.texto) {
      nota = { ...nota, texto: texto.value, alterado_em: Date.now() };
      salvar("notas", nota);
    }
    const { nota: gravada } = { nota };
    void gravar().then((foi) => {
      if (nota === gravada) situacao.textContent = !foi ? "Não salva" : nota?.texto ? "Salva" : "";
    });
  }

  function abrir(escolhida: Nota) {
    largar();
    nota = escolhida;
    aberta = nota.id;
    texto.value = nota.texto;
    situacao.textContent = "";
    mostrarFixada();
    desenhar();
    texto.focus();
    texto.setSelectionRange(texto.value.length, texto.value.length);
  }
  const nova = (inicio = "") => {
    abrir({ id: novoId(), texto: "", fixada: 0, alterado_em: Date.now() });
    texto.value = inicio;
    guardar();
  };

  /** Deixa a nota do editor. Se a pessoa apagou todo o texto, a nota vai junto. */
  function largar() {
    if (!nota) return;
    guardar();
    const deixada = nota;
    nota = null;
    aberta = null;
    if (deixada.texto && !texto.value.trim()) apagar("notas", [deixada], "Nota em branco apagada");
  }
  function fechar() {
    const deixada = nota?.id;
    largar();
    desenhar();
    (lista.querySelector<HTMLElement>(`[data-id="${CSS.escape(deixada ?? "")}"]`) ?? procura).focus();
  }

  function jogarFora(alvo: Nota) {
    if (nota?.id === alvo.id) {
      guardar();
      alvo = nota;
      nota = null;
      aberta = null;
    }
    if (alvo.texto) apagar("notas", [alvo], "Nota apagada");
    desenhar();
    (lista.querySelector<HTMLElement>("button") ?? procura).focus();
  }

  function cartao(n: Nota, procurado: string) {
    const linhas = n.texto.trim().split("\n");
    const nome = linhas[0]!.slice(0, 200);
    let resto = linhas.slice(1).join(" ").replace(/\s+/g, " ").trim();
    const achado = procurado ? simplificar(resto).indexOf(procurado) : -1;
    // Mostra o pedaço em que a busca bateu, mesmo que esteja no meio de uma nota longa.
    if (achado > 40) resto = `…${resto.slice(achado - 20)}`;
    const quando = nomeDoDia(hoje(new Date(n.alterado_em)), hoje());
    const botao = el(
      "button",
      { type: "button", className: "cartao", onclick: () => abrir(todos("notas").find((x) => x.id === n.id) ?? n) },
      el("strong", {}, ...realcar(nome, procurado)),
      n.fixada === 1 && icone("fixar"),
      el("span", { className: "quando", textContent: quando }),
      el("span", { className: "previa" }, ...realcar(resto.slice(0, 160), procurado)),
    );
    botao.dataset.id = n.id;
    botao.ariaCurrent = String(n.id === nota?.id);
    return el("li", {}, botao);
  }

  function desenhar() {
    const procurado = simplificar(busca.trim());
    const notas = todos("notas")
      .filter((n) => !procurado || simplificar(n.texto).includes(procurado))
      .sort((a, b) => b.fixada - a.fixada || b.alterado_em - a.alterado_em);
    const foco = (document.activeElement as HTMLElement | null)?.dataset.id;
    lista.replaceChildren(...notas.map((n) => cartao(n, procurado)));
    if (foco) lista.querySelector<HTMLElement>(`[data-id="${CSS.escape(foco)}"]`)?.focus();
    if (carregado() && notas.length === 0) {
      const exemplo = "Ideias de presente";
      lista.replaceChildren(
        el(
          "li",
          {},
          procurado
            ? vazio("digitando", "Nenhuma nota com esse texto", "Confira a busca ou crie uma nota nova.")
            : vazio("digitando", "Um lugar para guardar ideias", "Recados, trechos de código, qualquer texto. Experimente:", {
                texto: exemplo,
                usar: () => nova(`${exemplo}\n`),
              }),
        ),
      );
    }
    secao.classList.toggle("com-nota", nota !== null);
    folha.hidden = nota === null;
    semFolha.hidden = nota !== null;
    luz(1);
  }

  onde.append(secao);
  if (nota) abrir(nota);
  else {
    desenhar();
    procura.focus();
  }

  const parar = aoMudar(desenhar);
  const ouvir = new AbortController();
  const { signal } = ouvir;
  addEventListener("blur", guardar, { signal });
  addEventListener("keydown", (e) => {
    const noEditor = folha.contains(e.target as Node);
    const cartoes = [...lista.querySelectorAll<HTMLElement>(".cartao")];
    const i = cartoes.indexOf(e.target as HTMLElement);
    if (e.key === "Escape" && noEditor) fechar();
    else if (e.key === "Escape" && busca) {
      procura.value = busca = "";
      desenhar();
    } else if (e.ctrlKey && e.key.toLowerCase() === "f") {
      procura.focus();
      procura.select();
    } else if (e.key === "ArrowDown" && (i >= 0 || e.target === procura)) (cartoes[i + 1] ?? cartoes.at(-1))?.focus();
    else if (e.key === "ArrowUp" && i >= 0) (cartoes[i - 1] ?? procura).focus();
    else if (e.key === "Delete" && i >= 0) {
      const alvo = todos("notas").find((n) => n.id === cartoes[i]!.dataset.id);
      if (alvo) jogarFora(alvo);
    } else return;
    e.preventDefault();
  }, { signal });
  // Ctrl+N é de todas as abas; aqui ele cria uma nota.
  addEventListener("criar", () => nova(), { signal });
  return () => {
    const id = nota?.id ?? null;
    largar();
    // Ao voltar para a aba, a mesma nota estará aberta.
    aberta = id;
    parar();
    ouvir.abort();
  };
}

/** O texto com cada trecho procurado dentro de um `mark`. */
function realcar(texto: string, procurado: string): (Node | string)[] {
  if (!procurado) return [texto];
  const simples = simplificar(texto);
  const partes: (Node | string)[] = [];
  let fim = 0;
  for (let i = simples.indexOf(procurado); i >= 0; i = simples.indexOf(procurado, fim)) {
    partes.push(texto.slice(fim, i), el("mark", { textContent: texto.slice(i, i + procurado.length) }));
    fim = i + procurado.length;
  }
  return [...partes, texto.slice(fim)];
}
