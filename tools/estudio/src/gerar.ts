// Renderiza as animações e monta os sprites. Roda dentro do navegador,
// chamado por scripts/gerar.mjs.
//
// Cada animação vira duas imagens com o mesmo recorte:
//   nome.webp       o Pingo com os LEDs apagados
//   nome.led.webp   onde os LEDs brilham (um grupo por canal R, G e B)
import * as THREE from 'three';
import { ANIMACOES, fase, type Animacao } from './animacoes';
import { criarCamera, criarCena, criarRenderizador, projetar, PX_POR_UNIDADE, QUADRO } from './cena';
import { criarPingo } from './modelo';

const MAIOR = 2;        // os sprites saem em 200%; o app reduz para a escala do monitor
const QUALIDADE = 0.93;
const SUPER = 3;        // renderiza 3x maior que isso e reduz (bordas lisas)
const L = QUADRO.largura * MAIOR, A = QUADRO.altura * MAIOR;

const pingo = criarPingo();
const renderizador = criarRenderizador();
renderizador.setPixelRatio(1);
renderizador.setSize(L * SUPER, A * SUPER, false);
const cena = criarCena(renderizador, pingo);
const camera = criarCamera();

const preto = new THREE.MeshBasicMaterial({ color: 0, side: THREE.DoubleSide });
const canais = [0xff0000, 0x00ff00, 0x0000ff].map(color => new THREE.MeshBasicMaterial({ color, toneMapped: false }));

function tela(l: number, a: number) {
  const c = document.createElement('canvas');
  c.width = l; c.height = a;
  const g = c.getContext('2d', { willReadFrequently: true })!;
  g.imageSmoothingQuality = 'high';
  return { c, g };
}

function capturar() {
  const t = tela(L, A);
  t.g.drawImage(renderizador.domElement, 0, 0, L, A);
  return t;
}

function renderizarBase() {
  pingo.leds.forEach(m => { m.emissiveIntensity = 0; });
  renderizador.render(cena, camera);
  return capturar();
}

function renderizarLeds(base: HTMLCanvasElement) {
  const originais = new Map<THREE.Mesh, THREE.Material | THREE.Material[]>();
  cena.traverse(o => {
    if (!(o instanceof THREE.Mesh)) return;
    originais.set(o, o.material);
    const i = pingo.leds.indexOf(o.material);
    if (o.material === pingo.lente) o.layers.disableAll();
    else o.material = i >= 0 ? canais[i] : preto;
  });
  renderizador.render(cena, camera);
  originais.forEach((m, o) => { o.material = m; o.layers.enable(0); });
  const nitido = capturar();

  // brilho suave em volta do LED, só por cima do próprio Pingo
  const { c, g } = tela(L, A);
  g.drawImage(nitido.c, 0, 0);
  g.globalCompositeOperation = 'lighter';
  g.filter = 'blur(7px)'; g.globalAlpha = 0.75;
  g.drawImage(nitido.c, 0, 0);
  g.filter = 'none'; g.globalAlpha = 1;
  g.globalCompositeOperation = 'destination-in';
  g.drawImage(base, 0, 0);
  const fundo = tela(L, A);
  fundo.g.fillStyle = '#000'; fundo.g.fillRect(0, 0, L, A);
  fundo.g.drawImage(c, 0, 0);
  return fundo;
}

interface Caixa { x0: number; y0: number; x1: number; y1: number }
function ampliarCaixa(caixa: Caixa, g: CanvasRenderingContext2D) {
  const d = g.getImageData(0, 0, L, A).data;
  for (let y = 0; y < A; y++) for (let x = 0; x < L; x++) {
    if (d[(y * L + x) * 4 + 3] < 4) continue;
    if (x < caixa.x0) caixa.x0 = x;
    if (x > caixa.x1) caixa.x1 = x;
    if (y < caixa.y0) caixa.y0 = y;
    if (y > caixa.y1) caixa.y1 = y;
  }
}

