import { invoke } from "@tauri-apps/api/core";
import "./pomodoro.css";

export const titulo = "Pomodoro";

// Os mesmos nomes de `src-tauri/src/pomodoro/ciclo.rs`. Os ajustes são em minutos.
interface Ajustes {
  foco: number;
  descanso: number;
  descanso_longo: boolean;
  longo: number;
  cada: number;
  jeito: "avisar" | "obrigar";
}

interface Retrato {
  fase: "desligado" | "foco" | "chamando" | "descanso";
  /** Em milissegundos, como `total`. */
  resta: number;
  total: number;
  pausado: boolean;
  longo: boolean;
  segurando: boolean;
  seguidos: number;
  ajustes: Ajustes;
  focosHoje: number;
  minutosHoje: number;
}

type Acao =
  | "ligar" | "desligar" | "pausar" | "continuar" | "pular" | "recomecar" | "adiar"
  | { ajustar: Ajustes };

const RITMOS = [[15, 5], [25, 5], [45, 15]] as const;

/** As folhas de quadros de `assets/sprites`, em pixels a 100%. `chao` é onde ele se apoia. */
const POSES = {
  digitar: { l: 121, a: 146, colunas: 9, quadros: 60, fps: 30, x: 48, chao: 134 },
  sentado: { l: 105, a: 166, colunas: 12, quadros: 80, fps: 20, x: 49, chao: 139 },
};
/** Basta para ele parecer vivo, e gasta pouco. */
const QUADRO_MS = 100;

const minutos = (n: number) => (n === 1 ? "1 minuto" : `${n} minutos`);

function el<T extends keyof HTMLElementTagNameMap>(
  nome: T,
  props: Partial<HTMLElementTagNameMap[T]> = {},
  ...filhos: (Node | string)[]
): HTMLElementTagNameMap[T] {
  const e = Object.assign(document.createElement(nome), props);
  e.append(...filhos);
  return e;
}

/** Uma opção de um grupo. O rádio de verdade cuida do teclado e do leitor de tela. */
function opcao(grupo: string, nome: string, escolher: () => void, explicacao = "") {
  const radio = el("input", { type: "radio", name: grupo, onchange: escolher });
  const textos = el("span", {}, el("strong", { textContent: nome }));
  if (explicacao) textos.append(el("small", { textContent: explicacao }));
  return { radio, linha: el("label", { className: "opcao" }, radio, textos) };
}

