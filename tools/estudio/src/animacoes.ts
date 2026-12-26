// Animações do Pingo. Cada uma é uma função de u (0 a 1); as que repetem
// começam e terminam na mesma pose, para o ciclo não dar tranco.
import * as THREE from 'three';
import type { V3 } from './formas';
import { ANIMACOES_DO_CORPO, esconderCorpo } from './corpo';
import { GESTOS, esconderGestos } from './gestos';
import { alcancar, type Pingo } from './modelo';
import { MODOS, esconderModos } from './modos';

const PI = Math.PI, DUAS = PI * 2;
const { lerp, smoothstep, clamp } = THREE.MathUtils;
export const onda = (u: number, voltas = 1, fase = 0) => Math.sin((u * voltas + fase) * DUAS);
export const suave = (t: number) => smoothstep(t, 0, 1);
export const LADOS = [-1, 1] as const;

const TORNOZELO = 10;   // altura do tornozelo com o tênis no chão
const PASSO = 15;       // meio passo, em unidades do modelo
const GIRO_MAXIMO = 0.95; // andando, de perfil
const GIRO_PARADO = 0.42; // parado, de três quartos
const PEITO: V3 = [0, 85, 0];   // centro do balanço quando está pendurado

export interface Pose { maos: [V3, V3]; pes: [V3, V3]; giroPes: [V3, V3]; quadris: [V3, V3]; dobraJoelho: V3 }

/** Volta tudo para a pose neutra, em pé. */
export function neutra(p: Pingo): Pose {
  p.raiz.position.set(0, 0, 0); p.raiz.rotation.set(0, 0, 0);
  p.corpo.position.set(0, 0, 0); p.corpo.rotation.set(0, 0, 0); p.corpo.scale.set(1, 1, 1);
  p.cabeca.rotation.set(0, 0, 0); p.topete.scale.set(1, 1, 1); p.topete.rotation.set(0, 0, 0);
  p.mandibula.rotation.x = 0;
  p.olhos.forEach(o => { o.aberto.visible = true; o.aberto.scale.set(1, 1, 1); o.aberto.position.set(0, 0, 0); o.feliz.visible = o.tonto.visible = o.dor.visible = false; });
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5; s.rotation.z = LADOS[i] * -0.1; });
  p.notebook.visible = p.alerta.visible = false;
  p.luzTela.intensity = 0;
  esconderModos(p);
  esconderCorpo(p);
  esconderGestos(p);
  p.teclas.forEach(t => { t.position.y = 2.2; });
  [...p.confete, ...p.estrelas, ...p.poeira, ...p.passaros.map(b => b.g)].forEach(o => { o.visible = false; });
  return {
    maos: [[-46, 42, 7], [46, 42, 7]],
    pes: [[-14, TORNOZELO, 0], [14, TORNOZELO, 0]],
    giroPes: [[0, -0.14, 0], [0, 0.14, 0]],
    quadris: [[-14, 30, 0], [14, 30, 0]],
    dobraJoelho: [0, 0, 1],
  };
}

export function aplicar(p: Pingo, pose: Pose) {
  LADOS.forEach((k, i) => {
    p.pernas[i].raiz.position.set(...pose.quadris[i]);
    alcancar(p.bracos[i], pose.maos[i], [k * 1, -0.1, -0.7]);
    alcancar(p.pernas[i], pose.pes[i], pose.dobraJoelho, new THREE.Euler(...pose.giroPes[i]));
  });
}

/** 1 = olho aberto; fecha rápido em torno de u = centro. */
export function piscar(p: Pingo, u: number, centro: number, largura: number) {
  const f = clamp(Math.abs(u - centro) / largura, 0, 1);
  p.olhos.forEach(o => { o.aberto.scale.y = lerp(0.1, 1, f * f); });
}

export function felizes(p: Pingo) {
  p.olhos.forEach(o => { o.aberto.visible = false; o.feliz.visible = true; });
}

