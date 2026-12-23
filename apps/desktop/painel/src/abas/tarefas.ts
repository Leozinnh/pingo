import { invoke } from "@tauri-apps/api/core";
import { avisar, podeDesfazer } from "../avisos";
import { luz } from "../casca";
import { el } from "../dom";
import { calendario, criarCampo, ficha } from "../listas/campo";
import {
  aoMudar, apagar, carregado, colocar, emOrdem, novoId, ordemNoFim, salvar, todos, type Tarefa,
} from "../listas/dados";
import { diaParaConferir, diaPorExtenso, hoje, lerTarefa, nomeDoDia, somarDias } from "../listas/leitura";
import { Lista, type Editor, type Grupo } from "../listas/lista";
import { despedidas, gaveta, vazio } from "../listas/partes";

export const titulo = "Tarefas";

const PRIORIDADES = ["Normal", "Importante", "Urgente"] as const;
/** As cores das fichas e das marcas, em `listas.css`. */
const TONS = ["", "importante", "urgente"] as const;

// Ficam entre uma visita à aba e outra.
let visao: "hoje" | "todas" = "hoje";
interface Rascunho {
  texto: string;
  /** Escolhidos nas fichas; `undefined` deixa valer o que o texto disser. */
  prazo?: string | null;
  prioridade?: number;
  semData?: boolean;
}
const rascunho: Rascunho = { texto: "" };

