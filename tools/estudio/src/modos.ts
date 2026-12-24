// Modos do Pingo: hacker e programador. As peças são criadas na primeira vez em que aparecem,
// e `esconderModos` devolve tudo (roupa, tela, rosto) ao normal antes de cada pose.
import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import {
  type Animacao, LADOS, aplicar, espremidos, felizes, neutra, onda, piscar, sentar, suave,
} from './animacoes';
import { type V3, bico, capsula, contornoLente, esfera, mecha, torno, toro, tubo } from './formas';
import type { Pingo } from './modelo';

const PI = Math.PI, DUAS = PI * 2;
const { lerp, smoothstep, clamp } = THREE.MathUtils;
const VERDE = 0x2bff88;

/** 0 fora do trecho, 1 no meio; sobe e desce em `beira`. */
export const trecho = (u: number, de: number, ate: number, beira = 0.06) =>
  smoothstep(u, de, de + beira) * (1 - smoothstep(u, ate - beira, ate));
/** Cresce de 0 a 1 passando um pouco do ponto, como mola. */
export const estouro = (t: number) => {
  const x = clamp(t, 0, 1);
  return x === 0 ? 0 : x === 1 ? 1 : 1 + 2.7 * (x - 1) ** 3 + 1.7 * (x - 1) ** 2;
};
export const misturar = (a: V3, b: V3, t: number): V3 => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];

export const mat = (cor: number, aspereza = 0.5, extra: THREE.MeshPhysicalMaterialParameters = {}) =>
  new THREE.MeshPhysicalMaterial({ color: cor, roughness: aspereza, ...extra });

export function por(pai: THREE.Object3D, geo: THREE.BufferGeometry, m: THREE.Material, pos: V3 = [0, 0, 0], esc: V3 = [1, 1, 1], rot: V3 = [0, 0, 0]) {
  const o = new THREE.Mesh(geo, m);
  o.position.set(...pos); o.scale.set(...esc); o.rotation.set(...rot);
  o.castShadow = o.receiveShadow = true;
  pai.add(o);
  return o;
}
export function grupo(pai: THREE.Object3D, x = 0, y = 0, z = 0) {
  const g = new THREE.Group(); g.position.set(x, y, z); pai.add(g); return g;
}
export const caixa = (l: number, a: number, p: number, raio = 1) => new RoundedBoxGeometry(l, a, p, 4, raio);

/** Linhas de código verdes que emendam em cima e embaixo. */
function texturaCodigo() {
  const c = document.createElement('canvas');
  c.width = c.height = 128;
  const g = c.getContext('2d')!;
  g.fillStyle = '#04110a'; g.fillRect(0, 0, 128, 128);
  const linhas = [[8, 60], [22, 34, 66, 40], [22, 76], [36, 28, 72, 30], [8, 44, 60, 50], [22, 58], [8, 30]];
  linhas.forEach((l, i) => {
    g.fillStyle = i % 3 === 1 ? '#b6ffd6' : '#2bff88';
    for (let k = 0; k < l.length; k += 2) g.fillRect(l[k], 4 + i * 18.3, l[k + 1], 9);
  });
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  return t;
}

