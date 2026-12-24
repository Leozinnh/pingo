import { invoke } from "@tauri-apps/api/core";
import { avisar } from "../avisos";
import { el } from "../dom";
import sentado from "../imagens/sentado.webp";
import "./conversa.css";

export const titulo = "Conversa";

/** O mesmo de `src-tauri/src/ia.rs`. A chave guardada nunca vem para cá. */
interface Retrato {
  ligada: boolean;
  chave: "nenhuma" | "guardada" | "projeto";
}

const SITE = "platform.deepseek.com/api_keys";

export function montar(onde: HTMLElement): () => void {
  let retrato: Retrato | undefined;
  let saiu = false;
  /** Enquanto um pedido não volta, nada mais é pedido. */
  let ocupado = false;

  // Em cima, o Pingo diz como a conversa está.
  const fala = el("p", { role: "status" });
  const ligada = el("input", { type: "checkbox", role: "switch", id: "conversa-ligada" });
  const chave = el("label", { className: "chave" },
    el("span", {}, el("strong", { textContent: "Responder o que eu não souber" }),
      el("small", { textContent: "Perguntando à DeepSeek, pela internet" })),
    ligada);

  const campo = el("input", {
    type: "password",
    id: "chave-da-deepseek",
    autocomplete: "off",
    spellcheck: false,
    placeholder: "sk-…",
    maxLength: 200,
  });
  const salvar = el("button", { type: "submit", className: "principal", textContent: "Salvar" });
  const formulario = el("form", {}, campo, salvar);
  const problema = el("p", { className: "problema", role: "alert", hidden: true });
  const ondeAchar = el("p", { className: "dica" }, "Crie a sua em ", el("span", { className: "endereco", textContent: SITE }), ".");
  const estado = el("span", { className: "estado" });
  const testar = el("button", { type: "button", textContent: "Testar" });
  const apagar = el("button", { type: "button", className: "perigo", textContent: "Apagar" });
  const guardada = el("div", { className: "guardada" }, estado, testar, apagar);

  onde.append(
    el("section", { className: "conversa" },
      el("div", { className: "cena" }, el("img", { src: sentado, alt: "" }), el("div", { className: "balao" }, fala)),
      chave,
      el("div", { className: "bloco" },
        el("h2", {}, el("label", { htmlFor: campo.id, textContent: "Chave da DeepSeek" })),
        guardada, formulario, problema, ondeAchar),
      el("div", { className: "bloco" },
        el("h2", { textContent: "O que sai do computador" }),
        el("ul", {},
          el("li", {}, el("strong", { textContent: "Só o texto do que você disse para mim." }),
            " O som, as listas, a agenda e os arquivos não vão."),
          el("li", { textContent: "A hora, o dia, as anotações e os comandos eu resolvo aqui, sem internet." }),
          el("li", { textContent: "A resposta é só conversa: ela não abre, não apaga e não roda nada." }))),
      el("div", { className: "cuidado" },
        el("h2", { textContent: "Antes de ligar" }),
        el("ul", {},
          el("li", { textContent: "A DeepSeek guarda as perguntas na China e pode usá-las para treinar. Não me conte senhas nem dados de clientes." }),
          el("li", { textContent: "No computador da empresa, deixe desligado." }),
          el("li", { textContent: "Cada resposta gasta um pouquinho do crédito da sua conta. Deixe só o necessário nela." }))),
    ),
  );

  function mostrar() {
    if (!retrato || saiu) return;
    const { ligada: sim, chave: qual } = retrato;
    const tem = qual !== "nenhuma";
    ligada.checked = sim;
    ligada.disabled = !tem || ocupado;
    chave.classList.toggle("sem", !tem);
    guardada.hidden = !tem;
    estado.textContent = qual === "projeto" ? "Usando a do projeto (.env)" : "Guardada e trancada";
    // A do projeto mora em um arquivo de quem desenvolve, e não é daqui que ela se apaga.
    apagar.hidden = qual !== "guardada";
    formulario.hidden = qual === "guardada";
    ondeAchar.hidden = tem;
    salvar.disabled = testar.disabled = apagar.disabled = ocupado;
    dizer(!tem ? "Com uma chave da DeepSeek, eu converso sobre qualquer coisa. Cole a sua aqui embaixo."
      : sim ? "Pode perguntar! Diga “ei Pingo, por que o céu é azul?”"
      : "A conversa está desligada. Só respondo a hora, o dia e o que já sei fazer.");
  }

  function dizer(texto: string) {
    if (fala.textContent !== texto) fala.textContent = texto;
  }

  function reclamar(texto: string | null) {
    problema.hidden = texto === null;
    problema.textContent = texto ?? "";
    campo.ariaInvalid = String(texto !== null);
  }

  /** Pede e mostra como ficou. Devolve se deu certo. */
  async function pedir(comando: string, dados?: Record<string, unknown>): Promise<boolean> {
    if (ocupado) return false;
    ocupado = true;
    reclamar(null);
    try {
      retrato = await invoke<Retrato>(comando, dados);
      return true;
    } catch (erro) {
      if (!saiu) reclamar(String(erro));
      return false;
    } finally {
      ocupado = false;
      mostrar();
    }
  }

  ligada.onchange = () => void pedir("conversa_ligar", { ligar: ligada.checked });
  formulario.onsubmit = async (e) => {
    e.preventDefault();
    const digitada = campo.value;
    if (!digitada.trim()) {
      reclamar("Cole a chave no campo antes de salvar.");
      return campo.focus();
    }
    if (await pedir("conversa_guardar", { chave: digitada })) {
      campo.value = "";
      if (!saiu) testar.focus();
      avisar("Chave guardada. A conversa está ligada.");
    } else campo.focus();
  };
  apagar.onclick = async () => {
    if (!(await pedir("conversa_apagar"))) return;
    avisar("Chave apagada deste computador.");
    if (!saiu) campo.focus();
  };
  testar.onclick = async () => {
    if (ocupado) return;
    ocupado = true;
    reclamar(null);
    mostrar();
    dizer("Hmm... estou perguntando à DeepSeek.");
    let resposta: string | null = null;
    try {
      resposta = await invoke<string>("conversa_testar");
    } catch (erro) {
      if (!saiu) reclamar(String(erro));
    }
    ocupado = false;
    mostrar();
    if (resposta !== null) dizer(resposta);
    if (!saiu) testar.focus();
  };

  void pedir("conversa");
  return () => {
    saiu = true;
    campo.value = "";
  };
}