export function espremidos(p: Pingo) {
  p.olhos.forEach(o => { o.aberto.visible = false; o.dor.visible = true; });
}

export function andar(p: Pingo, u: number) {
  const pose = neutra(p);
  LADOS.forEach((k, i) => {
    const f = (u + i * 0.5) % 1;
    const noAr = f < 0.5, t = noAr ? f / 0.5 : (f - 0.5) / 0.5;
    // no ar, o pé vai para a frente; no chão, recua em velocidade constante (sem patinar)
    const z = noAr ? -Math.cos(t * PI) * PASSO : PASSO - 2 * PASSO * t;
    const y = noAr ? Math.sin(t * PI) * 9 : 0;
    const inclina = noAr ? lerp(0.55, -0.38, suave(t)) : t < 0.2 ? lerp(-0.38, 0, t / 0.2) : lerp(0, 0.55, suave((t - 0.65) / 0.35));
    const calco = Math.max(0, inclina) * 9 + Math.max(0, -inclina) * 6; // a ponta não atravessa o chão
    pose.pes[i] = [k * 12, TORNOZELO + y + calco, z];
    pose.giroPes[i] = [inclina, k * 0.08, 0];
    pose.quadris[i] = [k * 13, 31, 0];
    // braço oposto à perna
    const b = onda(u, 1, i * 0.5 + 0.25);
    pose.maos[i] = [k * 44, 43 + Math.abs(b) * 3, 6 + b * 17];
  });
  const quique = Math.abs(Math.sin(u * DUAS));
  p.corpo.position.y = quique * 3.2 - 1;
  p.corpo.rotation.set(0.05, onda(u, 1, 0.25) * 0.1, onda(u) * 0.055);
  p.cabeca.rotation.set(-0.03 + onda(u, 2) * 0.025, onda(u, 1, 0.25) * -0.08, onda(u) * -0.04);
  p.topete.rotation.x = onda(u, 2, 0.1) * 0.06;
  aplicar(p, pose);
}

/**
 * Vira o corpo de um lado (u = 0) ao outro (u = 1), trocando os pés.
 * Não é tocada do início ao fim: o app escolhe o quadro pelo ângulo que precisa mostrar.
 */
function girar(p: Pingo, u: number) {
  const pose = neutra(p);
  const angulo = lerp(-GIRO_MAXIMO, GIRO_MAXIMO, u);
  p.giro.rotation.y = angulo;
  // Um passinho de cada pé entre as duas poses de parado, onde ambos tocam o chão.
  const passo = Math.sin(((angulo + GIRO_PARADO) / (2 * GIRO_PARADO)) * DUAS);
  LADOS.forEach((k, i) => {
    const sobe = Math.max(0, k * passo);
    pose.pes[i] = [k * 14, TORNOZELO + sobe * 5, sobe * 2];
    pose.maos[i] = [k * (47 + Math.abs(passo) * 3), 42 + Math.abs(passo) * 2, 7];
  });
  p.corpo.position.y = Math.abs(passo) * 1.2;
  p.corpo.rotation.z = passo * 0.03;
  aplicar(p, pose);
}

function parado(p: Pingo, u: number) {
  const pose = neutra(p);
  const r = onda(u, 2);
  p.corpo.position.y = r * 0.7;
  p.corpo.scale.set(1 + r * 0.008, 1 - r * 0.004, 1 + r * 0.008);
  const olha = smoothstep(u, 0.3, 0.42) - smoothstep(u, 0.72, 0.84);
  p.cabeca.rotation.set(r * 0.012, olha * -0.42, olha * 0.06);
  p.olhos.forEach(o => { o.aberto.position.x = olha * -0.7; });
  LADOS.forEach((k, i) => { pose.maos[i] = [k * (46 + r * 0.6), 42 + r, 7]; });
  piscar(p, u, u < 0.5 ? 0.3 : 0.75, 0.045);
  aplicar(p, pose);
}

