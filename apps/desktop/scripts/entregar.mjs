// Deixa o instalador pronto em um lugar fácil de achar, na pasta "instalador" da raiz.
// O nome é sempre o mesmo, sem a versão: é ele que o botão de baixar do README procura na última Release.
import { copyFileSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const programa = fileURLToPath(new URL("..", import.meta.url));
const { version } = JSON.parse(readFileSync(join(programa, "package.json"), "utf8"));
const gerado = join(programa, "src-tauri", "target", "release", "bundle", "nsis", `Pingo_${version}_x64-setup.exe`);
const pasta = join(programa, "..", "..", "instalador");
const destino = join(pasta, "Pingo_x64-setup.exe");

mkdirSync(pasta, { recursive: true });
copyFileSync(gerado, destino);
console.log(`Instalador da versão ${version}: ${destino}`);
