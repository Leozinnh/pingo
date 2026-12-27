// Roupas de época: vão por cima de qualquer animação, sem mudar a pose.
import * as THREE from 'three';
import { type V3, bico, capsula, esfera, estrela, retalho, torno, toro, tubo } from './formas';
import type { Pingo } from './modelo';

export const ROUPAS = ['natal', 'junina', 'aniversario', 'ano-novo', 'carnaval', 'pascoa', 'halloween', 'programador'] as const;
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

/** O instante da animação, para as peças que se mexem sozinhas. */
export interface Momento {
  /** De 0 a 1, do começo ao fim da animação. */
  u: number;
  segundos: number;
}

/** Quantas voltas inteiras cabem na animação: assim a última emenda na primeira. */
const voltas = (m: Momento, porSegundo: number) => Math.max(1, Math.round(m.segundos * porSegundo));

const DOURADO = { metalness: 0.75, clearcoat: 0.6, emissive: new THREE.Color(0x7a4a00), emissiveIntensity: 0.55 };

/** z da frente do moletom, com folga para o que fica por cima dele. */
const barriga = (x: number, y: number) => 0.93 * Math.sqrt(Math.max(0, (38.2 - Math.max(0, y - 58) * 0.36) ** 2 - x * x));

function grupo(pai: THREE.Object3D, pos: V3 = [0, 0, 0], rot: V3 = [0, 0, 0]) {
  const g = new THREE.Group();
  g.position.set(...pos); g.rotation.set(...rot);
  pai.add(g);
  return g;
}

/** Aba de chapéu: sobe nos lados e desce um pouco na frente e atrás. */
function aba(dentro: number, fora: number, sobe: number, desce: number) {
  const geo = torno([[dentro, 0.9], [(dentro + fora) / 2, 0.9], [fora - 1.5, 0.8], [fora, 0], [fora - 1.5, -0.8], [(dentro + fora) / 2, -0.9], [dentro, -0.9]]);
  const pos = geo.attributes.position;
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i), z = pos.getZ(i), r = Math.hypot(x, z), f = Math.max(0, (r - dentro) / (fora - dentro));
    pos.setY(i, pos.getY(i) + f * f * (sobe * (x / r) ** 2 - desce * (z / r) ** 2));
  }
  geo.computeVertexNormals();
  return geo;
}

/** Bolso cheio, por cima do bolso do moletom: o que está nele aparece por trás da beira. */
function bolso(corpo: THREE.Object3D) {
  const pano = material(0x5a1fc0, 0.88, { sheen: 0.6, sheenRoughness: 0.5, sheenColor: new THREE.Color(0xb79bff) });
  por(corpo, retalho(v => 45 - 11 * v, 38, 54.5, (x, y) => barriga(x, y) + 1.5 + 3.4 * clamp((y - 40) / 12, 0, 1), 2.2), pano);
}