function criarModos(p: Pingo) {
  const preto = mat(0x16191f, 0.8, { sheen: 0.5, sheenRoughness: 0.5, sheenColor: new THREE.Color(0x3d7a5c) });
  const pretoEscuro = mat(0x0b0d11, 0.85);
  const verniz = mat(0x050608, 0.4, { clearcoat: 0.35, clearcoatRoughness: 0.3 });
  const verde = new THREE.MeshBasicMaterial({ color: VERDE });
  const branco = mat(0xffffff, 0.45, { clearcoat: 0.4 });
  const cinza = mat(0x3a4058, 0.45, { clearcoat: 0.4 });
  const aco = mat(0xc3c9e0, 0.28, { metalness: 0.8 });
  const vermelho = mat(0xf0353f, 0.35, { clearcoat: 0.7 });
  const cafe = mat(0x4a2411, 0.25, { clearcoat: 0.8 });
  const amarelo = mat(0xffd22e, 0.3, { clearcoat: 0.8 });
  const laranja = mat(0xff8a1f, 0.35, { clearcoat: 0.6 });
  const olho = mat(0x0b0b14, 0.12, { clearcoat: 1 });
  const vapor = mat(0xf1f1fa, 0.95);

  // ---------- roupa de hacker ----------
  // O capuz fica por baixo do headset, com o rosto aparecendo pela abertura.
  const capuz = grupo(p.cabeca);
  {
    const casca = torno([[29.6, 17], [32.6, 11], [35.2, 2], [35.4, -8], [32.6, -20], [24, -30], [11, -36], [0.01, -37.5]]);
    // O torno gira em volta de y; aqui o eixo dele é a direção do rosto. O alto ganha uma ponta para trás.
    casca.rotateX(PI / 2);
    const pos = casca.attributes.position;
    for (let i = 0; i < pos.count; i++) {
      const y = pos.getY(i), z = pos.getZ(i);
      const alto = Math.max(0, y / 35);
      pos.setXYZ(i, pos.getX(i) * (1 - alto * 0.05), y * 0.97 + alto ** 3 * 4 * smoothstep(-z, -14, 12), z - alto ** 2 * 3);
    }
    casca.computeVertexNormals();
    por(capuz, casca, Object.assign(preto, { side: THREE.DoubleSide }));
    por(capuz, toro(29.8, 3.6), pretoEscuro, [0, 0, 16.5], [1, 0.98, 1.1], [0, 0, 0]);
    // pescoço do capuz, que entra na gola
    por(capuz, esfera, preto, [0, -24, -8], [27, 17, 22]);
    // o topete escapa pela frente
    const fios = mat(0x12131f, 0.42, { clearcoat: 0.3 });
    const mechas: V3[][] = [
      [[-9, 24, 17], [-9, 28, 26], [-1, 27, 32], [6, 21, 32]],
      [[-2, 26, 17], [0, 31, 26], [8, 29, 31], [15, 21, 29]],
      [[6, 25, 17], [9, 28, 25], [16, 25, 26], [21, 17, 24]],
    ];
    mechas.forEach(m => por(capuz, mecha(m, 5), fios));
  }

  // Óculos escuros por cima dos de grau, com código correndo nas lentes.
  const codigo = texturaCodigo();
  const escuros = grupo(p.cabeca, 0, 2.5, 33.2);
  {
    codigo.repeat.set(1 / 24, 1 / 24);
    const vidro = new THREE.MeshBasicMaterial({ map: codigo });
    const aro = new THREE.ExtrudeGeometry(contornoLente(new THREE.Shape(), 30, 25, 11.4, -10.6, 5),
      { depth: 2, bevelEnabled: true, bevelSize: 0.6, bevelThickness: 0.6, bevelSegments: 3, curveSegments: 16 });
    const lente = new THREE.ShapeGeometry(contornoLente(new THREE.Shape(), 25.5, 21.5, 8.2, -8.2, 3.8), 16);
    for (const k of LADOS) {
      const lado = grupo(escuros, k * 15.4, 0, -1.2);
      lado.rotation.y = k * 0.17;
      por(lado, aro, verniz);
      por(lado, lente, vidro, [0, 0, 2.8]).castShadow = false;
      por(escuros, caixa(2.4, 4, 16, 1), verniz, [k * 31, 8, -8.5], [1, 1, 1], [0, k * 0.18, 0]);
    }
    por(escuros, caixa(8, 5, 3, 1.2), verniz, [0, 7, 1]);
  }

  // tampa preta no notebook e números que sobem da tela
  const tampaPreta = por(p.tampa, caixa(47, 31, 1.6, 0.8), pretoEscuro, [0, 15, 0.45]);
  // Virado para a câmera, qualquer que seja o giro do Pingo.
  const plano = grupo(p.giro);
  const bits = Array.from({ length: 7 }, (_, i) => {
    const g = grupo(plano);
    if (i % 2) por(g, capsula(1.5, 9), verde);
    else por(g, toro(3.6, 1.5), verde, [0, 0, 0], [1, 1.5, 1]);
    g.children.forEach(o => { o.castShadow = false; });
    return g;
  });

  // ---------- café ----------
  const caneca = grupo(p.corpo);
  {
    por(caneca, torno([[0.01, -9], [8, -9], [9.4, -7.4], [9.8, 0], [10, 9], [9.2, 9.6], [8.5, 9], [8.3, 4], [0.01, 4]]), branco);
    por(caneca, toro(5.6, 1.7, PI * 1.1), branco, [9, 0, 0], [1, 1.1, 1], [0, 0, -PI * 0.55]);
    // faixa roxa com um coração de Pingo não caberia: só a faixa, que se lê de longe
    por(caneca, torno([[9.75, -4], [10.15, -3.6], [10.3, 2.6], [10.1, 3]]), mat(0x7a35e8, 0.5));
  }
  const liquido = por(caneca, new THREE.CylinderGeometry(8.6, 8.4, 0.8, 48), cafe, [0, 7, 0]);

  const maquina = grupo(p.giro, 84, 0, 6);
  {
    // mesinha
    por(maquina, caixa(46, 4, 34, 1.6), mat(0xd49a5e, 0.6), [0, 40, 0]);
    for (const k of LADOS) for (const z of LADOS) por(maquina, capsula(2, 32), mat(0xa66f3b, 0.65), [k * 18, 18.5, z * 12]);
    // corpo da máquina: base, costas e cabeça
    por(maquina, caixa(38, 5, 28, 2), cinza, [0, 45, 0]);
    por(maquina, caixa(38, 46, 11, 3), vermelho, [0, 68, -9]);
    por(maquina, caixa(40, 19, 30, 5), vermelho, [0, 87, 0]);
    por(maquina, caixa(26, 1.2, 18, 0.5), aco, [0, 48, 3]);
    por(maquina, new THREE.CylinderGeometry(5, 3.6, 6, 32), aco, [0, 75.6, 5]);
    por(maquina, new THREE.CylinderGeometry(9, 11, 9, 40), aco, [0, 100, -2]);
    por(maquina, esfera, cinza, [0, 105.5, -2], [2.6, 2, 2.6]);
    por(maquina, new THREE.CylinderGeometry(5.6, 5.6, 1.4, 40), branco, [-10, 88, 15], [1, 1, 1], [PI / 2, 0, 0]);
    por(maquina, caixa(0.9, 4.6, 0.6, 0.2), olho, [-9.2, 89.4, 16], [1, 1, 1], [0, 0, -0.6]);
    for (const [i, c] of [0x3ee67a, 0xffc53d].entries()) por(maquina, esfera, mat(c, 0.3, { emissive: c, emissiveIntensity: 0.5 }), [4 + i * 8, 88, 15], [2.7, 2.7, 1.4]);
  }
  const fio = por(maquina, new THREE.CylinderGeometry(1.2, 1.2, 1, 16), cafe, [0, 66, 5]);
  const nuvens = Array.from({ length: 12 }, () => {
    const g = grupo(p.giro);
    por(g, esfera, vapor);
    por(g, esfera, vapor, [0.8, -0.3, 0.2], [0.68, 0.62, 0.68]);
    por(g, esfera, vapor, [-0.8, -0.2, 0.1], [0.62, 0.6, 0.62]);
    g.children.forEach(o => { o.castShadow = o.receiveShadow = false; });
    return g;
  });

  // ---------- símbolos ----------
  // O bug, ao pé da letra: uma joaninha folgada.
  const joaninha = grupo(p.giro);
  const elitros = LADOS.map(k => {
    const e = grupo(joaninha, 0, 3, -6);
    por(e, esfera, vermelho, [k * 3.6, 0, 6], [6.4, 7, 9.6]);
    por(e, esfera, olho, [k * 7.4, 4, 8], [2, 2, 2.2]);
    por(e, esfera, olho, [k * 5, 5.6, 2], [1.7, 1.7, 1.9]);
    return e;
  });
  por(joaninha, esfera, olho, [0, 0, 0], [7, 5.4, 9]);
  por(joaninha, esfera, olho, [0, 1.6, 10], [6, 5.6, 5]);
  for (const k of LADOS) {
    por(joaninha, esfera, branco, [k * 3, 3.4, 13], [2.7, 3.1, 1.9]);
    por(joaninha, esfera, olho, [k * 2.6, 3.2, 14.7], [1.2, 1.5, 0.7]);
    por(joaninha, tubo([[k * 2.4, 6, 10], [k * 4, 10, 11], [k * 6.4, 12, 12]], 0.7), olho);
    por(joaninha, esfera, olho, [k * 6.4, 12, 12], [1.4, 1.4, 1.4]);
  }

  // veia de raiva
  const veia = grupo(p.cabeca, 19, 22, 24);
  for (let i = 0; i < 4; i++) {
    const g = grupo(veia); g.rotation.z = i * PI / 2;
    por(g, tubo([[2, 8, 0], [2.4, 2.4, 1], [8, 2, 0]], 1.5), vermelho).castShadow = false;
  }

  const lampada = grupo(plano, 0, 176, 0);
  const brilhoLampada = mat(0xffe14a, 0.25, { emissive: 0xffc400, emissiveIntensity: 0.75, clearcoat: 1 });
  por(lampada, torno([[0.01, 15], [7, 13.4], [11.4, 7.6], [12, 1.4], [9, -5], [5.6, -9.6], [5, -12]]), brilhoLampada);
  [0, 1, 2].forEach(i => por(lampada, toro(4.6 - i * 0.4, 1.3), aco, [0, -13 - i * 2.6, 0], [1, 1, 1], [PI / 2, 0, 0]));
  por(lampada, esfera, olho, [0, -20.4, 0], [3, 1.8, 3]);
  const raios = Array.from({ length: 7 }, (_, i) => {
    const a = PI * (-0.12 + i * (1.24 / 6)), g = grupo(lampada, 0, 2, 0);
    g.rotation.z = a - PI / 2;
    por(g, capsula(1.7, 6), brilhoLampada, [0, 23, 0]).castShadow = false;
    return g;
  });

  const certo = grupo(plano, 0, 178, 0);
  por(certo, new THREE.CylinderGeometry(21, 21, 5, 64), mat(0x1fc46a, 0.35, { clearcoat: 0.8 }), [0, 0, 0], [1, 1, 1], [PI / 2, 0, 0]);
  por(certo, toro(20.6, 2.2), mat(0x0d9a4c, 0.4));
  por(certo, capsula(2.9, 8.5), branco, [-6.4, -3.6, 4], [1, 1, 1], [0, 0, PI / 4]);
  por(certo, capsula(2.9, 19), branco, [4, 0.6, 4], [1, 1, 1], [0, 0, -PI / 5]);

  const azul = mat(0x6d8dff, 0.4, { clearcoat: 0.6, emissive: 0x2b46c8, emissiveIntensity: 0.35 });
  const zzz = [0, 1, 2].map(() => {
    const g = grupo(plano);
    por(g, caixa(16, 3.8, 4, 1.4), azul, [0, 7, 0]);
    por(g, caixa(16, 3.8, 4, 1.4), azul, [0, -7, 0]);
    por(g, caixa(18, 3.8, 3.8, 1.4), azul, [0, 0, 0], [1, 1, 1], [0, 0, 0.79]);
    g.children.forEach(o => { o.castShadow = false; });
    return g;
  });
  const bolha = por(p.cabeca, esfera, mat(0xbfe9ff, 0.08, { transparent: true, opacity: 0.6, clearcoat: 1 }), [0, 0, 0]);
  bolha.castShadow = false;

  // ---------- pato de borracha ----------
  const pato = grupo(p.corpo);
  por(pato, esfera, amarelo, [0, 0, 0], [12.5, 9.4, 14]);
  por(pato, mecha([[0, 2, -9], [0, 6, -14], [0, 11, -16]], 5), amarelo);
  for (const k of LADOS) por(pato, esfera, amarelo, [k * 10.6, 1.4, -1], [3.4, 5, 8], [0.25, 0, 0]);
  const cabecaPato = grupo(pato, 0, 13.5, 6);
  por(cabecaPato, esfera, amarelo, [0, 3, 0], [9.4, 9, 9]);
  por(cabecaPato, mecha([[0, 10, 0], [0.5, 14, -1], [2, 16, -4]], 2), amarelo);
  por(cabecaPato, bico(5.4, 2.4, 7.4, 0.8), laranja, [0, 1, 7.4]);
  for (const k of LADOS) {
    por(cabecaPato, esfera, olho, [k * 4.4, 5.6, 7], [1.9, 2.5, 1.2]);
    por(cabecaPato, esfera, new THREE.MeshBasicMaterial({ color: 0xffffff }), [k * 4.4 + 0.6, 6.6, 8], [0.7, 0.8, 0.4]);
  }

  const pecas = [capuz, escuros, tampaPreta, caneca, maquina, fio, joaninha, veia, lampada, certo, bolha, pato, ...bits, ...nuvens, ...zzz];
  const estampa = p.corpo.children.find(o => o instanceof THREE.Mesh && o.material.emissiveMap) as THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;
  // Como cada cor era, para voltar.
  const normais = [p.moletom.color, p.moletom.sheenColor, p.moletomEscuro.color, p.moletomEscuro.sheenColor, p.visor.color,
    p.luzTela.color, p.rosto.color, estampa.material.color, estampa.material.emissive].map(cor => ({ cor, era: cor.clone() }));
  return {
    capuz, escuros, codigo, tampaPreta, plano, bits, caneca, liquido, maquina, fio, nuvens, joaninha, elitros, veia, lampada,
    raios, certo, zzz, bolha, pato, cabecaPato, pecas, estampa, normais, inclinacaoTampa: p.tampa.rotation.x, notebookZ: p.notebook.position.z,
  };
}

