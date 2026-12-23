//! O que o Pingo apronta quando "Brincar" está ligado, e quando.
//!
//! Aqui só se decide. Quem lê o mouse e mexe nas janelas de verdade é `maos`, pelo que
//! está em `Computador`; nos testes entra um computador de mentira no lugar.

use std::f64::consts::TAU;

use super::estado::{Acaso, Modo, Mundo, Pingo, mao_ate_os_pes};
use super::fichas::Lado;
use super::piadas::{self, Piadas, sortear};

/// Em pixels da tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retangulo {
    pub esquerda: i32,
    pub topo: i32,
    pub direita: i32,
    pub base: i32,
}

impl Retangulo {
    pub fn contem(&self, x: f64, y: f64) -> bool {
        x >= self.esquerda as f64 && x < self.direita as f64 && y >= self.topo as f64 && y < self.base as f64
    }
}

/// Uma janela aberta, vista de fora. Nada do que está escrito nela é lido.
#[derive(Clone, Copy, Debug)]
pub struct Vista {
    pub id: isize,
    /// O que o Windows considera a janela, com as bordas invisíveis.
    pub inteira: Retangulo,
    /// Só a parte que se vê.
    pub visivel: Retangulo,
    /// É uma janela comum, em que o Pingo pode mexer.
    pub comum: bool,
}

/// Como está agora a janela que o Pingo pegou.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Agora {
    Livre(Retangulo),
    /// O programa dela parou de responder.
    Travada(Retangulo),
    /// Minimizada ou maximizada.
    Guardada,
    /// Fechada, ou sendo levada pelo usuário neste momento.
    Fora,
}

/// O que as brincadeiras precisam saber do computador e fazer nele.
pub trait Computador {
    fn mouse(&self) -> (i32, i32);
    /// Falso se o Windows não deixou.
    fn levar_mouse(&mut self, x: i32, y: i32) -> bool;
    /// Jogos e vídeos escondem o ponteiro.
    fn ponteiro_visivel(&self) -> bool;
    fn botao_apertado(&self) -> bool;
    /// Segundos desde a última vez em que o mouse ou o teclado foi usado.
    fn ocioso(&self) -> f64;
    /// Muda a cada uso do mouse ou do teclado.
    fn ultimo_uso(&self) -> u32;
    /// Jogo, vídeo em tela cheia ou apresentação em algum monitor, ou a tela bloqueada.
    fn ocupado(&self) -> bool;
    /// As janelas visíveis que não são do Pingo, da mais da frente para a de trás.
    fn janelas(&self) -> Vec<Vista>;
    fn janela(&self, id: isize) -> Agora;
    fn levar_janela(&mut self, id: isize, x: i32, y: i32);
    /// Mostra o balão e diz por quantos segundos ele fica.
    fn dizer(&mut self, texto: &str) -> f64;
    fn calar(&mut self);
}

/// Segundos entre uma brincadeira e outra.
const INTERVALO: (f64, f64) = (180.0, 540.0);
/// O mesmo para a primeira, ao abrir o programa.
const PRIMEIRO_INTERVALO: (f64, f64) = (60.0, 180.0);
/// E depois de desistir no caminho.
const NOVA_TENTATIVA: (f64, f64) = (60.0, 120.0);
/// Chegada a hora, de quanto em quanto tempo ele vê se já pode.
const CONFERENCIA: f64 = 1.0;
/// Quantas conferências ele espera pela brincadeira sorteada antes de contar uma piada.
const PACIENCIA: u32 = 45;
/// Segundos sem mouse nem teclado para poder começar.
const SOSSEGO: f64 = 3.0;
/// Depois disto não há ninguém olhando.
const AUSENTE: f64 = 180.0;
/// Segundos sem mouse nem teclado, já a caminho, para poder agarrar.
const SOSSEGO_PERTO: f64 = 1.0;

/// Até onde ele corre, para o lado, atrás de uma brincadeira.
const ALCANCE: f64 = 650.0;
/// Até que altura ele pula.
const PULO: f64 = 700.0;
/// O menor pulo que vale a pena.
const PULO_MINIMO: f64 = 20.0;

/// Segundos segurando o ponteiro ou a janela.
const PUXAO: f64 = 3.0;
/// Quantas vezes ele faz força nesse tempo.
const TRANCOS: f64 = 3.0;
/// Quantos pixels o ponteiro desce no total.
const PESO_NO_PONTEIRO: f64 = 34.0;
/// E quantos a janela anda, em qualquer escala.
const PESO_NA_JANELA: f64 = 10.0;
/// Segundos para a janela voltar ao lugar.
const VOLTA: f64 = 0.35;

/// Da frente do corpo, de lado, até o meio dos pés.
const FRENTE: f64 = 42.0;

/// O mouse andando mais rápido que isto (pixels em um piscar de olhos) solta o Pingo.
const FIRME: f64 = 40.0;
/// Esse piscar de olhos, em segundos.
const MEMORIA: f64 = 0.12;
/// Devagar ele vai junto, mas só até esta distância.
const PASSEIO_MAXIMO: f64 = 160.0;
/// O ponteiro só pode sair isto do lugar enquanto o Pingo vai até ele.
const TOLERANCIA: f64 = 24.0;

/// Segundos que cada parte pode durar antes de ele desistir.
const LIMITE_CAMINHO: f64 = 12.0;
const LIMITE_PULO: f64 = 3.0;
const LIMITE_COMENTARIO: f64 = 20.0;
/// Uma janela minimizada no meio da brincadeira é devolvida se reaparecer até aqui.
const LIMITE_GUARDADA: f64 = 600.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tipo {
    Oi,
    Piada,
    Ponteiro,
    Janela,
}

