// Falar, levar soco, sumir em fumaça, fazer mágica e varrer: as poses e as peças que só elas usam.
import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import {
  LADOS, type Animacao, andar, aplicar, espremidos, felizes, neutra, olhosTontos, onda, piscar, rodear, sentar, suave,
} from './animacoes';
import { type V3, capsula, esfera, estrela, fita, torno, toro, tubo, vec } from './formas';
import { alcancar, type Pingo } from './modelo';

const PI = Math.PI, DUAS = PI * 2;
const { lerp, smoothstep, clamp } = THREE.MathUtils;
const TORNOZELO = 10;
const GIRO_PARADO = 0.42; // o mesmo de `parado` e `sentado`

// ---------- peças ----------

const material = (cor: number, aspereza = 0.6, extra: THREE.MeshPhysicalMaterialParameters = {}) =>
  new THREE.MeshPhysicalMaterial({ color: cor, roughness: aspereza, ...extra });

function criarPecas(p: Pingo) {
  const por = (pai: THREE.Object3D, geo: THREE.BufferGeometry, mat: THREE.Material, pos: V3 = [0, 0, 0], esc: V3 = [1, 1, 1], rot?: V3, sombra = true) => {
    const m = new THREE.Mesh(geo, mat);
    m.position.set(...pos); m.scale.set(...esc);
    if (rot) m.rotation.set(...rot);
    m.castShadow = m.receiveShadow = sombra;
    pai.add(m);
    return m;
  };
  const grupo = (pai: THREE.Object3D) => { const g = new THREE.Group(); pai.add(g); return g; };

  // o fundo da boca, que aparece quando o bico abre
  const boca = por(p.cabeca, esfera, material(0x7a1030, 0.7), [0, -11.2, 29.5], [5.6, 1, 6], undefined, false);

  // luva de boxe: os dedos apontam para +y e o punho fica embaixo
  const vermelho = material(0xf0283c, 0.32, { clearcoat: 0.8, clearcoatRoughness: 0.2 });
  const branco = material(0xffffff, 0.6);
  const luva = grupo(p.giro);
  por(luva, esfera, vermelho, [0, 6, 0], [20, 19, 17]);
  por(luva, esfera, vermelho, [0, -7, 0], [16, 15, 14]);
  por(luva, esfera, vermelho, [15, -1, 7], [7.5, 12, 8], [0, 0, -0.35]);
  por(luva, new THREE.CylinderGeometry(13, 15, 13, 48), branco, [0, -21, 0]);
  por(luva, toro(14, 2), vermelho, [0, -20, 0], [1, 1, 1], [PI / 2, 0, 0]);

  // estouro de história em quadrinhos no lugar da pancada
  const estouro = grupo(p.giro);
  const pontas = (fora: number, dentro: number, z: number, cor: number) => {
    const forma = new THREE.Shape(Array.from({ length: 20 }, (_, i) => {
      const a = (i / 20) * DUAS, r = i % 2 ? dentro : fora * (i % 4 ? 0.82 : 1);
      return new THREE.Vector2(Math.cos(a) * r, Math.sin(a) * r);
    }));
    por(estouro, new THREE.ShapeGeometry(forma), new THREE.MeshBasicMaterial({ color: cor, side: THREE.DoubleSide, toneMapped: false }), [0, 0, z], undefined, undefined, false);
  };
  pontas(36, 20, 0, 0xff7a1a); pontas(29, 16, 0.6, 0xffd93b); pontas(17, 9, 1.2, 0xffffff);

  const amarelo = material(0xffd84a, 0.35, { emissive: 0xff9d00, emissiveIntensity: 0.35 });
  const lascas = Array.from({ length: 14 }, () => por(p.giro, estrela(6, 2.8, 1.8), amarelo, [0, 0, 0], [1, 1, 1], undefined, false));
  const azul = material(0x7fd4ff, 0.15, { clearcoat: 1 });
  const gotas = Array.from({ length: 6 }, () => {
    const g = grupo(p.giro);
    por(g, esfera, azul, [0, 0, 0], [2.6, 2.8, 2.6], undefined, false);
    por(g, new THREE.ConeGeometry(2.3, 5, 24), azul, [0, 3.6, 0], undefined, undefined, false);
    return g;
  });

  const galo = grupo(p.cabeca);
  por(galo, esfera, material(0xff6f8e, 0.4, { clearcoat: 0.6 }), [0, 6, 0], [8.5, 12, 8.5]);
  por(galo, esfera, material(0xffc2cf, 0.3), [-2.6, 12, 5.6], [2, 2.8, 1.6], undefined, false);

  const dodoi = grupo(p.pernas[1].ponta);
  por(dodoi, esfera, material(0xff3b4e, 0.3, { clearcoat: 0.8 }), [0, -2.5, 12.5], [9.4, 8, 8.6]);

  // fumaça: bolas grandes com bolas menores coladas
  const claro = material(0xb79bff, 0.95, { emissive: 0x5a2fc0, emissiveIntensity: 0.25 });
  const escuro = material(0x8d62f2, 0.95, { emissive: 0x4a1fb0, emissiveIntensity: 0.25 });
  const branquinho = material(0xe9dfff, 0.95, { emissive: 0x8a68e0, emissiveIntensity: 0.2 });
  const nuvens = Array.from({ length: 30 }, (_, i) => {
    const g = grupo(p.giro), m = [claro, escuro, branquinho][(i * 7) % 3];
    por(g, esfera, m, [0, 0, 0], undefined, undefined, false);
    por(g, esfera, m, [0.75, 0.35, 0.25], [0.6, 0.6, 0.6], undefined, false);
    por(g, esfera, m, [-0.7, 0.1, 0.4], [0.66, 0.66, 0.66], undefined, false);
    por(g, esfera, m, [0.05, -0.6, 0.45], [0.55, 0.55, 0.55], undefined, false);
    return g;
  });

  // cartola: aba no zero, copa para cima
  const preto = material(0x17182a, 0.38, { clearcoat: 0.5, sheen: 0.5, sheenColor: new THREE.Color(0x8877ff) });
  const cartola = grupo(p.giro);
  por(cartola, new THREE.CylinderGeometry(20, 17.5, 31, 64, 1, true), Object.assign(preto.clone(), { side: THREE.DoubleSide }), [0, 15.5, 0]);
  por(cartola, new THREE.CylinderGeometry(20, 20, 1.5, 64), preto, [0, 30.5, 0]);
  por(cartola, torno([[17, 0.6], [23, -0.4], [28.5, 1.2], [29.2, 2.4], [28, 2.6], [22, 1.2], [17, 2.2]]), preto);
  por(cartola, new THREE.CylinderGeometry(18.6, 18, 7, 64, 1, true), material(0x9a4dff, 0.5), [0, 6, 0]);

  const varinha = grupo(p.giro); // a ponta fica em +y
  por(varinha, new THREE.CylinderGeometry(2, 2.2, 30, 24), preto, [0, 10, 0]);
  por(varinha, new THREE.CylinderGeometry(2.6, 2.6, 11, 24), branco, [0, 29, 0]);

  const peixe = grupo(p.giro); // nada para +x
  const escama = material(0xff8a2b, 0.3, { clearcoat: 0.8 }), barbatana = material(0xffb84d, 0.4);
  por(peixe, esfera, escama, [0, 0, 0], [15, 9.5, 6]);
  por(peixe, esfera, branco, [3, -3.4, 0], [9.5, 5.2, 5.3]);
  for (const k of [-1, 1]) {
    por(peixe, esfera, barbatana, [-17.5, k * 5, 0], [4.4, 8.4, 2], [0, 0, k * 0.7]);
    por(peixe, esfera, branco, [8.4, 2.6, k * 4], [3, 3, 2]);
    por(peixe, esfera, material(0x0b0b14, 0.12), [9.2, 2.6, k * 5.4], [1.6, 1.8, 1]);
  }
  por(peixe, esfera, barbatana, [-1, 9, 0], [6.4, 4.6, 1.8], [0, 0, 0.3]);

  // vassoura: a palha encosta em y = 0 e o cabo sobe até 86
  const vassoura = grupo(p.giro);
  const madeira = material(0xc98545, 0.55), palha = material(0xffc94a, 0.8), palhaEscura = material(0xe0a02c, 0.85);
  por(vassoura, capsula(2.5, 62), madeira, [0, 53, 0]);
  por(vassoura, new THREE.CylinderGeometry(3.4, 5.2, 8, 32), material(0xe23b5a, 0.5), [0, 25, 0]);
  por(vassoura, new RoundedBoxGeometry(17, 20, 26, 6, 4), palha, [0, 12, 0]);
  por(vassoura, fita([[0, 16, -14], [0, 16, 0], [0, 16, 14]], () => 3, 18.4), material(0xe23b5a, 0.6));
  for (let i = 0; i < 5; i++) for (const k of [-1, 1])
    por(vassoura, tubo([[k * 8.4, 20, -10 + i * 5], [k * 8.9, 9, -11 + i * 5.5], [k * 8.7, 0, -12 + i * 6]], 0.9), palhaEscura);

  return { boca, luva, estouro, lascas, gotas, galo, dodoi, nuvens, cartola, varinha, peixe, vassoura };
}

