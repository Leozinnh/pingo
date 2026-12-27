import { invoke } from "@tauri-apps/api/core";
import { avisar } from "../avisos";
import { botaoDeIcone, el, icone } from "../dom";
import { MESES } from "../listas/leitura";
import { falar } from "../palco";
import "./pc.css";

export const titulo = "PC";

/** Os mesmos de `copiados.rs`, `sites.rs`, `espaco.rs` e `epoca.rs`, em `src-tauri/src`. */
interface Copiados {
  ligado: boolean;
  itens: { id: number; texto: string; quando: number }[];
  ignorados: number;
}
interface Site {
  endereco: string;
  nome: string;
  situacao: "esperando" | "no-ar" | "duvida" | "fora" | "sem-internet";
  detalhe: string;
  foraDesde: number | null;
  visto: number | null;
}
interface Disco { raiz: string; total: number; livre: number }
interface ItemDoDisco { nome: string; bytes: number; pasta: boolean; abre: boolean }
interface Espaco {
  medindo: boolean;
  arquivos: number;
  bytes: number;
  fechadas: number;
  segundos: number;
  raiz: string;
  pasta: { caminho: string; bytes: number; itens: ItemDoDisco[]; resto: number } | null;
}
type Roupa = "auto" | "nenhuma" | "natal" | "ano-novo" | "carnaval" | "pascoa" | "junina" | "programador" | "halloween" | "aniversario";
interface Epoca { roupa: Roupa; aniversario: { dia: number; mes: number } | null; vestindo: Roupa }

const PASSO = 2000;
const numero = new Intl.NumberFormat("pt-BR");
const relogio = new Intl.DateTimeFormat("pt-BR", { hour: "2-digit", minute: "2-digit" });
const comDia = new Intl.DateTimeFormat("pt-BR", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });

function tamanho(bytes: number): string {
  const [valor, medida] = bytes >= 2 ** 40 ? [bytes / 2 ** 40, "TB"] : bytes >= 2 ** 30 ? [bytes / 2 ** 30, "GB"] : [bytes / 2 ** 20, "MB"];
  return `${valor.toLocaleString("pt-BR", { maximumFractionDigits: valor < 10 && medida !== "MB" ? 1 : 0 })} ${medida}`;
}

/** Uma parte da aba, que só se redesenha quando o que ela mostra muda. */
function parte<T>(desenhar: (dados: T) => void) {
  let antes = "";
  return (dados: T) => {
    const agora = JSON.stringify(dados);
    if (agora === antes) return;
    antes = agora;
    desenhar(dados);
  };
}

export function montar(onde: HTMLElement): () => void {
  let saiu = false;
  const secoes = [montarEspaco(), montarCopiados(), montarSites(), montarRoupa()];
  onde.append(el("div", { className: "pc" }, ...secoes.map((s) => s.tela)));

  async function olhar() {
    if (saiu || document.hidden) return;
    await Promise.allSettled(secoes.map((s) => s.olhar()));
  }
  void olhar();
  const vez = setInterval(olhar, PASSO);
  document.addEventListener("visibilitychange", olhar);
  return () => {
    saiu = true;
    clearInterval(vez);
    document.removeEventListener("visibilitychange", olhar);
  };
}

const problema = () => el("p", { className: "problema", role: "alert", hidden: true });
function reclamar(onde: HTMLElement, texto: string | null) {
  onde.hidden = texto === null;
  onde.textContent = texto ?? "";
}