/// Uma janela fora do lugar por culpa do Pingo.
#[derive(Clone, Debug)]
struct Emprestada {
    id: isize,
    original: Retangulo,
    /// Cantos em que ele já pediu para o Windows deixar a janela.
    pedidos: Vec<(i32, i32)>,
}

impl Emprestada {
    fn nova(vista: &Vista) -> Emprestada {
        let original = vista.inteira;
        Emprestada { id: vista.id, original, pedidos: vec![(original.esquerda, original.topo)] }
    }

    /// Outra pessoa a moveu ou mudou o tamanho dela.
    fn mexida(&self, agora: &Retangulo) -> bool {
        // Programas antigos em telas com escala arredondam as posições.
        let perto = |a: i32, b: i32| (a - b).abs() <= 2;
        let tamanho = |r: &Retangulo| (r.direita - r.esquerda, r.base - r.topo);
        let (a, b) = (tamanho(agora), tamanho(&self.original));
        !perto(a.0, b.0)
            || !perto(a.1, b.1)
            || !self.pedidos.iter().any(|p| perto(p.0, agora.esquerda) && perto(p.1, agora.topo))
    }

    fn levar(&mut self, dx: i32, dy: i32, pc: &mut impl Computador) {
        let canto = (self.original.esquerda + dx, self.original.topo + dy);
        if self.pedidos.last() != Some(&canto) {
            self.pedidos.push(canto);
            pc.levar_janela(self.id, canto.0, canto.1);
        }
    }

