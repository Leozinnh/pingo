// Gestos soltos: os que ele faz do nada, passeando ou programando. Todos começam e terminam em
// pé, na pose neutra, e as peças (guitarra, pizza, foguete...) aparecem e somem dentro deles.
import * as THREE from 'three';
import { type Animacao, LADOS, aplicar, espremidos, felizes, neutra, onda, piscar, suave } from './animacoes';
import { type V3, bico, capsula, esfera, estrela, mecha, torno, toro, tubo } from './formas';
import type { Pingo } from './modelo';
import { caixa, estouro, grupo, mat, misturar, nuvem, por, trecho } from './modos';

const PI = Math.PI, DUAS = PI * 2;
const { lerp, smoothstep, clamp } = THREE.MathUtils;
const TORNOZELO = 10;
const SOLTAS: [V3, V3] = [[-46, 42, 7], [46, 42, 7]];

/** Fatia de pizza com a ponta para cima; `mordida` é quanto da ponta já foi. */
function fatia(mordida: number, borda: number) {
  const largura = (y: number) => (1 - y / 38) * 15 - borda;
  const f = new THREE.Shape();
  const topo = 38 - mordida - borda * 1.6;
  f.moveTo(-largura(0), 0); f.lineTo(largura(0), 0); f.lineTo(largura(topo), topo);
  if (mordida) f.quadraticCurveTo(0, topo - 9, -largura(topo), topo);
  f.closePath();
  return f;
}