/** Pose sentada; k = 0 em pé, k = 1 sentado. `pernasEsticadas` é para usar o notebook. */
export function sentar(p: Pingo, k: number, pernasEsticadas = false) {
  const pose = neutra(p);
  const desce = suave(k);
  p.corpo.position.y = lerp(0, -22, desce) - Math.sin(k * PI) * 2;
  p.corpo.rotation.x = Math.sin(k * PI) * 0.22;
  LADOS.forEach((s, i) => {
    pose.quadris[i] = [s * 13, lerp(30, 5, desce), lerp(0, 22, desce)];
    pose.pes[i] = pernasEsticadas
      ? [s * 17, lerp(TORNOZELO, 9, desce), lerp(0, 44, desce)]
      : [s * 18, lerp(TORNOZELO, -5, desce) + Math.sin(k * PI) * 9, lerp(0, 41, desce)];
    pose.giroPes[i] = [pernasEsticadas ? -1.15 * desce : -0.45 * desce, s * lerp(0.14, 0.34, desce), 0];
    pose.maos[i] = [s * lerp(46, 31, desce), lerp(42, 41, desce), lerp(7, 32, desce)];
  });
  pose.dobraJoelho = [0, 0.6, 1];
  return pose;
}

function transicaoSentar(p: Pingo, u: number) {
  aplicar(p, sentar(p, u));
}

function sentado(p: Pingo, u: number) {
  const pose = sentar(p, 1);
  const r = onda(u, 2);
  p.corpo.position.y += r * 0.6;
  LADOS.forEach((k, i) => {
    const b = onda(u, 2, i * 0.5);
    pose.pes[i] = [k * 18, -5 + Math.abs(b) * 1.5, 41 + b * 4];
    pose.giroPes[i] = [-0.45 - b * 0.3, k * 0.34, 0];
  });
  const olha = smoothstep(u, 0.45, 0.55) - smoothstep(u, 0.85, 0.96);
  p.cabeca.rotation.set(0.04 + r * 0.015, olha * -0.35, onda(u) * 0.05);
  piscar(p, u, u < 0.6 ? 0.42 : 0.88, 0.045);
  aplicar(p, pose);
}

function digitar(p: Pingo, u: number) {
  const pose = sentar(p, 1, true);
  p.notebook.visible = true;
  p.luzTela.intensity = 450;
  p.corpo.rotation.x = 0.07;
  p.corpo.position.y += onda(u, 2) * 0.4;
  p.cabeca.rotation.set(0.2 + onda(u, 4) * 0.012, onda(u) * 0.09, 0);
  p.sobrancelhas.forEach((s, i) => { s.position.y = 15.4; s.rotation.z = LADOS[i] * 0.16; });
  p.olhos.forEach(o => { o.aberto.position.y = -0.9; });
  LADOS.forEach((k, i) => {
    const bate = onda(u, 7, i * 0.5);
    pose.maos[i] = [k * 12 + onda(u, 3, i * 0.3) * 3, 48 + bate * 2.2, 42 + onda(u, 2, i * 0.4) * 1.5];
  });
  p.teclas.forEach((t, i) => { t.position.y = 2.2 - (onda(u, 5, i * 0.37) > 0.7 ? 0.7 : 0); });
  piscar(p, u, 0.6, 0.06);
  aplicar(p, pose);
}

