//! As travessuras de corpo inteiro: a cabeçada na janela, a cama elástica, o surfe, a pescaria e o
//! chute no ponteiro.
//!
//! Cada uma é um roteiro: a cada instante ele escolhe a pose do Pingo e, no mesmo passo, leva a
//! janela ou o ponteiro. Tudo volta para onde estava, e qualquer uso do mouse ou do teclado acaba
//! com a brincadeira na hora.

use std::f64::consts::{PI, TAU};

use super::brincadeiras::{
    Computador, Emprestada, FRENTE, LIMITE_CAMINHO, LIMITE_COMENTARIO, PEITO, SOSSEGO_PERTO, VOLTA, Vigia,
    Vista, ao_alcance, da_para_ir, espaco, suave,
};
use super::estado::{Acaso, Mundo, Pingo, mao_ate_os_pes, quadro_da_mao};
use super::fichas::{Anim, Lado};
use super::piadas::{self, sortear};
use crate::ausencia::travessura::{Enfeite, Linha};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Travessura {
    /// Corre e bate de cabeça na lateral de uma janela.
    Cabecada,
    /// Pula em cima de uma janela, que afunda e devolve o pulo.
    CamaElastica,
    /// Surfa em uma janela que desliza de um lado para o outro.
    Surfe,
    /// Fisga o ponteiro e o puxa pela linha.
    Pescaria,
    /// Chuta o ponteiro, que quica pela tela.
    Chute,
}

pub const TRAVESSURAS: [Travessura; 5] = [
    Travessura::Cabecada,
    Travessura::CamaElastica,
    Travessura::Surfe,
    Travessura::Pescaria,
    Travessura::Chute,
];

type Ponto = (f64, f64);

/// Medidas em pixels a 100% de escala.
const CORPO: f64 = 140.0;
/// Do meio dos pés ao ombro que bate na janela.
const OMBRO: f64 = 34.0;
/// Quanto ele corre antes da cabeçada.
const EMBALO: (f64, f64) = (150.0, 300.0);
/// Quanto a janela anda com a pancada.
const PANCADA: f64 = 34.0;
/// Segundos que ela treme.
const TREME: f64 = 1.1;
/// Segundos batendo os pés no lugar antes de disparar.
const MIRA: f64 = 0.8;

/// Quantas vezes ele quica na cama elástica, e quanto a janela desce a cada vez.
const QUIQUES: usize = 5;
const DESCE: f64 = 9.0;
/// O espaço que precisa haver acima da cabeça dele, e o pulo mais alto.
const PULO: (f64, f64) = (45.0, 130.0);
/// Segundos em que os pés ficam na janela a cada quique.
const CONTATO: f64 = 0.24;

/// Até onde a janela desliza para cada lado, em quanto tempo ela vai e volta, e quantas vezes.
const ONDA: f64 = 90.0;
const VAIVEM: f64 = 2.4;
const ONDAS: f64 = 2.5;

/// De que distância ele pesca.
const PESQUEIRO: (f64, f64) = (170.0, 460.0);
/// Os quadros de `Anim::Pesca`: a linha pendurada, o arremesso, a espera e um tranco completo.
const PENDURA: usize = 7;
const ARREMESSA: usize = 16;
const ESPERA_O_PEIXE: usize = 21;
const TRANCO: (usize, usize) = (22, 40);
/// Segundos que o anzol voa, e segundos admirando o que pescou.
const ANZOL: f64 = 0.45;
const ADMIRA: f64 = 0.7;
/// Pixels que cada tranco ganha, mais ou menos.
const GANHO: f64 = 220.0;

/// Segundos que o ponteiro cai da mão até a frente do pé.
const SOLTA: f64 = 0.42;
/// Segundos que ele quica pela tela.
const PARTIDA: f64 = 3.2;
/// Com que velocidade sai do pé, e quanto guarda dela a cada quicada.
const CHUTE: Ponto = (820.0, -1230.0);
const QUICA: f64 = 0.8;

const GRAVIDADE: f64 = 2600.0;
/// Na queda para trás e no voo do ponteiro tudo pesa menos, para dar tempo de ver.
const LEVE: f64 = 1500.0;

/// A pessoa andou isto com o mouse no meio da brincadeira: quer o computador de volta.
const MEXEU: f64 = 24.0;
/// Segundos esperando a imagem de uma pose abrir.
const LIMITE_POSE: f64 = 4.0;

/// Um pulo de um ponto a outro.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Voo {
    de: Ponto,
    para: Ponto,
    impulso: f64,
    peso: f64,
    dura: f64,
}

impl Voo {
    /// Passa `folga` pixels acima do ponto mais alto dos dois.
    fn novo(de: Ponto, para: Ponto, folga: f64, peso: f64) -> Voo {
        let topo = de.1.min(para.1) - folga.max(1.0);
        let impulso = (2.0 * peso * (de.1 - topo)).sqrt();
        let dura = impulso / peso + (2.0 * (para.1 - topo) / peso).sqrt();
        Voo { de, para, impulso, peso, dura }
    }

    fn em(&self, t: f64) -> Ponto {
        if t >= self.dura {
            return self.para;
        }
        let x = self.de.0 + (self.para.0 - self.de.0) * t / self.dura;
        (x, self.de.1 - self.impulso * t + self.peso * t * t / 2.0)
    }
}