function criarGestos(p: Pingo) {
  const brilho = { clearcoat: 0.7, clearcoatRoughness: 0.2 };
  const preto = mat(0x14161f, 0.35, brilho);
  const branco = mat(0xffffff, 0.4, brilho);
  const vermelho = mat(0xf0283c, 0.32, brilho);
  const amarelo = mat(0xffc92e, 0.4, brilho);
  const aco = mat(0xc3c9e0, 0.28, { metalness: 0.8 });
  const cinza = mat(0x3a4058, 0.45, brilho);
  const roxo = mat(0x8a45ff, 0.3, brilho);
  const vapor = mat(0xf1f1fa, 0.95);
  const madeira = mat(0xd49a5e, 0.6);
  const luz = (cor: number) => new THREE.MeshBasicMaterial({ color: cor });
  const semSombra = <T extends THREE.Object3D>(o: T) => {
    o.traverse(x => { x.castShadow = x.receiveShadow = false; });
    return o;
  };

  const nuvens = Array.from({ length: 14 }, () => {
    const g = grupo(p.giro);
    por(g, esfera, vapor);
    por(g, esfera, vapor, [0.8, -0.3, 0.2], [0.68, 0.62, 0.68]);
    por(g, esfera, vapor, [-0.8, -0.2, 0.1], [0.62, 0.6, 0.62]);
    return semSombra(g);
  });
  // notas musicais, de duas cores
  const notas = Array.from({ length: 5 }, (_, i) => {
    const g = grupo(p.giro), cor = mat([0x8a45ff, 0x19b8ff, 0xff4f9a][i % 3], 0.35, brilho);
    por(g, esfera, cor, [0, 0, 0], [5, 3.8, 3], [0, 0, 0.35]);
    por(g, capsula(1.1, 15), cor, [4, 8.6, 0]);
    if (i % 2) por(g, mecha([[4, 16, 0], [8, 13.5, 0], [10, 8, 0]], 1.8), cor);
    else {
      por(g, esfera, cor, [14, 2, 0], [5, 3.8, 3], [0, 0, 0.35]);
      por(g, capsula(1.1, 15), cor, [18, 10.6, 0]);
      por(g, caixa(16, 3.8, 2.6, 1), cor, [11, 18, 0], [1, 1, 1], [0, 0, 0.14]);
    }
    return semSombra(g);
  });

  // ---------- lupa e besouro ----------
  const lupa = grupo(p.corpo);
  por(lupa, toro(13, 2), aco);
  por(lupa, new THREE.CylinderGeometry(12.4, 12.4, 0.8, 48), mat(0xbfe6ff, 0.05, { transparent: true, opacity: 0.28, clearcoat: 1, depthWrite: false }),
    [0, 0, 0], [1, 1, 1], [PI / 2, 0, 0]).castShadow = false;
  por(lupa, capsula(2.8, 15), madeira, [6.6, -22.5, 0], [1, 1, 1], [0, 0, 0.28]);
  const besouro = grupo(p.giro);
  const verde = mat(0x35b34a, 0.25, { clearcoat: 1 });
  por(besouro, esfera, verde, [0, 6, 0], [11, 7.6, 8.4]);
  por(besouro, caixa(17, 0.8, 0.9, 0.3), preto, [-1, 13.1, 1.4], [1, 1, 1], [0, 0, 0]);
  por(besouro, esfera, preto, [10.4, 6, 0], [4.8, 4.6, 5]);
  for (const k of LADOS) {
    por(besouro, esfera, branco, [12.6, 8, k * 2.8 + 1], [2.2, 2.6, 2]);
    por(besouro, esfera, preto, [14.2, 8.2, k * 2.8 + 1.5], [1, 1.3, 1]);
    por(besouro, tubo([[11, 9, k * 2], [14, 14, k * 3], [18, 15.4, k * 4]], 0.7), preto);
  }
  const patas = Array.from({ length: 6 }, (_, i) => {
    const g = grupo(besouro, -5 + (i % 3) * 5.6, 4, i < 3 ? 6 : -6);
    por(g, tubo([[0, 0, 0], [0, 0, i < 3 ? 4 : -4], [1, -4, i < 3 ? 6 : -6]], 0.9), preto);
    return g;
  });

  // ---------- botão de publicar e foguete ----------
  const pedestal = grupo(p.giro, -68, 0, 12);
  por(pedestal, caixa(30, 6, 28, 2), cinza, [0, 3, 0]);
  por(pedestal, caixa(20, 32, 18, 2), cinza, [0, 20, 0]);
  por(pedestal, caixa(30, 8, 28, 2), amarelo, [0, 38, 0]);
  [-10, 0, 10].forEach(x => por(pedestal, caixa(4, 8.4, 28.6, 0.3), preto, [x, 38, 0]));
  por(pedestal, new THREE.CylinderGeometry(11, 12, 3, 48), aco, [0, 43.4, 0]);
  const botao = por(pedestal, torno([[0.01, 0], [9.4, 0], [9.6, 4], [8, 7.4], [4.6, 9], [0.01, 9.4]]), vermelho, [0, 44, 0]);

  const foguete = grupo(p.giro);
  por(foguete, torno([[0.01, 8], [7, 8], [11, 18], [12.4, 32], [11, 46], [7, 57], [0.01, 57]]), branco);
  por(foguete, torno([[7.2, 56], [4.4, 63], [1.6, 68.6], [0.01, 70]]), vermelho);
  por(foguete, toro(5, 1.5), aco, [0, 38, 11.6]);
  por(foguete, esfera, mat(0x35c8ff, 0.1, { clearcoat: 1 }), [0, 38, 11.2], [4.8, 4.8, 1.8]);
  por(foguete, toro(12, 1.5), roxo, [0, 24, 0], [1, 1, 1], [PI / 2, 0, 0]);
  por(foguete, new THREE.CylinderGeometry(6, 7.4, 5, 32), cinza, [0, 6, 0]);
  for (const k of LADOS) por(foguete, mecha([[k * 9, 22, 0], [k * 17, 14, 0], [k * 18, 2, 0]], 5), vermelho);
  por(foguete, mecha([[0, 21, 9], [0, 14, 16], [0, 3, 17]], 4), vermelho);
  const chama = (pai: THREE.Object3D, tamanho: number) => {
    const g = grupo(pai);
    const forma = torno([[0.01, 0], [5, 2], [7, 8], [5.4, 16], [2, 25], [0.01, 30]]);
    por(g, forma, luz(0xff5a1f), [0, 0, 0], [tamanho, tamanho, tamanho]);
    por(g, forma, luz(0xffa62b), [0, 0, 2.4 * tamanho], [tamanho * 0.74, tamanho * 0.76, tamanho * 0.8]);
    por(g, forma, luz(0xffee7a), [0, 0, 5 * tamanho], [tamanho * 0.44, tamanho * 0.5, tamanho * 0.5]);
    return semSombra(g);
  };
  const jato = chama(foguete, 1); jato.position.y = 5; jato.rotation.z = PI;

  // ---------- incêndio ----------
  const mesa = grupo(p.giro, 78, 0, 6);
  por(mesa, caixa(46, 4, 32, 1.6), madeira, [0, 34, 0]);
  for (const k of LADOS) for (const z of LADOS) por(mesa, capsula(2, 26), mat(0xa66f3b, 0.65), [k * 18, 15.5, z * 11]);
  const casco = mat(0xb4bbd6, 0.3, { metalness: 0.7 }), visor = mat(0x7fc8ff, 0.4, { emissive: 0x3a8fd8, emissiveIntensity: 0.6 });
  por(mesa, caixa(34, 2.6, 20, 1), casco, [0, 37.4, 2]);
  const tampa = grupo(mesa, 0, 38.4, -7); tampa.rotation.x = -0.24;
  por(tampa, caixa(34, 24, 2, 0.9), casco, [0, 12, 0]);
  por(tampa, caixa(30, 20, 0.6, 0.2), visor, [0, 12, 1.1]);
  const fogo = [[-9, 0, 1.05], [8, 3, 1.2], [0, 8, 1.55]].map(([x, z, t]) => {
    const g = grupo(mesa, x, 37, z);
    return Object.assign(g, { chama: chama(g, t) });
  });
  const extintor = grupo(p.corpo);
  por(extintor, torno([[0.01, -16], [8, -16], [9, -14], [9, 8], [7, 13], [3, 15.6], [0.01, 16]]), vermelho);
  por(extintor, caixa(9.4, 9, 0.8, 0.3), branco, [0, -2, 8.8]);
  por(extintor, new THREE.CylinderGeometry(2.6, 2.6, 6, 24), preto, [0, 18, 0]);
  por(extintor, caixa(13, 2.6, 4, 1), preto, [3, 21.6, 0], [1, 1, 1], [0, 0, 0.15]);
  por(extintor, tubo([[2, 18, 2], [12, 18, 4], [15, 8, 5], [21, 6, 5]], 1.7), preto);
  por(extintor, new THREE.CylinderGeometry(2, 4.4, 10, 24), preto, [25, 6, 5], [1, 1, 1], [0, 0, PI / 2]);

  // ---------- pizza ----------
  const pizza = grupo(p.corpo);
  const extrudar = (f: THREE.Shape, depth: number) =>
    new THREE.ExtrudeGeometry(f, { depth, bevelEnabled: true, bevelSize: 0.7, bevelThickness: 0.7, bevelSegments: 3, curveSegments: 16 });
  const massa = mat(0xe3a857, 0.75), queijo = mat(0xffcf4a, 0.35, brilho), calabresa = mat(0xc8322b, 0.45, brilho), azeitona = mat(0x2c3a1c, 0.4);
  const fatias = [0, 11, 21].map(m => {
    const g = grupo(pizza);
    por(g, extrudar(fatia(m, 0), 2), massa, [0, 0, -2]);
    por(g, extrudar(fatia(m, 1.6), 1), queijo, [0, 1, 0.6]);
    ([[-5, 8, 3.8], [5.4, 11, 3.4], [-0.6, 20, 3.4]] as V3[]).filter(c => c[1] < 34 - m - 5).forEach(([x, y, r]) =>
      por(g, new THREE.CylinderGeometry(r, r, 1.2, 32), calabresa, [x, y, 2.6], [1, 1, 1], [PI / 2, 0, 0]));
    if (m < 20) por(g, toro(1.5, 0.8), azeitona, [2.4, 4.4, 2.8]);
    return g;
  });
  por(pizza, capsula(3.6, 27), massa, [0, -1, -0.4], [1, 1, 1], [0, 0, PI / 2]);

  // ---------- celular ----------
  const celular = grupo(p.corpo);
  por(celular, caixa(17, 31, 2.6, 2.2), roxo);
  por(celular, caixa(15, 28.6, 0.4, 0.2), luz(0x9fe4ff), [0, 0, -1.4]).castShadow = false;
  por(celular, caixa(7, 10, 1.4, 2), preto, [-3.6, 8.6, 1.6]);
  for (const y of [11, 6.4]) por(celular, new THREE.CylinderGeometry(1.8, 1.8, 0.8, 24), aco, [-3.6, y, 2.5], [1, 1, 1], [PI / 2, 0, 0]);
  const clarao = grupo(p.corpo);
  por(clarao, estrela(26, 5, 1), luz(0xffffff));
  por(clarao, estrela(18, 5, 1), luz(0xfff3b0), [0, 0, 1.4], [1, 1, 1], [0, 0, PI / 5]);
  semSombra(clarao);

  // ---------- guitarra ----------
  const guitarra = grupo(p.corpo);
  {
    const f = new THREE.Shape();
    f.moveTo(18, 6);
    f.bezierCurveTo(27, 13, 24, 20, 12, 15); f.bezierCurveTo(2, 11, -4, 16, -13, 15);
    f.bezierCurveTo(-27, 13, -27, -13, -13, -15); f.bezierCurveTo(-4, -16, 2, -10, 11, -15);
    f.bezierCurveTo(24, -21, 27, -13, 18, -6); f.closePath();
    const madre = mat(0xff2f6d, 0.22, { clearcoat: 1 });
    por(guitarra, new THREE.ExtrudeGeometry(f, { depth: 4, bevelEnabled: true, bevelSize: 1.2, bevelThickness: 1.2, bevelSegments: 4, curveSegments: 20 }), madre, [0, 0, -2]);
    por(guitarra, caixa(20, 13, 0.8, 0.3), branco, [-2, -2, 3.6]);
    for (const x of [-8, 2]) por(guitarra, caixa(3.6, 11, 1.4, 0.6), preto, [x, 0, 4.4]);
    por(guitarra, caixa(2.2, 12, 2, 0.6), aco, [-14, 0, 4]);
    por(guitarra, caixa(48, 5, 2.6, 0.9), madeira, [36, 0, 2.6]);
    for (let i = 0; i < 6; i++) por(guitarra, caixa(0.7, 5.2, 0.5, 0.2), aco, [20 + i * 6.6, 0, 4]);
    por(guitarra, caixa(14, 9, 2.6, 1.6), madre, [66, 1, 2.2], [1, 1, 1], [0, 0, 0.12]);
    for (let i = 0; i < 3; i++) por(guitarra, esfera, aco, [62 + i * 4, 7.4, 2.4], [1.5, 1.7, 1.5]);
    for (const y of [-1.5, 0, 1.5]) por(guitarra, new THREE.CylinderGeometry(0.28, 0.28, 74, 8), aco, [23, y, 5], [1, 1, 1], [0, 0, PI / 2]);
  }

  // ---------- peixes, chiclete ----------
  const peixes = [0x19b8ff, 0xff7a2b, 0x35d07a].map(cor => {
    const g = grupo(p.giro), m = mat(cor, 0.3, brilho);
    por(g, esfera, m, [0, 0, 0], [11, 6.4, 4.4]);
    por(g, esfera, branco, [1.6, -2.4, 0], [8, 4, 4]);
    for (const k of LADOS) por(g, mecha([[-9, 0, 0], [-14, k * 4, 0], [-18, k * 7.4, 0]], 3), m);
    por(g, mecha([[2, 5, 0], [-2, 9, 0], [-7, 9.6, 0]], 2.4), m);
    por(g, bico(1.8, 1.4, 2.4, 0), vermelho, [10, -0.6, 0], [1, 1, 1], [0, PI / 2, 0]);
    por(g, esfera, branco, [6, 1.8, 3.4], [2.3, 2.5, 1.4]);
    por(g, esfera, preto, [6.5, 1.8, 4.6], [1.2, 1.5, 0.7]);
    return g;
  });
  const rosa = mat(0xff7fc0, 0.12, { clearcoat: 1, transparent: true, opacity: 0.88 });
  const chiclete = por(p.cabeca, esfera, rosa); chiclete.castShadow = false;
  const lustro = por(p.cabeca, esfera, luz(0xffffff)); lustro.castShadow = false;
  const meleca = grupo(p.cabeca, 0, -8, 35);
  const grudento = mat(0xff7fc0, 0.3, { clearcoat: 1 });
  Array.from({ length: 9 }, (_, i) => {
    const a = (i / 9) * DUAS, r = 13 + (i % 3) * 3.4;
    por(meleca, mecha([[0, 0, 4], [Math.cos(a) * r * 0.6, Math.sin(a) * r * 0.55, 3], [Math.cos(a) * r, Math.sin(a) * r * 0.8, -3 - (i % 3)]], 5), grudento);
  });
  por(meleca, esfera, grudento, [0, 0, 5], [12, 9, 6]);

  // ---------- bolhas de sabão ----------
  const potinho = grupo(p.corpo);
  const plastico = mat(0xff4f9a, 0.28, { clearcoat: 1, side: THREE.DoubleSide });
  por(potinho, torno([[0.01, -11], [8.6, -11], [9.6, -9.4], [9.6, 6], [8.4, 8.4], [8.4, 11], [7.2, 11], [7.2, 4], [0.01, 4]]), plastico);
  por(potinho, toro(8.4, 1.3), amarelo, [0, 10.4, 0], [1, 1, 1], [PI / 2, 0, 0]);
  por(potinho, new THREE.CylinderGeometry(9.8, 9.8, 6, 48), mat(0x35d6ff, 0.3, brilho), [0, -2, 0]);
  const sabao = mat(0xd8f6ff, 0.12, { clearcoat: 1 });
  por(potinho, new THREE.CylinderGeometry(7.4, 7.4, 1, 40), sabao, [0, 7, 0]);
  const espuma = [[-3.4, 9.6, 2, 3], [2.6, 9.8, 3.2, 2.6], [0.4, 10.2, -2.6, 3.2], [4.6, 9.4, -1.6, 2]].map(([x, y, z, r]) =>
    por(potinho, esfera, sabao, [x, y, z], [r, r, r]));
  // o centro da varinha é o da argola; o cabo desce até a asa
  const varinha = grupo(p.corpo);
  por(varinha, toro(8, 1.5), amarelo);
  por(varinha, capsula(1.5, 19), amarelo, [0, -19, 0]);
  por(varinha, esfera, amarelo, [0, -9.4, 0], [2.4, 2.4, 2.4]);
  const pelicula = por(varinha, new THREE.CylinderGeometry(7.2, 7.2, 0.5, 40),
    mat(0xaee9ff, 0.05, { transparent: true, opacity: 0.42, clearcoat: 1, depthWrite: false }), [0, 0, 0], [1, 1, 1], [PI / 2, 0, 0]);
  semSombra(pelicula);
  // a bolha que cresce na argola, sempre de frente para a câmera; daí em diante quem a move é o app
  const bolha = grupo(p.giro);
  const claro = (cor: number, opacity: number) => new THREE.MeshBasicMaterial({ color: cor, transparent: true, opacity, depthWrite: false });
  por(bolha, esfera, claro(0xbfe6ff, 0.2), [0, 0, 0], [0.98, 0.98, 0.98]);
  por(bolha, toro(0.93, 0.05), claro(0x5b86cf, 0.55));
  ([[0xff78c8, -0.2], [0x6eebff, 1.6], [0xffe178, 3], [0x968cff, 4.4]] as const).forEach(([cor, de]) =>
    por(bolha, toro(0.86, 0.09, 1.3), claro(cor, 0.85), [0, 0, 0.1], [1, 1, 1], [0, 0, de]));
  por(bolha, esfera, claro(0xffffff, 0.95), [-0.36, 0.44, 0.3], [0.24, 0.14, 0.1], [0, 0, 0.5]);
  semSombra(bolha);
  const bochechas = LADOS.map(k => {
    const b = grupo(p.cabeca, k * 18, -11, 17);
    por(b, esfera, mat(0xffdbe6, 0.5, { clearcoat: 0.3 }));
    return semSombra(b);
  });

  // ---------- bola de praia ----------
  const bolaDePraia = grupo(p.corpo);
  const gomos = [0xf04a50, 0xfafafc, 0xffc438, 0xfafafc, 0x3492f0, 0xfafafc];
  gomos.forEach((cor, i) => por(bolaDePraia, new THREE.SphereGeometry(1, 24, 48, (i * PI) / 3, PI / 3), mat(cor, 0.35, brilho)));
  por(bolaDePraia, esfera, branco, [0, 0.93, 0], [0.16, 0.09, 0.16]);

  // ---------- aviãozinho de papel ----------
  const aviaozinho = grupo(p.corpo);
  const folhaDePapel = (pontos: number[], cor: number) => {
    const geo = new THREE.BufferGeometry();
    geo.setAttribute('position', new THREE.Float32BufferAttribute(pontos, 3));
    geo.computeVertexNormals();
    por(aviaozinho, geo, mat(cor, 0.8, { side: THREE.DoubleSide }));
  };
  // a ponta é +y, e as asas abrem para os lados
  for (const k of LADOS) {
    folhaDePapel([0, 22, 0, k * 14, -17, 3, 0, -13, 0], 0xfafcff);
    folhaDePapel([0, 22, 0, k * 2, -13, 0, 0, -15, -9], 0xa9c3ea);
  }

  // ---------- vara de pescar ----------
  // a origem é o cabo, onde ele segura; a vara sobe em gomos, que entortam com o peso
  const vara = grupo(p.corpo);
  por(vara, capsula(3, 22), madeira, [0, -4, 0]);
  por(vara, toro(3, 1), vermelho, [0, 9, 0], [1, 1, 1], [PI / 2, 0, 0]);
  const gomosDaVara: THREE.Group[] = [];
  for (let i = 0; i < 7; i++) {
    const g = grupo(gomosDaVara[i - 1] ?? vara, 0, i ? 16 : 8, 0), r = 2.3 - i * 0.24;
    por(g, new THREE.CylinderGeometry(r - 0.2, r, 16.4, 16), i % 2 ? amarelo : mat(0xff7a2b, 0.35, brilho), [0, 8.2, 0]);
    gomosDaVara.push(g);
  }
  const pontaDaVara = por(gomosDaVara[6], toro(2, 0.7), aco, [0, 17.4, 0]);
  const molinete = grupo(vara, 0, 3, 5);
  por(molinete, new THREE.CylinderGeometry(6, 6, 6, 32), aco, [0, 0, 2], [1, 1, 1], [0, 0, PI / 2]);
  const manivela = grupo(molinete, 6, 0, 2);
  por(manivela, capsula(1.1, 9), preto, [0, 4, 0]);
  por(manivela, esfera, vermelho, [2.4, 9, 0], [2.6, 2.6, 2.6]);

  // ---------- prancha ----------
  const prancha = grupo(p.giro);
  por(prancha, esfera, mat(0x19b8ff, 0.2, { clearcoat: 1 }), [0, 0, 0], [68, 4, 21]);
  por(prancha, esfera, amarelo, [0, 0.5, 0], [66, 4, 9]);
  por(prancha, esfera, vermelho, [0, 0.9, 0], [64, 4, 3]);

  /** Não tem forma: só marca onde o pé acerta. */
  const acerto = grupo(p.giro, 4, 15, 62);

  const pecas = [vara, prancha, potinho, varinha, bolha, ...bochechas, bolaDePraia, aviaozinho, acerto, ...nuvens, ...notas, lupa, besouro, pedestal, foguete, mesa, extintor, pizza, celular, clarao, guitarra, ...peixes, chiclete, lustro, meleca];
  return {
    nuvens, notas, lupa, besouro, patas, pedestal, botao, foguete, jato, mesa, casco, visor, fogo, extintor, pizza, fatias,
    celular, clarao, guitarra, peixes, chiclete, lustro, meleca, pecas,
    potinho, espuma, varinha, pelicula, bolha, bochechas, bolaDePraia, aviaozinho,
    vara, gomosDaVara, pontaDaVara, manivela, prancha, acerto,
  };
}