    fn fora_do_lugar(&self) -> bool {
        self.pedidos.last() != self.pedidos.first()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Jeito {
    /// Pula e puxa para baixo com o peso do corpo.
    Pendurado,
    /// Empurra andando para este lado.
    Empurrando(Lado),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fase {
    Indo,
    Pulando,
    Puxando,
    /// A janela está voltando ao lugar; guarda de onde ela saiu.
    Devolvendo {
        de: (i32, i32),
    },
    Comentando,
}

struct Brincadeira {
    /// `None` é o ponteiro do mouse.
    janela: Option<Emprestada>,
    jeito: Jeito,
    /// Onde a mão pega, e onde pegou no começo.
    pega: (f64, f64),
    origem: (f64, f64),
    fase: Fase,
    /// Segundos nesta fase.
    passou: f64,
    vigia: Vigia,
    /// O que ele diz no fim, e se o usuário se soltar.
    comentario: Option<&'static str>,
    ao_soltar: &'static str,
    /// Chegou a segurar alguma coisa.
    pegou: bool,
}

/// Percebe o que o usuário faz com o mouse e o teclado durante a brincadeira.
struct Vigia {
    mouse: (i32, i32),
    uso: u32,
    /// Quanto o mouse andou no último piscar de olhos.
    forca: f64,
    teclas: f64,
    conferencia: f64,
}

struct Notou {
    /// Quanto o usuário andou com o mouse desde a última olhada.
    andou: (i32, i32),
    firme: bool,
    /// Clicou, digitou, ou abriu algo em tela cheia.
    ocupado: bool,
}

impl Vigia {
    fn novo(pc: &impl Computador) -> Vigia {
        Vigia { mouse: pc.mouse(), uso: pc.ultimo_uso(), forca: 0.0, teclas: 0.0, conferencia: 0.0 }
    }

    fn olhar(&mut self, dt: f64, escala: f64, pc: &impl Computador) -> Notou {
        let (mouse, uso) = (pc.mouse(), pc.ultimo_uso());
        let andou = (mouse.0 - self.mouse.0, mouse.1 - self.mouse.1);
        self.forca = self.forca * (-dt / MEMORIA).exp() + f64::hypot(andou.0 as f64, andou.1 as f64);
        // Uso sem o mouse andar é tecla. Um toque só pode ser o mouse tremendo na mesa.
        self.teclas = (self.teclas - 2.0 * dt).max(0.0);
        if uso != self.uso && andou == (0, 0) {
            self.teclas += 1.0;
        }
        (self.mouse, self.uso) = (mouse, uso);
        self.conferencia += dt;
        let tela_cheia = self.conferencia >= CONFERENCIA && {
            self.conferencia = 0.0;
            pc.ocupado()
        };
        Notou {
            andou,
            firme: self.forca > FIRME * escala.clamp(0.75, 2.0),
            ocupado: pc.botao_apertado() || self.teclas > 1.5 || tela_cheia,
        }
    }
}

pub struct Brincadeiras {
    ligada: bool,
    /// Segundos até a próxima brincadeira ou a próxima conferência.
    falta: f64,
    paciencia: u32,
    proxima: Tipo,
    /// As que ainda não saíram nesta rodada.
    saco: Vec<Tipo>,
    piadas: Piadas,
    atual: Option<Brincadeira>,
    acaso: Acaso,
}

impl Brincadeiras {
    pub fn nova(ligada: bool, semente: u64) -> Brincadeiras {
        let mut nova = Brincadeiras {
            ligada,
            falta: 0.0,
            paciencia: 0,
            proxima: Tipo::Piada,
            saco: Vec::new(),
            piadas: Piadas::default(),
            atual: None,
            acaso: Acaso(semente | 1),
        };
        nova.agendar(PRIMEIRO_INTERVALO);
        nova
    }

    pub fn ligar(&mut self, ligada: bool, pingo: &mut Pingo, pc: &mut impl Computador) {
        self.parar(pingo, pc);
        if ligada && !self.ligada {
            // Avisa logo que está valendo e como se soltar.
            (self.proxima, self.falta) = (Tipo::Oi, 0.0);
        }
        self.ligada = ligada;
    }

    /// Para na hora, com tudo de volta no lugar.
    pub fn parar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) {
        pc.calar();
        let Some(mut atual) = self.atual.take() else { return };
        pingo.largar();
        if let Some(janela) = &mut atual.janela
            && let Agora::Livre(agora) | Agora::Travada(agora) = pc.janela(janela.id)
            && !janela.mexida(&agora)
        {
            janela.levar(0, 0, pc);
        }
        self.agendar(INTERVALO);
    }

    pub fn tique(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) {
        if let Some(mut atual) = self.atual.take() {
            if atual.tique(dt, pingo, pc) {
                self.atual = Some(atual);
            } else {
                // Desistir no caminho não conta como brincadeira.
                self.agendar(if atual.pegou { INTERVALO } else { NOVA_TENTATIVA });
            }
            return;
        }
        if !self.ligada {
            return;
        }
        self.falta -= dt;
        if self.falta > 0.0 {
            return;
        }
        self.falta = CONFERENCIA;
        let sossegado = (SOSSEGO..AUSENTE).contains(&pc.ocioso()) && !pc.botao_apertado();
        if !sossegado || !(pingo.livre() || pingo.sentado()) || pc.ocupado() {
            return;
        }
        self.comecar(pingo, pc);
    }

    fn comecar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) {
        let sair_do_lugar = matches!(self.proxima, Tipo::Ponteiro | Tipo::Janela);
        // Quem pediu para ele ficar parado, ou no cantinho, só ouve as piadas.
        if sair_do_lugar && pingo.modo() == Modo::Passear && self.paciencia > 0 {
            self.paciencia -= 1;
            let nova = match self.proxima {
                _ if !pingo.livre() => None,
                Tipo::Ponteiro => ir_ao_ponteiro(pingo, pc),
                _ => ir_a_uma_janela(pingo, pc),
            };
            // Se ainda não dá, tenta de novo na próxima conferência.
            if let Some(mut nova) = nova {
                let frases = if nova.janela.is_some() { &piadas::JANELA[..] } else { &piadas::PONTEIRO };
                nova.comentario = Some(frases[sortear(frases, &mut self.acaso)]);
                nova.ao_soltar = piadas::SOLTOU[sortear(&piadas::SOLTOU, &mut self.acaso)];
                pingo.correr_ate(nova.pes(pingo.mundo().escala));
                self.atual = Some(nova);
            }
            return;
        }
        let oi = self.proxima == Tipo::Oi;
        let texto = if oi { piadas::OI } else { self.piadas.proxima(&mut self.acaso) };
        pingo.ficar_quieto(pc.dizer(texto));
        self.agendar(if oi { PRIMEIRO_INTERVALO } else { INTERVALO });
    }

    fn agendar(&mut self, (min, max): (f64, f64)) {
        self.falta = self.acaso.entre(min, max);
        self.paciencia = PACIENCIA;
        if self.saco.is_empty() {
            self.saco = vec![Tipo::Piada, Tipo::Ponteiro, Tipo::Janela];
        }
        let i = sortear(&self.saco, &mut self.acaso);
        self.proxima = self.saco.swap_remove(i);
    }
}

impl Brincadeira {
    fn nova(janela: Option<Emprestada>, jeito: Jeito, pega: (f64, f64), pc: &impl Computador) -> Brincadeira {
        Brincadeira {
            janela,
            jeito,
            pega,
            origem: pega,
            fase: Fase::Indo,
            passou: 0.0,
            vigia: Vigia::novo(pc),
            comentario: None,
            ao_soltar: piadas::SOLTOU[0],
            pegou: false,
        }
    }

    /// Falso quando a brincadeira acaba.
    fn tique(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        self.passou += dt;
        match self.fase {
            Fase::Devolvendo { de } => return self.devolver(de, pc),
            Fase::Comentando => return self.comentar(pingo, pc),
            _ => {}
        }
        let escala = pingo.mundo().escala;
        let notou = self.vigia.olhar(dt, escala, pc);
        if notou.ocupado || !pingo.brincando() || self.janela_saiu_do_controle(pc) {
            return self.desistir(pingo, pc);
        }
        if self.fase == Fase::Puxando {
            if notou.firme {
                return self.soltar(pingo, pc);
            }
            return self.puxar(notou.andou, pingo, pc);
        }
        let fugiu = self.janela.is_none() && {
            let (x, y) = pc.mouse();
            f64::hypot(x as f64 - self.pega.0, y as f64 - self.pega.1) > TOLERANCIA * escala
        };
        let limite = if self.fase == Fase::Indo { LIMITE_CAMINHO } else { LIMITE_PULO };
        if fugiu || notou.firme || self.passou > limite {
            return self.desistir(pingo, pc);
        }
        match self.fase {
            Fase::Indo if pingo.chegou() && pc.ocioso() >= SOSSEGO_PERTO => {
                let mouse = (self.vigia.mouse.0 as f64, self.vigia.mouse.1 as f64);
                if self.janela.is_none() && self.pega != mouse {
                    // O ponteiro saiu um pouquinho do lugar: ajeita-se embaixo dele.
                    self.pega = mouse;
                    pingo.correr_ate(self.pes(escala));
                    return true;
                }
                match self.jeito {
                    Jeito::Pendurado => {
                        pingo.pular_ate(self.pega.1);
                        self.mudar(Fase::Pulando);
                    }
                    Jeito::Empurrando(_) => self.agarrar(),
                }
            }
            Fase::Pulando if pingo.pendurado() => self.agarrar(),
            _ => {}
        }
        true
    }

