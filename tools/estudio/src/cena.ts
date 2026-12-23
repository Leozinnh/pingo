// Luz e câmera, iguais na prévia 3D e na geração dos sprites.
import * as THREE from 'three';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import type { Pingo } from './modelo';

export function criarRenderizador(canvas?: HTMLCanvasElement) {
  const r = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, preserveDrawingBuffer: true });
  r.setClearColor(0, 0);
  r.shadowMap.enabled = true;
  r.shadowMap.type = THREE.PCFShadowMap;
  r.toneMapping = THREE.NeutralToneMapping;
  r.toneMappingExposure = 1;
  return r;
}

export function criarCena(renderizador: THREE.WebGLRenderer, pingo: Pingo) {
  const cena = new THREE.Scene();
  cena.environment = new THREE.PMREMGenerator(renderizador).fromScene(new RoomEnvironment(), 0.04).texture;
  cena.environmentIntensity = 0.5;
  cena.add(new THREE.HemisphereLight(0xffffff, 0x8d7bd8, 0.7));

  const sol = new THREE.DirectionalLight(0xfff4e6, 2.1);
  sol.position.set(-120, 260, 260);
  sol.target.position.set(0, 70, 0);
  sol.castShadow = true;
  sol.shadow.mapSize.set(2048, 2048);
  sol.shadow.normalBias = 1;
  sol.shadow.radius = 5;
  Object.assign(sol.shadow.camera, { left: -130, right: 130, top: 130, bottom: -130, near: 50, far: 700 });
  cena.add(sol, sol.target);

  // contraluz: separa o contorno escuro de fundos escuros
  const contra = (cor: number, forca: number, x: number, y: number) => {
    const l = new THREE.DirectionalLight(cor, forca);
    l.position.set(x, y, -200);
    cena.add(l);
  };
  contra(0xb9a2ff, 3.2, -220, 160);
  contra(0x7fd4ff, 3.2, 220, 140);

  cena.add(pingo.giro);
  return cena;
}

/** Área lógica de um quadro, em pixels a 100%. O corte final é feito depois. */
export const QUADRO = { largura: 300, altura: 330, chao: 262 };
/** Pixels por unidade do modelo a 100%: deixa o Pingo com cerca de 160 px. */
export const PX_POR_UNIDADE = 1.04;

export function criarCamera() {
  const { largura, altura, chao } = QUADRO;
  const dist = 1400, elevacao = 0.07;
  const cam = new THREE.PerspectiveCamera(
    THREE.MathUtils.radToDeg(2 * Math.atan(altura / PX_POR_UNIDADE / 2 / dist)), largura / altura, 100, 3000);
  const alvoY = (chao - altura / 2) / PX_POR_UNIDADE;
  cam.position.set(0, alvoY + Math.sin(elevacao) * dist, Math.cos(elevacao) * dist);
  cam.lookAt(0, alvoY, 0);
  cam.updateMatrixWorld();
  return cam;
}

/** Pixel (a 100%) em que um ponto do modelo aparece no quadro. */
export function projetar(cam: THREE.Camera, x: number, y: number, z: number) {
  const p = new THREE.Vector3(x, y, z).project(cam);
  return { x: ((p.x + 1) / 2) * QUADRO.largura, y: ((1 - p.y) / 2) * QUADRO.altura };
}