type Pecas = ReturnType<typeof criarPecas>;
const pecasDe = new WeakMap<Pingo, Pecas>();
function pecas(p: Pingo): Pecas {
  let c = pecasDe.get(p);
  if (!c) pecasDe.set(p, c = criarPecas(p));
  return c;
}

/** Parte da pose neutra: guarda as peças daqui e desfaz o que só estas animações mexem. */
export function esconderCorpo(p: Pingo) {
  const c = pecas(p);
  [c.boca, c.luva, c.estouro, c.galo, c.dodoi, c.cartola, c.varinha, c.peixe, c.vassoura, ...c.lascas, ...c.gotas, ...c.nuvens]
    .forEach(o => { o.visible = false; });
  p.raiz.visible = true;
  p.raiz.scale.set(1, 1, 1);
  p.cabeca.position.set(0, 111, 0); p.cabeca.scale.set(1, 1, 1);
}

// ---------- ajudas ----------

/** Balanço que vai morrendo: 1 em t = 0. */
const mola = (t: number, vezes: number, freio: number) => t < 0 ? 0 : Math.exp(-t * freio) * Math.cos(t * vezes * DUAS);
/** Sobe de 0 a 1 entre a e b e volta a 0 entre c e d. */
const janela = (u: number, a: number, b: number, c: number, d: number) => smoothstep(u, a, b) * (1 - smoothstep(u, c, d));
const mistura = (a: V3, b: V3, t: number): V3 => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];

