/**
 * O que quem programa pede ao Pingo: "quem está na porta 3000?", "explica esse erro", "resumo para a daily",
 * "falta commitar alguma coisa?", "posso fazer deploy?". Aqui ele só reconhece o pedido.
 *
 * Só vale a frase inteira: "lembrar de fazer deploy sexta" continua sendo um lembrete.
 */
import { emAlgarismos } from "./desligar.ts";

/** Os shows em tela cheia, com os nomes de `src-tauri/src/dev/surto.rs`. */
export type Surto = "forca" | "conflito" | "de_novo" | "compilou" | "segredo" | "madrugada" | "internet" | "sextou";
export type DoDev = { surto: { qual?: Surto } } | "erro" | "daily" | "commits" | "sexta" | "deploy" | { porta: { numero: number } };

// Sem o "me lembra" das perguntas às listas: "me lembra que falta commitar" é para anotar.
const DIZ = "(?:(?:voce )?sabe(?: me)?(?: dizer)? |(?:me )?(?:diz|diga|dizer|fala|fale|conta|mostra|mostre|ve|veja|olha)(?: ai)?(?: pra mim| para mim)? (?:se )?)?";
const inteira = (padrao: string) => new RegExp(`^${DIZ}(?:${padrao})(?: (?:agora|ai|aqui|hoje))*$`, "u");

const ESTA = "(?:esta|ta|estao|tao|tem|anda|ficou)";
const USANDO = "(?:usando|rodando|ocupando|segurando|escutando|ouvindo|prendendo|travando|pegando|aberto|preso|parado|ligado)";
const PORTA = "(?:(?:na|a|em|com|essa|nessa|minha|da) )*";
/** O número vem no fim, e quem o confere é `lerPorta`. */
const DA_PORTA = [
  `^${DIZ}(?:quem|(?:o )?que|(?:qual|que) (?:e )?(?:o )?(?:programa|processo|aplicativo|app|servidor))(?: e)?(?: que)? (?:${ESTA}(?: ${USANDO})?|usa|roda|ocupa|segura) ${PORTA}(?<tem>porta |local ?host )?(?<numero>.+)$`,
  `^${DIZ}(?:(?:ja )?tem |ha )?(?:alguem|alguma coisa|algo|algum (?:programa|processo|servidor)) (?:${ESTA} )?(?:${USANDO} )?${PORTA}(?<tem>porta |local ?host )(?<numero>.+)$`,
  `^${DIZ}(?:de quem e |liber(?:a|e|ar) |confer(?:e|ir) |confira |chec(?:a|ar) |cheque |ver )?(?:a )?(?<tem>porta )(?<numero>.+?)(?: (?:(?:ja )?(?:esta|ta) )?(?:livre|ocupada|em uso|sendo usada|aberta|presa))?$`,
].map((padrao) => new RegExp(padrao, "u"));

const ERRO = "(?:h?err?os?|mensagem de h?erro|excecao|stack ?trace)";
const ESSE = "(?:o |a |esse |essa |este |esta |desse |deste |meu )";
const COPIADO = "(?: (?:ai|aqui|que (?:eu )?(?:copiei|deu|apareceu)|(?:que (?:esta|ta) )?copiado|(?:do|no) terminal|para mim|pra mim))*";
/** O transcritor não conhece "daily", "commit" nem "deploy": escreve o que ouviu. */
const DAILY = "(?:d[ae][iy]l+[iy]|dayl[iy]|dal+y|del+y|dei ?li|dai ?li)";
const COMMITAR = "(?:c[ou]m+[ie]tt?(?:ar|a|er)|com itar|(?:fazer|dar)(?: o| um)? commit)";
const COMMIT = "(?:c[ou]m+itt?(?:s|e|es)?)";
const PUSH = "(?:(?:fazer|dar)(?: o| um)? (?:push|puxe?|pushi)|(?:subir|mandar|enviar)(?: (?:alguma coisa|algo|tudo))? (?:pro|para o|no|ao) (?:git ?hub|git ?lab|git|servidor))";
const ALGO = "(?:alguma coisa|algo|coisa|muita coisa|algum (?:projeto|arquivo|commit)|arquivos?)";
const DEPLOY = "(?:(?:de|di) ?pl(?:oy|oi|ois|oe|ay|oyment)|publicacao)";
const NO_AR = "(?:(?:pra|para|em|na|no|pro)(?: a| o)? (?:producao|prod|ar))";
const O_SITE = "(?:o site|o sistema|o projeto|o app|a versao|a atualizacao|isso|isto|tudo|essa versao|esse projeto)";
/** Tudo o que se faz com um deploy, depois de "posso" ou de "vou". */
const FAZER_DEPLOY =
  `(?:(?:(?:fazer|dar|rodar|mandar|soltar|subir)(?: (?:o|um|esse|meu|outro))? )?${DEPLOY}(?: (?:d?e?o? ?${O_SITE}|${NO_AR}))?` +
  `|(?:subir|mandar|colocar|botar|por|jogar|publicar|lancar|enviar)(?: ${O_SITE})? ${NO_AR}|publicar ${O_SITE})`;