/** Cartola azul com estrelas, fogos e uma taça presa na faixa; serpentinas no pescoço. */
function reveillon(cabeca: THREE.Object3D, corpo: THREE.Object3D) {
  const g = grupo(cabeca, [0, 19, -2], [-0.2, 0, -0.05]);
  const cetim = material(0x2350c8, 0.38, { clearcoat: 0.5, clearcoatRoughness: 0.35, side: THREE.DoubleSide });
  const ouro = material(0xffc93c, 0.3, DOURADO);
  const branco = material(0xffffff, 0.4, { emissive: 0xffffff, emissiveIntensity: 0.25 });
  const azul = material(0x5fd0ff, 0.4, { emissive: 0x1d8fd0, emissiveIntensity: 0.4 });
  const achata: V3 = [1, 1, 0.95];
  por(g, aba(36, 53, 7, 1.5), cetim, [0, 0, 0], achata);
  por(g, torno([[37.4, -1], [36.6, 10], [37, 24], [39.6, 36]]), cetim, [0, 0, 0], achata);
  por(g, torno([[39.6, 36], [39.4, 37.6], [37.5, 38.4], [30, 38.6], [12, 38.4], [0.01, 38.4]]), cetim, [0, 0, 0], achata);
  por(g, torno([[38.2, 0.6], [38, 5], [37.7, 10]]), Object.assign(ouro.clone(), { side: THREE.DoubleSide }), [0, 0, 0], achata);
  // estrelas espalhadas pela copa, sempre de pé e viradas para fora
  for (let i = 0; i < 10; i++) {
    const a = i * 2.4 + 0.5, y = 17 + ((i * 7) % 15), r = 37.2 + Math.max(0, y - 24) * 0.17;
    const t = 3 + acaso(i) * 1.4;
    por(g, estrela(t, t * 0.46, 0.5), i % 3 ? ouro : branco, [Math.sin(a) * r, y, Math.cos(a) * r * 0.95], [1, 1, 1], [0, a, acaso(i + 9)]);
  }
  por(g, estrela(7, 3.3, 2), branco, [0, 6.5, 37.4], [1, 1, 1], [-0.05, 0, 0.12]);

  // os fogos: raios que abrem e fecham, com uma bolinha na ponta
  const fogos = grupo(g, [27, 11, 26], [0.45, 0, -0.5]), quantos = 15;
  for (let i = 0; i < quantos; i++) {
    const a = i * 2.4, b = 0.12 + Math.sqrt(i / quantos) * 1.25, l = 21 * (0.78 + acaso(i) * 0.4);
    const raio = grupo(fogos);
    raio.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), new THREE.Vector3(Math.cos(a) * Math.sin(b), Math.cos(b), Math.sin(a) * Math.sin(b)));
    const cor = [ouro, branco, azul][i % 3];
    por(raio, new THREE.CylinderGeometry(0.75, 0.5, l, 8), cor, [0, l / 2, 0]);
    por(raio, esfera, cor, [0, l, 0], [2.2, 2.2, 2.2]);
  }

  // taça de espumante, presa na faixa do outro lado
  const taca = grupo(g, [-35, 4, 18], [0.14, 0, 0.4]);
  const vidro = material(0xe8f6ff, 0.08, { transparent: true, opacity: 0.45, clearcoat: 1, side: THREE.DoubleSide });
  por(taca, torno([[5, 0], [4.6, 0.7], [0.9, 1.4], [0.8, 8], [1.4, 10], [4.4, 14], [5.2, 21], [4.9, 28]]), vidro);
  por(taca, torno([[0.01, 10.6], [1.2, 10.8], [3.9, 14.2], [4.7, 21], [4.6, 24], [0.01, 24]]), material(0xffc540, 0.25, { emissive: 0xd98a00, emissiveIntensity: 0.4 }));
  for (let i = 0; i < 4; i++) por(taca, esfera, branco, [Math.sin(i * 2) * 2.4, 25 + (i % 2) * 1.6, Math.cos(i * 2) * 2.4], [1.5, 1.5, 1.5]);

  const s = grupo(corpo);
  const cores = [ouro, branco, azul];
  // três fitas trançadas em volta da gola
  cores.forEach((cor, n) => {
    const pts = Array.from({ length: 73 }, (_, i): V3 => {
      const a = (i / 72) * 2 * PI, t = a * 6 + (n * 2 * PI) / 3, r = 27.4 + Math.cos(t) * 2.8;
      return [Math.sin(a) * r, 84.6 + Math.sin(t) * 2.8 - Math.cos(a) * 2.6, Math.cos(a) * r * 0.97];
    });
    por(s, tubo(pts, 2.6, 10, 260), cor);
  });
  // e as pontas enroladas, penduradas no peito
  ([[-13.5, 79, 25, 0], [13.5, 79, 28, 2]] as const).forEach(([x, y, desce, cor]) => {
    const pts = Array.from({ length: 40 }, (_, i): V3 => {
      const t = i / 39, a = t * desce * 0.72, yy = y - desce * t, r = 3 * Math.min(1, t * 5);
      return [x + Math.cos(a) * r, yy, barriga(x, yy) + 3 + Math.sin(a) * r];
    });
    por(s, tubo(pts, 1.5, 8, 160), cores[cor]);
  });
  return { pecas: [g, s], mexe: (m: Momento) => { fogos.scale.setScalar(0.9 + 0.18 * Math.sin(m.u * voltas(m, 0.7) * 2 * PI)); } };
}

/** Pluma de avestruz: fiapos dos dois lados de uma haste que cai na ponta. Nasce na origem e sobe. */
function pluma(pai: THREE.Object3D, c: number, largura: number, cai: number, cor: THREE.Material, clara: THREE.Material) {
  const haste = new THREE.CatmullRomCurve3(
    ([[0, 0, 0], [cai * 0.02, 0.42, 0], [cai * 0.1, 0.78, 1], [cai * 0.27, 0.96, 3], [cai * 0.46, 0.93, 5]] as V3[])
      .map(([x, y, z]) => new THREE.Vector3(x * c, y * c, z)));
  const quantos = Math.round(c * 0.62);
  for (let i = 0; i <= quantos; i++) {
    const t = 0.05 + (0.95 * i) / quantos, o = haste.getPointAt(t), sobe = haste.getTangentAt(t);
    const fora = new THREE.Vector3(sobe.y, -sobe.x, 0).normalize();
    const l = largura * Math.sin(PI * (0.17 + 0.62 * t)) ** 0.8;
    for (const k of [-1, 1]) {
      const ponto = (lado: number, frente: number, z: number): V3 => {
        const p = o.clone().addScaledVector(fora, k * lado * l).addScaledVector(sobe, frente * l);
        return [p.x, p.y, p.z + z];
      };
      const treme = (acaso(i * 2 + k + c) - 0.5) * 0.22, z = (acaso(i * 5 + k) - 0.5) * 1.6;
      por(pai, tubo([ponto(0, -0.1, 0), ponto(0.5, 0.3 + treme, 1 + z), ponto(0.88, 0.42 + treme, 0.6 + z), ponto(1.04, 0.24 + treme, -0.6 + z)],
        q => 2.7 * (1 - q ** 3) + 0.1, 8, 9), cor);
    }
  }
  por(pai, tubo(Array.from({ length: 9 }, (_, i): V3 => { const p = haste.getPointAt(i / 9); return [p.x, p.y, p.z + 1.9]; }), 0.7, 8, 30), clara);
}