function susto(p: Pingo, u: number) {
  const pose = neutra(p);
  const agacha = Math.sin(clamp(u / 0.12, 0, 1) * PI);
  const ar = clamp((u - 0.1) / 0.36, 0, 1);
  const pulo = Math.sin(ar * PI) * 24;
  const solta = smoothstep(u, 0.86, 1);         // volta ao normal no fim
  const medo = smoothstep(u, 0.04, 0.16) * (1 - solta);
  const tremor = u > 0.46 ? Math.sin(u * DUAS * 11) * 1.1 * (1 - solta) : 0;
  p.raiz.position.set(tremor, pulo, 0);
  p.corpo.position.y = -agacha * 4;
  p.corpo.scale.y = 1 - agacha * 0.05 + Math.sin(ar * PI) * 0.03;
  p.corpo.rotation.x = -0.1 * medo;
  p.cabeca.rotation.x = -0.1 * medo;
  p.topete.scale.y = 1 + 0.3 * medo;
  p.olhos.forEach(o => o.aberto.scale.setScalar(1 + 0.2 * medo));
  p.sobrancelhas.forEach((s, i) => { s.position.y = 16.5 + 1.8 * medo; s.rotation.z = LADOS[i] * (-0.1 - 0.25 * medo); });
  p.mandibula.rotation.x = 0.62 * medo;
  LADOS.forEach((k, i) => {
    pose.maos[i] = [k * lerp(46, 55, medo), lerp(42, 101, medo) + tremor * k, lerp(7, 16, medo)];
    const abre = Math.sin(ar * PI);
    pose.pes[i] = [k * (14 + abre * 5), TORNOZELO + abre * 3, 0];
    pose.giroPes[i] = [abre * 0.35, k * 0.14, k * abre * 0.25];
  });
  p.alerta.visible = medo > 0.3;
  p.alerta.scale.setScalar(0.6 + 0.4 * medo);
  p.alerta.rotation.z = -0.16 + tremor * 0.05;
  aplicar(p, pose);
}

function festa(p: Pingo, u: number) {
  const pose = neutra(p);
  const salto = Math.abs(Math.sin(u * DUAS * 1.5));
  p.raiz.position.y = salto * 20;
  p.raiz.rotation.y = suave(clamp(u / 0.667, 0, 1)) * DUAS;
  p.corpo.rotation.z = onda(u, 3) * 0.08;
  p.corpo.scale.y = 1 - (1 - salto) ** 3 * 0.05;
  p.cabeca.rotation.set(-0.08, 0, onda(u, 3) * -0.07);
  felizes(p);
  p.sobrancelhas.forEach(s => { s.position.y = 17.8; });
  p.mandibula.rotation.x = 0.42 + onda(u, 6) * 0.1;
  LADOS.forEach((k, i) => {
    pose.maos[i] = [k * (54 + onda(u, 6, i * 0.5) * 5), 103 + salto * 4, 6];
    pose.pes[i] = [k * (14 + salto * 4), TORNOZELO + salto * 2, -salto * 4];
    pose.giroPes[i] = [salto * 0.4, k * 0.14, 0];
  });
  p.confete.forEach((c, i) => {
    const queda = (u + i * 0.383) % 1, ang = i * 2.4, raio = 50 + ((i * 37) % 45);
    c.visible = true;
    c.position.set(Math.cos(ang) * raio + onda(u, 1, i * 0.3) * 4, 188 - queda * 175, Math.sin(ang) * raio * 0.6);
    c.rotation.set((u * 2 + i) * DUAS, u * DUAS + i, ang);
    c.scale.setScalar(Math.min(1, Math.sin(queda * PI) * 4)); // some nas pontas do ciclo
  });
  aplicar(p, pose);
}

function arrastado(p: Pingo, u: number) {
  const pose = neutra(p);
  const g = onda(u) * 0.09;
  p.raiz.rotation.z = g;
  const centro = new THREE.Vector3(...PEITO);
  p.raiz.position.copy(centro).sub(centro.clone().applyEuler(p.raiz.rotation));
  p.cabeca.rotation.set(-0.05, 0, g * -0.5);
  p.olhos.forEach(o => o.aberto.scale.setScalar(1.1));
  p.sobrancelhas.forEach((s, i) => { s.position.y = 17.8; s.rotation.z = LADOS[i] * -0.3; });
  p.mandibula.rotation.x = 0.32;
  LADOS.forEach((k, i) => {
    const b = onda(u, 2, i * 0.5);
    pose.maos[i] = [k * (58 + b * 2), 66 + b * 9, 10];
    pose.quadris[i] = [k * 13, 28, 0];
    pose.pes[i] = [k * 13 - onda(u, 1, -0.1) * 4, 5 + b * 1.5, b * 9];
    pose.giroPes[i] = [0.5 - b * 0.25, k * 0.1, 0];
  });
  aplicar(p, pose);
}