    /// Onde os pés precisam estar para a mão alcançar.
    fn pes(&self, escala: f64) -> f64 {
        match self.jeito {
            Jeito::Pendurado => self.pega.0 + mao_ate_os_pes().0 * escala,
            Jeito::Empurrando(_) => self.pega.0,
        }
    }

    fn agarrar(&mut self) {
        if self.janela.is_none() {
            // Onde o ponteiro está agora, para ele não dar um salto.
            self.pega = (self.vigia.mouse.0 as f64, self.vigia.mouse.1 as f64);
        }
        self.origem = self.pega;
        self.pegou = true;
        self.mudar(Fase::Puxando);
    }

    fn mudar(&mut self, fase: Fase) {
        self.fase = fase;
        self.passou = 0.0;
    }

    fn puxar(&mut self, andou: (i32, i32), pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        if self.passou >= PUXAO {
            return self.acabar(pingo, pc);
        }
        let escala = pingo.mundo().escala;
        let quanto = esforco(self.passou / PUXAO);
        let Some(janela) = &mut self.janela else {
            // O usuário continua mandando: o que ele anda se soma ao peso do Pingo.
            self.pega.0 += andou.0 as f64;
            self.pega.1 += andou.1 as f64;
            let longe = f64::hypot(self.pega.0 - self.origem.0, self.pega.1 - self.origem.1);
            if longe > PASSEIO_MAXIMO * escala {
                return self.soltar(pingo, pc);
            }
            let x = self.pega.0 + 4.0 * escala * (self.passou * TAU / 1.4).sin();
            let y = self.pega.1 + PESO_NO_PONTEIRO * escala * quanto;
            let onde = (x.round() as i32, y.round() as i32);
            if !ao_alcance(x, y, pingo.mundo())
                || (onde != self.vigia.mouse && !pc.levar_mouse(onde.0, onde.1))
            {
                return self.acabar(pingo, pc);
            }
            // O próximo movimento do usuário conta a partir daqui.
            self.vigia.mouse = onde;
            pingo.segurar(onde.0 as f64, onde.1 as f64);
            return true;
        };
        let anda = (PESO_NA_JANELA * quanto).round();
        match self.jeito {
            Jeito::Pendurado => {
                janela.levar(0, anda as i32, pc);
                pingo.segurar(self.pega.0, self.pega.1 + anda);
            }
            Jeito::Empurrando(lado) => {
                let anda = if lado == Lado::Dir { anda } else { -anda };
                janela.levar(anda as i32, 0, pc);
                pingo.empurrar(lado, self.pega.0 + anda);
            }
        }
        true
    }

    /// Alguém fechou, moveu, minimizou ou travou a janela dele.
    fn janela_saiu_do_controle(&self, pc: &impl Computador) -> bool {
        self.janela.as_ref().is_some_and(|janela| match pc.janela(janela.id) {
            Agora::Livre(agora) => janela.mexida(&agora),
            _ => true,
        })
    }

    /// O usuário se soltou.
    fn soltar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        self.comentario = Some(self.ao_soltar);
        self.acabar(pingo, pc)
    }

    /// Larga tudo sem comentar, porque o usuário está ocupado.
    fn desistir(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        self.comentario = None;
        self.acabar(pingo, pc)
    }

    fn acabar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        pingo.largar();
        match &self.janela {
            Some(janela) if janela.fora_do_lugar() => {
                let (x, y) = janela.pedidos[janela.pedidos.len() - 1];
                let de = (x - janela.original.esquerda, y - janela.original.topo);
                self.mudar(Fase::Devolvendo { de });
                self.devolver(de, pc)
            }
            _ => {
                self.mudar(Fase::Comentando);
                self.comentario.is_some()
            }
        }
    }

    fn devolver(&mut self, de: (i32, i32), pc: &mut impl Computador) -> bool {
        let Some(janela) = &mut self.janela else { return false };
        let voltou = match pc.janela(janela.id) {
            Agora::Livre(agora) if janela.mexida(&agora) => true,
            // No meio de um clique a janela não pode sair de baixo do mouse.
            Agora::Livre(_) if pc.botao_apertado() => return true,
            Agora::Livre(_) => {
                let resta = 1.0 - suave(self.passou / VOLTA);
                let parte = |d: i32| (d as f64 * resta).round() as i32;
                janela.levar(parte(de.0), parte(de.1), pc);
                self.passou >= VOLTA
            }
            Agora::Travada(agora) => {
                // O pedido fica na fila e vale quando o programa voltar a responder.
                if !janela.mexida(&agora) {
                    janela.levar(0, 0, pc);
                }
                true
            }
            Agora::Guardada => self.passou > LIMITE_GUARDADA,
            Agora::Fora => true,
        };
        if !voltou {
            return true;
        }
        self.mudar(Fase::Comentando);
        self.comentario.is_some()
    }

    fn comentar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        if pc.botao_apertado() || self.passou > LIMITE_COMENTARIO {
            return false;
        }
        // Se caiu de mau jeito, primeiro ele se refaz do tombo.
        if !pingo.livre() {
            return true;
        }
        if let Some(texto) = self.comentario {
            pingo.ficar_quieto(pc.dizer(texto));
        }
        false
    }
}

