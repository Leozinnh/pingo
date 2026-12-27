// O que todo servidor da visita precisa fazer igual, na Cloudflare ou no PHP.

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LIMITES } from '../src/caixa.ts';

type Quem = { id: string; segredo: string };

/** Um servidor vazio, com a senha `SENHA`. */
export interface Montado {
  enviar(onde: string, pedido?: RequestInit): Promise<Response>;
  /** Faz de conta que passou este tempo, em milissegundos. */
  passar(ms: number): void;
  /** Tudo o que está guardado, para procurar o que não devia estar. */
  guardado(): Promise<string>;
}

export const SENHA = 'abre-te, por favor';

export async function pedir(m: Montado, onde: string, corpo: unknown, quem?: Quem): Promise<Record<string, any>> {
  const headers: Record<string, string> = quem ? { authorization: `Bearer ${quem.id}.${quem.segredo}` } : {};
  const resposta = await m.enviar(onde, { method: 'POST', body: JSON.stringify(corpo), headers });
  return { status: resposta.status, ...((await resposta.json()) as Record<string, any>) };
}

export async function amigos(m: Montado) {
  const leo = (await pedir(m, 'entrar', { nome: 'Leo', senha: SENHA })) as any;
  const { convite } = await pedir(m, 'convidar', {}, leo);
  const ana = (await pedir(m, 'entrar', { nome: 'Ana', convite })) as any;
  return { leo, ana, convite };
}