/// O ponteiro da pessoa, enquanto está com ele.
struct Ponteiro {
    origem: (i32, i32),
    /// Onde ele o deixou por último.
    ultimo: (i32, i32),
}

impl Ponteiro {
    /// Ninguém mais mexeu nele.
    fn meu(&self, pc: &impl Computador) -> bool {
        let (x, y) = pc.mouse();
        (x - self.ultimo.0).abs() <= 1 && (y - self.ultimo.1).abs() <= 1
    }

    fn levar(&mut self, (x, y): Ponto, pc: &mut impl Computador) -> bool {
        let onde = (x.round() as i32, y.round() as i32);
        if onde == self.ultimo {
            return true;
        }
        let foi = pc.levar_mouse(onde.0, onde.1);
        // O Windows pode ter parado na beira da tela.
        self.ultimo = pc.mouse();
        foi
    }

    /// De volta ao lugar na hora, se a pessoa ainda não o pegou.
    fn devolver_ja(&self, pc: &mut impl Computador) {
        if self.ultimo != self.origem && self.meu(pc) && !pc.botao_apertado() && !pc.ocupado() {
            pc.levar_mouse(self.origem.0, self.origem.1);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ato {
    Indo,
    /// Batendo os pés, de olho na janela.
    Mirando,
    Investindo,
    /// A janela treme, e ele cai para trás. Depois da queda o corpo é de `estado`.
    Bateu {
        voo: Voo,
        caiu: bool,
    },
    /// Pulando para cima da janela.
    Subindo(Voo),
    /// Na janela, e depois no ar até o próximo quique.
    Quicando {
        vez: usize,
        voo: Voo,
    },
    /// De volta ao chão; guarda quanto a janela estava abaixo do lugar.
    Descendo {
        voo: Voo,
        janela: f64,
    },
    Surfando,
    Pescando,
    /// Pulando até o ponteiro, e caindo com ele na mão.
    Buscando(Voo),
    /// O ponteiro cai da mão para a frente do pé.
    Ajeitando {
        de: Ponto,
    },
    Chutando,
    /// O ponteiro voa, e o corpo termina o chute.
    Quica {
        onde: Ponto,
        vel: Ponto,
        festa: bool,
    },
    /// O que foi pego está voltando; guarda de onde.
    Devolvendo {
        de: Ponto,
    },
    Comentando,
}

/// O que ele vai fazer e onde.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plano {
    lado: Lado,
    /// Onde os pés começam.
    pes: f64,
    /// A borda da janela, ou o ponteiro.
    alvo: Ponto,
    /// Pixels: o embalo, a altura do maior pulo ou o tamanho da onda.
    quanto: f64,
}

pub struct Arte {
    qual: Travessura,
    plano: Plano,
    janela: Option<Emprestada>,
    ponteiro: Option<Ponteiro>,
    ato: Ato,
    /// Segundos neste ato.
    passou: f64,
    /// A pessoa pediu: vale a pena ir atrás do ponteiro que ainda está andando.
    pedida: bool,
    vigia: Vigia,
    /// Quanto a pessoa andou com o mouse desde que a brincadeira começou de verdade.
    desvio: Ponto,
    /// O quadro da corrida.
    quadro: f64,
    escala: f64,
    /// Segundos até a próxima poeira ou respingo.
    enfeite: f64,
    espera: f64,
    comentario: Option<&'static str>,
    ao_soltar: &'static str,
    /// Chegou a brincar.
    pub pegou: bool,
}

impl Arte {
    /// `None` se não há janela ou ponteiro que sirva.
    pub fn planejar(
        qual: Travessura,
        pedida: bool,
        pingo: &Pingo,
        acaso: &mut Acaso,
        pc: &impl Computador,
    ) -> Option<Arte> {
        let (plano, janela) = planejar(qual, pingo, pc)?;
        let frases = match qual {
            Travessura::Cabecada => &piadas::CABECADA,
            Travessura::CamaElastica => &piadas::CAMA_ELASTICA,
            Travessura::Surfe => &piadas::SURFE,
            Travessura::Pescaria => &piadas::PESCARIA,
            Travessura::Chute => &piadas::CHUTE,
        };
        Some(Arte {
            qual,
            plano,
            janela: janela.map(|v| Emprestada::nova(&v)),
            ponteiro: None,
            ato: Ato::Indo,
            passou: 0.0,
            pedida,
            vigia: Vigia::novo(pc),
            desvio: (0.0, 0.0),
            quadro: 0.0,
            escala: pingo.mundo().escala,
            enfeite: 0.0,
            espera: 0.0,
            comentario: Some(frases[sortear(frases, acaso)]),
            ao_soltar: piadas::SOLTOU[sortear(&piadas::SOLTOU, acaso)],
            pegou: false,
        })
    }

    /// Falso se a tela está ocupada e esta travessura não tem graça sem os enfeites.
    pub fn comecar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        if !pc.abrir_enfeites((pingo.cena().x, pingo.cena().y)) && self.qual == Travessura::Pescaria {
            return false;
        }
        pingo.correr_ate(self.plano.pes);
        true
    }

    fn mudar(&mut self, ato: Ato) {
        (self.ato, self.passou, self.enfeite) = (ato, 0.0, 0.0);
    }

    /// Falso quando a brincadeira acaba.
    pub fn tique(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        match self.ato {
            Ato::Devolvendo { de } => {
                self.passou += dt;
                return self.devolver(de, pc);
            }
            Ato::Comentando => {
                self.passou += dt;
                return self.comentar(pingo, pc);
            }
            _ => {}
        }
        let e = pingo.mundo().escala;
        let notou = self.vigia.olhar(dt, e, pc);
        let corpo_livre = matches!(self.ato, Ato::Bateu { caiu: true, .. } | Ato::Quica { festa: true, .. });
        let sumiu = self.janela.as_ref().is_some_and(|j| j.saiu_do_controle(pc));
        if notou.ocupado || sumiu || !(corpo_livre || pingo.brincando()) {
            return self.desistir(pingo, pc);
        }
        if self.pegou {
            self.desvio.0 += notou.andou.0 as f64;
            self.desvio.1 += notou.andou.1 as f64;
            if notou.firme || f64::hypot(self.desvio.0, self.desvio.1) > MEXEU * e {
                let no_ar = matches!(self.ato, Ato::Quica { .. });
                self.comentario = Some(if no_ar { piadas::DEFENDEU } else { self.ao_soltar });
                // O ponteiro fica com a pessoa.
                self.ponteiro = None;
                return self.acabar(pingo, pc);
            }
        } else if self.passou > LIMITE_CAMINHO
            || (notou.firme && !(self.pedida && self.ato == Ato::Indo))
            || (self.ato != Ato::Indo && self.ponteiro_longe(pc))
        {
            return self.desistir(pingo, pc);
        }
        // O tempo só corre com a pose na tela.
        if !pingo.posou() {
            self.espera += dt;
            return self.espera < LIMITE_POSE || self.desistir(pingo, pc);
        }
        self.passou += dt;
        self.enfeite -= dt;
        let segue = self.encenar(dt, pingo, pc);
        // O próximo movimento da pessoa conta a partir daqui.
        self.vigia.mouse = pc.mouse();
        segue
    }

    fn encenar(&mut self, dt: f64, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        let mundo = *pingo.mundo();
        let (e, chao, t) = (mundo.escala, mundo.chao, self.passou);
        let Plano { lado, pes, alvo, quanto } = self.plano;
        let s = lado.sinal();
        match self.ato {
            Ato::Indo => return self.chegar(pingo, pc),

            Ato::Mirando => {
                // As pernas aceleram, e ele recua um pouquinho para tomar impulso.
                let x = pes - s * 12.0 * e * suave(t / 0.6);
                self.correr(1.0 + 3.0 * t / MIRA, dt, (x, chao), pingo);
                self.poeira((x - s * 22.0 * e, chao - 5.0 * e), -s, pc);
                if t >= MIRA {
                    self.mudar(Ato::Investindo);
                }
            }
            Ato::Investindo => {
                let contato = alvo.0 - s * OMBRO * e;
                let x = pes - s * 12.0 * e + s * (250.0 * t + GRAVIDADE / 2.0 * t * t) * e;
                if (contato - x) * s > 0.0 {
                    self.correr(4.0, dt, (x, chao), pingo);
                    self.poeira((x - s * 26.0 * e, chao - 5.0 * e), -s, pc);
                    return true;
                }
                self.pegou = true;
                pc.enfeitar(Enfeite::Batida(alvo));
                let (min, max) = pingo.alcance();
                let queda = ((contato - s * 78.0 * e).clamp(min, max), chao);
                let voo = Voo::novo((contato, chao), queda, 46.0 * e, LEVE * e);
                pingo.posar(Anim::Tombo, 0.0, (contato, chao), lado);
                self.mudar(Ato::Bateu { voo, caiu: false });
            }
            Ato::Bateu { voo, caiu } => {
                if let Some(janela) = &mut self.janela {
                    let vai = 1.0 - (-14.0 * t).exp();
                    let treme = (-5.0 * t).exp();
                    let dx = PANCADA * vai + 8.0 * treme * (TAU * 10.0 * t).sin();
                    let dy = 6.0 * treme * (TAU * 13.0 * t).sin();
                    janela.levar((s * dx * e).round() as i32, (dy * e).round() as i32, pc);
                }
                if !caiu {
                    pingo.posar(Anim::Tombo, 0.0, voo.em(t), lado);
                    if t >= voo.dura {
                        pingo.tontear();
                        self.ato = Ato::Bateu { voo, caiu: true };
                    }
                } else if t >= TREME {
                    return self.acabar(pingo, pc);
                }
            }

            Ato::Subindo(voo) => {
                pingo.posar(Anim::Cair, voando(t), voo.em(t), lado);
                if t >= voo.dura {
                    self.pegou = true;
                    if self.qual == Travessura::Surfe {
                        pingo.posar(Anim::Surfe, 0.0, alvo, lado);
                        self.mudar(Ato::Surfando);
                    } else {
                        self.quicar(0, 0.0, pc);
                    }
                }
            }
            Ato::Quicando { vez, voo } => {
                let base = DESCE * vez as f64 * e;
                let fundo = (12.0 + 4.0 * vez as f64) * e;
                let desce = trampolim(t, base, base + DESCE * e, fundo).round();
                if let Some(janela) = &mut self.janela {
                    janela.levar(0, desce as i32, pc);
                }
                if t < CONTATO {
                    // Encolhe e estica junto com a janela.
                    let quadro = 3.4 * (PI * t / CONTATO).sin();
                    pingo.posar(Anim::Tombo, quadro, (alvo.0, alvo.1 + desce), lado);
                } else if vez + 1 == QUIQUES {
                    let de = (alvo.0, alvo.1 + desce);
                    let voo = Voo::novo(de, (pes, chao), quanto.min(70.0 * e), GRAVIDADE * e);
                    self.mudar(Ato::Descendo { voo, janela: desce });
                } else if t < CONTATO + voo.dura {
                    let voando_ha = t - CONTATO;
                    // Pulo sim, pulo não, uma pirueta.
                    let (anim, quadro) = if vez % 2 == 1 {
                        (Anim::Festa, 4.0 + 32.0 * voando_ha / voo.dura)
                    } else {
                        (Anim::Cair, voando(voando_ha))
                    };
                    pingo.posar(anim, quadro, voo.em(voando_ha), lado);
                } else {
                    self.quicar(vez + 1, t - CONTATO - voo.dura, pc);
                }
            }
            Ato::Descendo { voo, janela } => {
                if let Some(emprestada) = &mut self.janela {
                    emprestada.levar(0, (janela * (1.0 - suave(t / VOLTA))).round() as i32, pc);
                }
                pingo.posar(Anim::Cair, voando(t), voo.em(t), lado);
                if t >= voo.dura {
                    pc.enfeitar(Enfeite::Poeira((pes - 14.0 * e, chao - 4.0 * e), -1.0));
                    pc.enfeitar(Enfeite::Poeira((pes + 14.0 * e, chao - 4.0 * e), 1.0));
                    pingo.festejar();
                    return self.acabar(pingo, pc);
                }
            }

            Ato::Surfando => {
                let total = VAIVEM * ONDAS;
                let volta = t / VAIVEM;
                let forca = suave(t / 0.5) * suave((total - t) / 0.6);
                let dx = (quanto * forca * (TAU * volta).sin()).round();
                // Afunda com o peso dele ao cair em cima, e depois só balança.
                let cai = 10.0 * (-6.0 * t).exp() * (TAU * 2.2 * t).sin();
                let dy = ((cai + 4.0 * forca * (2.0 * TAU * volta).sin()) * e).round();
                if let Some(janela) = &mut self.janela {
                    janela.levar(dx as i32, dy as i32, pc);
                }
                // Inclina-se para onde está indo.
                let quadros = Anim::Surfe.ficha().quadros as f64;
                let (x, y) = (alvo.0 + dx, alvo.1 + dy);
                pingo.posar(Anim::Surfe, (volta + 0.25).fract() * quadros, (x, y), lado);
                let rapidez = forca * (TAU * volta).cos();
                if rapidez.abs() > 0.4 && self.enfeite <= 0.0 {
                    let tras = -rapidez.signum();
                    pc.enfeitar(Enfeite::Respingo((x + tras * 60.0 * e, y - 2.0 * e), tras));
                    self.enfeite = 0.06;
                }
                if t >= total {
                    let voo = Voo::novo(alvo, (pes, chao), 60.0 * e, GRAVIDADE * e);
                    self.mudar(Ato::Descendo { voo, janela: 0.0 });
                }
            }

            Ato::Pescando => return self.pescar(pingo, pc),

            Ato::Buscando(voo) => {
                let (x, y) = voo.em(t);
                pingo.posar(Anim::Cair, voando(t).min(quadro_da_mao()), (x, y), lado);
                if self.ponteiro.is_none() && t >= voo.impulso / voo.peso {
                    self.pegar_ponteiro(pc);
                    pc.enfeitar(Enfeite::Estrelas(alvo));
                }
                let mao = (x - mao_ate_os_pes().0 * e, y - mao_ate_os_pes().1 * e);
                if self.ponteiro.is_some() && !self.levar_ponteiro(mao, pc) {
                    return self.desistir(pingo, pc);
                }
                if t >= voo.dura {
                    pingo.posar(Anim::Chute, 0.0, (x, chao), Lado::Dir);
                    self.mudar(Ato::Ajeitando { de: mao });
                }
            }
            Ato::Ajeitando { de } => {
                let bola = frente_do_pe(pingo.cena().x, chao, e);
                let (vai, cai) = (t / SOLTA, quicadinha(t / SOLTA));
                let onde = (de.0 + (bola.0 - de.0) * suave(vai), de.1 + (bola.1 - de.1) * cai);
                pingo.posar(Anim::Chute, 0.0, (pingo.cena().x, chao), Lado::Dir);
                if !self.levar_ponteiro(onde, pc) {
                    return self.desistir(pingo, pc);
                }
                if vai >= 1.0 {
                    self.mudar(Ato::Chutando);
                }
            }
            Ato::Chutando => {
                let ficha = Anim::Chute.ficha();
                pingo.posar(Anim::Chute, t * ficha.fps, (pingo.cena().x, chao), Lado::Dir);
                if t * ficha.fps >= ficha.solta[0].quadro as f64 {
                    let onde = frente_do_pe(pingo.cena().x, chao, e);
                    pc.enfeitar(Enfeite::Batida(onde));
                    self.ato = Ato::Quica { onde, vel: (CHUTE.0 * e, CHUTE.1 * e), festa: false };
                    // Continua contando os quadros do chute.
                }
            }
            Ato::Quica { onde, vel, mut festa } => {
                let ficha = Anim::Chute.ficha();
                let quadro = t * ficha.fps;
                if quadro < ficha.quadros as f64 {
                    pingo.posar(Anim::Chute, quadro, (pingo.cena().x, chao), Lado::Dir);
                } else if !festa {
                    pingo.festejar();
                    festa = true;
                }
                let (onde, vel, bateu) = voar(onde, vel, dt, &mundo);
                if bateu {
                    pc.enfeitar(Enfeite::Estrelas(onde));
                }
                pc.enfeitar(Enfeite::Rastro(onde));
                self.ato = Ato::Quica { onde, vel, festa };
                if !self.levar_ponteiro(onde, pc) {
                    return self.desistir(pingo, pc);
                }
                if t >= PARTIDA {
                    return self.acabar(pingo, pc);
                }
            }
            Ato::Devolvendo { .. } | Ato::Comentando => {}
        }
        true
    }

    /// A brincadeira é com o ponteiro, e ele não está mais onde estava.
    fn ponteiro_longe(&self, pc: &impl Computador) -> bool {
        let ((x, y), alvo) = (pc.mouse(), self.plano.alvo);
        self.janela.is_none() && f64::hypot(x as f64 - alvo.0, y as f64 - alvo.1) > MEXEU * self.escala
    }

    /// Esperando chegar ao lugar, e a pessoa largar o mouse.
    fn chegar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        let e = pingo.mundo().escala;
        if self.janela.is_none() {
            if !self.pedida && self.ponteiro_longe(pc) {
                return self.desistir(pingo, pc);
            }
            let aqui = (pc.mouse().0 as f64, pc.mouse().1 as f64);
            if pingo.chegou() && pc.ocioso() >= SOSSEGO_PERTO && aqui != self.plano.alvo {
                // O ponteiro saiu do lugar: vai atrás dele.
                let Some((plano, _)) = planejar(self.qual, pingo, pc) else {
                    self.comentario = Some(piadas::SEM_PONTEIRO);
                    return self.acabar(pingo, pc);
                };
                self.plano = plano;
                pingo.correr_ate(plano.pes);
                return true;
            }
        }
        if !pingo.chegou() || pc.ocioso() < SOSSEGO_PERTO {
            return true;
        }
        let Plano { lado, alvo, quanto, .. } = self.plano;
        let de = (pingo.cena().x, pingo.mundo().chao);
        match self.qual {
            Travessura::Cabecada => {
                pingo.posar(Anim::Andar(lado), 0.0, de, lado);
                self.mudar(Ato::Mirando);
            }
            Travessura::CamaElastica | Travessura::Surfe => {
                let folga = if self.qual == Travessura::Surfe { 50.0 * e } else { quanto * 0.6 };
                self.mudar(Ato::Subindo(Voo::novo(de, alvo, folga, GRAVIDADE * e)));
            }
            Travessura::Pescaria => {
                pingo.posar(Anim::Pesca(lado), 0.0, de, lado);
                self.mudar(Ato::Pescando);
            }
            Travessura::Chute if quanto > 0.0 => {
                self.mudar(Ato::Buscando(Voo::novo(de, de, quanto, GRAVIDADE * e)));
            }
            Travessura::Chute => {
                self.pegar_ponteiro(pc);
                pingo.posar(Anim::Chute, 0.0, de, Lado::Dir);
                self.mudar(Ato::Ajeitando { de: alvo });
            }
        }
        true
    }