function gerar(nome: string, a: Animacao, giro: number) {
  pingo.giro.rotation.y = giro;
  const quadros: { base: HTMLCanvasElement; led: HTMLCanvasElement }[] = [];
  const caixa: Caixa = { x0: L, y0: A, x1: 0, y1: 0 };
  for (let i = 0; i < a.quadros; i++) {
    a.pose(pingo, fase(a, i));
    const base = renderizarBase();
    quadros.push({ base: base.c, led: renderizarLeds(base.c).c });
    ampliarCaixa(caixa, base.g);
  }
  if (caixa.x0 === 0 || caixa.y0 === 0 || caixa.x1 === L - 1 || caixa.y1 === A - 1)
    throw new Error(`${nome}: a animação encosta na borda do quadro e sairia cortada`);

  // recorte par, para as escalas 1x e 2x ficarem alinhadas
  const x0 = caixa.x0 & ~1, y0 = caixa.y0 & ~1;
  const l = (caixa.x1 - x0 + 2) & ~1, h = (caixa.y1 - y0 + 2) & ~1;
  const colunas = Math.ceil(Math.sqrt((a.quadros * h) / l));
  const linhas = Math.ceil(a.quadros / colunas);

  const arquivos: Record<string, string> = {};
  for (const camada of ['base', 'led'] as const) {
    const folha = tela(colunas * l, linhas * h);
    quadros.forEach((q, i) => {
      folha.g.drawImage(q[camada], x0, y0, l, h, (i % colunas) * l, Math.floor(i / colunas) * h, l, h);
    });
    arquivos[`${nome}${camada === 'led' ? '.led' : ''}.webp`] = folha.c.toDataURL('image/webp', QUALIDADE).split(',')[1];
  }

  // a âncora gira junto com o modelo
  const ponto = new THREE.Vector3(...(a.ancora ?? [0, 0, 0])).applyAxisAngle(new THREE.Vector3(0, 1, 0), giro);
  const anc = projetar(camera, ponto.x, ponto.y, ponto.z);
  const arred = (n: number) => Math.round(n * 100) / 100;
  const info = {
    largura: l / MAIOR, altura: h / MAIOR, colunas, quadros: a.quadros, fps: a.fps, repete: a.repete,
    giro: arred(giro),
    ancora: { x: arred(anc.x - x0 / MAIOR), y: arred(anc.y - y0 / MAIOR) },
    ...(a.avanco ? { avancoPorCiclo: arred(a.avanco * PX_POR_UNIDADE * Math.sin(giro)) } : {}),
  };
  return { nome, info, arquivos };
}

/** Ícone do app: o rosto, em 1024 x 1024, com os LEDs acesos. */
function gerarIcone() {
  ANIMACOES.parado.pose(pingo, 0);
  pingo.giro.rotation.y = 0.25;
  ['#5b8cff', '#35e0ff', '#ff4fd8'].forEach((c, i) => { pingo.leds[i].emissive.set(c); pingo.leds[i].emissiveIntensity = 1; });
  const lado = 106, centro = projetar(camera, 0, 116, 0);
  renderizador.setSize(2048, 2048, false);
  camera.setViewOffset(QUADRO.largura, QUADRO.altura, centro.x - lado / 2, centro.y - lado / 2, lado, lado);
  renderizador.render(cena, camera);
  const t = tela(1024, 1024);
  t.g.drawImage(renderizador.domElement, 0, 0, 1024, 1024);
  return t.c.toDataURL('image/png').split(',')[1];
}

const lista = Object.entries(ANIMACOES).flatMap(([nome, a]) =>
  a.doisLados
    ? [{ nome: `${nome}-dir`, a, giro: a.giro }, { nome: `${nome}-esq`, a, giro: -a.giro }]
    : [{ nome, a, giro: a.giro }]);

Object.assign(window, {
  gerarIcone,
  nomes: lista.map(i => i.nome),
  gerarUm: (nome: string) => { const i = lista.find(x => x.nome === nome)!; return gerar(i.nome, i.a, i.giro); },
});