/** Caindo de um lugar alto: braços e pernas se debatendo. */
function cair(p: Pingo, u: number) {
  const pose = neutra(p);
  p.raiz.rotation.z = onda(u) * 0.05;
  p.corpo.scale.set(0.98, 1.03, 0.98);
  p.corpo.rotation.x = -0.06;
  p.cabeca.rotation.set(0.1, 0, onda(u) * -0.06);
  p.topete.scale.y = 1.4;
  p.olhos.forEach(o => o.aberto.scale.setScalar(1.2));
  p.sobrancelhas.forEach((s, i) => { s.position.y = 18.4; s.rotation.z = LADOS[i] * -0.35; });
  p.mandibula.rotation.x = 0.75;
  LADOS.forEach((k, i) => {
    const a = (u * 2 + i * 0.5) * DUAS;
    pose.maos[i] = [k * (57 + Math.cos(a) * 5), 100 + Math.sin(a) * 9, 10 + Math.cos(a) * 9];
    pose.pes[i] = [k * (19 + Math.sin(a) * 4), 10 + Math.max(0, Math.sin(a)) * 9, Math.cos(a) * 14];
    pose.giroPes[i] = [0.3 + Math.cos(a) * 0.4, k * 0.25, k * 0.15];
  });
  aplicar(p, pose);
}

/**
 * Passarinhos e estrelas em volta da cabeça. `volta` = 1 é uma volta inteira; `tamanho` 0 some.
 * Em 1/3 de volta cada passarinho precisa chegar igual ao seguinte: por isso a frequência das
 * asas (19) e do sobe e desce (4) deixa resto 1 na divisão por 3.
 */
export function rodear(p: Pingo, volta: number, tamanho: number, sobe = 0) {
  const lugar = (o: THREE.Object3D, fracao: number, altura: number) => {
    const a = fracao * DUAS;
    o.visible = tamanho > 0.02;
    o.scale.setScalar(Math.max(0.02, tamanho));
    // roda inclinada: quem passa atrás fica mais alto e não some atrás de quem passa na frente
    o.position.set(Math.cos(a) * (52 + sobe * 0.25), altura - Math.sin(a) * 10 + sobe, Math.sin(a) * 44);
    return a;
  };
  p.passaros.forEach((b, i) => {
    const a = lugar(b.g, volta + i / 3, 144 + onda(volta * 4, 1, i / 3) * 2);
    b.g.scale.multiplyScalar(1.25);
    b.g.rotation.y = -a; // olha para onde está voando
    b.asas.forEach((asa, k) => { asa.rotation.z = LADOS[k] * (0.25 + onda(volta * 19, 1, i / 3) * 0.75); });
  });
  p.estrelas.forEach((e, i) => {
    lugar(e, volta + i / 3 + 1 / 6, 139);
    e.rotation.set(0, 0, volta * 3 * DUAS / 5 * 2);
  });
}

export function olhosTontos(p: Pingo, voltas: number) {
  p.olhos.forEach((o, i) => { o.aberto.visible = false; o.tonto.visible = true; o.tonto.rotation.z = LADOS[i] * voltas * DUAS; });
}

