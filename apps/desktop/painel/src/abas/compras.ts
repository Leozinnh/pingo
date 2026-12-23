import { avisar } from "../avisos";
import { luz } from "../casca";
import { botaoDeIcone, el, icone } from "../dom";
import { criarCampo, ficha } from "../listas/campo";
import {
  aoMudar, apagar, carregado, colocar, emOrdem, novoId, ordemNoFim, salvar, todos, type Compra, type ListaDeCompras,
} from "../listas/dados";
import { escreverQuantidade, lerCompra } from "../listas/leitura";
import { Lista, type Editor } from "../listas/lista";
import { despedidas, vazio } from "../listas/partes";

export const titulo = "Compras";

// Ficam entre uma visita à aba e outra.
let aberta = "";
const rascunho: { texto: string; semQuantidade?: boolean } = { texto: "" };

export function montar(onde: HTMLElement): () => void {
  /** O nome sendo escrito: de uma lista nova (`null`) ou da que está aberta. */
  let nomeando: { lista: ListaDeCompras | null; entrada: HTMLInputElement } | null = null;
  const saindo = despedidas(desenhar);
  const nomes = el("div", { className: "visoes", role: "group", ariaLabel: "Listas de compras" });
  const cabeca = el("header", { className: "topo" });
  const corpo = el("div");

  const listas = () => emOrdem(todos("listas"));
  const atual = () => listas().find((l) => l.id === aberta) ?? listas()[0];
  const itensDe = (lista: string) => todos("compras").filter((c) => c.lista === lista);

  function lida() {
    if (!rascunho.texto) delete rascunho.semQuantidade;
    return rascunho.semQuantidade
      ? { texto: rascunho.texto.trim(), quantidade: null, unidade: null }
      : lerCompra(rascunho.texto);
  }
  const campo = criarCampo({
    rotulo: "Novo item",
    exemplo: "O que falta? Ex.: 2 leite",
    rascunho,
    fichas() {
      const { quantidade, unidade } = lida();
      if (quantidade === null) {
        return [el("span", { className: "ajuda", textContent: "Pode pôr a quantidade junto: 2 leite, 1,5 kg de carne" })];
      }
      return [
        ficha({
          texto: `Quantidade: ${escreverQuantidade(quantidade, unidade)}`,
          ativa: true,
          tom: "entendida",
          aoClicar: () => campo.focar(),
          recusar: {
            rotulo: "Deixar o número no nome",
            fazer() {
              rascunho.semQuantidade = true;
              campo.atualizar();
            },
          },
        }),
      ];
    },
    criar() {
      const lista = atual();
      if (!lista) {
        avisar("Crie uma lista primeiro");
        return false;
      }
      const compra: Compra = { id: novoId(), lista: lista.id, ...lida(), ordem: ordemNoFim(todos("compras")), comprado_em: null };
      delete rascunho.semQuantidade;
      faltam.destacar(compra.id);
      salvar("compras", compra);
      return true;
    },
  });

  function marcar(compra: Compra) {
    const comprou = compra.comprado_em === null;
    if (comprou) saindo.comecar(compra.id);
    else saindo.desistir(compra.id);
    salvar("compras", { ...compra, comprado_em: comprou ? Date.now() : null });
    if (comprou) luz(progresso(), true);
  }

  function editar(compra: Compra): Editor {
    const texto = el("input", { type: "text", value: compra.texto, ariaLabel: "Item", spellcheck: true });
    const quantia = el("input", {
      type: "text",
      className: "quantia",
      ariaLabel: "Quantidade",
      placeholder: "Quantidade",
      value: compra.quantidade === null ? "" : escreverQuantidade(compra.quantidade, compra.unidade).replace("×", ""),
    });
    /** "2", "1,5 kg", ou nada. */
    function ler() {
      const [, numero, unidade] = /^\s*(\d+(?:[.,]\d+)?)\s*(.*?)\s*$/.exec(quantia.value) ?? [];
      const quantidade = Number(numero?.replace(",", "."));
      return quantidade > 0 ? { quantidade, unidade: unidade || null } : { quantidade: null, unidade: null };
    }
    const somar = (quanto: number) => () => {
      const { quantidade, unidade } = ler();
      const nova = (quantidade ?? 1) + quanto;
      if (nova > 0) quantia.value = escreverQuantidade(nova, unidade).replace("×", "");
    };
    return {
      elemento: el(
        "div",
        { className: "editor" },
        texto,
        el("div", { className: "opcoes passos" }, botaoDeIcone("menos", "Um a menos", somar(-1)), quantia, botaoDeIcone("mais", "Um a mais", somar(1))),
      ),
      salvar() {
        const agora = todos("compras").find((c) => c.id === compra.id);
        const nova = agora && { ...agora, texto: texto.value.trim() || compra.texto, ...ler() };
        if (nova && JSON.stringify(nova) !== JSON.stringify(agora)) salvar("compras", nova);
      },
    };
  }

  const modelo = {
    nomeDeMarcar: "Comprei",
    feito: (c: Compra) => c.comprado_em !== null,
    corpo: (c: Compra) => [
      c.quantidade !== null && el("span", { className: "quantidade", textContent: escreverQuantidade(c.quantidade, c.unidade) }),
      el("span", { className: "texto", textContent: c.texto }),
    ],
    marcar,
    editar,
    apagar: (c: Compra) => apagar("compras", [c], "Item apagado"),
    aoSair: () => campo.focar(),
  };
  const faltam = new Lista<Compra>({
    ...modelo,
    rotulo: "Falta comprar",
    mover: (c, grupo, posicao) =>
      salvar("compras", ...colocar(c, grupo.itens.filter((i) => i.id !== c.id), posicao)),
  });
  const comprados = new Lista<Compra>({ ...modelo, rotulo: "Comprados" });
  const limpar = el(
    "button",
    {
      type: "button",
      className: "discreto",
      onclick() {
        const prontos = itensDe(atual()!.id).filter(modelo.feito);
        apagar("compras", prontos, prontos.length === 1 ? "1 comprado saiu da lista" : `${prontos.length} comprados saíram da lista`);
      },
    },
    "Limpar comprados",
  );
  const divisa = el("div", { className: "divisa" }, el("h2", { textContent: "Comprados" }), limpar);

  function progresso() {
    const itens = itensDe(atual()?.id ?? "");
    return itens.length === 0 ? 0 : itens.filter(modelo.feito).length / itens.length;
  }

  function abrirLista(id: string) {
    aberta = id;
    nomeando = null;
    desenhar();
    campo.focar();
  }

  function nomear(lista: ListaDeCompras | null) {
    const entrada = el("input", {
      type: "text",
      value: lista?.nome ?? "",
      placeholder: "Nome da lista, como Padaria",
      ariaLabel: "Nome da lista",
    });
    nomeando = { lista, entrada };
    desenhar();
    entrada.select();
  }
  function salvarNome() {
    const nome = nomeando!.entrada.value.trim();
    const { lista } = nomeando!;
    nomeando = null;
    if (!nome) return desenhar();
    const nova = lista ? { ...lista, nome } : { id: novoId(), nome, ordem: ordemNoFim(todos("listas")) };
    salvar("listas", nova);
    abrirLista(nova.id);
  }

  function desenhar() {
    const lista = atual();
    const itens = lista ? itensDe(lista.id) : [];
    const aComprar = emOrdem(itens.filter((c) => c.comprado_em === null || saindo.tem(c.id)));
    const prontos = itens.filter((c) => c.comprado_em !== null && !saindo.tem(c.id)).sort((a, b) => b.comprado_em! - a.comprado_em!);
    const feitos = itens.filter(modelo.feito).length;

    nomes.replaceChildren(
      ...listas().map((l) => {
        const resta = itensDe(l.id).filter((c) => c.comprado_em === null).length;
        const botao = el(
          "button",
          { type: "button", title: "Ctrl+T vai para a próxima", onclick: () => abrirLista(l.id) },
          l.nome,
          resta > 0 && el("span", { className: "quantos", textContent: String(resta) }),
        );
        botao.ariaPressed = String(l.id === lista?.id && !(nomeando && !nomeando.lista));
        return botao;
      }),
      el("button", { type: "button", className: "criar", onclick: () => nomear(null) }, icone("mais"), "Nova lista"),
    );

    if (nomeando) {
      const { lista: emUso, entrada } = nomeando;
      const digitando = document.activeElement === entrada;
      cabeca.replaceChildren(
        el(
          "form",
          {
            className: "nomear",
            onsubmit(e) {
              e.preventDefault();
              salvarNome();
            },
            onkeydown(e) {
              if (e.key !== "Escape") return;
              e.preventDefault();
              nomeando = null;
              desenhar();
              campo.focar();
            },
          },
          entrada,
          el("button", { type: "submit", textContent: emUso ? "Salvar" : "Criar lista" }),
          emUso &&
            el("button", {
              type: "button",
              className: "discreto",
              textContent: "Apagar lista",
              onclick() {
                nomeando = null;
                // Os itens continuam ligados a ela, e voltam junto se a pessoa desfizer.
                apagar("listas", [emUso], `Lista ${emUso.nome} apagada`);
              },
            }),
        ),
      );
      if (digitando) entrada.focus();
    } else {
      cabeca.replaceChildren(
        el("h1", { textContent: lista?.nome ?? "Compras" }),
        ...(lista ? [botaoDeIcone("lapis", "Mudar o nome ou apagar esta lista", () => nomear(lista))] : []),
        el("p", { className: "placar", role: "status", textContent: feitos > 0 ? `${feitos} de ${itens.length} no carrinho` : "" }),
      );
    }

    luz(progresso());
    faltam.desenhar([{ itens: aComprar }]);
    comprados.desenhar([{ itens: prontos }]);
    divisa.hidden = prontos.length === 0;
    corpo.replaceChildren(...(carregado() && aComprar.length === 0 ? [semNada(lista, prontos.length)] : []));
  }

  function semNada(lista: ListaDeCompras | undefined, quantos: number) {
    if (!lista) return vazio("sentado", "Nenhuma lista de compras", "Crie uma em “Nova lista”: mercado, farmácia, padaria...");
    if (quantos > 0) return vazio("festa", "Está tudo no carrinho", "Use “Limpar comprados” para deixar a lista pronta para a próxima vez.");
    const exemplo = "2 leite";
    return vazio("sentado", `Nada em ${lista.nome}`, "Escreva um item por vez e aperte Enter. Experimente:", {
      texto: exemplo,
      usar: () => campo.escrever(exemplo),
    });
  }

  onde.append(
    el("section", { className: "listas" }, cabeca, campo.elemento, nomes, corpo, faltam.elemento, divisa, comprados.elemento),
  );
  desenhar();
  campo.focar();

  const parar = aoMudar(desenhar);
  const ouvir = new AbortController();
  const { signal } = ouvir;
  addEventListener("blur", () => {
    faltam.salvar();
    comprados.salvar();
  }, { signal });
  addEventListener("keydown", (e) => {
    if (e.ctrlKey && e.key.toLowerCase() === "t") {
      e.preventDefault();
      const todas = listas();
      const proxima = todas[(todas.findIndex((l) => l.id === atual()?.id) + 1) % todas.length];
      if (proxima) abrirLista(proxima.id);
    } else if (e.key === "ArrowDown" && (e.target as Element).closest?.(".campo")) {
      e.preventDefault();
      faltam.entrar();
    }
  }, { signal });
  return () => {
    parar();
    faltam.fechar(true);
    comprados.fechar(true);
    ouvir.abort();
  };
}