function montarCopiados() {
  const ligado = el("input", { type: "checkbox", role: "switch", id: "copiados-ligado" });
  const lista = el("ul", { className: "copiados" });
  const dica = el("p", { className: "dica" });
  const limpar = el("button", { type: "button", className: "perigo", textContent: "Esquecer tudo" });
  const erro = problema();

  const mostrar = parte<Copiados>(({ ligado: sim, itens, ignorados }) => {
    ligado.checked = sim;
    lista.replaceChildren(...itens.map((item) =>
      el("li", {},
        el("button", {
          type: "button",
          className: "texto",
          title: "Copiar de novo",
          textContent: item.texto.trim().slice(0, 300),
          onclick: () => void usar(item.id),
        }),
        el("time", { textContent: relogio.format(item.quando) }),
        botaoDeIcone("fechar", "Esquecer este", () => void pedir("copiados_esquecer", { id: item.id })))));
    lista.hidden = !itens.length;
    limpar.hidden = !itens.length;
    const fora = ignorados && `${ignorados === 1 ? "Um texto parecia" : `${ignorados} textos pareciam`} senha, e não ${ignorados === 1 ? "guardei" : "os guardei"}.`;
    dica.textContent = !sim
      ? "Guardo os 20 últimos na memória, só enquanto estou aberto. O que parece senha fica de fora."
      : [!itens.length && "Copie um texto em qualquer programa e ele aparece aqui.", fora].filter(Boolean).join(" ");
    dica.hidden = !dica.textContent;
  });

  async function pedir(comando: string, dados?: Record<string, unknown>) {
    try {
      mostrar(await invoke<Copiados>(comando, dados));
      reclamar(erro, null);
    } catch (motivo) {
      ligado.checked = !ligado.checked;
      reclamar(erro, String(motivo));
    }
  }
  async function usar(id: number) {
    try {
      await invoke("copiados_usar", { id });
      avisar("Copiado. Agora é só colar.");
    } catch (motivo) {
      avisar(String(motivo));
    }
  }
  ligado.onchange = () => void pedir("copiados_ligar", { ligado: ligado.checked });
  limpar.onclick = () => void pedir("copiados_esquecer", { id: null });

  return {
    tela: el("section", {},
      el("label", { className: "chave" },
        el("span", {}, el("h2", { textContent: "Copiados recentes" }), el("small", { textContent: "Para colar de novo algo que você já copiou" })),
        ligado),
      erro, lista, dica, limpar),
    olhar: async () => mostrar(await invoke<Copiados>("copiados")),
  };
}

function montarSites() {
  const lista = el("ul", { className: "sites" });
  const campo = el("input", { type: "text", inputMode: "url", placeholder: "meusite.com.br", maxLength: 300, spellcheck: false, autocomplete: "off", ariaLabel: "Endereço do site" });
  const formulario = el("form", {}, campo, el("button", { type: "submit", className: "principal", textContent: "Vigiar" }));
  const conferir = el("button", { type: "button", textContent: "Conferir agora" });
  const dica = el("p", { className: "dica" });
  const erro = problema();

  const mostrar = parte<Site[]>((sites) => {
    lista.replaceChildren(...sites.map((s) => {
      const quando = s.situacao === "fora" && s.foraDesde ? ` desde ${comDia.format(s.foraDesde)}` : "";
      const nomes = { "esperando": "Conferindo…", "no-ar": "No ar", "duvida": "Não respondeu, vou tentar de novo", "fora": "Fora do ar", "sem-internet": "Sem internet para conferir" };
      const linha = el("li", {},
        el("span", { className: "luzinha", ariaHidden: "true" }),
        el("span", { className: "quem" },
          el("strong", { textContent: s.nome, title: s.endereco }),
          el("small", { textContent: nomes[s.situacao] + quando + (s.detalhe && s.situacao !== "no-ar" ? `: ${s.detalhe}` : "") })),
        s.visto !== null && el("time", { textContent: relogio.format(s.visto), title: "Conferido pela última vez" }),
        botaoDeIcone("fechar", `Parar de vigiar ${s.nome}`, () => void pedir("sites_tirar", { endereco: s.endereco })));
      linha.dataset.situacao = s.situacao;
      return linha;
    }));
    lista.hidden = conferir.hidden = !sites.length;
    dica.textContent = sites.length
      ? "Confiro a cada 5 minutos e aviso se um cair e quando ele voltar."
      : "Aviso quando o site cair e quando ele voltar.";
  });

  async function pedir(comando: string, dados?: Record<string, unknown>): Promise<boolean> {
    try {
      mostrar(await invoke<Site[]>(comando, dados));
      reclamar(erro, null);
      return true;
    } catch (motivo) {
      reclamar(erro, String(motivo));
      return false;
    }
  }
  formulario.onsubmit = async (e) => {
    e.preventDefault();
    if (!campo.value.trim()) return campo.focus();
    if (await pedir("sites_juntar", { endereco: campo.value })) campo.value = "";
    campo.focus();
  };
  conferir.onclick = () => void pedir("sites_conferir");

  return {
    tela: el("section", {}, el("h2", { textContent: "Vigia de sites" }), lista, formulario, erro, dica, conferir),
    olhar: async () => mostrar(await invoke<Site[]>("sites")),
  };
}

