import assert from 'node:assert/strict';
import { test } from 'node:test';
import { LIMITES } from '../src/caixa.ts';
import { atender } from '../src/rotas.ts';
import { naMemoria } from './memoria.ts';

function montar() {
  let relogio = 1_000_000;
  const servidor = naMemoria('abre-te', () => relogio);
  const pedir = async (onde: string, corpo: unknown, quem?: { id: string; segredo: string }) => {
    const headers: Record<string, string> = quem ? { authorization: `Bearer ${quem.id}.${quem.segredo}` } : {};
    const pedido = new Request(`https://x/${onde}`, { method: 'POST', body: JSON.stringify(corpo), headers });
    const resposta = await atender(pedido, servidor);
    return { status: resposta.status, ...((await resposta.json()) as Record<string, any>) } as Record<string, any>;
  };
  return { servidor, pedir, passar: (ms: number) => (relogio += ms) };
}

async function amigos() {
  const tudo = montar();
  const leo = (await tudo.pedir('entrar', { nome: 'Leo', senha: 'abre-te' })) as any;
  const { convite } = await tudo.pedir('convidar', {}, leo);
  const ana = (await tudo.pedir('entrar', { nome: 'Ana', convite })) as any;
  return { ...tudo, leo, ana, convite };
}

test('só entra quem tem a senha ou um convite que ainda vale', async () => {
  const { pedir, passar } = montar();
  assert.equal((await pedir('entrar', { nome: 'X', senha: 'chute' })).status, 403);
  assert.equal((await pedir('entrar', { nome: 'X' })).status, 403);
  assert.equal((await pedir('entrar', { nome: '  ', senha: 'abre-te' })).status, 400);
  const leo = (await pedir('entrar', { nome: 'Leo', senha: 'abre-te' })) as any;
  const { convite } = await pedir('convidar', {}, leo);
  assert.equal((await pedir('aceitar', { convite }, leo)).status, 400, 'não dá para ser amigo de si mesmo');
  passar(LIMITES.convite + 1);
  assert.equal((await pedir('entrar', { nome: 'Ana', convite })).status, 403);
  assert.equal((await pedir('entrar', { nome: 'Ana', convite: 'nada.disso' })).status, 403);
});

test('sem a senha configurada, ninguém entra sem convite', async () => {
  const servidor = naMemoria(undefined);
  const pedido = new Request('https://x/entrar', { method: 'POST', body: '{"nome":"X","senha":"undefined"}' });
  assert.equal((await atender(pedido, servidor)).status, 403);
});

test('a visita chega uma vez, e só de amigo', async () => {
  const { pedir, passar, leo, ana, convite } = await amigos();
  assert.equal((await pedir('entrar', { nome: 'Beto', convite })).status, 403, 'o convite já foi usado');
  assert.equal((await pedir('visitar', { para: leo.id, recado: ' oi\n  sumido ' }, ana)).status, 200);
  assert.equal((await pedir('visitar', { para: leo.id, recado: 'de novo' }, ana)).status, 429);
  let caixa = await pedir('caixa', { lido: 0 }, leo);
  assert.deepEqual(caixa.recados, [{ numero: 1, nome: 'Ana', recado: 'oi sumido', de: ana.id }]);
  caixa = await pedir('caixa', { lido: 0 }, leo);
  assert.equal(caixa.recados.length, 1, 'se a resposta se perdeu, ele vem de novo');
  caixa = await pedir('caixa', { lido: 1 }, leo);
  assert.deepEqual(caixa.recados, []);
  passar(LIMITES.entre + 1);
  await pedir('visitar', { para: leo.id, recado: 'não chega' }, ana);
  await pedir('tirar', { amigo: ana.id }, leo);
  assert.deepEqual((await pedir('caixa', { lido: 1 }, leo)).recados, []);
  assert.equal((await pedir('visitar', { para: leo.id, recado: 'oi?' }, ana)).status, 403);
});

test('o segredo errado não abre nada, e o certo não fica guardado', async () => {
  const { pedir, servidor, leo, ana } = await amigos();
  assert.equal((await pedir('caixa', {}, { id: leo.id, segredo: ana.segredo })).status, 401);
  assert.equal((await pedir('caixa', {})).status, 401);
  assert.equal((await pedir('caixa', {}, { id: 'inventado999', segredo: 'x' })).status, 401);
  const guardado = await servidor.gavetas.get(leo.id)!.get('dados');
  assert.ok(!JSON.stringify(guardado).includes(leo.segredo));
});

test('há limite por dia, por recado e na caixa', async () => {
  const { pedir, passar, leo, ana } = await amigos();
  for (let i = 0; i < LIMITES.recados; i++) {
    assert.equal((await pedir('visitar', { para: leo.id, recado: 'a'.repeat(900) }, ana)).status, 200);
    passar(LIMITES.entre + 1);
  }
  assert.equal((await pedir('visitar', { para: leo.id, recado: 'mais' }, ana)).status, 429);
  const { recados } = await pedir('caixa', { lido: 0 }, leo);
  assert.equal(recados[0].recado.length, LIMITES.recado);
  assert.equal((await pedir('visitar', { para: leo.id, recado: 'x'.repeat(5000) }, ana)).status, 413);
});

test('quem sai some da lista dos amigos', async () => {
  const { pedir, leo, ana } = await amigos();
  assert.equal((await pedir('sair', {}, ana)).status, 200);
  assert.deepEqual((await pedir('caixa', {}, leo)).amigos, []);
  assert.equal((await pedir('caixa', {}, ana)).status, 401);
});

test('pedido estranho é recusado com educação', async () => {
  const { servidor, pedir, leo } = await amigos();
  assert.equal((await atender(new Request('https://x/'), servidor)).status, 404);
  assert.equal((await atender(new Request('https://x/caixa', { method: 'POST', body: '{' }), servidor)).status, 400);
  assert.equal((await pedir('conferir', {}, leo)).status, 404);
});