/** Sentado no chão depois do tombo. `tontura` balança o corpo em círculo. */
function sentadoNoChao(p: Pingo, k: number, u: number, tontura: number) {
  const pose = sentar(p, k, true);
  // os pés vão para a frente antes de o corpo descer (e voltam depois), senão atravessam a barriga
  const desce = suave(clamp(k / 0.7, 0, 1)), senta = suave(clamp((k - 0.3) / 0.7, 0, 1));
  p.corpo.position.y = -18 * senta; // o corpo encosta no chão, sem afundar
  p.corpo.rotation.x += onda(u, 1, 0.25) * 0.05 * tontura;
  p.corpo.rotation.z = onda(u) * 0.09 * tontura;
  p.cabeca.rotation.set(0.05 * tontura + onda(u, 1, 0.25) * 0.09 * tontura, 0, onda(u, 1, -0.12) * 0.17 * tontura);
  p.mandibula.rotation.x = 0.28 * tontura;
  LADOS.forEach((s, i) => {
    // pernas abertas em V, com o calcanhar no chão
    pose.quadris[i] = [s * 13.5, lerp(30, 9, senta), lerp(0, 22, desce)];
    pose.pes[i] = [s * lerp(14, 27, desce), lerp(TORNOZELO, 12.5, desce) + Math.sin(k * PI) * 3, lerp(0, 40, desce)];
    pose.giroPes[i] = [-0.8 * desce, s * lerp(0.14, 0.75, desce), 0];
    // as mãos escorregam para o chão, ao lado do corpo
    const m = pose.maos[i];
    pose.maos[i] = [lerp(m[0], s * 47, tontura), lerp(m[1], 37, tontura), lerp(m[2], 10, tontura)];
    p.sobrancelhas[i].position.y = lerp(16.5, 18, tontura);
    p.sobrancelhas[i].rotation.z = s * lerp(-0.1, -0.32, tontura);
  });
  return pose;
}

/** Bate no chão, achata, quica duas vezes e fica tonto. */
function tombo(p: Pingo, u: number) {
  const tontura = smoothstep(u, 0.45, 1);
  const pose = sentadoNoChao(p, smoothstep(u, 0, 0.1), 0, tontura);
  const quica = (de: number, ate: number, altura: number) => Math.sin(clamp((u - de) / (ate - de), 0, 1) * PI) * altura;
  const salto = quica(0.2, 0.52, 24) + quica(0.56, 0.74, 7);
  const amassa = quica(0, 0.22, 0.3) + quica(0.5, 0.6, 0.12) + quica(0.73, 0.84, 0.05);
  p.raiz.position.y = salto;
  p.raiz.rotation.z = quica(0.2, 0.56, 0.07) - quica(0.56, 0.76, 0.03);
  p.corpo.scale.set(1 + amassa * 0.45, 1 - amassa, 1 + amassa * 0.45);
  p.corpo.position.y += amassa * 18; // achata contra o chão, e não para dentro dele
  p.topete.scale.y = 1 - amassa * 0.5 + salto * 0.012;
  p.mandibula.rotation.x = lerp(0.6, 0.28, tontura);
  // os braços sobem com o impacto e depois caem
  const bracos = 1 - smoothstep(u, 0.3, 0.62);
  LADOS.forEach((k, i) => {
    const m = pose.maos[i];
    pose.maos[i] = [lerp(m[0], k * 60, bracos), lerp(m[1], 92, bracos), lerp(m[2], 12, bracos)];
    pose.pes[i][1] += salto * 0.25;
  });
  if (u > 0.42) olhosTontos(p, 0); else espremidos(p);
  rodear(p, 0, smoothstep(u, 0.55, 1));
  p.poeira.forEach((o, i) => {
    const a = ((i + 0.5) / p.poeira.length) * DUAS, q = clamp((u - 0.03) / 0.5, 0, 1), longe = 1 - (1 - q) ** 3;
    const r = Math.sin(Math.sqrt(q) * PI) * (8 + (i % 3) * 1.8);
    o.visible = q > 0 && q < 1;
    o.position.set(Math.cos(a) * (38 + longe * 30), r * 0.8 + longe * (3 + (i % 3) * 4), Math.sin(a) * (30 + longe * 18));
    o.scale.setScalar(Math.max(0.01, r));
  });
  aplicar(p, pose);
}

/** Um terço de volta: como os passarinhos são iguais, o ciclo emenda. */
function tonto(p: Pingo, u: number) {
  const pose = sentadoNoChao(p, 1, u, 1);
  olhosTontos(p, u);
  rodear(p, u / 3, 1);
  aplicar(p, pose);
}

