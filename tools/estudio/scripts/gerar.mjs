// Gera assets/sprites. Uso: npm run sprites            (tudo)
//                           npm run sprites -- andar   (só o que começa com "andar")
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { abrir } from './navegador.mjs';

const destino = fileURLToPath(new URL('../../../assets/sprites/', import.meta.url));
mkdirSync(destino, { recursive: true });
const filtro = process.argv[2] ?? '';
const { aba, fechar } = await abrir('gerar.html');
try {
  await aba.waitForFunction('window.nomes', { timeout: 30000 });
  const nomes = (await aba.evaluate('window.nomes')).filter(n => n.startsWith(filtro));
  if (!nomes.length) throw new Error(`Nenhuma animação começa com "${filtro}"`);
  const json = destino + 'sprites.json';
  const mapa = filtro && existsSync(json) ? JSON.parse(readFileSync(json, 'utf8')) : {};
  let total = 0;
  for (const nome of nomes) {
    const { info, arquivos } = await aba.evaluate(n => window.gerarUm(n), nome);
    mapa[nome] = info;
    for (const [arquivo, base64] of Object.entries(arquivos)) {
      const dados = Buffer.from(base64, 'base64');
      total += dados.length;
      writeFileSync(destino + arquivo, dados);
    }
    console.log(`${nome}: ${info.quadros} quadros de ${info.largura}x${info.altura}`);
  }
  writeFileSync(json, JSON.stringify(mapa, null, 2) + '\n');
  if (!filtro) writeFileSync(fileURLToPath(new URL('../../../assets/icone.png', import.meta.url)), Buffer.from(await aba.evaluate('window.gerarIcone()'), 'base64'));
  console.log(`Total: ${(total / 1048576).toFixed(1)} MB em assets/sprites`);
} finally {
  await fechar();
}