/** Tiara de penas atrás do topete, máscara por baixo dos óculos e colares de contas. */
function carnaval(cabeca: THREE.Object3D, corpo: THREE.Object3D) {
  const g = grupo(cabeca);
  const ouro = material(0xffc93c, 0.3, DOURADO);
  const cores = [0xff2f92, 0x12c9d6, 0xffb91a].map(c =>
    material(c, 0.75, { sheen: 0.8, sheenRoughness: 0.4, sheenColor: new THREE.Color(0xffffff), emissive: c, emissiveIntensity: 0.12 }));
  // as plumas balançam com o topete; a tiara e a máscara ficam firmes
  const plumas = grupo(cabeca, [0, 36, 0]);
  const clara = material(0xfff1dc, 0.6);
  ([[-0.86, 25, 2, -1], [0.86, 25, 2, 1], [-0.44, 33, 1, -0.9], [0.44, 33, 1, 0.9], [0, 38, 0, 0.75]] as const).forEach(([a, l, cor, cai], i) =>
    pluma(grupo(plumas, [Math.sin(a) * 38, Math.cos(a) * 38 - 36, i < 2 ? -8 : i < 4 ? -12 : -8], [-0.08, 0, -a * 0.75]), l, 6 + l * 0.12, cai, cores[cor], clara));
  // hastes com contas, no meio das plumas
  for (const a of [-0.62, -0.2, 0.2, 0.62]) {
    const h = grupo(plumas, [Math.sin(a) * 39, Math.cos(a) * 39 - 36, -2], [0, 0, -a * 0.9]);
    por(h, new THREE.CylinderGeometry(0.6, 0.6, 15, 8), ouro, [0, 7.5, 0]);
    por(h, esfera, ouro, [0, 16.5, 0], [2.5, 2.5, 2.5]);
  }
  // a tiara, por cima do arco do fone
  const arco = Array.from({ length: 25 }, (_, i): V3 => { const a = PI * (0.17 + (0.66 * i) / 24); return [Math.cos(a) * 41, Math.sin(a) * 41, -4]; });
  por(g, tubo(arco, 2.6, 14, 80), ouro);
  const pedra = (cor: number) => material(cor, 0.12, { clearcoat: 1, emissive: cor, emissiveIntensity: 0.35 });
  const pedras = [pedra(0xff2f92), pedra(0x12c9d6), pedra(0x2fd06a)];
  for (let i = 0; i < 9; i++) {
    const a = PI * (0.2 + (0.6 * i) / 8);
    por(g, esfera, pedras[i % 3], [Math.cos(a) * 41.6, Math.sin(a) * 41.6, -1.6], [2.3, 2.3, 1.8]);
  }

  // serpentinas que caem da tiara, por fora do fone
  for (const k of [-1, 1]) {
    const [x, cor, desce] = k < 0 ? [47, 0, 34] : [47, 2, 34];
    const pts = Array.from({ length: 44 }, (_, i): V3 => {
      const t = i / 43, a = k * t * desce * 0.62, r = 3.2 * Math.min(1, t * 4);
      return [k * (THREE.MathUtils.lerp(36, x, Math.min(1, t * 3)) + Math.cos(a) * r), 20 - desce * t, -1 + 12 * Math.min(1, t * 3) + Math.sin(a) * r];
    });
    por(g, tubo(pts, 1.6, 8, 170), cores[cor]);
  }

  // a máscara acompanha o rosto, com os buracos dos olhos recortados
  const L = 29, topo = 19, base = -11;
  const brilhos = textura(1024, 512, c => {
    const px = (x: number, y: number): [number, number] => [((x / L + 1) / 2) * 1024, ((topo - y) / (topo - base)) * 512];
    const contorno = (folga: number) => {
      c.beginPath();
      for (const k of [1, -1]) {
        const pts: V3[] = [[0, 11, 0], [8, 15, 0], [18, 17.6, 0], [28, 18, 0], [26.5, 8, 0], [24.5, -3, 0], [17, -9, 0], [9, -7.5, 0], [4.5, -2.5, 0], [0, -1.5, 0]];
        const curva = new THREE.CatmullRomCurve3(pts.map(([x, y]) => new THREE.Vector3(k * x, y, 0)), false, 'catmullrom', 0.4).getPoints(120);
        curva.forEach((p, i) => { const q = px(p.x * (1 - folga), 3.5 + (p.y - 3.5) * (1 - folga * 1.6)); if (i) c.lineTo(...q); else c.moveTo(...q); });
        c.closePath();
      }
    };
    contorno(0); c.fillStyle = '#ffcf3f'; c.fill();
    const cor = c.createLinearGradient(0, 0, 1024, 0);
    [[0, '#12c9d6'], [0.24, '#1fa9e8'], [0.42, '#ff2f92'], [0.58, '#ff2f92'], [0.76, '#1fa9e8'], [1, '#12c9d6']].forEach(([q, k]) => cor.addColorStop(q as number, k as string));
    contorno(0.075); c.fillStyle = cor; c.fill();
    for (const k of [-1, 1]) {
      const [x, y] = px(k * 12.6, 2.6);
      c.globalCompositeOperation = 'destination-out';
      c.beginPath(); c.ellipse(x, y, 112, 134, 0, 0, 2 * PI); c.fill();
      c.globalCompositeOperation = 'source-over';
    }
  });
  const mascara = new THREE.PlaneGeometry(2, 1, 120, 60), pos = mascara.attributes.position;
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i) * L, y = base + (topo - base) * (pos.getY(i) + 0.5);
    pos.setXYZ(i, x, y, 30 * Math.sqrt(Math.max(0, 1 - (x / 33) ** 2 - (y / 29.5) ** 2)) + 0.6);
  }
  mascara.computeVertexNormals();
  por(g, mascara, new THREE.MeshPhysicalMaterial({ map: brilhos, alphaTest: 0.5, roughness: 0.35, clearcoat: 0.6, side: THREE.DoubleSide })).castShadow = false;

  const s = grupo(corpo);
  const conta = new THREE.SphereGeometry(1, 20, 14);
  ([[23.5, 16, 0], [21, 27, 1]] as const).forEach(([largura, desce, cor], n) => {
    const quantas = 15 + n * 4;
    for (let i = 0; i < quantas; i++) {
      const a = (i / (quantas - 1) - 0.5) * PI, x = Math.sin(a) * largura, y = 86 - desce * Math.cos(a) ** 0.8;
      por(s, conta, n === 1 ? ouro : pedras[cor], [x, y, Math.max(barriga(x, y) + 1.6, y > 78 ? Math.cos(a) * 31 : 0)], [3, 3, 3]);
    }
  });
  // confete que grudou no moletom
  const confete = [0xff2f92, 0xffc21a, 0x12c9d6, 0x2fd06a, 0xffffff].map(c => material(c, 0.6));
  for (let i = 0; i < 11; i++) {
    const x = (acaso(i) - 0.5) * 60, y = 38 + acaso(i + 30) * 36;
    por(s, new THREE.CylinderGeometry(2.2, 2.2, 0.6, 20), confete[i % 5], [x, y, barriga(x, y) + (Math.abs(x) < 20 && y < 54 ? 2.2 : 0.6)], [1, 1, 1], [PI / 2, 0, -x / 38]);
  }
  return { pecas: [plumas, g, s] };
}