const prontas = new WeakMap<Pingo, ReturnType<typeof criarModos>>();
function modos(p: Pingo) {
  let m = prontas.get(p);
  if (!m) prontas.set(p, m = criarModos(p));
  return m;
}

/** Tira roupa, acessórios e cores dos modos. Chamado por `neutra`. */
export function esconderModos(p: Pingo) {
  const m = modos(p);
  m.pecas.forEach(o => { o.visible = false; });
  m.normais.forEach(({ cor, era }) => cor.copy(era));
  p.topete.visible = true;
  p.tampa.rotation.x = m.inclinacaoTampa; p.notebook.position.z = m.notebookZ;
  p.olhos.forEach(o => { o.feliz.rotation.z = 0; o.feliz.position.y = -2; });
  m.escuros.position.set(0, 2.5, 33.2); m.escuros.rotation.set(0, 0, 0);
  m.plano.rotation.y = -p.giro.rotation.y;
}

/** Só chame depois de `neutra` ou `sentar`. */
function vestirHacker(p: Pingo, u: number) {
  const m = modos(p);
  m.capuz.visible = m.escuros.visible = m.tampaPreta.visible = true;
  p.topete.visible = false;
  p.moletom.color.set(0x16191f); p.moletom.sheenColor.set(0x3d7a5c);
  p.moletomEscuro.color.set(0x0b0d11); p.moletomEscuro.sheenColor.set(0x24503a);
  m.estampa.material.color.set(VERDE); m.estampa.material.emissive.set(VERDE);
  p.visor.color.set(VERDE);
  p.luzTela.color.set(VERDE);
  m.codigo.offset.y = -Math.round(u * 60) / 60 * 2;
  return m;
}