    /// Os pés tocam a janela pela `vez`-ésima vez.
    fn quicar(&mut self, vez: usize, passou: f64, pc: &mut impl Computador) {
        let Plano { alvo, quanto, .. } = self.plano;
        // Cada pulo mais alto que o outro.
        let folga = quanto * [0.45, 0.62, 0.82, 1.0][vez.min(3)];
        let onde = (alvo.0, alvo.1 + DESCE * (vez + 1) as f64 * self.escala);
        self.mudar(Ato::Quicando { vez, voo: Voo::novo(onde, onde, folga, GRAVIDADE * self.escala) });
        self.passou = passou;
        pc.enfeitar(Enfeite::Estrelas((alvo.0, alvo.1)));
    }

    /// Um passo de corrida, com as pernas `ritmo` vezes mais rápidas que no passeio.
    fn correr(&mut self, ritmo: f64, dt: f64, onde: Ponto, pingo: &mut Pingo) {
        let anim = Anim::Andar(self.plano.lado);
        self.quadro = (self.quadro + anim.ficha().fps * ritmo * dt) % anim.ficha().quadros as f64;
        pingo.posar(anim, self.quadro, onde, self.plano.lado);
    }

    fn poeira(&mut self, onde: Ponto, lado: f64, pc: &mut impl Computador) {
        if self.enfeite <= 0.0 {
            pc.enfeitar(Enfeite::Poeira(onde, lado));
            self.enfeite = 0.07;
        }
    }

