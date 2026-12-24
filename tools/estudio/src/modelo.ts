// Modelo 3D do Pingo. Ele olha para +z; o chão fica em y = 0.
import * as THREE from 'three';
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js';
import {
  type V3, bico, capsula, contornoLente, cupula, esfera, espiral, estrela, fita, mecha, retalho, texturaTexto, torno, toro, tubo, vec,
} from './formas';

const PI = Math.PI;
const PARA_BAIXO = new THREE.Vector3(0, -1, 0);

/** Braço ou perna com duas partes, posicionado pela ponta (cinemática inversa). */
export interface Membro {
  raiz: THREE.Group; meio: THREE.Group; ponta: THREE.Group; a: number; b: number;
}

/** Leva a ponta do membro até `alvo`, dobrando a junta na direção de `dobra`. */
export function alcancar(m: Membro, alvo: V3, dobra: V3, giroPonta?: THREE.Euler) {
  const d = vec(alvo).sub(m.raiz.position);
  const dist = Math.max(d.length(), Math.abs(m.a - m.b) + 0.1);
  const estica = Math.min(1.18, Math.max(1, dist / (m.a + m.b - 0.01)));
  const a = m.a * estica, b = m.b * estica, L = Math.min(dist, a + b - 0.01);
  const dir = d.normalize();
  const cos = THREE.MathUtils.clamp((a * a + L * L - b * b) / (2 * a * L), -1, 1);
  const lado = vec(dobra).addScaledVector(dir, -vec(dobra).dot(dir)).normalize();
  const junta = dir.clone().multiplyScalar(a * cos).addScaledVector(lado, a * Math.sqrt(1 - cos * cos));
  const resto = dir.clone().multiplyScalar(L).sub(junta).normalize();
  const q1 = new THREE.Quaternion().setFromUnitVectors(PARA_BAIXO, junta.clone().normalize());
  const q2 = new THREE.Quaternion().setFromUnitVectors(PARA_BAIXO, resto);
  m.raiz.quaternion.copy(q1);
  m.meio.position.y = -a;
  m.meio.quaternion.copy(q1).invert().multiply(q2);
  m.ponta.position.y = -b;
  if (giroPonta) m.ponta.quaternion.copy(q2).invert().multiply(new THREE.Quaternion().setFromEuler(giroPonta));
  else m.ponta.quaternion.identity();
}

const material = (cor: number, aspereza = 0.6, extra: THREE.MeshPhysicalMaterialParameters = {}) =>
  new THREE.MeshPhysicalMaterial({ color: cor, roughness: aspereza, ...extra });

