/** Comparar palavras pelo jeito que elas soam: o transcritor nem sempre escreve o que a pessoa disse. */
import { simplificar } from "./leitura.ts";

/** A frase como ela soa: sem espaços, e com a mesma letra para o mesmo som. */
export const som = (texto: string) =>
  simplificar(texto)
    .replace(/[^a-z]/g, "")
    .replace(/ch|sh/g, "x").replace(/[ck]+h?|q(?:u(?=[ei]))?/g, (c, i: number, tudo: string) =>
      c === "c" && /[ei]/.test(tudo[i + 1] ?? "") ? "s" : "k")
    .replace(/h/g, "").replace(/z/g, "s").replace(/y/g, "i").replace(/w/g, "u").replace(/(.)\1+/g, "$1");

/** De 0 a 1, pelas letras que é preciso trocar, pôr ou tirar para uma virar a outra. */
export function parecenca(a: string, b: string): number {
  let linha = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 1; i <= a.length; i++) {
    const nova = [i];
    for (let j = 1; j <= b.length; j++) {
      nova.push(Math.min(linha[j]! + 1, nova[j - 1]! + 1, linha[j - 1]! + (a[i - 1] === b[j - 1] ? 0 : 1)));
    }
    linha = nova;
  }
  return 1 - linha[b.length]! / Math.max(a.length, b.length, 1);
}

const SEM_PESO = new Set(
  "a o as os um uma uns umas de da do das dos pra pro pras pros para com em no na nos nas ao aos e que meu minha meus minhas la esse essa este esta pelo pela".split(" "),
);
/** As palavras que dizem do que se trata, sem acentos. */
export const palavras = (texto: string) =>
  simplificar(texto).split(/[^a-z0-9]+/).filter((p) => p && !SEM_PESO.has(p));

/** A mesma palavra, mesmo no plural ou escrita de ouvido. Números e palavras curtas não admitem erro. */
function mesma(a: string, b: string): boolean {
  if (a === b) return true;
  if (/\d/.test(a + b)) return false;
  const [x, y] = [som(a), som(b)];
  return x === y || `${x}s` === y || x === `${y}s` || (Math.min(x.length, y.length) > 4 && parecenca(x, y) >= 0.8);
}
export const pareceVerbo = (palavra: string | undefined) => /^(?:.*[aei]r|por)$/.test(palavra ?? "");

/**
 * Quanto a frase combina com este item, de 0 (outra coisa) a 1 (a mesma). "Conta de água" não é "conta de
 * luz": ou tudo o que a pessoa disse está no item, ou tudo o que está no item ela disse.
 */
export function mesmoAssunto(dito: string[], fazer: string[] | null, item: string): number {
  let doItem = palavras(item);
  const primeira = doItem[0];
  if (doItem.length > 1 && pareceVerbo(primeira) && !dito.some((p) => mesma(p, primeira!))) {
    // "Já paguei a luz" não é "trocar a luz".
    if (fazer && !fazer.some((verbo) => som(verbo) === som(primeira!))) return 0;
    doItem = doItem.slice(1);
  }
  if (dito.length === 0 || doItem.length === 0) return 0;
  const achadas = dito.filter((p) => doItem.some((q) => mesma(p, q))).length;
  const noDito = doItem.filter((q) => dito.some((p) => mesma(p, q))).length;
  return achadas === dito.length || noDito === doItem.length ? Math.min(achadas, noDito) / Math.max(dito.length, doItem.length) : 0;
}