/** Orelhas de coelho, laço no pescoço e ovos no bolso. */
function coelho(cabeca: THREE.Object3D, corpo: THREE.Object3D) {
  const g = grupo(cabeca);
  const pelo = material(0xffffff, 0.9, { sheen: 0.5, sheenColor: new THREE.Color(0xffffff) });
  const rosa = material(0xff9dc0, 0.8, { sheen: 0.4, sheenColor: new THREE.Color(0xffe0ec) });
  const arco = Array.from({ length: 25 }, (_, i): V3 => { const a = PI * (0.1 + (0.8 * i) / 24); return [Math.cos(a) * 39.8, Math.sin(a) * 39.8, -4]; });
  por(g, felpudo(tubo(arco, 4.4, 20, 90), 0.6), pelo);
  const cheia = (t: number) => Math.sin(PI * (0.17 + 0.83 * t)) ** 0.62;
  const pares = grupo(cabeca, [0, 36, -5]);
  const orelha = (x: number, pts: V3[], inclina: number) => {
    const o = grupo(pares, [x, 0, 0], [-0.1, 0, inclina]);
    por(o, tubo(pts, t => 10 * cheia(t) + 0.05, 32, 64), pelo, [0, 0, 0], [1, 1, 0.62]);
    por(o, tubo(pts, t => 6.6 * cheia(t) ** 1.3 * Math.min(1, t * 6) + 0.05, 24, 64), rosa, [0, 1, 3.7], [1, 0.93, 0.5]);
    return o;
  };
  const orelhas = [
    orelha(-15, [[0, 0, 0], [-0.5, 13, 0], [-1, 27, 0], [0, 41, 0]], 0.16),
    // a outra dobra no meio e cai para fora
    orelha(15, [[0, 0, 0], [1, 14, 0], [5, 27, 0], [14, 33, 4], [23, 28, 9], [27, 18, 11]], -0.12),
  ];

  const s = grupo(corpo);
  bolso(s);
  const ovo = new THREE.SphereGeometry(1, 48, 40), pos = ovo.attributes.position;
  for (let i = 0; i < pos.count; i++) { const y = pos.getY(i), f = 1 - 0.16 * y; pos.setX(i, pos.getX(i) * f); pos.setZ(i, pos.getZ(i) * f); }
  ovo.computeVertexNormals();
  const casca = (fundo: string, pinta: (c: CanvasRenderingContext2D) => void) => new THREE.MeshPhysicalMaterial({
    roughness: 0.35, clearcoat: 0.6, map: textura(512, 256, c => { c.fillStyle = fundo; c.fillRect(0, 0, 512, 256); pinta(c); }) });
  const faixa = (c: CanvasRenderingContext2D, cor: string, y: number, alto: number, onda: number) => {
    c.strokeStyle = cor; c.lineWidth = alto; c.beginPath();
    for (let x = -8; x <= 520; x += 4) c.lineTo(x, y + Math.sin((x / 512) * 2 * PI * 9) * onda);
    c.stroke();
  };
  const ovos = [
    casca('#ffd84a', c => { faixa(c, '#ff5fa2', 96, 26, 13); faixa(c, '#ffffff', 142, 12, 0); }),
    casca('#ff7ab8', c => { c.fillStyle = '#fff'; for (let y = 0; y < 5; y++) for (let x = 0; x < 9; x++) { c.beginPath(); c.arc(x * 57 + (y % 2) * 28, 36 + y * 42, 11, 0, 2 * PI); c.fill(); } }),
    casca('#4fd0f0', c => { faixa(c, '#ffffff', 92, 14, 0); faixa(c, '#8a4df0', 132, 24, 13); }),
  ];
  ([[-11.5, 57.5, 0.22], [0.5, 60, -0.05], [12, 57.5, -0.24]] as const).forEach(([x, y, r], i) =>
    por(s, ovo, ovos[i], [x, y, barriga(x, y) + 1.2], [6.6, 8.6, 4.8], [-0.12, x / 60, r]));
  // laço de bolinhas
  const laco = new THREE.MeshPhysicalMaterial({ roughness: 0.6, sheen: 0.5, map: textura(256, 256, c => {
    c.fillStyle = '#7fe3b0'; c.fillRect(0, 0, 256, 256); c.fillStyle = '#ffffff';
    for (let y = 0; y < 4; y++) for (let x = 0; x < 4; x++) { c.beginPath(); c.arc(x * 64 + 16 + (y % 2) * 32, y * 64 + 32, 11, 0, 2 * PI); c.fill(); }
  }) });
  const no = grupo(s, [0, 78.5, 33], [-0.3, 0, 0]);
  for (const k of [-1, 1]) {
    por(no, tubo([[k * 1, 0, 0], [k * 7, 1, 0.8], [k * 14, 0.6, -1.4]], t => 2.4 + 4.6 * Math.sin(Math.min(1, t * 1.25) * PI / 2) * (t > 0.93 ? 0.75 : 1), 24, 30), laco, [0, 0, 0], [1, 1, 0.5]);
    por(no, esfera, laco, [k * 13.6, 0.6, -0.7], [1.6, 5.6, 2.4]);
  }
  por(no, esfera, material(0x4cc98a, 0.6), [0, 0, 1], [3.1, 3.9, 2.8]);
  return { pecas: [pares, g, s], mexe: (m: Momento) => { orelhas[1].rotation.x = -0.1 + Math.sin(m.u * voltas(m, 0.8) * 2 * PI) * 0.05; } };
}

