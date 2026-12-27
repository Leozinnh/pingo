/** O alto do painel: o Pingo em pé na linha de luz, com um balão. Cada aba tem a sua pose e as suas falas. */
import acenando from "./imagens/acenando.webp";
import cafe from "./imagens/cafe.webp";
import hacker from "./imagens/hacker.webp";
import lupa from "./imagens/lupa.webp";
import magica from "./imagens/magica.webp";
import notebook from "./imagens/notebook.webp";
import pizza from "./imagens/pizza.webp";

const palco = document.querySelector<HTMLElement>("#palco")!;
const fala = document.querySelector<HTMLElement>("#fala")!;
const pingo = document.querySelector<HTMLImageElement>("#pingo")!;

/** Pomodoro e Conversa não estão aqui: lá o Pingo já tem uma cena só dele. */
const CENAS: Record<string, { pose: string; falas: string[] }> = {
  tarefas: {
    pose: acenando,
    falas: ["Comece pela mais chata. O resto do dia fica fácil.", "Uma de cada vez. Eu conto.", "Se der em dois minutos, faz agora."],
  },
  agenda: { pose: cafe, falas: ["Pode esquecer sem culpa: eu aviso antes.", "Marca aí, que eu lembro.", "Tem hora marcada? Escreve do seu jeito."] },
  compras: { pose: pizza, falas: ["Pizza é item essencial.", "Nunca vá ao mercado com fome.", "Falta café? Sempre falta café."] },
  desejos: { pose: magica, falas: ["Quer mesmo ou é só promoção?", "Eu não faço aparecer, mas anoto.", "Anota hoje, decide semana que vem."] },
  notas: { pose: notebook, falas: ["Escreve aí antes que fuja.", "Ideia boa não espera. Anota.", "Cabe código também."] },
  pc: { pose: lupa, falas: ["Deixa eu ver o que tem aqui dentro.", "Está tudo em ordem por aqui."] },
  dev: { pose: hacker, falas: ["Na minha máquina funciona.", "Já deu git pull hoje?", "Não é bug, é surpresa."] },
};

/** A fala muda de um dia para o outro, e não a cada clique. */
const doDia = (falas: string[]) => falas[Math.floor(Date.now() / 86_400_000) % falas.length]!;

export function entrarEmCena(aba: string) {
  const cena = CENAS[aba];
  palco.hidden = !cena;
  if (!cena) return;
  falar(doDia(cena.falas));
  pingo.srcset = `${cena.pose} 2x`;
  // Ele chega com um pulinho: ler uma medida faz o navegador recomeçar a animação.
  pingo.classList.remove("chegou");
  void pingo.offsetWidth;
  pingo.classList.add("chegou");
}

/** Troca o que o Pingo diz nesta aba, quando há algo melhor do que a fala do dia. */
export function falar(texto: string) {
  if (fala.textContent !== texto) fala.textContent = texto;
}
