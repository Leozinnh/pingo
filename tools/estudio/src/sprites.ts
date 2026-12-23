// Toca os sprites gerados, com a mesma conta que o app fará em Rust:
// cor final = base + LED(R) x cor 1 + LED(G) x cor 2 + LED(B) x cor 3
export interface Folha {
  largura: number; altura: number; colunas: number; quadros: number; fps: number; repete: boolean;
  ancora: { x: number; y: number }; avancoPorCiclo?: number;
}
export type Mapa = Record<string, Folha>;

const ORIGEM = 2; // os arquivos estão em 200%
const ESCALA = Math.min(ORIGEM, devicePixelRatio);
const cache = new Map<string, Promise<[HTMLImageElement, HTMLImageElement]>>();

function imagem(src: string) {
  const i = new Image();
  i.src = src;
  return i.decode().then(() => i);
}

export const carregarMapa = async (): Promise<Mapa> => (await fetch('/sprites/sprites.json')).json();

export function carregar(nome: string) {
  if (!cache.has(nome))
    cache.set(nome, Promise.all([imagem(`/sprites/${nome}.webp`), imagem(`/sprites/${nome}.led.webp`)]));
  return cache.get(nome)!;
}

function corLed(t: number, grupo: number) {
  const h = (t * 0.15 + grupo / 3) % 1, f = (n: number) => {
    const k = (n + h * 12) % 12;
    return 0.6 - 0.38 * Math.max(-1, Math.min(k - 3, 9 - k, 1));
  };
  return [f(0), f(8), f(4)];
}

/** Desenha um quadro no canvas, já com os LEDs coloridos. */
export function desenhar(c: HTMLCanvasElement, f: Folha, [base, led]: [HTMLImageElement, HTMLImageElement], quadro: number, t: number) {
  const l = Math.round(f.largura * ESCALA), a = Math.round(f.altura * ESCALA);
  const L = f.largura * ORIGEM, A = f.altura * ORIGEM;
  if (c.width !== l || c.height !== a) {
    c.width = l; c.height = a;
    c.style.width = f.largura + 'px'; c.style.height = f.altura + 'px';
  }
  const g = c.getContext('2d', { willReadFrequently: true })!;
  const sx = (quadro % f.colunas) * L, sy = Math.floor(quadro / f.colunas) * A;
  g.imageSmoothingQuality = 'high';
  g.clearRect(0, 0, l, a); g.drawImage(led, sx, sy, L, A, 0, 0, l, a);
  const m = g.getImageData(0, 0, l, a).data;
  g.clearRect(0, 0, l, a); g.drawImage(base, sx, sy, L, A, 0, 0, l, a);
  const saida = g.getImageData(0, 0, l, a), d = saida.data;
  const cores = [0, 1, 2].map(i => corLed(t, i));
  for (let i = 0; i < d.length; i += 4) {
    if (!d[i + 3] || !(m[i] | m[i + 1] | m[i + 2])) continue;
    for (let k = 0; k < 3; k++) d[i + k] += m[i] * cores[0][k] + m[i + 1] * cores[1][k] + m[i + 2] * cores[2][k];
  }
  g.putImageData(saida, 0, 0);
}