/** Sacode a cabeça, espanta os passarinhos e se levanta. */
function recuperar(p: Pingo, u: number) {
  const passa = 1 - smoothstep(u, 0, 0.35);
  const pose = sentadoNoChao(p, 1 - smoothstep(u, 0.55, 0.95), 0, passa);
  const sacode = smoothstep(u, 0.06, 0.16) * (1 - smoothstep(u, 0.38, 0.5));
  p.cabeca.rotation.y = Math.sin(u * DUAS * 9) * 0.42 * sacode;
  p.topete.rotation.z = Math.sin(u * DUAS * 9 - 0.8) * 0.16 * sacode;
  if (u < 0.1) olhosTontos(p, 0); else if (u < 0.42) espremidos(p);
  piscar(p, u, 0.5, 0.05);
  const voo = smoothstep(u, 0.08, 0.5);
  rodear(p, voo * 0.5, 1 - smoothstep(voo, 0.45, 1), voo * 38);
  aplicar(p, pose);
}

export interface Animacao {
  pose: (p: Pingo, u: number) => void;
  quadros: number; fps: number; repete: boolean;
  /** Direção do olhar, em radianos: positivo = direita da tela. */
  giro: number;
  /** Gera também a versão virada para a esquerda (a estampa não pode sair espelhada). */
  doisLados: boolean;
  /** Unidades percorridas por ciclo, para a janela andar no ritmo dos pés. */
  avanco?: number;
  /** Compressão das folhas, de 0 a 1 (sem isso, a do gerador). Movimento rápido aguenta menos. */
  qualidade?: number;
  /** O que sai voando para a tela: o último quadro em que a peça ainda aparece aqui, e o raio dela em escala 1. */
  solta?: { quadros: number[]; peca: (p: Pingo) => { o: THREE.Object3D; raio: number } };
}

export const ANIMACOES: Record<string, Animacao> = {
  andar: { pose: andar, quadros: 51, fps: 60, repete: true, giro: GIRO_MAXIMO, doisLados: true, avanco: PASSO * 4 },
  girar: { pose: girar, quadros: 48, fps: 60, repete: false, giro: GIRO_MAXIMO, doisLados: false },
  parado: { pose: parado, quadros: 80, fps: 20, repete: true, giro: GIRO_PARADO, doisLados: true },
  sentar: { pose: transicaoSentar, quadros: 15, fps: 30, repete: false, giro: GIRO_PARADO, doisLados: true },
  sentado: { pose: sentado, quadros: 80, fps: 20, repete: true, giro: GIRO_PARADO, doisLados: true },
  digitar: { pose: digitar, quadros: 60, fps: 30, repete: true, giro: 0.85, doisLados: true },
  susto: { pose: susto, quadros: 40, fps: 30, repete: false, giro: 0.3, doisLados: false },
  festa: { pose: festa, quadros: 60, fps: 30, repete: true, giro: 0.3, doisLados: false },
  arrastado: { pose: arrastado, quadros: 36, fps: 30, repete: true, giro: 0.2, doisLados: false },
  cair: { pose: cair, quadros: 20, fps: 30, repete: true, giro: 0.2, doisLados: false },
  tombo: { pose: tombo, quadros: 30, fps: 30, repete: false, giro: 0.2, doisLados: false },
  tonto: { pose: tonto, quadros: 48, fps: 30, repete: true, giro: 0.2, doisLados: false },
  recuperar: { pose: recuperar, quadros: 45, fps: 30, repete: false, giro: 0.2, doisLados: false },
  ...MODOS,
  ...ANIMACOES_DO_CORPO,
  ...GESTOS,
};

/** u de cada quadro: no ciclo, o último não repete o primeiro. */
export const fase = (a: Animacao, i: number) => i / (a.repete ? a.quadros : a.quadros - 1);
