//! O comportamento do Pingo: o que ele está fazendo, onde está e o que faz em seguida.
//!
//! Aqui não há nada de Windows. A janela avisa o que aconteceu (`tique`, `levou_soco`...)
//! e pergunta o que desenhar (`cena`), por isso tudo pode ser testado sem tela.

use serde::{Deserialize, Serialize};

use super::fichas::{Anim, Lado};

mod atos;
mod brincando;
mod poleiro;

pub use atos::Papel;
use brincando::Passo;
pub use brincando::{mao_ate_os_pes, quadro_da_mao};
pub use poleiro::Borda;

/// O que ele faz quando ninguém mexe com ele.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Modo {
    #[default]
    Passear,
    /// Fica onde está, em pé ou sentado.
    Parado,
    /// Vai para o canto direito, perto do relógio, e fica lá.
    Cantinho,
}

/// Onde ele pode ficar, em pixels da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mundo {
    pub esquerda: f64,
    pub direita: f64,
    pub topo: f64,
    /// Linha onde ele pisa: a borda de cima da barra de tarefas.
    pub chao: f64,
    /// Fim do monitor, com a barra de tarefas.
    pub fundo: f64,
    /// Só senta se houver espaço para as pernas abaixo da borda.
    pub pode_sentar: bool,
    /// 1.0 em um monitor a 100%.
    pub escala: f64,
}

/// Por que ele deixa o passeio de lado por um tempo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pausa {
    #[default]
    Nenhuma,
    /// Está falando em um balão: fica onde está, para dar para clicar.
    Conversa,
    /// Descansa junto com a pessoa, sentado.
    Descanso,
}

/// O que a janela deve desenhar: o ponto entre os pés fica em (`x`, `y`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cena {
    pub anim: Anim,
    pub quadro: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Estado {
    Parado {
        resta: f64,
    },
    Andando {
        destino: f64,
    },
    Sentando,
    Sentado {
        resta: f64,
    },
    Levantando,
    Susto,
    Festa {
        ciclos: u32,
    },
    Arrastado,
    /// `de` é a altura da tela em que a queda começou.
    Caindo {
        velocidade: f64,
        de: f64,
    },
    /// No ar, a caminho de um monitor que não dá para alcançar andando.
    Pulando(Pulo),
    /// Bateu no chão; `voltas` é por quanto tempo vai ficar tonto. Com 0 ele só se levanta.
    Tombo {
        voltas: u32,
    },
    Tonto {
        voltas: u32,
    },
    Recuperando,
    /// Quem manda é `brincadeiras`.
    Brincando(Passo),
    /// Uma cena de `atos`. Toca até o fim e, se ainda resta tempo, recomeça.
    Ato {
        anim: Anim,
        resta: f64,
    },
    /// Sumindo em uma nuvem de fumaça ou, na volta, aparecendo.
    Puf {
        volta: bool,
        para: Option<(f64, f64)>,
    },
}

/// Um arco de um ponto a outro da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pulo {
    de: (f64, f64),
    para: (f64, f64),
    /// O quanto o arco se afasta da linha reta entre os dois pontos.
    arco: f64,
    passou: f64,
    duracao: f64,
}

/// Virada do corpo de um ângulo para outro, feita antes de começar a ação seguinte.
#[derive(Clone, Copy, Debug)]
struct Giro {
    de: f64,
    para: f64,
    passou: f64,
    duracao: f64,
}

/// Diferença de ângulo pequena demais para precisar de giro, em radianos.
const GIRO_MINIMO: f64 = 0.15;
const INTERVALO_ENTRE_SUSTOS: f64 = 6.0;
const GRAVIDADE: f64 = 2600.0;
/// Altura da queda, como parte da maior queda que cabe na tela. Abaixo disto ele pousa em pé;
/// acima, cai sentado e se levanta.
const QUEDA_TOMBO: f64 = 0.06;
/// Só daqui para cima ele fica tonto, com os passarinhos.
const QUEDA_TONTO: f64 = 0.7;
/// E daqui para cima, por mais tempo.
const QUEDA_MUITO_TONTO: f64 = 0.9;
/// Altura do Pingo em pé.
const ALTURA: f64 = 180.0;
/// Na queda baixa, o tombo para neste quadro, antes de os passarinhos aparecerem...
const TOMBO_SEM_PASSAROS: f64 = 17.0;
/// ...e o levantar começa neste, depois de eles irem embora.
const RECUPERAR_SEM_PASSAROS: f64 = 23.0;
/// Quanto a cabeça fica mais baixa com ele sentado.
const ALTURA_SENTADO: f64 = 23.0;
/// Quadros por segundo quando a posição muda na tela.
const FPS_MOVIMENTO: f64 = 60.0;
const CICLOS_FESTA: u32 = 2;
/// Folga entre os pés e a lateral da tela, para o corpo não sair dela.
const MARGEM: f64 = 60.0;
const CAMINHADA_MINIMA: f64 = 120.0;
/// A parte da tela, de cada lado, em que ele fica virado para o meio.
const PERTO_DA_BORDA: f64 = 1.0 / 3.0;
const CAMINHADA_MAXIMA: f64 = 700.0;
const CHANCE_DE_SENTAR: f64 = 0.35;
/// Chance de, em vez de passear por perto, ir para outro monitor.
const CHANCE_DE_VIAJAR: f64 = 0.25;
/// Dois monitores ainda são vizinhos com este espaço entre eles (uma barra de tarefas, por exemplo).
const VAO_ENTRE_TELAS: f64 = 130.0;
/// O quanto ele sobe acima do mais alto dos dois chãos ao pular de um monitor para outro.
const ALTURA_DO_PULO: f64 = 90.0;

pub struct Pingo {
    estado: Estado,
    modo: Modo,
    pausa: Pausa,
    lado: Lado,
    /// Quadro da animação; a parte quebrada é o tempo já passado dentro dele.
    quadro: f64,
    giro: Option<Giro>,
    /// Para onde o corpo aponta agora, em radianos.
    angulo: f64,
    x: f64,
    y: f64,
    /// Do mouse até (`x`, `y`), desde que o botão foi apertado.
    pega: (f64, f64),
    /// O monitor em que ele está.
    mundo: Mundo,
    /// Todos os monitores, com o principal primeiro.
    telas: Vec<Mundo>,
    /// Os que têm um vídeo ou jogo em tela cheia, onde ele não vai passear.
    ocupadas: Vec<Mundo>,
    /// O monitor para onde está indo a pé.
    viagem: Option<Mundo>,
    /// A janela em que ele pode sentar agora.
    borda: Option<Borda>,
    /// A caminho dela: em que ponto vai sentar, contado da esquerda da janela.
    subida: Option<f64>,
    /// Está nela, ou no pulo até ela, neste ponto.
    apoio: Option<f64>,
    /// Brincar está ligado: sobe nas janelas em qualquer modo.
    travesso: bool,
    /// Quanto a janela em que está andou no último instante, em pixels.
    sacudida: f64,
    /// Foi derrubado de uma janela e está caindo.
    derrubado: bool,
    /// Já caiu, e ainda não reclamou.
    ofendido: bool,
    /// Para onde volta depois de brincar, no modo parado.
    casa: Option<f64>,
    /// Segundos que faltam para ele poder se assustar de novo.
    calma: f64,
    papel: Papel,
    /// O ato que começa assim que ele acabar de sentar ou de levantar.
    depois: Option<(Anim, f64)>,
    novo_ato: Option<Anim>,
    /// Os gestos que ele já fez nesta rodada.
    feitos: Vec<Anim>,
    /// Segundos que faltam do passeio entre um trabalho e outro.
    esticar: f64,
    /// Segundos que faltam para fechar o bico.
    falando: f64,
    /// Socos que ele levou há pouco e ainda não perdoou.
    golpes: f64,
    acaso: Acaso,
}