/** Número de 0 a 1 que parece sorteado, mas é sempre o mesmo para cada `i`. */
const sorte = (i: number) => { const x = Math.sin(i * 127.1 + 3.7) * 43758.5453; return x - Math.floor(x); };

/** Abre o bico, com o fundo da boca aparecendo. */
function abrirBico(p: Pingo, quanto: number) {
  const { boca } = pecas(p);
  p.mandibula.rotation.x = quanto;
  boca.visible = quanto > 0.08;
  boca.scale.y = 0.5 + quanto * 5;
  boca.position.y = -10.6 - quanto * 2.4;
}

/** Estrelinhas voando de um ponto; `t` de 0 a 1. */
function estilhacar(p: Pingo, t: number, de: V3, raio: number, abre: [number, number], quantas = 8) {
  pecas(p).lascas.slice(0, quantas).forEach((e, i) => {
    const a = lerp(abre[0], abre[1], (i + 0.5) / quantas), longe = (1 - (1 - clamp(t, 0, 1)) ** 2) * raio * (0.75 + ((i * 5) % 4) * 0.12);
    e.visible = t > 0 && t < 1;
    e.position.set(de[0] + Math.cos(a) * longe, de[1] + Math.sin(a) * longe - t * t * 18, de[2]);
    e.rotation.set(0, 0, i + t * 5);
    e.scale.setScalar(Math.max(0.01, (0.7 + (i % 3) * 0.25) * Math.min(1, (1 - t) * 2.2)));
  });
}

/** O estouro e a luva no instante da pancada. `rumo` é o ângulo de onde a luva vem. */
function pancada(p: Pingo, u: number, onde: V3, rumo: number, batida: number, recuo = 60) {
  const { luva, estouro } = pecas(p);
  const t = (u - batida) / 0.2;
  // chega no primeiro quadro, afunda um pouco e volta por onde veio
  const longe = u < batida ? lerp(22, 0, u / batida) : -5 * Math.sin(clamp(t * 2, 0, 1) * PI) + smoothstep(t, 0.35, 1.25) * recuo;
  const tamanho = 1 - smoothstep(t, 0.6, 1.3);
  luva.visible = tamanho > 0.2;
  luva.position.set(onde[0] + Math.cos(rumo) * (23 + longe), onde[1] + Math.sin(rumo) * (23 + longe), onde[2]);
  luva.rotation.set(0, Math.cos(rumo) > 0.5 ? PI : 0, 0);
  // a ponta da luva aponta para o alvo
  luva.rotation.z = Math.cos(rumo) > 0.5 ? -(rumo + PI / 2) : rumo + PI / 2;
  luva.scale.setScalar(Math.max(0.01, tamanho * 0.95));
  const e = clamp((u - batida * 0.6) / 0.2, 0, 1);
  estouro.visible = e > 0 && e < 1;
  estouro.position.set(onde[0], onde[1], onde[2] - 2);
  estouro.rotation.set(0, 0, 0.2 + e * 0.35);
  estouro.scale.setScalar(Math.max(0.01, Math.sin(Math.sqrt(e) * PI) * 1.35));
}

// ---------- falar ----------

/** Fala inventada: sílabas de tamanhos diferentes e duas pausas. O ciclo emenda. */
function silabas(u: number) {
  const ritmo = Math.abs(onda(u, 4.5)) * 0.65 + Math.max(0, onda(u, 7, 0.13)) * 0.45;
  const pausa = 1 - janela(u, 0.4, 0.45, 0.48, 0.54) - janela(u, 0.88, 0.93, 0.95, 1);
  return clamp(ritmo * pausa, 0, 1);
}

/** O ciclo começa e acaba na pose de descanso, para emendar com `parado` e `sentado`. */
const animo = (u: number) => janela(u, 0, 0.17, 0.83, 1);

function conversar(p: Pingo, u: number) {
  const fala = silabas(u);
  abrirBico(p, fala * 0.95);
  const a = animo(u);
  p.cabeca.rotation.set(a * (-0.05 - fala * 0.05 + onda(u, 2) * 0.04), a * onda(u) * 0.09, a * onda(u, 1, 0.2) * 0.07);
  p.topete.rotation.x = onda(u, 4.5 * 2) * 0.03;
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + janela(u, 0.05, 0.15, 0.3, 0.4) * 2 + (i ? 1 : 0) * janela(u, 0.55, 0.65, 0.78, 0.88) * 2.6; });
  piscar(p, u, 0.47, 0.05);
}

/** A asa do lado para onde ele está olhando é a que gesticula. */
const ladoDaConversa = (p: Pingo) => (p.giro.rotation.y >= 0 ? 1 : 0);

function falar(p: Pingo, u: number) {
  const pose = neutra(p);
  const r = onda(u);
  p.corpo.position.y = r * 0.7;
  p.corpo.rotation.set(0, 0, animo(u) * onda(u, 1, 0.1) * 0.025);
  conversar(p, u);
  const i = ladoDaConversa(p), k = LADOS[i];
  pose.maos[i] = mistura(pose.maos[i], [k * (47 + onda(u, 2) * 7), 84 + onda(u, 3, 0.2) * 9, 25 + onda(u, 2, 0.3) * 7], animo(u));
  pose.maos[1 - i] = [-k * (46 + r), 42 + r * 1.5, 7];
  aplicar(p, pose);
}

