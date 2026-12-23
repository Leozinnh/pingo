// Sobe o Vite e abre o Edge (ou Chrome) já instalado, sem janela.
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import puppeteer from 'puppeteer-core';
import { createServer } from 'vite';

const CANDIDATOS = [
  process.env.NAVEGADOR,
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
];

export async function abrir(pagina, tamanho = { width: 1280, height: 900 }) {
  const executablePath = CANDIDATOS.find(c => c && existsSync(c));
  if (!executablePath) throw new Error('Edge ou Chrome não encontrado. Defina a variável NAVEGADOR.');
  const vite = await createServer({ root: fileURLToPath(new URL('..', import.meta.url)), server: { port: 0, hmr: false, watch: null }, logLevel: 'error' });
  await vite.listen();
  const navegador = await puppeteer.launch({ executablePath, headless: true, args: ['--use-angle=d3d11', '--enable-gpu'] });
  const aba = await navegador.newPage();
  await aba.setViewport(tamanho);
  const erros = [];
  aba.on('pageerror', e => { erros.push(e.message); console.error('[página]', e.message); });
  aba.on('console', m => { if (['error', 'warn'].includes(m.type())) console.error('[console]', m.text()); });
  await aba.goto(`http://localhost:${vite.httpServer.address().port}/${pagina}`);
  return { aba, erros, fechar: async () => { await navegador.close(); await vite.close(); } };
}