impl Pingo {
    /// Começa caindo do alto da primeira tela. Precisa haver pelo menos uma.
    pub fn novo(telas: Vec<Mundo>, modo: Modo, semente: u64) -> Self {
        let mundo = telas[0];
        let mut acaso = Acaso(semente | 1);
        let (min, max) = limites(&mundo);
        let x = acaso.entre(min, max);
        Pingo {
            // Chega caindo do alto, mas sem ficar tonto toda vez que abre.
            estado: Estado::Caindo { velocidade: 0.0, de: altura_sem_tontura(&mundo) },
            modo,
            pausa: Pausa::Nenhuma,
            lado: Lado::Dir,
            quadro: 0.0,
            giro: None,
            angulo: Anim::Cair.ficha().giro,
            x,
            y: mundo.topo,
            pega: (0.0, 0.0),
            mundo,
            telas,
            ocupadas: Vec::new(),
            viagem: None,
            borda: None,
            subida: None,
            apoio: None,
            travesso: false,
            sacudida: 0.0,
            derrubado: false,
            ofendido: false,
            casa: None,
            calma: 0.0,
            papel: Papel::Nenhum,
            depois: None,
            novo_ato: None,
            feitos: Vec::new(),
            esticar: 0.0,
            falando: 0.0,
            golpes: 0.0,
            acaso,
        }
    }

    pub fn cena(&self) -> Cena {
        if self.giro.is_some() {
            let ficha = Anim::Girar.ficha();
            let fracao = (self.angulo / ficha.giro + 1.0) / 2.0;
            let quadro = (fracao.clamp(0.0, 1.0) * (ficha.quadros - 1) as f64).round() as usize;
            return Cena { anim: Anim::Girar, quadro, x: self.x, y: self.y };
        }
        let anim = self.anim();
        let ultimo = anim.ficha().quadros - 1;
        let quadro = (self.quadro as usize).min(ultimo);
        let ao_contrario = matches!(self.estado, Estado::Levantando | Estado::Puf { volta: true, .. });
        let quadro = if ao_contrario { ultimo - quadro } else { quadro };
        Cena { anim, quadro, x: self.x, y: self.y }
    }

    /// Quantas vezes por segundo a ação atual precisa ser redesenhada.
    pub fn fps(&self) -> f64 {
        if self.giro.is_some() {
            return FPS_MOVIMENTO;
        }
        match self.estado {
            // Um pixel por vez é o movimento mais liso possível.
            Estado::Andando { .. } => self.velocidade().clamp(30.0, 90.0),
            Estado::Arrastado | Estado::Caindo { .. } | Estado::Pulando(_) => FPS_MOVIMENTO,
            Estado::Brincando(passo) => self.fps_brincando(passo),
            _ => self.anim().ficha().fps,
        }
    }

    pub fn mundo(&self) -> &Mundo {
        &self.mundo
    }

    pub fn arrastado(&self) -> bool {
        self.estado == Estado::Arrastado
    }

    /// Avança `dt` segundos.
    pub fn tique(&mut self, dt: f64) {
        self.calma = (self.calma - dt).max(0.0);
        self.golpes = (self.golpes - atos::PERDOA * dt).max(0.0);
        self.esticar = (self.esticar - dt).max(0.0);
        self.falando = (self.falando - dt).max(0.0);
        if let Some(giro) = &mut self.giro {
            giro.passou += dt;
            let t = (giro.passou / giro.duracao).min(1.0);
            // Começa e termina devagar.
            self.angulo = giro.de + (giro.para - giro.de) * t * t * (3.0 - 2.0 * t);
            if t == 1.0 {
                self.giro = None;
            }
            return;
        }
        if let Estado::Andando { destino } = self.estado {
            self.andar(destino, dt);
            return;
        }
        if let Estado::Brincando(passo) = self.estado {
            self.brincar(passo, dt);
            return;
        }
        let ficha = self.anim().ficha();
        let terminou = self.avancar_quadro(ficha.fps * dt, ficha.quadros);
        if terminou && let Some(ato) = self.depois.take() {
            return self.comecar_ato(ato);
        }

        match self.estado {
            Estado::Parado { resta } if resta <= dt => self.decidir(),
            Estado::Parado { resta } => self.estado = Estado::Parado { resta: resta - dt },
            Estado::Sentando if terminou => {
                let resta = self.acaso.entre(20.0, 60.0);
                self.mudar(Estado::Sentado { resta });
            }
            Estado::Sentado { resta } if resta <= dt => self.mudar(Estado::Levantando),
            Estado::Sentado { resta } => self.estado = Estado::Sentado { resta: resta - dt },
            Estado::Levantando if terminou => self.ficar_parado(),
            Estado::Susto if terminou => {
                self.calma = INTERVALO_ENTRE_SUSTOS;
                self.ficar_parado();
            }
            Estado::Festa { ciclos } if terminou && ciclos <= 1 => self.ficar_parado(),
            Estado::Festa { ciclos } if terminou => {
                self.estado = Estado::Festa { ciclos: ciclos - 1 };
            }
            Estado::Caindo { velocidade, de } => self.cair(velocidade, de, dt),
            Estado::Pulando(pulo) => self.pular(pulo, dt),
            Estado::Tombo { voltas: 0 } if self.quadro >= TOMBO_SEM_PASSAROS => {
                self.mudar(Estado::Recuperando);
                self.quadro = RECUPERAR_SEM_PASSAROS;
            }
            Estado::Tombo { voltas } if terminou => self.mudar(Estado::Tonto { voltas }),
            Estado::Tonto { voltas } if terminou && voltas > 1 => {
                self.estado = Estado::Tonto { voltas: voltas - 1 };
            }
            Estado::Tonto { .. } if terminou => self.mudar(Estado::Recuperando),
            Estado::Recuperando if terminou => {
                self.calma = INTERVALO_ENTRE_SUSTOS;
                self.ficar_parado();
            }
            Estado::Ato { resta, .. } if terminou && resta <= 0.0 => self.acabou_o_ato(),
            Estado::Ato { anim, resta } => self.estado = Estado::Ato { anim, resta: resta - dt },
            Estado::Puf { volta, para } if terminou => self.acabou_a_fumaca(volta, para),
            Estado::Andando { .. }
            | Estado::Puf { .. }
            | Estado::Sentando
            | Estado::Levantando
            | Estado::Susto
            | Estado::Festa { .. }
            | Estado::Arrastado
            | Estado::Tombo { .. }
            | Estado::Tonto { .. }
            | Estado::Recuperando
            | Estado::Brincando(_) => {}
        }
    }

    pub fn mouse_entrou(&mut self) {
        let ocupado = self.caiu()
            || self.brincando()
            || self.atuando()
            || matches!(self.estado, Estado::Susto | Estado::Festa { .. } | Estado::Arrastado);
        if !ocupado && self.calma == 0.0 {
            self.mudar(Estado::Susto);
        }
    }