function falarSentado(p: Pingo, u: number) {
  const pose = sentar(p, 1);
  const r = onda(u);
  p.corpo.position.y += r * 0.6;
  LADOS.forEach((k, i) => {
    const b = onda(u, 1, i * 0.5);
    pose.pes[i] = [k * 18, -5 + Math.abs(b) * 1.5, 41 + b * 4];
    pose.giroPes[i] = [-0.45 - b * 0.3, k * 0.34, 0];
  });
  conversar(p, u);
  const i = ladoDaConversa(p), k = LADOS[i];
  pose.maos[i] = mistura(pose.maos[i], [k * (47 + onda(u, 2) * 7), 84 + onda(u, 3, 0.2) * 8, 25 + onda(u, 2, 0.3) * 7], animo(u));
  aplicar(p, pose);
}

// ---------- socos ----------

const BATIDA = 0.07; // quase no começo: o clique precisa ter resposta na hora

function socoTopo(p: Pingo, u: number) {
  const pose = neutra(p);
  const t = u - BATIDA, dentro = smoothstep(u, 0, BATIDA + 0.02);
  // achata, segura um instante e volta com mola
  const amassa = u < 0.24 ? dentro : mola(u - 0.24, 3.4, 5.5) * (1 - smoothstep(u, 0.75, 1));
  p.corpo.scale.set(1 + amassa * 0.24, 1 - amassa * 0.36, 1 + amassa * 0.2);
  p.corpo.position.y = -Math.max(0, amassa) * 3;
  p.cabeca.position.y = 111 - Math.max(0, amassa) * 13;
  p.cabeca.scale.set(1 + amassa * 0.12, 1 - amassa * 0.14, 1);
  p.cabeca.rotation.z = Math.sin(Math.max(0, t) * DUAS * 3) * 0.12 * (1 - smoothstep(u, 0.4, 0.9)) * smoothstep(u, 0.24, 0.35);
  p.topete.scale.set(1 + Math.max(0, amassa) * 0.35, Math.max(0.12, 1 - amassa * 0.9), 1 + Math.max(0, amassa) * 0.25);
  const dor = 1 - smoothstep(u, 0.72, 0.95);
  abrirBico(p, 0.7 * dentro * (1 - smoothstep(u, 0.45, 0.85)));
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 - 1.5 * dentro * dor; s.rotation.z = LADOS[i] * (-0.1 - 0.3 * dentro * dor); });
  if (u > 0.02 && u < 0.4) espremidos(p); else if (u >= 0.4 && u < 0.8) olhosTontos(p, u * 1.5); else piscar(p, u, 0.86, 0.06);
  const abre = Math.max(0, amassa) + janela(u, 0.24, 0.3, 0.5, 0.8) * 0.35;
  LADOS.forEach((k, i) => {
    pose.maos[i] = [k * lerp(46, 60, abre), lerp(42, 68, abre), lerp(7, 14, abre)];
    pose.pes[i] = [k * (14 + Math.max(0, amassa) * 9), TORNOZELO, 0];
    pose.giroPes[i] = [0, k * (0.14 + Math.max(0, amassa) * 0.5), 0];
    pose.quadris[i] = [k * 14, 30 - Math.max(0, amassa) * 7, 0];
  });
  // o galo cresce no lugar da pancada e murcha no fim
  const { galo } = pecas(p), cresce = smoothstep(u, 0.3, 0.42) * (1 + mola(u - 0.42, 4, 9) * 0.25) * (1 - smoothstep(u, 0.8, 0.97));
  galo.visible = cresce > 0.02;
  galo.position.set(-9, 31, 12); galo.rotation.set(0.12, 0, 0.2);
  galo.scale.set(cresce * 1.15, Math.max(0.01, cresce * 0.85), cresce * 1.15);
  pancada(p, u, [0, u < BATIDA ? 158 : 158 - amassa * 46, 26], PI / 2, BATIDA, 34);
  estilhacar(p, (u - BATIDA) / 0.5, [0, 126, 38], 78, [-0.1, PI + 0.1], 9);
  aplicar(p, pose);
}