export function montar(onde: HTMLElement): () => void {
  let agora = hoje();
  const dia = el("h1");
  const placar = el("p", { className: "placar", role: "status" });
  const corpo = el("div");
  const saindo = despedidas(desenhar);

  const data = calendario((escolhido) => {
    rascunho.prazo = escolhido;
    campo.atualizar();
  });

  /** O que a tarefa será se a pessoa apertar Enter agora. */
  function lida() {
    if (!rascunho.texto) delete rascunho.semData;
    const automatica = rascunho.prazo === undefined && !rascunho.semData;
    const lido = lerTarefa(rascunho.texto, agora, automatica);
    const prazo = rascunho.prazo !== undefined ? rascunho.prazo : (lido.prazo ?? (visao === "hoje" ? agora : null));
    return { texto: lido.texto, prazo, trecho: lido.trecho, prioridade: rascunho.prioridade ?? lido.prioridade };
  }

  const campo = criarCampo({
    rotulo: "Nova tarefa",
    exemplo: "Nova tarefa, como pagar luz amanhã",
    rascunho,
    fichas() {
      const { prazo, trecho, prioridade } = lida();
      return [
        data.elemento,
        ficha({
          icone: "data",
          texto: prazo ? diaParaConferir(prazo, agora) : "Sem data",
          titulo: "Escolher a data no calendário",
          ativa: prazo !== null,
          tom: trecho ? "entendida" : "",
          aoClicar: () => data.abrir(prazo),
          recusar: prazo !== null && {
            rotulo: trecho ? `Não usar “${trecho}” como data` : "Tirar a data",
            fazer() {
              if (trecho) rascunho.semData = true;
              else rascunho.prazo = null;
              campo.atualizar();
            },
          },
        }),
        ficha({
          texto: prioridade ? PRIORIDADES[prioridade]! : "! Prioridade",
          titulo: "Também dá para digitar ! (importante) ou !! (urgente)",
          ativa: prioridade > 0,
          tom: TONS[prioridade],
          aoClicar() {
            rascunho.prioridade = (prioridade + 1) % PRIORIDADES.length;
            campo.atualizar();
          },
        }),
      ];
    },
    criar() {
      const { texto, prazo, prioridade } = lida();
      const tarefa: Tarefa = { id: novoId(), texto, prazo, prioridade, ordem: ordemNoFim(todos("tarefas")), concluida_em: null };
      delete rascunho.prazo;
      delete rascunho.prioridade;
      delete rascunho.semData;
      abertas.destacar(tarefa.id);
      salvar("tarefas", tarefa);
      if (visao === "hoje" && (prazo === null || prazo > agora)) {
        avisar(`Anotada para ${prazo ? diaParaConferir(prazo, agora).toLowerCase() : "depois, sem data"}`, {
          nome: "Ver em Todas",
          fazer: () => ver("todas"),
        });
      }
      return true;
    },
  });

  const botoes = (["hoje", "todas"] as const).map((nome) => {
    const quantos = el("span", { className: "quantos" });
    const texto = nome === "hoje" ? "Hoje" : "Todas";
    const botao = el("button", { type: "button", title: "Ctrl+T troca", onclick: () => ver(nome) }, texto, quantos);
    return { nome, botao, quantos };
  });
  function ver(nome: typeof visao) {
    visao = nome;
    campo.atualizar();
    desenhar();
  }

  function marcar(tarefa: Tarefa) {
    const concluiu = tarefa.concluida_em === null;
    if (concluiu) {
      saindo.comecar(tarefa.id);
      void invoke("comemorar");
    } else {
      saindo.desistir(tarefa.id);
    }
    salvar("tarefas", { ...tarefa, concluida_em: concluiu ? Date.now() : null });
    if (concluiu) {
      luz(progresso(), true);
      podeDesfazer("Concluída", () => {
        saindo.desistir(tarefa.id);
        // Os outros campos podem ter mudado desde então.
        const atual = todos("tarefas").find((t) => t.id === tarefa.id);
        if (atual) salvar("tarefas", { ...atual, concluida_em: null });
      });
    }
  }

  function mover(tarefa: Tarefa, grupo: Grupo<Tarefa>, posicao: number) {
    const atrasada = tarefa.prazo !== null && tarefa.prazo < agora;
    // Não dá para tornar uma tarefa atrasada levando-a até lá.
    if (grupo.chave === "atrasadas" && !atrasada) return;
    const prazo = grupo.chave === "atrasadas" ? tarefa.prazo : grupo.chave || null;
    const vizinhas = grupo.itens.filter((t) => t.id !== tarefa.id);
    salvar("tarefas", ...colocar({ ...tarefa, prazo }, vizinhas, posicao));
    if (prazo !== tarefa.prazo) {
      const { prazo: antes, ordem } = tarefa;
      podeDesfazer(`Agora é para ${prazo ? nomeDoDia(prazo, agora).toLowerCase() : "depois, sem data"}`, () => {
        const atual = todos("tarefas").find((t) => t.id === tarefa.id);
        if (atual) salvar("tarefas", { ...atual, prazo: antes, ordem });
      });
    }
  }

  function editar(tarefa: Tarefa): Editor {
    let { prazo, prioridade } = tarefa;
    const texto = el("input", { type: "text", value: tarefa.texto, ariaLabel: "Tarefa", spellcheck: true });
    const opcoes = el("div", { className: "opcoes" });
    const outra = calendario((escolhido) => {
      prazo = escolhido;
      mostrar();
    });
    function mostrar() {
      const foco = opcoes.contains(document.activeElement);
      const amanha = somarDias(agora, 1);
      const marcarDia = (valor: string | null) => () => {
        prazo = valor;
        mostrar();
      };
      const diferente = prazo !== null && prazo !== agora && prazo !== amanha;
      opcoes.replaceChildren(
        el(
          "div",
          { className: "fichas", role: "group", ariaLabel: "Data" },
          outra.elemento,
          ficha({ texto: "Hoje", ativa: prazo === agora, aoClicar: marcarDia(agora) }),
          ficha({ texto: "Amanhã", ativa: prazo === amanha, aoClicar: marcarDia(amanha) }),
          ficha({
            icone: "data",
            texto: diferente ? diaParaConferir(prazo!, agora) : "Outro dia",
            ativa: diferente,
            aoClicar: () => outra.abrir(prazo),
          }),
          ficha({ texto: "Sem data", ativa: prazo === null, aoClicar: marcarDia(null) }),
        ),
        el(
          "div",
          { className: "fichas", role: "group", ariaLabel: "Prioridade" },
          ...PRIORIDADES.map((nome, valor) =>
            ficha({
              texto: nome,
              ativa: prioridade === valor,
              tom: TONS[valor],
              aoClicar() {
                prioridade = valor;
                mostrar();
              },
            }),
          ),
        ),
      );
      if (foco) texto.focus();
    }
    mostrar();
    return {
      elemento: el("div", { className: "editor" }, texto, opcoes),
      salvar() {
        const atual = todos("tarefas").find((t) => t.id === tarefa.id);
        const novo = { texto: texto.value.trim() || tarefa.texto, prazo, prioridade };
        if (!atual || (atual.texto === novo.texto && atual.prazo === prazo && atual.prioridade === prioridade)) return;
        salvar("tarefas", { ...atual, ...novo });
      },
    };
  }

  const modelo = {
    nomeDeMarcar: "Concluir",
    feito: (t: Tarefa) => t.concluida_em !== null,
    classe: (t: Tarefa) => TONS[t.prioridade] ?? "",
    marcar,
    editar,
    apagar: (t: Tarefa) => apagar("tarefas", [t], "Tarefa apagada"),
    aoSair: () => campo.focar(),
  };
  const abertas = new Lista<Tarefa>({
    ...modelo,
    rotulo: "Tarefas a fazer",
    mover,
    corpo: (t) => [
      el("span", { className: "texto", textContent: t.texto }),
      t.prioridade > 0 && el("span", { className: "nota", textContent: PRIORIDADES[t.prioridade]! }),
      t.prazo !== null && t.prazo < agora && el("span", { className: "nota atraso", textContent: nomeDoDia(t.prazo, agora) }),
    ],
  });
  const concluidas = new Lista<Tarefa>({
    ...modelo,
    rotulo: "Tarefas concluídas",
    corpo: (t) => [
      el("span", { className: "texto", textContent: t.texto }),
      el("span", { className: "nota", textContent: nomeDoDia(hoje(new Date(t.concluida_em!)), agora) }),
    ],
  });
  const feitas = gaveta("Concluídas", desenhar);

  function contar() {
    const tarefas = todos("tarefas");
    const deHoje = tarefas.filter((t) => t.concluida_em === null && t.prazo !== null && t.prazo <= agora).length;
    const feitasHoje = tarefas.filter((t) => t.concluida_em !== null && hoje(new Date(t.concluida_em)) === agora).length;
    return { deHoje, feitasHoje };
  }
  function progresso() {
    const { deHoje, feitasHoje } = contar();
    return deHoje + feitasHoje === 0 ? 0 : feitasHoje / (deHoje + feitasHoje);
  }

  /** Um grupo por dia: arrastar para outro grupo muda a data. */
  function agrupar(tarefas: Tarefa[]): Grupo<Tarefa>[] {
    const dias = new Map<string, Tarefa[]>();
    for (const tarefa of tarefas) {
      const chave = tarefa.prazo === null ? "" : tarefa.prazo < agora ? "atrasadas" : tarefa.prazo;
      const grupo = dias.get(chave);
      if (grupo) grupo.push(tarefa);
      else dias.set(chave, [tarefa]);
    }
    const posicao = (chave: string) => (chave === "atrasadas" ? "0" : chave || "9999-99");
    return [...dias]
      .sort(([a], [b]) => (posicao(a) < posicao(b) ? -1 : 1))
      .map(([chave, itens]) => ({
        chave,
        itens,
        titulo: chave === "atrasadas" ? "Atrasadas" : chave ? nomeDoDia(chave, agora) : "Sem data",
      }));
  }

  function desenhar() {
    const tarefas = todos("tarefas");
    const emAberto = emOrdem(tarefas.filter((t) => t.concluida_em === null || saindo.tem(t.id)));
    const deHoje = emAberto.filter((t) => t.prazo !== null && t.prazo <= agora);
    const visiveis = visao === "hoje" ? deHoje : emAberto;
    const prontas = tarefas
      .filter((t) => t.concluida_em !== null && !saindo.tem(t.id))
      .filter((t) => visao === "todas" || hoje(new Date(t.concluida_em!)) === agora)
      .sort((a, b) => b.concluida_em! - a.concluida_em!);

    dia.textContent = diaPorExtenso(agora);
    const conta = contar();
    placar.textContent = conta.feitasHoje > 0 ? `${conta.feitasHoje} de ${conta.feitasHoje + conta.deHoje} feitas` : "";
    luz(progresso());
    for (const { nome, botao, quantos } of botoes) {
      botao.ariaPressed = String(nome === visao);
      const abertasAgora = (nome === "hoje" ? deHoje : emAberto).filter((t) => t.concluida_em === null);
      quantos.textContent = String(abertasAgora.length);
    }

    abertas.desenhar(agrupar(visiveis));
    concluidas.desenhar([{ itens: feitas.atender(prontas) }]);
    corpo.replaceChildren(...(carregado() && visiveis.length === 0 ? [semNada(prontas.length)] : []));
  }

  function semNada(feitasAgora: number) {
    if (feitasAgora > 0) {
      return visao === "hoje"
        ? vazio("festa", "Tudo feito por hoje", "Aproveite. O que você criar aqui entra no dia de hoje.")
        : vazio("festa", "Nada pendente", "Todas as suas tarefas estão concluídas.");
    }
    const exemplo = "pagar luz amanhã";
    return vazio(
      "digitando",
      visao === "hoje" ? "O que você precisa fazer hoje?" : "Nenhuma tarefa ainda",
      "Digite ali em cima e aperte Enter. Se escrever o dia, o Pingo entende. Experimente:",
      { texto: exemplo, usar: () => campo.escrever(exemplo) },
    );
  }

  onde.append(
    el(
      "section",
      { className: "listas" },
      el("header", { className: "topo" }, dia, placar),
      campo.elemento,
      el("div", { className: "visoes", role: "group", ariaLabel: "Mostrar" }, ...botoes.map((b) => b.botao)),
      corpo,
      abertas.elemento,
      feitas.botao,
      concluidas.elemento,
      feitas.mais,
    ),
  );
  desenhar();
  campo.focar();

  const parar = aoMudar(desenhar);
  const ouvir = new AbortController();
  const { signal } = ouvir;
  // O painel pode ficar aberto de um dia para o outro.
  const relogio = setInterval(() => {
    if (agora === hoje()) return;
    agora = hoje();
    desenhar();
  }, 30_000);
  addEventListener("blur", () => {
    abertas.salvar();
    concluidas.salvar();
  }, { signal });
  addEventListener("keydown", (e) => {
    if (e.ctrlKey && e.key.toLowerCase() === "t") {
      e.preventDefault();
      ver(visao === "hoje" ? "todas" : "hoje");
    } else if (e.key === "ArrowDown" && (e.target as Element).closest?.(".campo")) {
      e.preventDefault();
      abertas.entrar();
    }
  }, { signal });
  return () => {
    parar();
    abertas.fechar(true);
    concluidas.fechar(true);
    clearInterval(relogio);
    ouvir.abort();
  };
}