/// A mão chega neste ponto pulando do chão?
fn ao_alcance(x: f64, y: f64, mundo: &Mundo) -> bool {
    let pes = y + mao_ate_os_pes().1 * mundo.escala;
    let pulo = mundo.chao - pes;
    x >= mundo.esquerda && x < mundo.direita && y >= mundo.topo && (0.0..=PULO * mundo.escala).contains(&pulo)
}

/// Os pés cabem em `x`, e não é longe demais para ir?
fn da_para_ir(x: f64, pingo: &Pingo) -> bool {
    let (min, max) = pingo.alcance();
    (min..=max).contains(&x) && (x - pingo.cena().x).abs() <= ALCANCE * pingo.mundo().escala
}

fn ir_ao_ponteiro(pingo: &Pingo, pc: &impl Computador) -> Option<Brincadeira> {
    let mundo = pingo.mundo();
    let (x, y) = (pc.mouse().0 as f64, pc.mouse().1 as f64);
    let pes = x + mao_ate_os_pes().0 * mundo.escala;
    let folga = (PULO_MINIMO + PESO_NO_PONTEIRO) * mundo.escala;
    let da = pc.ponteiro_visivel()
        && ao_alcance(x, y, mundo)
        && ao_alcance(x, y + folga, mundo)
        && da_para_ir(pes, pingo);
    da.then(|| Brincadeira::nova(None, Jeito::Pendurado, (x, y), pc))
}

fn ir_a_uma_janela(pingo: &Pingo, pc: &impl Computador) -> Option<Brincadeira> {
    let (vista, jeito, pega) = escolher_janela(&pc.janelas(), pingo)?;
    Some(Brincadeira::nova(Some(Emprestada::nova(&vista)), jeito, pega, pc))
}

/// A janela mais perto que ele consegue empurrar de lado ou puxar por baixo.
fn escolher_janela(janelas: &[Vista], pingo: &Pingo) -> Option<(Vista, Jeito, (f64, f64))> {
    let mundo = pingo.mundo();
    let (e, aqui) = (mundo.escala, pingo.cena().x);
    let mut melhor: Option<(f64, Vista, Jeito, (f64, f64))> = None;
    for (i, vista) in janelas.iter().enumerate().filter(|(_, v)| v.comum) {
        let r = &vista.visivel;
        let a_vista = |x: f64, y: f64| {
            r.contem(x, y) && y < mundo.chao && !janelas[..i].iter().any(|j| j.visivel.contem(x, y))
        };
        let mut opcoes = Vec::new();
        // De lado, a borda precisa passar na frente do corpo dele.
        let peito = mundo.chao - 65.0 * e;
        for (lado, borda, dentro) in
            [(Lado::Dir, r.esquerda as f64, 3.0), (Lado::Esq, r.direita as f64, -4.0)]
        {
            let pes = if lado == Lado::Dir { borda - FRENTE * e } else { borda + FRENTE * e };
            let alta = a_vista(borda + dentro, peito) && a_vista(borda + dentro, peito - 45.0 * e);
            if alta && da_para_ir(pes, pingo) {
                opcoes.push((pes, Jeito::Empurrando(lado), (pes.round(), peito)));
            }
        }
        // Por baixo, ele se pendura na borda no ponto mais perto dele.
        // A mão passa um pouco da borda, para segurar nela.
        let (dx, base) = (mao_ate_os_pes().0 * e, r.base as f64 - 4.0 * e);
        let (min, max) = (r.esquerda as f64 + 40.0 * e, r.direita as f64 - 40.0 * e);
        if min < max {
            let (chao_min, chao_max) = pingo.alcance();
            let mao = (aqui.clamp(chao_min, chao_max) - dx).clamp(min, max);
            let cabe = ao_alcance(mao, base, mundo) && ao_alcance(mao, base + PULO_MINIMO * e, mundo);
            if cabe && a_vista(mao, base) && da_para_ir(mao + dx, pingo) {
                opcoes.push((mao + dx, Jeito::Pendurado, (mao, base)));
            }
        }
        for (pes, jeito, pega) in opcoes {
            let longe = (pes - aqui).abs();
            if melhor.as_ref().is_none_or(|m| longe < m.0) {
                melhor = Some((longe, *vista, jeito, pega));
            }
        }
    }
    melhor.map(|(_, vista, jeito, pega)| (vista, jeito, pega))
}

fn suave(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// De 0 a 1 aos trancos: em cada um ele ganha terreno e perde um pouco.
fn esforco(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0) * TRANCOS;
    let (tranco, resto) = (t.floor().min(TRANCOS - 1.0), t - t.floor().min(TRANCOS - 1.0));
    let ganho = suave(resto / 0.55) * 1.35 - suave((resto - 0.6) / 0.4) * 0.35;
    ((tranco + ganho) / TRANCOS).min(1.0)
}

#[cfg(test)]
mod testes {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const MUNDO: Mundo = Mundo {
        esquerda: 0.0,
        direita: 1920.0,
        topo: 0.0,
        chao: 1032.0,
        fundo: 1080.0,
        pode_sentar: true,
        escala: 1.0,
    };
    /// Uma janela solta no meio da tela, com a borda de baixo ao alcance de um pulo.
    const SOLTA: Retangulo = Retangulo { esquerda: 500, topo: 200, direita: 1300, base: 700 };

