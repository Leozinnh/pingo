import { invoke } from "@tauri-apps/api/core";
import { avisar } from "../avisos";
import { botaoDeIcone, el, icone } from "../dom";
import type { Comando } from "../listas/comando";
import type { Surto } from "../listas/dev";
import { falar } from "../palco";
import "./pc.css";
import "./dev.css";

export const titulo = "Dev";

/** O mesmo de `src-tauri/src/dev`. O token e a senha nunca vêm para cá. */
interface Retrato {
  ajustes: Record<Vigia, boolean>;
  projetos: Projeto[];
  github: { ligado: boolean; login: string | null; revisar: Aberto[]; quebrados: Aberto[]; semCi: boolean; problema: string | null };
  visita: {
    entrou: boolean;
    nome: string;
    servidor: string;
    amigos: Amigo[];
    recentes: { nome: string; recado: string; quando: number }[];
    problema: string | null;
  };
}
type Vigia = "terminou" | "sexta" | "surtos" | "commits" | "segredos" | "github" | "visita";
interface Projeto { pasta: string; nome: string; ramo: string; arquivos: number; semPush: number }
interface Aberto { titulo: string; onde: string; url: string }
interface Amigo { id: string; nome: string }

/** Olhar os projetos custa um `git` para cada um: por isso é de vez em quando. */
const PASSO = 20_000;
const RECADO = 140;
const CRIAR_TOKEN = "https://github.com/settings/personal-access-tokens/new";
const comDia = new Intl.DateTimeFormat("pt-BR", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });

const VIGIAS: [Vigia, string, string][] = [
  ["terminou", "Terminou!", "Aviso quando um build, teste ou instalação demorada acaba, e se deu certo"],
  ["commits", "Commit esquecido", "Lembro do que ficou sem commit ou sem push"],
  ["segredos", "Chave à mostra", "Aviso se uma senha ou chave de API for entrar em um commit"],
  ["sexta", "Pânico na sexta", "Entro em pânico com deploy ou PR na sexta-feira. Não impeço nada"],
  ["surtos", "Surtos em tela cheia", "Faço um escândalo com force push, conflito, erro repetido e outros dramas"],
  ["github", "Vigia do GitHub", "Aviso quando pedem a sua revisão ou o CI quebra. Precisa do token, mais abaixo"],
  ["visita", "Visitas", "Deixo o Pingo de um amigo aparecer aqui com um recado"],
];
const ATALHOS: [string, Comando][] = [
  ["Resumo para a daily", "daily"],
  ["Explicar o erro copiado", "erro"],
  ["O que falta commitar", "commits"],
  ["Posso fazer deploy?", "deploy"],
];
const surtar = (nome: string, qual: Surto): [string, Comando] => [nome, { surto: { qual } }];
/** Os shows em tela cheia, para ver sem precisar que nada dê errado. */
const SURTOS: [string, Comando][] = [
  ["Deploy na sexta", "sexta"],
  surtar("Force push na main", "forca"),
  surtar("Conflito", "conflito"),
  surtar("De novo?!", "de_novo"),
  surtar("Funcionou!!!", "compilou"),
  surtar("Tem senha aí!", "segredo"),
  surtar("Vai dormir!", "madrugada"),
  surtar("Baixou a internet", "internet"),
  surtar("Sextou!", "sextou"),
];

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

const problema = () => el("p", { className: "problema", role: "alert", hidden: true });
function reclamar(onde: HTMLElement, texto: string | null) {
  onde.hidden = texto === null;
  onde.textContent = texto ?? "";
}
const plural = (n: number, um: string, varios: string) => `${n} ${n === 1 ? um : varios}`;

/** O primeiro clique pergunta, o segundo faz. Quem desiste é só esperar. */
function emDoisCliques(botao: HTMLButtonElement, pergunta: string, fazer: () => void) {
  const [antes, rotulo] = [[...botao.childNodes], botao.ariaLabel];
  let espera = 0;
  const voltar = () => {
    clearTimeout(espera);
    espera = 0;
    botao.classList.remove("certeza");
    botao.ariaLabel = rotulo;
    botao.replaceChildren(...antes);
  };
  botao.onblur = voltar;
  botao.onclick = () => {
    if (espera) {
      voltar();
      return fazer();
    }
    botao.classList.add("certeza");
    botao.ariaLabel = null;
    botao.textContent = pergunta;
    espera = setTimeout(voltar, 5000);
  };
  return botao;
}