    pub fn festejar(&mut self) {
        match self.estado {
            Estado::Arrastado => {}
            _ if self.caiu() || self.pendurado() => {}
            // Festejar de novo prolonga a festa, sem recomeçar o pulo no meio.
            Estado::Festa { .. } => self.estado = Estado::Festa { ciclos: CICLOS_FESTA },
            _ => self.mudar(Estado::Festa { ciclos: CICLOS_FESTA }),
        }
    }

    pub fn escolheu_modo(&mut self, modo: Modo) {
        (self.modo, self.casa) = (modo, None);
        match self.estado {
            // Obedece logo, em vez de terminar o que estava fazendo.
            Estado::Parado { .. } | Estado::Andando { .. } => self.mudar(Estado::Parado { resta: 0.2 }),
            Estado::Sentado { .. } if modo != Modo::Parado => self.mudar(Estado::Levantando),
            Estado::Ato { .. } if modo == Modo::Cantinho => self.acabou_o_ato(),
            _ => {}
        }
    }

    /// Só muda o que ele faz por conta própria: queda, arraste e festa seguem até o fim.
    pub fn pausar(&mut self, pausa: Pausa) {
        if std::mem::replace(&mut self.pausa, pausa) == pausa {
            return;
        }
        match (pausa, self.estado) {
            (Pausa::Conversa, _) if self.programando() => self.largar_o_computador(),
            (Pausa::Conversa, _) => self.esperou(),
            (Pausa::Descanso, Estado::Parado { .. } | Estado::Andando { .. }) => {
                self.mudar(Estado::Parado { resta: 0.2 });
            }
            _ => {}
        }
    }

    /// Para de andar, para não fugir de quem está falando com ele.
    pub fn esperou(&mut self) {
        if matches!(self.estado, Estado::Andando { .. }) {
            self.ficar_parado();
        }
    }

    /// O botão foi apertado sobre o Pingo, neste ponto da tela.
    pub fn apertou(&mut self, x: f64, y: f64) {
        self.esperou();
        // Sentado, a cabeça está mais baixa. Pendurado ele estica o corpo, e sem este
        // desconto o ponto clicado sairia de baixo do mouse.
        self.pega = (self.x - x, self.y - y + self.abaixado() * ALTURA_SENTADO * self.mundo.escala);
    }

    /// O mouse levou o Pingo para este ponto da tela, segurando-o por onde clicou.
    pub fn arrastou(&mut self, x: f64, y: f64) {
        if self.estado != Estado::Arrastado {
            self.mudar(Estado::Arrastado);
            self.casa = None;
        }
        (self.x, self.y) = (x + self.pega.0, y + self.pega.1);
    }

    /// Foi solto com o mouse neste ponto: cai no monitor em que o mouse está.
    pub fn soltou(&mut self, x: f64, y: f64) {
        if self.estado == Estado::Arrastado {
            self.mundo = self.tela_perto(x, y);
            self.mudar(Estado::Caindo { velocidade: 0.0, de: self.y });
            self.prender_na_tela();
        }
    }

    /// Recebe os monitores de agora. Só faz algo se um deles foi ligado, desligado ou mudou de
    /// resolução, de escala ou de barra de tarefas.
    pub fn mudaram_telas(&mut self, telas: Vec<Mundo>) {
        // Sem nenhum monitor (todos desligados), espera um voltar.
        if telas.is_empty() || telas == self.telas {
            return;
        }
        self.telas = telas;
        // Um pouco acima dos pés, para não cair no monitor de baixo.
        let mundo = self.tela_perto(self.x, self.y - 10.0);
        let viagem_acabou = self.viagem.is_some_and(|t| !self.telas.contains(&t));
        let no_ar = matches!(self.estado, Estado::Pulando(_));
        if mundo == self.mundo && !viagem_acabou && !no_ar {
            return;
        }
        (self.mundo, self.casa) = (mundo, None);
        match self.estado {
            Estado::Arrastado => {}
            Estado::Caindo { .. } => self.prender_na_tela(),
            Estado::Pulando(_) => {
                self.prender_na_tela();
                self.mudar(Estado::Caindo { velocidade: 0.0, de: self.y });
            }
            // A janela em que ele está não saiu do lugar.
            _ if self.apoio.is_some() => {}
            _ => {
                self.prender_na_tela();
                self.y = mundo.chao;
                // O destino da caminhada ou o apoio pode não existir mais.
                self.ficar_parado();
            }
        }
    }

    /// Os monitores que têm algo em tela cheia agora.
    pub fn ocuparam(&mut self, ocupadas: Vec<Mundo>) {
        self.ocupadas = ocupadas;
        if self.viagem.is_some_and(|t| self.ocupadas.contains(&t)) {
            self.ficar_parado();
        }
    }

    /// Está em um monitor com algo em tela cheia, e por isso não deve aparecer.
    pub fn atrapalha(&self) -> bool {
        !self.arrastado() && self.ocupadas.contains(&self.mundo)
    }

    pub fn telas(&self) -> &[Mundo] {
        &self.telas
    }

    /// O monitor deste ponto, ou o mais próximo dele.
    fn tela_perto(&self, x: f64, y: f64) -> Mundo {
        let longe = |t: &Mundo| (x - x.clamp(t.esquerda, t.direita)).hypot(y - y.clamp(t.topo, t.fundo));
        self.telas.iter().copied().min_by(|a, b| longe(a).total_cmp(&longe(b))).unwrap_or(self.mundo)
    }

    /// Está no ar ou ainda se refazendo da queda.
    fn caiu(&self) -> bool {
        matches!(
            self.estado,
            Estado::Caindo { .. }
                | Estado::Pulando(_)
                | Estado::Tombo { .. }
                | Estado::Tonto { .. }
                | Estado::Recuperando
        )
    }

    fn anim(&self) -> Anim {
        match self.estado {
            Estado::Parado { .. } if self.falando > 0.0 => Anim::Falar(self.lado),
            Estado::Sentado { .. } if self.falando > 0.0 => Anim::FalarSentado(self.lado),
            Estado::Parado { .. } => Anim::Parado(self.lado),
            Estado::Andando { .. } => Anim::Andar(self.lado),
            Estado::Sentando | Estado::Levantando => Anim::Sentar(self.lado),
            Estado::Sentado { .. } => Anim::Sentado(self.lado),
            Estado::Susto => Anim::Susto,
            Estado::Festa { .. } => Anim::Festa,
            Estado::Arrastado => Anim::Arrastado,
            Estado::Caindo { .. } | Estado::Pulando(_) => Anim::Cair,
            Estado::Tombo { .. } => Anim::Tombo,
            Estado::Tonto { .. } => Anim::Tonto,
            Estado::Recuperando => Anim::Recuperar,
            Estado::Brincando(passo) => passo.anim(self.lado),
            Estado::Ato { anim, .. } => anim,
            Estado::Puf { .. } => Anim::Puf,
        }
    }