/** Números que sobem da tela e somem. Emendam no fim do ciclo. */
function subirBits(m: ReturnType<typeof modos>, u: number, x: number, forca = 1) {
  m.bits.forEach((b, i) => {
    const t = (u * 2 + i / m.bits.length) % 1;
    b.visible = true;
    b.position.set(x + Math.sin(i * 2.4) * 13 + onda(t, 1, i * 0.3) * 3, 58 + t * 92, 40);
    b.scale.setScalar(Math.max(0.01, Math.min(1, Math.sin(t * PI) * 1.8) * 0.85 * forca));
  });
}

/** Solta uma nuvenzinha: `t` vai de 0 a 1 e fora disso ela não aparece. */
export function nuvem(o: THREE.Object3D, t: number, de: V3, ate: V3, tamanho: number) {
  o.visible = t > 0 && t < 1;
  o.position.set(...misturar(de, ate, 1 - (1 - clamp(t, 0, 1)) ** 2));
  o.scale.setScalar(Math.max(0.01, Math.sin(Math.sqrt(clamp(t, 0, 1)) * PI) * tamanho));
}

function hacker(p: Pingo, u: number) {
  const pose = sentar(p, 1, true);
  const m = vestirHacker(p, u);
  p.notebook.visible = true;
  p.luzTela.intensity = 420;
  p.corpo.rotation.x = 0.1;
  p.corpo.position.y += onda(u, 6) * 0.5;
  // balança no ritmo da música
  p.cabeca.rotation.set(0.16 + onda(u, 4) * 0.05, onda(u) * 0.1, onda(u, 2) * 0.05);
  p.sobrancelhas.forEach((s, i) => { s.position.y = 17.4; s.rotation.z = LADOS[i] * 0.28; });
  p.mandibula.rotation.x = 0.16;
  LADOS.forEach((k, i) => {
    const bate = onda(u, 15, i * 0.5);
    pose.maos[i] = [k * 13 + onda(u, 4, i * 0.3) * 5, 50 + bate * 4.2, 42 + onda(u, 3, i * 0.4) * 2.5];
  });
  p.teclas.forEach((t, i) => { t.position.y = 2.2 - (onda(u, 10, i * 0.37) > 0.4 ? 0.8 : 0); });
  subirBits(m, u, Math.sin(p.giro.rotation.y) * 112);
  aplicar(p, pose);
}

/** Levanta os óculos, confere se não vem ninguém e pede segredo. */
function hackerOlha(p: Pingo, u: number) {
  const pose = sentar(p, 1, true);
  const m = vestirHacker(p, u);
  p.notebook.visible = true;
  p.luzTela.intensity = 420;
  const levanta = trecho(u, 0.04, 0.96, 0.1);
  const segredo = trecho(u, 0.54, 0.95, 0.09);
  const olha = trecho(u, 0.17, 0.36, 0.05) - trecho(u, 0.36, 0.55, 0.05);
  p.corpo.rotation.x = 0.07 + segredo * 0.06;
  p.cabeca.rotation.set(0.1 - segredo * 0.04, olha * -0.6, olha * 0.07 + segredo * 0.12);
  m.escuros.position.y = 2.5 + levanta * 17;
  m.escuros.position.z = 33.2 - levanta * 5;
  m.escuros.rotation.x = levanta * -0.55;
  p.olhos.forEach(o => {
    o.aberto.scale.set(1, lerp(1, 0.62, segredo), 1);
    o.aberto.position.x = olha * -2;
  });
  p.sobrancelhas.forEach((s, i) => { s.position.y = 15.4 + segredo * (i ? 0.4 : 3); s.rotation.z = LADOS[i] * 0.24; });
  p.mandibula.rotation.x = segredo * 0.12;
  LADOS.forEach((k, i) => {
    const teclado: V3 = [k * 13, 49, 42];
    pose.maos[i] = teclado;
    if (i === 1) {
      // empurra os óculos e depois vai ao bico
      const mexe = trecho(u, 0, 0.17, 0.08) + trecho(u, 0.88, 1, 0.05);
      pose.maos[i] = misturar(misturar(teclado, [33, 108, 26], Math.min(1, mexe)), [2, 99, 47], segredo);
    }
  });
  subirBits(m, u, 82, 0.9);
  aplicar(p, pose);
}