/** O Windows começa a sofrer com menos de 10% livres. */
const nivel = ({ livre, total }: Disco) => (livre / total < 0.1 ? "cheio" : livre / total < 0.2 ? "quase" : "folgado");

function montarEspaco() {
  let caminho: string | null = null;
  const discos = el("div", { className: "discos" });
  const resultado = el("div", { className: "resultado", ariaLive: "polite" });
  const erro = problema();

  const mostrarDiscos = parte<Disco[]>((todos) => {
    discos.replaceChildren(...todos.map((d) => {
      const barra = el("span", { className: "barra" });
      barra.style.setProperty("--cheio", String(1 - d.livre / d.total));
      const cartao = el("button", { type: "button", className: "disco", onclick: () => void medir(d.raiz) },
        el("strong", { textContent: `Disco ${d.raiz.slice(0, 2)}` }),
        el("small", { textContent: `${tamanho(d.livre)} livres de ${tamanho(d.total)}` }),
        barra);
      cartao.dataset.nivel = nivel(d);
      return cartao;
    }));
    const pior = todos.filter((d) => nivel(d) === "cheio").sort((a, b) => a.livre / a.total - b.livre / b.total)[0];
    if (pior) falar(`O disco ${pior.raiz.slice(0, 2)} está quase cheio. Clique nele e eu mostro o que pesa.`);
  });

  const mostrar = parte<Espaco>((e) => {
    const { pasta } = e;
    if (e.medindo) {
      return resultado.replaceChildren(
        el("p", { className: "medindo" }, `Somando ${e.raiz.slice(0, 2)} `, el("strong", { textContent: tamanho(e.bytes) }), ` em ${numero.format(e.arquivos)} arquivos`),
        el("button", { type: "button", textContent: "Parar", onclick: () => void fazer("espaco_parar") }));
    }
    if (!pasta) return resultado.replaceChildren(el("p", { className: "dica", textContent: "Clique em um disco para ver as maiores pastas. Eu só olho: não apago nada." }));
    const raiz = pasta.caminho === e.raiz;
    const maior = pasta.itens[0]?.bytes || 1;
    resultado.replaceChildren(
      el("div", { className: "onde" },
        !raiz && botaoDeIcone("voltar", "Voltar uma pasta", () => entrar(acima(pasta.caminho, e.raiz))),
        el("strong", { textContent: pasta.caminho, title: pasta.caminho }),
        el("span", { textContent: tamanho(pasta.bytes) }),
        botaoDeIcone("abrir", "Abrir no Explorador de Arquivos", () => void abrir(pasta.caminho))),
      el("ul", {}, ...pasta.itens.map((item) => {
        const inteiro = `${pasta.caminho.replace(/\\$/, "")}\\${item.nome}`;
        const barra = el("span", { className: "barra" });
        barra.style.setProperty("--cheio", String(item.bytes / maior));
        return el("li", {},
          el("button", {
            type: "button",
            className: "item",
            title: item.abre ? "Ver o que há dentro" : "Mostrar no Explorador de Arquivos",
            onclick: () => (item.abre ? entrar(inteiro) : void abrir(inteiro)),
          },
          el("span", { className: "nome", textContent: item.nome }),
          el("span", { className: "peso", textContent: tamanho(item.bytes) }),
          item.abre ? icone("seta") : el("span", { className: "icone" }),
          barra));
      })),
      el("p", { className: "dica", textContent: [
        pasta.resto >= 2 ** 20 && `Mais ${tamanho(pasta.resto)} em itens menores.`,
        raiz && e.fechadas > 0 && `O Windows não me deixou ver ${numero.format(e.fechadas)} ${e.fechadas === 1 ? "pasta" : "pastas"}.`,
      ].filter(Boolean).join(" ") }));
  });

  function entrar(para: string) {
    caminho = para;
    void olhar();
  }
  async function fazer(comando: string, dados?: Record<string, unknown>) {
    try {
      await invoke(comando, dados);
      reclamar(erro, null);
    } catch (motivo) {
      reclamar(erro, String(motivo));
    }
    await olhar();
  }
  const abrir = (qual: string) => fazer("espaco_abrir", { caminho: qual });
  function medir(raiz: string) {
    caminho = null;
    return fazer("espaco_medir", { raiz });
  }
  async function olhar() {
    const [todos, e] = await Promise.all([invoke<Disco[]>("espaco_discos"), invoke<Espaco>("espaco", { caminho })]);
    mostrarDiscos(todos);
    mostrar(e);
  }

  return { tela: el("section", { className: "espaco" }, el("h2", { textContent: "O que ocupa espaço" }), discos, erro, resultado), olhar };
}

