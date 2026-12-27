//! O que o Pingo apronta quando "Brincar" está ligado, e quando.
//!
//! Aqui só se decide. Quem lê o mouse e mexe nas janelas de verdade é `maos`, pelo que
//! está em `Computador`; nos testes entra um computador de mentira no lugar.

use std::f64::consts::TAU;

use super::estado::{Acaso, Mundo, Pingo, mao_ate_os_pes};
use super::fichas::{Anim, Lado};
use super::pega_pega::{Andamento, PegaPega, VEZES};
use super::piadas::{self, Piadas, sortear};
use super::travessuras::{Arte, TRAVESSURAS, Travessura};
use crate::ausencia::brinquedos::{self, Brinquedo, Placar, Saida};
use crate::ausencia::travessura::{self as enfeites, Enfeite};
use crate::pomodoro::relogio::pressa;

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
    pub maximizada: bool,
    /// Dá para sentar na borda de cima dela.
    pub assento: bool,
}

/// Como está agora a janela que o Pingo pegou.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Agora {
    Livre(Retangulo),
    /// O programa dela parou de responder.
    Travada(Retangulo),
    /// Foi minimizada, maximizada ou restaurada nesse meio-tempo.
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
    /// `maximizada` diz como ela estava quando foi pega.
    fn janela(&self, id: isize, maximizada: bool) -> Agora;
    fn levar_janela(&mut self, id: isize, x: i32, y: i32);
    /// Mostra o balão e diz por quantos segundos ele fica.
    fn dizer(&mut self, texto: &str) -> f64;
    fn calar(&mut self);
    /// Põe um brinquedo na tela, saindo deste ponto. Falso se a tela estiver ocupada.
    fn soltar_brinquedo(&mut self, brinquedo: Brinquedo, de: (f64, f64), chao: f64) -> bool;
    fn guardar_brinquedo(&mut self);
    /// O que ele segurava acabou de sair da asa, e daqui em diante voa pela tela.
    fn saiu_da_asa(&mut self, saida: Saida) {
        brinquedos::saiu_da_asa(saida);
    }
    /// Ele já soltou tudo o que ia soltar.
    fn parou_de_soltar(&mut self) {
        brinquedos::parou_de_soltar();
    }
    fn brinquedo_na_tela(&self) -> bool;
    /// Como foi com o último brinquedo, uma vez só. Interrompido, não há placar.
    fn placar(&mut self) -> Option<Placar>;
    /// Prepara a tela para os enfeites de uma travessura que começa neste ponto. Falso se ela
    /// estiver ocupada.
    fn abrir_enfeites(&mut self, onde: (f64, f64)) -> bool {
        enfeites::abrir(onde)
    }
    fn enfeitar(&mut self, enfeite: Enfeite) {
        enfeites::mostrar(enfeite);
    }
    /// Não vem mais nenhum: a tela fecha quando os últimos sumirem.
    fn encerrar_enfeites(&mut self) {
        enfeites::encerrar();
    }
    fn guardar_enfeites(&mut self) {
        enfeites::guardar();
    }
    fn enfeites_na_tela(&self) -> bool {
        enfeites::na_tela()
    }
}

/// Segundos entre uma brincadeira e outra.
const INTERVALO: (f64, f64) = (120.0, 360.0);
/// O mesmo para a primeira, ao abrir o programa.
const PRIMEIRO_INTERVALO: (f64, f64) = (30.0, 90.0);
/// Entre avisar que vai aprontar e a primeira travessura.
const DEPOIS_DO_OI: (f64, f64) = (20.0, 45.0);
/// E depois de desistir no caminho.
const NOVA_TENTATIVA: (f64, f64) = (60.0, 120.0);
/// Chegada a hora, de quanto em quanto tempo ele vê se já pode.
const CONFERENCIA: f64 = 1.0;
/// Quantas conferências ele espera pela brincadeira sorteada antes de contar uma piada.
const PACIENCIA: u32 = 30;
/// Destas, quantas ele só pensa na sorteada. Depois serve a outra travessura também.
const TEIMOSIA: u32 = 8;
/// Segundos sem mouse nem teclado para poder começar.
const SOSSEGO: f64 = 3.0;
/// Depois disto não há ninguém olhando.
const AUSENTE: f64 = 180.0;
/// Segundos sem mouse nem teclado, já a caminho, para poder agarrar.
pub(super) const SOSSEGO_PERTO: f64 = 1.0;

/// O menor pulo que vale a pena.
const PULO_MINIMO: f64 = 20.0;

/// Segundos puxando ou empurrando a janela.
const PUXAO: f64 = 3.0;
/// Segundos fazendo força no ponteiro antes de ele ceder.
const PUXAO_NO_PONTEIRO: f64 = 1.5;
/// Quantas vezes ele faz força nesse tempo.
const TRANCOS: f64 = 3.0;
/// Quantos pixels o ponteiro desce enquanto resiste.
const PESO_NO_PONTEIRO: f64 = 34.0;
/// Depois ele desce até o chão nesta velocidade, em pixels por segundo...
const DESCIDA: f64 = 900.0;
/// ...e é levado para longe nesta, no mínimo, até esta distância.
const FUGA: f64 = 320.0;
const DISTANCIA_DA_FUGA: f64 = 600.0;
/// Segundos para passar o ponteiro da mão levantada para a frente do corpo.
const ABRACO: f64 = 0.3;
/// Quantos pixels a janela anda, em qualquer escala: empurrada de lado e puxada por baixo.
const EMPURRAO: f64 = 120.0;
const PESO_NA_JANELA: f64 = 60.0;
/// Não vale a pena empurrar menos que isto.
const EMPURRAO_MINIMO: f64 = 40.0;
/// Segundos para a janela voltar ao lugar.
pub(super) const VOLTA: f64 = 0.6;

/// Da frente do corpo, de lado, até o meio dos pés.
pub(super) const FRENTE: f64 = 42.0;
/// Do chão até onde ele empurra uma janela e carrega o ponteiro.
pub(super) const PEITO: f64 = 65.0;

/// O mouse andando mais rápido que isto (pixels em um piscar de olhos) solta o Pingo.
const FIRME: f64 = 40.0;
/// Esse piscar de olhos, em segundos.
const MEMORIA: f64 = 0.12;
/// Devagar ele vai junto, mas só até esta distância.
const PASSEIO_MAXIMO: f64 = 160.0;
/// O ponteiro só pode sair isto do lugar enquanto o Pingo vai até ele.
const TOLERANCIA: f64 = 24.0;

/// Segundos que cada parte pode durar antes de ele desistir.
pub(super) const LIMITE_CAMINHO: f64 = 12.0;
const LIMITE_PULO: f64 = 3.0;
pub(super) const LIMITE_COMENTARIO: f64 = 20.0;
/// Uma janela minimizada no meio da brincadeira é devolvida se reaparecer até aqui.
const LIMITE_GUARDADA: f64 = 600.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Oi,
    Piada,
    Ponteiro,
    Janela,
    Brinquedo(Brinquedo),
    PegaPega,
    Travessura(Travessura),
}

/// Os jogos para a pessoa brincar junto. Nenhum mexe no ponteiro nem nas janelas.
const JOGOS: [Tipo; 4] = [
    Tipo::Brinquedo(Brinquedo::Bolhas),
    Tipo::Brinquedo(Brinquedo::Bola),
    Tipo::Brinquedo(Brinquedo::Aviao),
    Tipo::PegaPega,
];
/// Segundos tentando se levantar para uma brincadeira pedida.
const LIMITE_PEDIDA: f64 = 6.0;
/// Do chão ao bico.
const BICO: f64 = 82.0;
/// Quantas vezes ele molha a argola e sopra.
const SOPROS: f64 = 3.0;
/// Segundos que ele tem para se levantar antes de soltar o brinquedo.
const LEVANTAR: f64 = 6.0;
/// Segundos que ele fica parado vendo o brinquedo voar.
const ASSISTIR: f64 = 6.0;

/// Uma janela fora do lugar por culpa do Pingo.
#[derive(Clone, Debug)]
pub(super) struct Emprestada {
    id: isize,
    original: Retangulo,
    maximizada: bool,
    /// Cantos em que ele já pediu para o Windows deixar a janela.
    pedidos: Vec<(i32, i32)>,
}