/** A joaninha aparece, ele perde a paciência, bate o pé e solta fumaça. */
function bug(p: Pingo, u: number) {
  const pose = neutra(p), m = modos(p);
  const ve = trecho(u, 0.1, 0.42, 0.06);
  const raiva = smoothstep(u, 0.26, 0.42) * (1 - smoothstep(u, 0.84, 0.97));
  const treme = onda(u, 22) * raiva;
  // Pé esquerdo, pé direito: três batidas de cada.
  LADOS.forEach((k, i) => {
    const sobe = Math.max(0, onda(u, 5, i * 0.5)) * raiva;
    pose.pes[i] = [k * (14 + sobe * 3), TORNOZELO + sobe * 15, sobe * 6];
    pose.giroPes[i] = [sobe * -0.35, k * 0.14, 0];
    const sacode = onda(u, 8, i * 0.5);
    pose.maos[i] = misturar(misturar([k * 46, 42, 7], [k * 41, 66, 26], ve), [k * (56 + sacode * 3), 84 + sacode * 19, 18], raiva);
  });
  p.raiz.position.x = treme * 1.3;
  p.corpo.position.y = -Math.abs(onda(u, 5)) * raiva * 2;
  p.corpo.rotation.set(0.1 * raiva, 0, onda(u, 5) * 0.06 * raiva);
  p.corpo.scale.set(1 + raiva * 0.04, 1 - raiva * 0.02, 1 + raiva * 0.04);
  p.cabeca.rotation.set(0.05 * raiva, 0.12 * ve * (1 - raiva), treme * 0.05);
  p.topete.scale.y = 1 + raiva * 0.45 + ve * 0.15;
  p.olhos.forEach(o => { o.aberto.scale.setScalar(1 + ve * 0.22); o.aberto.position.set(ve * 1.2, ve * 1.4, 0); });
  if (raiva > 0.5) espremidos(p);
  p.sobrancelhas.forEach((s, i) => {
    s.position.y = 16.5 + ve * 2 * (1 - raiva) - raiva * 3;
    s.rotation.z = LADOS[i] * lerp(-0.1, 0.5, raiva);
  });
  p.mandibula.rotation.x = ve * 0.4 * (1 - raiva) + raiva * (0.6 + onda(u, 9) * 0.14);
  p.rosto.color.lerp(new THREE.Color(1, 0.05, 0.03), raiva * 0.95);
  m.veia.visible = raiva > 0.05;
  m.veia.scale.setScalar(Math.max(0.01, raiva * (1.15 + onda(u, 9) * 0.18)));

  // a fumaça sai das orelhas, por cima do headset
  m.nuvens.forEach((o, i) => {
    const k = LADOS[i % 2], t = (u * 3.4 + (i >> 1) / 6) % 1;
    nuvem(o, raiva > 0.3 ? t : 0, [k * 46, 119, -4], [k * (70 + (i % 3) * 4), 150 + (i % 4) * 5, -4], 9 * raiva);
  });

  // chega voando, dança enquanto ele grita e vai embora
  const chega = suave(clamp(u / 0.16, 0, 1)), vai = smoothstep(u, 0.84, 1);
  m.joaninha.visible = u > 0 && u < 1;
  m.joaninha.position.set(lerp(112, 24, chega) + vai * 78 + onda(u, 3) * 3, lerp(184, 204, chega) - vai * 10 + onda(u, 7) * 4, 20);
  m.joaninha.rotation.set(0.15, -0.45 + vai * 1.6, onda(u, 7) * 0.22);
  m.joaninha.scale.setScalar(Math.max(0.01, 1.15 * Math.min(1, chega * 2.5) * (1 - vai)));
  m.elitros.forEach((e, i) => { e.rotation.z = LADOS[i] * -(0.3 + onda(u, 20) * 0.22); });
  aplicar(p, pose);
}

const TORNOZELO = 10;
/** Onde ele segura a caneca, em frente ao peito. */
const SEGURA: V3 = [23, 71, 37];
const mao = (caneca: V3): V3 => [caneca[0] + 6, caneca[1] - 3, caneca[2] - 4];

function porCaneca(m: ReturnType<typeof modos>, onde: V3, inclina = 0, tamanho = 1) {
  m.caneca.visible = tamanho > 0.02;
  m.caneca.position.set(...onde);
  m.caneca.rotation.set(-inclina, 0, 0);
  m.caneca.scale.setScalar(Math.max(0.01, tamanho));
}

/** Vapor subindo da caneca; `lugar` em coordenadas do corpo. */
function vaporizar(m: ReturnType<typeof modos>, u: number, [x, y, z]: V3, forca: number, de = 0) {
  for (let i = 0; i < 4; i++) {
    const t = (u * 3 + i / 4) % 1;
    const o = m.nuvens[de + i];
    nuvem(o, forca > 0.05 ? t : 0, [x, y + 12, z], [x + onda(t, 1, i * 0.25) * 6, y + 40, z], 6 * forca);
  }
}

