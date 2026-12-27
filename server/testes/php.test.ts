import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { request } from 'node:http';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { after, test } from 'node:test';
import { type Montado, SENHA, amigos, casos, pedir } from './casos.ts';
import { type Hospedagem, acharApache, acharPhp, configurar, hospedar } from './php.ts';

const php = acharPhp();
const semPhp = php ? false : 'não achei um PHP 8 com SQLite (diga onde ele está em PINGO_PHP)';
const semApache = semPhp || (acharApache() ? false : 'não achei o Apache (diga a pasta dele em PINGO_APACHE)');
const abertas: Hospedagem[] = [];
after(() => Promise.all(abertas.map((casa) => casa.desligar())));

function nova(subpasta: string): Hospedagem {
  const casa = hospedar(php!, subpasta);
  abertas.push(casa);
  return casa;
}

const ONDE_DO_BANCO = 'pingo-dados';

function mexer<T>(casa: Hospedagem, fazer: (bd: DatabaseSync) => T): T {
  const pasta = join(casa.casa, ONDE_DO_BANCO);
  const bd = new DatabaseSync(join(pasta, readdirSync(pasta).find((nome) => nome.endsWith('.sqlite'))!));
  try {
    return fazer(bd);
  } finally {
    bd.close();
  }
}

/** Sempre o mesmo servidor, esvaziado para cada caso. O tempo passa mudando as horas que estão no banco. */
function montador(subpasta: string, ligar: (casa: Hospedagem) => Promise<string>) {
  let ligado: Promise<{ casa: Hospedagem; endereco: string }> | undefined;
  return async (): Promise<Montado & { casa: Hospedagem; endereco: string }> => {
    ligado ??= (async () => {
      const casa = nova(subpasta);
      const endereco = await ligar(casa);
      await configurar(endereco, casa.pasta, SENHA);
      return { casa, endereco };
    })();
    const { casa, endereco } = await ligado;
    assert.equal((await fetch(`${endereco}/saude`)).status, 200);
    mexer(casa, (bd) => bd.exec('PRAGMA foreign_keys = ON; DELETE FROM contas; DELETE FROM tentativas'));
    return {
      casa,
      endereco,
      enviar: (onde, pedido) => fetch(`${endereco}/${onde}`, pedido),
      passar: (ms) =>
        mexer(casa, (bd) => bd.exec(`UPDATE convites SET ate = ate - ${ms}; UPDATE enviadas SET quando = quando - ${ms};
          UPDATE tentativas SET quando = quando - ${ms}`)),
      guardado: async () =>
        mexer(casa, (bd) => JSON.stringify(['contas', 'amigos', 'recados', 'convites'].map((t) => bd.prepare(`SELECT * FROM ${t}`).all()))),
    };
  };
}

const naRaiz = montador('', (casa) => casa.php());
const comApache = montador('pingo', (casa) => casa.apache(true));
const semRewrite = montador('pingo', async (casa) => `${await casa.apache(false)}/index.php`);

if (!semPhp) {
  casos('PHP', naRaiz);
  casos('PHP, com index.php no endereço', montador('blog/pingo', async (casa) => `${await casa.php()}/index.php`));
}
if (!semApache) {
  casos('Apache em uma subpasta', comApache);
  casos('Apache sem mod_rewrite', semRewrite);
}

test('sem o config.php ninguém entra, e a página de saúde monta um', { skip: semPhp }, async () => {
  const casa = nova('pingo');
  const endereco = await casa.php();
  const entrar = async () => {
    const r = await fetch(`${endereco}/entrar`, { method: 'POST', body: JSON.stringify({ nome: 'X', senha: SENHA }) });
    return { numero: r.status, texto: await r.text() };
  };
  const fechado = async (motivo: RegExp) => {
    const { numero, texto } = await entrar();
    assert.equal(numero, 503);
    assert.match(texto, motivo);
    assert.ok([...JSON.parse(texto).erro].length <= 120, 'o Pingo corta o que passa disso');
    assert.equal((await fetch(endereco)).status, 503);
    const saude = await fetch(`${endereco}/saude`);
    assert.match(await saude.text(), /type="password"/);
  };
  const config = join(casa.pasta, 'config.php');
  await fechado(/Falta configurar/);
  writeFileSync(config, readFileSync(join(casa.pasta, 'config.exemplo.php')));
  await fechado(/Falta a senha/);
  writeFileSync(config, `<?php return ['senha' => '${SENHA}', 'banco' => __DIR__ . '/x.sqlite'];`);
  await fechado(/Falta a senha/);
  writeFileSync(config, "<?php\nreturn ['senha' => 'segredo-na-tela'");
  await fechado(/erro de digitação/);
  assert.doesNotMatch((await entrar()).texto, /segredo-na-tela/);

  await assert.rejects(configurar(endereco, casa.pasta, 'curta'), /12 a 72/);
  const texto = await configurar(endereco, casa.pasta, SENHA);
  assert.ok(!texto.includes(SENHA) && !texto.includes('public_html'));
  const saude = await fetch(`${endereco}/saude`);
  const pagina = await saude.text();
  assert.equal(saude.status, 200, pagina);
  assert.ok(pagina.includes(`value="${endereco}"`) && pagina.includes('fora da pasta do site'));
  assert.ok(existsSync(join(casa.casa, ONDE_DO_BANCO, '.htaccess')));
  assert.equal((await entrar()).numero, 200);
  const depois = await fetch(`${endereco}/saude`, { method: 'POST', body: new URLSearchParams({ senha: 'outra-senha-longa' }) });
  assert.equal(depois.status, 400, 'depois de configurado, ela não monta outro');

  writeFileSync(config, texto.replace(/'banco' => .*/, "'banco' => __DIR__ . '/index.php/nada/x.sqlite',"));
  const { numero, texto: erro } = await entrar();
  assert.equal(numero, 503);
  assert.match(erro, /banco/);
});

