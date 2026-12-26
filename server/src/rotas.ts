// Os pedidos que o servidor da visita atende. Todos são POST com um JSON pequeno.

import { type Caixa, LIMITES, Recusa, iguais, limpar, sorteio } from './caixa.ts';

type Publica<T> = { [N in keyof T]: T[N] };
/** Aqui ela pode estar em outro computador: só dá para chamar as funções. */
export type CaixaRemota = Publica<Omit<Caixa, 'ler' | 'guardar'>>;

export interface Servidor {
  caixa(id: string): CaixaRemota;
  /** A senha do dono do servidor, para a primeira conta. As outras entram por convite. */
  senha: string | undefined;
}

const MAIOR = 4096;
const ID = /^[a-z0-9]{12}$/;

export async function atender(pedido: Request, servidor: Servidor): Promise<Response> {
  try {
    return responder(200, await fazer(pedido, servidor));
  } catch (erro) {
    if (erro instanceof Recusa) return responder(erro.numero, { erro: erro.message });
    // Entre dois objetos da Cloudflare, o erro perde o tipo e fica só com o texto e os campos.
    const { numero, message } = erro as { numero?: unknown; message?: unknown };
    if (typeof numero === 'number') return responder(numero, { erro: String(message) });
    console.error('erro inesperado', erro instanceof Error ? erro.name : 'desconhecido');
    return responder(500, { erro: 'O servidor tropeçou. Tente de novo.' });
  }
}

function responder(status: number, corpo: unknown): Response {
  const headers = { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'no-store' };
  return new Response(JSON.stringify(corpo), { status, headers });
}

async function fazer(pedido: Request, servidor: Servidor): Promise<unknown> {
  const onde = new URL(pedido.url).pathname.slice(1);
  if (pedido.method !== 'POST') throw new Recusa(404, 'Aqui moram as visitas do Pingo.');
  const corpo = await lerCorpo(pedido);
  if (onde === 'entrar') return entrar(corpo, servidor);

  const [, id = '', segredo = ''] = /^Bearer ([a-z0-9]+)\.([a-z0-9]+)$/.exec(pedido.headers.get('authorization') ?? '') ?? [];
  if (!ID.test(id)) throw new Recusa(401, 'Entre de novo no servidor.');
  const minha = servidor.caixa(id);
  const { nome, amigos } = await minha.conferir(segredo);
  switch (onde) {
    case 'caixa':
      return minha.abrir(Number(corpo.lido) || 0);
    case 'convidar':
      return { convite: `${id}.${await minha.convidar()}` };
    case 'aceitar': {
      const amigo = await convidado(corpo.convite, servidor, id);
      const meus = await minha.juntar(amigo);
      await servidor.caixa(amigo.id).juntar({ id, nome });
      return { amigos: meus };
    }
    case 'visitar': {
      const para = String(corpo.para);
      const recado = limpar(corpo.recado, LIMITES.recado);
      if (!recado) throw new Recusa(400, 'O recado está vazio.');
      if (!amigos.some((a) => a.id === para)) throw new Recusa(403, 'Vocês não são amigos no Pingo.');
      await minha.contarEnvio();
      await servidor.caixa(para).receber({ id, nome }, recado);
      return {};
    }
    case 'tirar': {
      const amigo = String(corpo.amigo);
      if (amigos.some((a) => a.id === amigo)) await servidor.caixa(amigo).tirar(id);
      return { amigos: await minha.tirar(amigo) };
    }
    case 'sair':
      await Promise.all(amigos.map((a) => servidor.caixa(a.id).tirar(id)));
      await minha.apagar();
      return {};
    default:
      throw new Recusa(404, 'Não conheço esse pedido.');
  }
}

/** Uma conta nova: com a senha do dono, ou com o convite de quem já está aqui. */
async function entrar(corpo: Record<string, unknown>, servidor: Servidor): Promise<unknown> {
  const nome = limpar(corpo.nome, LIMITES.nome);
  if (!nome) throw new Recusa(400, 'Falta o seu nome.');
  const id = sorteio(12);
  let amigo;
  if (corpo.convite) {
    amigo = await convidado(corpo.convite, servidor, id);
  } else if (!servidor.senha || !iguais(String(corpo.senha), servidor.senha)) {
    throw new Recusa(403, 'A senha do servidor não é essa.');
  }
  const minha = servidor.caixa(id);
  const segredo = sorteio(40);
  await minha.criar(nome, segredo);
  const amigos = amigo ? await minha.juntar(amigo) : [];
  if (amigo) await servidor.caixa(amigo.id).juntar({ id, nome });
  return { id, segredo, amigos };
}

async function convidado(convite: unknown, servidor: Servidor, eu: string) {
  const [id = '', codigo = ''] = String(convite).split('.');
  if (!ID.test(id)) throw new Recusa(403, 'Esse convite não vale mais. Peça outro.');
  if (id === eu) throw new Recusa(400, 'Esse convite é seu: mande para um amigo.');
  return { id, nome: await servidor.caixa(id).usarConvite(codigo) };
}

async function lerCorpo(pedido: Request): Promise<Record<string, unknown>> {
  const texto = await pedido.text();
  if (texto.length > MAIOR) throw new Recusa(413, 'Isso é grande demais.');
  try {
    const corpo: unknown = JSON.parse(texto);
    if (corpo && typeof corpo === 'object') return corpo as Record<string, unknown>;
  } catch {
    // Cai na recusa de baixo.
  }
  throw new Recusa(400, 'Não entendi esse pedido.');
}
