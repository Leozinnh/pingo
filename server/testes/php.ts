// Põe a pasta `php/` para funcionar de verdade em uma pasta temporária, com o PHP e o Apache que o computador já tiver.

import { type ChildProcess, spawn, spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import type { AddressInfo } from 'node:net';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const SERVER = join(dirname(fileURLToPath(import.meta.url)), '..');
const espera = (ms: number) => new Promise((pronto) => setTimeout(pronto, ms));
const barras = (caminho: string) => caminho.replaceAll('\\', '/');

function pastas(dentro: string): string[] {
  return existsSync(dentro) ? readdirSync(dentro).map((nome) => join(dentro, nome)) : [];
}

export interface Php {
  programa: string;
  opcoes: string[];
}

/** Um PHP com SQLite. Não usa nem muda o `php.ini` do computador, a não ser que só assim funcione. */
export function acharPhp(): Php | undefined {
  const lugares = [process.env.PINGO_PHP, ...pastas('C:/laragon/bin/php').map((p) => join(p, 'php.exe')), 'C:/xampp/php/php.exe', 'php'];
  for (const programa of lugares) {
    if (!programa || (programa !== 'php' && !existsSync(programa))) continue;
    const semIni = ['-n', '-d', `extension_dir=${join(dirname(programa), 'ext')}`, '-d', 'extension=pdo_sqlite'];
    for (const opcoes of [semIni, []]) {
      const teste = "exit(PHP_VERSION_ID >= 80000 && extension_loaded('pdo_sqlite') ? 0 : 1);";
      if (spawnSync(programa, [...opcoes, '-r', teste], { windowsHide: true }).status === 0) return { programa, opcoes };
    }
  }
}

/** A pasta do Apache. Ele é usado com ajustes próprios, em outra porta, sem encostar no que já estiver ligado. */
export function acharApache(): string | undefined {
  const lugares = [process.env.PINGO_APACHE, ...pastas('C:/laragon/bin/apache'), 'C:/xampp/apache'];
  return lugares.find((pasta) => pasta && existsSync(join(pasta, 'bin/httpd.exe')));
}

export interface Hospedagem {
  /** A pasta de quem hospeda. O site fica em `public_html`, dentro dela. */
  casa: string;
  /** Onde estão o `index.php` e o `config.php`. */
  pasta: string;
  /** Liga mais um servidor para os mesmos arquivos e devolve o endereço da pasta. */
  php(): Promise<string>;
  apache(comRewrite: boolean): Promise<string>;
  desligar(): Promise<void>;
}

let quantas = 0;

export function hospedar(php: Php, subpasta: string): Hospedagem {
  const casa = join(SERVER, '../.cache/teste-php', `${process.pid}-${quantas++}`);
  const site = join(casa, 'public_html');
  const pasta = join(site, subpasta);
  mkdirSync(pasta, { recursive: true });
  for (const nome of ['index.php', '.htaccess', 'config.exemplo.php']) cpSync(join(SERVER, 'php', nome), join(pasta, nome));
  const ligados: ChildProcess[] = [];

  async function ligar(programa: string, opcoes: string[], porta: number): Promise<string> {
    const filho = spawn(programa, opcoes, { cwd: site, windowsHide: true, stdio: 'ignore' });
    ligados.push(filho);
    const endereco = `http://127.0.0.1:${porta}`;
    for (let i = 0; i < 100 && filho.exitCode === null; i++) {
      if (await fetch(endereco).then((r) => r.text(), () => undefined) !== undefined) return subpasta ? `${endereco}/${subpasta}` : endereco;
      await espera(50);
    }
    throw new Error(`não consegui ligar ${programa}`);
  }

  return {
    casa,
    pasta,
    async php() {
      const porta = await portaLivre();
      return ligar(php.programa, [...php.opcoes, '-S', `127.0.0.1:${porta}`, '-t', site, join(pasta, 'index.php')], porta);
    },
    async apache(comRewrite) {
      const porta = await portaLivre();
      const raiz = acharApache()!;
      const doPhp = dirname(php.programa);
      writeFileSync(join(casa, 'php.ini'), `extension_dir="${join(doPhp, 'ext')}"\nextension=pdo_sqlite\n`);
      const modulos = ['authz_core', 'dir', 'mime', 'alias', 'actions', 'cgi', 'env', 'setenvif', 'autoindex', ...(comRewrite ? ['rewrite'] : [])];
      const ajustes = join(casa, `httpd-${porta}.conf`);
      // O PHP como CGI é o caso mais difícil: é nele que o Apache esconde o cabeçalho com a chave.
      writeFileSync(ajustes, `ServerRoot "${barras(raiz)}"
${modulos.map((nome) => `LoadModule ${nome}_module modules/mod_${nome}.so`).join('\n')}
Listen 127.0.0.1:${porta}
ServerName 127.0.0.1
PidFile "${barras(casa)}/httpd-${porta}.pid"
ErrorLog "${barras(casa)}/httpd-${porta}.log"
TypesConfig conf/mime.types
DocumentRoot "${barras(site)}"
<Directory "${barras(site)}">
  AllowOverride All
  Options Indexes FollowSymLinks
  Require all granted
</Directory>
<Directory "${barras(doPhp)}">
  Require all granted
</Directory>
SetEnv PHPRC "${barras(casa)}"
ScriptAlias /cgi-do-php/ "${barras(doPhp)}/"
Action application/x-httpd-php /cgi-do-php/php-cgi.exe
<FilesMatch "\\.php$">
  SetHandler application/x-httpd-php
</FilesMatch>
`);
      return ligar(join(raiz, 'bin/httpd.exe'), ['-X', '-f', ajustes], porta);
    },
    async desligar() {
      for (const filho of ligados) {
        if (filho.exitCode !== null) continue;
        const fim = new Promise((pronto) => filho.once('exit', pronto));
        filho.kill();
        await fim;
      }
      rmSync(casa, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
    },
  };
}

/** Pede o `config.php` à página de saúde, como o dono faria, e grava. Devolve o texto dele. */
export async function configurar(endereco: string, pasta: string, senha: string): Promise<string> {
  const pagina = await (await fetch(`${endereco}/saude`, { method: 'POST', body: new URLSearchParams({ senha }) })).text();
  const escapado = /<textarea[^>]*>([^<]*)<\/textarea>/.exec(pagina)?.[1];
  if (!escapado) throw new Error(`a página não montou o config.php: ${pagina}`);
  const texto = escapado.replaceAll('&#039;', "'").replaceAll('&lt;', '<').replaceAll('&gt;', '>').replaceAll('&amp;', '&');
  writeFileSync(join(pasta, 'config.php'), texto);
  return texto;
}

async function portaLivre(): Promise<number> {
  const teste = createServer();
  await new Promise<void>((pronto) => teste.listen(0, '127.0.0.1', pronto));
  const { port } = teste.address() as AddressInfo;
  await new Promise((pronto) => teste.close(pronto));
  return port;
}
