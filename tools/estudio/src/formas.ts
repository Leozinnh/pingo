// Peças geométricas reutilizadas pelo modelo do Pingo.
import * as THREE from 'three';

export type V3 = [number, number, number];
export const vec = (p: V3) => new THREE.Vector3(...p);

export const esfera = new THREE.SphereGeometry(1, 64, 48);
/** Metade de cima da esfera. */
export const cupula = new THREE.SphereGeometry(1, 64, 32, 0, Math.PI * 2, 0, Math.PI / 2);

export const toro = (raio: number, tubo: number, arco = Math.PI * 2) =>
  new THREE.TorusGeometry(raio, tubo, 20, 96, arco);

export const capsula = (raio: number, comprimento: number) =>
  new THREE.CapsuleGeometry(raio, comprimento, 12, 32);

/** Superfície de revolução a partir de um perfil [raio, altura]. */
export function torno(perfil: [number, number][]) {
  const curva = new THREE.SplineCurve(perfil.map(p => new THREE.Vector2(...p)));
  return new THREE.LatheGeometry(curva.getPoints(64), 96);
}

/** Tubo ao longo de uma curva; `raio` pode variar de 0 (início) a 1 (fim). */
export function tubo(pontos: V3[], raio: number | ((t: number) => number), lados = 14, passos = 48) {
  const curva = new THREE.CatmullRomCurve3(pontos.map(vec));
  const geo = new THREE.TubeGeometry(curva, passos, 1, lados);
  const pos = geo.attributes.position;
  const p = new THREE.Vector3();
  for (let i = 0; i <= passos; i++) {
    const centro = curva.getPointAt(i / passos);
    const r = typeof raio === 'number' ? raio : raio(i / passos);
    for (let j = 0; j <= lados; j++) {
      const k = i * (lados + 1) + j;
      p.fromBufferAttribute(pos, k).sub(centro).multiplyScalar(r).add(centro);
      pos.setXYZ(k, p.x, p.y, p.z);
    }
  }
  geo.computeVertexNormals();
  return geo;
}

/** Mecha de cabelo: base arredondada que afina até a ponta. */
export const mecha = (pontos: V3[], raio: number) =>
  tubo(pontos, t => raio * Math.max(0, 1 - t ** 2.2) ** 0.75 * Math.min(1, 0.3 + t * 2.6) + 0.05);

/** Espiral no plano XY, do centro para fora. */
export const espiral = (raio: number, voltas: number, grossura: number) =>
  tubo(Array.from({ length: 40 }, (_, i): V3 => {
    const t = i / 39, a = t * voltas * Math.PI * 2;
    return [Math.cos(a) * raio * t, Math.sin(a) * raio * t, 0];
  }), grossura, 10, 160);

/** Estrela de cinco pontas com volume, no plano XY. */
export function estrela(fora: number, dentro: number, espessura: number) {
  const forma = new THREE.Shape(Array.from({ length: 10 }, (_, i) => {
    const a = (i / 10) * Math.PI * 2 + Math.PI / 2, r = i % 2 ? dentro : fora;
    return new THREE.Vector2(Math.cos(a) * r, Math.sin(a) * r);
  }));
  return new THREE.ExtrudeGeometry(forma, {
    depth: espessura, bevelEnabled: true, bevelSize: 0.9, bevelThickness: 0.9, bevelSegments: 4,
  }).center();
}