    fn pegar_ponteiro(&mut self, pc: &impl Computador) {
        self.pegou = true;
        self.desvio = (0.0, 0.0);
        self.ponteiro = Some(Ponteiro { origem: pc.mouse(), ultimo: pc.mouse() });
    }

    /// Falso se o Windows não deixou.
    fn levar_ponteiro(&mut self, onde: Ponto, pc: &mut impl Computador) -> bool {
        self.ponteiro.as_mut().is_none_or(|p| p.levar(onde, pc))
    }

    /// Pega a vara, arremessa, fisga o ponteiro e o traz aos trancos.
    fn pescar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        let mundo = *pingo.mundo();
        let (e, t) = (mundo.escala, self.passou);
        let Plano { lado, alvo, .. } = self.plano;
        let anim = Anim::Pesca(lado);
        let fps = anim.ficha().fps;
        let aqui = (pingo.cena().x, mundo.chao);
        let mao = (aqui.0 + lado.sinal() * (FRENTE + 6.0) * e, mundo.chao - PEITO * e);
        let ponta = |quadro: usize| {
            let onde = anim.ficha().solta.iter().min_by_key(|s| s.quadro.abs_diff(quadro));
            onde.map_or(mao, |s| (aqui.0 + s.x * e, aqui.1 + s.y * e))
        };