/** Chapéu de bruxa com abóbora na faixa e uma aranha pendurada na aba; cachecol listrado. */
function bruxa(cabeca: THREE.Object3D, corpo: THREE.Object3D) {
  const g = grupo(cabeca, [0, 19, -2], [-0.2, 0, -0.05]);
  const feltro = material(0x4a2f86, 0.8, { sheen: 0.7, sheenRoughness: 0.45, sheenColor: new THREE.Color(0x9a78ff), side: THREE.DoubleSide });
  const laranja = material(0xff8a1f, 0.6, { side: THREE.DoubleSide });
  const achata: V3 = [1, 1, 0.95];
  por(g, aba(35, 60, 6, 3), feltro, [0, 0, 0], achata);
  const altura: [number, number][] = [[0, 37.6], [0.12, 36.4], [0.3, 30], [0.5, 20], [0.7, 12], [0.88, 6.5], [1, 0.6]];
  const raio = (t: number) => {
    const i = Math.max(1, altura.findIndex(a => a[0] >= t)), [a, b] = [altura[i - 1], altura[i]];
    return THREE.MathUtils.lerp(a[1], b[1], (t - a[0]) / (b[0] - a[0]));
  };
  por(g, tubo([[0, -1, 0], [0, 12, 0], [1, 25, -1], [5, 37, -2], [13, 46, -2], [23, 46, 0], [29, 39, 2]], raio, 64, 90), feltro, [0, 0, 0], achata);
  por(g, torno([[38.4, 0], [38, 4.5], [36.6, 10]]), laranja, [0, 0, 0], achata);

  // a abóbora, em gomos, com a careta acesa
  const ab = grupo(g, [-1, 9, 38], [-0.08, -0.04, 0.1]);
  const gomos = new THREE.SphereGeometry(1, 96, 48), pos = gomos.attributes.position;
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i), y = pos.getY(i), z = pos.getZ(i), c = Math.hypot(x, z);
    const f = 1 - 0.13 * (1 - Math.abs(Math.sin(Math.atan2(z, x) * 5)) ** 0.7) * c;
    pos.setXYZ(i, x * f, y * (1 - 0.22 * (1 - c) ** 2), z * f);
  }
  gomos.computeVertexNormals();
  por(ab, gomos, material(0xff7a12, 0.45, { clearcoat: 0.4 }), [0, 0, 0], [12.5, 10, 7.6]);
  por(ab, tubo([[0, 7.6, 0], [0.4, 10.5, 0], [2.6, 12.8, 0.6]], t => 1.9 - 0.7 * t, 12, 12), material(0x3f9a3a, 0.7));
  const luz = new THREE.MeshBasicMaterial({ color: 0xffe14d, side: THREE.DoubleSide });
  // cada ponto do desenho encosta na casca
  const careta = (pts: [number, number][]) => {
    const geo = new THREE.ShapeGeometry(new THREE.Shape(pts.map(p => new THREE.Vector2(...p)))), q = geo.attributes.position;
    for (let i = 0; i < q.count; i++) q.setZ(i, 7.6 * Math.sqrt(Math.max(0, 1 - (q.getX(i) / 12.5) ** 2 - (q.getY(i) / 10) ** 2)) + 0.75);
    por(ab, geo, luz).castShadow = false;
  };
  for (const k of [-1, 1]) careta([[k * 2.2, 1.2], [k * 7.2, 1.4], [k * 5.4, 5.6]]);
  careta([[-7, -1], [-3.4, -2.2], [-2.4, -1], [-0.6, -2.5], [1.2, -2.5], [2.6, -1], [3.6, -2.2], [7, -1], [5, -4.8], [2.4, -6], [1.2, -4.6], [-0.8, -4.6], [-2, -6.1], [-5, -4.8]]);

  // a aranha, no fio
  const fio = grupo(g, [-54, 2.4, 10]);
  por(fio, new THREE.CylinderGeometry(0.4, 0.4, 24, 8), material(0xf2f0ff, 0.6), [0, -12, 0]);
  const verde = material(0x86e05a, 0.45, { clearcoat: 0.5 }), preto = material(0x14121f, 0.3), alvo = material(0xffffff, 0.4);
  por(fio, esfera, verde, [0, -28, 0], [5, 4.7, 4.8]);
  for (const k of [-1, 1]) {
    por(fio, esfera, alvo, [k * 1.9, -26.9, 4], [1.9, 2.2, 1.3]);
    por(fio, esfera, preto, [k * 1.7, -27.1, 5], [0.95, 1.15, 0.7]);
    for (let i = 0; i < 4; i++) {
      const y = -26.6 - i * 1.1, z = 2.4 - i * 1.6;
      por(fio, tubo([[k * 3.6, y, z], [k * 7.6, y + 3 - i * 0.9, z], [k * 9.2, y - 2.6 - i * 0.5, z]], 0.62, 8, 16), preto.clone()).material = verde;
    }
  }

  const s = grupo(corpo);
  const listras = (n: number) => new THREE.MeshPhysicalMaterial({ roughness: 0.85, map: textura(64, 16, c => {
    c.fillStyle = '#ff8a1f'; c.fillRect(0, 0, 64, 16); c.fillStyle = '#2b2140'; c.fillRect(0, 0, 32, 16);
  }, [n, 1]) });
  por(s, toro(26.4, 5.8), listras(13), [0, 84.5, 0], [1, 0.98, 0.95], [PI / 2 + 0.1, 0, 0]);
  const ponta = (x0: number, x1: number, y1: number, n: number) =>
    por(s, tubo([[x0, 82, 27], [(x0 + x1) / 2, 75, barriga((x0 + x1) / 2, 75) + 3.4], [x1, y1 + 7, barriga(x1, y1 + 7) + 2.6], [x1, y1, barriga(x1, y1) + 2.2]], t => (t > 0.985 ? 0.2 : 4.6), 24, 70), listras(n), [0, 0, 0], [1, 1, 1]);
  ponta(-7, -10.5, 52, 5);
  ponta(-6, -2, 60, 4);
  por(s, esfera, material(0xff8a1f, 0.85), [-6.5, 80, 30.5], [5.4, 4.8, 4]);
  return { pecas: [g, s], mexe: (m: Momento) => { fio.rotation.z = 0.2 + Math.sin(m.u * voltas(m, 0.5) * 2 * PI) * 0.12; } };
}