/** `s` é o lado da tela de onde veio o soco. A cabeça vai para o outro. */
function socoRosto(p: Pingo, u: number, s: 1 | -1) {
  const pose = neutra(p);
  const entra = smoothstep(u, BATIDA * 0.4, BATIDA + 0.06);
  const vai = u < 0.24 ? entra : mola(u - 0.24, 2.3, 4.6) * (1 - smoothstep(u, 0.8, 1));
  const espreme = janela(u, BATIDA * 0.4, BATIDA + 0.02, 0.16, 0.3);
  p.cabeca.position.set(-s * 15 * vai, 111 - Math.abs(vai) * 4, 0);
  p.cabeca.rotation.set(0, -s * 0.75 * vai, s * 0.5 * vai);
  p.cabeca.scale.set(1 - espreme * 0.26, 1 + espreme * 0.12, 1 + espreme * 0.08);
  p.topete.rotation.z = -s * 0.5 * vai;
  p.corpo.rotation.set(0, -s * 0.3 * vai, s * 0.17 * vai);
  p.corpo.position.x = -s * 7 * vai;
  const zonzo = 1 - smoothstep(u, 0.72, 0.95);
  abrirBico(p, (0.35 + 0.35 * espreme) * entra * zonzo);
  p.mandibula.rotation.y = -s * 0.35 * Math.max(0, vai);
  p.sobrancelhas.forEach((b, i) => { b.position.y = 16.5 + entra * zonzo * (LADOS[i] === s ? -2 : 2.5); b.rotation.z = LADOS[i] * (-0.1 - 0.25 * entra * zonzo); });
  if (u > 0.03 && u < 0.34) espremidos(p); else if (u >= 0.34 && u < 0.82) olhosTontos(p, u * 1.6); else piscar(p, u, 0.87, 0.06);
  LADOS.forEach((k, i) => {
    const fora = k === s ? vai * 0.75 : vai * 0.45;
    pose.maos[i] = [k * (46 + Math.abs(fora) * 13) - s * 6 * vai, 42 + Math.abs(fora) * 36, 7 + Math.abs(fora) * 10];
    // o pé do lado do soco sai do chão
    const sobe = k === s ? Math.max(0, vai) : 0;
    pose.pes[i] = [k * 14 + s * sobe * 7, TORNOZELO + sobe * 13, 0];
    pose.giroPes[i] = [sobe * 0.3, k * 0.14, s * sobe * 0.45];
    pose.quadris[i] = [k * 14 - s * 5 * vai, 30, 0];
  });
  pancada(p, u, [s * 33, 106, 24], s > 0 ? 0 : PI, BATIDA);
  estilhacar(p, (u - BATIDA) / 0.42, [s * 22, 112, 34], 74, s > 0 ? [-0.7, 2] : [PI + 0.7, PI - 2], 7);
  rodear(p, (u - 0.3) * 0.75, janela(u, 0.32, 0.46, 0.78, 0.96) * 0.9);
  aplicar(p, pose);
  if (!pecas(p).lascas[0].visible) return;
  p.estrelas.forEach(e => { e.visible = false; });
}

function socoBarriga(p: Pingo, u: number) {
  const pose = neutra(p);
  const entra = smoothstep(u, 0.01, BATIDA + 0.03);
  const dobra = entra * (1 - smoothstep(u, 0.45, 0.72)) - Math.sin(clamp((u - 0.7) / 0.3, 0, 1) * PI) * 0.08;
  const pulo = Math.sin(clamp((u - 0.03) / 0.27, 0, 1) * PI);
  p.raiz.position.set(0, pulo * 15, -dobra * 16);
  p.corpo.rotation.x = dobra * 0.5;
  p.corpo.position.set(0, -dobra * 1, -dobra * 14);
  p.corpo.scale.set(1 + dobra * 0.1, 1 - dobra * 0.13, 1 - dobra * 0.12);
  p.cabeca.rotation.x = -dobra * 0.42;
  p.cabeca.position.set(0, 111 - dobra * 4, dobra * 7);
  p.topete.rotation.x = dobra * 0.5 * onda(u, 3);
  const dor = entra * (1 - smoothstep(u, 0.62, 0.88));
  abrirBico(p, 0.85 * dor);
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 - dor * 1.5; s.rotation.z = LADOS[i] * (-0.1 - 0.38 * dor); });
  if (u > 0.02 && u < 0.76) espremidos(p); else piscar(p, u, 0.83, 0.07);
  LADOS.forEach((k, i) => {
    // no susto os braços vão para a frente; depois seguram a barriga
    const segura = smoothstep(u, 0.22, 0.38);
    const alvo = mistura([k * 38, 66, 44], [k * 15, 44, 36], segura);
    pose.maos[i] = mistura([k * 46, 42, 7], alvo, dor);
    pose.pes[i] = [k * (14 + dobra * 4), TORNOZELO + pulo * 4, dobra * 10];
    pose.giroPes[i] = [-pulo * 0.5, k * (0.14 + dobra * 0.2), 0];
    pose.quadris[i] = [k * 14, 30 - dobra * 3, -dobra * 5];
  });
  const { luva, gotas } = pecas(p);
  pancada(p, u, [0, 60, 62], -PI / 2, BATIDA);
  // a luva vem de baixo, na diagonal, para se ver o lado dela
  const t = (u - BATIDA) / 0.2, volta = smoothstep(t, 0.35, 1.25) + Math.max(0, 1 - u / BATIDA) * 0.5;
  luva.position.set(17 + volta * 40, 50 - volta * 26, 62 + volta * 10);
  luva.rotation.set(-0.5, 0, 0.95);
  estilhacar(p, (u - BATIDA) / 0.42, [0, 62, 74], 84, [-0.5, PI + 0.5], 10);
  gotas.slice(0, 5).forEach((g, i) => {
    const q = clamp((u - 0.08) / 0.42, 0, 1), a = -0.7 + i * 0.35;
    g.visible = q > 0 && q < 1;
    g.position.set(Math.sin(a) * (20 + q * 54), 104 + Math.sin(q * PI) * 24 - q * 34, 56 + q * 20);
    g.rotation.set(0, 0, -a * 1.4);
    g.scale.setScalar(Math.max(0.01, Math.sin(q * PI) * 1.2));
  });
  aplicar(p, pose);
}

