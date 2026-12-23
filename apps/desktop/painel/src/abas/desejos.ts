import { invoke } from "@tauri-apps/api/core";
import { avisar, podeDesfazer } from "../avisos";
import { luz } from "../casca";
import { el, icone } from "../dom";
import { criarCampo, ficha } from "../listas/campo";
import { aoMudar, apagar, carregado, gravar, novoId, ordemNoFim, salvar, todos, type Desejo } from "../listas/dados";
import { escreverPreco, lerDesejo, lerLink, lerPreco, nomeDoSite } from "../listas/leitura";
import { Lista, type Editor } from "../listas/lista";
import { despedidas, gaveta, vazio } from "../listas/partes";

export const titulo = "Desejos";

const VONTADES = ["Um dia", "Quero", "Quero muito"] as const;

/** Um, dois ou três corações cheios. */
const coracoes = (prioridade: number) =>
  el(
    "span",
    { className: "coracoes", title: VONTADES[prioridade] ?? "" },
    ...VONTADES.map((_, i) => icone(i <= prioridade ? "coracaoCheio" : "coracao")),
    el("span", { className: "so-leitor", textContent: VONTADES[prioridade] ?? "" }),
  );

const rascunho: { texto: string; prioridade?: number; semPreco?: boolean } = { texto: "" };