/** A cafeteira enche a caneca e ele não se aguenta de vontade. */
function cafeMaquina(p: Pingo, u: number) {
  const pose = neutra(p), m = modos(p);
  const surge = estouro(u / 0.13), some = smoothstep(u, 0.88, 0.99);
  const enche = smoothstep(u, 0.2, 0.72);
  const ansia = trecho(u, 0.14, 0.76, 0.06);
  const pega = smoothstep(u, 0.76, 0.86);
  m.maquina.visible = surge > 0.01 && some < 0.99;
  m.maquina.scale.set(1, Math.max(0.01, surge * (1 - some)), 1).multiplyScalar(lerp(1, 0.7, some));
  m.maquina.rotation.z = onda(u, 24) * 0.012 * trecho(u, 0.2, 0.72);

  const jorra = u > 0.2 && u < 0.72;
  const topo = 72.5, nivel = lerp(52, 63, enche);
  m.fio.visible = jorra;
  m.fio.scale.y = topo - nivel; m.fio.position.y = (topo + nivel) / 2;

  // Na máquina, a caneca acompanha a mesinha; depois vai para a asa dele.
  const naMaquina: V3 = [84, 58, 11];
  const pulo = Math.abs(onda(u, 5)) * ansia;
  const onde = misturar(naMaquina, SEGURA, pega);
  onde[1] += Math.sin(pega * PI) * 14;
  porCaneca(m, onde, 0, u < 0.76 ? clamp(surge, 0, 1) : 1);
  m.liquido.position.y = lerp(-7, 7, enche);
  // A caneca fica no corpo; enquanto está na máquina, não pode pular com ele.
  p.corpo.rotation.set(0.05 * ansia, 0, 0);
  p.raiz.position.y = pulo * 7;
  if (pega < 0.01) m.caneca.position.y -= pulo * 7;

  p.cabeca.rotation.set(0.1 * ansia, 0.5 * (ansia + trecho(u, 0.05, 0.2)) * 0.8, 0.08 * ansia);
  p.olhos.forEach(o => { o.aberto.scale.setScalar(1 + ansia * 0.2); o.aberto.position.x = ansia * 1.1; });
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + ansia * 1.8; s.rotation.z = LADOS[i] * (-0.1 - ansia * 0.15); });
  p.mandibula.rotation.x = ansia * 0.3;
  if (u > 0.8) felizes(p);
  LADOS.forEach((k, i) => {
    // esfrega as asas na frente do peito
    const esfrega = onda(u, 11, i * 0.5);
    pose.maos[i] = misturar([k * 46, 42, 7], [k * 9 + 5, 66 + esfrega * 5, 38], ansia);
    pose.pes[i][1] += pulo * 1.5;
    pose.giroPes[i][0] = pulo * 0.35;
  });
  // vai buscar a caneca e fica com ela
  const busca = smoothstep(u, 0.7, 0.78);
  pose.maos[1] = misturar(pose.maos[1], pega > 0 ? mao(onde) : [66, 60, 14], busca);
  vaporizar(m, u, [84, 58, 25], trecho(u, 0.26, 0.8));
  aplicar(p, pose);
}

/** Bebe de olhos fechados e, de repente, liga na tomada. */
function cafeBeber(p: Pingo, u: number) {
  const pose = neutra(p), m = modos(p);
  const bebe = trecho(u, 0.08, 0.5, 0.12);
  const energia = trecho(u, 0.56, 0.94, 0.05);
  const guarda = smoothstep(u, 0.86, 0.96);
  const treme = onda(u, 26) * energia;
  const onde = misturar(SEGURA, [5, 104, 50], bebe);
  onde[1] += energia * 3 + treme;
  porCaneca(m, onde, bebe * 0.75, 1 - guarda);
  m.liquido.position.y = lerp(7, -5, smoothstep(u, 0.18, 0.46));
  const gole = bebe > 0.95 ? onda(u, 9) : 0;
  p.corpo.rotation.x = -0.1 * bebe;
  p.corpo.scale.set(1 + gole * 0.012, 1, 1 + gole * 0.012);
  p.cabeca.rotation.set(-0.24 * bebe - 0.05 * energia, 0, treme * 0.03);
  p.raiz.position.set(treme * 1.2, trecho(u, 0.55, 0.7, 0.07) * 13, 0);
  p.topete.scale.y = 1 + energia * 0.75;
  p.topete.rotation.z = treme * 0.06;
  p.mandibula.rotation.x = 0.3 * bebe + 0.6 * energia;
  if (bebe > 0.5) felizes(p);
  p.olhos.forEach(o => o.aberto.scale.setScalar(1 + 0.38 * energia));
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + 3.4 * energia + bebe; s.rotation.z = LADOS[i] * (-0.1 - 0.2 * energia); });
  pose.maos[0] = misturar(misturar([-46, 42, 7], [-14, 92, 42], bebe), [-54, 98 + treme * 3, 12], energia);
  pose.maos[1] = misturar(mao(onde), [46, 42, 7], guarda);
  LADOS.forEach((_, i) => { pose.pes[i][1] += p.raiz.position.y * 0.1; });
  vaporizar(m, u, SEGURA, trecho(u, -0.1, 0.1) + trecho(u, 0.5, 0.86) * 0.8);
  p.estrelas.forEach((e, i) => {
    const t = clamp((u - 0.57 - i * 0.05) / 0.26, 0, 1), a = [2.5, 0.65, 1.55][i];
    e.visible = t > 0 && t < 1;
    e.position.set(Math.cos(a) * (46 + t * 20), 124 + Math.sin(a) * (22 + t * 18), 10);
    e.rotation.set(0, 0, t * 3);
    e.scale.setScalar(Math.max(0.01, Math.sin(t * PI) * 1.3));
  });
  aplicar(p, pose);
}