const NA_SEXTA = "(?: (?:(?:na|em plena|numa|nessa|nesta|essa|esta|de) )?sexta(?: feira)?| hoje| agora| mesmo)*";
const E_SEXTA = "(?:(?:hoje )?(?:ja )?e sexta(?: feira)?(?: hoje)?(?: (?:e|mas|entao))? )";
const SEXTA = "sexta(?: feira)?(?: treze| 13)?";

const SIMULA = "(?:(?:[sc]imul(?:a|e|ar)|imit(?:a|e|ar)|fing(?:e|ir)|finja|ensai(?:a|e|ar)|mostr(?:a|e|ar)|test(?:a|e|ar)|surt(?:a|e|ar)|faz|faca)(?: ai)?(?: que)?(?: (?:o|a|um|uma|e|deu|teve|com|como se fosse|surto|susto|panico|da|do|de|na|no))* )";
/** "force push" quase nunca chega inteiro do microfone. */
const FORCA = "(?:for(?:ce|ci|se|si|ca|ça)|fors) ?(?:push|puxe?|pushi|push na main)(?: na (?:main|mein|master))?";
/** Só com "simula" na frente: soltas, estas palavras aparecem em qualquer conversa. */
const surto = (nomes: string, qual: Surto): [string, DoDev] => [`${SIMULA}(?:${nomes})`, { surto: { qual } }];

const PEDIDOS: [RegExp, DoDev][] = (
  [
    surto(FORCA, "forca"),
    surto("(?:conflitos?|merge)(?: (?:de|com) (?:merge|conflitos?|git))?", "conflito"),
    surto("(?:de novo|erro (?:repetido|de novo)|(?:o )?mesmo erro)", "de_novo"),
    surto("(?:compilou|funcionou|que (?:compilou|funcionou))", "compilou"),
    surto("(?:senha|chave|segredo)(?: (?:no|vazando|vazou|vazada|a mostra)(?: (?:o )?commit)?)?", "segredo"),
    surto("(?:madrugada|(?:que )?(?:sao )?(?:3|tres)(?: horas)? da manha|noite)", "madrugada"),
    surto("(?:npm install|instalacao|internet|node ?modules)(?: (?:infinit[oa]|sem fim|demorad[oa]))?", "internet"),
    surto("(?:sextou|fim de semana)", "sextou"),
    ["(?:(?:pingo )?sextou|e sexta (?:feira )?(?:bora|acabou)|acabou o expediente)", { surto: { qual: "sextou" } }],
    [
      "(?:pode )?surt(?:a|e|ar)(?: (?:ai|tudo|de vez|geral|pra mim|para mim|um pouco))*|(?:da|de|faz|faca|tem|tenha|mostra|mostre|quero)(?: ai)? (?:um|o|seu|outro) (?:surto|escandalo|show|chilique)|modo surto",
      { surto: {} },
    ],
    [
      `(?:me )?(?:expli(?:ca|que|car)|tradu(?:z|za|zir)|analis(?:a|e|ar)|entend(?:a|er)|le|leia|ajud(?:a|e) com)(?: ai)?(?: pra mim| para mim)? ${ESSE}?${ERRO}${COPIADO}` +
        `|(?:que|qual) ${ERRO} (?:e|eh|foi|seria) (?:esse|este|isso|isto)${COPIADO}|qual (?:e |foi )?(?:o |esse )${ERRO}${COPIADO}` +
        `|(?:o )?que(?: e)?(?: que)? (?:significa|quer dizer|e|eh|foi|diz) ${ESSE}${ERRO}${COPIADO}` +
        `|por ?que (?:que )?(?:deu|(?:esta|ta) dando|apareceu) (?:o |esse |este )?${ERRO}${COPIADO}` +
        `|como (?:que )?(?:eu )?(?:resolv[oe]r?|arrum[oa]r?|corrijo|corrigir|consert[oa]r?) ${ESSE}${ERRO}${COPIADO}`,
      "erro",
    ],
    [
      `(?:(?:me )?(?:da|de|faz|faca|fazer|mont(?:a|e|ar)|prepar(?:a|e|ar)|ger(?:a|e|ar)|escrev(?:e|a)|resum(?:e|a|ir)|cade|qual(?: e)?|le|leia)(?: ai)?(?: pra mim)? )?(?:(?:o|a|um|uma|meu|minha) )*` +
        `(?:(?:resumo|texto|relatorio|pauta) )?(?:(?:pra|para|da|de|do) )?(?:(?:a|o|minha|meu) )*(?:reuniao (?:da |de )?)?${DAILY}(?: (?:de hoje|pronta|meeting|scrum))?` +
        "|(?:(?:me )?(?:da|de|faz|faca|monta|prepara)(?: ai)? )?(?:(?:o|um|meu) )?resumo (?:da|pra|para a?) ?reuniao diaria" +
        `|(?:o )?que(?: e| foi)?(?: que)?(?: eu| a gente| nos)? (?:fiz|fez|fizemos|terminei|entreguei) ontem|(?:o )?que(?: e| foi)?(?: que)?(?: eu)? (?:program|cod|desenvolv|c[ou]m+it)(?:e?ei|i)(?: ontem)?` +
        `|(?:em |n)?(?:o )?que(?: e| foi)?(?: que)?(?: eu)? trabalhei ontem|(?:quais(?: foram| sao)? )?(?:os )?(?:meus )?${COMMIT} de (?:ontem|hoje)`,
      "daily",
    ],
    [
      `(?:sera que )?(?:eu )?(?:ainda )?(?:falta|faltou|tem|tenho|ficou|sobrou|deixei)(?: ${ALGO})?(?: (?:pra|para|por|de|que|sem|a))* (?:${COMMITAR}|${PUSH}|${COMMIT}|push)(?: ${ALGO})?(?: (?:(?:pendente|esquecido|aberto|parado)s?|(?:em|n[oa]s?) (?:algum |meus? )?projetos?))*` +
        `|(?:o )?que(?: e)?(?: que)?(?: eu)? (?:ainda )?(?:falta|faltou|tenho|tem|ficou|preciso|esqueci|deixei)(?: (?:pra|para|por|de|que|sem|a))* (?:${COMMITAR}|${PUSH}|${COMMIT}|push)` +
        `|(?:acho que )?(?:eu )?(?:me )?esqueci (?:de |do |o )?(?:${COMMITAR}|${PUSH}|${COMMIT}|push)(?: ${ALGO})?(?: de novo)?(?: ontem)?` +
        `|(?:quais(?: sao)? )?(?:os )?(?:meus )?${COMMIT} (?:pendente|esquecido|atrasado)s?|git status` +
        "|como (?:que )?(?:estao|tao|andam)(?: os)?(?: meus)? (?:projetos|repositorios)",
      "commits",
    ],
    [
      `${E_SEXTA}?(?:sera que )?(?:eu )?(?:ja )?(?:posso|poderia|da pra|da para|devo|podemos|e (?:seguro|uma boa(?: ideia)?|boa ideia)|vale a pena|tem problema)(?: eu| a gente)? ${FAZER_DEPLOY}${NA_SEXTA}` +
        `|${E_SEXTA}?(?:e )?(?:eu )?(?:vou|vamos|to indo|estou indo|bora) ${FAZER_DEPLOY}${NA_SEXTA}|${E_SEXTA}${FAZER_DEPLOY}${NA_SEXTA}|${DEPLOY} (?:na|em plena|numa) sexta(?: feira)?`,
      "deploy",
    ],
    [
      `(?:[sc]imul(?:a|e|ar)|imit(?:a|e|ar)|fing(?:e|ir)|finja)(?: ai)?(?: que)?(?: (?:o|a|um|uma|e|hoje))*(?: (?:panico|susto|modo|deploy))?(?: (?:da|de|na|em|numa|a|uma))* ${SEXTA}` +
        `|[sc]imul(?:a|e|ar) (?:o |um )?(?:panico|${DEPLOY})(?: (?:da|de|na|em) ${SEXTA})?` +
        `|(?:(?:ativ(?:a|e|ar)|lig(?:a|ue|ar)|entr(?:a|e|ar)|test(?:a|e|ar)|mostr(?:a|e|ar))(?: ai)?(?: (?:o|no|em))? )?(?:modo|panico (?:da|de|na)|deploy de) ${SEXTA}|entr(?:a|e|ar) em panico`,
      "sexta",
    ],
  ] as const
).map(([padrao, comando]) => [inteira(padrao), comando]);

