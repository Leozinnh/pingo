import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { ANIMACOES } from './animacoes';
import { criarCena, criarRenderizador } from './cena';
import { criarPingo } from './modelo';
import { carregar, carregarMapa, desenhar } from './sprites';

const NOMES: Record<string, string> = {
  andar: 'Andar', parado: 'Parado', sentar: 'Sentar', sentado: 'Sentado',
  girar: 'Girar', digitar: 'Programar', susto: 'Assustar', festa: 'Comemorar', arrastado: 'Arrastado',
  cair: 'Cair', tombo: 'Tombo', tonto: 'Tonto', recuperar: 'Recuperar',
};
const PAUSA = 0.8; // segundos entre repetições das animações que tocam uma vez
const PENDURADO = new Set(['arrastado', 'cair']);
const NA_JANELA = new Set(['sentar', 'sentado', 'digitar']);

let atual = location.hash.slice(1) in ANIMACOES ? location.hash.slice(1) : 'andar';
let inicio = performance.now();
const menu = document.getElementById('menu')!;
for (const [id, texto] of Object.entries(NOMES)) {
  const b = document.createElement('button');
  b.textContent = texto; b.dataset.id = id;
  b.onclick = () => { atual = id; inicio = performance.now(); marcar(); };
  menu.append(b);
}
const marcar = () => menu.querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.id === atual)));
marcar();

const mapa = await carregarMapa();
const cenas = [...document.querySelectorAll<HTMLElement>('.cena')].map(e => ({ e, c: e.appendChild(document.createElement('canvas')) }));
const mesa = document.getElementById('mesa')!, janela = document.getElementById('janela')!, barra = document.getElementById('barra')!;
const naMesa = mesa.appendChild(document.createElement('canvas'));
let x = 160, sentido = 1;

// ---------- modelo 3D ----------
const canvas3d = document.getElementById('modelo') as HTMLCanvasElement;
const pingo = criarPingo();
const renderizador = criarRenderizador(canvas3d);
renderizador.setPixelRatio(Math.min(devicePixelRatio, 2));
const cena = criarCena(renderizador, pingo);
const camera = new THREE.PerspectiveCamera(24, 1, 10, 3000);
camera.position.set(0, 110, 500);
const controle = new OrbitControls(camera, canvas3d);
controle.target.set(0, 74, 0); controle.minDistance = 180; controle.maxDistance = 800; controle.enablePan = false;
controle.update();
new ResizeObserver(() => {
  const { clientWidth: l, clientHeight: a } = canvas3d;
  renderizador.setSize(l, a, false);
  camera.aspect = l / a; camera.updateProjectionMatrix();
}).observe(canvas3d);

const quadroEm = (f: { quadros: number; fps: number; repete: boolean }, s: number) =>
  f.repete ? Math.floor(s * f.fps) % f.quadros : Math.min(f.quadros - 1, Math.floor((s % (f.quadros / f.fps + PAUSA)) * f.fps));

let antes = performance.now();
async function quadro(agora: number) {
  const s = Math.max(0, agora - inicio) / 1000, dt = Math.min(0.1, (agora - antes) / 1000);
  antes = agora;
  const a = ANIMACOES[atual];
  const nome = a.doisLados ? `${atual}-dir` : atual, f = mapa[nome];
  const imgs = await carregar(nome);
  cenas.forEach(({ e, c }) => {
    desenhar(c, f, imgs, quadroEm(f, s), agora / 1000);
    c.style.left = `${Math.round(e.clientWidth / 2 - f.ancora.x)}px`;
    c.style.top = `${Math.round(225 - f.ancora.y)}px`;
  });

  // área de trabalho simulada
  let nomeMesa = nome;
  if (atual === 'andar') {
    const v = (f.avancoPorCiclo! / f.quadros) * f.fps;
    x += v * dt * sentido;
    if (x > mesa.clientWidth - 90) sentido = -1;
    if (x < 90) sentido = 1;
    nomeMesa = sentido > 0 ? 'andar-dir' : 'andar-esq';
  }
  const fm = mapa[nomeMesa], naJanela = NA_JANELA.has(atual);
  desenhar(naMesa, fm, await carregar(nomeMesa), quadroEm(fm, s), agora / 1000);
  const px = naJanela ? janela.offsetLeft + 90 : x;
  const py = PENDURADO.has(atual) ? 200 : naJanela ? janela.offsetTop : barra.offsetTop;
  naMesa.style.left = `${Math.round(px - fm.ancora.x)}px`;
  naMesa.style.top = `${Math.round(py - fm.ancora.y)}px`;

  const duracao = a.quadros / a.fps;
  a.pose(pingo, a.repete ? (s / duracao) % 1 : Math.min(1, (s % (duracao + PAUSA)) / duracao));
  pingo.giro.rotation.y = a.giro * 0.6;
  pingo.leds.forEach((m, i) => { m.emissive.setHSL((agora / 1000 * 0.15 + i / 3) % 1, 0.95, 0.55); m.emissiveIntensity = 1; });
  renderizador.render(cena, camera);
  requestAnimationFrame(quadro);
}
requestAnimationFrame(quadro);