/** Coça o queixo e a lâmpada acende. */
function ideia(p: Pingo, u: number) {
  const pose = neutra(p), m = modos(p);
  const pensa = trecho(u, 0, 0.34, 0.1);
  const acende = estouro((u - 0.3) / 0.16), apaga = smoothstep(u, 0.86, 0.98);
  const eureka = smoothstep(u, 0.3, 0.42) * (1 - smoothstep(u, 0.86, 1));
  const pulo = Math.sin(clamp((u - 0.32) / 0.3, 0, 1) * PI);
  p.raiz.position.y = pulo * 9;
  p.corpo.rotation.z = eureka * -0.05;
  p.cabeca.rotation.set(0.03 * eureka, -0.25 * pensa, 0.14 * pensa);
  p.olhos.forEach(o => { o.aberto.position.set(-1.4 * pensa, 1.8 * pensa + 0.8 * eureka, 0); o.aberto.scale.setScalar(1 + eureka * 0.22); });
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + eureka * 2.6 + (i ? pensa * 2.4 : 0); s.rotation.z = LADOS[i] * (-0.1 - eureka * 0.12); });
  p.mandibula.rotation.x = eureka * 0.6;
  p.topete.scale.y = 1 + eureka * 0.15;
  LADOS.forEach((k, i) => {
    pose.maos[i] = i
      ? misturar(misturar([46, 42, 7], [16, 88, 38 + onda(u, 9) * 1.5], pensa), [57, 118, 8], eureka)
      : misturar([-46, 42, 7], [-43, 52, 16], eureka);
    pose.pes[i] = [k * (14 + pulo * 3), TORNOZELO + pulo * 2, 0];
    pose.giroPes[i][0] = pulo * 0.35;
  });
  m.lampada.visible = u > 0.3 && u < 0.98;
  m.lampada.scale.setScalar(Math.max(0.01, acende * (1 - apaga) * 1.08));
  m.lampada.position.y = 192 + pulo * 7;
  m.lampada.rotation.z = onda(u, 3) * 0.08 * eureka;
  m.raios.forEach((r, i) => { r.scale.setScalar(Math.max(0.01, 1 + onda(u, 6, i * 0.5) * 0.22)); r.visible = u > 0.36; });
  aplicar(p, pose);
}

/** Verde! Soca o ar e o confete explode. */
function compilou(p: Pingo, u: number) {
  const pose = neutra(p), m = modos(p);
  const agacha = trecho(u, 0, 0.2, 0.09);
  const ar = clamp((u - 0.16) / 0.42, 0, 1), salto = Math.sin(ar * PI);
  const festeja = smoothstep(u, 0.16, 0.26) * (1 - smoothstep(u, 0.86, 1));
  p.raiz.position.y = salto * 24;
  p.corpo.position.y = -agacha * 8;
  p.corpo.scale.y = 1 - agacha * 0.06 + salto * 0.03;
  p.corpo.rotation.z = festeja * 0.09;
  p.cabeca.rotation.set(agacha * 0.12 + festeja * 0.03, 0.1 * festeja, festeja * -0.06);
  p.topete.scale.y = 1 + salto * 0.2;
  if (festeja > 0.4) felizes(p);
  p.sobrancelhas.forEach(s => { s.position.y = 16.5 + festeja * 2.2; });
  p.mandibula.rotation.x = festeja * (0.6 + onda(u, 5) * 0.1);
  const bomba = u > 0.58 ? onda(u, 6) * festeja : 0;
  pose.maos[0] = misturar(misturar([-46, 42, 7], [-42, 56, 20], agacha), [-39, 60 + bomba * 5, 27], festeja);
  pose.maos[1] = misturar(misturar([46, 42, 7], [38, 50, 24], agacha), [44, 119 + bomba * 7, 14], festeja);
  LADOS.forEach((k, i) => {
    pose.pes[i] = [k * (14 + salto * 3), TORNOZELO + salto * (i ? 10 : 1), salto * (i ? -7 : 2)];
    pose.giroPes[i] = [salto * (i ? 0.7 : 0.3), k * 0.14, 0];
  });
  const surge = estouro((u - 0.24) / 0.16), some = smoothstep(u, 0.88, 0.99);
  m.certo.visible = u > 0.24 && some < 1;
  m.certo.scale.setScalar(Math.max(0.01, surge * (1 - some)));
  m.certo.position.set(-66, 192 + onda(u, 2) * 2, 0);
  m.certo.rotation.z = (1 - clamp(surge, 0, 1)) * 1.2 + onda(u, 2) * 0.08;
  p.confete.forEach((c, i) => {
    const t = clamp((u - 0.24 - (i % 3) * 0.02) / 0.68, 0, 1), a = i * 2.4, longe = 1 - (1 - t) ** 2.6;
    c.visible = t > 0 && t < 1;
    c.position.set(Math.cos(a) * longe * (62 + (i * 37) % 44), 128 + Math.abs(Math.sin(i * 1.7)) * 74 * longe - t * t * 118, Math.sin(a) * longe * 40);
    c.rotation.set((u * 2 + i) * DUAS, u * DUAS + i, a);
    c.scale.setScalar(Math.max(0.01, Math.min(1, Math.sin(t * PI) * 3)));
  });
  aplicar(p, pose);
}