function socoPe(p: Pingo, u: number) {
  const pose = neutra(p);
  const { dodoi, gotas } = pecas(p);
  const segura = janela(u, 0.06, 0.17, 0.84, 0.97);
  // três pulinhos num pé só
  const pulos = clamp((u - 0.12) / 0.72, 0, 1) * 3, pulo = Math.abs(Math.sin(pulos * PI)) * 19;
  const susto = Math.sin(clamp(u / 0.14, 0, 1) * PI);
  p.raiz.position.set(Math.sin(pulos * PI) * 7 * segura, pulo + susto * 5, 0);
  p.raiz.rotation.z = (0.1 + Math.sin(pulos * PI) * 0.09) * segura;
  p.corpo.scale.y = 1 - (1 - Math.min(1, pulo / 9)) * 0.07 * segura + susto * 0.06;
  p.corpo.rotation.x = 0.22 * segura;
  p.cabeca.rotation.set(-0.3 * segura, 0, onda(u, 6) * 0.1 * segura);
  p.topete.rotation.z = Math.sin(pulos * PI - 0.6) * 0.2 * segura;
  const dor = janela(u, 0.02, 0.08, 0.86, 0.98);
  abrirBico(p, (0.6 + Math.abs(onda(u, 5)) * 0.25) * dor);
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + dor * 0.8; s.rotation.z = LADOS[i] * (-0.1 - 0.4 * dor); });
  if (dor > 0.4) espremidos(p);
  // uma mão segura o pé; a outra abana para não cair
  pose.maos = [mistura([-46, 42, 7], [-62, 88 + onda(u, 7) * 10, 12], segura), mistura([46, 42, 7], [39, 50, 33], segura)];
  pose.pes[0] = [mistura([-14, TORNOZELO, 0], [-7, TORNOZELO, 0], segura)[0], TORNOZELO + Math.min(pulo, 6) * 0.3, 0];
  pose.pes[1] = mistura([14, TORNOZELO, 0], [27, 49, 41], segura);
  pose.quadris[1] = mistura([14, 30, 0], [20, 37, 24], segura);
  pose.giroPes[1] = [-0.75 * segura, 0.14 - 0.3 * segura, 0.1 * segura];
  pose.giroPes[0] = [Math.min(pulo, 10) * 0.03, -0.14, 0];
  // o dedão incha e lateja
  const incha = janela(u, 0.05, 0.14, 0.86, 0.98) * (1 + onda(u, 9) * 0.13);
  dodoi.visible = incha > 0.02;
  dodoi.scale.setScalar(Math.max(0.01, incha));
  dodoi.position.z = (1 - incha) * 6;
  pancada(p, u, [22, 16, 32], PI / 2, 0.045, 40);
  pecas(p).luva.position.x += 8;
  estilhacar(p, (u - 0.04) / 0.3, [20, 18, 38], 58, [-0.1, PI + 0.1], 8);
  // lágrimas saltando dos dois lados
  gotas.forEach((g, i) => {
    const k = LADOS[i % 2], q = (u * 3.2 + i * 0.29) % 1;
    g.visible = segura > 0.6;
    g.position.set(p.raiz.position.x + k * (30 + q * 42), 122 + pulo + Math.sin(q * PI) * 26 - q * 30, 24);
    g.rotation.z = -k * lerp(-0.9, 2, q);
    g.scale.setScalar(Math.max(0.01, Math.sin(q * PI) * 1.25));
  });
  aplicar(p, pose);
}

// ---------- fumaça ----------

/** Do Pingo em pé até o nada. De trás para a frente, ele aparece. */
function puf(p: Pingo, u: number) {
  const pose = neutra(p);
  const encolhe = smoothstep(u, 0, 0.3);
  p.corpo.scale.set(1 - encolhe * 0.06, 1 - encolhe * 0.05, 1 - encolhe * 0.06);
  LADOS.forEach((k, i) => { pose.maos[i] = mistura([k * 46, 42, 7], [k * 40, 62, 24], encolhe); });
  p.raiz.visible = u < 0.42;
  const { nuvens, lascas } = pecas(p);
  nuvens.forEach((g, i) => {
    // espalhadas em espiral na frente e em volta do corpo inteiro, de baixo para cima
    const f = (i + 0.5) / nuvens.length, a = i * 2.4;
    const nasce = f * 0.2, some = 0.56 + ((i * 7) % 10) * 0.042;
    const cresce = smoothstep(u, nasce, nasce + 0.24), murcha = smoothstep(u, some - 0.26, some);
    const r = 25 * cresce * (1 - murcha) * (0.85 + ((i * 3) % 4) * 0.12);
    const abre = 1 + smoothstep(u, 0.35, 1) * 0.55;
    g.visible = r > 0.4 && u < 0.985;
    g.position.set(-7 + Math.cos(a) * 43 * Math.sqrt(((i * 11) % 30) / 30 + 0.12) * abre, 14 + f * 132 + smoothstep(u, 0.4, 1) * 24, 34 + Math.sin(a) * 20);
    g.rotation.set(0, 0, a + u * 1.6);
    g.scale.setScalar(Math.max(0.01, r));
  });
  lascas.slice(0, 8).forEach((e, i) => {
    const q = clamp((u - 0.45) / 0.45, 0, 1), a = (i / 8) * DUAS + 0.3;
    e.visible = q > 0 && q < 1;
    e.position.set(Math.cos(a) * (46 + q * 40), 84 + Math.sin(a) * (54 + q * 34), 50);
    e.rotation.z = q * 4 + i;
    e.scale.setScalar(Math.max(0.01, Math.sin(q * PI) * 1.1));
  });
  aplicar(p, pose);
}

// ---------- mágica ----------

