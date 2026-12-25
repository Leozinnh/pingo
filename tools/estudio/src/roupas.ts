// Roupas de época: vão por cima de qualquer animação, sem mudar a pose.
import * as THREE from 'three';
import { type V3, capsula, esfera, retalho, torno, toro, tubo } from './formas';
import type { Pingo } from './modelo';

export const ROUPAS = ['natal', 'junina', 'aniversario'] as const;
export type Roupa = (typeof ROUPAS)[number];

/** Animações que já trazem a própria roupa ou um chapéu. */
export const SEM_ROUPA = (nome: string) => /^(hacker|magica)/.test(nome);

const PI = Math.PI;
const { clamp } = THREE.MathUtils;
/** Sorteio que dá sempre o mesmo resultado: os quadros precisam sair iguais. */
const acaso = (n: number) => { const v = Math.sin(n * 127.1 + 311.7) * 43758.5453; return v - Math.floor(v); };

const material = (cor: number, aspereza: number, extra: THREE.MeshPhysicalMaterialParameters = {}) =>
  new THREE.MeshPhysicalMaterial({ color: cor, roughness: aspereza, ...extra });

function textura(l: number, a: number, pintar: (g: CanvasRenderingContext2D) => void, repete?: [number, number]) {
  const c = document.createElement('canvas');
  c.width = l; c.height = a;
  pintar(c.getContext('2d')!);
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8;
  if (repete) { t.wrapS = t.wrapT = THREE.RepeatWrapping; t.repeat.set(...repete); }
  return t;
}

function por(pai: THREE.Object3D, geo: THREE.BufferGeometry, mat: THREE.Material, pos: V3 = [0, 0, 0], esc: V3 = [1, 1, 1], rot?: V3) {
  const m = new THREE.Mesh(geo, mat);
  m.position.set(...pos); m.scale.set(...esc);
  if (rot) m.rotation.set(...rot);
  m.castShadow = m.receiveShadow = true;
  pai.add(m);
  return m;
}

/** Bola ou rolo de pelúcia: a superfície fica toda irregular. */
function felpudo(geo: THREE.BufferGeometry, quanto: number) {
  const g = geo.clone(), pos = g.attributes.position, nor = g.attributes.normal;
  for (let i = 0; i < pos.count; i++) {
    const [x, y, z] = [pos.getX(i), pos.getY(i), pos.getZ(i)];
    const onda = Math.sin(x * 1.9 + z * 0.7) + Math.sin(y * 2.3 - x * 0.9) + Math.sin(z * 2.1 + y * 1.1);
    const d = (onda / 3) * quanto;
    pos.setXYZ(i, x + nor.getX(i) * d, y + nor.getY(i) * d, z + nor.getZ(i) * d);
  }
  g.computeVertexNormals();
  return g;
}

function gorro(cabeca: THREE.Object3D) {
  const g = new THREE.Group();
  const veludo = material(0xd9152b, 0.8, { sheen: 0.8, sheenRoughness: 0.45, sheenColor: new THREE.Color(0xff8a8a), side: THREE.DoubleSide });
  const pelo = material(0xffffff, 0.95, { sheen: 0.4, sheenColor: new THREE.Color(0xffffff) });
  // sobe cobrindo o arco do headset e o topete, e cai para um lado
  const altura: [number, number][] = [[0, 38], [0.16, 38.5], [0.34, 33], [0.5, 25], [0.68, 16], [0.86, 9], [1, 5]];
  const raio = (t: number) => {
    const i = Math.max(1, altura.findIndex(a => a[0] >= t)), [a, b] = [altura[i - 1], altura[i]];
    return THREE.MathUtils.lerp(a[1], b[1], THREE.MathUtils.smoothstep(t, a[0], b[0]) * 0.4 + 0.6 * ((t - a[0]) / (b[0] - a[0])));
  };
  por(g, tubo([[0, 0, 0], [0, 12, 0], [3, 25, -1], [14, 34, -2], [29, 34, -1], [42, 24, 2], [48, 10, 5]], raio, 48, 90), veludo, [0, 0, 0], [1, 1, 0.92]);
  por(g, felpudo(toro(36.5, 6.6), 0.9), pelo, [0, 0, 0], [1, 0.92, 1.05], [PI / 2, 0, 0]);
  por(g, felpudo(new THREE.SphereGeometry(9.5, 48, 32), 1), pelo, [48, 5, 6]);
  g.position.set(0, 17, -1);
  g.rotation.set(-0.2, 0, 0);
  cabeca.add(g);
  return g;
}