    struct Falso {
        mouse: (i32, i32),
        visivel: bool,
        botao: bool,
        ocupado: bool,
        relogio: f64,
        uso: f64,
        janelas: Vec<Vista>,
        agora: Option<Agora>,
        falas: Vec<String>,
        falando: bool,
        movimentos: usize,
        /// O usuário anda isto com o mouse a cada quadro.
        empurrao: (i32, i32),
    }

    impl Computador for Falso {
        fn mouse(&self) -> (i32, i32) {
            self.mouse
        }
        fn levar_mouse(&mut self, x: i32, y: i32) -> bool {
            self.mouse = (x, y);
            self.movimentos += 1;
            true
        }
        fn ponteiro_visivel(&self) -> bool {
            self.visivel
        }
        fn botao_apertado(&self) -> bool {
            self.botao
        }
        fn ocioso(&self) -> f64 {
            self.relogio - self.uso
        }
        fn ultimo_uso(&self) -> u32 {
            (self.uso * 1000.0) as u32
        }
        fn ocupado(&self) -> bool {
            self.ocupado
        }
        fn janelas(&self) -> Vec<Vista> {
            self.janelas.clone()
        }
        fn janela(&self, id: isize) -> Agora {
            let achada = self.janelas.iter().find(|j| j.id == id);
            self.agora.or(achada.map(|j| Agora::Livre(j.inteira))).unwrap_or(Agora::Fora)
        }
        fn levar_janela(&mut self, id: isize, x: i32, y: i32) {
            self.movimentos += 1;
            let j = self.janelas.iter_mut().find(|j| j.id == id).unwrap();
            j.inteira = em(j.inteira, x, y);
            j.visivel = j.inteira;
        }
        fn dizer(&mut self, texto: &str) -> f64 {
            self.falas.push(texto.into());
            self.falando = true;
            4.0
        }
        fn calar(&mut self) {
            self.falando = false;
        }
    }

    fn em(r: Retangulo, x: i32, y: i32) -> Retangulo {
        Retangulo { esquerda: x, topo: y, direita: x + r.direita - r.esquerda, base: y + r.base - r.topo }
    }

    fn vista(id: isize, r: Retangulo) -> Vista {
        Vista { id, inteira: r, visivel: r, comum: true }
    }

    struct Cenario {
        b: Brincadeiras,
        p: Pingo,
        pc: Falso,
    }

    impl Cenario {
        /// Pingo em pé no chão, ninguém usando o computador, e a hora de brincar chegou.
        fn novo(tipo: Tipo) -> Cenario {
            let mut p = Pingo::novo(vec![MUNDO], Modo::Passear, 3);
            while !p.livre() {
                p.tique(DT);
            }
            let mut b = Brincadeiras::nova(true, 9);
            (b.proxima, b.falta) = (tipo, 0.0);
            let x = p.cena().x as i32;
            let pc = Falso {
                mouse: (x.clamp(300, 1600) + 150, 600),
                visivel: true,
                botao: false,
                ocupado: false,
                relogio: 100.0,
                uso: 90.0,
                janelas: vec![],
                agora: None,
                falas: vec![],
                falando: false,
                movimentos: 0,
                empurrao: (0, 0),
            };
            Cenario { b, p, pc }
        }

        fn com_janela(r: Retangulo) -> Cenario {
            let mut c = Cenario::novo(Tipo::Janela);
            c.pc.janelas.push(vista(1, r));
            c
        }

        fn passo(&mut self, dt: f64) {
            self.pc.relogio += dt;
            if self.pc.empurrao != (0, 0) {
                self.pc.mouse.0 += self.pc.empurrao.0;
                self.pc.mouse.1 += self.pc.empurrao.1;
                self.pc.uso = self.pc.relogio;
            }
            self.p.tique(dt);
            self.b.tique(dt, &mut self.p, &mut self.pc);
        }

        fn segundos(&mut self, s: f64) {
            for _ in 0..(s / DT) as usize {
                self.passo(DT);
            }
        }

        fn fase(&self) -> Option<Fase> {
            self.b.atual.as_ref().map(|a| a.fase)
        }

        fn ate(&mut self, o_que: &str, chegou: impl Fn(&Cenario) -> bool) {
            for _ in 0..60 * 60 {
                if chegou(self) {
                    return;
                }
                self.passo(DT);
            }
            panic!("nunca aconteceu: {o_que}; fase {:?}, {:?}", self.fase(), self.p.cena());
        }

        fn ate_puxar(&mut self) {
            self.ate("puxar", |c| c.fase() == Some(Fase::Puxando));
        }

        fn onde(&self) -> Retangulo {
            self.pc.janelas.last().unwrap().inteira
        }
    }

    #[test]
    fn desligado_nao_faz_nada() {
        let mut c = Cenario::novo(Tipo::Ponteiro);
        c.b.ligada = false;
        c.segundos(600.0);
        assert!(c.pc.falas.is_empty() && c.pc.movimentos == 0 && !c.p.brincando());
    }