const prontos = new WeakMap<Pingo, ReturnType<typeof criarGestos>>();
function gestos(p: Pingo) {
  let g = prontos.get(p);
  if (!g) prontos.set(p, g = criarGestos(p));
  return g;
}

/** Guarda as peças dos gestos. Chamado por `neutra`. */
export function esconderGestos(p: Pingo) {
  gestos(p).pecas.forEach(o => { o.visible = false; });
}

/** Mostra a peça neste tamanho, ou a esconde se for quase nada. */
function mostrar(o: THREE.Object3D, tamanho: number, onde?: V3) {
  o.visible = tamanho > 0.02;
  o.scale.setScalar(Math.max(0.01, tamanho));
  if (onde) o.position.set(...onde);
}

/** Aparece como mola e some encolhendo. */
const surge = (u: number, de: number, ate: number) => estouro((u - de) / 0.1) * (1 - smoothstep(u, ate - 0.06, ate));

/** Notas que sobem dos lados dele. */
function tocar(g: ReturnType<typeof gestos>, u: number, forca: number, voltas: number) {
  g.notas.forEach((o, i) => {
    const t = (u * voltas + i / g.notas.length) % 1, k = LADOS[i % 2];
    mostrar(o, Math.min(1, Math.sin(t * PI) * 1.8) * forca * 0.95, [k * (62 + (i % 3) * 7 + t * 10) - 6, 88 + t * 78, 14]);
    o.rotation.z = onda(t, 1.5, i * 0.2) * 0.25;
  });
}

function sobrancelhas(p: Pingo, sobe: number, raiva = 0) {
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + sobe; s.rotation.z = LADOS[i] * (-0.1 + raiva); });
}

function dormindo(p: Pingo) {
  p.olhos.forEach(o => { o.aberto.visible = false; o.feliz.visible = true; o.feliz.rotation.z = PI; o.feliz.position.y = 1; });
}

/** Oi! Acena com a asa bem alta e um pulinho. */
function acenar(p: Pingo, u: number) {
  const pose = neutra(p);
  const k = trecho(u, 0, 1, 0.16), pulo = Math.abs(onda(u, 2)) * trecho(u, 0.2, 0.75, 0.1);
  p.raiz.position.y = pulo * 7;
  p.corpo.rotation.z = -0.07 * k;
  p.cabeca.rotation.set(-0.03 * k, 0, 0.13 * k + onda(u, 3) * 0.03 * k);
  pose.maos[1] = misturar(SOLTAS[1], [58 + onda(u, 5) * 11, 108 - Math.abs(onda(u, 5)) * 3, 12], k);
  pose.maos[0] = misturar(SOLTAS[0], [-44, 50, 16], k);
  LADOS.forEach((l, i) => { pose.pes[i][1] += pulo * 1.5; pose.giroPes[i] = [pulo * 0.4, l * 0.14, 0]; });
  p.mandibula.rotation.x = k * (0.45 + onda(u, 6) * 0.14);
  sobrancelhas(p, 2.2 * k);
  if (k > 0.5) felizes(p);
  aplicar(p, pose);
}