/** O que cada parte da aba usa para pedir algo ao programa. */
interface Casa {
  /** Faz o pedido e atualiza a aba. O motivo de não dar certo aparece em `erro`. */
  pedir<T>(erro: HTMLElement, comando: string, dados?: Record<string, unknown>): Promise<{ veio: T } | null>;
}

export function montar(onde: HTMLElement): () => void {
  let saiu = false;
  /** Uma resposta velha não pode passar por cima de uma nova. */
  let vez = 0;
  const falhou = problema();
  const casa: Casa = {
    async pedir<T>(erro: HTMLElement, comando: string, dados?: Record<string, unknown>) {
      reclamar(erro, null);
      try {
        const veio = await invoke<T>(comando, dados);
        await olhar();
        return saiu ? null : { veio };
      } catch (motivo) {
        if (!saiu) reclamar(erro, String(motivo));
        return null;
      }
    },
  };
  const atalhos = montarAtalhos(casa);
  const partes = [atalhos, montarVigias(casa), montarProjetos(casa), montarGithub(casa), montarVisita(casa)];
  onde.append(el("div", { className: "pc dev" }, falhou, ...partes.map((p) => p.tela), atalhos.ensaio));

  async function olhar() {
    if (saiu || document.hidden) return;
    const minha = ++vez;
    try {
      const retrato = await invoke<Retrato>("dev");
      if (saiu || minha !== vez) return;
      reclamar(falhou, null);
      partes.forEach((p) => p.mostrar(retrato));
    } catch (motivo) {
      if (!saiu && minha === vez) reclamar(falhou, String(motivo));
    }
  }
  void olhar();
  const relogio = setInterval(olhar, PASSO);
  document.addEventListener("visibilitychange", olhar);
  return () => {
    saiu = true;
    clearInterval(relogio);
    document.removeEventListener("visibilitychange", olhar);
    // Nenhum segredo digitado fica para trás.
    onde.querySelectorAll<HTMLInputElement>("input[type=password]").forEach((campo) => (campo.value = ""));
  };
}

function montarAtalhos({ pedir }: Casa) {
  const erro = problema();
  const mandar = (comando: Comando) => void pedir(erro, "dev_comando", { comando });
  const botoes = (quais: [string, Comando][]) =>
    el("div", { className: "pedidos" }, ...quais.map(([nome, comando]) =>
      el("button", { type: "button", textContent: nome, onclick: () => mandar(comando) })));
  const campo = el("input", { type: "text", inputMode: "numeric", placeholder: "3000", maxLength: 5, ariaLabel: "Número da porta", autocomplete: "off" });
  const formulario = el("form", { className: "porta" },
    el("span", { textContent: "Quem está na porta" }), campo, el("button", { type: "submit", textContent: "Ver" }));
  formulario.onsubmit = (e) => {
    e.preventDefault();
    const numero = Number(campo.value.trim());
    if (Number.isInteger(numero) && numero >= 1 && numero <= 65535) return mandar({ porta: { numero } });
    reclamar(erro, "A porta é um número de 1 a 65535.");
    campo.focus();
  };
  return {
    tela: el("section", {},
      el("h2", { textContent: "Me peça" }),
      botoes(ATALHOS),
      formulario,
      erro,
      el("p", { className: "dica", textContent: "Respondo no meu balão. Também dá para pedir por voz: “ei Pingo, quem está na porta 3000?”" })),
    // Fica no fim da aba: é brincadeira, e não trabalho.
    ensaio: el("section", {},
      el("h2", { textContent: "Ensaiar um surto" }),
      el("p", { className: "dica", textContent: "Toma a tela toda por uns 10 segundos. Uma tecla ou um clique encerra. Por voz: “ei Pingo, surta!”" }),
      botoes(SURTOS)),
    mostrar: (_: Retrato) => {},
  };
}