    #[test]
    fn so_comeca_com_o_computador_sossegado() {
        type Muda = fn(&mut Falso);
        let casos: [(&str, Muda); 6] = [
            ("usou agora", |pc| pc.uso = pc.relogio - 1.0),
            ("saiu de perto", |pc| pc.uso = pc.relogio - 1000.0),
            ("botão", |pc| pc.botao = true),
            ("jogo ou apresentação", |pc| pc.ocupado = true),
            ("ponteiro escondido", |pc| pc.visivel = false),
            ("ponteiro no chão", |pc| pc.mouse.1 = 1000),
        ];
        for (nome, muda) in casos {
            let mut c = Cenario::novo(Tipo::Ponteiro);
            muda(&mut c.pc);
            c.b.tique(DT, &mut c.p, &mut c.pc);
            assert!(!c.p.brincando() && c.pc.falas.is_empty(), "começou com {nome}");
        }
        let mut c = Cenario::novo(Tipo::Ponteiro);
        c.b.tique(DT, &mut c.p, &mut c.pc);
        assert!(c.p.brincando());
    }

    #[test]
    fn puxa_o_ponteiro_de_leve_e_devolve() {
        for fps in [30.0, 40.0, 60.0] {
            let mut c = Cenario::novo(Tipo::Ponteiro);
            let antes = c.pc.mouse;
            for _ in 0..(20.0 * fps) as usize {
                let mouse = c.pc.mouse;
                c.passo(1.0 / fps);
                let passo = (c.pc.mouse.0 - mouse.0).abs().max((c.pc.mouse.1 - mouse.1).abs());
                assert!(passo <= 5, "puxão brusco: {passo} pixels a {fps} FPS");
            }
            let desceu = c.pc.mouse.1 - antes.1;
            assert!((30..=36).contains(&desceu), "desceu {desceu}");
            assert!((c.pc.mouse.0 - antes.0).abs() <= 5);
            assert!(c.fase().is_none());
            assert_eq!(c.pc.falas.len(), 1);
            assert!(piadas::PONTEIRO.contains(&&*c.pc.falas[0]));
            let parado = c.pc.movimentos;
            c.segundos(60.0);
            assert_eq!(c.pc.movimentos, parado, "o intervalo é de minutos");
        }
    }

    #[test]
    fn movimento_firme_solta_na_hora() {
        for (dx, dy) in [(20, 0), (-20, 0), (0, -20), (12, 12)] {
            let mut c = Cenario::novo(Tipo::Ponteiro);
            c.ate_puxar();
            c.segundos(0.5);
            c.pc.empurrao = (dx, dy);
            c.segundos(0.1);
            assert!(!c.p.pendurado(), "ainda preso");
            let movimentos = c.pc.movimentos;
            c.segundos(1.0);
            assert_eq!(c.pc.movimentos, movimentos);
        }
    }

    #[test]
    fn movimento_fraco_leva_o_pingo_junto_mas_nao_para_sempre() {
        let mut c = Cenario::novo(Tipo::Ponteiro);
        c.ate_puxar();
        let (mouse, corpo) = (c.pc.mouse.0, c.p.cena().x);
        c.pc.empurrao = (2, 0);
        c.segundos(0.5);
        assert!(c.p.pendurado());
        assert!((c.pc.mouse.0 - mouse - 60).abs() <= 6, "o usuário continua mandando no ponteiro");
        assert!(c.p.cena().x > corpo + 40.0);
        c.segundos(1.0);
        assert!(!c.p.pendurado());
    }

    #[test]
    fn clique_ou_digitacao_interrompe() {
        let mut c = Cenario::novo(Tipo::Ponteiro);
        c.ate_puxar();
        c.pc.botao = true;
        c.passo(DT);
        assert!(!c.p.brincando());

        let mut c = Cenario::novo(Tipo::Ponteiro);
        c.ate_puxar();
        for _ in 0..2 {
            c.pc.uso = c.pc.relogio;
            c.segundos(0.08);
        }
        assert!(!c.p.brincando());
        c.segundos(20.0);
        assert!(c.pc.falas.is_empty(), "ocupado, o usuário não quer conversa");
    }

    #[test]
    fn desiste_se_o_ponteiro_vai_embora_no_caminho() {
        let mut c = Cenario::novo(Tipo::Ponteiro);
        c.passo(DT);
        assert!(c.p.brincando());
        c.pc.mouse.0 += 200;
        c.passo(DT);
        assert!(!c.p.brincando() && c.pc.movimentos == 0);
    }

    #[test]
    fn leva_a_janela_poucos_pixels_e_devolve() {
        let encostada = Retangulo { base: 1032, ..SOLTA };
        for (r, vertical) in [(SOLTA, true), (encostada, false)] {
            let mut c = Cenario::com_janela(r);
            c.ate_puxar();
            let mut maior = 0;
            while c.fase() == Some(Fase::Puxando) {
                c.passo(DT);
                let agora = c.onde();
                let (dx, dy) = ((agora.esquerda - r.esquerda).abs(), agora.topo - r.topo);
                assert_eq!(if vertical { dx } else { dy }, 0);
                assert_eq!((agora.direita - agora.esquerda, agora.base - agora.topo), (800, r.base - r.topo));
                maior = maior.max(dx + dy);
            }
            assert_eq!(maior, 10);
            c.segundos(1.0);
            assert_eq!(c.onde(), r, "não voltou ao lugar");
            c.segundos(20.0);
            assert!(piadas::JANELA.contains(&&*c.pc.falas[0]));
            assert_eq!(c.onde(), r);
        }
    }