/** Boceja e se estica todo, para um lado e para o outro. */
function espreguicar(p: Pingo, u: number) {
  const pose = neutra(p);
  const k = trecho(u, 0.06, 0.9, 0.2), lado = trecho(u, 0.3, 0.56, 0.1) - trecho(u, 0.54, 0.8, 0.1);
  const treme = onda(u, 30) * 0.5 * trecho(u, 0.36, 0.78, 0.1);
  p.corpo.scale.set(1 - k * 0.03, 1 + k * 0.06, 1 - k * 0.03);
  p.corpo.rotation.set(-0.08 * k, 0, -0.17 * lado);
  p.cabeca.rotation.set(-0.26 * k, 0, -0.12 * lado);
  p.topete.scale.y = 1 + k * 0.12;
  LADOS.forEach((l, i) => {
    pose.maos[i] = misturar(SOLTAS[i], [l * (48 + treme), 114 + treme, -4], k);
    pose.pes[i] = [l * (14 + k * 2), TORNOZELO + k * 4, 0];
    pose.giroPes[i] = [k * 0.42, l * 0.14, 0];
  });
  p.raiz.position.y = k * 3;
  p.mandibula.rotation.x = 0.95 * trecho(u, 0.1, 0.66, 0.16);
  sobrancelhas(p, 2.6 * k, -0.12 * k);
  if (k > 0.3) dormindo(p); else piscar(p, u, u < 0.5 ? 0.11 : 0.93, 0.05);
  aplicar(p, pose);
}

/** Dança de um lado para o outro, no ritmo do fone. */
function dancar(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const k = trecho(u, 0, 1, 0.08), b = onda(u, 3) * k, quique = Math.abs(onda(u, 3, 0.25)) * k;
  p.raiz.position.set(b * 9, 0, 0);
  p.corpo.position.y = -quique * 5;
  p.corpo.rotation.set(0.04 * k, onda(u, 1.5) * 0.3 * k, b * -0.13);
  p.cabeca.rotation.set(0.05 * k + quique * 0.12, 0, b * 0.2);
  p.topete.rotation.z = b * 0.12;
  LADOS.forEach((l, i) => {
    const alto = clamp(l * b * 1.6, -1, 1) * 0.5 + 0.5;
    pose.maos[i] = misturar(SOLTAS[i], misturar([l * 40, 58, 28], [l * 54, 110, 12], alto), k);
    pose.pes[i] = [l * 15 - b * 9 + Math.max(0, l * b) * l * 4, TORNOZELO + Math.max(0, -l * b) * 9, 0];
    pose.giroPes[i] = [Math.max(0, -l * b) * 0.5, l * 0.14, 0];
  });
  p.mandibula.rotation.x = k * (0.3 + quique * 0.2);
  sobrancelhas(p, 1.8 * k);
  if (k > 0.5) felizes(p);
  tocar(g, u, k, 2);
  aplicar(p, pose);
}

/** Três peixes no ar. Eles não reclamam. */
function malabarismo(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const k = trecho(u, 0, 1, 0.09);
  const VOLTAS = 3; // cada peixe vai e volta este tanto
  const altura: [number, number] = [0, 0];
  g.peixes.forEach((o, i) => {
    const f = (u * VOLTAS + i / 3) % 1, meia = f * 2 % 1, l = f < 0.5 ? -1 : 1;
    const NA_MAO = 0.26, t = clamp((meia - NA_MAO) / (1 - NA_MAO), 0, 1), segura = clamp(meia / NA_MAO, 0, 1);
    const x = meia < NA_MAO ? l * lerp(40, 28, suave(segura)) : l * lerp(28, -40, t);
    const y = meia < NA_MAO ? 74 - Math.sin(segura * PI) * 9 : 74 + 4 * 112 * t * (1 - t);
    if (meia < NA_MAO) altura[l < 0 ? 0 : 1] = -Math.sin(segura * PI) * 9;
    mostrar(o, k * 0.98, [x, lerp(60, y, k), 46]);
    o.rotation.set(0, 0, -l * t * DUAS);
  });
  LADOS.forEach((l, i) => { pose.maos[i] = misturar(SOLTAS[i], [l * 36, 66 + altura[i], 36], k); });
  const olha = onda(u, VOLTAS * 3 / 2) * k;
  p.cabeca.rotation.set(-0.16 * k, olha * 0.1, olha * 0.05);
  p.olhos.forEach(o => { o.aberto.position.set(olha * 1.1, 1.6 * k, 0); o.aberto.scale.setScalar(1 + 0.12 * k); });
  p.corpo.position.y = -Math.abs(onda(u, VOLTAS * 1.5)) * 2 * k;
  p.corpo.rotation.z = olha * 0.03;
  p.mandibula.rotation.x = 0.22 * k;
  sobrancelhas(p, 2 * k);
  aplicar(p, pose);
}

/** Faz pose, bate duas fotos e ri do resultado. */
function selfie(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const tem = surge(u, 0.02, 0.98), k = trecho(u, 0.04, 0.96, 0.12);
  const segunda = smoothstep(u, 0.42, 0.5), ri = smoothstep(u, 0.68, 0.76) * (1 - smoothstep(u, 0.88, 0.98));
  const mira: V3 = misturar([60, 98, 26], [40, 82, 38], ri);
  pose.maos[1] = misturar(SOLTAS[1], [mira[0], mira[1] - 6, mira[2] - 4], k);
  mostrar(g.celular, tem * 0.95, misturar([48, 46, 12], mira, k));
  g.celular.rotation.set(0.1 * k, lerp(0.55, -0.3, ri), -0.12);
  // vitória na primeira, asa na cintura na segunda
  pose.maos[0] = misturar(SOLTAS[0], misturar(misturar([-52, 102, 20], [-36, 52, 16], segunda), [-12, 90, 42], ri), k);
  p.corpo.rotation.set(0, 0.12 * k * (1 - ri), lerp(-0.08, 0.09, segunda) * k * (1 - ri));
  p.cabeca.rotation.set(0.12 * ri + Math.abs(onda(u, 10)) * 0.06 * ri, 0.32 * k, lerp(0.2, -0.16, segunda) * k * (1 - ri));
  p.mandibula.rotation.x = 0.35 * k + ri * onda(u, 11) * 0.2;
  sobrancelhas(p, 2.2 * k);
  if (segunda < 0.5 && k > 0.5) { p.olhos[0].aberto.visible = false; p.olhos[0].feliz.visible = true; } // piscadinha
  if (ri > 0.4 || (segunda > 0.5 && k > 0.5)) felizes(p);
  const estala = (c: number) => Math.max(0, 1 - Math.abs(u - c) / 0.035);
  mostrar(g.clarao, (estala(0.34) + estala(0.6)) * 1.1, [mira[0] - 3, mira[1] + 9, mira[2] + 7]);
  g.clarao.rotation.z = u * 5;
  aplicar(p, pose);
}

/** Solo de guitarra, com a cabeça indo junto. */
function guitarra(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const tem = surge(u, 0.01, 0.99), k = trecho(u, 0.02, 0.98, 0.1);
  const batida = onda(u, 6), final = trecho(u, 0.74, 0.95, 0.06);
  mostrar(g.guitarra, tem * 0.9, [-6, 55, 42]);
  g.guitarra.rotation.set(-0.12, -0.12, 0.42 + final * 0.22);
  pose.maos[0] = misturar(SOLTAS[0], misturar([-14, 58 + onda(u, 12) * 7, 48], [-54, 112, 10], final), k);
  pose.maos[1] = misturar(SOLTAS[1], [38 + onda(u, 4) * 6, 77 + onda(u, 4) * 3 + final * 6, 38], k);
  p.corpo.rotation.set(lerp(0.06, -0.14, final) * k, 0, onda(u, 3) * 0.05 * k);
  p.corpo.position.y = -Math.abs(batida) * 2.4 * k;
  p.cabeca.rotation.set((0.14 + batida * 0.17) * k * (1 - final) - 0.2 * final, 0.12 * k, -0.06 * k);
  p.topete.rotation.x = -batida * 0.22 * k * (1 - final);
  p.topete.scale.y = 1 + Math.abs(batida) * 0.12 * k;
  LADOS.forEach((l, i) => { pose.pes[i][0] = l * (14 + 5 * k); });
  pose.pes[1][1] += Math.max(0, batida) * 4 * k; pose.giroPes[1][0] = -Math.max(0, batida) * 0.3 * k;
  p.mandibula.rotation.x = k * (0.25 + final * 0.55);
  if (final > 0.4) felizes(p); else if (k > 0.6) espremidos(p);
  sobrancelhas(p, 1.4 * k, 0.24 * k * (1 - final));
  tocar(g, u, k, 2);
  aplicar(p, pose);
}