        let fisga = ARREMESSA as f64 / fps + ANZOL;
        if t < fisga {
            let quadro = ((t * fps) as usize).min(ESPERA_O_PEIXE);
            pingo.posar(anim, quadro as f64, aqui, lado);
            let de = ponta(quadro);
            let linha = if quadro < PENDURA {
                None
            } else if quadro < ARREMESSA {
                // O anzol pendurado na ponta da vara, balançando.
                let balanca = 5.0 * e * (t * 9.0).sin();
                Some(Linha { de, ate: (de.0 + balanca, de.1 + 24.0 * e), folga: 0.0 })
            } else {
                let voou = suave((t - (fisga - ANZOL)) / ANZOL);
                let arco = 70.0 * e * (PI * voou).sin();
                let ate = (de.0 + (alvo.0 - de.0) * voou, de.1 + (alvo.1 - de.1) * voou - arco);
                Some(Linha { de, ate, folga: 0.35 * voou })
            };
            pc.enfeitar(Enfeite::Linha(linha));
            return true;
        }
        if self.ponteiro.is_none() {
            self.pegar_ponteiro(pc);
            pc.enfeitar(Enfeite::Estrelas(alvo));
        }
        let longe = f64::hypot(mao.0 - alvo.0, mao.1 - alvo.1);
        let trancos = (longe / (GANHO * e)).ceil().clamp(2.0, 4.0);
        let dura = (TRANCO.1 - TRANCO.0) as f64 / fps;
        let puxou = (t - fisga) / dura;
        if puxou < trancos {
            let (vez, parte) = (puxou.floor(), puxou.fract());
            let quadro = TRANCO.0 + (parte * (TRANCO.1 - TRANCO.0) as f64) as usize;
            pingo.posar(anim, quadro as f64, aqui, lado);
            let veio = (vez + suave((parte - 0.08) / 0.62)) / trancos;
            // Ele se debate, cada vez menos.
            let luta = 9.0 * e * (1.0 - veio) * (t * 24.0).sin();
            let onde =
                (alvo.0 + (mao.0 - alvo.0) * veio + luta * 0.5, alvo.1 + (mao.1 - alvo.1) * veio + luta);
            if !self.levar_ponteiro(onde, pc) {
                return self.desistir(pingo, pc);
            }
            let folga = 0.10 * (1.0 - suave(parte / 0.25)) + 0.06 * suave((parte - 0.75) / 0.25);
            pc.enfeitar(Enfeite::Linha(Some(Linha { de: ponta(quadro), ate: onde, folga })));
            return true;
        }
        // Guarda a vara, com o ponteiro na frente dele.
        let guardou = t - fisga - trancos * dura;
        pc.enfeitar(Enfeite::Linha(None));
        pingo.posar(anim, (5.0 - guardou * fps).max(0.0), aqui, lado);
        let pulo = 7.0 * e * (guardou * 14.0).sin().abs() * (1.0 - guardou / ADMIRA).max(0.0);
        if !self.levar_ponteiro((mao.0, mao.1 - pulo), pc) {
            return self.desistir(pingo, pc);
        }
        if guardou >= ADMIRA {
            pingo.festejar();
            return self.acabar(pingo, pc);
        }
        true
    }

    /// Larga tudo sem comentar, porque a pessoa está ocupada.
    fn desistir(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        self.comentario = None;
        if let Some(ponteiro) = self.ponteiro.take() {
            ponteiro.devolver_ja(pc);
        }
        self.acabar(pingo, pc)
    }

    fn acabar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        pingo.largar();
        pc.encerrar_enfeites();
        self.desvio = (0.0, 0.0);
        let de = match (&self.janela, &self.ponteiro) {
            (Some(janela), _) if janela.fora_do_lugar() => {
                let (dx, dy) = janela.desvio();
                (dx as f64, dy as f64)
            }
            (_, Some(p)) if p.ultimo != p.origem => (p.ultimo.0 as f64, p.ultimo.1 as f64),
            _ => {
                self.mudar(Ato::Comentando);
                return self.comentario.is_some();
            }
        };
        self.mudar(Ato::Devolvendo { de });
        self.devolver(de, pc)
    }

    fn devolver(&mut self, de: Ponto, pc: &mut impl Computador) -> bool {
        let voltou = if let Some(janela) = &mut self.janela {
            janela.devolver((de.0 as i32, de.1 as i32), self.passou, pc)
        } else if let Some(p) = &mut self.ponteiro {
            let (x, y) = pc.mouse();
            self.desvio.0 += (x - p.ultimo.0) as f64;
            self.desvio.1 += (y - p.ultimo.1) as f64;
            // Se a pessoa o pega no caminho, fica com ela.
            if f64::hypot(self.desvio.0, self.desvio.1) > MEXEU * self.escala || pc.botao_apertado() {
                true
            } else {
                let vai = suave(self.passou / VOLTA);
                let origem = (p.origem.0 as f64, p.origem.1 as f64);
                let onde = (de.0 + (origem.0 - de.0) * vai, de.1 + (origem.1 - de.1) * vai);
                !p.levar(onde, pc) || self.passou >= VOLTA
            }
        } else {
            true
        };
        if !voltou {
            return true;
        }
        self.mudar(Ato::Comentando);
        self.comentario.is_some()
    }

    fn comentar(&mut self, pingo: &mut Pingo, pc: &mut impl Computador) -> bool {
        if pc.botao_apertado() || self.passou > LIMITE_COMENTARIO {
            return false;
        }
        // Primeiro ele se refaz do tombo, ou acaba a festa.
        if !pingo.livre() {
            return true;
        }
        if let Some(texto) = self.comentario {
            pingo.ficar_quieto(pc.dizer(texto));
        }
        false
    }

    /// Para na hora, com tudo de volta no lugar.
    pub fn parar(mut self, pingo: &mut Pingo, pc: &mut impl Computador) {
        pingo.largar();
        pc.guardar_enfeites();
        if let Some(janela) = &mut self.janela {
            janela.devolver_ja(pc);
        }
        if let Some(ponteiro) = &self.ponteiro {
            ponteiro.devolver_ja(pc);
        }
    }
}