/** Dormiu com o queixo em cima do notebook. */
function cochilo(p: Pingo, u: number) {
  const pose = sentar(p, 1, true), m = modos(p);
  const r = onda(u, 1); // uma respirada por ciclo
  p.notebook.visible = true;
  p.notebook.position.z = 58;
  p.tampa.rotation.x = 0.1;
  p.luzTela.intensity = 200;
  p.corpo.rotation.x = 0.27 + r * 0.014;
  p.corpo.position.y += r * 0.6;
  p.corpo.scale.set(1 + r * 0.014, 1 + r * 0.008, 1 + r * 0.014);
  p.cabeca.rotation.set(0.16 + r * 0.025, 0.05, 0.26 + r * 0.02);
  p.olhos.forEach(o => { o.aberto.visible = false; o.feliz.visible = true; o.feliz.rotation.z = PI; o.feliz.position.y = 1; });
  p.sobrancelhas.forEach((s, i) => { s.position.y = 15.6; s.rotation.z = LADOS[i] * -0.22; });
  p.mandibula.rotation.x = 0.1 + Math.max(0, r) * 0.12;
  LADOS.forEach((k, i) => { pose.maos[i] = [k * 14, 60, 40]; });
  const cheia = 0.5 + r * 0.5;
  m.bolha.visible = true;
  m.bolha.scale.setScalar(2.5 + cheia * 7.5);
  m.bolha.position.set(8 + cheia * 5, -8 - cheia * 2, 38 + cheia * 4);
  m.zzz.forEach((z, i) => {
    const t = (u + i / 3) % 1;
    z.visible = true;
    z.position.set(44 + t * 34 + onda(t, 1.5) * 4, 98 + t * 62, 40);
    z.rotation.z = -0.12 + onda(t, 1) * 0.18;
    z.scale.setScalar(Math.max(0.01, Math.min(1, Math.sin(t * PI) * 2) * (0.5 + t * 0.7)));
  });
  aplicar(p, pose);
}

/** Explica o problema para o pato, que concorda com tudo. */
function pato(p: Pingo, u: number) {
  const pose = neutra(p), m = modos(p);
  const tem = estouro(u / 0.12) * (1 - smoothstep(u, 0.92, 1));
  const explica = trecho(u, 0.1, 0.5, 0.07);
  const responde = trecho(u, 0.5, 0.74, 0.04);
  const entende = trecho(u, 0.72, 0.97, 0.06);
  const conversa = trecho(u, 0.02, 0.98, 0.09);
  const onde: V3 = [-55, 76, 34];
  pose.maos[0] = misturar([-46, 42, 7], [-52, 60, 30], conversa);
  // a asa livre desenha o problema no ar
  const a = u * 5 * DUAS;
  pose.maos[1] = misturar(misturar([46, 42, 7], [50 + Math.cos(a) * 7, 78 + Math.sin(a) * 11, 28], explica), [52, 108, 14], entende);
  pose.maos[1] = misturar(pose.maos[1], [17, 86, 38], responde); // asa no queixo, ouvindo

  const cabecada = Math.max(0, onda((u - 0.5) / 0.24, 2.5, -0.25) * 0.5 + 0.5) * responde;
  m.pato.visible = tem > 0.02;
  m.pato.position.set(...onde);
  m.pato.rotation.set(cabecada * 0.16, 0.5 - responde * 0.1, 0);
  m.pato.scale.set(tem * (1 + cabecada * 0.08), tem * (1 - cabecada * 0.13), tem * (1 + cabecada * 0.08));
  m.cabecaPato.rotation.set(cabecada * 0.6, 0, 0);

  const olhaPato = conversa * (1 - entende);
  const sim = onda(u, 11) * entende;
  p.cabeca.rotation.set(0.14 * olhaPato + (0.07 + sim * 0.07) * entende, -0.52 * olhaPato, 0.1 * responde);
  p.corpo.rotation.set(0, -0.12 * olhaPato, 0.04 * olhaPato);
  p.olhos.forEach(o => { o.aberto.position.set(-1.4 * olhaPato, -1 * olhaPato, 0); });
  p.mandibula.rotation.x = explica * (0.26 + onda(u, 13) * 0.24) + entende * 0.4;
  p.sobrancelhas.forEach((s, i) => {
    s.position.y = 16.5 + (i ? 2.4 : 0) * responde + entende * 2 + explica * onda(u, 6) * 1;
    s.rotation.z = LADOS[i] * lerp(-0.1, 0.16, explica);
  });
  if (entende > 0.4) felizes(p); else piscar(p, u, 0.56, 0.03);
  p.raiz.position.y = Math.abs(onda(u, 5.5)) * entende * 4;
  aplicar(p, pose);
}

export const MODOS: Record<string, Animacao> = {
  hacker: { pose: hacker, quadros: 60, fps: 30, repete: true, giro: 0.85, doisLados: true, qualidade: 0.82 },
  'hacker-olha': { pose: hackerOlha, quadros: 48, fps: 24, repete: false, giro: 0.3, doisLados: false, qualidade: 0.82 },
  bug: { pose: bug, quadros: 60, fps: 30, repete: false, giro: 0.15, doisLados: false, qualidade: 0.82 },
  'cafe-maquina': { pose: cafeMaquina, quadros: 60, fps: 24, repete: false, giro: 0.15, doisLados: false, qualidade: 0.82 },
  'cafe-beber': { pose: cafeBeber, quadros: 60, fps: 24, repete: false, giro: 0.15, doisLados: false, qualidade: 0.82 },
  ideia: { pose: ideia, quadros: 40, fps: 30, repete: false, giro: 0.15, doisLados: false, qualidade: 0.82 },
  compilou: { pose: compilou, quadros: 48, fps: 30, repete: false, giro: 0.15, doisLados: false, qualidade: 0.82 },
  cochilo: { pose: cochilo, quadros: 60, fps: 20, repete: true, giro: 0.35, doisLados: false, qualidade: 0.82 },
  pato: { pose: pato, quadros: 60, fps: 24, repete: false, giro: 0.15, doisLados: false, qualidade: 0.82 },
};
