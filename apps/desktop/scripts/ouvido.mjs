// Prepara o whisper-cli.exe, que transforma a fala em texto e vai dentro do instalador.
// Baixa o código do whisper.cpp numa edição fixa e compila sem depender de nada instalado.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ORIGEM = "https://github.com/ggml-org/whisper.cpp";
const VERSAO = "v1.9.6";
const EDICAO = "96ec4d9823e9d0211944172da35f9f29134af990";

const raiz = fileURLToPath(new URL("..", import.meta.url));
const pasta = join(raiz, "src-tauri", "target", "ouvido");
const codigo = join(pasta, "codigo");
const obra = join(pasta, "obra");
const pronto = join(pasta, `${EDICAO}.exe`);
const destino = join(pasta, "whisper-cli.exe");

const rodar = (programa, ...argumentos) => execFileSync(programa, argumentos, { stdio: "inherit" });
const ler = (programa, ...argumentos) => execFileSync(programa, argumentos, { encoding: "utf8" }).trim();

/** O cmake vem com as ferramentas do Visual C++, mas fora do PATH. */
function cmake() {
  const vswhere = join(process.env["ProgramFiles(x86)"], "Microsoft Visual Studio", "Installer", "vswhere.exe");
  const onde = "Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe";
  const vs = ler(vswhere, "-latest", "-products", "*", "-property", "installationPath");
  const dele = join(vs, onde);
  return existsSync(dele) ? dele : "cmake";
}

/**
 * O Windows entrega os textos ao programa na codificação antiga, e os acentos da dica e das pastas chegariam
 * quebrados. Com o manifesto, tudo é UTF-8.
 */
function falarUtf8(exe) {
  const kits = join(process.env["ProgramFiles(x86)"], "Windows Kits", "10", "bin");
  const mt = readdirSync(kits).sort().reverse().map((versao) => join(kits, versao, "x64", "mt.exe")).find(existsSync);
  if (!mt) throw new Error(`Não achei o mt.exe em ${kits}: ele vem com o SDK do Windows.`);
  rodar(mt, "-nologo", "-manifest", join(raiz, "src-tauri", "instalador", "utf8.manifest"), `-updateresource:${exe};#1`);
}

if (!existsSync(pronto)) {
  mkdirSync(pasta, { recursive: true });
  for (const velha of [codigo, obra]) rmSync(velha, { recursive: true, force: true });
  rodar("git", "clone", "--quiet", "--depth", "1", "--branch", VERSAO, "-c", "advice.detachedHead=false", ORIGEM, codigo);
  const veio = ler("git", "-C", codigo, "rev-parse", "HEAD");
  if (veio !== EDICAO) throw new Error(`O whisper.cpp ${VERSAO} mudou: esperava ${EDICAO} e veio ${veio}.`);

  const programa = cmake();
  const opcoes = {
    BUILD_SHARED_LIBS: "OFF",
    CMAKE_MSVC_RUNTIME_LIBRARY: "MultiThreaded",
    CMAKE_POLICY_DEFAULT_CMP0091: "NEW",
    // O mesmo programa serve para qualquer processador com AVX2, e não só para este.
    GGML_NATIVE: "OFF",
    GGML_AVX2: "ON",
    GGML_FMA: "ON",
    GGML_F16C: "ON",
    GGML_BMI2: "ON",
    GGML_OPENMP: "OFF",
    WHISPER_BUILD_TESTS: "OFF",
    WHISPER_BUILD_SERVER: "OFF",
    WHISPER_BUILD_EXAMPLES: "ON",
  };
  const escolhas = Object.entries(opcoes).map(([nome, valor]) => `-D${nome}=${valor}`);
  rodar(programa, "-S", codigo, "-B", obra, "-A", "x64", ...escolhas);
  rodar(programa, "--build", obra, "--config", "Release", "--target", "whisper-cli", "--parallel");
  copyFileSync(join(obra, "bin", "Release", "whisper-cli.exe"), pronto);
}
copyFileSync(pronto, destino);
falarUtf8(destino);
console.log(`Ouvido pronto: ${destino}`);
