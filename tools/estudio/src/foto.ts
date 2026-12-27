// Folha de conferência: ?q=andar:0.2:0.95,parado:0:0.4&fundo=claro&roupa=natal
// Cada pose pode trazer a sua roupa: ?q=parado:0:0.4:natal,parado:0:0.4:carnaval
import { ANIMACOES } from './animacoes';
import { criarCamera, criarCena, criarRenderizador } from './cena';
import { criarPingo } from './modelo';
import { vestirRoupa, type Roupa } from './roupas';
const par = new URLSearchParams(location.search);
const esc = Number(par.get('e') ?? 1.6);
const p = criarPingo(), r = criarRenderizador();
r.setPixelRatio(2); r.setSize(300 * esc, 330 * esc, false);
const cena = criarCena(r, p), cam = criarCamera();
const z = Number(par.get('z') ?? 1); if (z !== 1) { cam.setViewOffset(300, 330, 150 - 150 / z, Number(par.get('cy') ?? 130) - 165 / z, 300 / z, 330 / z); }
['#5b8cff', '#35e0ff', '#ff4fd8'].forEach((c, i) => p.leds[i].emissive.set(c));
document.body.style.background = par.get('fundo') === 'claro' ? '#eef0f6' : '#1a1c24';
for (const q of par.get('q')!.split(',')) {
  const [n, u, g, veste] = q.split(':');
  p.giro.rotation.y = Number(g ?? ANIMACOES[n].giro);
  ANIMACOES[n].pose(p, Number(u));
  const a = ANIMACOES[n];
  vestirRoupa(p, (veste ?? par.get('roupa')) as Roupa | null, { u: Number(u), segundos: a.quadros / a.fps });
  r.render(cena, cam);
  const i = new Image(); i.src = r.domElement.toDataURL(); i.style.width = 300 * esc + 'px'; i.style.verticalAlign = 'top';
  document.body.append(i);
}
Object.assign(window, { pronto: true });
