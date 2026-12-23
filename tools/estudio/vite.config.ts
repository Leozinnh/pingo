import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

export default defineConfig({
  // os sprites ficam fora do estúdio; aqui eles aparecem na raiz do site
  publicDir: fileURLToPath(new URL('../../assets', import.meta.url)),
  server: { port: 5180, strictPort: false },
});