function palha(cabeca: THREE.Object3D, corpo: THREE.Object3D) {
  const g = new THREE.Group();
  // tranças em volta, de tom suave: riscos finos demais viram chuvisco e pesam no arquivo
  const trama = (repete: [number, number]) => textura(128, 128, c => {
    c.fillStyle = '#ecc46b'; c.fillRect(0, 0, 128, 128);
    for (let y = 0; y < 2; y++) for (let x = 0; x < 4; x++) {
      c.fillStyle = (x + y) % 2 ? '#f5d587' : '#dcab4c';
      c.beginPath(); c.ellipse(x * 32 + 16, y * 64 + 32, 17, 24, y ? 0.5 : -0.5, 0, 2 * PI); c.fill();
    }
  }, repete);
  const aba = new THREE.MeshPhysicalMaterial({ map: trama([16, 2.5]), roughness: 0.85, side: THREE.DoubleSide });
  const copa = new THREE.MeshPhysicalMaterial({ map: trama([12, 2.5]), roughness: 0.85, side: THREE.DoubleSide });
  const fiapo = material(0xf1cd78, 0.85);

  // aba larga, desfiada na beira
  const geo = new THREE.RingGeometry(30, 58, 144, 10);
  const pos = geo.attributes.position;
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i), y = pos.getY(i), r = Math.hypot(x, y), a = Math.atan2(y, x);
    const fora = (r - 30) / 28;
    const dente = fora > 0.95 ? 1 + (acaso(Math.round((a + PI) * 40)) - 0.5) * 0.07 : 1;
    pos.setXYZ(i, x * dente, Math.sin(a * 3 + 0.6) * 1.8 * fora - fora ** 2 * 4.5 + Math.abs(Math.cos(a)) * 5 * fora ** 2, -y * dente);
  }
  // o anel traz o desenho em x e y; aqui ele dá a volta na aba
  const uv = geo.attributes.uv;
  for (let i = 0; i < uv.count; i++) {
    const x = pos.getX(i), z = pos.getZ(i);
    uv.setXY(i, Math.atan2(z, x) / (2 * PI) + 0.5, (Math.hypot(x, z) - 30) / 28);
  }
  geo.computeVertexNormals();
  por(g, geo, aba);
  por(g, torno([[37.5, -1], [37.5, 8], [36.5, 18], [34, 25], [27, 29.5], [14, 31], [0.01, 30.5]]), copa, [0, 0, 0], [1, 1, 0.95]);
  por(g, torno([[38.3, 0.5], [38.6, 4], [38.2, 8.5]]), material(0xd7263d, 0.6, { side: THREE.DoubleSide }), [0, 0, 0], [1, 1, 0.95]);
  for (let i = 0; i < 26; i++) {
    const a = acaso(i) * 2 * PI, r = 55 + acaso(i + 50) * 3;
    por(g, capsula(0.55, 5 + acaso(i + 90) * 5), fiapo, [Math.cos(a) * r, -3 + Math.abs(Math.cos(a)) * 5, Math.sin(a) * r], [1, 1, 1], [PI / 2, 0, -a + PI / 2 + (acaso(i + 20) - 0.5) * 1.2]);
  }
  g.position.set(0, 19, -2);
  g.rotation.set(-0.2, 0, -0.06);
  cabeca.add(g);

  // lenço xadrez no pescoço, por cima do moletom
  const xadrez = (repete: [number, number]) => new THREE.MeshPhysicalMaterial({
    roughness: 0.75, side: THREE.DoubleSide,
    map: textura(128, 128, c => {
      c.fillStyle = '#fff4f0'; c.fillRect(0, 0, 128, 128);
      c.fillStyle = 'rgba(214,28,52,.62)'; c.fillRect(0, 0, 64, 128); c.fillRect(0, 0, 128, 64);
    }, repete),
  });
  const lenco = new THREE.Group();
  const frente = (x: number, y: number) => 0.93 * Math.sqrt(Math.max(0, (38.2 - Math.max(0, y - 58) * 0.36) ** 2 - x * x));
  por(lenco, retalho(v => 2 + 44 * v, 57, 84, frente, 3.2), xadrez([5, 4]), [0, 0, 1.2]);
  por(lenco, toro(26, 5.4), xadrez([26, 3]), [0, 84.5, 0], [1, 0.98, 0.95], [PI / 2 + 0.1, 0, 0]);
  corpo.add(lenco);
  return [g, lenco];
}