function acima(caminho: string, raiz: string): string {
  const pai = caminho.slice(0, caminho.lastIndexOf("\\"));
  return pai.length < raiz.length ? raiz : pai;
}

function montarRoupa() {
  const nomes: [Roupa, string][] = [
    ["auto", "Conforme a época"],
    ["ano-novo", "Ano Novo"], ["carnaval", "Carnaval"], ["pascoa", "Páscoa"], ["junina", "Festa junina"],
    ["programador", "Dia do Programador"], ["halloween", "Halloween"], ["natal", "Natal"],
    ["aniversario", "Aniversário"], ["nenhuma", "Nenhuma"],
  ];
  const opcoes = nomes.map(([roupa, nome]) =>
    el("label", {}, el("input", { type: "radio", name: "roupa", value: roupa, onchange: () => void pedir("epoca_vestir", { roupa }) }), el("span", { textContent: nome })));
  const dia = el("select", { ariaLabel: "Dia do seu aniversário" },
    el("option", { value: "", textContent: "Dia" }),
    ...Array.from({ length: 31 }, (_, i) => el("option", { value: String(i + 1), textContent: String(i + 1) })));
  const mes = el("select", { ariaLabel: "Mês do seu aniversário" },
    el("option", { value: "", textContent: "Mês" }),
    ...MESES.map((nome, i) => el("option", { value: String(i + 1), textContent: nome })));
  const esquecer = botaoDeIcone("fechar", "Esquecer meu aniversário", () => void pedir("epoca_aniversario", { quando: null }));
  const erro = problema();

  const mostrar = parte<Epoca>(({ roupa, aniversario }) => {
    opcoes.forEach((o) => {
      const botao = o.querySelector("input")!;
      botao.checked = botao.value === roupa;
    });
    dia.value = String(aniversario?.dia ?? "");
    mes.value = String(aniversario?.mes ?? "");
    esquecer.hidden = !aniversario;
  });
  async function pedir(comando: string, dados: Record<string, unknown>) {
    try {
      mostrar(await invoke<Epoca>(comando, dados));
      reclamar(erro, null);
    } catch (motivo) {
      reclamar(erro, String(motivo));
    }
  }
  dia.onchange = mes.onchange = () => {
    if (dia.value && mes.value) void pedir("epoca_aniversario", { quando: { dia: Number(dia.value), mes: Number(mes.value) } });
  };

  return {
    tela: el("section", {},
      el("h2", { textContent: "Roupa do Pingo" }),
      el("div", { className: "roupas", role: "radiogroup", ariaLabel: "Roupa do Pingo" }, ...opcoes),
      el("p", { className: "dica", textContent: "Sozinho, ele segue o calendário: gorro de Natal em dezembro e cartola de Ano Novo na virada, fantasia no Carnaval, orelhas de coelho na Páscoa, chapéu de palha em junho, capa no Dia do Programador, abóbora no Halloween e chapéu de festa no seu aniversário." }),
      el("div", { className: "aniversario" }, el("span", { textContent: "Meu aniversário" }), dia, mes, esquecer),
      erro),
    olhar: async () => mostrar(await invoke<Epoca>("epoca")),
  };
}