for (const [nome, montar] of [['com', comApache], ['sem', semRewrite]] as const) {
  test(`Apache ${nome} mod_rewrite: nenhum arquivo da pasta pode ser baixado`, { skip: semApache }, async () => {
    const { casa, endereco } = await montar();
    const pasta = endereco.replace('/index.php', '');
    // Como fica quando não dá para usar um lugar fora da pasta pública.
    const config = join(casa.pasta, 'config.php');
    const antes = readFileSync(config, 'utf8');
    writeFileSync(config, antes.replace(/'banco' => .*/, "'banco' => __DIR__ . '/dados/visita-sorteado.sqlite',"));
    try {
      const saude = await fetch(`${endereco}/saude`);
      assert.equal(saude.status, 200);
      assert.match(await saude.text(), /dentro da pasta do site/);
      const dados = join(casa.pasta, 'dados');
      assert.ok(existsSync(join(dados, 'visita-sorteado.sqlite')) && existsSync(join(dados, '.htaccess')));
      // Se só um dos dois `.htaccess` valer, ainda assim fica fechado.
      mkdirSync(join(casa.pasta, 'outra'), { recursive: true });
      writeFileSync(join(casa.pasta, 'outra/x.sqlite'), 'SQLite format 3');
      writeFileSync(join(casa.pasta, 'error_log'), 'erros');
      writeFileSync(join(casa.pasta, 'README.md'), 'guia');
      for (const arquivo of [
        'config.php', 'config.exemplo.php', 'config.php.bak', 'CONFIG.PHP', '.htaccess', 'README.md', 'error_log', 'dados/', 'dados', 'outra/',
        'dados/visita-sorteado.sqlite', 'dados/visita-sorteado.sqlite-wal', 'dados/visita%2Dsorteado.sqlite', 'dados/.htaccess', 'outra/x.sqlite',
      ]) {
        const r = await fetch(`${pasta}/${arquivo}`);
        const texto = await r.text();
        assert.ok([403, 404].includes(r.status), `${arquivo}: ${r.status} ${texto.slice(0, 200)}`);
        assert.doesNotMatch(texto, /SQLite format|\$2y\$|erros|guia|Require|Index of/, arquivo);
      }
      assert.equal((await fetch(`${pasta}/`)).status, 404);
    } finally {
      writeFileSync(config, antes);
    }
  });
}

test('quem erra muito espera, e quem já tem conta não percebe', { skip: semPhp }, async () => {
  const m = await naRaiz();
  const { leo } = await amigos(m);
  for (let i = 0; i < 10; i++) {
    const errado = i % 2 ? { nome: 'X', senha: `chute ${i}` } : { nome: 'X', convite: `${leo.id}.chute` };
    assert.equal((await pedir(m, 'entrar', errado)).status, 403);
  }
  assert.equal((await pedir(m, 'entrar', { nome: 'X', senha: 'chute' })).status, 429);
  assert.equal((await pedir(m, 'entrar', { nome: 'X', senha: SENHA })).status, 429, 'nem com a certa, para o chute não valer');
  assert.equal((await pedir(m, 'caixa', {}, leo)).status, 200);
  assert.ok(!mexer(m.casa, (bd) => JSON.stringify(bd.prepare('SELECT * FROM tentativas').all())).includes('127.0.0.1'));
  m.passar(15 * 60 * 1000);
  assert.equal((await pedir(m, 'entrar', { nome: 'Beto', senha: SENHA })).status, 200);
});