/** Aah... aaah... ATCHIM! */
function espirro(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const puxa = clamp(trecho(u, 0.08, 0.24, 0.06) * 0.55 + smoothstep(u, 0.26, 0.44), 0, 1) * (1 - smoothstep(u, 0.47, 0.5));
  const solta = smoothstep(u, 0.47, 0.51) * (1 - smoothstep(u, 0.6, 0.76)), limpa = trecho(u, 0.72, 0.96, 0.08);
  p.corpo.rotation.x = -0.12 * puxa + 0.3 * solta;
  p.corpo.position.y = -6 * solta;
  p.cabeca.rotation.set(-0.38 * puxa + 0.32 * solta, 0, limpa * 0.1);
  p.raiz.position.set(0, solta * 3, solta * -7);
  p.topete.rotation.x = 0.5 * solta; p.topete.scale.y = 1 + puxa * 0.2 + solta * 0.3;
  p.mandibula.rotation.x = 0.75 * puxa + 0.6 * solta;
  LADOS.forEach((l, i) => {
    pose.maos[i] = misturar(misturar(SOLTAS[i], [l * 34, 74, 28], puxa), [l * 52, 66, -20], solta);
  });
  pose.maos[1] = misturar(pose.maos[1], [6 + onda(u, 14) * 4, 97, 44], limpa);
  sobrancelhas(p, 3 * puxa - 2 * solta, -0.25 * puxa + 0.35 * solta);
  if (solta > 0.15) espremidos(p); else if (puxa > 0.45) dormindo(p); else piscar(p, u, 0.68, 0.04);
  g.nuvens.forEach((o, i) => {
    const t = (u - 0.48 - (i % 4) * 0.012) / (0.24 + (i % 3) * 0.05), a = (i / 14 - 0.5) * 2.2;
    nuvem(o, t, [0, 86, 50], [Math.sin(a) * 74, 78 - Math.cos(a * 1.4) * 24 + (i % 3) * 12, 74], 10 + (i % 3) * 3);
  });
  aplicar(p, pose);
}

/** Masca, sopra uma bola enorme e leva um susto quando ela estoura. */
function chiclete(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const masca = trecho(u, 0.02, 0.26, 0.05), sopra = smoothstep(u, 0.26, 0.64), POP = 0.67;
  const cresce = u < POP ? sopra : 0, susto = trecho(u, POP - 0.01, 0.84, 0.03), limpa = trecho(u, 0.82, 0.97, 0.05);
  p.mandibula.rotation.x = masca * (0.2 + onda(u, 18) * 0.17) + cresce * 0.12 + susto * 0.5;
  p.cabeca.rotation.set(-0.1 * cresce, 0, masca * onda(u, 9) * 0.04 + limpa * onda(u, 16) * 0.08);
  p.corpo.scale.set(1 - cresce * 0.03, 1 + cresce * 0.02, 1 - cresce * 0.03);
  const r = 2 + cresce * 24 + onda(u, 14) * 0.5 * cresce;
  mostrar(g.chiclete, cresce > 0.01 ? r : 0, [0, -10, 36 + r * 0.92]);
  mostrar(g.lustro, cresce > 0.1 ? r * 0.17 : 0, [-r * 0.36, -10 + r * 0.42, 36 + r * 1.72]);
  mostrar(g.meleca, susto > 0.02 || limpa > 0.02 ? 1.08 * (1 - smoothstep(u, 0.84, 0.95)) : 0);
  p.olhos.forEach((o, i) => {
    // os dois olham para a bola
    o.aberto.position.set(-LADOS[i] * 1.8 * cresce, -1.2 * cresce, 0);
    o.aberto.scale.setScalar(1 + cresce * 0.16 + susto * 0.42);
  });
  sobrancelhas(p, 1.6 * cresce + 3.6 * susto, -0.15 * susto);
  LADOS.forEach((l, i) => {
    pose.maos[i] = misturar(misturar(SOLTAS[i], [l * 40, 52, 20], cresce), [l * 56, 92, 16], susto);
    pose.maos[i] = misturar(pose.maos[i], [l * (13 + onda(u, 16) * 4), 96, 42], limpa);
  });
  p.raiz.position.y = trecho(u, POP, 0.78, 0.04) * 9;
  p.topete.scale.y = 1 + susto * 0.35;
  g.nuvens.forEach((o, i) => {
    const a = (i / 14) * DUAS;
    nuvem(o, (u - POP) / 0.13, [0, 101, 60], [Math.cos(a) * 58, 101 + Math.sin(a) * 50, 56], 7);
  });
  aplicar(p, pose);
}

/** Põe a argola aqui, com o cabo apontado para a asa, virada para `frente`. */
function segurar(o: THREE.Object3D, argola: V3, asa: V3, frente: V3) {
  const y = new THREE.Vector3(...argola).sub(new THREE.Vector3(...asa)).normalize();
  const z = new THREE.Vector3(...frente).addScaledVector(y, -new THREE.Vector3(...frente).dot(y)).normalize();
  o.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(y.clone().cross(z), y, z));
}

const QUADROS_BOLHAS = 60;
/** Os quadros em que uma bolha se solta da argola. No seguinte ela já é do app. */
const SOPROS = [25, 29, 33, 37, 41, 45];

/** Molha a argola, enche as bochechas e sopra seis bolhas. Repete sem emenda. */
function bolhas(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const molha = trecho(u, 0, 0.24, 0.1), leva = trecho(u, 0.2, 0.89, 0.12);
  const puxa = trecho(u, 0.25, 0.44, 0.09), sopra = trecho(u, 0.37, 0.82, 0.06), curte = trecho(u, 0.8, 1, 0.08);
  const chacoalha = onda(u, 14) * trecho(u, 0.08, 0.18, 0.03);
  const cheia = smoothstep(u, 0.25, 0.37) * (1 - smoothstep(u, 0.5, 0.8) * 0.75) * (1 - smoothstep(u, 0.78, 0.84));

  p.corpo.rotation.x = -0.09 * puxa + 0.13 * sopra + 0.05 * molha;
  p.corpo.scale.set(1 + puxa * 0.025, 1 + puxa * 0.02 - sopra * 0.015, 1 + puxa * 0.025);
  p.cabeca.rotation.set(0.2 * molha - 0.1 * puxa + 0.02 * sopra - 0.15 * curte, 0.22 * molha, 0.05 * molha - 0.07 * curte);
  p.mandibula.rotation.x = 0.5 * puxa * (1 - sopra) + 0.14 * sopra + 0.5 * curte;
  p.topete.rotation.x = -0.1 * puxa + 0.1 * sopra;
  p.raiz.position.y = Math.max(0, Math.sin(((u - 0.84) / 0.12) * PI)) * (u > 0.84 && u < 0.96 ? 5 : 0);

  const balanca = onda(u, 1);
  const pote: V3 = misturar(misturar([-26, 56 + balanca, 40], [-19, 60, 45], molha), [-32, 54, 34], leva);
  mostrar(g.potinho, 1, pote);
  g.potinho.rotation.set(0.12, 0, 0.1 - 0.08 * molha);
  g.espuma.forEach((o, i) => { o.scale.setScalar((2 + (i % 3) * 0.6) * (1 + onda(u, 3, i * 0.3) * 0.12)); });
  pose.maos[0] = [pote[0] - 3, pote[1] - 15, pote[2] + 1]; // o potinho vai em cima da asa

  // três paradas da argola: no alto, dentro do potinho e na frente do bico
  const alto: V3 = [47, 91 + balanca, 32], noPote: V3 = [pote[0] + 1, pote[1] + 9 + chacoalha * 2.2, pote[2] + 1], noBico: V3 = [0, 103, 59];
  const argola = misturar(misturar(alto, noPote, molha), noBico, leva);
  const asa = misturar(misturar([45, 65 + balanca, 27], [pote[0] + 20, pote[1] + 28 + chacoalha * 2.2, pote[2] - 3], molha), [23, 83, 52], leva);
  mostrar(g.varinha, 1, argola);
  segurar(g.varinha, argola, asa, [0, 0, 1]);
  pose.maos[1] = asa;
  const molhada = u > 0.14 && u < SOPROS[5] / QUADROS_BOLHAS + 0.005;
  g.pelicula.visible = molhada;

  g.bochechas.forEach(b => mostrar(b, cheia * (12.5 + onda(u, 20) * 0.3 * sopra)));
  // a bolha nasce na película, estica para a frente e se solta
  const passo = SOPROS[1] - SOPROS[0], q = u * QUADROS_BOLHAS;
  const vez = SOPROS.find(s => q <= s + 0.01 && q > s - passo);
  const cresce = vez === undefined ? 0 : (q - vez + passo) / passo;
  const r = 2.5 + 7.5 * suave(cresce);
  p.corpo.updateWorldMatrix(true, false);
  const onde = p.giro.worldToLocal(p.corpo.localToWorld(new THREE.Vector3(argola[0], argola[1], argola[2] + r * 0.95 * cresce)));
  mostrar(g.bolha, cresce > 0 ? r : 0, [onde.x, onde.y, onde.z]);
  g.bolha.rotation.y = -p.giro.rotation.y;

  p.olhos.forEach((o, i) => {
    const vesgo = Math.max(puxa, sopra);
    o.aberto.position.set(-LADOS[i] * 1.5 * vesgo - 1.2 * molha, -1.5 * molha - 0.9 * vesgo + 1.8 * curte, 0);
    o.aberto.scale.setScalar(1 + 0.12 * sopra + 0.14 * curte);
  });
  sobrancelhas(p, 2.4 * puxa + 0.6 * sopra + 2.8 * curte, 0.1 * sopra);
  if (curte > 0.75) felizes(p); else piscar(p, u, 0.235, 0.03);
  LADOS.forEach((l, i) => {
    pose.pes[i][1] += p.raiz.position.y * 0.3; pose.giroPes[i] = [p.raiz.position.y * 0.05, l * 0.14, 0];
  });
  aplicar(p, pose);
}