/// Os braços sobem no começo do pulo e ficam no alto.
fn voando(t: f64) -> f64 {
    (t * Anim::Cair.ficha().fps).min(12.0)
}

/// Quanto a janela está abaixo do lugar: afunda com ele, devolve o pulo e ainda balança um pouco.
fn trampolim(t: f64, de: f64, para: f64, fundo: f64) -> f64 {
    if t < CONTATO {
        return de + (para - de) * suave(t / CONTATO) + fundo * (PI * t / CONTATO).sin();
    }
    let solta = t - CONTATO;
    para - 0.4 * fundo * (-8.0 * solta).exp() * (TAU * 3.0 * solta).sin()
}

/// De 0 a 1, como algo que cai e quica uma vez.
fn quicadinha(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.6 { (t / 0.6).powi(2) } else { 1.0 - 0.16 * (PI * (t - 0.6) / 0.4).sin() }
}

/// Onde fica o ponteiro para o pé acertar nele.
fn frente_do_pe(x: f64, chao: f64, e: f64) -> Ponto {
    let pe = &Anim::Chute.ficha().solta[0];
    // A ponta da seta é o canto de cima dela.
    (x + pe.x * e - 5.0, chao + pe.y * e - 8.0)
}

/// O ponteiro voa e quica nas bordas da tela e no chão. Diz também se bateu.
fn voar((x, y): Ponto, (vx, vy): Ponto, dt: f64, mundo: &Mundo) -> (Ponto, Ponto, bool) {
    let vy = vy + LEVE * mundo.escala * dt;
    let na_beira = |p: f64, v: f64, min: f64, max: f64| {
        let bateu = (p <= min && v < 0.0) || (p >= max && v > 0.0);
        (p.clamp(min, max), if bateu { -v * QUICA } else { v }, bateu)
    };
    let (x, vx, lado) = na_beira(x + vx * dt, vx, mundo.esquerda + 2.0, mundo.direita - 14.0);
    let (y, vy, alto) = na_beira(y + vy * dt, vy, mundo.topo + 2.0, mundo.chao - 20.0);
    // Já quase parado no chão, não solta mais estrelas.
    ((x, y), (vx, vy), (lado || alto) && f64::hypot(vx, vy) > 160.0 * mundo.escala)
}

