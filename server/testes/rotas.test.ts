import assert from 'node:assert/strict';
import { test } from 'node:test';
import { atender } from '../src/rotas.ts';
import { SENHA, casos } from './casos.ts';
import { naMemoria } from './memoria.ts';

casos('Cloudflare', async () => {
  let relogio = 1_000_000;
  const servidor = naMemoria(SENHA, () => relogio);
  return {
    enviar: (onde, pedido) => atender(new Request(`https://x/${onde}`, pedido), servidor),
    passar: (ms) => (relogio += ms),
    guardado: async () => JSON.stringify(await Promise.all([...servidor.gavetas.values()].map((g) => g.get('dados')))),
  };
});

test('sem a senha configurada, ninguém entra sem convite', async () => {
  const servidor = naMemoria(undefined);
  const pedido = new Request('https://x/entrar', { method: 'POST', body: '{"nome":"X","senha":"undefined"}' });
  assert.equal((await atender(pedido, servidor)).status, 403);
});