impl Emprestada {
    pub(super) fn nova(vista: &Vista) -> Emprestada {
        let original = vista.inteira;
        let pedidos = vec![(original.esquerda, original.topo)];
        Emprestada { id: vista.id, original, maximizada: vista.maximizada, pedidos }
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

    pub(super) fn levar(&mut self, dx: i32, dy: i32, pc: &mut impl Computador) {
        let canto = (self.original.esquerda + dx, self.original.topo + dy);
        if self.pedidos.last() != Some(&canto) {
            self.pedidos.push(canto);
            pc.levar_janela(self.id, canto.0, canto.1);
        }
    }

    fn agora(&self, pc: &impl Computador) -> Agora {
        pc.janela(self.id, self.maximizada)
    }

    pub(super) fn fora_do_lugar(&self) -> bool {
        self.pedidos.last() != self.pedidos.first()
    }

    /// Quanto ela está longe do lugar.
    pub(super) fn desvio(&self) -> (i32, i32) {
        let (x, y) = self.pedidos[self.pedidos.len() - 1];
        (x - self.original.esquerda, y - self.original.topo)
    }

    /// Alguém a fechou, moveu, minimizou ou travou.
    pub(super) fn saiu_do_controle(&self, pc: &impl Computador) -> bool {
        match self.agora(pc) {
            Agora::Livre(agora) => self.mexida(&agora),
            _ => true,
        }
    }

    /// Leva-a de volta aos poucos; ela saiu de `de` há `passou` segundos. Verdadeiro quando não há
    /// mais nada a fazer.
    pub(super) fn devolver(&mut self, de: (i32, i32), passou: f64, pc: &mut impl Computador) -> bool {
        match self.agora(pc) {
            Agora::Livre(agora) if self.mexida(&agora) => true,
            // No meio de um clique a janela não pode sair de baixo do mouse.
            Agora::Livre(_) if pc.botao_apertado() => false,
            Agora::Livre(_) => {
                let resta = 1.0 - suave(passou / VOLTA);
                let parte = |d: i32| (d as f64 * resta).round() as i32;
                self.levar(parte(de.0), parte(de.1), pc);
                passou >= VOLTA
            }
            Agora::Travada(agora) => {
                // O pedido fica na fila e vale quando o programa voltar a responder.
                if !self.mexida(&agora) {
                    self.levar(0, 0, pc);
                }
                true
            }
            Agora::Guardada => passou > LIMITE_GUARDADA,
            Agora::Fora => true,
        }
    }

    /// De volta ao lugar na hora, se ninguém mais mexeu nela.
    pub(super) fn devolver_ja(&mut self, pc: &mut impl Computador) {
        if let Agora::Livre(agora) | Agora::Travada(agora) = self.agora(pc)
            && !self.mexida(&agora)
        {
            self.levar(0, 0, pc);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Jeito {
    /// Pula e puxa para baixo com o peso do corpo.
    Pendurado,
    /// Empurra andando para este lado.
    Empurrando(Lado),
    /// Pega no chão mesmo e foge para este lado.
    DoChao(Lado),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fase {
    Indo,
    Pulando,
    Puxando,
    /// Corre com o ponteiro: de onde ele e o ponteiro saíram, para que lado e até que distância.
    Fugindo {
        inicio: f64,
        ponteiro: (f64, f64),
        lado: Lado,
        distancia: f64,
    },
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
    /// Onde a mão pega.
    pega: (f64, f64),
    /// Quantos pixels a janela vai andar.
    forca: f64,
    /// Quanto o usuário andou com o mouse desde que o ponteiro foi pego.
    desvio: (f64, f64),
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
pub struct Vigia {
    pub(super) mouse: (i32, i32),
    uso: u32,
    /// Quanto o mouse andou no último piscar de olhos.
    forca: f64,
    teclas: f64,
    conferencia: f64,
}

pub struct Notou {
    /// Quanto o usuário andou com o mouse desde a última olhada.
    pub(super) andou: (i32, i32),
    pub(super) firme: bool,
    /// Clicou, digitou, ou abriu algo em tela cheia.
    pub ocupado: bool,
}

impl Vigia {
    pub fn novo(pc: &impl Computador) -> Vigia {
        Vigia { mouse: pc.mouse(), uso: pc.ultimo_uso(), forca: 0.0, teclas: 0.0, conferencia: 0.0 }
    }

    pub fn olhar(&mut self, dt: f64, escala: f64, pc: &impl Computador) -> Notou {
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

/// Ele está encenando o gesto que põe o brinquedo na tela.
struct Soltando {
    anim: Anim,
    /// -1 se o brinquedo vai para a esquerda, onde há mais tela.
    lado: f64,
    /// O último quadro visto.
    antes: Option<usize>,
    /// Segundos que faltam para o gesto começar.
    espera: f64,
    soltou: bool,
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
    /// Há um brinquedo na tela.
    brinquedo: bool,
    soltando: Option<Soltando>,
    pega_pega: Option<PegaPega>,
    travessura: Option<Arte>,
    /// Pedida pela pessoa, e por quantos segundos ele ainda tenta começar.
    pedida: Option<(Tipo, f64)>,
    /// A pessoa não disse qual: se uma não der, vale outra.
    qualquer: bool,
    /// Os jogos que ainda não saíram, quando a pessoa pede qualquer um.
    jogos: Vec<Tipo>,
    acaso: Acaso,
}

/// Se este quadro passou desde a última olhada. A animação pode ter dado a volta.
fn passou_por(antes: Option<usize>, agora: usize, quadro: usize) -> bool {
    match antes {
        None => quadro <= agora,
        Some(antes) if antes <= agora => (antes + 1..=agora).contains(&quadro),
        Some(antes) => quadro > antes || quadro <= agora,
    }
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
            brinquedo: false,
            soltando: None,
            pega_pega: None,
            travessura: None,
            pedida: None,
            qualquer: false,
            jogos: Vec::new(),
            acaso: Acaso(semente | 1),
        };
        nova.agendar(PRIMEIRO_INTERVALO);
        // Começa por uma travessura: quem deixou ligado não quer só piada.
        (nova.proxima, nova.saco) = (Tipo::Ponteiro, vec![Tipo::Janela, JOGOS[0]]);
        nova.saco.extend(
            [Travessura::Chute, Travessura::Pescaria, Travessura::CamaElastica].map(Tipo::Travessura),
        );
        nova
    }

    pub fn ligar(&mut self, ligada: bool, pingo: &mut Pingo, pc: &mut impl Computador) {
        self.parar(pingo, pc);
        if ligada && !self.ligada {
            // Avisa logo que está valendo e como se soltar.
            (self.proxima, self.falta) = (Tipo::Oi, 0.0);
        }
        // O que pode sair em `pedir` depende disto.
        self.jogos.clear();
        self.ligada = ligada;
    }

    /// Para na hora, com tudo de volta no lugar.
    pub fn parar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) {
        pc.calar();
        if self.brinquedo || self.pega_pega.take().is_some() {
            pc.guardar_brinquedo();
            self.brinquedo = false;
            self.desistir_de_soltar(pingo);
            pingo.largar();
            self.agendar(INTERVALO);
        }
        if let Some(travessura) = self.travessura.take() {
            travessura.parar(pingo, pc);
            self.agendar(INTERVALO);
        }
        let Some(mut atual) = self.atual.take() else { return };
        pingo.largar();
        if let Some(janela) = &mut atual.janela {
            janela.devolver_ja(pc);
        }
        self.agendar(INTERVALO);
    }

    /// A pessoa pediu esta, ou uma qualquer. Vale mesmo com as brincadeiras desligadas, mas aí só as
    /// pedidas pelo nome mexem no ponteiro e nas janelas. Começa assim que ele estiver em pé e quieto.
    pub fn pedir(&mut self, tipo: Option<Tipo>) {
        self.qualquer = tipo.is_none();
        let tipo = tipo.unwrap_or_else(|| {
            if self.jogos.is_empty() {
                self.jogos = JOGOS.to_vec();
                if self.ligada {
                    self.jogos.extend(TRAVESSURAS.map(Tipo::Travessura));
                }
            }
            let i = sortear(&self.jogos, &mut self.acaso);
            self.jogos.swap_remove(i)
        });
        self.pedida = Some((tipo, LIMITE_PEDIDA));
    }

    /// Falso se ainda não há nada pedido, ou se não dá para começar já.
    fn atender(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        let Some((tipo, resta)) = &mut self.pedida else { return false };
        if !pingo.sossegado() && !pingo.brincando() {
            return false;
        }
        *resta -= dt;
        let tipo = if *resta > 0.0 { *tipo } else { Tipo::Piada };
        self.parar(pingo, pc);
        if pc.brinquedo_na_tela() {
            // O anterior ainda está sendo guardado.
            pc.guardar_brinquedo();
        } else if pc.enfeites_na_tela() {
            pc.guardar_enfeites();
        } else if self.brincar_de(tipo, pingo, pc) {
            self.pedida = None;
        }
        true
    }

    /// Falso se ele ainda está se levantando, ou esperando a pessoa soltar o mouse.
    fn brincar_de(&mut self, tipo: Tipo, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        match tipo {
            Tipo::PegaPega | Tipo::Travessura(_) if !pingo.livre() => {
                if pingo.sentado() {
                    pingo.preparar();
                } else {
                    // Larga o computador, se estiver programando.
                    pingo.ficar_quieto(0.5);
                }
                return false;
            }
            Tipo::PegaPega => {
                pingo.marcar_lugar();
                self.pega_pega = Some(PegaPega::novo(pc));
                self.dizer_uma(&piadas::PEGA_PEGA, pingo, pc);
            }
            Tipo::Travessura(_) if pc.botao_apertado() => return false,
            Tipo::Travessura(qual) => {
                if pc.ocupado() {
                    return self.brincar_de(Tipo::Piada, pingo, pc);
                }
                let Some(mut arte) = Arte::planejar(qual, true, pingo, &mut self.acaso, pc) else {
                    if self.qualquer {
                        self.pedir(None);
                        return false;
                    }
                    let da_janela = !matches!(qual, Travessura::Pescaria | Travessura::Chute);
                    let frase = if da_janela { piadas::SEM_JANELA } else { piadas::SEM_PONTEIRO };
                    pingo.ficar_quieto(pc.dizer(frase));
                    return true;
                };
                if !arte.comecar(pingo, pc) {
                    return self.brincar_de(Tipo::Piada, pingo, pc);
                }
                self.travessura = Some(arte);
            }
            Tipo::Brinquedo(brinquedo) => {
                let (cena, mundo) = (pingo.cena(), *pingo.mundo());
                let bico = (cena.x, cena.y - BICO * mundo.escala);
                if !pc.soltar_brinquedo(brinquedo, bico, mundo.chao) {
                    return self.brincar_de(Tipo::Piada, pingo, pc);
                }
                self.brinquedo = true;
                let lado =
                    if cena.x > (mundo.esquerda + mundo.direita) / 2.0 { Lado::Esq } else { Lado::Dir };
                let (anim, frases) = match brinquedo {
                    Brinquedo::Bolhas => (Anim::Bolhas(lado), &piadas::BOLHAS),
                    Brinquedo::Bola => (Anim::Bola, &piadas::BOLA),
                    Brinquedo::Aviao => (Anim::Aviaozinho, &piadas::AVIAO),
                };
                pc.dizer(frases[sortear(frases, &mut self.acaso)]);
                // Para no fim de uma volta inteira, e não no meio de um sopro.
                let ficha = anim.ficha();
                let volta = ficha.quadros as f64 / ficha.fps;
                let segundos = if brinquedo == Brinquedo::Bolhas { (SOPROS - 0.5) * volta } else { 0.0 };
                pingo.atuar(anim, segundos);
                self.soltando =
                    Some(Soltando { anim, lado: lado.sinal(), antes: None, espera: LEVANTAR, soltou: false });
            }
            _ => {
                pingo.ficar_quieto(pc.dizer(self.piadas.proxima(&mut self.acaso)));
                self.agendar(INTERVALO);
            }
        }
        true
    }

    fn dizer_uma(&mut self, frases: &[&str], pingo: &mut Pingo, pc: &mut impl Computador) {
        pingo.ficar_quieto(pc.dizer(frases[sortear(frases, &mut self.acaso)]));
    }

    /// Avisa a tela no quadro exato em que cada coisa sai da asa dele. Se ele for arrastado, levar
    /// um soco ou parar por qualquer motivo, nada mais sai.
    fn soltar(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) {
        let Some(s) = &mut self.soltando else { return };
        let cena = pingo.cena();
        if cena.anim == s.anim {
            let escala = pingo.mundo().escala;
            for p in s.anim.ficha().solta.iter().filter(|p| passou_por(s.antes, cena.quadro, p.quadro)) {
                s.soltou = true;
                pc.saiu_da_asa(Saida {
                    x: cena.x + p.x * escala,
                    y: cena.y + p.y * escala,
                    raio: p.raio * escala,
                    lado: s.lado,
                });
            }
            s.antes = Some(cena.quadro);
            return;
        }
        s.espera -= dt;
        if s.antes.is_none() && s.espera > 0.0 && pingo.atuando() {
            return;
        }
        if s.soltou {
            pc.parou_de_soltar();
        } else {
            pc.guardar_brinquedo();
        }
        self.soltando = None;
        if pingo.livre() {
            pingo.ficar_quieto(ASSISTIR);
        }
    }

    /// O brinquedo saiu da tela antes da hora: ele não fica soprando para ninguém.
    fn desistir_de_soltar(&mut self, pingo: &mut Pingo) {
        if let Some(s) = self.soltando.take() {
            pingo.largar_o_ato(s.anim);
        }
    }

    /// Cuida do brinquedo ou do pega-pega em andamento. Falso se não há nenhum.
    fn jogar(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        if self.brinquedo {
            // Nesta ordem: o placar é anotado antes de o brinquedo sair da tela.
            let acabou = !pc.brinquedo_na_tela();
            if acabou {
                self.desistir_de_soltar(pingo);
            } else {
                self.soltar(dt, pingo, pc);
            }
            if let Some(placar) = pc.placar() {
                self.brinquedo = false;
                self.contar_como_foi(piadas::placar(placar), pingo, pc);
            } else if acabou {
                self.brinquedo = false;
                self.agendar(INTERVALO);
            }
            return true;
        }
        let Some(pega_pega) = &mut self.pega_pega else { return false };
        match pega_pega.tique(dt, pingo, &mut self.acaso, pc) {
            Andamento::Jogando => {}
            Andamento::Interrompido => self.parar(pingo, pc),
            Andamento::Acabou(pegadas) => {
                self.pega_pega = None;
                pingo.largar();
                self.contar_como_foi(piadas::pegadas(pegadas, VEZES), pingo, pc);
            }
        }
        true
    }

    fn contar_como_foi(
        &mut self,
        (texto, foi_bem): (String, bool),
        pingo: &mut Pingo,
        pc: &mut impl Computador,
    ) {
        let segundos = pc.dizer(&texto);
        if foi_bem {
            pingo.festejar();
        } else {
            pingo.ficar_quieto(segundos);
        }
        self.agendar(INTERVALO);
    }

    pub fn tique(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) {
        if self.atender(dt, pingo, pc) || self.jogar(dt, pingo, pc) {
            return;
        }
        if let Some(mut atual) = self.atual.take() {
            if atual.tique(dt, pingo, pc) {
                self.atual = Some(atual);
            } else {
                // Desistir no caminho não conta como brincadeira.
                self.agendar(if atual.pegou { INTERVALO } else { NOVA_TENTATIVA });
            }
            return;
        }
        if let Some(mut arte) = self.travessura.take() {
            if arte.tique(dt, pingo, pc) {
                self.travessura = Some(arte);
            } else {
                self.agendar(if arte.pegou { INTERVALO } else { NOVA_TENTATIVA });
            }
            return;
        }
        pingo.travesso(self.ligada);
        if !self.ligada {
            return;
        }
        if pingo.livre() && pingo.reclamar_do_tombo() && !pc.ocupado() {
            let frase = piadas::DERRUBADO[sortear(&piadas::DERRUBADO, &mut self.acaso)];
            pingo.ficar_quieto(pc.dizer(frase));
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
        if matches!(self.proxima, Tipo::Ponteiro | Tipo::Janela) && self.paciencia > 0 {
            self.paciencia -= 1;
            let ponteiro = |pc: &_| ir_ao_ponteiro(pingo, pc);
            let janela = |pc: &_| ir_a_uma_janela(pingo, pc);
            let serve_outra = self.paciencia < PACIENCIA - TEIMOSIA;
            let nova = match self.proxima {
                Tipo::Ponteiro => ponteiro(pc).or_else(|| janela(pc).filter(|_| serve_outra)),
                _ => janela(pc).or_else(|| ponteiro(pc).filter(|_| serve_outra)),
            };
            // Se ainda não dá, tenta de novo na próxima conferência.
            let Some(mut nova) = nova else { return };
            if !pingo.livre() {
                // Sentado, primeiro ele se levanta.
                return pingo.preparar();
            }
            let frases = if nova.janela.is_some() { &piadas::JANELA[..] } else { &piadas::PONTEIRO };
            nova.comentario = Some(frases[sortear(frases, &mut self.acaso)]);
            nova.ao_soltar = piadas::SOLTOU[sortear(&piadas::SOLTOU, &mut self.acaso)];
            pingo.correr_ate(nova.pes(pingo.mundo().escala));
            self.atual = Some(nova);
            return;
        }
        if let (Tipo::Travessura(qual), 1..) = (self.proxima, self.paciencia) {
            self.paciencia -= 1;
            let serve_outra = self.paciencia < PACIENCIA - TEIMOSIA;
            let outras = TRAVESSURAS.into_iter().filter(|&t| serve_outra && t != qual);
            let nova = std::iter::once(qual)
                .chain(outras)
                .find_map(|qual| Arte::planejar(qual, false, pingo, &mut self.acaso, pc));
            let Some(mut nova) = nova else { return };
            if !pingo.livre() {
                return pingo.preparar();
            }
            if nova.comecar(pingo, pc) {
                self.travessura = Some(nova);
            }
            return;
        }
        if self.proxima == Tipo::Oi {
            pingo.ficar_quieto(pc.dizer(piadas::OI));
            self.agendar(DEPOIS_DO_OI);
            // Quem acabou de ligar quer ver uma travessura.
            self.proxima = Tipo::Ponteiro;
            return;
        }
        let tipo = if self.paciencia > 0 && pc.ponteiro_visivel() { self.proxima } else { Tipo::Piada };
        self.paciencia = self.paciencia.saturating_sub(1);
        self.brincar_de(tipo, pingo, pc);
    }

    fn agendar(&mut self, (min, max): (f64, f64)) {
        self.falta = self.acaso.entre(min, max) / pressa() as f64;
        self.paciencia = PACIENCIA;
        if self.saco.is_empty() {
            self.saco = vec![Tipo::Piada, Tipo::Ponteiro, Tipo::Janela];
            self.saco.extend(JOGOS);
            self.saco.extend(TRAVESSURAS.map(Tipo::Travessura));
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
            forca: PESO_NA_JANELA,
            desvio: (0.0, 0.0),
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
        if notou.ocupado || !pingo.brincando() || self.janela.as_ref().is_some_and(|j| j.saiu_do_controle(pc))
        {
            return self.desistir(pingo, pc);
        }
        if matches!(self.fase, Fase::Puxando | Fase::Fugindo { .. }) {
            return match &self.janela {
                _ if notou.firme => self.soltar(pingo, pc),
                Some(_) => self.puxar(pingo, pc),
                None => self.roubar(notou.andou, pingo, pc),
            };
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
                    Jeito::Empurrando(_) | Jeito::DoChao(_) => self.agarrar(pingo),
                }
            }
            Fase::Pulando if pingo.pendurado() => self.agarrar(pingo),
            _ => {}
        }
        true
    }

    /// Onde os pés precisam estar para a mão alcançar.
    fn pes(&self, escala: f64) -> f64 {
        match self.jeito {
            Jeito::Pendurado => self.pega.0 + mao_ate_os_pes().0 * escala,
            Jeito::Empurrando(_) => self.pega.0,
            Jeito::DoChao(lado) => self.pega.0 - lado.sinal() * FRENTE * escala,
        }
    }

    fn agarrar(&mut self, pingo: &Pingo) {
        self.pegou = true;
        if self.janela.is_none() {
            // Onde o ponteiro está agora, para ele não dar um salto.
            self.pega = (self.vigia.mouse.0 as f64, self.vigia.mouse.1 as f64);
        }
        match self.jeito {
            Jeito::DoChao(lado) => self.fugir(lado, pingo),
            _ => self.mudar(Fase::Puxando),
        }
    }

    /// Sai correndo com o ponteiro.
    fn fugir(&mut self, lado: Lado, pingo: &Pingo) {
        let inicio = pingo.cena().x;
        let ponteiro = (self.vigia.mouse.0 as f64, self.vigia.mouse.1 as f64);
        let distancia = espaco(inicio, lado, pingo).min(DISTANCIA_DA_FUGA);
        self.desvio = (0.0, 0.0);
        self.mudar(Fase::Fugindo { inicio, ponteiro, lado, distancia });
    }

    fn mudar(&mut self, fase: Fase) {
        self.fase = fase;
        self.passou = 0.0;
    }

    /// Leva o ponteiro: faz força pendurado nele, desce com ele até o chão e foge correndo.
    fn roubar(&mut self, andou: (i32, i32), pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        // O usuário continua mandando: o que ele anda se soma ao que o Pingo faz.
        self.desvio.0 += andou.0 as f64;
        self.desvio.1 += andou.1 as f64;
        if f64::hypot(self.desvio.0, self.desvio.1) > PASSEIO_MAXIMO {
            return self.soltar(pingo, pc);
        }
        let mundo = *pingo.mundo();
        let escala = mundo.escala;
        let (x, y);
        if let Fase::Fugindo { inicio, ponteiro, lado, distancia } = self.fase {
            let velocidade = pingo.pressa().max(FUGA);
            let anda = velocidade * self.passou;
            if anda >= distancia {
                return self.acabar(pingo, pc);
            }
            let (min, max) = pingo.alcance();
            let corpo = (inicio + lado.sinal() * anda + self.desvio.0).clamp(min, max);
            pingo.fugir(lado, corpo, velocidade);
            let abraco = suave(self.passou / ABRACO);
            let frente = corpo + lado.sinal() * FRENTE * escala;
            x = ponteiro.0 + (frente - ponteiro.0) * abraco;
            y = ponteiro.1 + (mundo.chao - PEITO * escala - ponteiro.1) * abraco;
        } else {
            let chao = mundo.chao - mao_ate_os_pes().1 * escala;
            let peso = PESO_NO_PONTEIRO * escala * esforco(self.passou / PUXAO_NO_PONTEIRO);
            let alto = (self.pega.1 + self.desvio.1 + peso).min(chao);
            let cede = (chao - self.pega.1).max(0.0) / DESCIDA + 0.2;
            let descida = (self.passou - PUXAO_NO_PONTEIRO) / cede;
            x = self.pega.0 + self.desvio.0 + 4.0 * escala * (self.passou * TAU / 1.4).sin();
            y = alto + (chao - alto) * suave(descida);
            if !ao_alcance(x, y, &mundo) {
                return self.acabar(pingo, pc);
            }
            pingo.segurar(x.round(), y.round());
            if descida >= 1.0 {
                self.fugir(mais_espaco(pingo), pingo);
                return true;
            }
        }
        let onde = (x.round() as i32, y.round() as i32);
        if onde != self.vigia.mouse && !pc.levar_mouse(onde.0, onde.1) {
            return self.acabar(pingo, pc);
        }
        // O próximo movimento do usuário conta a partir daqui.
        self.vigia.mouse = onde;
        true
    }

    fn puxar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        if self.passou >= PUXAO {
            return self.acabar(pingo, pc);
        }
        let Some(janela) = &mut self.janela else { return false };
        let anda = (self.forca * esforco(self.passou / PUXAO)).round();
        match self.jeito {
            Jeito::Empurrando(lado) => {
                janela.levar((lado.sinal() * anda) as i32, 0, pc);
                pingo.empurrar(lado, self.pega.0 + lado.sinal() * anda);
            }
            _ => {
                janela.levar(0, anda as i32, pc);
                pingo.segurar(self.pega.0, self.pega.1 + anda);
            }
        }
        true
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
                let de = janela.desvio();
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
        if !janela.devolver(de, self.passou, pc) {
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
pub(super) fn ao_alcance(x: f64, y: f64, mundo: &Mundo) -> bool {
    let pes = y + mao_ate_os_pes().1 * mundo.escala;
    x >= mundo.esquerda && x < mundo.direita && y >= mundo.topo && pes <= mundo.chao + 0.5
}

/// Os pés cabem em `x`?
pub(super) fn da_para_ir(x: f64, pingo: &Pingo) -> bool {
    let (min, max) = pingo.alcance();
    (min..=max).contains(&x)
}

/// Quanto dá para andar de `x` até a lateral da tela.
pub(super) fn espaco(x: f64, lado: Lado, pingo: &Pingo) -> f64 {
    let (min, max) = pingo.alcance();
    if lado == Lado::Dir { (max - x).max(0.0) } else { (x - min).max(0.0) }
}

/// O lado em que há mais tela para correr.
fn mais_espaco(pingo: &Pingo) -> Lado {
    let x = pingo.cena().x;
    if espaco(x, Lado::Dir, pingo) >= espaco(x, Lado::Esq, pingo) { Lado::Dir } else { Lado::Esq }
}

fn ir_ao_ponteiro(pingo: &Pingo, pc: &impl Computador) -> Option<Brincadeira> {
    let mundo = pingo.mundo();
    let (e, x, y) = (mundo.escala, pc.mouse().0 as f64, pc.mouse().1 as f64);
    let na_tela = x >= mundo.esquerda && x < mundo.direita && y >= mundo.topo && y < mundo.chao;
    if !na_tela || !pc.ponteiro_visivel() {
        return None;
    }
    let alto = ao_alcance(x, y + PULO_MINIMO * e, mundo);
    if alto && da_para_ir(x + mao_ate_os_pes().0 * e, pingo) {
        return Some(Brincadeira::nova(None, Jeito::Pendurado, (x, y), pc));
    }
    // Baixo demais para pular: pega de pé, já virado para onde vai correr.
    let meio = (mundo.esquerda + mundo.direita) / 2.0;
    let lado = if x < meio { Lado::Dir } else { Lado::Esq };
    let da = !alto && da_para_ir(x - lado.sinal() * FRENTE * e, pingo);
    da.then(|| Brincadeira::nova(None, Jeito::DoChao(lado), (x, y), pc))
}

fn ir_a_uma_janela(pingo: &Pingo, pc: &impl Computador) -> Option<Brincadeira> {
    let (vista, jeito, pega) = escolher_janela(&pc.janelas(), pingo)?;
    let mut nova = Brincadeira::nova(Some(Emprestada::nova(&vista)), jeito, pega, pc);
    if let Jeito::Empurrando(lado) = jeito {
        nova.forca = espaco(pega.0, lado, pingo).min(EMPURRAO);
    }
    Some(nova)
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
        let peito = mundo.chao - PEITO * e;
        if vista.maximizada {
            // As bordas ficam na beira da tela: encosta de um lado e empurra para dentro.
            let (min, max) = pingo.alcance();
            for (lado, pes) in [(Lado::Dir, min), (Lado::Esq, max)] {
                if a_vista(pes, peito) && a_vista(pes, peito - 45.0 * e) {
                    opcoes.push((pes, Jeito::Empurrando(lado), (pes.round(), peito)));
                }
            }
        }
        // De lado, a borda precisa passar na frente do corpo dele.
        for (lado, borda, dentro) in
            [(Lado::Dir, r.esquerda as f64, 3.0), (Lado::Esq, r.direita as f64, -4.0)]
        {
            let pes = if lado == Lado::Dir { borda - FRENTE * e } else { borda + FRENTE * e };
            let alta = a_vista(borda + dentro, peito) && a_vista(borda + dentro, peito - 45.0 * e);
            let cabe = !vista.maximizada && espaco(pes, lado, pingo) >= EMPURRAO_MINIMO;
            if alta && cabe && da_para_ir(pes, pingo) {
                opcoes.push((pes, Jeito::Empurrando(lado), (pes.round(), peito)));
            }
        }
        // Por baixo, ele se pendura na borda no ponto mais perto dele.
        // A mão passa um pouco da borda, para segurar nela.
        let (dx, base) = (mao_ate_os_pes().0 * e, r.base as f64 - 4.0 * e);
        let (min, max) = (r.esquerda as f64 + 40.0 * e, r.direita as f64 - 40.0 * e);
        if min < max && !vista.maximizada {
            let (chao_min, chao_max) = pingo.alcance();
            let mao = (aqui.clamp(chao_min, chao_max) - dx).clamp(min, max);
            let cabe = ao_alcance(mao, base, mundo)
                && ao_alcance(mao, base + PESO_NA_JANELA.max(PULO_MINIMO * e), mundo);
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

pub(super) fn suave(t: f64) -> f64 {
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
    use super::super::estado::Modo;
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
        soltos: Vec<Brinquedo>,
        /// O que saiu da asa.
        saidas: Vec<Saida>,
        parou: bool,
        /// A tela não aceita brinquedos.
        cheia: bool,
        na_tela: bool,
        placar: Option<Placar>,
        enfeites: Vec<Enfeite>,
        com_enfeites: bool,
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
        fn janela(&self, id: isize, _: bool) -> Agora {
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
        fn soltar_brinquedo(&mut self, brinquedo: Brinquedo, _: (f64, f64), _: f64) -> bool {
            if !self.cheia {
                self.soltos.push(brinquedo);
                self.na_tela = true;
                self.parou = false;
            }
            !self.cheia
        }
        fn guardar_brinquedo(&mut self) {
            self.na_tela = false;
        }
        fn saiu_da_asa(&mut self, saida: Saida) {
            assert!(!self.parou, "nada sai depois que ele parou");
            self.saidas.push(saida);
        }
        fn parou_de_soltar(&mut self) {
            self.parou = true;
        }
        fn brinquedo_na_tela(&self) -> bool {
            self.na_tela
        }
        fn placar(&mut self) -> Option<Placar> {
            self.placar.take()
        }
        fn abrir_enfeites(&mut self, _: (f64, f64)) -> bool {
            self.com_enfeites = !self.cheia;
            !self.cheia
        }
        fn enfeitar(&mut self, enfeite: Enfeite) {
            self.enfeites.push(enfeite);
        }
        fn encerrar_enfeites(&mut self) {
            self.com_enfeites = false;
        }
        fn guardar_enfeites(&mut self) {
            self.com_enfeites = false;
        }
        fn enfeites_na_tela(&self) -> bool {
            self.com_enfeites
        }
    }

    fn em(r: Retangulo, x: i32, y: i32) -> Retangulo {
        Retangulo { esquerda: x, topo: y, direita: x + r.direita - r.esquerda, base: y + r.base - r.topo }
    }

    fn vista(id: isize, r: Retangulo) -> Vista {
        Vista { id, inteira: r, visivel: r, comum: true, maximizada: false, assento: true }
    }

    struct Cenario {
        b: Brincadeiras,
        p: Pingo,
        pc: Falso,
    }

    impl Cenario {
        /// Pingo em pé no chão, ninguém usando o computador, e a hora de brincar chegou.
        fn novo(tipo: Tipo) -> Cenario {
            Cenario::em(MUNDO, tipo)
        }

        fn em(mundo: Mundo, tipo: Tipo) -> Cenario {
            let mut p = Pingo::novo(vec![mundo], Modo::Passear, 3);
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
                soltos: vec![],
                saidas: vec![],
                parou: false,
                cheia: false,
                na_tela: false,
                placar: None,
                enfeites: vec![],
                com_enfeites: false,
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
            for _ in 0..10 * 60 * 60 {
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
            ("ponteiro na barra de tarefas", |pc| pc.mouse.1 = 1050),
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
    fn puxa_o_ponteiro_ate_o_chao_e_foge_com_ele() {
        for fps in [30.0, 40.0, 60.0] {
            let mut c = Cenario::novo(Tipo::Ponteiro);
            let mut antes = c.pc.mouse;
            let mut x = antes.0;
            for _ in 0..(20.0 * fps) as usize {
                let mouse = c.pc.mouse;
                c.passo(1.0 / fps);
                let anda = f64::hypot((c.pc.mouse.0 - mouse.0) as f64, (c.pc.mouse.1 - mouse.1) as f64);
                assert!(anda * fps <= 1500.0, "o ponteiro saltou {anda} pixels a {fps} FPS");
                if matches!(c.fase(), Some(Fase::Puxando)) {
                    (antes, x) = (c.pc.mouse, c.pc.mouse.0);
                }
            }
            assert!((antes.1 - 905).abs() <= 3, "a mão parou em {}", antes.1);
            assert!((c.pc.mouse.0 - x).abs() >= 400, "levou de {x} a {}", c.pc.mouse.0);
            assert!((c.pc.mouse.1 - 967).abs() <= 2);
            assert!(c.fase().is_none());
            assert_eq!(c.pc.falas.len(), 1);
            assert!(piadas::PONTEIRO.contains(&&*c.pc.falas[0]));
            let parado = c.pc.movimentos;
            c.segundos(60.0);
            assert_eq!(c.pc.movimentos, parado, "o intervalo é de minutos");
        }
    }

    #[test]
    fn da_para_se_soltar_no_meio_da_fuga() {
        let mut c = Cenario::novo(Tipo::Ponteiro);
        c.ate("fugir", |c| matches!(c.fase(), Some(Fase::Fugindo { .. })));
        c.segundos(0.5);
        c.pc.empurrao = (0, -20);
        c.segundos(0.1);
        assert!(!c.p.brincando());
        let movimentos = c.pc.movimentos;
        c.pc.empurrao = (0, 0);
        c.segundos(6.0);
        assert_eq!(c.pc.movimentos, movimentos);
        assert!(piadas::SOLTOU.contains(&&*c.pc.falas[0]));
    }

    #[test]
    fn reclama_quando_e_derrubado_da_janela() {
        use crate::mascote::estado::Borda;
        let mut c = Cenario::novo(Tipo::Piada);
        c.b.falta = 1e9;
        let mut borda = Borda::inteira(400.0, 1400.0, 500.0);
        c.p.viu_janela(Some(borda), DT);
        c.ate("sentar na janela", |c| c.p.na_janela() && c.p.sentado());
        for _ in 0..12 {
            borda = Borda::inteira(borda.esquerda + 30.0, borda.direita + 30.0, 500.0);
            c.p.viu_janela(Some(borda), DT);
            c.passo(DT);
        }
        assert!(!c.p.na_janela());
        c.p.viu_janela(None, DT);
        c.ate("reclamar", |c| !c.pc.falas.is_empty());
        assert!(piadas::DERRUBADO.contains(&&*c.pc.falas[0]));
        c.segundos(60.0);
        assert_eq!(c.pc.falas.len(), 1);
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
    fn leva_a_janela_um_pouco_e_devolve() {
        let encostada = Retangulo { base: 1032, ..SOLTA };
        for (r, vertical, limite) in [(SOLTA, true, 60), (encostada, false, 120)] {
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
            assert_eq!(maior, limite);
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
        assert_eq!(escolhe(&[vista(1, em(SOLTA, 500, -480))]), Some(1), "alta, mas ele pula");
        assert_eq!(escolhe(&[vista(1, em(SOLTA, 500, -600))]), None, "acima da tela");
        assert_eq!(escolhe(&[vista(1, em(SOLTA, 2500, 200))]), None, "em outro monitor");
    }

    #[test]
    fn parado_ou_no_cantinho_apronta_e_volta_para_o_lugar() {
        for (modo, escala) in [(Modo::Parado, 1.0), (Modo::Cantinho, 1.0), (Modo::Cantinho, 0.5)] {
            for tipo in [Tipo::Ponteiro, Tipo::Janela] {
                let mut c = Cenario::em(Mundo { escala, ..MUNDO }, tipo);
                c.pc.janelas.push(vista(1, SOLTA));
                c.p.escolheu_modo(modo);
                // Espera ele chegar ao canto e sentar.
                c.b.falta = 60.0;
                c.segundos(59.0);
                let lugar = c.p.cena().x;
                c.pc.mouse = (400, 300);
                c.b.falta = 0.0;
                c.ate_puxar();
                c.ate("acabar", |c| c.b.atual.is_none());
                assert!(c.pc.movimentos > 0);
                c.b.ligada = false;
                c.ate("voltar", |c| c.p.cena().x == lugar);
                assert_eq!(c.p.cena().y, MUNDO.chao);
            }
        }
    }

    #[test]
    fn empurra_a_janela_maximizada_e_devolve() {
        let cheia = Retangulo { esquerda: -8, topo: -8, direita: 1928, base: 1040 };
        for escala in [0.5, 1.0, 1.5] {
            let mut c = Cenario::em(Mundo { escala, ..MUNDO }, Tipo::Janela);
            c.pc.janelas.push(Vista { maximizada: true, ..vista(1, cheia) });
            c.ate_puxar();
            c.segundos(2.9);
            let andou = (c.onde().esquerda - cheia.esquerda).abs();
            assert!((80..=130).contains(&andou), "andou {andou}");
            c.ate("acabar", |c| c.b.atual.is_none());
            assert_eq!(c.onde(), cheia);
        }
    }

    #[test]
    fn alcanca_o_ponteiro_em_quase_toda_a_tela() {
        for escala in [0.5, 1.0, 1.5] {
            for mouse in [(200, 60), (960, 20), (1900, 400), (1000, 700), (700, 940), (1500, 1025)] {
                let mut c = Cenario::em(Mundo { escala, ..MUNDO }, Tipo::Ponteiro);
                c.pc.mouse = mouse;
                c.ate("levar o ponteiro", |c| matches!(c.fase(), Some(Fase::Fugindo { .. })));
                c.ate("acabar", |c| c.b.atual.is_none());
                assert_eq!(c.pc.falas.len(), 1, "{mouse:?}");
            }
        }
    }

    #[test]
    fn sem_nada_ao_alcance_acaba_contando_uma_piada() {
        let mut c = Cenario::novo(Tipo::Janela);
        for _ in 0..100 {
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
            c.pc.na_tela = false;
            let jogava = c.b.pega_pega.is_some();
            c.segundos(1.0);
            // O fim do pega-pega vem logo depois do convite.
            if c.pc.falas.len() > falas && !jogava {
                quando.push(s);
            }
        }
        // Umas 55 em quatro horas, e nunca menos de dois minutos entre duas.
        assert!((30..=100).contains(&quando.len()), "{} em quatro horas", quando.len());
        assert!(quando[0] <= 90, "a primeira travessura vem logo");
        let perto: Vec<_> = quando[1..].windows(2).map(|q| q[1] - q[0]).filter(|s| *s < 120).collect();
        assert!(perto.is_empty(), "{perto:?}");
        assert!(c.pc.movimentos > 0);
        let brinquedos = [Brinquedo::Bolhas, Brinquedo::Bola, Brinquedo::Aviao];
        assert!(brinquedos.iter().all(|b| c.pc.soltos.contains(b)), "{:?}", c.pc.soltos);
    }

    #[test]
    fn solta_o_brinquedo_pedido_mesmo_desligado_e_conta_como_foi() {
        let mut c = Cenario::novo(Tipo::Piada);
        c.b.ligada = false;
        c.b.pedir(Some(Tipo::Brinquedo(Brinquedo::Bolhas)));
        c.segundos(1.0);
        assert_eq!(c.pc.soltos, [Brinquedo::Bolhas]);
        assert!(matches!(c.p.cena().anim, Anim::Bolhas(_)), "{:?}", c.p.cena());
        assert_eq!(c.pc.falas.len(), 1);
        c.segundos(10.0);
        (c.pc.placar, c.pc.na_tela) =
            (Some(Placar { brinquedo: Brinquedo::Bolhas, pontos: 12, total: 18 }), false);
        c.segundos(0.1);
        assert!(c.pc.falas[1].contains("12"), "{:?}", c.pc.falas);
        c.segundos(600.0);
        assert_eq!(c.pc.falas.len(), 2);
    }

    fn soltando(mundo: Mundo, brinquedo: Brinquedo) -> Cenario {
        let mut c = Cenario::em(mundo, Tipo::Piada);
        c.b.ligada = false;
        c.b.pedir(Some(Tipo::Brinquedo(brinquedo)));
        c.passo(DT);
        c
    }

    #[test]
    fn as_bolhas_saem_da_argola_so_enquanto_ele_sopra() {
        for (escala, dt) in [(1.0, DT), (0.5, DT), (1.5, 0.1)] {
            let mut c = soltando(Mundo { escala, ..MUNDO }, Brinquedo::Bolhas);
            let Anim::Bolhas(lado) = c.p.cena().anim else { panic!("{:?}", c.p.cena()) };
            assert_eq!(lado == Lado::Esq, c.p.cena().x > 960.0, "para onde há mais tela");
            let solta = &Anim::Bolhas(lado).ficha().solta;
            let mut parou_em = None;
            for _ in 0..(16.0 / dt) as usize {
                let antes = c.pc.saidas.len();
                c.passo(dt);
                let cena = c.p.cena();
                for s in &c.pc.saidas[antes..] {
                    assert_eq!(cena.anim, Anim::Bolhas(lado), "só sai bolha com a argola na boca");
                    let perto = solta.iter().any(|p| {
                        let onde = (cena.x + p.x * escala, cena.y + p.y * escala);
                        // Um tique longo pula quadros, nunca mais do que cabe nele.
                        let atraso = cena.quadro as f64 - p.quadro as f64;
                        (0.0..=dt * 20.0 + 1.0).contains(&atraso)
                            && f64::hypot(s.x - onde.0, s.y - onde.1) < 0.01
                            && s.raio == p.raio * escala
                    });
                    assert!(perto, "{s:?} em {cena:?}");
                    assert_eq!(s.lado, lado.sinal());
                }
                if c.pc.parou && parou_em.is_none() {
                    parou_em = Some(cena.anim);
                }
            }
            assert_eq!(c.pc.saidas.len(), 18, "escala {escala}, tique de {dt:.3} s");
            assert!(parou_em.is_some_and(|a| a != Anim::Bolhas(lado)), "{parou_em:?}");
        }
    }

    #[test]
    fn a_bola_e_o_aviaozinho_saem_uma_vez_so() {
        for (brinquedo, anim) in [(Brinquedo::Bola, Anim::Bola), (Brinquedo::Aviao, Anim::Aviaozinho)] {
            let mut c = soltando(MUNDO, brinquedo);
            c.ate("sair da asa", |c| !c.pc.saidas.is_empty());
            let (cena, quadro) = (c.p.cena(), anim.ficha().solta[0].quadro);
            assert_eq!((cena.anim, cena.quadro), (anim, quadro));
            c.ate("parar", |c| c.pc.parou);
            // Fica no lugar, vendo o brinquedo voar.
            let x = c.p.cena().x;
            c.segundos(4.0);
            assert_eq!((c.pc.saidas.len(), c.p.cena().x), (1, x), "{brinquedo:?}");
        }
    }

    #[test]
    fn sentado_ele_se_levanta_antes_de_soprar() {
        let mut c = Cenario::novo(Tipo::Piada);
        c.b.ligada = false;
        c.p.escolheu_modo(Modo::Cantinho);
        c.ate("sentar", |c| c.p.sentado() && c.p.sossegado());
        c.b.pedir(Some(Tipo::Brinquedo(Brinquedo::Bolhas)));
        c.ate("soprar", |c| c.pc.saidas.len() == 18);
        assert!(c.pc.na_tela);
    }

    #[test]
    fn arrastado_ele_para_de_soltar() {
        // No meio dos sopros, as bolhas que já saíram ficam.
        let mut c = soltando(MUNDO, Brinquedo::Bolhas);
        c.ate("soprar", |c| c.pc.saidas.len() == 8);
        let cena = c.p.cena();
        c.p.apertou(cena.x, cena.y - 40.0);
        c.p.arrastou(700.0, 300.0);
        c.segundos(8.0);
        assert_eq!((c.pc.saidas.len(), c.pc.parou, c.pc.na_tela), (8, true, true));
        // Antes do primeiro, não há o que ver.
        let mut c = soltando(MUNDO, Brinquedo::Bola);
        c.segundos(0.5);
        c.p.apertou(cena.x, cena.y - 40.0);
        c.p.arrastou(700.0, 300.0);
        c.segundos(4.0);
        assert_eq!((c.pc.saidas.len(), c.pc.na_tela), (0, false));
    }

    #[test]
    fn quando_o_brinquedo_some_ele_nao_continua_soprando() {
        let mut c = soltando(MUNDO, Brinquedo::Bolhas);
        c.ate("soprar", |c| c.pc.saidas.len() == 3);
        c.pc.na_tela = false;
        c.segundos(0.2);
        assert!(!matches!(c.p.cena().anim, Anim::Bolhas(_)), "{:?}", c.p.cena());
        c.segundos(5.0);
        assert_eq!(c.pc.saidas.len(), 3);
    }

    #[test]
    fn outro_pedido_guarda_o_brinquedo_que_estava_na_tela() {
        let mut c = Cenario::novo(Tipo::Piada);
        c.b.ligada = false;
        c.b.pedir(Some(Tipo::Brinquedo(Brinquedo::Bola)));
        c.segundos(5.0);
        c.b.pedir(Some(Tipo::Brinquedo(Brinquedo::Aviao)));
        c.segundos(5.0);
        assert_eq!(c.pc.soltos, [Brinquedo::Bola, Brinquedo::Aviao]);
        // Sem lugar na tela, vale uma piada.
        (c.pc.cheia, c.pc.na_tela) = (true, false);
        c.b.pedir(None);
        c.b.pedir(Some(Tipo::Brinquedo(Brinquedo::Bola)));
        c.segundos(5.0);
        assert_eq!((c.pc.soltos.len(), c.pc.falas.len()), (2, 3));
    }

    #[test]
    fn no_pega_pega_foge_do_mouse_e_volta_para_o_lugar() {
        for modo in [Modo::Passear, Modo::Parado, Modo::Cantinho] {
            let mut c = Cenario::novo(Tipo::Piada);
            c.b.ligada = false;
            c.p.escolheu_modo(modo);
            c.segundos(60.0);
            let lugar = c.p.cena().x;
            c.b.pedir(Some(Tipo::PegaPega));
            c.ate("começar", |c| c.b.pega_pega.is_some());
            let (mut correu, mut mais_longe) = (false, 0.0f64);
            for _ in 0..60 * 60 {
                if c.b.pega_pega.is_none() {
                    break;
                }
                // O mouse vai atrás dele, mais rápido que uma corridinha.
                let falta = c.p.cena().x - c.pc.mouse.0 as f64;
                let anda = falta.clamp(-9.0, 9.0) as i32;
                c.pc.mouse = (c.pc.mouse.0 + anda, 980);
                if anda != 0 {
                    c.pc.uso = c.pc.relogio;
                }
                c.passo(DT);
                correu |= c.p.brincando();
                mais_longe = mais_longe.max((c.p.cena().x - lugar).abs());
            }
            assert!(c.b.pega_pega.is_none() && correu, "{modo:?}");
            assert_eq!(c.pc.falas.last().unwrap(), &piadas::pegadas(Some(VEZES), VEZES).0, "{modo:?}");
            assert!(mais_longe > 200.0 && c.pc.movimentos == 0, "{modo:?}: {mais_longe}");
            if modo != Modo::Passear {
                c.pc.mouse = (900, 200);
                c.ate("voltar", |c| c.p.cena().x == lugar);
            }
        }
    }

    #[test]
    fn digitar_acaba_com_o_pega_pega_sem_comentario() {
        let mut c = Cenario::novo(Tipo::Piada);
        c.b.ligada = false;
        c.b.pedir(Some(Tipo::PegaPega));
        c.ate("começar", |c| c.b.pega_pega.is_some());
        for _ in 0..3 {
            c.pc.uso = c.pc.relogio;
            c.segundos(0.1);
        }
        assert!(c.b.pega_pega.is_none() && c.p.livre());
        assert_eq!(c.pc.falas.len(), 1);
        // E, sem ninguém por perto, ele desiste.
        c.b.pedir(Some(Tipo::PegaPega));
        c.pc.mouse = (c.p.cena().x as i32, 100);
        c.segundos(20.0);
        assert_eq!(c.pc.falas.last().unwrap(), &piadas::pegadas(None, VEZES).0);
    }

    #[test]
    fn faz_forca_aos_trancos_sem_passar_do_limite() {
        let curva: Vec<f64> = (0..=1000).map(|i| esforco(i as f64 / 1000.0)).collect();
        assert!(curva[0].abs() < 1e-9 && (curva[1000] - 1.0).abs() < 1e-9);
        assert!(curva.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(curva.windows(2).any(|c| c[1] < c[0]), "ele deveria perder terreno às vezes");
        assert!(curva.windows(2).all(|c| (c[1] - c[0]).abs() < 0.01));
    }

    /// Uma janela solta com a lateral na altura do peito dele e lugar para ele em cima.
    const ALTA: Retangulo = Retangulo { esquerda: 600, topo: 400, direita: 1300, base: 1000 };

    /// Com o que cada uma mexe, e as frases dela.
    fn sobre(qual: Travessura) -> (bool, &'static [&'static str]) {
        match qual {
            Travessura::Cabecada => (true, &piadas::CABECADA),
            Travessura::CamaElastica => (true, &piadas::CAMA_ELASTICA),
            Travessura::Surfe => (true, &piadas::SURFE),
            Travessura::Pescaria => (false, &piadas::PESCARIA),
            Travessura::Chute => (false, &piadas::CHUTE),
        }
    }

    impl Cenario {
        /// Com o ponteiro longe da janela, para um não atrapalhar o outro.
        fn com_travessura(mundo: Mundo, qual: Travessura) -> Cenario {
            let mut c = Cenario::em(mundo, Tipo::Travessura(qual));
            c.pc.janelas.push(vista(1, ALTA));
            c.pc.mouse = (400, 600);
            c
        }

        /// Até a janela ou o ponteiro estar bem longe do lugar.
        fn ate_mexer(&mut self) {
            let (janela, mouse) = (self.onde(), self.pc.mouse);
            self.ate("mexer", |c| {
                let (a, m) = (c.onde(), c.pc.mouse);
                (a.esquerda - janela.esquerda).abs() + (a.topo - janela.topo).abs() > 12
                    || (m.0 - mouse.0).abs() + (m.1 - mouse.1).abs() > 60
            });
            assert!(self.b.travessura.as_ref().is_some_and(|t| t.pegou));
        }
    }

    #[test]
    fn cada_travessura_mexe_so_no_que_e_dela_e_devolve_tudo() {
        for fps in [30.0, 40.0, 60.0, 144.0] {
            for qual in TRAVESSURAS {
                let mut c = Cenario::com_travessura(MUNDO, qual);
                let (na_janela, frases) = sobre(qual);
                let (mut longe, mut antes) = ((0, 0), (ALTA, (400, 600), c.p.cena()));
                for passo in 0.. {
                    c.passo(1.0 / fps);
                    let (r, m, cena) = (c.onde(), c.pc.mouse, c.p.cena());
                    longe.0 = longe.0.max((r.esquerda - ALTA.esquerda).abs().max((r.topo - ALTA.topo).abs()));
                    longe.1 = longe.1.max((m.0 - 400).abs().max((m.1 - 600).abs()));
                    // Nada dá saltos: nem a janela, nem o ponteiro, nem ele.
                    let anda = |a: (f64, f64), b: (f64, f64)| f64::hypot(a.0 - b.0, a.1 - b.1) * fps;
                    let canto = |r: Retangulo| (r.esquerda as f64, r.topo as f64);
                    let janela = anda(canto(r), canto(antes.0));
                    assert!(janela < 1000.0, "{qual:?} a {fps}: a janela andou a {janela}");
                    let mouse = anda((m.0 as f64, m.1 as f64), (antes.1.0 as f64, antes.1.1 as f64));
                    assert!(mouse < 2800.0, "{qual:?} a {fps}: o ponteiro andou a {mouse}");
                    let corpo = anda((cena.x, cena.y), (antes.2.x, antes.2.y));
                    assert!(corpo < 2800.0, "{qual:?} a {fps}: ele andou a {corpo}");
                    antes = (r, m, cena);
                    if c.b.travessura.is_none() && passo > 5 {
                        break;
                    }
                    assert!((passo as f64) < 30.0 * fps, "{qual:?} não acaba");
                }
                assert_eq!((c.onde(), c.pc.mouse), (ALTA, (400, 600)), "{qual:?} a {fps}");
                assert!(if na_janela {
                    longe.0 >= 25 && longe.1 == 0
                } else {
                    longe.1 > 200 && longe.0 == 0
                });
                assert!(longe.0 <= 100, "{qual:?} levou a janela a {}", longe.0);
                assert!(c.pc.falas.len() == 1 && frases.contains(&&*c.pc.falas[0]), "{:?}", c.pc.falas);
                assert!(!c.pc.enfeites.is_empty() && !c.pc.com_enfeites);
                let parado = c.pc.movimentos;
                c.segundos(60.0);
                assert_eq!(c.pc.movimentos, parado, "o intervalo é de minutos");
            }
        }
    }

    #[test]
    fn a_pessoa_acaba_com_a_travessura_na_hora() {
        type Muda = fn(&mut Falso);
        let casos: [(&str, Muda); 4] = [
            ("mexeu firme", |pc| pc.empurrao = (15, 9)),
            ("clicou", |pc| pc.botao = true),
            ("digitou", |pc| pc.uso = pc.relogio),
            ("abriu um jogo", |pc| pc.ocupado = true),
        ];
        for qual in TRAVESSURAS {
            for (nome, muda) in casos {
                let mut c = Cenario::com_travessura(MUNDO, qual);
                c.ate_mexer();
                let demora = if nome == "abriu um jogo" { CONFERENCIA + 0.1 } else { 0.1 };
                for _ in 0..(demora / DT) as usize {
                    muda(&mut c.pc);
                    c.passo(DT);
                }
                assert!(!c.p.brincando() && !c.pc.com_enfeites, "{qual:?}: {nome}");
                (c.pc.empurrao, c.pc.botao) = ((0, 0), false);
                let (na_janela, mouse) = (sobre(qual).0, c.pc.mouse);
                c.segundos(1.0);
                assert_eq!(c.onde(), ALTA, "{qual:?}: {nome}");
                match nome {
                    // Digitando, ele volta sozinho. Se a pessoa o pegou, ninguém mexe mais nele.
                    "digitou" if !na_janela => assert_eq!(c.pc.mouse, (400, 600), "{qual:?}"),
                    _ => assert_eq!(c.pc.mouse, mouse, "{qual:?}: {nome}"),
                }
                // Antes de comentar ele se refaz do tombo.
                c.segundos(8.0);
                assert_eq!(c.pc.falas.len(), (nome == "mexeu firme") as usize);
            }
        }
    }

    #[test]
    fn parar_a_travessura_poe_tudo_no_lugar_na_hora() {
        for qual in TRAVESSURAS {
            let mut c = Cenario::com_travessura(MUNDO, qual);
            c.ate_mexer();
            c.b.parar(&mut c.p, &mut c.pc);
            assert_eq!((c.onde(), c.pc.mouse), (ALTA, (400, 600)), "{qual:?}");
            assert!(!c.p.brincando() && !c.pc.com_enfeites && c.b.travessura.is_none());
        }
    }

    #[test]
    fn a_janela_que_a_pessoa_leva_ou_fecha_nao_volta() {
        for qual in [Travessura::Cabecada, Travessura::CamaElastica, Travessura::Surfe] {
            let mut c = Cenario::com_travessura(MUNDO, qual);
            c.ate_mexer();
            c.pc.levar_janela(1, 50, 60);
            c.segundos(3.0);
            assert_eq!((c.onde().esquerda, c.onde().topo), (50, 60), "{qual:?}");
            for agora in [Agora::Fora, Agora::Travada(ALTA), Agora::Guardada] {
                let mut c = Cenario::com_travessura(MUNDO, qual);
                c.ate_mexer();
                c.pc.agora = Some(agora);
                c.segundos(0.1);
                assert!(!c.p.brincando(), "{qual:?}: {agora:?}");
                c.pc.agora = None;
                if agora == Agora::Guardada {
                    c.segundos(1.0);
                    assert_eq!(c.onde(), ALTA, "reapareceu e voltou ao lugar");
                }
            }
        }
    }

    #[test]
    fn nenhuma_travessura_serve_em_janela_maximizada_incomum_ou_coberta() {
        for qual in [Travessura::Cabecada, Travessura::CamaElastica, Travessura::Surfe] {
            type Muda = fn(&mut Vec<Vista>);
            let casos: [Muda; 4] = [
                |j| j[0].maximizada = true,
                |j| j[0].comum = false,
                |j| {
                    let na_frente = Retangulo { esquerda: 0, topo: 0, direita: 1920, base: 1032 };
                    j.insert(0, Vista { comum: false, ..vista(2, na_frente) });
                },
                |j| j.clear(),
            ];
            for muda in casos {
                let mut c = Cenario::com_travessura(MUNDO, qual);
                muda(&mut c.pc.janelas);
                c.b.pedir(Some(Tipo::Travessura(qual)));
                c.segundos(5.0);
                assert_eq!(c.pc.falas, [piadas::SEM_JANELA], "{qual:?}");
                assert_eq!(c.pc.movimentos, 0);
            }
        }
    }

    #[test]
    fn a_travessura_pedida_vale_com_as_brincadeiras_desligadas() {
        for qual in TRAVESSURAS {
            for modo in [Modo::Passear, Modo::Parado, Modo::Cantinho] {
                let mut c = Cenario::com_travessura(MUNDO, qual);
                c.b.ligada = false;
                c.p.escolheu_modo(modo);
                c.segundos(30.0);
                assert_eq!(c.pc.movimentos, 0);
                c.b.pedir(Some(Tipo::Travessura(qual)));
                c.ate_mexer();
                c.ate("acabar", |c| c.b.travessura.is_none());
                assert_eq!((c.onde(), c.pc.mouse), (ALTA, (400, 600)), "{qual:?}, {modo:?}");
                let movimentos = c.pc.movimentos;
                c.segundos(900.0);
                assert_eq!(c.pc.movimentos, movimentos, "desligado, só quando pedem");
            }
        }
    }

    #[test]
    fn desligado_uma_brincadeira_qualquer_nao_mexe_em_nada() {
        let mut c = Cenario::com_travessura(MUNDO, Travessura::Chute);
        c.b.ligada = false;
        for _ in 0..12 {
            c.b.pedir(None);
            assert!(!matches!(c.b.pedida, Some((Tipo::Travessura(_), _))));
        }
        // Ligado, sem janela que sirva, a que não dá vira outra que dá.
        c.b.ligar(true, &mut c.p, &mut c.pc);
        c.pc.janelas.clear();
        for _ in 0..12 {
            c.b.pedir(None);
            c.ate("começar", |c| c.b.pedida.is_none());
            assert!(!c.pc.falas.iter().any(|f| f == piadas::SEM_JANELA));
        }
    }

    #[test]
    fn as_travessuras_funcionam_em_outras_telas() {
        let pequena = Mundo { direita: 1366.0, chao: 728.0, fundo: 768.0, ..MUNDO };
        let grande =
            Mundo { esquerda: -2560.0, direita: 0.0, chao: 1368.0, fundo: 1440.0, escala: 1.5, ..MUNDO };
        let janela = |x, y, l, a| Retangulo { esquerda: x, topo: y, direita: x + l, base: y + a };
        for (mundo, r, mouse) in [
            (pequena, janela(300, 300, 700, 400), (200, 300)),
            (grande, janela(-1900, 600, 1100, 750), (-2200, 500)),
            // O ponteiro perto do chão, dos lados e do topo.
            (MUNDO, ALTA, (150, 1000)),
            (MUNDO, ALTA, (1700, 960)),
            (MUNDO, ALTA, (960, 20)),
        ] {
            for qual in TRAVESSURAS {
                let mut c = Cenario::em(mundo, Tipo::Travessura(qual));
                c.pc.janelas.push(vista(1, r));
                c.pc.mouse = mouse;
                c.ate("mexer", |c| c.b.travessura.as_ref().is_some_and(|t| t.pegou));
                c.ate("acabar", |c| c.b.travessura.is_none());
                assert_eq!((c.onde(), c.pc.mouse), (r, mouse), "{qual:?}");
                assert!(sobre(qual).1.contains(&&*c.pc.falas[0]), "{qual:?}: {:?}", c.pc.falas);
            }
        }
    }

    #[test]
    fn o_ponteiro_chutado_nao_sai_da_tela_e_da_para_defender() {
        let mut c = Cenario::com_travessura(MUNDO, Travessura::Chute);
        c.ate("chutar", |c| c.pc.enfeites.iter().any(|e| matches!(e, Enfeite::Batida(_))));
        let mut quicadas = 0;
        let antes = c.pc.enfeites.len();
        for _ in 0..60 * 2 {
            c.passo(DT);
            let (x, y) = c.pc.mouse;
            assert!((0..1920).contains(&x) && (0..1032).contains(&y));
        }
        quicadas += c.pc.enfeites[antes..].iter().filter(|e| matches!(e, Enfeite::Estrelas(_))).count();
        assert!(quicadas >= 2, "quicou {quicadas} vezes");
        c.pc.empurrao = (20, 20);
        c.segundos(0.1);
        c.pc.empurrao = (0, 0);
        c.ate("comentar", |c| !c.pc.falas.is_empty());
        assert_eq!(c.pc.falas, [piadas::DEFENDEU]);
    }

    #[test]
    fn se_o_ponteiro_vai_embora_antes_ninguem_o_puxa_de_volta() {
        for qual in [Travessura::Pescaria, Travessura::Chute] {
            let mut c = Cenario::com_travessura(MUNDO, qual);
            c.ate("chegar perto", |c| c.b.travessura.is_some());
            c.pc.mouse = (1500, 300);
            c.pc.uso = c.pc.relogio;
            c.segundos(6.0);
            assert_eq!((c.pc.mouse, c.pc.movimentos), ((1500, 300), 0), "{qual:?}");
        }
    }
}
