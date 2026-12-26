// A caixa de uma pessoa: o nome, os amigos, os convites e os recados que ainda não chegaram ao Pingo dela.
// Cada pessoa tem uma, separada das outras. O segredo não fica aqui, só o resumo dele.

/** O mínimo que ela precisa do lugar onde fica guardada. */
export interface Armario {
  get<T>(nome: string): Promise<T | undefined>;
  put(nome: string, valor: unknown): Promise<void>;
  deleteAll(): Promise<void>;
}

export interface Amigo {
  id: string;
  nome: string;
}

export interface Recado {
  numero: number;
  nome: string;
  recado: string;
  /** De qual amigo veio, para sumir se ele for tirado. */
  de: string;
}

interface Dados {
  nome: string;
  segredo: string;
  amigos: Amigo[];
  convites: { codigo: string; ate: number }[];
  recados: Recado[];
  numero: number;
  /** Quando esta pessoa mandou as últimas visitas. */
  enviadas: number[];
}

export const LIMITES = {
  nome: 24,
  recado: 140,
  amigos: 50,
  convites: 5,
  recados: 20,
  /** Uma visita a cada tantos milissegundos. */
  entre: 5_000,
  porDia: 60,
  convite: 7 * 24 * 3600 * 1000,
};
const DIA = 24 * 3600 * 1000;

/** Um "não" com a explicação que a pessoa vai ler. */
export class Recusa extends Error {
  readonly numero: number;
  constructor(numero: number, texto: string) {
    super(texto);
    this.numero = numero;
  }
}

export async function resumo(texto: string): Promise<string> {
  const bytes = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(texto));
  return [...new Uint8Array(bytes)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

/** Compara sem contar, pelo tempo que leva, quantas letras estavam certas. */
export function iguais(a: string, b: string): boolean {
  let diferenca = a.length ^ b.length;
  for (let i = 0; i < a.length; i++) diferenca |= a.charCodeAt(i) ^ b.charCodeAt(i % (b.length || 1));
  return diferenca === 0;
}

export function sorteio(letras: number): string {
  const alfabeto = 'abcdefghijkmnpqrstuvwxyz23456789';
  return [...crypto.getRandomValues(new Uint8Array(letras))].map((b) => alfabeto[b % 32]).join('');
}

/** Um texto de uma linha só, sem sinais invisíveis. */
export function limpar(valor: unknown, maximo: number): string {
  if (typeof valor !== 'string') return '';
  const simples = valor
    .slice(0, 2000)
    .replace(/[\u200B-\u200F\u202A-\u202E\u2060-\u206F\uFEFF]/g, '')
    .replace(/[\u0000-\u001F\u007F-\u009F\s]+/g, ' ')
    .trim();
  return [...simples].slice(0, maximo).join('');
}

export class Caixa {
  private readonly armario: Armario;
  private readonly agora: () => number;

  constructor(armario: Armario, agora: () => number = Date.now) {
    this.armario = armario;
    this.agora = agora;
  }

  private async ler(): Promise<Dados> {
    const dados = await this.armario.get<Dados>('dados');
    if (!dados) throw new Recusa(401, 'Essa conta não existe mais.');
    return dados;
  }

  private guardar(dados: Dados): Promise<void> {
    return this.armario.put('dados', dados);
  }

  async criar(nome: string, segredo: string): Promise<void> {
    const vazia = { amigos: [], convites: [], recados: [], numero: 0, enviadas: [] };
    await this.guardar({ nome, segredo: await resumo(segredo), ...vazia });
  }

  async apagar(): Promise<void> {
    await this.armario.deleteAll();
  }

  /** Quem é, se o segredo estiver certo. */
  async conferir(segredo: string): Promise<{ nome: string; amigos: Amigo[] }> {
    const dados = await this.ler();
    if (!iguais(await resumo(segredo), dados.segredo)) throw new Recusa(401, 'Segredo errado.');
    return { nome: dados.nome, amigos: dados.amigos };
  }

  async convidar(): Promise<string> {
    const dados = await this.ler();
    const agora = this.agora();
    const codigo = sorteio(16);
    dados.convites = dados.convites.filter((c) => c.ate > agora).slice(-(LIMITES.convites - 1));
    dados.convites.push({ codigo, ate: agora + LIMITES.convite });
    await this.guardar(dados);
    return codigo;
  }

  /** Gasta o convite e devolve quem convidou. */
  async usarConvite(codigo: string): Promise<string> {
    const dados = await this.armario.get<Dados>('dados');
    const convite = dados?.convites.find((c) => iguais(c.codigo, codigo) && c.ate > this.agora());
    if (!dados || !convite) throw new Recusa(403, 'Esse convite não vale mais. Peça outro.');
    dados.convites = dados.convites.filter((c) => c !== convite);
    await this.guardar(dados);
    return dados.nome;
  }

  async juntar(amigo: Amigo): Promise<Amigo[]> {
    const dados = await this.ler();
    const outros = dados.amigos.filter((a) => a.id !== amigo.id);
    if (outros.length >= LIMITES.amigos) throw new Recusa(409, `A lista vai até ${LIMITES.amigos} amigos.`);
    dados.amigos = [...outros, amigo];
    await this.guardar(dados);
    return dados.amigos;
  }

  /** Também joga fora os recados dele que ainda não chegaram. */
  async tirar(id: string): Promise<Amigo[]> {
    const dados = await this.armario.get<Dados>('dados');
    if (!dados) return [];
    dados.amigos = dados.amigos.filter((a) => a.id !== id);
    dados.recados = dados.recados.filter((r) => r.de !== id);
    await this.guardar(dados);
    return dados.amigos;
  }

  /** Conta mais uma visita enviada, se ainda couber. */
  async contarEnvio(): Promise<void> {
    const dados = await this.ler();
    const agora = this.agora();
    dados.enviadas = dados.enviadas.filter((q) => q > agora - DIA);
    if (dados.enviadas.some((q) => q > agora - LIMITES.entre)) {
      throw new Recusa(429, 'Calma! Espere uns segundos entre uma visita e outra.');
    }
    if (dados.enviadas.length >= LIMITES.porDia) throw new Recusa(429, 'Já foram muitas visitas hoje.');
    dados.enviadas.push(agora);
    await this.guardar(dados);
  }

  /** Só recebe de quem está na lista. */
  async receber(de: Amigo, recado: string): Promise<void> {
    const dados = await this.armario.get<Dados>('dados');
    if (!dados?.amigos.some((a) => a.id === de.id)) throw new Recusa(403, 'Vocês não são amigos no Pingo.');
    if (dados.recados.length >= LIMITES.recados) throw new Recusa(429, 'A caixa dessa pessoa está cheia.');
    dados.numero += 1;
    dados.recados.push({ numero: dados.numero, nome: de.nome, recado, de: de.id });
    await this.guardar(dados);
  }

  /** Entrega os recados. Só apaga os que o Pingo já disse que leu. */
  async abrir(lido: number): Promise<{ recados: Recado[]; amigos: Amigo[] }> {
    const dados = await this.ler();
    const restam = dados.recados.filter((r) => r.numero > lido);
    if (restam.length !== dados.recados.length) {
      dados.recados = restam;
      await this.guardar(dados);
    }
    return { recados: restam, amigos: dados.amigos };
  }
}