/** Boné com hélice, crachá e um patinho de borracha no bolso. */
function nerd(cabeca: THREE.Object3D, corpo: THREE.Object3D) {
  const g = grupo(cabeca, [0, 17, -2], [-0.16, 0, 0]);
  const cores = ['#f0384a', '#ffd02e', '#2f7df0', '#35c46a'];
  const gomos = new THREE.MeshPhysicalMaterial({ roughness: 0.65, sheen: 0.4, side: THREE.DoubleSide, map: textura(1024, 16, c => {
    for (let i = 0; i < 8; i++) {
      c.fillStyle = cores[i % 4]; c.fillRect(i * 128, 0, 128, 16);
      c.fillStyle = 'rgba(0,0,0,.28)'; c.fillRect(i * 128 - 3, 0, 6, 16);
    }
  }) });
  por(g, new THREE.SphereGeometry(1, 96, 48, 0, 2 * PI, 0, PI / 2), gomos, [0, 0, 0], [39.6, 33, 38.6], [0, PI / 8, 0]);
  const azul = material(0x2f7df0, 0.6, { side: THREE.DoubleSide }), vermelho = material(0xf0384a, 0.5, { clearcoat: 0.3 }), amarelo = material(0xffd02e, 0.45, { clearcoat: 0.4 });
  por(g, toro(39, 2.4), azul, [0, 0.6, 0], [1, 0.975, 1.2], [PI / 2, 0, 0]);
  // a pala, só na frente
  const pala = new THREE.SphereGeometry(1, 80, 24, 0, PI, 0, PI / 2), pos = pala.attributes.position;
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i), y = pos.getY(i), z = pos.getZ(i);
    pos.setXYZ(i, x * 35, y * 4 - 5 * x * x, 24 + z * 33);
  }
  pala.computeVertexNormals();
  por(g, pala, azul, [0, -0.5, 0]);

  const eixo = grupo(g, [0, 32, 0]);
  por(eixo, new THREE.CylinderGeometry(1.5, 2.4, 9, 24), material(0xd9deee, 0.3, { metalness: 0.7 }), [0, 4, 0]);
  const helice = grupo(eixo, [0, 9, 0]);
  por(helice, esfera, vermelho, [0, 0.6, 0], [3.4, 3, 3.4]);
  for (const k of [-1, 1]) {
    const geo = new THREE.SphereGeometry(1, 40, 24), q = geo.attributes.position;
    for (let i = 0; i < q.count; i++) {
      const x = q.getX(i), y = q.getY(i) * 0.9, z = q.getZ(i) * 5.6 * (0.8 + 0.25 * x), t = 0.42 * k;
      q.setXYZ(i, x * 12, y * Math.cos(t) - z * Math.sin(t), y * Math.sin(t) + z * Math.cos(t));
    }
    geo.computeVertexNormals();
    por(helice, geo, k < 0 ? amarelo : vermelho, [k * 14, 0.5, 0], [1, 1, 1], k < 0 ? [0, PI, 0] : [0, 0, 0]);
  }

  const s = grupo(corpo);
  bolso(s);
  // crachá, com o cordão
  const cordao = material(0x35c46a, 0.6);
  const X = -10, Y = 66;
  for (const [de, x] of [[-19, X - 1], [12, X + 1]] as const)
    por(s, tubo([[de, 85, 25], [(de * 1.6 + x) / 2.6, 79, 32.5], [x, Y + 1.5, barriga(x, Y) + 3]], 1.4, 10, 30), cordao);
  const cartao = grupo(s, [X, 55.5, barriga(X, 55) + 5.4], [-0.02, -0.26, 0.05]);
  por(cartao, new THREE.BoxGeometry(17, 20, 1), material(0xffffff, 0.4, { clearcoat: 0.6 }));
  por(cartao, new THREE.BoxGeometry(5, 2.4, 1.6), material(0xb4bbd6, 0.3, { metalness: 0.8 }), [0, 10.6, 0]);
  const cara = new THREE.MeshPhysicalMaterial({ roughness: 0.4, clearcoat: 0.6, map: textura(340, 400, c => {
    c.fillStyle = '#ffffff'; c.fillRect(0, 0, 340, 400);
    c.fillStyle = '#35c46a'; c.fillRect(0, 0, 340, 104);
    c.fillStyle = '#ffffff'; c.font = 'bold 92px Consolas, monospace'; c.textAlign = 'center'; c.textBaseline = 'middle'; c.fillText('DEV', 170, 56);
    c.fillStyle = '#2f3c70'; c.beginPath(); c.arc(170, 208, 74, 0, 2 * PI); c.fill();
    c.fillStyle = '#ffffff'; c.beginPath(); c.arc(144, 210, 36, 0, 2 * PI); c.arc(196, 210, 36, 0, 2 * PI); c.fill();
    c.fillStyle = '#0b0b14'; c.beginPath(); c.arc(146, 208, 14, 0, 2 * PI); c.arc(194, 208, 14, 0, 2 * PI); c.fill();
    c.fillStyle = '#ff9a1f'; c.beginPath(); c.moveTo(152, 236); c.lineTo(188, 236); c.lineTo(170, 262); c.fill();
    c.fillStyle = '#12131f'; c.font = 'bold 82px Consolas, monospace'; c.fillText('0x100', 170, 342);
  }) });
  por(cartao, new THREE.PlaneGeometry(15.8, 18.8), cara, [0, 0, 0.56]).castShadow = false;
  // o patinho que ouve os bugs
  const pato = grupo(s, [12, 59, barriga(12, 59) + 1.4], [-0.05, 0.3, -0.08]);
  const borracha = material(0xffd62e, 0.3, { clearcoat: 0.8 });
  por(pato, esfera, borracha, [0, -3.5, 0], [8.2, 6, 4.8]);
  por(pato, esfera, borracha, [0, 5.4, 1.4], [6.6, 6.2, 5.6]);
  por(pato, bico(4.2, 1.7, 5.4, 0.8), material(0xff7a12, 0.4, { clearcoat: 0.6 }), [0, 4, 6]);
  const olho = material(0x0b0b14, 0.15, { clearcoat: 1 });
  for (const k of [-1, 1]) por(pato, esfera, olho, [k * 2.8, 7.2, 6.1], [1.05, 1.45, 0.8]);
  por(pato, tubo([[0, 11, 1], [0.6, 13.4, 0.4], [2.4, 14, -0.4]], t => 1.2 * (1 - t) + 0.2, 10, 10), borracha);
  return { pecas: [g, s], mexe: (m: Momento) => { helice.rotation.y = 0.5 + m.u * voltas(m, 1.1) * 2 * PI; } };
}