function montarVigias({ pedir }: Casa) {
  const erro = problema();
  const chaves = VIGIAS.map(([nome, chamado, frase]) => {
    const ligado = el("input", { type: "checkbox", role: "switch", disabled: true });
    ligado.onchange = async () => {
      const quer = ligado.checked;
      if (!(await pedir(erro, "dev_ajustar", { nome, ligado: quer }))) ligado.checked = !quer;
    };
    const linha = el("label", { className: "chave" },
      el("span", {}, el("strong", { textContent: chamado }), el("small", { textContent: frase })), ligado);
    return { nome, ligado, linha };
  });
  return {
    tela: el("section", {}, el("h2", { textContent: "De olho para você" }), el("div", { className: "vigias" }, ...chaves.map((c) => c.linha)), erro),
    mostrar({ ajustes }: Retrato) {
      for (const { nome, ligado } of chaves) {
        ligado.checked = ajustes[nome];
        ligado.disabled = false;
      }
    },
  };
}

function montarProjetos({ pedir }: Casa) {
  const erro = problema();
  const lista = el("ul", { className: "itens" });
  const vazio = el("p", { className: "dica", textContent: "Procurando os seus projetos…" });
  const campo = el("input", { type: "text", placeholder: "C:\\projetos\\meu-site", ariaLabel: "Pasta do projeto", autocomplete: "off", spellcheck: false });
  const formulario = el("form", {}, campo, el("button", { type: "submit", textContent: "Juntar pasta" }));

  formulario.onsubmit = async (e) => {
    e.preventDefault();
    const pasta = campo.value.trim();
    if (!pasta) return campo.focus();
    if (await pedir(erro, "dev_pasta_juntar", { pasta })) campo.value = "";
  };
  async function tirar({ pasta, nome }: Projeto) {
    if (!(await pedir(erro, "dev_pasta_tirar", { pasta }))) return;
    avisar(`Não olho mais ${nome}. A pasta continua no lugar.`, { nome: "Desfazer", fazer: () => void pedir(erro, "dev_pasta_juntar", { pasta }) });
  }
  const mostrar = parte<Projeto[]>((projetos) => {
    const parados = projetos.filter((p) => p.arquivos > 0 || p.semPush > 0);
    if (parados.length === 1) falar(`Ficou coisa sem guardar em ${parados[0]!.nome}. Bora commitar?`);
    else if (parados.length > 1) falar(`${parados.length} projetos com coisa sem guardar. Bora commitar?`);
    vazio.hidden = projetos.length > 0;
    vazio.textContent = "Ainda não achei nenhum projeto com git. Junte a pasta de um aqui embaixo.";
    lista.hidden = projetos.length === 0;
    lista.replaceChildren(...projetos.map((projeto) => {
      const { pasta, nome, ramo, arquivos, semPush } = projeto;
      const falta = [
        arquivos > 0 && `${plural(arquivos, "arquivo", "arquivos")} sem commit`,
        semPush > 0 && `${plural(semPush, "commit", "commits")} sem push`,
      ].filter(Boolean).join(" e ");
      const linha = el("li", { title: pasta },
        el("span", { className: "luzinha", ariaHidden: "true" }),
        el("span", { className: "quem" }, el("strong", { textContent: nome }), " ", el("span", { className: "ramo", textContent: ramo }),
          el("small", { textContent: falta || "Tudo guardado" })),
        botaoDeIcone("fechar", `Não olhar mais ${nome}`, () => void tirar(projeto)));
      linha.dataset.situacao = falta ? "falta" : "certo";
      return linha;
    }));
  });
  return {
    tela: el("section", {}, el("h2", { textContent: "Projetos" }), vazio, lista, formulario, erro),
    mostrar: (r: Retrato) => mostrar(r.projetos),
  };
}