test('muitos pedidos ao mesmo tempo não se atropelam', { skip: semPhp }, async () => {
  const m = await naRaiz();
  // Cada `php -S` atende um de cada vez: para dois serem juntos de verdade, são quatro servidores no mesmo banco.
  const servidores = [m.endereco, ...(await Promise.all([1, 2, 3].map(() => m.casa.php())))];
  const em = (i: number): Montado => ({ ...m, enviar: (onde, pedido) => fetch(`${servidores[i % 4]}/${onde}`, pedido) });
  const juntos = async (quantos: number, fazer: (i: number) => ReturnType<typeof pedir>) =>
    (await Promise.all(Array.from({ length: quantos }, (_, i) => fazer(i)))).map((r) => r.status).sort();

  const { leo, ana } = await amigos(m);
  const quem = [ana];
  while (quem.length < 8) {
    const { convite } = await pedir(m, 'convidar', {}, leo);
    quem.push((await pedir(m, 'entrar', { nome: `Amigo ${quem.length}`, convite })) as any);
  }
  assert.deepEqual(await juntos(8, (i) => pedir(em(i), 'visitar', { para: leo.id, recado: `oi ${i}` }, quem[i])), Array(8).fill(200));
  const { recados } = await pedir(m, 'caixa', {}, leo);
  assert.deepEqual(recados.map((r: any) => r.numero), [1, 2, 3, 4, 5, 6, 7, 8]);
  assert.equal(new Set(recados.map((r: any) => r.recado)).size, 8);

  m.passar(5001);
  const mesma = await juntos(4, (i) => pedir(em(i), 'visitar', { para: leo.id, recado: 'oi' }, ana));
  assert.deepEqual(mesma, [200, 429, 429, 429], 'a mesma pessoa só manda uma');
  const { convite } = await pedir(m, 'convidar', {}, leo);
  const mesmoConvite = await juntos(4, (i) => pedir(em(i), 'entrar', { nome: `Y${i}`, convite }));
  assert.deepEqual(mesmoConvite, [200, 403, 403, 403], 'o convite só vale uma vez');
  // As três de cima também contaram.
  const chutes = await juntos(16, (i) => pedir(em(i), 'entrar', { nome: 'X', senha: 'chute' }));
  assert.equal(chutes.filter((numero) => numero === 403).length, 7, 'o limite de tentativas vale mesmo com todas juntas');
});

test('no primeiro acesso, vários juntos criam o banco uma vez só', { skip: semPhp }, async () => {
  const casa = nova('pingo');
  const servidores = await Promise.all([1, 2, 3, 4].map(() => casa.php()));
  await configurar(servidores[0], casa.pasta, SENHA);
  const respostas = await Promise.all(servidores.map((s) => fetch(`${s}/saude`).then((r) => r.status)));
  assert.deepEqual(respostas, [200, 200, 200, 200]);
  assert.equal(mexer(casa, (bd) => bd.prepare('PRAGMA journal_mode').get())!.journal_mode, 'wal');
});

test('funciona no disco que não aceita WAL', { skip: semPhp }, async () => {
  const m = await naRaiz();
  mexer(m.casa, (bd) => bd.exec('PRAGMA journal_mode = DELETE'));
  const { leo, ana } = await amigos(m);
  assert.equal((await pedir(m, 'visitar', { para: leo.id, recado: 'oi' }, ana)).status, 200);
  assert.equal((await pedir(m, 'caixa', { lido: 1 }, leo)).recados.length, 0);
  assert.equal(mexer(m.casa, (bd) => bd.prepare('PRAGMA journal_mode').get())!.journal_mode, 'delete');
  mexer(m.casa, (bd) => bd.exec('PRAGMA journal_mode = WAL'));
});

test('só atende por HTTPS, menos neste computador', { skip: semPhp }, async () => {
  const { endereco } = await naRaiz();
  // O `fetch` não deixa trocar o Host.
  const de = (headers: Record<string, string>) =>
    new Promise<number>((pronto, falhou) => {
      request(`${endereco}/caixa`, { method: 'POST', headers }, (r) => pronto(r.resume().statusCode!)).on('error', falhou).end('{}');
    });
  assert.equal(await de({ host: 'site.com.br' }), 403);
  assert.equal(await de({ host: '127.0.0.1.site.com.br' }), 403);
  assert.equal(await de({ host: 'site.com.br', 'x-forwarded-proto': 'http' }), 403);
  assert.equal(await de({ host: 'site.com.br', 'x-forwarded-proto': 'https' }), 401);
  assert.equal(await de({}), 401);
});