fn planejar(qual: Travessura, pingo: &Pingo, pc: &impl Computador) -> Option<(Plano, Option<Vista>)> {
    match qual {
        Travessura::Cabecada => escolher_lado(&pc.janelas(), pingo),
        Travessura::CamaElastica => escolher_topo(&pc.janelas(), 0.0, pingo),
        Travessura::Surfe => escolher_topo(&pc.janelas(), ONDA, pingo),
        Travessura::Pescaria | Travessura::Chute => {
            let (mundo, (x, y)) = (pingo.mundo(), pc.mouse());
            let (x, y) = (x as f64, y as f64);
            let na_tela = x >= mundo.esquerda && x < mundo.direita && y >= mundo.topo && y < mundo.chao;
            if !na_tela || !pc.ponteiro_visivel() {
                return None;
            }
            let plano = if qual == Travessura::Pescaria { pesqueiro } else { ponto_do_chute };
            plano((x, y), pingo).map(|plano| (plano, None))
        }
    }
}

/// A uma distância boa do ponteiro, do lado em que ele já está se couber.
fn pesqueiro(alvo: Ponto, pingo: &Pingo) -> Option<Plano> {
    let (e, aqui) = (pingo.mundo().escala, pingo.cena().x);
    let (perto, longe) = (PESQUEIRO.0 * e, PESQUEIRO.1 * e);
    let deste = if aqui <= alvo.0 { Lado::Dir } else { Lado::Esq };
    let outro = if deste == Lado::Dir { Lado::Esq } else { Lado::Dir };
    [deste, outro].into_iter().find_map(|lado| {
        let distancia = ((alvo.0 - aqui) * lado.sinal()).clamp(perto, longe);
        // Perto da lateral da tela, chega um pouco mais perto.
        let (min, max) = pingo.alcance();
        let pes = (alvo.0 - lado.sinal() * distancia).clamp(min, max);
        let cabe = (alvo.0 - pes) * lado.sinal() >= perto;
        cabe.then_some(Plano { lado, pes, alvo, quanto: 0.0 })
    })
}

