import { ajudaAberta } from "../ajuda";
import { avisar } from "../avisos";
import { el, icone } from "../dom";
import { calendario, criarCampo, ficha, relogio } from "../listas/campo";
import { aoMudar, apagar, carregado, novoId, salvar, todos, type Compromisso } from "../listas/dados";
import {
  AVISO, diaParaConferir, diaPorExtenso, diferenca, escreverHora, lerCompromisso, momento, nomeDoDia, somarDias,
  type Momento, type Repetir,
} from "../listas/leitura";
import { Lista, type Editor, type Grupo } from "../listas/lista";
import { calendarioDoMes } from "../listas/mes";
import { gaveta, vazio } from "../listas/partes";
import {
  aindaAvisa, avisosDeSempre, avisosPossiveis, contarDe, nomeDoAviso, nomeDosAvisos, proxima, vezes,
} from "../listas/repeticao";

export const titulo = "Agenda";

const REPETICOES: Repetir[] = ["nunca", "semana", "mes", "ano"];
const NOMES: Record<Repetir, string> = { nunca: "Não repete", semana: "Toda semana", mes: "Todo mês", ano: "Todo ano" };
/** Do que avisa mais cedo ao que avisa por último. */
const AVISOS = [AVISO.umDia, AVISO.umaHora, AVISO.dezMinutos, AVISO.naHora];

const RAPIDOS = ["em 5 min", "em 10 min", "em 20 min", "em 30 min", "em 1 hora"];

/** Um compromisso em um dos dias em que ele acontece. */
type Vez = Compromisso & { quando: string };

// Ficam entre uma visita à aba e outra.
interface Rascunho {
  texto: string;
  /** Escolhidos nas fichas; `undefined` deixa valer o que o texto disser. */
  dia?: string;
  hora?: string | null;
  repetir?: Repetir;
  avisos?: number;
  /** O que o texto diz e a pessoa não quis. */
  recusados?: Partial<Record<"dia" | "hora" | "repetir" | "avisos", boolean>>;
}
const rascunho: Rascunho = { texto: "" };
let escolhido: string | null = null;