interface Traje {
  /** A primeira balança e amassa com o topete. */
  pecas: THREE.Object3D[];
  mexe?: (m: Momento) => void;
}

const guardadas = new WeakMap<Pingo, Record<Roupa, Traje>>();
/** Quanto cada chapéu já nasce inclinado para o lado. */
const TOMBADO: Partial<Record<Roupa, number>> = { aniversario: 0.17, junina: -0.06, 'ano-novo': -0.05, halloween: -0.05 };
/** Com estas o topete fica de fora; o resto passa por cima dele. */
const COM_TOPETE: Roupa[] = ['aniversario', 'carnaval', 'pascoa'];

/** Veste (ou tira, com `null`). Vale para a pose atual: chame depois de cada pose. */
export function vestirRoupa(p: Pingo, qual: Roupa | null, momento: Momento = { u: 0, segundos: 1 }) {
  if (!guardadas.has(p)) guardadas.set(p, {
    natal: { pecas: [gorro(p.cabeca)] }, junina: { pecas: palha(p.cabeca, p.corpo) }, aniversario: { pecas: [festa(p.cabeca)] },
    'ano-novo': reveillon(p.cabeca, p.corpo), carnaval: carnaval(p.cabeca, p.corpo), pascoa: coelho(p.cabeca, p.corpo),
    halloween: bruxa(p.cabeca, p.corpo), programador: nerd(p.cabeca, p.corpo),
  });
  const todas = guardadas.get(p)!;
  for (const r of ROUPAS) for (const peca of todas[r].pecas) peca.visible = r === qual;
  if (!qual) return;
  todas[qual].mexe?.(momento);
  // o chapéu amassa e balança junto com o topete, que some por baixo dele
  const chapeu = todas[qual].pecas[0];
  chapeu.scale.y = clamp(p.topete.scale.y, 0.3, 1.15);
  chapeu.rotation.z = (TOMBADO[qual] ?? 0) + p.topete.rotation.z * 0.5;
  if (!COM_TOPETE.includes(qual)) p.topete.visible = false;
}