function magica(p: Pingo, u: number) {
  const pose = neutra(p);
  const { cartola, varinha, peixe, lascas, nuvens } = pecas(p);
  // 1 aparece na cabeça · 2 desce para a frente, de boca para cima · 3 duas batidinhas · 4 tcharam · 5 guarda tudo
  const chega = smoothstep(u, 0.02, 0.09), tira = suave(clamp((u - 0.14) / 0.14, 0, 1));
  const some = smoothstep(u, 0.92, 0.985), sobra = 1 - some;
  const batidas = clamp((u - 0.32) / 0.2, 0, 1), bate = Math.abs(Math.sin(batidas * PI * 2)) * (batidas < 1 ? 1 : 0);
  const show = smoothstep(u, 0.55, 0.63) * sobra;
  const estica = Math.sin(clamp((u - 0.5) / 0.12, 0, 1) * PI);
  const respira = onda(u, 3);

  p.corpo.position.y = respira * 0.6 - estica * 3 + show * Math.abs(onda(u, 4)) * 3;
  p.corpo.scale.y = 1 - estica * 0.05 + show * 0.02;
  p.corpo.rotation.set(tira * (1 - show) * sobra * 0.1, 0, -show * 0.05);
  p.cabeca.rotation.set(tira * (1 - show) * sobra * 0.2 - show * 0.16, tira * (1 - show) * sobra * -0.1, show * 0.1);
  p.topete.scale.y = lerp(0.45, 1, clamp(tira + 1 - chega, 0, 1));
  if (show > 0.5) felizes(p); else piscar(p, u, 0.2, 0.03);
  abrirBico(p, show * (0.5 + Math.abs(onda(u, 5)) * 0.12) + estica * 0.2);
  p.sobrancelhas.forEach(s => { s.position.y = 16.5 + (show + bate * 0.3) * 1.6; });

  // a mão da esquerda da tela cuida da cartola
  const naCabeca: V3 = [-26, 146, 18], naFrente: V3 = [-24, 58, 34], aberta: V3 = [-44, 62, 30];
  const subiu = janela(u, 0.05, 0.13, 0.14, 0.28);
  let mao = mistura([-46, 42, 7], mistura([-50, 108, 20], naFrente, tira), Math.max(subiu, tira));
  mao = mistura(mao, aberta, show * 0.5);
  pose.maos[0] = mistura(mao, [-46, 42, 7], some);
  const onde = mistura([naCabeca[0] + 26, naCabeca[1] - 4, 4], [-6, 47, 56], tira);
  onde[1] += Math.sin(tira * PI) * 14 - bate * 2 + estica * 4; onde[2] += Math.sin(tira * PI) * 26;
  cartola.visible = chega * sobra > 0.02;
  cartola.position.set(onde[0] - show * 8, onde[1] + (tira ? 14 : 0) * tira, onde[2]);
  cartola.rotation.set(tira * PI - 0.12 * (1 - tira) + 0.16 * tira, 0, lerp(-0.12, 0.06, tira));
  cartola.scale.setScalar(Math.max(0.01, chega * sobra * (1 + mola(u - 0.09, 14, 40) * 0.12) * lerp(1, 0.86, tira)));
  cartola.scale.y *= 1 + estica * 0.16;

  // a da direita, da varinha
  const pega = smoothstep(u, 0.18, 0.27);
  const batendo: V3 = [44, 78 - bate * 13, 34], alto: V3 = [55, 112 + respira * 3, 16];
  pose.maos[1] = mistura(mistura([46, 42, 7], mistura(batendo, alto, show), pega), [46, 42, 7], some);
  varinha.visible = pega * sobra > 0.02;
  varinha.position.set(...pose.maos[1]);
  varinha.rotation.set(0.35 * (1 - show), 0, lerp(0.95 + bate * 0.4, -0.35, show));
  varinha.scale.setScalar(Math.max(0.01, pega * sobra));

  // faíscas: a cada batida e, depois, saindo da cartola
  lascas.forEach((e, i) => {
    if (show > 0.02) {
      const q = ((u - 0.55) * 3.2 + sorte(i)) % 1, a = lerp(0.1, PI - 0.1, sorte(i + 40));
      e.visible = u > 0.55;
      e.position.set(-10 + Math.cos(a) * (20 + q * 78), 78 + Math.sin(a) * (14 + q * 92), -34);
      e.rotation.z = q * 5 + i;
      e.scale.setScalar(Math.max(0.01, Math.sin(q * PI) * sobra * (0.75 + (i % 3) * 0.3)));
      return;
    }
    const q = (batidas * 2) % 1, a = (i / 14) * DUAS;
    e.visible = batidas > 0 && batidas < 1 && q > 0.25;
    const f = (q - 0.25) / 0.75, longe = 0.6 + sorte(i) * 0.8;
    e.position.set(8 + Math.cos(a) * (6 + f * 34) * longe, 72 + Math.sin(a) * (5 + f * 28) * longe, 72);
    e.rotation.z = i + f * 3;
    e.scale.setScalar(Math.max(0.01, Math.sin(f * PI) * (0.55 + sorte(i + 9) * 0.6)));
  });
  // baforada na hora em que sai
  nuvens.slice(0, 9).forEach((g, i) => {
    const q = clamp((u - 0.54) / 0.17, 0, 1), a = lerp(0, PI, i / 8);
    g.visible = q > 0 && q < 1;
    g.position.set(-10 + Math.cos(a) * (12 + q * 30), 68 + Math.sin(a) * (6 + q * 26), 58);
    g.rotation.z = a + q;
    g.scale.setScalar(Math.max(0.01, Math.sin(Math.sqrt(q) * PI) * 13));
  });

  // o peixe salta ao lado dele e cai de volta na cartola; o passarinho fica
  const salto = clamp((u - 0.56) / 0.3, 0, 1), arco = salto * PI;
  peixe.visible = salto > 0 && salto < 1;
  peixe.position.set(-14 - Math.sin(arco) * 66 + Math.sin(arco * 2) * 20, 58 + Math.sin(arco) * 100, 52);
  const dx = -Math.cos(arco) * 66 + Math.cos(arco * 2) * 40, dy = Math.cos(arco) * 100;
  peixe.rotation.set(0, 0, Math.atan2(dy, dx) + Math.sin(u * DUAS * 9) * 0.12);
  peixe.scale.setScalar(Math.max(0.01, Math.min(1, Math.sin(arco) * 3) * 1.15));
  const voa = smoothstep(u, 0.57, 0.76), ave = p.passaros[0];
  ave.g.visible = u > 0.57 && sobra > 0.02;
  ave.g.position.set(lerp(-10, 52, voa), lerp(62, 158, voa) + onda(u, 6) * 2.5, lerp(56, 26, voa));
  ave.g.rotation.y = -0.35;
  ave.g.scale.setScalar(Math.max(0.01, smoothstep(u, 0.57, 0.64) * sobra * 1.7));
  ave.asas.forEach((asa, k) => { asa.rotation.z = LADOS[k] * (0.25 + onda(u, 24) * 0.8); });
  aplicar(p, pose);
}