    #[test]
    fn nao_devolve_a_janela_que_o_usuario_moveu() {
        let mut c = Cenario::com_janela(SOLTA);
        c.ate_puxar();
        c.segundos(1.5);
        // Clicou: solta, mas não tira a janela de baixo do mouse.
        c.pc.botao = true;
        c.segundos(0.5);
        assert!(!c.p.brincando());
        let deslocada = c.onde();
        assert_ne!(deslocada, SOLTA);
        let nova = em(SOLTA, 700, 260);
        c.pc.janelas[0].inteira = nova;
        c.pc.botao = false;
        c.segundos(20.0);
        assert_eq!(c.onde(), nova);

        // Se foi só um clique, ela volta.
        let mut c = Cenario::com_janela(SOLTA);
        c.ate_puxar();
        c.segundos(1.5);
        c.pc.botao = true;
        c.segundos(0.2);
        c.pc.botao = false;
        c.segundos(1.0);
        assert_eq!(c.onde(), SOLTA);
    }

    #[test]
    fn parar_no_meio_poe_tudo_no_lugar_na_hora() {
        for momento in [0.1, 0.9, 2.0, 2.9, 3.1] {
            let mut c = Cenario::com_janela(SOLTA);
            c.ate_puxar();
            c.segundos(momento);
            c.b.ligar(false, &mut c.p, &mut c.pc);
            assert_eq!(c.onde(), SOLTA, "parou em {momento}");
            assert!(!c.p.brincando() && c.b.atual.is_none() && !c.pc.falando);
            let movimentos = c.pc.movimentos;
            c.segundos(900.0);
            assert_eq!(c.pc.movimentos, movimentos);
        }
    }

    #[test]
    fn janela_que_trava_ou_some_nao_prende_o_pingo() {
        for agora in [Agora::Travada(SOLTA), Agora::Fora, Agora::Guardada] {
            let mut c = Cenario::com_janela(SOLTA);
            c.ate_puxar();
            c.segundos(1.0);
            c.pc.agora = Some(agora);
            c.passo(DT);
            assert!(!c.p.brincando(), "{agora:?}");
            if agora == Agora::Guardada {
                // Minimizada: volta ao lugar quando reaparecer.
                c.segundos(30.0);
                c.pc.agora = None;
                c.segundos(1.0);
            }
            if agora != Agora::Fora {
                assert_eq!(c.onde(), SOLTA, "{agora:?}");
            }
        }
    }

    #[test]
    fn nao_mexe_em_janela_incomum_coberta_ou_longe() {
        let c = Cenario::novo(Tipo::Janela);
        let escolhe = |janelas: &[Vista]| escolher_janela(janelas, &c.p).map(|(v, ..)| v.id);
        let boa = vista(1, SOLTA);
        assert_eq!(escolhe(&[boa]), Some(1));
        assert_eq!(escolhe(&[Vista { comum: false, ..boa }]), None);
        let tampa = Vista { comum: false, ..vista(2, em(SOLTA, 500, 250)) };
        assert_eq!(escolhe(&[tampa, boa]), None);
        assert_eq!(escolhe(&[boa, tampa]), Some(1));
        assert_eq!(escolhe(&[vista(1, em(SOLTA, 500, -480))]), None, "alta demais");
        assert_eq!(escolhe(&[vista(1, em(SOLTA, 2500, 200))]), None, "em outro monitor");
    }

    #[test]
    fn parado_ou_no_cantinho_so_conta_piadas() {
        for modo in [Modo::Parado, Modo::Cantinho] {
            for tipo in [Tipo::Ponteiro, Tipo::Janela] {
                let mut c = Cenario::com_janela(SOLTA);
                c.b.proxima = tipo;
                c.p.escolheu_modo(modo);
                c.b.tique(DT, &mut c.p, &mut c.pc);
                assert_eq!(c.pc.falas.len(), 1);
                assert!(!c.p.brincando());
            }
        }
    }

    #[test]
    fn sem_nada_ao_alcance_acaba_contando_uma_piada() {
        let mut c = Cenario::novo(Tipo::Janela);
        for _ in 0..200 {
            c.pc.uso = c.pc.relogio - 10.0;
            c.segundos(1.0);
        }
        assert_eq!(c.pc.falas.len(), 1);
    }

    #[test]
    fn ao_ligar_cumprimenta_e_depois_espera_minutos() {
        let mut c = Cenario::novo(Tipo::Piada);
        c.b = Brincadeiras::nova(false, 5);
        c.b.ligar(true, &mut c.p, &mut c.pc);
        c.segundos(2.0);
        assert_eq!(c.pc.falas, [piadas::OI]);
        c.pc.janelas.push(vista(1, SOLTA));
        let mut quando = vec![];
        for s in 0..4 * 3600 {
            c.pc.uso = c.pc.relogio - 10.0;
            let falas = c.pc.falas.len();
            c.segundos(1.0);
            if c.pc.falas.len() > falas {
                quando.push(s);
            }
        }
        // Umas 40 em quatro horas, e nunca menos de três minutos entre duas.
        assert!((20..=70).contains(&quando.len()), "{} em quatro horas", quando.len());
        assert!(quando.windows(2).all(|q| q[1] - q[0] >= 180));
        assert!(c.pc.movimentos > 0);
    }

    #[test]
    fn faz_forca_aos_trancos_sem_passar_do_limite() {
        let curva: Vec<f64> = (0..=1000).map(|i| esforco(i as f64 / 1000.0)).collect();
        assert!(curva[0].abs() < 1e-9 && (curva[1000] - 1.0).abs() < 1e-9);
        assert!(curva.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(curva.windows(2).any(|c| c[1] < c[0]), "ele deveria perder terreno às vezes");
        assert!(curva.windows(2).all(|c| (c[1] - c[0]).abs() < 0.01));
    }
}