const QUADROS_ARREMESSO = 44, SAI_A_BOLA = 25, SAI_O_AVIAO = 27;

/** Pega impulso e joga a bola de praia para o alto com as duas asas. */
function bola(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p), sai = SAI_A_BOLA / (QUADROS_ARREMESSO - 1);
  const segura = trecho(u, 0, 0.8, 0.1), agacha = trecho(u, 0.2, 0.52, 0.16), joga = smoothstep(u, sai - 0.14, sai);
  const festeja = smoothstep(u, sai, sai + 0.05) * (1 - smoothstep(u, 0.84, 1)), k = Math.max(segura * (1 - joga), 0);
  const y = lerp(62, 50, agacha) + joga * 104, z = lerp(54, 40, joga), r = 27;
  mostrar(g.bolaDePraia, u <= sai + 0.001 ? estouro(u / 0.14) * r : 0, [0, y, z]);
  g.bolaDePraia.rotation.set(0.5 - joga * 1.6, 0.5, 0.25);
  LADOS.forEach((l, i) => {
    const naBola: V3 = [l * 27, y - 7, z - 4], alto: V3 = [l * (46 + onda(u, 5) * 5 * festeja), 116, 16];
    pose.maos[i] = misturar(misturar(SOLTAS[i], naBola, Math.max(k, joga * (1 - festeja))), alto, festeja);
    pose.pes[i][1] += joga * (1 - smoothstep(u, sai, sai + 0.14)) * 8;
    pose.giroPes[i] = [joga * (1 - smoothstep(u, sai, sai + 0.14)) * 0.5, l * 0.14, 0];
  });
  p.raiz.position.y = trecho(u, sai - 0.08, sai + 0.16, 0.08) * 11;
  p.corpo.position.y = -7 * agacha;
  p.corpo.rotation.x = 0.12 * agacha - 0.1 * festeja;
  p.corpo.scale.set(1 + agacha * 0.03, 1 - agacha * 0.04, 1 + agacha * 0.03);
  p.cabeca.rotation.x = -0.08 * agacha - 0.24 * festeja;
  p.topete.scale.y = 1 + joga * 0.2 * (1 - smoothstep(u, 0.7, 0.9));
  p.mandibula.rotation.x = 0.2 * segura + 0.55 * festeja;
  p.olhos.forEach(o => { o.aberto.position.set(0, (segura - 0.4) * agacha * -1 + 1.9 * Math.max(joga, festeja) * (1 - smoothstep(u, 0.84, 1)), 0); o.aberto.scale.setScalar(1 + 0.15 * Math.max(segura, festeja)); });
  sobrancelhas(p, 2.6 * festeja - 1.2 * agacha, 0.28 * agacha * (1 - joga));
  if (u > 0.74 && u < 0.93) felizes(p);
  aplicar(p, pose);
}

/** Dá uma baforada na ponta, mira e lança o aviãozinho de papel. */
function aviaozinho(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p), sai = SAI_O_AVIAO / (QUADROS_ARREMESSO - 1);
  const k = trecho(u, 0, 1, 0.1), bafo = trecho(u, 0.06, 0.3, 0.08), puxa = trecho(u, 0.28, sai - 0.02, 0.12);
  const lanca = smoothstep(u, sai - 0.11, sai), olha = smoothstep(u, sai, sai + 0.06) * (1 - smoothstep(u, 0.86, 1));
  const segue = smoothstep(u, sai, sai + 0.1);
  // da frente do bico para trás da cabeça, e daí por cima
  const onde = misturar(misturar(misturar([44, 62, 26], [17, 84, 58], bafo), [66, 112, -6], puxa), [26, 142, 40], lanca);
  const asa = misturar(misturar(SOLTAS[1], [onde[0] + 5, onde[1] - 8, onde[2] - 5], k), [-2, 84, 50], segue * (1 - smoothstep(u, 0.8, 1)));
  mostrar(g.aviaozinho, u <= sai + 0.001 ? estouro(u / 0.12) : 0, onde);
  // a ponta: para o bico, para a frente e, no fim, para o alto
  g.aviaozinho.rotation.set(lerp(lerp(0.2, 0.5, puxa), 0.25, lanca), lerp(0, 0.5, puxa * (1 - lanca)), lerp(lerp(0.75, 0.95, puxa), 0.45, lanca));
  pose.maos[1] = u > 0.8 ? misturar(asa, SOLTAS[1], smoothstep(u, 0.84, 1)) : asa;
  pose.maos[0] = misturar(SOLTAS[0], misturar([-40, 60, 26], [-52, 78, 24], puxa), k);
  p.corpo.rotation.set(0.12 * segue * (1 - smoothstep(u, 0.76, 0.95)), (0.34 * puxa * (1 - lanca) - 0.3 * lanca) * k, -0.1 * puxa * (1 - lanca) + 0.1 * lanca * k);
  p.cabeca.rotation.set(0.08 * bafo - 0.2 * Math.max(olha, lanca * k), 0.2 * bafo - 0.3 * puxa * (1 - lanca), 0.08 * olha);
  p.mandibula.rotation.x = 0.7 * trecho(u, 0.12, 0.27, 0.04) + 0.45 * olha;
  p.raiz.position.y = trecho(u, sai - 0.07, sai + 0.15, 0.07) * 7;
  pose.pes[0][2] += 9 * puxa; pose.pes[1][2] -= 7 * puxa; pose.pes[1][1] += 5 * lanca * (1 - smoothstep(u, 0.74, 0.86)); pose.giroPes[1][0] = 0.5 * lanca * (1 - smoothstep(u, 0.74, 0.86));
  p.olhos.forEach(o => { o.aberto.position.set(-1.2 * olha + 0.8 * bafo, 1.8 * olha - 0.6 * bafo, 0); o.aberto.scale.setScalar(1 + 0.16 * olha); });
  if (puxa > 0.6 && lanca < 0.3) p.olhos[1].aberto.scale.y = 0.14; // mira com um olho só
  sobrancelhas(p, 2.4 * olha - 0.8 * puxa, 0.2 * puxa * (1 - lanca));
  if (u > 0.8 && u < 0.94) felizes(p);
  g.nuvens.forEach((o, i) => nuvem(o, i < 3 ? (u - 0.15 - i * 0.03) / 0.13 : 0, [4, 100, 50], [16 + i * 4, 98 + i * 3, 66], 4.5));
  aplicar(p, pose);
}

/** Pizza de madrugada: três mordidas e nenhuma migalha. */
function pizza(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const MORDIDAS = [0.22, 0.47, 0.72];
  const tem = u < 0.75 ? surge(u, 0.01, 2) : 0, k = trecho(u, 0.02, 0.9, 0.1);
  const morde = Math.max(...MORDIDAS.map(m => trecho(u, m - 0.09, m + 0.05, 0.05)));
  const comidas = MORDIDAS.filter(m => u > m).length;
  const mastiga = MORDIDAS.reduce((s, m) => s + trecho(u, m + 0.04, m + 0.18, 0.03), 0);
  const onde = misturar([32, 66, 37], [7, 74 + comidas * 9, 52], morde);
  mostrar(g.pizza, tem, onde);
  g.pizza.rotation.set(-0.35 - morde * 0.5, 0, lerp(-0.1, 0.16, morde));
  g.fatias.forEach((f, i) => { f.visible = i === comidas; });
  pose.maos[1] = misturar(SOLTAS[1], [onde[0] + 8, onde[1] - 4, onde[2] - 6], k * (1 - smoothstep(u, 0.76, 0.88)));
  const barriga = trecho(u, 0.8, 0.98, 0.05);
  pose.maos[0] = misturar(SOLTAS[0], [-16 + onda(u, 8) * 6, 52 + onda(u, 8, 0.25) * 4, 38], barriga);
  p.cabeca.rotation.set(0.1 * morde - 0.05 * mastiga, 0.08 * k, onda(u, 7) * 0.04 * mastiga);
  p.mandibula.rotation.x = 0.7 * trecho(u, 0.13, 0.22, 0.04) + 0.7 * trecho(u, 0.38, 0.47, 0.04) + 0.7 * trecho(u, 0.63, 0.72, 0.04)
    + mastiga * (0.14 + onda(u, 24) * 0.13);
  p.olhos.forEach(o => { o.aberto.scale.setScalar(1 + 0.12 * k); });
  p.corpo.position.y = -Math.abs(onda(u, 12)) * mastiga * 1.2;
  sobrancelhas(p, 1.8 * k);
  if (mastiga > 0.4 || barriga > 0.4) felizes(p);
  aplicar(p, pose);
}

