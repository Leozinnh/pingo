// Gera assets/roupas, por cima dos sprites que já existem.
// Uso: npm run roupas -- natal            (natal, junina, aniversario, ano-novo, carnaval, pascoa,
//                                          halloween ou programador)
//      npm run roupas -- natal parado     (só o que começa com "parado"; o resto fica como está)
//
// Cada roupa vira um pacote só, com todas as imagens em sequência, e um índice em JSON
// dizendo onde cada uma começa e quanto ocupa.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { abrir } from './navegador.mjs';

const assets = fileURLToPath(new URL('../../../assets/', import.meta.url));
const [roupa, filtro = ''] = process.argv.slice(2);
const ROUPAS = ['natal', 'junina', 'aniversario', 'ano-novo', 'carnaval', 'pascoa', 'halloween', 'programador'];
if (!ROUPAS.includes(roupa)) throw new Error(`Diga a roupa: ${ROUPAS.join(', ')}`);
mkdirSync(assets + 'roupas', { recursive: true });
const pacote = `${assets}roupas/${roupa}.bin`, indice = `${assets}roupas/${roupa}.json`;
const fichas = JSON.parse(readFileSync(assets + 'sprites/sprites.json', 'utf8'));

/** nome → { info, imagens: [roupa, leds] } */
const pecas = {};
if (filtro && existsSync(pacote)) {
  const tudo = readFileSync(pacote);
  for (const [nome, { imagens, ...info }] of Object.entries(JSON.parse(readFileSync(indice, 'utf8'))))
    pecas[nome] = { info, imagens: imagens.map(([de, quanto]) => tudo.subarray(de, de + quanto)) };
}

const { aba, fechar } = await abrir('gerar.html');
try {
  await aba.waitForFunction('window.nomes', { timeout: 30000 });
  const nomes = (await aba.evaluate('window.nomesComRoupa')).filter(n => n.startsWith(filtro));
  if (!nomes.length) throw new Error(`Nenhuma animação começa com "${filtro}"`);
  for (const nome of nomes) {
    if (!fichas[nome]) { console.error(`PULEI ${nome}: ainda não tem sprites (npm run sprites)`); continue; }
    let peca;
    try {
      peca = await aba.evaluate((n, r, a) => window.gerarRoupa(n, r, a), nome, roupa, fichas[nome].ancora);
    } catch (e) {
      // uma que não coube não derruba as outras: nela o Pingo aparece sem a roupa
      console.error(`FALHOU ${nome}: ${e.message.split('\n')[0]}`);
      process.exitCode = 1;
      continue;
    }
    const { info, arquivos } = peca;
    pecas[nome] = { info, imagens: arquivos.map(a => Buffer.from(a, 'base64')) };
    console.log(`${nome}: ${info.largura}x${info.altura} em ${info.x},${info.y}, ${(pecas[nome].imagens.reduce((s, i) => s + i.length, 0) / 1024).toFixed(0)} KB`);
  }
} finally {
  await fechar();
}

let fim = 0;
const mapa = {}, partes = [];
for (const nome of Object.keys(pecas).sort()) {
  const { info, imagens } = pecas[nome];
  mapa[nome] = { ...info, imagens: imagens.map(i => { const de = fim; fim += i.length; partes.push(i); return [de, i.length]; }) };
}
writeFileSync(pacote, Buffer.concat(partes));
writeFileSync(indice, JSON.stringify(mapa, null, 1) + '\n');
console.log(`Total: ${(fim / 1048576).toFixed(1)} MB em assets/roupas/${roupa}.bin`);