/** `pedido` vem sem o nome dele, sem acentos e sem vírgulas. */
export function lerDoDev(pedido: string): DoDev | null {
  const frase = pedido.replace(/(?<=\d)\.(?=\d{3}(?!\d))/g, "").replace(/[-:;.]/g, " ").replace(/\s+/g, " ").trim();
  for (const padrao of DA_PORTA) {
    const achado = padrao.exec(frase)?.groups;
    const numero = achado && lerPorta(achado.numero!.replace(/(?: (?:agora|ai|aqui|hoje|do (?:meu )?(?:pc|computador)))+$/, ""));
    // Sem a palavra "porta", só um número que pareça uma: "quem está na 3000?"
    if (numero && (achado.tem || numero >= 1000)) return { porta: { numero } };
  }
  return PEDIDOS.find(([padrao]) => padrao.test(frase))?.[1] ?? null;
}

/** "3000", "oitenta oitenta", "três mil", "cinquenta e um setenta e três", "três zero zero zero". */
export function lerPorta(texto: string): number | null {
  const t = emAlgarismos(texto.replace(/(?<![a-z])zero(?![a-z])/g, "0"));
  const mil = /^(?:(\d{1,2}) )?mil(?: e)?(?: (\d{1,3}))?$/.exec(t);
  const numero = mil ? Number(mil[1] ?? 1) * 1000 + Number(mil[2] ?? 0) : /^\d+(?: \d+)*$/.test(t) ? Number(t.replaceAll(" ", "")) : 0;
  return numero >= 1 && numero <= 65535 ? numero : null;
}