/** Caça o bug com a lupa até dar de cara com ele. */
function lupa(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const tem = surge(u, 0.01, 0.99), procura = trecho(u, 0.06, 0.72, 0.1), achou = trecho(u, 0.7, 0.95, 0.05);
  const anda = smoothstep(u, 0.12, 0.66), x = lerp(-92, 74, anda), anima = onda(u, 24) * (anda > 0 && anda < 1 ? 1 : 0);
  const mira = lerp(-0.6, 0.5, anda) * (procura + achou * 0.8);
  const noOlho: V3 = [15, 110, 47];
  const onde = misturar(misturar([50, 50, 16], noOlho, procura), [54, 100, 22], achou);
  mostrar(g.lupa, tem, onde);
  g.lupa.rotation.set(0.12 * procura, 0.2 * procura, -0.2 * achou);
  pose.maos[1] = misturar(SOLTAS[1], [onde[0] + 9, onde[1] - 27, onde[2] - 5], Math.max(procura, achou));
  pose.maos[0] = misturar(SOLTAS[0], [-36, 46, -8], procura);
  p.corpo.rotation.set(0.17 * procura, mira * 0.35, 0);
  p.cabeca.rotation.set(0.2 * procura + 0.08 * achou, mira, 0);
  p.olhos[1].aberto.scale.setScalar(1 + 0.75 * procura + 0.3 * achou);
  p.olhos[0].aberto.scale.set(1, lerp(1, 0.55, procura) + achou * 0.3, 1);
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + (i ? 3.4 : -1.6) * procura + achou * 3; });
  p.mandibula.rotation.x = 0.55 * achou;
  p.raiz.position.y = trecho(u, 0.7, 0.82, 0.05) * 9;
  // anda na ponta dos pés, espiando
  LADOS.forEach((_, i) => { const s = Math.max(0, onda(u, 4, i * 0.5)) * procura; pose.pes[i][1] += s * 6; pose.giroPes[i][0] = s * 0.3; });
  mostrar(g.besouro, surge(u, 0.06, 0.97), [x, Math.abs(anima) * 1.2 + achou * Math.abs(onda(u, 7)) * 9, 44]);
  g.besouro.rotation.y = -0.25 - achou * 0.9;
  g.patas.forEach((o, i) => { o.rotation.z = anima * (i % 2 ? 0.45 : -0.45); });
  aplicar(p, pose);
}

/** Aperta o botão vermelho e o programa vai ao ar. De verdade. */
function deploy(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const tem = surge(u, 0, 0.98), ergue = trecho(u, 0.1, 0.3, 0.09), bate = trecho(u, 0.29, 0.46, 0.03);
  const treme = trecho(u, 0.36, 0.56, 0.05), sobe = clamp((u - 0.5) / 0.4, 0, 1) ** 1.9, torce = trecho(u, 0.52, 0.96, 0.08);
  mostrar(g.pedestal, tem);
  g.botao.scale.y = 1 - 0.6 * trecho(u, 0.32, 0.46, 0.02);
  pose.maos[0] = misturar(misturar(SOLTAS[0], [-50, 112, 14], ergue), [-60, 58, 16], bate);
  p.corpo.rotation.set(0.05 * bate, 0, -0.06 * ergue + 0.14 * bate - 0.03 * torce);
  p.raiz.position.y = trecho(u, 0.2, 0.33, 0.06) * 8 + Math.abs(onda(u, 8)) * torce * 6;
  const olha = Math.max(treme, torce);
  p.cabeca.rotation.set(0.12 * bate - 0.24 * smoothstep(sobe, 0.05, 0.6) * torce, -0.5 * trecho(u, 0.06, 0.34, 0.08) + 0.45 * olha, 0);
  p.olhos.forEach(o => { o.aberto.scale.setScalar(1 + 0.2 * olha); o.aberto.position.x = olha; });
  p.mandibula.rotation.x = 0.4 * ergue + 0.55 * torce;
  sobrancelhas(p, 2.4 * olha, 0.3 * ergue);
  if (torce > 0.6) felizes(p);
  LADOS.forEach((l, i) => {
    pose.maos[i] = misturar(pose.maos[i], [l * (52 + onda(u, 8) * 3), 104 + onda(u, 8, i * 0.5) * 8, 14], torce);
    pose.pes[i][1] += p.raiz.position.y * 0.15;
  });
  const longe = 1 - sobe * 0.72;
  mostrar(g.foguete, sobe < 1 ? estouro(u / 0.1) * longe * (1 - smoothstep(sobe, 0.88, 1)) : 0, [80 + onda(u, 34) * treme * 1.4 - sobe * 14, sobe * 172, -6]);
  g.foguete.rotation.z = sobe * 0.12;
  g.jato.visible = u > 0.4;
  g.jato.scale.set(1, (0.5 + smoothstep(u, 0.42, 0.56) * 0.6) * (1 + onda(u, 26) * 0.14), 1);
  g.nuvens.forEach((o, i) => {
    const t = (u - 0.4 - (i % 7) * 0.035) / 0.34, l = LADOS[i % 2];
    nuvem(o, t, [80, 6, 0], [80 + l * (14 + (i % 4) * 5), 10 + (i % 3) * 7, 14], 11 + (i % 3) * 2);
  });
  aplicar(p, pose);
}

/** O notebook esquentou um pouco compilando. */
function incendio(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const arde = smoothstep(u, 0.08, 0.24) * (1 - smoothstep(u, 0.48, 0.7)), panico = trecho(u, 0.12, 0.36, 0.06);
  const apaga = trecho(u, 0.34, 0.76, 0.06), alivio = trecho(u, 0.76, 0.97, 0.06), queimou = smoothstep(u, 0.2, 0.62);
  mostrar(g.mesa, surge(u, 0, 0.99));
  g.casco.color.set(0xb4bbd6).lerp(new THREE.Color(0x15151a), queimou);
  g.visor.color.set(0x7fc8ff).lerp(new THREE.Color(0x0c0c10), queimou); g.visor.emissiveIntensity = 0.6 * (1 - queimou);
  g.fogo.forEach((f, i) => {
    f.visible = arde > 0.02;
    f.scale.set(Math.max(0.01, arde * (1 + onda(u, 17, i * 0.3) * 0.1)), Math.max(0.01, arde * (1 + onda(u, 21, i * 0.37) * 0.2)), Math.max(0.01, arde));
    f.rotation.z = onda(u, 13, i * 0.4) * 0.14;
  });
  const corre = onda(u, 11) * panico;
  LADOS.forEach((l, i) => {
    const gira = onda(u, 11, i * 0.5);
    pose.maos[i] = misturar(SOLTAS[i], [l * 55, 100 + gira * 15, 14], panico);
    pose.pes[i][1] += Math.max(0, onda(u, 9, i * 0.5)) * 11 * panico;
  });
  const onde: V3 = [8, 62 + onda(u, 22) * apaga, 44];
  mostrar(g.extintor, trecho(u, 0.33, 0.8, 0.05), onde);
  g.extintor.rotation.set(0, 0, -0.1);
  pose.maos[0] = misturar(pose.maos[0], [-3, 58, 42], apaga);
  pose.maos[1] = misturar(pose.maos[1], [28, 70, 44], apaga);
  pose.maos[1] = misturar(pose.maos[1], [10 + onda(u, 6) * 9, 118, 40], alivio); // enxuga a testa
  p.raiz.position.x = corre * 3 - 5 * apaga;
  p.corpo.rotation.set(0.04 * apaga, 0.3 * apaga, corre * 0.06 - 0.05 * apaga);
  p.cabeca.rotation.set(0.05 * apaga, 0.42 * Math.max(panico, apaga), corre * 0.08);
  p.olhos.forEach(o => { o.aberto.scale.setScalar(1 + 0.42 * panico); o.aberto.position.x = panico; });
  p.mandibula.rotation.x = panico * (0.8 + onda(u, 12) * 0.12) + alivio * 0.25;
  p.topete.scale.y = 1 + panico * 0.4;
  sobrancelhas(p, 3.4 * panico + alivio, -0.24 * panico + 0.42 * apaga);
  if (alivio > 0.5) felizes(p);
  // jato do extintor e, depois, a fumacinha
  const espuma = trecho(u, 0.42, 0.72, 0.03);
  g.nuvens.forEach((o, i) => {
    if (i < 9) {
      const t = (u * 7 + i / 9) % 1;
      nuvem(o, espuma > 0.1 ? t : 0, [36, 68, 48], [80 + (i % 3) * 8 - 8, 46 + (i % 4) * 8, 14], 13 * espuma);
    } else {
      const t = (u * 3 + i / 5) % 1;
      nuvem(o, u > 0.7 && u < 0.95 ? t : 0, [76 + (i % 3) * 5 - 5, 46, 10], [80 + onda(t, 1) * 6, 104, 6], 6);
    }
  });
  aplicar(p, pose);
}

const QUADROS_PESCA = 40;

/**
 * Pega a vara (0 a 6), arma e arremessa (7 a 17), descansa (18 a 21) e puxa a linha (22 a 39).
 * O app escolhe o quadro: a puxada recomeça até o peixe chegar, e a vara é guardada de trás para a frente.
 */