function montarGithub({ pedir }: Casa) {
  const erro = problema();
  const abrir = (url: string) => void pedir(erro, "dev_abrir", { url });
  const campo = el("input", { type: "password", placeholder: "github_pat_…", ariaLabel: "Token do GitHub", autocomplete: "off", spellcheck: false, maxLength: 300 });
  const guardar = el("button", { type: "submit", className: "principal", textContent: "Ligar" });
  const formulario = el("form", {}, campo, guardar);
  const comoCriar = el("details", {},
    el("summary", { textContent: "Como criar o token" }),
    el("ol", {},
      el("li", {}, "Abra a página ", el("button", { type: "button", className: "ligacao", textContent: "novo token fine-grained", onclick: () => abrir(CRIAR_TOKEN) }), " do GitHub."),
      el("li", { textContent: "Escolha uma validade e os repositórios que eu posso olhar." }),
      el("li", {}, "Em Repository permissions, marque ", el("strong", { textContent: "Read-only" }), " em Pull requests, Commit statuses e Contents. Metadata já vem marcada."),
      el("li", { textContent: "Gere, copie e cole aqui. Com essas permissões eu só leio, não mudo nada." })));
  const desligado = el("div", { className: "bloco" },
    el("p", { className: "dica", textContent: "Com um token só de leitura, eu aviso quando pedem a sua revisão e quando o CI quebra. Ele fica trancado neste computador e não volta para esta tela." }),
    formulario, comoCriar);

  const quem = el("p", { className: "quem" });
  const apagar = emDoisCliques(el("button", { type: "button", className: "perigo", textContent: "Apagar token" }), "Apagar mesmo?",
    async () => {
      if (await pedir(erro, "dev_github", { token: "" })) avisar("Token apagado deste computador.");
    });
  const aviso = el("p", { className: "problema", role: "status" });
  const semCi = el("p", { className: "atencao", textContent: "Este token não me deixa ver o CI de todos os repositórios. Para isso ele precisa ler Commit statuses e Contents." });
  const listas = el("div", { className: "bloco" });
  const ligado = el("div", { className: "bloco" }, el("div", { className: "conta" }, quem, apagar), aviso, semCi, listas);

  formulario.onsubmit = async (e) => {
    e.preventDefault();
    const token = campo.value.trim();
    if (!token) {
      reclamar(erro, "Cole o token no campo antes de ligar.");
      return campo.focus();
    }
    guardar.disabled = true;
    const deu = await pedir(erro, "dev_github", { token });
    guardar.disabled = false;
    if (!deu) return campo.focus();
    campo.value = "";
    avisar("Token guardado. Estou de olho no GitHub.");
  };
  const deAbertos = (nome: string, vazio: string, itens: Aberto[]) => [
    el("h3", { textContent: nome }),
    itens.length === 0
      ? el("p", { className: "dica", textContent: vazio })
      : el("ul", { className: "itens" }, ...itens.map(({ titulo: chamado, onde, url }) =>
        el("li", {}, el("button", { type: "button", className: "aberto", title: "Abrir no navegador", onclick: () => abrir(url) },
          el("span", { className: "quem" }, el("strong", { textContent: chamado }), el("small", { textContent: onde })), icone("abrir"))))),
  ];
  const mostrar = parte<Retrato["github"]>((g) => {
    desligado.hidden = g.ligado;
    ligado.hidden = !g.ligado;
    quem.replaceChildren(...(g.login ? ["Olhando como ", el("strong", { textContent: g.login })] : [g.problema ? "Token guardado" : "Perguntando ao GitHub…"]));
    reclamar(aviso, g.problema);
    semCi.hidden = !g.semCi;
    listas.hidden = !g.login;
    listas.replaceChildren(
      ...deAbertos("Esperando a sua revisão", "Ninguém está esperando você.", g.revisar),
      ...deAbertos("CI quebrado", "Tudo verde.", g.quebrados));
  });
  return {
    tela: el("section", {}, el("h2", { textContent: "GitHub" }), desligado, ligado, erro),
    mostrar: (r: Retrato) => mostrar(r.github),
  };
}

