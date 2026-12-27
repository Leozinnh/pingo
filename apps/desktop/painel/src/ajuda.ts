import { invoke } from "@tauri-apps/api/core";
import { avisar } from "./avisos";
import { dicaPadrao } from "./casca";
import { el, icone } from "./dom";

type Situacao = "ligado" | "desligado" | "ocupado";

/** O registro está em `src-tauri/src/atalho.rs`. */
const ATALHO = "Ctrl+Alt+P";
const TECLAS: [parte: string, linhas: [teclas: string, efeito: string][]][] = [
  [
    "No painel",
    [
      ["Ctrl+1 a 9", "Muda de aba"],
      ["Ctrl+N", "Vai para o campo de criar"],
      ["Ctrl+T", "Troca entre Hoje e Todas, de lista de compras, ou vai para o calendário da agenda"],
      ["Ctrl+F", "Busca nas notas"],
      ["Ctrl+Z", "Desfaz"],
      ["Esc", "Cancela ou, se não houver o que cancelar, fecha o painel"],
    ],
  ],
  [
    "Em uma lista",
    [
      ["↑ ↓", "Anda pelas linhas, a partir do campo de criar"],
      ["Espaço", "Marca como feito"],
      ["Enter", "Edita"],
      ["Del", "Apaga"],
      ["Alt+↑ ↓", "Muda a ordem. Também dá para arrastar com o mouse"],
    ],
  ],
  [
    "No calendário da agenda",
    [
      ["↑ ↓ ← →", "Anda pelos dias"],
      ["Page Up, Page Down", "Muda de mês"],
      ["Home", "Volta para hoje"],
      ["Enter", "Mostra o dia, e o que você criar entra nele. Esc volta aos próximos"],
    ],
  ],
  [
    "Ao escrever",
    [
      ["amanhã, sexta, 25/12", "Vira a data da tarefa ou do compromisso"],
      ["! ou !!", "Tarefa importante ou urgente"],
      ["14h, 9:30", "Vira a hora do compromisso"],
      ["toda semana, todo ano", "O compromisso se repete"],
      ["avisar 1h antes", "Muda quando o Pingo avisa"],
      ["2 leite, 1,5 kg de carne", "Vira a quantidade na lista de compras"],
      ["R$ 350", "Vira o preço do desejo"],
    ],
  ],
];

const janela = document.querySelector<HTMLDialogElement>("#ajuda")!;
const ligado = el("input", { type: "checkbox", role: "switch", id: "atalho" });
const explicacao = el("p", { className: "explicacao" });

janela.append(
  el(
    "form",
    { method: "dialog" },
    el("h2", { id: "titulo-da-ajuda", textContent: "Atalhos do teclado" }),
    el("label", { className: "chave" }, el("kbd", { textContent: ATALHO }), el("span", { textContent: "Abre o Pingo de qualquer programa" }), ligado),
    explicacao,
    ...TECLAS.flatMap(([parte, linhas]) => [
      el("h3", { textContent: parte }),
      el(
        "dl",
        {},
        ...linhas.map(([teclas, efeito]) =>
          el("div", {}, el("dt", {}, el("kbd", { textContent: teclas })), el("dd", { textContent: efeito })),
        ),
      ),
    ]),
    el("button", { type: "submit", textContent: "Fechar" }),
  ),
);
// Clicar fora da janela também a fecha.
janela.onclick = (e) => {
  if (e.target === janela) janela.close();
};
const abridor = document.querySelector<HTMLElement>("#abrir-ajuda")!;
abridor.append(icone("teclado"), el("span", { textContent: "Atalhos" }));
abridor.onclick = abrirAjuda;

export function abrirAjuda() {
  if (!janela.open) janela.showModal();
}
export const ajudaAberta = () => janela.open;

function mostrar(situacao: Situacao) {
  ligado.checked = situacao !== "desligado";
  explicacao.hidden = situacao !== "ocupado";
  explicacao.textContent =
    "Outro programa já usa esta combinação, então ela não chega ao Pingo. Feche o outro programa e ligue de novo aqui, ou abra pelo menu do Pingo, com o botão direito.";
  const tecla = el("kbd", { textContent: ATALHO });
  if (situacao === "ligado") dicaPadrao(tecla, new Text(" abre o Pingo de qualquer lugar"));
  else if (situacao === "ocupado") dicaPadrao(el("span", { className: "ocupado" }, tecla, " está em uso por outro programa"));
  else dicaPadrao(new Text("Clique no Pingo com o botão direito para abrir por lá"));
}

ligado.onchange = async () => {
  try {
    mostrar(await invoke<Situacao>("ligar_atalho", { ligar: ligado.checked }));
  } catch (erro) {
    avisar(`Atenção: ${erro}`);
  }
};

export const lerAtalho = async () => mostrar(await invoke<Situacao>("atalho"));