function pesca(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p), q = u * (QUADROS_PESCA - 1);
  const k = smoothstep(q, 0, 5), arma = smoothstep(q, 6, 12) * (1 - smoothstep(q, 13, 15)), lanca = smoothstep(q, 13, 16) * (1 - smoothstep(q, 17, 21));
  const puxa = Math.max(0, q - 21) / 18, c = q >= 21 ? 0.5 - 0.5 * Math.cos(puxa * DUAS) : 0; // o tranco: vai e volta
  const recolhe = q >= 21 ? 1 : 0;
  mostrar(g.vara, estouro(q / 5), misturar([8, 60, 42], [6, 66 + 26 * arma, 46 - 14 * arma + 4 * lanca], k));
  g.vara.rotation.set(0.42 - 1.35 * arma + 0.26 * lanca - 0.42 * c, 0, 0);
  const entorta = -0.55 * smoothstep(q, 11.5, 14) * (1 - smoothstep(q, 15, 17)) + 0.3 * lanca * (1 - smoothstep(q, 17, 19)) + 0.95 * c + 0.12 * recolhe;
  g.gomosDaVara.forEach((o, i) => { o.rotation.x = (entorta * (i + 1)) / 24; });
  g.manivela.rotation.x = puxa * DUAS * 3;
  const cabo = g.vara.position, gira = puxa * DUAS * 3;
  pose.maos[1] = misturar(SOLTAS[1], [cabo.x + 5, cabo.y - 9, cabo.z - 6], k);
  pose.maos[0] = misturar(SOLTAS[0], recolhe ? [cabo.x - 9, cabo.y + 1 + Math.cos(gira) * 5, cabo.z + 1 + Math.sin(gira) * 5] : [cabo.x - 7, cabo.y - 3, cabo.z - 4], k);
  p.corpo.rotation.x = -0.12 * arma + 0.2 * lanca - 0.24 * c;
  p.corpo.position.y = -3 * c;
  p.raiz.position.z = -5 * c;
  p.cabeca.rotation.x = 0.1 * c - 0.06 * lanca;
  p.topete.rotation.x = 0.2 * arma - 0.25 * lanca + 0.12 * c;
  LADOS.forEach((l, i) => {
    // finca os pés, um na frente do outro
    pose.pes[i] = [l * 15, TORNOZELO + (i ? 4 * lanca : 0), (i ? 11 : -9) * k];
    pose.giroPes[i] = [i ? -0.3 * c : 0.2 * lanca, l * 0.14, 0];
    if (i && c) pose.pes[i][1] += 3 * c;
  });
  p.mandibula.rotation.x = 0.5 * lanca + 0.3 * c;
  sobrancelhas(p, 1.6 * lanca - 1.4 * c, 0.42 * Math.max(arma, c));
  p.olhos.forEach(o => { o.aberto.scale.setScalar(1 + 0.12 * Math.max(arma, lanca)); });
  if (c > 0.72) espremidos(p);
  aplicar(p, pose);
}

const QUADROS_CHUTE = 30, ACERTA = 13;

/** Toma distância com a perna, chuta de bico e fica pulando num pé só. */
function chute(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p), q = u * (QUADROS_CHUTE - 1);
  const k = trecho(u, 0, 1, 0.14), arma = smoothstep(q, 1, 9) * (1 - smoothstep(q, 10, ACERTA)), bate = smoothstep(q, 10, ACERTA) * (1 - smoothstep(q, 18, 27));
  const passa = smoothstep(q, ACERTA, 16) * (1 - smoothstep(q, 18, 27));
  g.acerto.visible = true;
  // a perna de trás vai lá atrás, acerta embaixo e sobe com a força que sobrou
  pose.pes[1] = [lerp(14, 7, bate), TORNOZELO + 19 * arma + 5 * bate + 27 * passa, -34 * arma + 46 * bate + 4 * passa];
  pose.giroPes[1] = [0.95 * arma - 0.35 * bate - 0.55 * passa, 0.1, 0];
  const pulinho = Math.abs(Math.sin(smoothstep(q, ACERTA, 24) * PI * 2)) * 7;
  p.raiz.position.y = pulinho;
  pose.pes[0] = [-11, TORNOZELO, 2]; pose.giroPes[0] = [pulinho * 0.03, -0.14, 0];
  p.corpo.rotation.set(0.2 * arma - 0.24 * bate, 0.3 * arma - 0.34 * bate, 0.05 * k);
  p.corpo.position.y = -4 * arma;
  // os braços fazem o contrário das pernas
  pose.maos[0] = misturar(SOLTAS[0], [-54, 70 + 12 * bate, 30 * arma - 26 * bate], k);
  pose.maos[1] = misturar(SOLTAS[1], [56, 76 + 14 * bate, -26 * arma + 28 * bate], k);
  p.cabeca.rotation.set(0.24 * arma - 0.2 * passa, -0.2 * arma + 0.2 * bate, 0);
  p.topete.rotation.x = -0.2 * arma + 0.25 * bate;
  p.mandibula.rotation.x = 0.2 * arma + 0.62 * bate;
  sobrancelhas(p, 2.4 * passa - 1.2 * arma, 0.42 * arma);
  p.olhos.forEach(o => { o.aberto.position.y = 1.2 * passa - 1.4 * arma; });
  if (q > 10 && q < 15) espremidos(p); else if (q > 18 && q < 27) felizes(p);
  aplicar(p, pose);
}

/** De lado em cima da prancha, joelhos dobrados e asas abertas, tentando não cair. */
function surfe(p: Pingo, u: number) {
  const pose = neutra(p), g = gestos(p);
  const s = onda(u), d = onda(u, 2, 0.1);
  mostrar(g.prancha, 1, [0, 4.4, 4]);
  g.prancha.rotation.z = -s * 0.05;
  p.raiz.position.y = 6;
  p.corpo.position.set(s * 5, -10 + d * 2, 0);
  p.corpo.rotation.set(0.07, 0, -s * 0.15);
  p.cabeca.rotation.set(-0.05, s * 0.28, s * 0.12);
  p.topete.rotation.z = s * 0.14;
  p.topete.scale.y = 1.05 + d * 0.06;
  LADOS.forEach((l, i) => {
    pose.quadris[i] = [l * 14 + s * 4, 24 + d * 1.5, 0];
    pose.pes[i] = [l * 29, TORNOZELO - l * s * 1.4, 3];
    pose.giroPes[i] = [0, l * 0.5, -s * 0.05];
    // de um lado sobe, do outro desce, com um tremidinho de quem se equilibra
    pose.maos[i] = [l * 61 + s * 4, 76 + l * s * 17 + onda(u, 5, i * 0.3) * 2, 8 + d * 4];
    p.sobrancelhas[i].position.y = 17.6 + d * 0.6;
  });
  p.mandibula.rotation.x = 0.48 + d * 0.1;
  if (s > 0.35) felizes(p); else p.olhos.forEach(o => { o.aberto.scale.setScalar(1.1); });
  aplicar(p, pose);
}

const solto = (pose: Animacao['pose'], quadros: number, fps: number, giro = 0.15): Animacao =>
  ({ pose, quadros, fps, repete: false, giro, doisLados: false, qualidade: 0.8 });

export const GESTOS: Record<string, Animacao> = {
  acenar: solto(acenar, 44, 24, 0.3),
  espreguicar: solto(espreguicar, 60, 20),
  dancar: solto(dancar, 80, 24),
  malabarismo: solto(malabarismo, 84, 26),
  selfie: solto(selfie, 72, 20),
  guitarra: solto(guitarra, 84, 24),
  espirro: solto(espirro, 60, 24),
  chiclete: solto(chiclete, 72, 22),
  bolhas: {
    ...solto(bolhas, QUADROS_BOLHAS, 20, 0.72), repete: true, doisLados: true, qualidade: 0.72,
    solta: { quadros: SOPROS, peca: p => ({ o: gestos(p).bolha, raio: 1 }) },
  },
  bola: { ...solto(bola, QUADROS_ARREMESSO, 24, 0), qualidade: 0.72, solta: { quadros: [SAI_A_BOLA], peca: p => ({ o: gestos(p).bolaDePraia, raio: 1 }) } },
  aviaozinho: { ...solto(aviaozinho, QUADROS_ARREMESSO, 24), qualidade: 0.72, solta: { quadros: [SAI_O_AVIAO], peca: p => ({ o: gestos(p).aviaozinho, raio: 22 }) } },
  pesca: {
    ...solto(pesca, QUADROS_PESCA, 24, 0.8), doisLados: true, qualidade: 0.72,
    // a linha sai da ponta da vara em todos os quadros
    solta: { quadros: Array.from({ length: QUADROS_PESCA - 1 }, (_, i) => i + 1), peca: p => ({ o: gestos(p).pontaDaVara, raio: 1 }) },
  },
  chute: { ...solto(chute, QUADROS_CHUTE, 30, 0.85), qualidade: 0.72, solta: { quadros: [ACERTA], peca: p => ({ o: gestos(p).acerto, raio: 9 }) } },
  surfe: { ...solto(surfe, 36, 24, 0.2), repete: true, qualidade: 0.72 },
  pizza: solto(pizza, 80, 22),
  lupa: solto(lupa, 80, 22),
  deploy: solto(deploy, 80, 24),
  incendio: solto(incendio, 84, 24),
};