export function montar(onde: HTMLElement): () => void {
  let agora = momento();
  let escolhendoAvisos = false;
  const dia = el("h1");
  const placar = el("p", { className: "placar", role: "status" });
  const corpo = el("div");

  /** O que será marcado se a pessoa apertar Enter agora. */
  function lido() {
    if (!rascunho.texto) delete rascunho.recusados;
    const { texto, trechos, daquiA: _, ...lido } = lerCompromisso(rascunho.texto, agora, rascunho.recusados);
    const hora = rascunho.hora !== undefined ? rascunho.hora : lido.hora;
    const repetir = rascunho.repetir ?? lido.repetir ?? "nunca";
    // Só a hora já diz o dia: a próxima vez em que ela chegar.
    const pelaHora = hora && (hora > agora.hora ? agora.dia : somarDias(agora.dia, 1));
    const dia = rascunho.dia ?? lido.dia ?? escolhido ?? pelaHora ?? null;
    const deSempre = dia ? avisosDeSempre({ dia, hora, repetir }, agora) : AVISO.umDia;
    // "Avisar 1h antes" de algo sem hora não quer dizer nada: valem os de sempre.
    const pedidos = rascunho.avisos ?? lido.avisos ?? deSempre;
    const avisos = pedidos && (pedidos & avisosPossiveis(hora) || deSempre);
    return { texto, dia, hora, repetir, avisos, trechos };
  }

  const data = calendario((novo) => {
    if (novo) rascunho.dia = novo;
    campo.atualizar();
  });
  const horario = relogio((nova) => {
    rascunho.hora = nova;
    campo.renovar();
  }, () => campo.focar());

  /** O X da ficha: volta atrás no que o texto disse ou no que foi escolhido nela. */
  function recusar(parte: "dia" | "hora" | "repetir" | "avisos", trecho: string, tirar: string) {
    return {
      rotulo: trecho ? `Não usar “${trecho}”` : tirar,
      fazer() {
        if (trecho) rascunho.recusados = { ...rascunho.recusados, [parte]: true };
        delete rascunho[parte];
        campo.atualizar();
      },
    };
  }

  const campo = criarCampo({
    rotulo: "Novo compromisso",
    exemplo: "Novo, como dentista sexta 14h",
    rascunho,
    fichas() {
      const { texto, dia, hora, repetir, avisos, trechos } = lido();
      // O que foi escolhido na ficha vale mais que o texto.
      const doTexto = (parte: keyof typeof trechos) => (rascunho[parte] === undefined ? trechos[parte] : "");
      const daFicha = (parte: keyof typeof trechos) => doTexto(parte) !== "" || rascunho[parte] !== undefined;
      const tom = (parte: keyof typeof trechos) => (doTexto(parte) ? "entendida" : "");
      const tarde = dia !== null && repetir === "nunca" && avisos > 0 && !aindaAvisa(avisos, dia, hora, agora);
      const repete = ficha({
        icone: "repetir",
        texto: NOMES[repetir],
        titulo: "Trocar a repetição",
        ativa: repetir !== "nunca",
        tom: tom("repetir"),
        aoClicar() {
          rascunho.repetir = REPETICOES[(REPETICOES.indexOf(repetir) + 1) % REPETICOES.length]!;
          campo.atualizar();
        },
        recusar: repetir !== "nunca" && recusar("repetir", doTexto("repetir"), "Não repetir"),
      });
      const sino = ficha({
        icone: "sino",
        texto: nomeDosAvisos(avisos, hora) + (tarde ? " · já passou" : ""),
        titulo: "Escolher quando o Pingo avisa",
        ativa: avisos > 0,
        tom: tom("avisos"),
        aoClicar() {
          escolhendoAvisos = !escolhendoAvisos;
          campo.atualizar();
        },
        recusar: daFicha("avisos") && recusar("avisos", doTexto("avisos"), "Voltar aos avisos de sempre"),
      });
      sino.querySelector("button")!.ariaExpanded = String(escolhendoAvisos);
      const dela = ficha({
        icone: "relogio",
        texto: hora ? escreverHora(hora) : "Dia todo",
        titulo: "Escolher a hora",
        ativa: hora !== null,
        tom: tom("hora"),
        aoClicar: () => horario.abrir(hora, dela),
        recusar: hora !== null && recusar("hora", doTexto("hora"), "Tirar a hora"),
      });
      return [
        data.elemento,
        ficha({
          icone: "data",
          texto: dia ? diaParaConferir(dia, agora.dia) : "Qual dia?",
          titulo: "Escolher a data no calendário",
          ativa: dia !== null,
          tom: tom("dia"),
          aoClicar: () => data.abrir(dia ?? agora.dia),
          recusar: daFicha("dia") && recusar("dia", doTexto("dia"), "Tirar a data"),
        }),
        dela,
        repete,
        sino,
        // Lembrete rápido: um clique, sem escolher dia nem hora.
        ...(texto && hora === null && dia === null
          ? [
              el(
                "div",
                { className: "fichas avisos", role: "group", ariaLabel: "Lembrete rápido" },
                ...RAPIDOS.map((quando) => ficha({ texto: quando, titulo: `Avisar ${quando}`, ativa: false, aoClicar: () => campo.escrever(`${rascunho.texto.trim()} ${quando}`) })),
              ),
            ]
          : []),
        ...(escolhendoAvisos
          ? [
              el(
                "div",
                { className: "fichas avisos", role: "group", ariaLabel: "Quando o Pingo avisa" },
                ...fichasDeAviso(avisos, hora, (novos) => {
                  rascunho.avisos = novos;
                  campo.atualizar();
                }),
              ),
            ]
          : []),
      ];
    },
    criar() {
      const { texto, dia, hora, repetir, avisos } = lido();
      if (!texto) {
        avisar("Falta dizer o que é. Por exemplo: dentista sexta 14h");
        return false;
      }
      if (!dia) {
        avisar("Falta o dia. Escreva junto, como sexta ou 31/12, ou clique em um dia do calendário");
        return false;
      }
      const novo: Compromisso = { id: novoId(), texto, dia: contarDe(dia, repetir, agora.dia), hora, repetir, avisos };
      for (const parte of ["dia", "hora", "repetir", "avisos", "recusados"] as const) delete rascunho[parte];
      escolhendoAvisos = false;
      lista.destacar(novo.id);
      salvar("compromissos", novo);
      const quando = proxima(novo, agora.dia);
      if (!quando) avisar(`Marcado em ${nomeDoDia(novo.dia, agora.dia).toLowerCase()}, que já passou`);
      else if (escolhido && escolhido !== quando) {
        avisar(`Marcado para ${diaParaConferir(quando, agora.dia).toLowerCase()}`, { nome: "Ver", fazer: () => ver(quando) });
      }
      return true;
    },
  });
  campo.elemento.append(horario.elemento);

  /** Uma ficha para cada aviso possível: dá para ligar mais de uma. */
  function fichasDeAviso(avisos: number, hora: string | null, mudar: (avisos: number) => void) {
    const possiveis = avisosPossiveis(hora);
    return AVISOS.filter((aviso) => possiveis & aviso).map((aviso) =>
      ficha({
        texto: nomeDoAviso(aviso, hora),
        ativa: (avisos & aviso) !== 0,
        aoClicar: () => mudar((avisos & possiveis) ^ aviso),
      }),
    );
  }

  /** Mostra só este dia, ou todos os próximos. O que for criado vai para o dia à mostra. */
  function ver(novo: string | null) {
    escolhido = novo;
    // O dia clicado agora vale mais que o da ficha.
    delete rascunho.dia;
    mes.marcar(novo);
    campo.renovar();
    desenhar();
  }

  const mes = calendarioDoMes(agora.dia, {
    escolher(novo) {
      if (novo === escolhido) return ver(null);
      ver(novo);
      campo.focar();
    },
    contar(de, ate) {
      const quantos = new Map<string, number>();
      for (const c of todos("compromissos")) {
        for (const quando of vezes(c, de, ate)) quantos.set(quando, (quantos.get(quando) ?? 0) + 1);
      }
      return quantos;
    },
  });

  function editar({ quando, ...compromisso }: Vez): Editor {
    let { hora, repetir, avisos } = compromisso;
    let dia = quando;
    let mexeuNosAvisos = false;
    const texto = el("input", { type: "text", value: compromisso.texto, ariaLabel: "Compromisso", spellcheck: true });
    const opcoes = el("div", { className: "opcoes" });
    const outroDia = calendario((novo) => {
      dia = novo ?? dia;
      mostrar();
    });
    const outraHora = relogio((nova) => mudarHora(nova, false), () => texto.focus());
    /** Ganhou ou perdeu a hora: os avisos de sempre são outros. */
    function mudarHora(nova: string | null, focar = true) {
      const outros = (nova === null) !== (hora === null) && !mexeuNosAvisos && avisos > 0;
      hora = nova;
      avisos = outros ? avisosDeSempre({ dia, hora, repetir }, agora) : avisos & avisosPossiveis(hora);
      mostrar(focar);
    }
    function mostrar(focar = true) {
      const foco = opcoes.contains(document.activeElement);
      const amanha = somarDias(agora.dia, 1);
      const marcarDia = (novo: string) => () => {
        dia = novo;
        mostrar();
      };
      const diferente = dia !== agora.dia && dia !== amanha;
      const relogio = ficha({
        icone: "relogio",
        texto: hora ? escreverHora(hora) : "Escolher a hora",
        ativa: hora !== null,
        aoClicar: () => outraHora.abrir(hora, relogio),
      });
      const grupo = (nome: string, ...fichas: HTMLElement[]) =>
        el("div", { className: "fichas", role: "group", ariaLabel: nome }, ...fichas);
      opcoes.replaceChildren(
        grupo(
          "Dia",
          outroDia.elemento,
          ficha({ texto: "Hoje", ativa: dia === agora.dia, aoClicar: marcarDia(agora.dia) }),
          ficha({ texto: "Amanhã", ativa: dia === amanha, aoClicar: marcarDia(amanha) }),
          ficha({
            icone: "data",
            texto: diferente ? diaParaConferir(dia, agora.dia) : "Outro dia",
            ativa: diferente,
            aoClicar: () => outroDia.abrir(dia),
          }),
        ),
        grupo("Hora", ficha({ texto: "Dia todo", ativa: hora === null, aoClicar: () => mudarHora(null) }), relogio),
        grupo(
          "Repetição",
          ...REPETICOES.map((qual) =>
            ficha({
              texto: NOMES[qual],
              ativa: repetir === qual,
              aoClicar() {
                repetir = qual;
                mostrar();
              },
            }),
          ),
        ),
        grupo(
          "Avisos",
          ...fichasDeAviso(avisos, hora, (novos) => {
            avisos = novos;
            mexeuNosAvisos = true;
            mostrar();
          }),
        ),
      );
      if (foco && focar) texto.focus();
    }
    mostrar();
    return {
      elemento: el("div", { className: "editor" }, texto, opcoes, outraHora.elemento),
      salvar() {
        const atual = todos("compromissos").find((c) => c.id === compromisso.id);
        if (!atual) return;
        // Sem trocar o dia nem a repetição, continua contando de onde já contava.
        const mesmo = dia === quando && repetir === atual.repetir;
        const novo: Compromisso = {
          ...atual,
          texto: texto.value.trim() || atual.texto,
          dia: mesmo ? atual.dia : contarDe(dia, repetir, agora.dia),
          hora,
          repetir,
          avisos,
        };
        const chaves = ["texto", "dia", "hora", "repetir", "avisos"] as const;
        if (chaves.some((chave) => novo[chave] !== atual[chave])) salvar("compromissos", novo);
      },
    };
  }

  const passou = ({ quando, hora }: Vez, em: Momento) => quando < em.dia || (quando === em.dia && hora !== null && hora <= em.hora);
  const modelo = {
    classe: (v: Vez) => (passou(v, agora) ? "passou" : ""),
    corpo: (v: Vez) => {
      const sino = v.avisos > 0 && icone("sino");
      if (sino) {
        sino.title = nomeDosAvisos(v.avisos, v.hora);
        sino.classList.add("nota");
      }
      return [
        el("span", { className: `hora ${v.hora ? "" : "nota"}`, textContent: v.hora ? escreverHora(v.hora) : "dia todo" }),
        el("span", { className: "texto", textContent: v.texto }),
        v.repetir !== "nunca" && el("span", { className: "nota", textContent: NOMES[v.repetir].toLowerCase() }),
        sino,
      ];
    },
    editar,
    apagar: ({ quando, ...c }: Vez) =>
      apagar("compromissos", [c], c.repetir === "nunca" ? "Compromisso apagado" : "Apagado, com todas as repetições"),
    aoSair: () => campo.focar(),
  };
  const lista = new Lista<Vez>({ ...modelo, rotulo: "Próximos compromissos" });
  const antigos = new Lista<Vez>({
    ...modelo,
    rotulo: "Compromissos passados",
    classe: () => "passou",
    corpo: (v) => [
      el("span", { className: "texto", textContent: v.texto }),
      el("span", { className: "nota", textContent: nomeDoDia(v.quando, agora.dia) + (v.hora ? `, ${escreverHora(v.hora)}` : "") }),
    ],
  });
  const passados = gaveta("Passados", desenhar);

  const emOrdem = (a: Vez, b: Vez) => {
    const [antes, depois] = [`${a.quando} ${a.hora ?? ""}`, `${b.quando} ${b.hora ?? ""}`];
    return antes < depois ? -1 : antes > depois ? 1 : a.texto.localeCompare(b.texto);
  };

  /** "Sexta, 26/12 · em 3 dias". */
  function nomeDoGrupo(quando: string) {
    const falta = diferenca(agora.dia, quando);
    return nomeDoDia(quando, agora.dia) + (falta > 1 && falta <= 60 ? ` · em ${falta} dias` : "");
  }

  function desenhar() {
    const compromissos = todos("compromissos");
    const emUmDia = (qual: string): Vez[] =>
      compromissos.filter((c) => vezes(c, qual, qual).length > 0).map((c) => ({ ...c, quando: qual })).sort(emOrdem);
    const deHoje = emUmDia(agora.dia).length;
    dia.textContent = diaPorExtenso(agora.dia);
    placar.textContent = deHoje > 0 ? `${deHoje} hoje` : "";
    mes.desenhar();

    if (escolhido) {
      const itens = emUmDia(escolhido);
      const titulo = diaParaConferir(escolhido, agora.dia);
      cabeca.replaceChildren(
        el("h2", { textContent: titulo }),
        el("button", { type: "button", className: "discreto", textContent: "Ver próximos", title: "Esc", onclick: () => ver(null) }),
      );
      cabeca.hidden = false;
      lista.desenhar([{ itens }]);
      passados.atender([]);
      antigos.desenhar([]);
      corpo.replaceChildren(
        ...(carregado() && itens.length === 0
          ? [el("p", { className: "nota", textContent: "Nada neste dia. O que você escrever ali em cima entra nele." })]
          : []),
      );
      return;
    }

    cabeca.hidden = true;
    const dias = new Map<string, Vez[]>();
    const foram: Vez[] = [];
    for (const c of compromissos) {
      const quando = proxima(c, agora.dia);
      if (!quando) foram.push({ ...c, quando: c.dia });
      else if (dias.has(quando)) dias.get(quando)!.push({ ...c, quando });
      else dias.set(quando, [{ ...c, quando }]);
    }
    const grupos: Grupo<Vez>[] = [...dias]
      .sort(([a], [b]) => (a < b ? -1 : 1))
      .map(([quando, itens]) => ({ titulo: nomeDoGrupo(quando), itens: itens.sort(emOrdem) }));
    lista.desenhar(grupos);
    antigos.desenhar([{ itens: passados.atender(foram.sort((a, b) => emOrdem(b, a))) }]);
    corpo.replaceChildren(...(carregado() && grupos.length === 0 ? [semNada()] : []));
  }

  function semNada() {
    const exemplo = "virada do ano 31/12";
    return vazio(
      "sentado",
      "Nada marcado",
      "Escreva ali em cima o que é e quando. O Pingo avisa um dia antes, mesmo com o painel fechado. Experimente:",
      { texto: exemplo, usar: () => campo.escrever(exemplo) },
    );
  }

  const cabeca = el("div", { className: "divisa" });
  onde.append(
    el(
      "section",
      { className: "listas agenda" },
      el("header", { className: "topo" }, dia, placar),
      campo.elemento,
      mes.elemento,
      el("div", { className: "dias" }, cabeca, corpo, lista.elemento, passados.botao, antigos.elemento, passados.mais),
    ),
  );
  mes.marcar(escolhido);
  desenhar();
  campo.focar();

  const parar = aoMudar(desenhar);
  const ouvir = new AbortController();
  const { signal } = ouvir;
  /** Só redesenha se algo mudou de verdade: um compromisso começou, ou o dia virou. */
  const relogioDaAba = setInterval(() => {
    const antes = agora;
    agora = momento();
    const comecou = (c: Compromisso) => c.hora !== null && c.hora > antes.hora && c.hora <= agora.hora;
    if (agora.dia !== antes.dia) mes.mudouODia(agora.dia);
    if (agora.dia !== antes.dia || todos("compromissos").some(comecou)) desenhar();
    // As fichas dizem se ainda dá tempo de avisar. Quem está em uma delas não perde o lugar.
    if (!document.activeElement?.closest(".fichas")) campo.renovar();
  }, 30_000);
  addEventListener("blur", () => {
    lista.salvar();
    antigos.salvar();
  }, { signal });
  addEventListener("keydown", (e) => {
    if (ajudaAberta()) return;
    if (e.ctrlKey && e.key.toLowerCase() === "t") {
      e.preventDefault();
      if (mes.temFoco()) campo.focar();
      else mes.focar();
    } else if (e.key === "ArrowDown" && (e.target as Element).closest?.(".campo")) {
      e.preventDefault();
      lista.entrar();
    } else if (e.key === "Escape" && !e.defaultPrevented && escolhido) {
      e.preventDefault();
      ver(null);
    }
  }, { signal });
  return () => {
    parar();
    lista.fechar(true);
    antigos.fechar(true);
    clearInterval(relogioDaAba);
    ouvir.abort();
  };
}
