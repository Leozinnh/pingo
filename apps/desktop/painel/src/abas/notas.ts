import { luz } from "../casca";
import { botaoDeIcone, el, icone, type NomeDoIcone } from "../dom";
import {
  aoMudar, apagar, carregado, gravar, novoId, salvarNota, todos, type CorDaNota, type LugarDaNota, type Nota,
} from "../listas/dados";
import { hoje, nomeDoDia, simplificar } from "../listas/leitura";
import { vazio } from "../listas/partes";

export const titulo = "Notas";

/** Milissegundos sem digitar até gravar. */
const PAUSA = 400;

const LUGARES: Record<LugarDaNota, { nome: string; curto: string; desenho: NomeDoIcone; explica: string }> = {
  app: { nome: "Só no app", curto: "", desenho: "notas", explica: "A nota fica guardada aqui" },
  area: {
    nome: "Área de trabalho", curto: "Área de trabalho", desenho: "computador",
    explica: "Vira um post-it na área de trabalho, atrás das janelas",
  },
  tela: { nome: "Fixa na tela", curto: "Na tela", desenho: "fixar", explica: "Vira um post-it sempre por cima das janelas" },
};
const CORES: CorDaNota[] = ["amarelo", "rosa", "verde", "azul", "laranja", "roxo"];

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
    if (nota) trocar({ fixada: nota.fixada ? 0 : 1 });
  });
  const lugares = (Object.keys(LUGARES) as LugarDaNota[]).map((lugar) => {
    const { nome, desenho, explica } = LUGARES[lugar];
    const botao = el("button", { type: "button", title: explica, onclick: () => trocar({ lugar }) }, icone(desenho), nome);
    return { lugar, botao };
  });
  const cores = CORES.map((cor) => {
    const rotulo = `Papel ${cor}`;
    const botao = el("button", { type: "button", title: rotulo, ariaLabel: rotulo, onclick: () => trocar({ cor }) });
    botao.dataset.cor = cor;
    return { cor, botao };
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
    el(
      "div",
      { className: "postit" },
      el("div", { className: "lugares", role: "group", ariaLabel: "Onde a nota fica" }, ...lugares.map((l) => l.botao)),
      el("div", { className: "cores", role: "group", ariaLabel: "Cor do papel" }, ...cores.map((c) => c.botao)),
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

  function mostrarEscolhas() {
    if (!nota) return;
    fixar.ariaPressed = String(!!nota.fixada);
    fixar.title = fixar.ariaLabel = nota.fixada ? "Soltar do topo da lista" : "Fixar no topo da lista";
    for (const { lugar, botao } of lugares) botao.ariaPressed = String(lugar === nota.lugar);
    for (const { cor, botao } of cores) botao.ariaPressed = String(cor === nota.cor);
    folha.dataset.cor = nota.cor;
  }
  const guardada = (n: Nota) => todos("notas").some((x) => x.id === n.id);

  function trocar(mudanca: Partial<Pick<Nota, "fixada" | "lugar" | "cor">>) {
    if (!nota) return;
    guardar();
    const antes = nota;
    nota = { ...nota, ...mudanca };
    // Em branco, só vale a pena guardar se ela for para a tela: lá também dá para escrever.
    if (guardada(nota) || nota.lugar !== "app") salvarNota(antes, nota);
    mostrarEscolhas();
  }

  /**
   * Grava o que está no editor. Em branco não grava, e a versão anterior continua no disco; menos com
   * post-it, que mostra o que está aqui.
   */
  function guardar() {
    clearTimeout(relogio);
    if (nota && texto.value !== nota.texto && (texto.value.trim() || nota.lugar !== "app")) {
      const antes = nota;
      nota = { ...nota, texto: texto.value, alterado_em: Date.now() };
      salvarNota(antes, nota);
    }
    const { nota: gravada } = { nota };
    void gravar().then((foi) => {
      if (nota === gravada) situacao.textContent = !foi ? "Não salva" : nota?.texto ? "Salva" : "";
    });
  }

  /** A nota aberta mudou fora do editor: no post-it dela ou por voz. */
  function acompanhar() {
    if (!nota) return;
    const agora = todos("notas").find((n) => n.id === nota!.id);
    if (agora === nota || (!agora && !nota.texto && nota.lugar === "app")) return;
    if (texto.value !== nota.texto && (agora || texto.value.trim())) {
      // Há letras ainda não gravadas. Gravadas, o banco junta e avisa de novo.
      if (agora) guardar();
      return;
    }
    if (!agora) {
      nota = null;
      aberta = null;
      return;
    }
    if (agora.texto !== texto.value) trazer(agora.texto);
    nota = agora;
    mostrarEscolhas();
  }
  /** Troca o texto do editor sem tirar o cursor de onde a pessoa está escrevendo. */
  function trazer(novo: string) {
    const velho = texto.value;
    let igual = 0;
    while (igual < velho.length && velho[igual] === novo[igual]) igual++;
    const levar = (posicao: number) => (posicao <= igual ? posicao : Math.max(igual, posicao + novo.length - velho.length));
    const [de, ate, rolagem] = [levar(texto.selectionStart), levar(texto.selectionEnd), texto.scrollTop];
    texto.value = novo;
    texto.setSelectionRange(de, ate);
    texto.scrollTop = rolagem;
  }

  function abrir(escolhida: Nota) {
    largar();
    nota = escolhida;
    aberta = nota.id;
    texto.value = nota.texto;
    situacao.textContent = "";
    mostrarEscolhas();
    desenhar();
    texto.focus();
    texto.setSelectionRange(texto.value.length, texto.value.length);
  }
  const nova = (inicio = "") => {
    abrir({ id: novoId(), texto: "", fixada: 0, lugar: "app", cor: "amarelo", alterado_em: Date.now() });
    texto.value = inicio;
    guardar();
  };

  /** Deixa a nota do editor. Se a pessoa apagou todo o texto, a nota vai junto, a não ser que tenha post-it. */
  function largar() {
    if (!nota) return;
    guardar();
    const deixada = nota;
    nota = null;
    aberta = null;
    if (deixada.lugar === "app" && !texto.value.trim() && guardada(deixada)) apagar("notas", [deixada], "Nota em branco apagada");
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
    if (guardada(alvo)) apagar("notas", [alvo], "Nota apagada");
    desenhar();
    (lista.querySelector<HTMLElement>("button") ?? procura).focus();
  }

  function cartao(n: Nota, procurado: string) {
    const linhas = n.texto.trim().split("\n");
    const nome = linhas[0]!.slice(0, 200) || "Nota em branco";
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
      n.lugar !== "app" &&
        el("span", { className: "onde", title: LUGARES[n.lugar].explica }, icone(LUGARES[n.lugar].desenho), LUGARES[n.lugar].curto),
    );
    botao.dataset.id = n.id;
    botao.dataset.cor = n.cor;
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

  const parar = aoMudar(() => {
    acompanhar();
    desenhar();
  });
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