export function montar(onde: HTMLElement): () => void {
  const saindo = despedidas(desenhar);
  const conta = el("h1");
  const total = el("p", { className: "placar" });
  const corpo = el("div");

  function lido() {
    if (!rascunho.texto) delete rascunho.semPreco;
    const desejo = lerDesejo(rascunho.texto);
    return rascunho.semPreco ? { ...desejo, texto: rascunho.texto.trim(), centavos: null } : desejo;
  }
  const campo = criarCampo({
    rotulo: "Novo desejo",
    exemplo: "Novo desejo, como teclado R$ 350",
    rascunho,
    fichas() {
      const { centavos, link } = lido();
      const prioridade = rascunho.prioridade ?? 1;
      return [
        ficha({
          icone: "coracaoCheio",
          texto: VONTADES[prioridade]!,
          titulo: "O quanto você quer. Clique para mudar",
          ativa: true,
          aoClicar() {
            rascunho.prioridade = (prioridade + 1) % VONTADES.length;
            campo.atualizar();
          },
        }),
        centavos !== null &&
          ficha({
            icone: "preco",
            texto: escreverPreco(centavos),
            ativa: true,
            tom: "entendida",
            aoClicar: () => campo.focar(),
            recusar: {
              rotulo: "Deixar o valor no nome",
              fazer() {
                rascunho.semPreco = true;
                campo.atualizar();
              },
            },
          }),
        link !== null && ficha({ icone: "abrir", texto: nomeDoSite(link), ativa: true, tom: "entendida", aoClicar: () => campo.focar() }),
        centavos === null && link === null && el("span", { className: "ajuda", textContent: "Preço e link são opcionais" }),
      ].filter((f) => f !== false);
    },
    criar() {
      const desejo: Desejo = {
        id: novoId(),
        ...lido(),
        prioridade: rascunho.prioridade ?? 1,
        ordem: ordemNoFim(todos("desejos")),
        realizado_em: null,
      };
      delete rascunho.semPreco;
      delete rascunho.prioridade;
      abertos.destacar(desejo.id);
      salvar("desejos", desejo);
      return true;
    },
  });

  function marcar(desejo: Desejo) {
    const realizou = desejo.realizado_em === null;
    if (realizou) saindo.comecar(desejo.id);
    else saindo.desistir(desejo.id);
    salvar("desejos", { ...desejo, realizado_em: realizou ? Date.now() : null });
    if (!realizou) return;
    luz(1, true);
    podeDesfazer("Desejo realizado", () => {
      saindo.desistir(desejo.id);
      const atual = todos("desejos").find((d) => d.id === desejo.id);
      if (atual) salvar("desejos", { ...atual, realizado_em: null });
    });
  }

  async function abrirLink(desejo: Desejo) {
    // O programa lê o link do disco, então ele precisa ter chegado lá.
    if (!(await gravar())) return;
    try {
      await invoke("abrir_link", { id: desejo.id });
    } catch (erro) {
      avisar(`Não abri o link: ${erro}`);
    }
  }

  function editar(desejo: Desejo): Editor {
    let { prioridade } = desejo;
    const texto = el("input", { type: "text", value: desejo.texto, ariaLabel: "Desejo", spellcheck: true });
    const preco = el("input", {
      type: "text",
      inputMode: "decimal",
      placeholder: "R$ 0,00",
      value: desejo.centavos === null ? "" : escreverPreco(desejo.centavos),
    });
    const link = el("input", { type: "text", inputMode: "url", placeholder: "loja.com/produto", value: desejo.link ?? "" });
    const problema = el("p", { className: "problema", role: "alert" });
    const vontades = el("div", { className: "fichas", role: "group", ariaLabel: "O quanto você quer" });
    const conferir = () => {
      const ruins = [
        preco.value.trim() && lerPreco(preco.value) === null && "O preço precisa ser um número, como 350 ou 1.299,90.",
        link.value.trim() && lerLink(link.value) === null && "O link precisa ser de um site, como loja.com/produto.",
      ].filter((p) => !!p);
      problema.textContent = ruins.join(" ");
    };
    preco.oninput = link.oninput = conferir;
    function mostrar() {
      vontades.replaceChildren(
        ...VONTADES.map((nome, valor) =>
          ficha({
            texto: nome,
            ativa: prioridade === valor,
            aoClicar() {
              prioridade = valor;
              mostrar();
              texto.focus();
            },
          }),
        ),
      );
    }
    mostrar();
    return {
      elemento: el(
        "div",
        { className: "editor" },
        texto,
        el(
          "div",
          { className: "opcoes" },
          el("div", { className: "dupla" }, el("label", {}, "Preço", preco), el("label", {}, "Link", link)),
          vontades,
          problema,
        ),
      ),
      salvar() {
        const atual = todos("desejos").find((d) => d.id === desejo.id);
        if (!atual) return;
        // Um valor que não deu para entender não apaga o que já estava salvo.
        const novo = {
          ...atual,
          texto: texto.value.trim() || desejo.texto,
          centavos: preco.value.trim() ? (lerPreco(preco.value) ?? atual.centavos) : null,
          link: link.value.trim() ? (lerLink(link.value) ?? atual.link) : null,
          prioridade,
        };
        if (JSON.stringify(novo) !== JSON.stringify(atual)) salvar("desejos", novo);
      },
    };
  }

  const modelo = {
    nomeDeMarcar: "Realizei",
    feito: (d: Desejo) => d.realizado_em !== null,
    corpo: (d: Desejo) => [
      el("span", { className: "texto", textContent: d.texto }),
      d.centavos !== null && el("span", { className: "preco", textContent: escreverPreco(d.centavos) }),
      coracoes(d.prioridade),
      d.link !== null &&
        el(
          "div",
          { className: "embaixo" },
          el(
            "button",
            { type: "button", className: "link", title: `Abrir ${d.link}`, onclick: () => abrirLink(d) },
            icone("abrir"),
            nomeDoSite(d.link),
          ),
        ),
    ],
    marcar,
    editar,
    apagar: (d: Desejo) => apagar("desejos", [d], "Desejo apagado"),
    aoSair: () => campo.focar(),
  };
  const abertos = new Lista<Desejo>({ ...modelo, rotulo: "Desejos" });
  const realizados = new Lista<Desejo>({ ...modelo, rotulo: "Desejos realizados" });
  const feitos = gaveta("Realizados", desenhar);

  function desenhar() {
    const desejos = todos("desejos");
    const emAberto = desejos
      .filter((d) => d.realizado_em === null || saindo.tem(d.id))
      .sort((a, b) => b.prioridade - a.prioridade || a.ordem - b.ordem);
    const prontos = desejos
      .filter((d) => d.realizado_em !== null && !saindo.tem(d.id))
      .sort((a, b) => b.realizado_em! - a.realizado_em!);
    const soma = emAberto.reduce((s, d) => s + (d.centavos ?? 0), 0);

    conta.textContent = emAberto.length === 0 ? "Desejos" : emAberto.length === 1 ? "1 desejo" : `${emAberto.length} desejos`;
    total.textContent = soma > 0 ? `${escreverPreco(soma)} no total` : "";
    luz(1);
    abertos.desenhar([{ itens: emAberto }]);
    realizados.desenhar([{ itens: feitos.atender(prontos) }]);
    const exemplo = "teclado novo R$ 350";
    corpo.replaceChildren(
      ...(carregado() && emAberto.length === 0
        ? [
            vazio("sentado", "O que você está querendo?", "Anote aqui para não esquecer nem comprar por impulso. Pode colar o link da loja junto. Experimente:", {
              texto: exemplo,
              usar: () => campo.escrever(exemplo),
            }),
          ]
        : []),
    );
  }

  onde.append(
    el(
      "section",
      { className: "listas desejos" },
      el("header", { className: "topo" }, conta, total),
      campo.elemento,
      corpo,
      abertos.elemento,
      feitos.botao,
      realizados.elemento,
      feitos.mais,
    ),
  );
  desenhar();
  campo.focar();

  const parar = aoMudar(desenhar);
  const ouvir = new AbortController();
  const { signal } = ouvir;
  addEventListener("blur", () => {
    abertos.salvar();
    realizados.salvar();
  }, { signal });
  addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown" && (e.target as Element).closest?.(".campo")) {
      e.preventDefault();
      abertos.entrar();
    }
  }, { signal });
  return () => {
    parar();
    abertos.fechar(true);
    realizados.fechar(true);
    ouvir.abort();
  };
}
