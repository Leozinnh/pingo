// O servidor da visita neste computador, para testar o Pingo sem a Cloudflare: escreve a porta e espera.

import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { atender } from '../src/rotas.ts';
import { naMemoria } from './memoria.ts';

const servidor = naMemoria('senha-de-teste');
const porta = Number(process.argv[2]) || 0;
const http = createServer(async (pedido, resposta) => {
  const partes: Buffer[] = [];
  for await (const parte of pedido) partes.push(parte as Buffer);
  const { method = 'GET', url, headers } = pedido;
  const body = method === 'POST' ? Buffer.concat(partes) : undefined;
  const cabecalhos = { authorization: headers.authorization ?? '' };
  const r = await atender(new Request(`http://local${url}`, { method, body, headers: cabecalhos }), servidor);
  resposta.writeHead(r.status, Object.fromEntries(r.headers)).end(await r.text());
});
http.listen(porta, '127.0.0.1', () => console.log((http.address() as AddressInfo).port));
