import { abrir } from './navegador.mjs';
const [saida, consulta, l = 1440, a = 1060] = process.argv.slice(2);
const { aba, fechar } = await abrir('foto.html?' + consulta, { width: +l, height: +a });
try { await aba.waitForFunction('window.pronto', { timeout: 30000 }); await new Promise(r => setTimeout(r, 300)); await aba.screenshot({ path: saida }); } finally { await fechar(); }