export function montar(onde: HTMLElement): () => void {
  let retrato: Retrato | undefined;
  /** A pessoa abriu os campos, mesmo que os tempos ainda sejam os de um ritmo pronto. */
  let doMeuJeito = false;
  let saiu = false;
  let relogio = 0;
  let animacao = 0;

  // A cena: ele em cima da linha de luz, que é o tempo que falta.
  const pingo = el("div", { className: "pingo" }, el("div", { className: "led" }));
  const luz = el("div", { className: "luz" });
  const tempo = el("div", { className: "tempo", role: "timer" });
  const fase = el("h2");
  const detalhe = el("p");
  const principal = el("button", { type: "button", className: "principal", hidden: true });
  const segundo = el("button", { type: "button", hidden: true });
  const recomecar = el("button", { type: "button", className: "discreto", textContent: "Recomeçar" });
  const desligar = el("button", { type: "button", className: "discreto", textContent: "Desligar" });
  const outros = el("div", { className: "botoes", hidden: true }, recomecar, desligar);
  const hoje = el("p", { className: "hoje" });
  recomecar.onclick = () => pedir("recomecar");
  desligar.onclick = async () => {
    await pedir("desligar");
    // O botão some: o teclado continua no que ocupa o lugar dele.
    principal.focus();
  };

  // Os ajustes.
  const ritmos = RITMOS.map(([foco, descanso]) =>
    opcao("ritmo", `${foco} / ${descanso}`, () => {
      doMeuJeito = false;
      ajustar({ foco, descanso });
    }),
  );
  const outro = opcao("ritmo", "Do meu jeito", () => {
    doMeuJeito = true;
    mostrar();
  });
  const foco = numero("foco", 5, 120);
  const descanso = numero("descanso", 1, 30);
  const longo = numero("longo", 5, 60);
  const cada = numero("cada", 2, 8);
  const tempos = el("div", { className: "campos" },
    el("label", {}, "Foco", foco, "min"), el("label", {}, "Descanso", descanso, "min"));
  const temLongo = el("input", { type: "checkbox" });
  temLongo.role = "switch";
  temLongo.onchange = () => ajustar({ descanso_longo: temLongo.checked });
  const camposDoLongo = el("div", { className: "campos" },
    el("label", {}, "Duração", longo, "min"), el("label", {}, "A cada", cada, "focos"));
  const avisar = opcao("jeito", "Só avisar", () => ajustar({ jeito: "avisar" }),
    "Mostro um balão ao meu lado e você decide a hora de parar.");
  const obrigar = opcao("jeito", "Obrigar a descansar", () => ajustar({ jeito: "obrigar" }),
    "Cubro a tela até o descanso acabar. Aviso 1 minuto antes, e dá para sair segurando Esc por 5 segundos.");

  onde.append(
    el("section", { className: "pomodoro" },
      el("div", { className: "cena" }, el("div", { className: "linha" }, luz), pingo),
      tempo,
      el("div", { className: "situacao", role: "status" }, fase, detalhe),
      el("div", { className: "botoes" }, principal, segundo),
      outros,
      hoje,
      el("fieldset", {}, el("legend", {}, "Ritmo", el("small", { textContent: "minutos de foco / de descanso" })),
        el("div", { className: "ritmos" }, ...ritmos.map((r) => r.linha), outro.linha), tempos),
      el("fieldset", {}, el("legend", { textContent: "Quando o foco acabar" }), avisar.linha, obrigar.linha),
      el("fieldset", {}, el("legend", { textContent: "Descanso longo" }),
        el("label", { className: "chave" },
          el("span", { textContent: "De vez em quando, descansar por mais tempo" }), temLongo),
        camposDoLongo),
    ),
  );

  function numero(nome: "foco" | "descanso" | "longo" | "cada", min: number, max: number) {
    const campo = el("input", { type: "number", min: `${min}`, max: `${max}`, step: "1", required: true });
    campo.onchange = () => {
      const valor = Math.round(campo.valueAsNumber);
      if (!retrato) return;
      // Fora dos limites, vai para o mais próximo. Vazio, volta ao que era.
      const certo = Number.isNaN(valor) ? retrato.ajustes[nome] : Math.min(max, Math.max(min, valor));
      campo.value = `${certo}`;
      ajustar({ [nome]: certo });
    };
    return campo;
  }

  function ajustar(novos: Partial<Ajustes>) {
    if (retrato) void pedir({ ajustar: { ...retrato.ajustes, ...novos } });
  }

  async function pedir(acao: Acao) {
    await receber(invoke<Retrato>("pomodoro_pedir", { acao }));
  }

  async function receber(resposta: Promise<Retrato>) {
    try {
      retrato = await resposta;
    } catch {
      retrato = undefined;
      detalhe.textContent = "Não consegui falar com o Pingo. Feche esta janela e abra de novo.";
    }
    if (!saiu) mostrar();
  }

  function mostrar() {
    clearTimeout(relogio);
    if (!retrato) return;
    const { fase: agora, ajustes: a, pausado, segurando, resta, total } = retrato;
    const ligado = agora !== "desligado";
    const segundos = Math.ceil(resta / 1000);
    tempo.textContent = `${Math.floor(segundos / 60)}:${String(segundos % 60).padStart(2, "0")}`;
    luz.style.width = `${(resta / total) * 100}%`;
    onde.firstElementChild!.classList.toggle("ligado", ligado && !pausado);
    pousar(agora === "foco" ? "digitar" : "sentado");

    const [nome, explicacao] = palavras(retrato);
    // Só mexe no texto se ele mudou, para o leitor de tela não repetir a cada segundo.
    if (fase.textContent !== nome) fase.textContent = nome;
    if (detalhe.textContent !== explicacao) detalhe.textContent = explicacao;

    const chamando = agora === "chamando";
    botao(principal, !ligado ? ["Ligar", "ligar"]
      : chamando ? ["Descansar", "pular"]
      : pausado ? ["Continuar", "continuar"]
      : ["Pausar", "pausar"]);
    // Com a tela coberta não há pausa.
    principal.hidden = agora === "descanso" && a.jeito === "obrigar";
    botao(segundo, chamando ? ["Mais 5 min", "adiar"]
      : agora === "descanso" ? ["Voltar ao foco", "pular"]
      : ["Descansar agora", "pular"]);
    segundo.hidden = !ligado || segurando;
    outros.hidden = !ligado;
    const focos = retrato.focosHoje;
    hoje.hidden = focos === 0;
    hoje.textContent = `Hoje: ${focos === 1 ? "1 foco" : `${focos} focos`}, ${duracao(retrato.minutosHoje)}.`;

    const pronto = RITMOS.findIndex(([f, d]) => f === a.foco && d === a.descanso);
    ritmos.forEach((r, i) => (r.radio.checked = !doMeuJeito && i === pronto));
    outro.radio.checked = doMeuJeito || pronto < 0;
    tempos.hidden = !outro.radio.checked;
    temLongo.checked = a.descanso_longo;
    camposDoLongo.hidden = !a.descanso_longo;
    avisar.radio.checked = a.jeito === "avisar";
    obrigar.radio.checked = a.jeito === "obrigar";
    for (const [campo, valor] of [[foco, a.foco], [descanso, a.descanso], [longo, a.longo], [cada, a.cada]] as const) {
      // Quem está digitando não perde o que digitou.
      if (campo !== document.activeElement) campo.value = `${valor}`;
    }
    // Volta quando o segundo virar. O menu e o balão também mudam o estado.
    if (!document.hidden) relogio = window.setTimeout(consultar, (ligado && !pausado && resta % 1000) || 1000);
  }

  function botao(qual: HTMLButtonElement, [texto, acao]: [string, Acao]) {
    if (qual.textContent !== texto) qual.textContent = texto;
    qual.onclick = () => pedir(acao);
  }

  let pose: keyof typeof POSES | undefined;
  function pousar(nova: keyof typeof POSES) {
    if (pose === nova) return;
    pose = nova;
    const p = POSES[nova];
    pingo.dataset.pose = nova;
    pingo.style.width = `${p.l}px`;
    pingo.style.height = `${p.a}px`;
    pingo.style.backgroundSize = `${p.l * p.colunas}px auto`;
    pingo.style.left = `calc(50% - ${p.x}px)`;
    pingo.style.bottom = `${p.chao - p.a}px`;
    animar();
  }

  const calmo = matchMedia("(prefers-reduced-motion: reduce)");
  function animar() {
    clearInterval(animacao);
    const quadro = () => {
      if (!pose) return;
      const p = POSES[pose];
      const n = calmo.matches ? 0 : Math.floor((performance.now() / 1000) * p.fps) % p.quadros;
      pingo.style.backgroundPosition = `${-(n % p.colunas) * p.l}px ${-Math.floor(n / p.colunas) * p.a}px`;
    };
    quadro();
    if (!calmo.matches && !document.hidden) animacao = window.setInterval(quadro, QUADRO_MS);
  }

  const consultar = () => receber(invoke<Retrato>("pomodoro"));
  // Com a janela minimizada, nada anda.
  const visibilidade = () => {
    animar();
    if (!document.hidden) void consultar();
  };
  document.addEventListener("visibilitychange", visibilidade);
  calmo.addEventListener("change", animar);
  void consultar();

  return () => {
    saiu = true;
    clearTimeout(relogio);
    clearInterval(animacao);
    document.removeEventListener("visibilitychange", visibilidade);
    calmo.removeEventListener("change", animar);
  };
}