    /// Perto de uma borda, vira para dentro da tela: do outro lado não há nada para olhar, a não
    /// ser outro monitor. A conta é pela tela, e não pelo tamanho dele, para valer igual no mini.
    fn olhar_para_dentro(&mut self) {
        let m = &self.mundo;
        let perto = (m.direita - m.esquerda) * PERTO_DA_BORDA;
        let parede = |lado| self.modo == Modo::Cantinho || !self.tem_tela_ao_lado(lado);
        if m.direita - self.x < perto && parede(Lado::Dir) {
            self.lado = Lado::Esq;
        } else if self.x - m.esquerda < perto && parede(Lado::Esq) {
            self.lado = Lado::Dir;
        }
    }

    fn mudar(&mut self, estado: Estado) {
        // Levantando ele ainda está virado para onde sentou, e por isso só muda depois.
        if matches!(estado, Estado::Parado { .. } | Estado::Sentando) {
            self.olhar_para_dentro();
        }
        // Um ato começa e termina na hora, com uma imagem se dissolvendo na outra.
        let encena = |e: &Estado| matches!(e, Estado::Ato { .. } | Estado::Puf { .. });
        let sem_giro = encena(&self.estado) || encena(&estado);
        self.estado = estado;
        self.quadro = 0.0;
        self.depois = None;
        if !matches!(estado, Estado::Andando { .. }) {
            (self.viagem, self.subida) = (None, None);
        }
        if matches!(
            estado,
            Estado::Andando { .. } | Estado::Arrastado | Estado::Caindo { .. } | Estado::Brincando(_)
        ) {
            self.apoio = None;
        }
        if !matches!(estado, Estado::Caindo { .. }) {
            self.derrubado = false;
        }
        let para = self.anim().ficha().giro;
        let falta = (para - self.angulo).abs();
        if falta < GIRO_MINIMO || sem_giro {
            self.angulo = para;
            self.giro = None;
        } else {
            // Pego pelo mouse ele vira mais depressa, para responder logo.
            let duracao = if estado == Estado::Arrastado { falta / 9.0 } else { 0.1 + falta / 6.0 };
            self.giro = Some(Giro { de: self.angulo, para, passou: 0.0, duracao });
        }
    }

    /// Avança a animação e diz se ela chegou ao fim (e recomeçou).
    fn avancar_quadro(&mut self, quanto: f64, quadros: usize) -> bool {
        let quadros = quadros as f64;
        self.quadro += quanto;
        // A folga evita perder um quadro por arredondamento.
        let terminou = self.quadro >= quadros - 1e-6;
        if terminou {
            self.quadro = (self.quadro - quadros).max(0.0) % quadros;
        }
        terminou
    }

    fn ficar_parado(&mut self) {
        let logo = self.papel != Papel::Nenhum && self.esticar == 0.0;
        let resta = if logo { self.acaso.entre(0.8, 2.0) } else { self.acaso.entre(4.0, 10.0) };
        self.mudar(Estado::Parado { resta });
    }

    fn decidir(&mut self) {
        if self.papel == Papel::Programador && self.falando > 0.0 {
            // Termina de falar antes de voltar ao computador.
            self.estado = Estado::Parado { resta: self.falando };
            return;
        }
        if self.pausa == Pausa::Descanso && (self.mundo.pode_sentar || self.apoio.is_some()) {
            return self.mudar(Estado::Sentando);
        }
        if self.papel == Papel::Hacker && self.seguir_o_papel(None) {
            return;
        }
        if self.pausa != Pausa::Nenhuma {
            return self.ficar_parado();
        }
        if self.seguir_o_papel(None) || self.quis_se_distrair() {
            return;
        }
        if self.apoio.is_some() {
            return self.decidir_na_janela();
        }
        if (self.modo == Modo::Passear || self.travesso) && self.quis_subir() {
            return;
        }
        let (min, max) = limites(&self.mundo);
        let destino = match self.modo {
            Modo::Cantinho if max - self.x >= 1.0 => Some(max),
            Modo::Cantinho => None,
            Modo::Parado => self.casa.filter(|casa| (casa - self.x).abs() >= 1.0),
            Modo::Passear => Some(self.sortear_destino(min, max)),
        };
        let chegou = destino.is_none() && self.modo == Modo::Cantinho;
        let quer_sentar = chegou || self.acaso.fracao() < CHANCE_DE_SENTAR;
        // A caminho do lugar dele, ele não para para sentar.
        let pode_sentar = self.mundo.pode_sentar && (self.modo == Modo::Passear || destino.is_none());
        match destino {
            _ if quer_sentar && pode_sentar => self.mudar(Estado::Sentando),
            Some(destino) => match self.sortear_viagem() {
                Some(tela) => self.viajar(tela),
                None => self.ir_andando(destino),
            },
            None => self.ficar_parado(),
        }
    }

    fn ir_andando(&mut self, destino: f64) {
        self.lado = if destino > self.x { Lado::Dir } else { Lado::Esq };
        self.mudar(Estado::Andando { destino });
    }

    /// De vez em quando, escolhe um dos monitores vizinhos para visitar.
    fn sortear_viagem(&mut self) -> Option<Mundo> {
        if self.modo != Modo::Passear || self.telas.len() < 2 || self.acaso.fracao() >= CHANCE_DE_VIAJAR {
            return None;
        }
        let outras = || self.telas.iter().filter(|t| **t != self.mundo && !self.ocupadas.contains(t));
        let mut opcoes: Vec<Mundo> = outras().filter(|t| vizinhas(&self.mundo, t)).copied().collect();
        if opcoes.is_empty() {
            opcoes = outras().copied().collect();
        }
        let sorteada = (self.acaso.fracao() * opcoes.len() as f64) as usize;
        opcoes.get(sorteada).copied()
    }

    /// Vai para outro monitor: andando, se os dois formam um chão só, ou andando até a beirada
    /// e pulando.
    fn viajar(&mut self, tela: Mundo) {
        let (min, max) = limites(&tela);
        let lado = lado_de(&self.mundo, &tela);
        let mesmo_chao = (tela.chao - self.mundo.chao).abs() <= 2.0 && tela.escala == self.mundo.escala;
        let entrada = self.acaso.entre(CAMINHADA_MINIMA, CAMINHADA_MAXIMA) * tela.escala;
        let (aqui_min, aqui_max) = limites(&self.mundo);
        let destino = match lado {
            Some(Lado::Dir) if mesmo_chao => (tela.esquerda + entrada).clamp(min, max),
            Some(Lado::Esq) if mesmo_chao => (tela.direita - entrada).clamp(min, max),
            // Em cima, embaixo ou longe: pula do ponto mais perto do outro monitor.
            _ => self.x.clamp(min, max).clamp(aqui_min, aqui_max),
        };
        if (destino - self.x).abs() < 1.0 {
            self.pular_para(tela);
        } else {
            self.ir_andando(destino);
            self.viagem = Some(tela);
        }
    }

    fn pular_para(&mut self, tela: Mundo) {
        let (min, max) = limites(&tela);
        self.apoio = None;
        self.pular_ate_ponto((self.x.clamp(min, max), tela.chao));
    }

    fn pular_ate_ponto(&mut self, para: (f64, f64)) {
        self.saltar(para, ALTURA_DO_PULO);
    }