function festa(cabeca: THREE.Object3D) {
  const g = new THREE.Group();
  const listras = textura(512, 256, c => {
    const cores = ['#ff4fa3', '#ffd23f', '#38c8ff', '#7cf07c'];
    for (let i = -8; i < 16; i++) {
      c.fillStyle = cores[((i % 4) + 4) % 4];
      c.beginPath(); c.moveTo(i * 64, 256); c.lineTo(i * 64 + 64, 256); c.lineTo(i * 64 + 192, 0); c.lineTo(i * 64 + 128, 0); c.fill();
    }
  });
  const papel = new THREE.MeshPhysicalMaterial({ map: listras, roughness: 0.45, clearcoat: 0.4, side: THREE.DoubleSide });
  por(g, new THREE.CylinderGeometry(1.2, 18, 38, 64, 1, true), papel, [0, 19, 0]);
  por(g, felpudo(toro(18, 3), 0.6), material(0xffffff, 0.9), [0, 0.5, 0], [1, 1, 1], [PI / 2, 0, 0]);
  const tiras = [0xff4fa3, 0xffd23f, 0x38c8ff].map(c => material(c, 0.6));
  for (let i = 0; i < 18; i++) {
    const a = i * 2.4, b = 0.25 + acaso(i) * 1.1;
    const d: V3 = [Math.cos(a) * Math.sin(b), Math.cos(b), Math.sin(a) * Math.sin(b)];
    por(g, tubo([[0, 38, 0], [d[0] * 5, 38 + d[1] * 6, d[2] * 5], [d[0] * 10, 37 + d[1] * 8, d[2] * 10]], 1.1, 8, 10), tiras[i % 3]);
  }
  por(g, esfera, tiras[1], [0, 38.5, 0], [3, 3, 3]);
  g.position.set(-5, 36.5, -7);
  g.rotation.set(-0.12, 0, 0.17);
  cabeca.add(g);
  return g;
}

const guardadas = new WeakMap<Pingo, Record<Roupa, THREE.Object3D[]>>();

/** Veste (ou tira, com `null`). Vale para a pose atual: chame depois de cada pose. */
export function vestirRoupa(p: Pingo, qual: Roupa | null) {
  if (!guardadas.has(p)) guardadas.set(p, { natal: [gorro(p.cabeca)], junina: palha(p.cabeca, p.corpo), aniversario: [festa(p.cabeca)] });
  const todas = guardadas.get(p)!;
  for (const r of ROUPAS) for (const peca of todas[r]) peca.visible = r === qual;
  if (!qual) return;
  // o chapéu amassa e balança junto com o topete, que some por baixo dele
  const chapeu = todas[qual][0];
  chapeu.scale.y = clamp(p.topete.scale.y, 0.3, 1.15);
  chapeu.rotation.z = (qual === 'aniversario' ? 0.17 : qual === 'junina' ? -0.06 : 0) + p.topete.rotation.z * 0.5;
  if (qual !== 'aniversario') p.topete.visible = false;
}