/** Fita achatada (hastes dos óculos): altura no eixo Y, espessura na lateral. */
export function fita(pontos: V3[], altura: (t: number) => number, espessura: number) {
  const passos = 48;
  const curva = new THREE.CatmullRomCurve3(pontos.map(vec));
  const verts: number[] = [];
  const idx: number[] = [];
  const cima = new THREE.Vector3(0, 1, 0);
  for (let i = 0; i <= passos; i++) {
    const t = i / passos;
    const c = curva.getPointAt(t);
    const lado = curva.getTangentAt(t).cross(cima).normalize();
    const h = altura(t) / 2;
    for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
      const v = c.clone().addScaledVector(lado, (a * espessura) / 2).addScaledVector(cima, b * h);
      verts.push(v.x, v.y, v.z);
    }
    if (i < passos) {
      const k = i * 4;
      for (let j = 0; j < 4; j++) {
        const n = (j + 1) % 4;
        idx.push(k + j, k + n, k + 4 + j, k + n, k + 4 + n, k + 4 + j);
      }
    }
  }
  const f = passos * 4;
  idx.push(0, 2, 1, 0, 3, 2, f, f + 1, f + 2, f, f + 2, f + 3);
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.Float32BufferAttribute(verts, 3));
  geo.setIndex(idx);
  const plana = geo.toNonIndexed(); // cantos vivos, como acetato cortado
  plana.computeVertexNormals();
  return plana;
}

/** Retalho que acompanha uma superfície z = f(x, y): bolso, estampa. */
export function retalho(
  largura: (v: number) => number, y0: number, y1: number,
  superficie: (x: number, y: number) => number, relevo: number,
) {
  const n = 48;
  const geo = new THREE.PlaneGeometry(1, 1, n, n);
  const pos = geo.attributes.position;
  for (let i = 0; i < pos.count; i++) {
    const u = pos.getX(i) * 2;
    const v = pos.getY(i) + 0.5;
    const x = (u * largura(v)) / 2;
    const y = y0 + (y1 - y0) * v;
    const borda = (1 - Math.abs(u) ** 8) * (1 - Math.abs(v * 2 - 1) ** 8);
    pos.setXYZ(i, x, y, superficie(x, y) + relevo * Math.sqrt(borda) - (relevo > 1 ? 0.4 : -0.35));
  }
  geo.computeVertexNormals();
  return geo;
}

/** Contorno de lente: topo reto, laterais que afinam para baixo, cantos arredondados. */
export function contornoLente<T extends THREE.Path>(
  alvo: T, larguraTopo: number, larguraBase: number, topo: number, base: number, raio: number,
): T {
  const a = larguraTopo / 2, b = larguraBase / 2;
  const cantos: [number, number][] = [[-a, topo], [a, topo], [b, base], [-b, base]];
  const raios = [raio * 0.75, raio * 0.75, raio * 1.35, raio * 1.35];
  cantos.forEach((c, i) => {
    const ant = cantos[(i + 3) % 4], prox = cantos[(i + 1) % 4];
    const rumo = (d: [number, number]) => {
      const dx = d[0] - c[0], dy = d[1] - c[1], l = Math.hypot(dx, dy);
      return [c[0] + (dx / l) * raios[i], c[1] + (dy / l) * raios[i]] as const;
    };
    const p = rumo(ant), q = rumo(prox);
    if (i === 0) alvo.moveTo(...p); else alvo.lineTo(...p);
    alvo.quadraticCurveTo(c[0], c[1], q[0], q[1]);
  });
  alvo.closePath();
  return alvo;
}

/** Bico: elipsoide que afina para a frente. */
export function bico(l: number, a: number, c: number, curva: number) {
  const geo = new THREE.SphereGeometry(1, 48, 32);
  const pos = geo.attributes.position;
  for (let i = 0; i < pos.count; i++) {
    const z = pos.getZ(i), t = Math.max(0, z), f = 1 - 0.55 * t ** 1.5;
    pos.setXYZ(i, pos.getX(i) * l * f, pos.getY(i) * a * f + curva * t * t, z * c);
  }
  geo.computeVertexNormals();
  return geo;
}

/** Texto em textura transparente. */
export function texturaTexto(texto: string) {
  const c = document.createElement('canvas');
  c.width = 512; c.height = 256;
  const g = c.getContext('2d')!;
  g.font = 'bold 190px Consolas, monospace';
  g.textAlign = 'center'; g.textBaseline = 'middle';
  g.fillStyle = '#fff'; g.strokeStyle = '#fff'; g.lineWidth = 14; g.lineJoin = 'round';
  g.strokeText(texto, 256, 132); g.fillText(texto, 256, 132);
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8;
  return t;
}