    /// Pula até o ponto passando `altura` (em pixels na escala do monitor) acima do mais alto dos
    /// dois pontos. Um salto mais alto dá um arco mais visível, bom para subir numa janela.
    pub(super) fn saltar(&mut self, para: (f64, f64), altura: f64) {
        let escala = self.mundo.escala;
        // O arco que passa `sobra` acima do mais alto dos dois pontos, na gravidade da queda.
        let (desnivel, sobra) = ((para.1 - self.y).abs(), altura * escala);
        let arco = (desnivel + 2.0 * sobra + 2.0 * (sobra * (desnivel + sobra)).sqrt()) / 4.0;
        let duracao = (8.0 * arco / (GRAVIDADE * escala)).sqrt();
        self.mudar(Estado::Pulando(Pulo { de: (self.x, self.y), para, arco, passou: 0.0, duracao }));
    }

    fn pular(&mut self, mut pulo: Pulo, dt: f64) {
        pulo.passou += dt;
        let t = (pulo.passou / pulo.duracao).min(1.0);
        self.x = pulo.de.0 + (pulo.para.0 - pulo.de.0) * t;
        self.y = pulo.de.1 + (pulo.para.1 - pulo.de.1) * t - 4.0 * pulo.arco * t * (1.0 - t);
        self.estado = Estado::Pulando(pulo);
        if t == 1.0 {
            self.mundo = self.tela_perto(self.x, self.y - 10.0);
            if self.apoio.is_some() {
                self.mudar(Estado::Sentando);
            } else if self.y < self.mundo.chao - 1.0 {
                // A janela saiu de lá durante o pulo.
                self.escorregar();
            } else {
                self.y = self.mundo.chao;
                self.ficar_parado();
            }
        }
    }

    fn tem_tela_ao_lado(&self, lado: Lado) -> bool {
        self.telas.iter().any(|t| *t != self.mundo && lado_de(&self.mundo, t) == Some(lado))
    }

    fn sortear_destino(&mut self, min: f64, max: f64) -> f64 {
        let minima = CAMINHADA_MINIMA * self.mundo.escala;
        let distancia = self.acaso.entre(CAMINHADA_MINIMA, CAMINHADA_MAXIMA) * self.mundo.escala;
        let para_direita = if self.x - min < minima {
            true
        } else if max - self.x < minima {
            false
        } else {
            self.acaso.fracao() < 0.5
        };
        let destino = if para_direita { self.x + distancia } else { self.x - distancia };
        destino.clamp(min, max)
    }

    /// Pixels por quadro da caminhada.
    fn passada(&self) -> f64 {
        let ficha = Anim::Andar(self.lado).ficha();
        ficha.avanco_por_ciclo.abs() / ficha.quadros as f64 * self.mundo.escala
    }

    /// Pixels por segundo da caminhada.
    fn velocidade(&self) -> f64 {
        self.passada() * Anim::Andar(self.lado).ficha().fps
    }

    fn andar(&mut self, destino: f64, dt: f64) {
        // Só pixels inteiros: passos desiguais (1, 0, 1, 2...) é que parecem travados.
        let passo = (self.velocidade() * dt).round().max(1.0);
        let falta = destino - self.x;
        if falta.abs() <= passo {
            self.x = destino;
            match (self.viagem, self.subida) {
                (Some(tela), _) => self.pular_para(tela),
                (None, Some(ponto)) => self.subir(ponto),
                (None, None) => self.ficar_parado(),
            }
            return;
        }
        self.x += passo.copysign(falta);
        if let Some(tela) = self
            .viagem
            .filter(|t| lado_de(&self.mundo, t).is_some() && (t.esquerda..t.direita).contains(&self.x))
        {
            // Atravessou a divisa a pé.
            (self.mundo, self.y, self.viagem) = (tela, tela.chao, None);
        }
        // As pernas seguem a distância percorrida, para o pé não escorregar.
        let quadros = Anim::Andar(self.lado).ficha().quadros;
        self.avancar_quadro(passo / self.passada(), quadros);
    }

    fn cair(&mut self, velocidade: f64, de: f64, dt: f64) {
        let velocidade = velocidade + GRAVIDADE * self.mundo.escala * dt;
        let (piso, apoio) = self.embaixo();
        self.y += velocidade * dt;
        if self.y < piso {
            self.estado = Estado::Caindo { velocidade, de };
            return;
        }
        (self.y, self.apoio) = (piso, apoio);
        // Conta a altura que se vê na tela, e não a força da batida: assim vale o mesmo para
        // qualquer tamanho do Pingo.
        let maior = (self.mundo.chao - self.mundo.topo - ALTURA * self.mundo.escala).max(1.0);
        match (piso - de) / maior {
            // Colocado em cima da janela, senta logo.
            queda if queda < QUEDA_TOMBO && apoio.is_some() => self.mudar(Estado::Sentando),
            queda if queda < QUEDA_TOMBO => self.ficar_parado(),
            queda if queda < QUEDA_TONTO => self.mudar(Estado::Tombo { voltas: 0 }),
            queda if queda < QUEDA_MUITO_TONTO => self.mudar(Estado::Tombo { voltas: 1 }),
            _ => self.mudar(Estado::Tombo { voltas: 2 }),
        }
    }

    fn prender_na_tela(&mut self) {
        let (min, max) = limites(&self.mundo);
        self.x = self.x.clamp(min, max);
    }
}

/// De onde ele pode cair neste monitor sem ficar tonto, por mais alto que esteja.
fn altura_sem_tontura(m: &Mundo) -> f64 {
    m.chao - (m.chao - m.topo - ALTURA * m.escala) * QUEDA_TONTO * 0.99
}

fn limites(m: &Mundo) -> (f64, f64) {
    let margem = (MARGEM * m.escala).min((m.direita - m.esquerda) / 2.0);
    (m.esquerda + margem, m.direita - margem)
}

/// De que lado de `m` o monitor `outro` está encostado, se estiver.
fn lado_de(m: &Mundo, outro: &Mundo) -> Option<Lado> {
    let lado_a_lado = m.topo.max(outro.topo) < m.fundo.min(outro.fundo);
    if !lado_a_lado {
        None
    } else if (outro.esquerda - m.direita).abs() <= VAO_ENTRE_TELAS {
        Some(Lado::Dir)
    } else if (m.esquerda - outro.direita).abs() <= VAO_ENTRE_TELAS {
        Some(Lado::Esq)
    } else {
        None
    }
}

/// Encostados de lado, ou um em cima do outro.
fn vizinhas(m: &Mundo, outro: &Mundo) -> bool {
    let empilhadas = m.esquerda.max(outro.esquerda) < m.direita.min(outro.direita);
    let vao = (outro.topo - m.fundo).abs().min((m.topo - outro.fundo).abs());
    lado_de(m, outro).is_some() || (empilhadas && vao <= VAO_ENTRE_TELAS)
}

/// Sorteio simples (xorshift). Não serve para segurança, só para variar o passeio.
pub(super) struct Acaso(pub(super) u64);

