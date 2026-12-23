import { defineConfig } from "vite";

const pagina = (nome: string) => new URL(nome, import.meta.url).pathname.replace(/^\/(?=[A-Z]:)/i, "");

export default defineConfig({
  build: {
    // Só roda no navegador do Windows, que está sempre em dia.
    target: "esnext",
    rolldownOptions: { input: [pagina("index.html"), pagina("ouvido.html")] },
  },
});
