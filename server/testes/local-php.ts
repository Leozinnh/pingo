// O servidor da visita em PHP neste computador, em uma subpasta: escreve o endereço e espera a entrada fechar (Ctrl+C também serve).
// Sem um PHP com SQLite, escreve uma linha vazia e sai.

import { acharPhp, configurar, hospedar } from './php.ts';

const php = acharPhp();
if (!php) {
  console.log('');
} else {
  const casa = hospedar(php, 'pingo');
  const endereco = await casa.php();
  await configurar(endereco, casa.pasta, 'senha-de-teste');
  const sair = async () => {
    await casa.desligar();
    process.exit();
  };
  process.stdin.on('end', sair).resume();
  process.on('SIGINT', sair);
  console.log(endereco);
}