impl Acaso {
    pub(super) fn fracao(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(super) fn entre(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.fracao()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    pub(super) const MUNDO: Mundo = Mundo {
        esquerda: 0.0,
        direita: 1920.0,
        topo: 0.0,
        chao: 1032.0,
        fundo: 1080.0,
        pode_sentar: true,
        escala: 1.0,
    };

    const DT: f64 = 1.0 / 60.0;

    pub(super) fn no_chao(mundo: Mundo, semente: u64) -> Pingo {
        nas_telas(vec![mundo], semente)
    }

    fn nas_telas(telas: Vec<Mundo>, semente: u64) -> Pingo {
        let mut p = Pingo::novo(telas, Modo::Passear, semente);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }) && p.giro.is_none());
        // Ele chega caindo, e depois do tombo passa um tempo sem se assustar.
        p.calma = 0.0;
        p
    }

    pub(super) fn ate(p: &mut Pingo, chegou: impl Fn(&Pingo) -> bool) {
        for _ in 0..200_000 {
            if chegou(p) {
                return;
            }
            p.tique(DT);
        }
        panic!("nunca chegou; parou em {:?}", p.estado);
    }

    #[test]
    fn comeca_caindo_e_pousa_no_chao() {
        let mut p = Pingo::novo(vec![MUNDO], Modo::Passear, 7);
        assert_eq!(p.cena().anim, Anim::Cair);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        assert_eq!(p.cena().y, MUNDO.chao);
    }

    #[test]
    fn passeia_por_horas_sem_sair_da_tela() {
        for semente in [1, 2, 3, 99, 12345] {
            let mut p = no_chao(MUNDO, semente);
            let (mut andou, mut sentou) = (false, false);
            for _ in 0..100_000 {
                p.tique(DT);
                let c = p.cena();
                assert!(c.x >= 60.0 && c.x <= 1860.0, "saiu da tela em {}", c.x);
                assert_eq!(c.y, MUNDO.chao);
                assert!(c.quadro < c.anim.ficha().quadros);
                andou |= matches!(c.anim, Anim::Andar(_));
                sentou |= matches!(c.anim, Anim::Sentado(_));
            }
            assert!(andou && sentou);
        }
    }

    #[test]
    fn anda_para_o_lado_que_olha() {
        let mut p = no_chao(MUNDO, 5);
        for _ in 0..20_000 {
            let antes = p.cena();
            p.tique(DT);
            let depois = p.cena();
            if antes.anim == depois.anim {
                match depois.anim {
                    Anim::Andar(Lado::Dir) => assert!(depois.x > antes.x),
                    Anim::Andar(Lado::Esq) => assert!(depois.x < antes.x),
                    _ => assert_eq!(depois.x, antes.x),
                }
            }
        }
    }

    #[test]
    fn anda_em_passos_iguais_e_sem_escorregar() {
        // (escala, atualizações por segundo): monitores de 60, 144 e 165 Hz.
        for (escala, hz) in
            [(1.0, 60.0), (1.0, 55.0), (1.0, 72.0), (1.25, 82.5), (0.75, 60.0), (0.5, 30.0), (1.6, 60.0)]
        {
            let mut p = no_chao(Mundo { escala, ..MUNDO }, 5);
            ate(&mut p, |p| matches!(p.estado, Estado::Andando { .. }) && p.giro.is_none());
            let passada = p.passada();
            let (mut anterior, mut passos) = (p.cena(), Vec::new());
            p.tique(1.0 / hz);
            while matches!(p.estado, Estado::Andando { .. }) {
                let c = p.cena();
                let quadros = c.anim.ficha().quadros as f64;
                let andou = (c.x - anterior.x).abs();
                let avancou = (c.quadro as f64 - anterior.quadro as f64).rem_euclid(quadros);
                assert!((avancou * passada - andou).abs() <= passada + 1e-6, "pé escorregou");
                passos.push(andou);
                anterior = c;
                p.tique(1.0 / hz);
            }
            assert!(passos.len() > 30);
            assert!(
                passos.iter().all(|a| (a - passos[0]).abs() < 1e-6),
                "passos desiguais na escala {escala}"
            );
            assert!(passos[0] <= 2.0);
        }
    }

    #[test]
    fn parado_na_borda_olha_para_a_tela() {
        let (mut na_esquerda, mut na_direita) = (0, 0);
        // Do mini ao muito grande.
        for escala in [0.5, 1.0, 2.0] {
            let mundo = Mundo { escala, ..MUNDO };
            for modo in [Modo::Passear, Modo::Cantinho] {
                for semente in 1..20 {
                    let mut p = no_chao(mundo, semente);
                    p.escolheu_modo(modo);
                    for _ in 0..60 * 60 {
                        p.tique(DT);
                        let parado = matches!(p.estado, Estado::Parado { .. } | Estado::Sentado { .. });
                        if parado && p.x > 1300.0 {
                            assert_eq!(p.lado, Lado::Esq, "em {} olhando para a direita", p.x);
                            na_direita += 1;
                        } else if parado && p.x < 620.0 {
                            assert_eq!(p.lado, Lado::Dir, "em {} olhando para a esquerda", p.x);
                            na_esquerda += 1;
                        }
                    }
                }
            }
        }
        assert!(na_esquerda > 1000 && na_direita > 1000);
    }

    #[test]
    fn mini_solto_perto_da_esquerda_olha_para_a_tela() {
        let mut p = no_chao(Mundo { escala: 0.5, ..MUNDO }, 3);
        p.escolheu_modo(Modo::Parado);
        p.lado = Lado::Esq;
        p.apertou(p.x, p.y - 20.0);
        p.arrastou(215.0, 900.0);
        p.soltou(215.0, 900.0);
        ate(&mut p, |p| matches!(p.estado, Estado::Sentado { .. }));
        assert_eq!(p.cena().anim, Anim::Sentado(Lado::Dir));
    }

    #[test]
    fn corpo_nunca_muda_de_direcao_de_repente() {
        let mut p = no_chao(MUNDO, 8);
        ate(&mut p, |p| p.giro.is_none());
        let (mut angulo, mut encenava, mut assustou_de_lado) = (p.angulo, false, false);
        for i in 0..200_000 {
            if i % 997 == 0 {
                p.mouse_entrou();
                assustou_de_lado |= p.estado == Estado::Susto && p.giro.is_some();
            }
            if i % 4999 == 0 {
                p.festejar();
            }
            p.tique(DT);
            let c = p.cena();
            let mostrado = if c.anim == Anim::Girar { p.angulo } else { c.anim.ficha().giro };
            // Entrando e saindo de um ato, uma imagem se dissolve na outra.
            let encenando = matches!(p.estado, Estado::Ato { .. });
            assert!(
                encenando || encenava || (mostrado - angulo).abs() < 0.18,
                "virou de {angulo} para {mostrado}"
            );
            (angulo, encenava) = (mostrado, encenando);
        }
        assert!(assustou_de_lado);
    }

    #[test]
    fn modo_parado_nunca_anda() {
        let mut p = no_chao(MUNDO, 4);
        p.escolheu_modo(Modo::Parado);
        let (x, mut sentou) = (p.cena().x, false);
        for _ in 0..60_000 {
            p.tique(DT);
            assert_eq!(p.cena().x, x);
            sentou |= matches!(p.cena().anim, Anim::Sentado(_));
        }
        assert!(sentou);
    }

    #[test]
    fn modo_cantinho_vai_para_o_canto_e_volta_se_for_tirado() {
        let mut p = no_chao(MUNDO, 4);
        p.escolheu_modo(Modo::Cantinho);
        ate(&mut p, |p| matches!(p.estado, Estado::Sentado { .. }));
        assert_eq!(p.cena().x, 1860.0);
        assert_eq!(p.lado, Lado::Esq);
        p.arrastou(400.0, 500.0);
        p.soltou(400.0, 500.0);
        ate(&mut p, |p| matches!(p.estado, Estado::Sentado { .. }));
        assert_eq!(p.cena().x, 1860.0);
    }

    #[test]
    fn conversando_fica_onde_esta_e_descansando_senta() {
        let mut p = no_chao(MUNDO, 3);
        ate(&mut p, |p| matches!(p.estado, Estado::Andando { .. }));
        p.pausar(Pausa::Conversa);
        let x = p.cena().x;
        for _ in 0..20_000 {
            p.tique(DT);
        }
        assert_eq!(p.cena().x, x);
        p.pausar(Pausa::Descanso);
        ate(&mut p, |p| matches!(p.estado, Estado::Sentado { .. }));
        assert_eq!(p.cena().x, x);
        p.pausar(Pausa::Nenhuma);
        ate(&mut p, |p| matches!(p.estado, Estado::Andando { .. }));
    }

    #[test]
    fn pausa_nao_interrompe_arraste_nem_queda() {
        let mut p = no_chao(MUNDO, 3);
        p.apertou(500.0, 900.0);
        p.arrastou(500.0, 100.0);
        for pausa in [Pausa::Descanso, Pausa::Conversa] {
            p.pausar(pausa);
            p.festejar();
            assert!(p.arrastado());
        }
        p.soltou(500.0, 100.0);
        p.pausar(Pausa::Descanso);
        p.festejar();
        assert!(matches!(p.estado, Estado::Caindo { .. }));
        ate(&mut p, |p| matches!(p.estado, Estado::Sentado { .. }));
    }

    #[test]
    fn nao_senta_sem_espaco_para_as_pernas() {
        let mut p = no_chao(Mundo { pode_sentar: false, ..MUNDO }, 3);
        for _ in 0..50_000 {
            p.tique(DT);
            assert!(!matches!(p.cena().anim, Anim::Sentar(_) | Anim::Sentado(_)));
        }
    }

    #[test]
    fn levantar_e_sentar_ao_contrario() {
        let mut p = no_chao(MUNDO, 1);
        ate(&mut p, |p| p.estado == Estado::Levantando);
        let ultimo = Anim::Sentar(Lado::Dir).ficha().quadros - 1;
        assert_eq!(p.cena().quadro, ultimo);
        p.tique(1.0 / 30.0);
        assert_eq!(p.cena().quadro, ultimo - 1);
    }

    #[test]
    fn assusta_uma_vez_e_depois_se_acostuma() {
        let mut p = no_chao(MUNDO, 1);
        p.mouse_entrou();
        assert_eq!(p.cena().anim, Anim::Susto);
        ate(&mut p, |p| p.estado != Estado::Susto);
        p.mouse_entrou();
        assert_ne!(p.cena().anim, Anim::Susto);
        ate(&mut p, |p| p.calma == 0.0);
        p.mouse_entrou();
        assert_eq!(p.cena().anim, Anim::Susto);
    }

    #[test]
    fn clique_interrompe_o_susto_e_a_festa_acaba() {
        let mut p = no_chao(MUNDO, 1);
        p.mouse_entrou();
        p.festejar();
        assert_eq!(p.cena().anim, Anim::Festa);
        p.mouse_entrou();
        assert_eq!(p.cena().anim, Anim::Festa);
        let ficha = Anim::Festa.ficha();
        for _ in 0..ficha.quadros * 2 {
            assert_eq!(p.cena().anim, Anim::Festa);
            p.tique(1.0 / ficha.fps);
        }
        assert!(matches!(p.estado, Estado::Parado { .. }));
    }

    #[test]
    fn arrastado_segue_o_mouse_e_cai_no_monitor_onde_foi_solto() {
        let outro = Mundo { esquerda: 1920.0, direita: 3840.0, chao: 1400.0, fundo: 1440.0, ..MUNDO };
        let mut p = nas_telas(vec![MUNDO, outro], 1);
        let x = p.cena().x;
        // Clicou no peito, 80 pixels acima dos pés: é por ali que ele fica preso ao mouse.
        p.apertou(x + 7.0, MUNDO.chao - 80.0);
        p.arrastou(x + 7.0, MUNDO.chao - 80.0);
        assert_eq!((p.cena().x, p.cena().y), (x, MUNDO.chao), "não pode saltar ao ser pego");
        p.arrastou(2507.0, 300.0);
        assert_eq!((p.cena().x, p.cena().y), (2500.0, 380.0));
        ate(&mut p, |p| p.giro.is_none());
        assert_eq!(p.cena().anim, Anim::Arrastado);
        p.festejar();
        assert_eq!(p.cena().anim, Anim::Arrastado);
        p.soltou(2507.0, 300.0);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        assert_eq!((p.cena().x, p.cena().y), (2500.0, 1400.0));
    }

    #[test]
    fn so_queda_muito_alta_tem_passarinhos() {
        // Nenhum tamanho do Pingo muda o que é uma queda alta.
        for escala in [0.5, 1.0, 1.6] {
            let maior = MUNDO.chao - ALTURA * escala;
            for (altura, voltas) in
                [(0.03, None), (0.2, Some(0)), (0.6, Some(0)), (0.75, Some(1)), (1.0, Some(2))]
            {
                let mut p = no_chao(Mundo { escala, ..MUNDO }, 1);
                p.apertou(p.x, MUNDO.chao);
                p.arrastou(p.x, MUNDO.chao - altura * maior);
                p.soltou(p.x, p.y);
                ate(&mut p, |p| !matches!(p.estado, Estado::Caindo { .. }));
                assert_eq!(p.cena().y, MUNDO.chao);
                let Some(voltas) = voltas else {
                    assert!(matches!(p.estado, Estado::Parado { .. }));
                    continue;
                };
                assert_eq!(p.estado, Estado::Tombo { voltas });
                p.mouse_entrou();
                p.festejar();
                assert_eq!(p.estado, Estado::Tombo { voltas }, "caído, ele não reage ao mouse");
                let mut segundos = 0.0;
                while !matches!(p.estado, Estado::Parado { .. }) {
                    p.tique(DT);
                    segundos += DT;
                    let Cena { anim, quadro, .. } = p.cena();
                    if voltas == 0 {
                        assert_ne!(anim, Anim::Tonto);
                        assert!(anim != Anim::Tombo || quadro < 17, "passarinho no quadro {quadro}");
                        assert!(anim != Anim::Recuperar || quadro >= 23, "passarinho no quadro {quadro}");
                    }
                }
                assert!((segundos < 1.5) == (voltas == 0), "levou {segundos} s");
            }
        }
    }

    #[test]
    fn chega_do_alto_sem_ficar_tonto() {
        let mut p = Pingo::novo(vec![MUNDO], Modo::Passear, 7);
        assert_eq!(p.cena().y, MUNDO.topo);
        ate(&mut p, |p| {
            assert!(!matches!(p.estado, Estado::Tonto { .. }));
            matches!(p.estado, Estado::Parado { .. })
        });
        assert_eq!(p.cena().y, MUNDO.chao);
    }

    #[test]
    fn pode_ser_pego_no_ar_e_enquanto_esta_tonto() {
        let mut p = Pingo::novo(vec![MUNDO], Modo::Passear, 7);
        for alvo in [Anim::Cair, Anim::Tonto] {
            ate(&mut p, |p| p.cena().anim == alvo && p.y > 0.0);
            p.apertou(p.x, p.y - 50.0);
            p.arrastou(900.0, 200.0);
            assert!(p.arrastado());
            p.soltou(900.0, 200.0);
        }
    }

    #[test]
    fn solto_abaixo_do_chao_volta_para_o_chao() {
        let mut p = no_chao(MUNDO, 1);
        p.arrastou(5.0, 1070.0);
        p.soltou(5.0, 1070.0);
        ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
        assert_eq!((p.cena().x, p.cena().y), (60.0, MUNDO.chao));
    }

    #[test]
    fn acompanha_mudanca_de_resolucao() {
        let mut p = no_chao(MUNDO, 1);
        p.x = 1800.0;
        p.mudaram_telas(vec![Mundo { direita: 1280.0, chao: 680.0, fundo: 720.0, ..MUNDO }]);
        assert_eq!((p.cena().x, p.cena().y), (1220.0, 680.0));
    }

    const AO_LADO: Mundo = Mundo { esquerda: 1920.0, direita: 3840.0, ..MUNDO };
    /// Mais baixo e com zoom de 150%.
    const DESNIVELADO: Mundo = Mundo {
        esquerda: 1920.0,
        direita: 4480.0,
        topo: 200.0,
        chao: 1580.0,
        fundo: 1640.0,
        escala: 1.5,
        ..MUNDO
    };
    const EM_CIMA: Mundo = Mundo { topo: -1080.0, chao: -48.0, fundo: 0.0, ..MUNDO };
    const NA_ESQUERDA: Mundo = Mundo {
        esquerda: -1280.0,
        direita: 0.0,
        topo: 300.0,
        chao: 1020.0,
        fundo: 1020.0,
        pode_sentar: false,
        ..MUNDO
    };

    #[test]
    fn atravessa_andando_quando_o_chao_e_o_mesmo() {
        let mut p = nas_telas(vec![MUNDO, AO_LADO], 3);
        for destino in [AO_LADO, MUNDO, AO_LADO] {
            let mut anterior = p.cena().x;
            while p.mundo != destino || matches!(p.estado, Estado::Andando { .. }) {
                p.tique(DT);
                let c = p.cena();
                assert!(!matches!(p.estado, Estado::Pulando(_)), "não precisava pular");
                assert_eq!(c.y, MUNDO.chao);
                assert!((c.x - anterior).abs() <= 2.0, "saltou de {anterior} para {}", c.x);
                anterior = c.x;
            }
        }
    }

    #[test]
    fn visita_todos_os_monitores_sem_se_perder() {
        let arranjos = [
            vec![MUNDO, AO_LADO],
            vec![MUNDO, DESNIVELADO],
            vec![MUNDO, EM_CIMA],
            vec![EM_CIMA, MUNDO],
            vec![MUNDO, AO_LADO, EM_CIMA, NA_ESQUERDA],
            // Só se tocam na ponta.
            vec![MUNDO, Mundo { topo: 1080.0, chao: 2112.0, fundo: 2160.0, ..AO_LADO }],
        ];
        for telas in arranjos {
            for semente in [1, 2, 77] {
                let mut p = nas_telas(telas.clone(), semente);
                let mut visitas = vec![0; telas.len()];
                let mut anterior = p.cena();
                for _ in 0..60 * 60 * 60 {
                    p.tique(DT);
                    let c = p.cena();
                    let salto = (c.x - anterior.x).hypot(c.y - anterior.y);
                    assert!(salto < 90.0, "sumiu de {anterior:?} e apareceu em {c:?}");
                    anterior = c;
                    if matches!(p.estado, Estado::Pulando(_)) {
                        continue;
                    }
                    assert_eq!(c.y, p.mundo.chao);
                    assert!((p.mundo.esquerda..=p.mundo.direita).contains(&c.x), "fora da tela em {}", c.x);
                    if matches!(p.estado, Estado::Parado { .. }) {
                        visitas[telas.iter().position(|t| *t == p.mundo).unwrap()] += 1;
                    }
                }
                assert!(visitas.iter().all(|v| *v > 0), "nunca foi a um deles: {visitas:?}");
            }
        }
    }

    #[test]
    fn pula_por_cima_do_desnivel_e_pode_ser_pego_no_ar() {
        for telas in [vec![MUNDO, DESNIVELADO], vec![DESNIVELADO, MUNDO], vec![MUNDO, EM_CIMA]] {
            let mut p = nas_telas(telas.clone(), 5);
            ate(&mut p, |p| matches!(p.estado, Estado::Pulando(_)) && p.giro.is_none());
            let mut topo = p.y;
            p.mouse_entrou();
            p.festejar();
            while matches!(p.estado, Estado::Pulando(_)) {
                p.tique(DT);
                topo = topo.min(p.y);
            }
            assert_eq!(p.mundo, telas[1]);
            let mais_alto = telas[0].chao.min(telas[1].chao);
            assert!(topo < mais_alto - 40.0 * telas[0].escala, "raspou no chão: {topo}");

            ate(&mut p, |p| matches!(p.estado, Estado::Pulando(_)));
            p.arrastou(700.0, 400.0);
            p.soltou(700.0, 400.0);
            ate(&mut p, |p| matches!(p.estado, Estado::Parado { .. }));
            assert_eq!(p.mundo, MUNDO);
        }
    }

    #[test]
    fn monitor_desligado_traz_ele_de_volta() {
        let telas = vec![MUNDO, DESNIVELADO];
        // Parado nele, a caminho dele e no meio do pulo.
        let momentos: [fn(&Pingo) -> bool; 3] = [
            |p| p.mundo == DESNIVELADO,
            |p| p.viagem == Some(DESNIVELADO),
            |p| matches!(p.estado, Estado::Pulando(_)) && p.giro.is_none() && p.x > 1900.0,
        ];
        for momento in momentos {
            let mut p = nas_telas(telas.clone(), 9);
            ate(&mut p, momento);
            p.mudaram_telas(vec![]);
            p.mudaram_telas(vec![MUNDO]);
            assert_eq!((p.mundo, p.viagem), (MUNDO, None));
            for _ in 0..60 * 600 {
                p.tique(DT);
                assert!((60.0..=1860.0).contains(&p.x));
            }
            assert_eq!(p.y, MUNDO.chao);
        }
    }

    #[test]
    fn some_na_tela_cheia_e_nao_entra_em_monitor_ocupado() {
        let mut p = nas_telas(vec![MUNDO, AO_LADO], 3);
        ate(&mut p, |p| p.viagem.is_some());
        p.ocuparam(vec![AO_LADO]);
        assert!(!p.atrapalha());
        for _ in 0..60 * 1800 {
            p.tique(DT);
            assert_eq!(p.mundo, MUNDO);
        }
        p.ocuparam(vec![MUNDO]);
        assert!(p.atrapalha());
        p.ocuparam(vec![]);
        assert!(!p.atrapalha());
        ate(&mut p, |p| p.mundo == AO_LADO);
    }

    #[test]
    fn so_passeia_entre_monitores_no_modo_passear() {
        for modo in [Modo::Parado, Modo::Cantinho] {
            let mut p = nas_telas(vec![MUNDO, AO_LADO], 3);
            p.escolheu_modo(modo);
            for _ in 0..60 * 1800 {
                p.tique(DT);
                assert_eq!(p.mundo, MUNDO);
            }
        }
    }
}