export function criarPingo() {
  // Três grupos de LED. Cada um vira um canal (R, G, B) da máscara dos sprites,
  // e o app escolhe a cor na hora: o RGB gira sem precisar de mais quadros.
  const leds = [0, 1, 2].map(() => new THREE.MeshStandardMaterial({ color: 0x0a0a10, roughness: 0.35, emissive: 0xffffff }));

  const tecido = { sheen: 0.6, sheenRoughness: 0.5, sheenColor: new THREE.Color(0xb79bff) };
  const pele = material(0x2f3c70, 0.5, { clearcoat: 0.25, clearcoatRoughness: 0.5 });
  const branco = material(0xf7f7ff, 0.65);
  const laranja = material(0xff9a1f, 0.42, { clearcoat: 0.4 });
  const laranjaEscuro = material(0xe57510, 0.5);
  const moletom = material(0x7a35e8, 0.85, tecido);
  const moletomEscuro = material(0x5a1fc0, 0.88, tecido);
  const cordao = material(0xefeaff, 0.7);
  const cabelo = material(0x12131f, 0.42, { clearcoat: 0.3, clearcoatRoughness: 0.4 });
  const pupila = material(0x0b0b14, 0.12, { clearcoat: 1 });
  const brilho = new THREE.MeshBasicMaterial({ color: 0xffffff });
  const armacao = material(0x060608, 0.16, { clearcoat: 1, clearcoatRoughness: 0.08 });
  const lente = new THREE.MeshPhysicalMaterial({ color: 0xcfe4ff, roughness: 0.05, transparent: true, opacity: 0.1, depthWrite: false });
  const plastico = material(0x23273a, 0.3, { clearcoat: 0.6 });
  const espuma = material(0x14161f, 0.95);
  const metal = material(0xb4bbd6, 0.28, { metalness: 0.85 });
  const mochilaMat = material(0x2a3050, 0.7);
  const mochilaEscura = material(0x1a1e34, 0.75);
  const tenis = material(0x1f7df0, 0.5, { clearcoat: 0.3 });
  const tenisEscuro = material(0x145ab8, 0.6);
  const sola = material(0xffffff, 0.55);

  function por(pai: THREE.Object3D, geo: THREE.BufferGeometry, mat: THREE.Material, pos: V3 = [0, 0, 0], esc: V3 = [1, 1, 1], rot?: V3) {
    const m = new THREE.Mesh(geo, mat);
    m.position.set(...pos); m.scale.set(...esc);
    if (rot) m.rotation.set(...rot);
    m.castShadow = m.receiveShadow = true;
    pai.add(m);
    return m;
  }
  function grupo(pai: THREE.Object3D, ...pos: V3) {
    const g = new THREE.Group(); g.position.set(...pos); pai.add(g); return g;
  }

  const giro = new THREE.Group();   // direção para onde ele olha
  const raiz = grupo(giro, 0, 0, 0); // pulos e balanços
  const corpo = grupo(raiz, 0, 0, 0);

  // ---------- tronco ----------
  por(corpo, esfera, pele, [0, 58, 0], [34, 40, 31]);
  por(corpo, esfera, branco, [0, 52, 5], [27, 33, 27]);

  const perfil: [number, number][] = [[31, 33], [35.5, 36], [38, 44], [38.8, 55], [37.6, 66], [34, 76], [28, 84], [22, 88]];
  const curvaPerfil = new THREE.SplineCurve(perfil.map(p => new THREE.Vector2(...p))).getPoints(200);
  const ACHATA = 0.93;
  /** z da frente do moletom em (x, y). */
  const frente = (x: number, y: number) => {
    const i = THREE.MathUtils.clamp(curvaPerfil.findIndex(p => p.y > y), 1, curvaPerfil.length - 1);
    const a = curvaPerfil[i - 1], b = curvaPerfil[i];
    const r = THREE.MathUtils.lerp(a.x, b.x, THREE.MathUtils.clamp((y - a.y) / (b.y - a.y), 0, 1));
    return ACHATA * Math.sqrt(Math.max(0, r * r - x * x));
  };
  por(corpo, torno(perfil), Object.assign(moletom, { side: THREE.DoubleSide }), [0, 0, 0], [1, 1, ACHATA]);
  por(corpo, toro(32.6, 3.6), moletomEscuro, [0, 35, 0], [1, ACHATA, 1.25], [PI / 2, 0, 0]);
  // gola e capuz caído nas costas
  por(corpo, toro(24.5, 6), moletomEscuro, [0, 84, 0], [1, 0.98, 1], [PI / 2 + 0.1, 0, 0]);
  por(corpo, esfera, moletomEscuro, [0, 79, -25], [22, 15, 12], [0.35, 0, 0]);
  por(corpo, esfera, moletom, [0, 84, -24], [16, 9, 9], [0.35, 0, 0]);
  // bolso canguru e estampa
  por(corpo, retalho(v => 44 - 14 * v, 39, 54, frente, 2.4), moletomEscuro);
  const estampa = por(corpo, retalho(() => 31, 57, 72.5, frente, 0.3),
    new THREE.MeshStandardMaterial({ map: texturaTexto('</>'), transparent: true, roughness: 0.7, emissive: 0xffffff, emissiveMap: texturaTexto('</>'), emissiveIntensity: 0.35 }));
  estampa.castShadow = false;
  // cordões
  for (const k of [-1, 1]) {
    const pts: V3[] = [[k * 10, 84], [k * 13, 77], [k * 17.5, 69], [k * 18.5, 61]].map(([x, y]) => [x, y, frente(x, y) + 1.6]);
    pts[0][2] = 24; // nasce por dentro da gola
    por(corpo, tubo(pts, 1.25), cordao);
    por(corpo, capsula(2, 3), leds[1], [k * 18.5, 58.5, frente(18.5, 58.5) + 1.8]);
  }

  // ---------- mochila ----------
  const mochila = grupo(corpo, 0, 58, -39);
  por(mochila, new RoundedBoxGeometry(46, 44, 20, 8, 8), mochilaMat);
  por(mochila, new RoundedBoxGeometry(34, 18, 8, 6, 4), mochilaEscura, [0, -9, -10]);
  por(mochila, new RoundedBoxGeometry(26, 2.4, 2, 3, 1), leds[1], [0, -4, -14]);
  por(mochila, toro(6, 1.6, PI), mochilaEscura, [0, 21, 0]);
  for (const k of [-1, 1]) {
    por(mochila, new RoundedBoxGeometry(1.6, 26, 3, 3, 0.8), leds[2], [k * 23, 0, -2]);
    const alca: V3[] = [[k * 17, 78, -30], [k * 23, 84, -12], [k * 24, 81, 8], [k * 26, 72, frente(26, 72) + 1],
      [k * 30, 60, frente(30, 60) + 1], [k * 36, 49, 13], [k * 38, 44, -6], [k * 24, 42, -32]];
    por(corpo, tubo(alca, 2.9), mochilaEscura);
  }
  // rabo
  por(corpo, esfera, pele, [0, 24, -30], [9, 5, 13], [0.45, 0, 0]);

  // ---------- cabeça ----------
  const cabeca = grupo(corpo, 0, 111, 0);
  const cranio = new THREE.SphereGeometry(1, 512, 384);
  {
    // máscara branca e bochechas pintadas na própria superfície
    const pos = cranio.attributes.position;
    const cores = new Float32Array(pos.count * 3);
    const cPele = pele.color, cBranco = new THREE.Color(0xfbfaff), cRosa = new THREE.Color(0xff9dbb), c = new THREE.Color();
    const elipse = (x: number, y: number, cx: number, cy: number, rx: number, ry: number) =>
      Math.hypot((x - cx) / rx, (y - cy) / ry);
    for (let i = 0; i < pos.count; i++) {
      const x = pos.getX(i) * 33, y = pos.getY(i) * 29.5, z = pos.getZ(i);
      const ax = Math.abs(x);
      const m = z < 0 ? 9 : Math.min(elipse(ax, y, 12.5, 2, 15, 17), elipse(ax, y, 0, -12, 24, 14.5));
      c.copy(cBranco).lerp(cPele, THREE.MathUtils.smoothstep(m, 0.97, 1.03));
      if (z > 0) c.lerp(cRosa, 0.75 * (1 - THREE.MathUtils.smoothstep(elipse(ax, y, 20.5, -10, 6, 4), 0.35, 1)));
      c.toArray(cores, i * 3);
    }
    cranio.setAttribute('color', new THREE.BufferAttribute(cores, 3));
  }
  const rosto = material(0xffffff, 0.52, { vertexColors: true, clearcoat: 0.2, clearcoatRoughness: 0.5 });
  por(cabeca, cranio, rosto, [0, 0, 0], [33, 29.5, 30]);

  // olhos
  const olhos = [-1, 1].map(k => {
    const olho = grupo(cabeca, k * 12.8, 2.5, 26.2);
    olho.rotation.y = k * 0.3;
    const aberto = grupo(olho, 0, 0, 0);
    por(aberto, esfera, pupila, [0, 0, 0], [5.6, 7.4, 3]);
    const luz1 = por(aberto, esfera, brilho, [1.9, 2.9, 2.5], [2, 2.2, 0.9]);
    const luz2 = por(aberto, esfera, brilho, [-1.8, -2.8, 2.6], [1, 1.1, 0.6]);
    luz1.castShadow = luz2.castShadow = false;
    const feliz = por(olho, toro(5, 1.35, PI), pupila, [0, -2, 1.6]);
    const tonto = por(olho, espiral(7, 2.1, 1.15), pupila, [0, 0, 2]);
    tonto.castShadow = false;
    // olho espremido de dor: "> <"
    const dor = por(olho, tubo([[k * 4.6, 4.4, 1.4], [k * -3.6, 0, 2.6], [k * 4.6, -4.4, 1.4]], 1.4), pupila);
    dor.castShadow = false;
    return { olho, aberto, feliz, tonto, dor };
  });
  const sobrancelhas = [-1, 1].map(k => {
    const s = grupo(cabeca, k * 13.5, 16.5, 27);
    por(s, capsula(1.75, 8), cabelo, [0, 0, 0], [1, 1, 0.8], [0, 0, PI / 2]);
    return s;
  });

  // óculos retangulares de acetato preto: topo grosso, base fina, hastes largas
  const oculos = grupo(cabeca, 0, 2.5, 30.5);
  {
    const forma = contornoLente(new THREE.Shape(), 27.5, 24.5, 10.6, -9.8, 4.6);
    forma.holes.push(contornoLente(new THREE.Path(), 23.6, 21.6, 7.3, -8.2, 3.6));
    const aro = new THREE.ExtrudeGeometry(forma, { depth: 2, bevelEnabled: true, bevelSize: 0.45, bevelThickness: 0.45, bevelSegments: 3, curveSegments: 16 });
    const vidro = new THREE.ShapeGeometry(contornoLente(new THREE.Shape(), 24, 22, 7.5, -8.4, 3.6), 16);
    for (const k of [-1, 1]) {
      const lado = grupo(oculos, k * 15.2, 0, 0);
      lado.rotation.y = k * 0.17;
      lado.position.z = -1.2;
      por(lado, aro, armacao);
      const v = por(lado, vidro, lente, [0, 0, 1]); v.castShadow = false;
      // dobradiça no canto superior externo
      por(lado, new RoundedBoxGeometry(4.5, 5, 5, 4, 1), armacao, [k * 14, 7.4, -0.6]);
      // haste: larga na frente, afinando até a orelha
      por(oculos, fita([[k * 29.4, 7.4, -4.5], [k * 33.2, 7.2, -14], [k * 34.6, 6.4, -24], [k * 34.2, 4, -34], [k * 31, -3, -42]],
        t => 5 - 2 * t, 2), armacao);
      por(oculos, esfera, metal, [k * 3.4, -4.6, -1], [0.9, 1.7, 0.9]);
    }
    por(oculos, new RoundedBoxGeometry(6.4, 4, 2.9, 4, 1), armacao, [0, 5.2, 0.6]);
  }

  // bico, boca e cavanhaque
  por(cabeca, bico(8.6, 4.4, 12.5, -1.6), laranja, [0, -8.2, 27.5]);
  const mandibula = grupo(cabeca, 0, -10.5, 26);
  por(mandibula, bico(6.6, 2.7, 10, -0.6), laranjaEscuro, [0, -1, 1]);
  const barba: [V3[], number][] = [
    [[[0, -16.5, 25], [0, -20.5, 27.5], [0.4, -26.5, 28]], 3.8],
    [[[-3.8, -16.6, 24.6], [-3.8, -20, 26.4], [-1.8, -24.4, 27.2]], 3],
    [[[3.8, -16.6, 24.6], [3.8, -20, 26.4], [2.2, -24.2, 27.2]], 3],
  ];
  barba.forEach(([p, r]) => por(cabeca, mecha(p, r), cabelo));

  // topete: mechas penteadas para cima e para o lado
  const topete = grupo(cabeca, 0, 21, 8);
  const mechas: [V3[], number][] = [
    [[[-13, -1, 9], [-15, 6, 13], [-9, 13, 14], [0, 15, 12]], 6],
    [[[-7, 1, 11], [-8, 11, 16], [0, 19, 16], [10, 20, 12]], 7],
    [[[1, 2, 11], [1, 13, 15], [9, 21, 14], [20, 20, 9]], 7],
    [[[8, 2, 9], [10, 11, 12], [17, 17, 10], [26, 14, 5]], 6],
    [[[13, 0, 6], [18, 6, 8], [23, 9, 6], [28, 6, 2]], 4.6],
    [[[-9, 3, 2], [-9, 12, 5], [-2, 18, 6], [8, 20, 4]], 7],
    [[[3, 4, 2], [5, 13, 4], [12, 18, 4], [21, 16, 1]], 7],
  ];
  mechas.forEach(([p, r]) => por(topete, mecha(p, r), cabelo));

  // ---------- headset ----------
  const arco = (r: number, a0: number, a1: number, z: number): V3[] =>
    Array.from({ length: 13 }, (_, i) => { const a = a0 + ((a1 - a0) * i) / 12; return [Math.cos(a) * r, Math.sin(a) * r, z]; });
  const Z = -4;
  por(cabeca, tubo(arco(37, 0.1, PI - 0.1, Z), 3.4), plastico);
  por(cabeca, tubo(arco(33.8, PI * 0.28, PI * 0.72, Z), 3), espuma);
  por(cabeca, tubo(arco(39.9, 0.42, PI - 0.42, Z), 1.35), leds[1]);
  const concha = torno([[0.01, -5], [9, -5], [13, -3.4], [14.2, 0], [13.2, 3.6], [10, 5.4], [0.01, 5.8]]);
  for (const k of [-1, 1]) {
    const c = grupo(cabeca, k * 37.5, 0, Z);
    c.rotation.z = -k * PI / 2; // y local aponta para fora
    por(c, toro(9, 4.4), espuma, [0, -4.6, 0], [1, 1, 1], [PI / 2, 0, 0]);
    por(c, concha, plastico);
    por(c, toro(10.2, 1.5), leds[0], [0, 5.2, 0], [1, 1, 1], [PI / 2, 0, 0]);
    por(c, new THREE.CylinderGeometry(7.4, 7.8, 1.2, 48), metal, [0, 5.8, 0]);
    por(c, esfera, leds[2], [0, 6.2, 0], [3.6, 1.2, 3.6]);
  }
  por(cabeca, tubo([[-39, -6, 0], [-37, -15, 14], [-29, -19.5, 25], [-20.5, -18.5, 31]], 1.35), metal);
  por(cabeca, capsula(3.1, 3.2), espuma, [-17.6, -18, 32.6], [0.92, 0.92, 0.92], [0, 0.45, PI / 2]);
  por(cabeca, toro(3.1, 0.8), leds[0], [-21, -18.4, 30.8], [0.92, 0.92, 0.92], [0, PI / 2 - 0.45, 0]);

  // ---------- braços ----------
  const bracos: Membro[] = [-1, 1].map(k => {
    const a = 19, b = 21;
    const r = grupo(corpo, k * 31, 73, 3);
    por(r, capsula(8.6, a - 5), moletom, [0, -a / 2, 0]);
    const meio = grupo(r, 0, -a, 0);
    por(meio, capsula(8, b - 13), moletom, [0, -5.5, 0]);
    por(meio, toro(6.6, 2.4), moletomEscuro, [0, -12.5, 0], [1, 1, 1.3], [PI / 2, 0, 0]);
    por(meio, toro(6.4, 1.15), leds[2], [0, -16, 0], [1, 1, 1.3], [PI / 2, 0, 0]);
    const ponta = grupo(meio, 0, -b, 0);
    por(ponta, esfera, pele, [0, -0.5, 0], [5.6, 8.6, 6.6]);
    por(ponta, esfera, pele, [-k * 3.4, 1, 4.4], [2.5, 4.6, 2.7], [-0.5, 0, 0]);
    return { raiz: r, meio, ponta, a, b };
  });

  // ---------- pernas e tênis ----------
  const contornoSola = new THREE.Shape();
  contornoSola.absellipse(0, 0, 10, 15, 0, PI * 2);
  const geoSola = new THREE.ExtrudeGeometry(contornoSola, { depth: 2.6, bevelEnabled: true, bevelSize: 1, bevelThickness: 1, bevelSegments: 4, curveSegments: 48 });
  const pernas: Membro[] = [-1, 1].map(k => {
    const a = 12, b = 12;
    const r = grupo(raiz, k * 14, 30, 0);
    por(r, capsula(5.4, a - 3), laranja, [0, -a / 2, 0]);
    const meio = grupo(r, 0, -a, 0);
    por(meio, capsula(5, b - 3), laranja, [0, -b / 2, 0]);
    const pe = grupo(meio, 0, -b, 0); // tornozelo, 10 acima do chão
    por(pe, geoSola, sola, [0, -9, 4.5], [1, 1, 1], [-PI / 2, 0, 0]);
    por(pe, cupula, tenis, [0, -6, 3.6], [9.6, 9.6, 13.4]);
    por(pe, cupula, sola, [0, -6, 12.4], [8, 5.2, 6.8]);
    por(pe, toro(6, 2.3), tenisEscuro, [0, 1.6, -1.5], [1, 1.1, 1], [PI / 2 - 0.12, 0, 0]);
    por(pe, esfera, tenisEscuro, [0, 2.2, 5], [4.4, 3.4, 5], [0.6, 0, 0]);
    [0, 1, 2].forEach(i => por(pe, capsula(0.95, 7), cordao, [0, 3.7 - i * 1.15, 6.4 + i * 2.9], [1, 1, 1], [0, 0, PI / 2]));
    por(pe, esfera, leds[0], [k * 9.3, -3.6, 1.5], [1.6, 1.8, 7], [0.18, 0, 0]);
    return { raiz: r, meio, ponta: pe, a, b };
  });

  // ---------- acessórios de cena ----------
  const notebook = grupo(raiz, 0, 20, 48);
  por(notebook, new RoundedBoxGeometry(46, 3, 28, 4, 1.2), metal);
  por(notebook, new RoundedBoxGeometry(40, 0.8, 15, 2, 0.3), plastico, [0, 1.5, -4]);
  const tampa = grupo(notebook, 0, 1, 13.5);
  tampa.rotation.x = 0.32;
  por(tampa, new RoundedBoxGeometry(46, 30, 2, 4, 0.9), metal, [0, 15, 0]);
  const visor = new THREE.MeshBasicMaterial({ color: 0x9fd8ff });
  por(tampa, new RoundedBoxGeometry(42, 26, 0.6, 2, 0.2), visor, [0, 15, -1.1]);
  por(tampa, esfera, leds[1], [0, 15, 1], [4.6, 4.6, 0.7]);
  const teclas = Array.from({ length: 12 }, (_, i) =>
    por(notebook, new RoundedBoxGeometry(4.6, 1.2, 4.4, 2, 0.4), leds[i % 3], [-14.5 + (i % 6) * 5.8, 2.2, -7 + Math.floor(i / 6) * 5.6]));
  const luzTela = new THREE.PointLight(0x8fd0ff, 0, 90, 1.2);
  luzTela.position.set(0, 18, 6);
  notebook.add(luzTela);

  const alerta = grupo(giro, 60, 156, 0);
  por(alerta, new THREE.CylinderGeometry(4.6, 2.8, 18, 32), laranja, [0, 7, 0]);
  por(alerta, esfera, laranja, [0, 16, 0], [4.6, 3, 4.6]);
  por(alerta, esfera, laranja, [0, -8.5, 0], [3.9, 3.9, 3.9]);

  const coresConfete = [0xff4d6d, 0xffc53d, 0x3ee67a, 0x35c8ff, 0xb07cff].map(c => material(c, 0.5, { side: THREE.DoubleSide }));
  const confete = Array.from({ length: 26 }, (_, i) =>
    por(giro, new THREE.BoxGeometry(4.6, 6.6, 0.8), coresConfete[i % 5]));

  // passarinhos e estrelas que giram em volta da cabeça depois de um tombo; olham para +z
  const amarelo = material(0xffcf33, 0.55, { clearcoat: 0.2 });
  const amareloEscuro = material(0xf2a413, 0.6);
  const passaros = [0, 1, 2].map(() => {
    const g = grupo(giro, 0, 0, 0);
    por(g, esfera, amarelo, [0, 0, 0], [6.2, 5.8, 7.6]);
    por(g, esfera, amarelo, [0, 5.4, 5], [4.9, 4.7, 4.9]);
    por(g, bico(2.2, 1.5, 4.6, -0.4), laranja, [0, 4.8, 9]);
    por(g, esfera, amareloEscuro, [0, 1.4, -8.4], [2.6, 1.1, 4.4], [0.5, 0, 0]);
    for (const k of [-1, 1]) {
      por(g, esfera, pupila, [k * 3.1, 6.6, 8.3], [1.15, 1.4, 0.9]);
      por(g, mecha([[0, 9, 4], [k * 0.6, 12, 3.4], [k * 1.8, 13.4, 1.6]], 1.1), amareloEscuro);
    }
    const asas = [-1, 1].map(k => {
      const asa = grupo(g, k * 4.6, 2, 0);
      por(asa, esfera, amareloEscuro, [k * 4.6, 0, -1], [5.4, 1.2, 3.8]);
      return asa;
    });
    return { g, asas };
  });
  const estrelas = [0, 1, 2].map(() => por(giro, estrela(6, 2.8, 1.8), material(0xffd84a, 0.35, { emissive: 0xff9d00, emissiveIntensity: 0.35 })));
  const po = material(0xe9e6f7, 0.95);
  // cada nuvenzinha são três bolas coladas
  const poeira = Array.from({ length: 8 }, () => {
    const g = grupo(giro, 0, 0, 0);
    por(g, esfera, po, [0, 0.15, 0]);
    por(g, esfera, po, [0.95, -0.2, 0.2], [0.7, 0.65, 0.7]);
    por(g, esfera, po, [-0.9, -0.25, 0.1], [0.62, 0.58, 0.62]);
    g.children.forEach(o => { o.castShadow = o.receiveShadow = false; });
    return g;
  });

  return {
    giro, raiz, corpo, cabeca, topete, olhos, sobrancelhas, mandibula, bracos, pernas,
    notebook, teclas, luzTela, alerta, confete, passaros, estrelas, poeira, leds, lente,
    moletom, moletomEscuro, rosto, tampa, visor, // os modos trocam a cor e devolvem
  };
}

export type Pingo = ReturnType<typeof criarPingo>;