function montarVisita({ pedir }: Casa) {
  const erro = problema();
  const aviso = el("p", { className: "problema", role: "status", hidden: true });
  const campoDeConvite = () => el("input", { type: "text", placeholder: "servidor/convite", ariaLabel: "Convite do seu amigo", autocomplete: "off", spellcheck: false });

  // Quem ainda não entrou.
  const nome = el("input", { type: "text", id: "nome-na-visita", maxLength: 24, autocomplete: "off" });
  const convite = campoDeConvite();
  const comConvite = el("form", {}, convite, el("button", { type: "submit", className: "principal", textContent: "Entrar com convite" }));
  const servidor = el("input", { type: "text", placeholder: "seu-site.com.br/pingo", ariaLabel: "Endereço do servidor", autocomplete: "off", spellcheck: false });
  const senha = el("input", { type: "password", placeholder: "Senha", ariaLabel: "Senha do servidor", autocomplete: "off" });
  const comSenha = el("form", {}, servidor, senha, el("button", { type: "submit", textContent: "Entrar" }));
  const fora = el("div", { className: "bloco" },
    el("p", { className: "dica", textContent: "O Pingo de um amigo aparece na sua tela com um recado, e o seu vai até a dele. Só visita quem você aceitar, e o recado é só um texto." }),
    el("label", { className: "campo-com-nome", htmlFor: nome.id }, el("span", { textContent: "Seu nome para os amigos" }), nome),
    comConvite,
    el("details", {}, el("summary", { textContent: "Eu mesmo hospedo o servidor" }),
      el("p", { className: "dica", textContent: "Use o endereço e a senha que você escolheu ao colocar o servidor no ar." }), comSenha));

  // Quem já entrou.
  const amigo = el("select", { ariaLabel: "Quem visitar" });
  const recado = el("textarea", { rows: 2, maxLength: RECADO, placeholder: "Bora almoçar?", ariaLabel: "Recado" });
  const conta = el("small", { className: "conta-letras" });
  const mandar = el("button", { type: "submit", className: "principal", textContent: "Visitar" });
  const visitar = el("form", { className: "recado" }, amigo, recado, conta, mandar);
  const amigos = el("ul", { className: "itens" });
  const semAmigos = el("p", { className: "dica", textContent: "Convide alguém para começar. O convite vale para uma pessoa." });
  const convidar = el("button", { type: "button", textContent: "Convidar um amigo" });
  const novo = el("input", { type: "text", readOnly: true, ariaLabel: "Convite para mandar", onfocus: () => novo.select() });
  const copiar = el("button", { type: "button", onclick: () => void copiarConvite() }, icone("copiar"), " Copiar");
  const pronto = el("div", { className: "convite", hidden: true }, novo, copiar);
  const outro = campoDeConvite();
  const aceitar = el("form", {}, outro, el("button", { type: "submit", textContent: "Aceitar convite" }));
  const recentes = el("ul", { className: "itens recentes" });
  const ultimas = el("div", { className: "bloco" }, el("h3", { textContent: "Últimas visitas" }), recentes);
  const eu = el("p", { className: "quem" });
  const sair = emDoisCliques(el("button", { type: "button", className: "perigo", textContent: "Sair" }), "Sair e perder os amigos?", async () => {
    if (!(await pedir(erro, "visita_sair"))) return;
    pronto.hidden = true;
    novo.value = "";
    avisar("Você saiu das visitas.");
  });
  const dentro = el("div", { className: "bloco" },
    el("div", { className: "conta" }, eu, sair), aviso, visitar, el("h3", { textContent: "Amigos" }), semAmigos, amigos, convidar, pronto, aceitar, ultimas);

  /** Um pedido por vez neste botão: dois cliques não mandam duas visitas. */
  async function comBotao<T>(formulario: HTMLFormElement | null, botao: HTMLButtonElement, fazer: () => Promise<T>) {
    if (botao.disabled) return null;
    botao.disabled = true;
    formulario?.setAttribute("aria-busy", "true");
    const deu = await fazer();
    botao.disabled = false;
    formulario?.removeAttribute("aria-busy");
    return deu;
  }
  const falta = (campo: HTMLElement, texto: string) => {
    reclamar(erro, texto);
    campo.focus();
  };
  const botaoDe = (formulario: HTMLFormElement) => formulario.querySelector("button")!;

  comConvite.onsubmit = async (e) => {
    e.preventDefault();
    if (!nome.value.trim()) return falta(nome, "Diga o seu nome, para o seu amigo saber quem é.");
    if (!convite.value.trim()) return falta(convite, "Cole o convite que o seu amigo mandou.");
    if (await comBotao(comConvite, botaoDe(comConvite), () => pedir(erro, "visita_aceitar", { convite: convite.value.trim(), nome: nome.value.trim() }))) convite.value = "";
  };
  comSenha.onsubmit = async (e) => {
    e.preventDefault();
    if (!nome.value.trim()) return falta(nome, "Diga o seu nome, para os amigos saberem quem é.");
    if (!servidor.value.trim()) return falta(servidor, "Diga o endereço do servidor.");
    if (!senha.value) return falta(senha, "Digite a senha do servidor.");
    if (await comBotao(comSenha, botaoDe(comSenha), () => pedir(erro, "visita_entrar", { servidor: servidor.value.trim(), senha: senha.value, nome: nome.value.trim() }))) senha.value = "";
  };
  aceitar.onsubmit = async (e) => {
    e.preventDefault();
    if (!outro.value.trim()) return falta(outro, "Cole o convite que o seu amigo mandou.");
    if (!(await comBotao(aceitar, botaoDe(aceitar), () => pedir(erro, "visita_aceitar", { convite: outro.value.trim(), nome: eu.dataset.nome ?? "" })))) return;
    outro.value = "";
    avisar("Convite aceito. Vocês já podem se visitar.");
  };
  convidar.onclick = async () => {
    const deu = await comBotao(null, convidar, () => pedir<string>(erro, "visita_convite"));
    if (!deu) return;
    novo.value = deu.veio;
    pronto.hidden = false;
    copiar.focus();
  };
  async function copiarConvite() {
    try {
      await navigator.clipboard.writeText(novo.value);
      avisar("Convite copiado. Mande só para o seu amigo.");
    } catch {
      novo.select();
      avisar("Não consegui copiar sozinho. Use Ctrl+C.");
    }
  }
  const contar = () => {
    conta.textContent = `${recado.value.length}/${RECADO}`;
    conta.classList.toggle("cheio", recado.value.length >= RECADO);
  };
  recado.oninput = contar;
  recado.onkeydown = (e) => {
    if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
    e.preventDefault();
    visitar.requestSubmit();
  };
  contar();
  visitar.onsubmit = async (e) => {
    e.preventDefault();
    if (!recado.value.trim()) return falta(recado, "Escreva o recado.");
    const para = amigo.selectedOptions[0]?.textContent ?? "";
    if (!(await comBotao(visitar, mandar, () => pedir(erro, "visita_mandar", { amigo: amigo.value, recado: recado.value.trim() })))) return;
    recado.value = "";
    contar();
    avisar(`Fui! O recado vai aparecer para ${para}.`);
  };

  const mostrar = parte<Retrato["visita"]>((v) => {
    fora.hidden = v.entrou;
    dentro.hidden = !v.entrou;
    reclamar(aviso, v.problema);
    eu.replaceChildren("Você é ", el("strong", { textContent: v.nome }), el("small", { textContent: v.servidor.replace(/^https:\/\//, "") }));
    eu.dataset.nome = v.nome;
    const escolhido = amigo.value;
    amigo.replaceChildren(...v.amigos.map((a) => el("option", { value: a.id, textContent: a.nome })));
    if (v.amigos.some((a) => a.id === escolhido)) amigo.value = escolhido;
    visitar.hidden = amigos.hidden = v.amigos.length === 0;
    semAmigos.hidden = v.amigos.length > 0;
    amigos.replaceChildren(...v.amigos.map((a) =>
      el("li", {}, el("strong", { className: "quem", textContent: a.nome }),
        emDoisCliques(botaoDeIcone("fechar", `Tirar ${a.nome} dos amigos`, () => {}), "Tirar?", () => void pedir(erro, "visita_tirar", { amigo: a.id })))));
    ultimas.hidden = v.recentes.length === 0;
    recentes.replaceChildren(...v.recentes.map((r) =>
      el("li", {}, el("span", { className: "quem" }, el("strong", { textContent: r.nome }), el("small", { textContent: r.recado })),
        el("time", { textContent: comDia.format(r.quando) }))));
  });
  return {
    tela: el("section", {}, el("h2", { textContent: "Visita de amigo" }), fora, dentro, erro),
    mostrar: (r: Retrato) => mostrar(r.visita),
  };
}