// ---------- varrer ----------

const PONTA_DO_CABO = 86;

function varrer(p: Pingo, u: number) {
  andar(p, u); // as pernas são as mesmas
  const { vassoura } = pecas(p);
  const vai = -onda(u, 2, 0.12); // duas varridas por ciclo
  const empurra = Math.max(0, onda(u, 2, 0.37));
  p.corpo.rotation.x = 0.13 + vai * 0.04;
  p.corpo.rotation.y *= 0.3;
  p.cabeca.rotation.x = 0.16;
  p.sobrancelhas.forEach((s, i) => { s.position.y = 15.6; s.rotation.z = LADOS[i] * 0.14; });
  const base = vec([0, 1 + Math.max(0, -empurra) + (1 - empurra) * 2.5 * Math.max(0, -vai), 62 + vai * 17]);
  const topo = vec([0, 83, 43 - vai * 4]);
  const rumo = topo.clone().sub(base).normalize();
  vassoura.visible = true;
  vassoura.position.copy(base);
  vassoura.quaternion.setFromUnitVectors(new THREE.Vector3(0, 1, 0), rumo);
  [0.58, 0.84].forEach((t, i) => {
    const alvo = base.clone().addScaledVector(rumo, PONTA_DO_CABO * t).sub(p.corpo.position);
    alcancar(p.bracos[i], [alvo.x + LADOS[i] * 4, alvo.y, alvo.z - 3], [LADOS[i], -0.1, -0.7]);
  });
  p.poeira.forEach((o, i) => {
    // cada varrida levanta quatro nuvenzinhas
    const q = (u * 2 + 1 + ((i % 4) * 0.09) - 0.42 + (i > 3 ? 0.5 : 0)) % 1, longe = 1 - (1 - q) ** 2;
    const r = Math.sin(Math.sqrt(q) * PI) * (5.5 + (i % 3) * 1.6);
    o.visible = r > 0.3;
    o.position.set(((i % 4) - 1.5) * 8, 4 + longe * (7 + (i % 3) * 6), 84 + longe * (12 + (i % 4) * 5));
    o.scale.setScalar(Math.max(0.01, r));
  });
}

export const ANIMACOES_DO_CORPO: Record<string, Animacao> = {
  falar: { pose: falar, quadros: 48, fps: 30, repete: true, giro: GIRO_PARADO, doisLados: true, qualidade: 0.88 },
  'falar-sentado': { pose: falarSentado, quadros: 48, fps: 30, repete: true, giro: GIRO_PARADO, doisLados: true, qualidade: 0.88 },
  'soco-topo': { pose: socoTopo, quadros: 24, fps: 30, repete: false, giro: 0.1, doisLados: false, qualidade: 0.86 },
  'soco-rosto-dir': { pose: (p, u) => socoRosto(p, u, 1), quadros: 24, fps: 30, repete: false, giro: 0, doisLados: false, qualidade: 0.86 },
  'soco-rosto-esq': { pose: (p, u) => socoRosto(p, u, -1), quadros: 24, fps: 30, repete: false, giro: 0, doisLados: false, qualidade: 0.86 },
  'soco-barriga': { pose: socoBarriga, quadros: 28, fps: 30, repete: false, giro: 0.3, doisLados: false, qualidade: 0.86 },
  'soco-pe': { pose: socoPe, quadros: 40, fps: 30, repete: false, giro: 0.15, doisLados: false, qualidade: 0.86 },
  puf: { pose: puf, quadros: 24, fps: 30, repete: false, giro: 0.2, doisLados: false, qualidade: 0.86 },
  magica: { pose: magica, quadros: 60, fps: 24, repete: false, giro: 0.15, doisLados: false, qualidade: 0.86 },
  varrer: { pose: varrer, quadros: 40, fps: 30, repete: true, giro: 0.85, doisLados: true, avanco: 60, qualidade: 0.86 },
};
