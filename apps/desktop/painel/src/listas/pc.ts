/** O que se diz ao Pingo sobre os sites vigiados, o espaço do disco e o aniversário da pessoa. */
import { lerCompromisso, simplificar, type Momento } from "./leitura.ts";
import { ME_DIZ } from "./perguntas.ts";

export type DoPc = { saber: "sites" } | { aniversario: { dia: number; mes: number } } | { resposta: string };

const inteira = (padrao: string) => new RegExp(`^(?:${ME_DIZ})(?:${padrao})$`, "u");
const SITES = inteira(
  "(?:(?:como|se|tem) )?(?:(?:es)?tao |(?:es)?ta )?(?:tudo (?:certo|bem|ok) com )?(?:o |os |algum |todos os )?(?:meus? )?sites?" +
    "(?: meus?)?(?: (?:(?:es)?tao|(?:es)?ta|continuam?|caiu|cairam))?(?: (?:todos|tudo))?(?: (?:no ar|fora(?: do ar)?|funcionando|online|ok|bem|certos?|de pe))?",
);
const ESPACO = inteira(
  "(?:o )?que(?: e)?(?: que)? (?:(?:mais )?(?:(?:es)?ta |anda )?(?:ocup(?:a|ando)|com(?:e|endo)|gast(?:a|ando)|enchendo))(?: mais)?(?: o| meu| tanto)* (?:espaco|disco|hd|ssd)(?: .{1,20})?" +
    "|(?:quais(?: sao)? )?as maiores pastas(?: .{1,25})?",
);
const ANIVERSARIO = /^(?:o )?(?:(?:dia do )?meu aniversario|eu faco (?:aniversario|anos)|faco (?:aniversario|anos))(?: (?:e|eh|cai|sera))?(?: (?:no|em|n?o))? (.+)$/u;

/** `texto` já vem sem o nome dele e com os números em algarismos. */
export function lerDoPc(texto: string, agora: Momento): DoPc | null {
  const pedido = simplificar(texto).replace(/[,!?]/g, "").trim();
  // "sites" sozinho não é pergunta nenhuma.
  if (/ /.test(pedido) && SITES.test(pedido)) return { saber: "sites" };
  if (ESPACO.test(pedido)) return { resposta: "Abra minhas listas, na aba PC, e clique em um disco.\nEu mostro as maiores pastas, sem apagar nada." };
  const quando = ANIVERSARIO.exec(pedido)?.[1];
  if (!quando) return null;
  // Em 29 de fevereiro o ano pode não ter o dia, e a data não seria aceita.
  if (/^(?:dia )?29 (?:de |do )?(?:fevereiro|2|02)$/.test(quando)) return { aniversario: { dia: 29, mes: 2 } };
  const lido = lerCompromisso(quando.replace(/^o /, ""), agora);
  if (!lido.dia || lido.texto) return null;
  return { aniversario: { dia: Number(lido.dia.slice(8)), mes: Number(lido.dia.slice(5, 7)) } };
}

/** O que ele diz dos sites: quantos vigia e os que estão fora. */
export function comoEstaoOsSites(total: number, fora: string[]): string {
  if (!total) return "Ainda não vigio nenhum site.\nColoque os seus no painel, na aba PC.";
  if (!fora.length) return total === 1 ? "O seu site está no ar." : `Os ${total} sites estão no ar.`;
  const quais = fora.length > 3 ? `${fora.slice(0, 3).join(", ")} e mais ${fora.length - 3}` : fora.join(", ").replace(/, ([^,]*)$/, " e $1");
  return fora.length === 1 ? `Fora do ar: ${quais}.` : `${fora.length} fora do ar: ${quais}.`;
}