export function casos(onde: string, montar: () => Promise<Montado>): void {
  const caso = (nome: string, fazer: (m: Montado, p: (...v: [string, unknown, Quem?]) => ReturnType<typeof pedir>) => Promise<void>) =>
    test(`${onde}: ${nome}`, async () => {
      const m = await montar();
      await fazer(m, (...valores) => pedir(m, ...valores));
    });

  caso('só entra quem tem a senha ou um convite que ainda vale', async (m, pedir) => {
    assert.equal((await pedir('entrar', { nome: 'X', senha: 'chute' })).status, 403);
    assert.equal((await pedir('entrar', { nome: 'X' })).status, 403);
    assert.equal((await pedir('entrar', { nome: '  ', senha: SENHA })).status, 400);
    const leo = (await pedir('entrar', { nome: 'Leo', senha: SENHA })) as any;
    const { convite } = await pedir('convidar', {}, leo);
    assert.equal((await pedir('aceitar', { convite }, leo)).status, 400, 'não dá para ser amigo de si mesmo');
    m.passar(LIMITES.convite + 1);
    assert.equal((await pedir('entrar', { nome: 'Ana', convite })).status, 403);
    assert.equal((await pedir('entrar', { nome: 'Ana', convite: 'nada.disso' })).status, 403);
  });

  caso('a visita chega uma vez, e só de amigo', async (m, pedir) => {
    const { leo, ana, convite } = await amigos(m);
    assert.deepEqual(ana.amigos, [{ id: leo.id, nome: 'Leo' }]);
    assert.equal((await pedir('entrar', { nome: 'Beto', convite })).status, 403, 'o convite já foi usado');
    assert.equal((await pedir('visitar', { para: leo.id, recado: ' oi\n  sumido ' }, ana)).status, 200);
    assert.equal((await pedir('visitar', { para: leo.id, recado: 'de novo' }, ana)).status, 429);
    let caixa = await pedir('caixa', { lido: 0 }, leo);
    assert.deepEqual(caixa.recados, [{ numero: 1, nome: 'Ana', recado: 'oi sumido', de: ana.id }]);
    caixa = await pedir('caixa', { lido: 0 }, leo);
    assert.equal(caixa.recados.length, 1, 'se a resposta se perdeu, ele vem de novo');
    caixa = await pedir('caixa', { lido: 1 }, leo);
    assert.deepEqual(caixa.recados, []);
    m.passar(LIMITES.entre + 1);
    await pedir('visitar', { para: leo.id, recado: 'não chega' }, ana);
    await pedir('tirar', { amigo: ana.id }, leo);
    assert.deepEqual((await pedir('caixa', { lido: 1 }, leo)).recados, []);
    assert.equal((await pedir('visitar', { para: leo.id, recado: 'oi?' }, ana)).status, 403);
  });

  caso('o segredo errado não abre nada, e o certo não fica guardado', async (m, pedir) => {
    const { leo, ana } = await amigos(m);
    assert.equal((await pedir('caixa', {}, { id: leo.id, segredo: ana.segredo })).status, 401);
    assert.equal((await pedir('caixa', {})).status, 401);
    assert.equal((await pedir('caixa', {}, { id: 'inventado999', segredo: 'x' })).status, 401);
    const guardado = await m.guardado();
    assert.ok(guardado.includes('Leo') && !guardado.includes(leo.segredo));
  });

  caso('há limite por dia, por recado e na caixa', async (m, pedir) => {
    const { leo, ana } = await amigos(m);
    for (let i = 0; i < LIMITES.recados; i++) {
      assert.equal((await pedir('visitar', { para: leo.id, recado: 'a'.repeat(900) }, ana)).status, 200);
      m.passar(LIMITES.entre + 1);
    }
    const cheia = await pedir('visitar', { para: leo.id, recado: 'mais' }, ana);
    assert.deepEqual([cheia.status, cheia.erro], [429, 'A caixa dessa pessoa está cheia.']);
    const calma = await pedir('visitar', { para: leo.id, recado: 'mais' }, ana);
    assert.match(calma.erro, /^Calma!/, 'a que não coube também conta');
    let { recados } = await pedir('caixa', { lido: 0 }, leo);
    assert.equal(recados[0].recado.length, LIMITES.recado);
    assert.equal((await pedir('visitar', { para: leo.id, recado: 'x'.repeat(5000) }, ana)).status, 413);

    for (let i = LIMITES.recados + 1; i < LIMITES.porDia; i++) {
      m.passar(LIMITES.entre + 1);
      ({ recados } = await pedir('caixa', { lido: recados.at(-1)?.numero ?? 0 }, leo));
      assert.equal((await pedir('visitar', { para: leo.id, recado: 'oi' }, ana)).status, 200);
      ({ recados } = await pedir('caixa', {}, leo));
    }
    m.passar(LIMITES.entre + 1);
    assert.equal((await pedir('visitar', { para: leo.id, recado: 'oi' }, ana)).erro, 'Já foram muitas visitas hoje.');
    m.passar(24 * 3600 * 1000);
    await pedir('caixa', { lido: 1000 }, leo);
    assert.equal((await pedir('visitar', { para: leo.id, recado: 'oi' }, ana)).status, 200);
  });

  caso('quem sai some da lista dos amigos', async (m, pedir) => {
    const { leo, ana } = await amigos(m);
    assert.equal((await pedir('sair', {}, ana)).status, 200);
    assert.deepEqual((await pedir('caixa', {}, leo)).amigos, []);
    assert.equal((await pedir('caixa', {}, ana)).status, 401);
  });

  caso('quem já tem conta aceita outro convite, e o sexto cancela o primeiro', async (m, pedir) => {
    const { leo, ana } = await amigos(m);
    const beto = (await pedir('entrar', { nome: 'Beto', senha: SENHA })) as any;
    const convites: string[] = [];
    for (let i = 0; i <= LIMITES.convites; i++) convites.push((await pedir('convidar', {}, beto)).convite);
    assert.equal((await pedir('aceitar', { convite: convites[0] }, leo)).status, 403);
    const aceito = await pedir('aceitar', { convite: convites[1] }, leo);
    assert.deepEqual(aceito.amigos.map((a: any) => a.nome), ['Ana', 'Beto']);
    assert.deepEqual((await pedir('caixa', {}, beto)).amigos, [{ id: leo.id, nome: 'Leo' }]);
    assert.deepEqual((await pedir('tirar', { amigo: ana.id }, leo)).amigos, [{ id: beto.id, nome: 'Beto' }]);
  });

  caso('o texto chega como foi escrito, sem os sinais invisíveis', async (m, pedir) => {
    const { leo, ana } = await amigos(m);
    const recado = '\u202E\u3000Bora \u200Balmoçar?\u00A0\t"já" <b>\\ 🍕\u2028já\uFEFF ';
    assert.equal((await pedir('visitar', { para: leo.id, recado }, ana)).status, 200);
    assert.equal((await pedir('caixa', {}, leo)).recados[0].recado, 'Bora almoçar? "já" <b>\\ 🍕 já');
    m.passar(LIMITES.entre + 1);
    assert.equal((await pedir('visitar', { para: leo.id, recado: '🍕'.repeat(500) }, ana)).status, 200);
    assert.equal((await pedir('caixa', { lido: 1 }, leo)).recados[0].recado, '🍕'.repeat(LIMITES.recado));
    m.passar(LIMITES.entre + 1);
    assert.equal((await pedir('visitar', { para: leo.id, recado: '\u200B \n' }, ana)).status, 400);
  });

  caso('pedido estranho é recusado com educação', async (m, pedir) => {
    const { leo } = await amigos(m);
    assert.equal((await m.enviar('')).status, 404);
    for (const body of ['{', '', '7', 'null']) assert.equal((await m.enviar('caixa', { method: 'POST', body })).status, 400);
    assert.equal((await pedir('conferir', {}, leo)).status, 404);
    // O tamanho conta como no JavaScript: um emoji vale por dois, uma letra com acento por uma.
    const comTamanho = (letra: string, vezes: number) => m.enviar('caixa', { method: 'POST', body: `"${letra.repeat(vezes)}"` });
    assert.equal((await comTamanho('é', 4094)).status, 400);
    assert.equal((await comTamanho('é', 4095)).status, 413);
    assert.equal((await comTamanho('🍕', 2047)).status, 400);
    assert.equal((await comTamanho('🍕', 2048)).status, 413);
    const resposta = await m.enviar('caixa', { method: 'POST', body: '{}' });
    assert.equal(resposta.headers.get('content-type'), 'application/json; charset=utf-8');
    assert.equal(resposta.headers.get('cache-control'), 'no-store');
    assert.equal(resposta.headers.get('access-control-allow-origin'), null);
  });
}