function duracao(total: number): string {
  const horas = Math.floor(total / 60);
  return horas === 0 ? minutos(total) : `${horas} h ${total % 60 ? `${total % 60} min` : ""}`.trim();
}

/** O que está acontecendo e o que vem depois. */
function palavras(r: Retrato): [string, string] {
  const a = r.ajustes;
  if (r.pausado) return ["Pausado", "O tempo espera por você."];
  if (r.segurando) return ["Esperando a tela cheia", "O descanso começa quando você sair dela."];
  switch (r.fase) {
    case "desligado": {
      const eu = a.jeito === "obrigar" ? "eu cubro a tela" : "eu aviso";
      return ["Desligado", `Você foca por ${minutos(a.foco)}, ${eu}, e você descansa por ${a.descanso}.`];
    }
    case "foco": {
      const vemLongo = a.descanso_longo && r.seguidos + 1 >= a.cada;
      return ["Foco", vemLongo
        ? `Depois, um descanso longo de ${minutos(a.longo)}.`
        : `Depois, ${minutos(a.descanso)} de descanso.`];
    }
    case "chamando":
      return ["Hora de descansar", `Você focou por ${minutos(a.foco)}.`];
    case "descanso":
      return [r.longo ? "Descanso longo" : "Descanso", `Depois, mais ${minutos(a.foco)} de foco.`];
  }
}
