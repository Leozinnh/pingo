/** O calendário de um mês, com uma marca nos dias que têm algo. Dá para usar só com o teclado. */
import { dica } from "../casca";
import { botaoDeIcone, el } from "../dom";
import { diaPorExtenso, maiuscula, MESES, somarDias } from "./leitura";
import { semanasDoMes, somarMeses } from "./repeticao";

interface Opcoes {
  /** A pessoa clicou neste dia, ou apertou Enter nele. */
  escolher(dia: string): void;
  /** Quantas coisas há em cada dia, entre estes dois. */
  contar(de: string, ate: string): Map<string, number>;
}

const PASSOS: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };

export function calendarioDoMes(hoje: string, { escolher, contar }: Opcoes) {
  /** O dia que recebe o Tab. O mês à mostra é sempre o dele. */
  let atual = hoje;
  let escolhido: string | null = null;

  const nome = el("h2", { id: "nome-do-mes" });
  nome.ariaLive = "polite";
  const semanas = el("div", { role: "grid" });
  semanas.setAttribute("aria-labelledby", nome.id);
  const voltar = el("button", { type: "button", className: "discreto", textContent: "Hoje", onclick: () => irPara(hoje) });
  const elemento = el(
    "section",
    { className: "mes" },
    el(
      "div",
      { className: "barra" },
      nome,
      voltar,
      botaoDeIcone("seta", "Mês anterior (Page Up)", () => irPara(somarMeses(atual, -1)), "anterior"),
      botaoDeIcone("seta", "Próximo mês (Page Down)", () => irPara(somarMeses(atual, 1))),
    ),
    el(
      "div",
      { className: "semana", ariaHidden: "true" },
      ...["D", "S", "T", "Q", "Q", "S", "S"].map((letra) => el("span", { textContent: letra })),
    ),
    semanas,
  );

  function irPara(dia: string, focar = false) {
    // Quatro números de ano é o que cabe no banco e no calendário do Windows.
    if (dia < "1900" || dia > "9999-12-31") return;
    atual = dia;
    desenhar();
    if (focar) semanas.querySelector<HTMLElement>(`[data-dia="${atual}"]`)?.focus();
  }

  function desenhar() {
    const mes = atual.slice(0, 7);
    const linhas = semanasDoMes(mes);
    const marcas = contar(linhas[0]![0]!, linhas.at(-1)![6]!);
    const tinhaFoco = semanas.contains(document.activeElement);
    nome.textContent = `${maiuscula(MESES[Number(mes.slice(5)) - 1]!)} de ${mes.slice(0, 4)}`;
    voltar.hidden = mes === hoje.slice(0, 7);
    semanas.replaceChildren(
      ...linhas.map((semana) =>
        el(
          "div",
          { className: "semana", role: "row" },
          ...semana.map((dia) => {
            const quantos = marcas.get(dia) ?? 0;
            const botao = el(
              "button",
              {
                type: "button",
                role: "gridcell",
                className: dia.startsWith(mes) ? "" : "fora",
                tabIndex: dia === atual ? 0 : -1,
                ariaSelected: String(dia === escolhido),
                ariaLabel: diaPorExtenso(dia) + (quantos ? `, ${quantos} ${quantos > 1 ? "compromissos" : "compromisso"}` : ""),
              },
              String(Number(dia.slice(8))),
              quantos > 0 && el("span", { className: "marcas" }, ...Array.from({ length: Math.min(quantos, 3) }, () => el("i"))),
            );
            botao.dataset.dia = dia;
            if (dia === hoje) botao.ariaCurrent = "date";
            return botao;
          }),
        ),
      ),
    );
    if (tinhaFoco) semanas.querySelector<HTMLElement>(`[data-dia="${atual}"]`)?.focus({ preventScroll: true });
  }

  semanas.onclick = (e) => {
    const dia = (e.target as Element).closest<HTMLElement>("[data-dia]")?.dataset.dia;
    if (!dia) return;
    atual = dia;
    escolher(dia);
  };
  semanas.onkeydown = (e) => {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const passo = PASSOS[e.key];
    if (passo) irPara(somarDias(atual, passo), true);
    else if (e.key === "PageUp" || e.key === "PageDown") irPara(somarMeses(atual, e.key === "PageUp" ? -1 : 1), true);
    else if (e.key === "Home") irPara(hoje, true);
    else return;
    e.preventDefault();
  };
  semanas.addEventListener("focusin", () => dica("Setas andam  ·  Enter abre o dia  ·  PgUp e PgDn trocam o mês"));
  semanas.addEventListener("focusout", () => dica(null));

  return {
    elemento,
    desenhar,
    temFoco: () => semanas.contains(document.activeElement),
    focar: () => irPara(atual, true),
    /** Pinta este dia como o escolhido, e mostra o mês dele. */
    marcar(dia: string | null) {
      escolhido = dia;
      if (dia) atual = dia;
      desenhar();
    },
    /** O painel virou a noite aberto. */
    mudouODia(novo: string) {
      hoje = novo;
      desenhar();
    },
  };
}