/// Embaixo do ponteiro, para pegá-lo com um pulo, ou logo atrás dele, se estiver baixo.
fn ponto_do_chute(alvo: Ponto, pingo: &Pingo) -> Option<Plano> {
    let mundo = pingo.mundo();
    let (e, mao) = (mundo.escala, mao_ate_os_pes());
    let alto = ao_alcance(alvo.0, alvo.1, mundo);
    let (min, max) = pingo.alcance();
    let pes = if alto {
        alvo.0 + mao.0 * e
    } else {
        (2.0 * alvo.0 - frente_do_pe(alvo.0, 0.0, e).0).clamp(min, max)
    };
    let quanto = if alto { (mundo.chao - (alvo.1 + mao.1 * e)).max(1.0) } else { 0.0 };
    da_para_ir(pes, pingo).then_some(Plano { lado: Lado::Dir, pes, alvo, quanto })
}

/// Um ponto da janela que se vê: está na tela, e não há outra janela na frente.
fn a_vista(janelas: &[Vista], i: usize, (x, y): Ponto, mundo: &Mundo) -> bool {
    janelas[i].visivel.contem(x, y) && y < mundo.chao && !janelas[..i].iter().any(|j| j.visivel.contem(x, y))
}

/// A lateral de janela mais perto em que dá para bater correndo.
fn escolher_lado(janelas: &[Vista], pingo: &Pingo) -> Option<(Plano, Option<Vista>)> {
    let mundo = pingo.mundo();
    let (e, aqui) = (mundo.escala, pingo.cena().x);
    let peito = mundo.chao - PEITO * e;
    let mut opcoes = Vec::new();
    for (i, vista) in janelas.iter().enumerate().filter(|(_, v)| v.comum && !v.maximizada) {
        let r = &vista.visivel;
        for (lado, borda, dentro) in
            [(Lado::Dir, r.esquerda as f64, 3.0), (Lado::Esq, r.direita as f64, -4.0)]
        {
            let contato = borda - lado.sinal() * OMBRO * e;
            let atras = if lado == Lado::Dir { Lado::Esq } else { Lado::Dir };
            let embalo = (espaco(contato, atras, pingo) - 12.0 * e).min(EMBALO.1 * e);
            let alta =
                [0.0, 45.0].iter().all(|a| a_vista(janelas, i, (borda + dentro, peito - a * e), mundo));
            if alta && embalo >= EMBALO.0 * e && da_para_ir(contato, pingo) {
                let pes = contato - lado.sinal() * embalo;
                opcoes.push((Plano { lado, pes, alvo: (borda, peito - 18.0 * e), quanto: embalo }, *vista));
            }
        }
    }
    let longe = |p: &Plano| (p.pes - aqui).abs();
    opcoes.sort_by(|a, b| longe(&a.0).total_cmp(&longe(&b.0)));
    opcoes.into_iter().next().map(|(plano, vista)| (plano, Some(vista)))
}

/// O topo de janela mais perto em que ele cabe em pé, com espaço para pular ou para deslizar
/// `onda` pixels para cada lado.
fn escolher_topo(janelas: &[Vista], onda: f64, pingo: &Pingo) -> Option<(Plano, Option<Vista>)> {
    let mundo = pingo.mundo();
    let (e, aqui) = (mundo.escala, pingo.cena().x);
    let (chao_min, chao_max) = pingo.alcance();
    let onda = onda * e;
    let mut opcoes = Vec::new();
    for (i, vista) in janelas.iter().enumerate().filter(|(_, v)| v.comum && !v.maximizada) {
        let r = &vista.visivel;
        let topo = r.topo as f64;
        let livre = topo - mundo.topo - CORPO * e;
        if livre < PULO.0 * e || topo > mundo.chao - 80.0 * e {
            continue;
        }
        let min = (r.esquerda as f64 + 60.0 * e).max(chao_min + onda);
        let max = (r.direita as f64 - 60.0 * e).min(chao_max - onda);
        if min > max {
            continue;
        }
        let lugares = (0..=8).map(|i| min + (max - min) * i as f64 / 8.0).chain([aqui.clamp(min, max)]);
        for x in lugares {
            let pisa = [-40.0, 0.0, 40.0].iter().all(|d| a_vista(janelas, i, (x + d * e, topo + 4.0), mundo));
            if pisa {
                // Sobe de lado, em arco, vindo de onde está.
                let lado = if aqui <= x { Lado::Dir } else { Lado::Esq };
                let pes = (x - lado.sinal() * 90.0 * e).clamp(chao_min, chao_max);
                let quanto = if onda > 0.0 { onda } else { livre.min(PULO.1 * e) };
                opcoes.push((Plano { lado, pes, alvo: (x.round(), topo), quanto }, *vista));
            }
        }
    }
    let longe = |p: &Plano| (p.alvo.0 - aqui).abs();
    opcoes.sort_by(|a, b| longe(&a.0).total_cmp(&longe(&b.0)));
    opcoes.into_iter().next().map(|(plano, vista)| (plano, Some(vista)))
}
