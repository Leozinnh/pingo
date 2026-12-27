//! O corpo do Pingo durante uma brincadeira: correr, pular, pendurar-se e empurrar.
//!
//! Quem escolhe a brincadeira e diz para onde ir é `brincadeiras`.

use std::f64::consts::TAU;

use super::{Estado, FPS_MOVIMENTO, GRAVIDADE, Lado, Modo, Pingo, limites};
use crate::mascote::fichas::Anim;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Passo {
    Correndo {
        destino: f64,
        velocidade: f64,
    },
    Esperando,
    /// Subindo até a mão chegar em `topo`.
    Pulando {
        velocidade: f64,
        topo: f64,
    },
    /// Preso pela mão, balançando.
    Pendurado {
        passou: f64,
    },
    /// Andando contra alguma coisa que quase não sai do lugar.
    Empurrando,
    /// Correndo com o ponteiro na frente do corpo.
    Fugindo {
        velocidade: f64,
    },
    /// Em uma pose que o roteiro de `travessuras` escolhe a cada instante.
    Encenando {
        anim: Anim,
        /// A imagem dela já está aberta: enquanto não está, a tela mostra a pose anterior.
        aberta: bool,
    },
}

/// Quantas vezes mais rápido que no passeio.
const PRESSA: f64 = 2.0;
/// Por mais longe que seja, ele chega em uns tantos segundos.
const CORRIDA_MAIS_LONGA: f64 = 4.0;
/// As pernas não passam desta rapidez, comparado ao passeio: viraria um borrão.
const PERNAS_NO_MAXIMO: f64 = 4.0;
/// Com que rapidez as pernas se mexem ao empurrar, comparado ao passeio.
const ESFORCO: f64 = 1.4;
/// Segundos de um balanço completo.
const BALANCO: f64 = 1.1;

/// Em `Anim::Cair`, o primeiro quadro em que a mão da direita está no alto, e onde fica a
/// ponta dela nele e nos seguintes, a partir dos pés.
const PRIMEIRO: usize = 5;
const MAO: [(f64, f64); 4] = [(61.8, -118.3), (60.5, -124.3), (57.5, -127.3), (54.0, -126.8)];

/// Quadro (com a parte quebrada) e ponta da mão em um instante do balanço.
fn balanco(passou: f64) -> (f64, (f64, f64)) {
    let meio = (MAO.len() - 1) as f64 / 2.0;
    let i = meio + meio * (passou / BALANCO * TAU).sin();
    let antes = (i as usize).min(MAO.len() - 2);
    let resto = i - antes as f64;
    let entre = |a: f64, b: f64| a + (b - a) * resto;
    let (a, b) = (MAO[antes], MAO[antes + 1]);
    (PRIMEIRO as f64 + i, (entre(a.0, b.0), entre(a.1, b.1)))
}

/// O quadro de `Anim::Cair` em que a mão levantada está onde `mao_ate_os_pes` diz.
pub fn quadro_da_mao() -> f64 {
    // Meio quadro a mais: `cena` arredonda para baixo.
    balanco(0.0).0 + 0.5
}

/// Da ponta da mão levantada até os pés, a 100% de escala.
pub fn mao_ate_os_pes() -> (f64, f64) {
    let (_, mao) = balanco(0.0);
    (-mao.0, -mao.1)
}

impl Passo {
    pub(super) fn anim(self, lado: Lado) -> Anim {
        match self {
            Passo::Correndo { .. } | Passo::Empurrando | Passo::Fugindo { .. } => Anim::Andar(lado),
            Passo::Esperando => Anim::Parado(lado),
            Passo::Pulando { .. } | Passo::Pendurado { .. } => Anim::Cair,
            Passo::Encenando { anim, .. } => anim,
        }
    }
}

impl Pingo {
    /// Em pé no chão, sem nada importante para terminar.
    pub fn livre(&self) -> bool {
        self.giro.is_none()
            && self.apoio.is_none()
            && matches!(self.estado, Estado::Parado { .. } | Estado::Andando { .. })
    }

    /// No chão ou em cima da janela, sem estar no meio de nada: dá para falar com calma.
    pub fn sossegado(&self) -> bool {
        self.giro.is_none()
            && (matches!(
                self.estado,
                Estado::Parado { .. } | Estado::Andando { .. } | Estado::Sentado { .. }
            ) || self.programando())
    }

    pub fn sentado(&self) -> bool {
        matches!(self.estado, Estado::Sentado { .. })
    }

    /// Sentado, sai de lá para brincar. Quem pediu para ele ficar parado em cima de uma janela
    /// continua com ele lá.
    pub fn preparar(&mut self) {
        if !self.sentado() {
        } else if !self.na_janela() {
            self.mudar(Estado::Levantando);
        } else if self.modo != Modo::Parado {
            self.descer();
        }
    }

    pub fn brincando(&self) -> bool {
        matches!(self.estado, Estado::Brincando(_))
    }

    /// Chegou aonde `correr_ate` mandou.
    pub fn chegou(&self) -> bool {
        self.estado == Estado::Brincando(Passo::Esperando)
    }

    pub fn pendurado(&self) -> bool {
        matches!(self.estado, Estado::Brincando(Passo::Pendurado { .. }))
    }

    /// Fica quieto por um tempo, para falar.
    pub fn ficar_quieto(&mut self, segundos: f64) {
        let (programando, atuando) = (self.programando(), self.atuando());
        match &mut self.estado {
            Estado::Sentado { resta } | Estado::Parado { resta } => *resta = resta.max(segundos),
            _ if programando => self.largar_o_computador(),
            // Fala enquanto encena, sem parar no meio.
            _ if atuando => {}
            _ => self.mudar(Estado::Parado { resta: segundos }),
        }
    }

    /// Entre onde e onde os pés podem ficar.
    pub fn alcance(&self) -> (f64, f64) {
        limites(&self.mundo)
    }

    pub fn correr_ate(&mut self, x: f64) {
        let (min, max) = self.alcance();
        let destino = x.clamp(min, max).round();
        self.lado = if destino > self.x { Lado::Dir } else { Lado::Esq };
        self.marcar_lugar();
        let velocidade = self.pressa().max((destino - self.x).abs() / CORRIDA_MAIS_LONGA);
        self.mudar(Estado::Brincando(Passo::Correndo { destino, velocidade }));
    }

    /// Vai brincar longe daqui. Quem fica parado volta para este lugar depois.
    pub fn marcar_lugar(&mut self) {
        if self.modo == Modo::Parado {
            self.casa.get_or_insert(self.x);
        }
    }

    /// Pixels por segundo de uma corridinha.
    pub fn pressa(&self) -> f64 {
        self.velocidade() * PRESSA
    }

    /// Corre para este lado e agora está em `x`.
    pub fn fugir(&mut self, lado: Lado, x: f64, velocidade: f64) {
        (self.x, self.y) = (x, self.mundo.chao);
        if !matches!(self.estado, Estado::Brincando(Passo::Fugindo { .. })) || self.lado != lado {
            self.lado = lado;
            self.mudar(Estado::Brincando(Passo::Fugindo { velocidade }));
        }
    }

    /// Pula até a mão levantada chegar na altura `y`.
    pub fn pular_ate(&mut self, y: f64) {
        let topo = (y + mao_ate_os_pes().1 * self.mundo.escala).min(self.y);
        // Um pouco mais que o necessário, para não chegar parando.
        let velocidade = (2.2 * GRAVIDADE * self.mundo.escala * (self.y - topo)).sqrt();
        self.mudar(Estado::Brincando(Passo::Pulando { velocidade, topo }));
    }

    /// Pendurado, leva a mão para este ponto; o corpo vai junto.
    pub fn segurar(&mut self, x: f64, y: f64) {
        if let Estado::Brincando(Passo::Pendurado { passou }) = self.estado {
            let (_, mao) = balanco(passou);
            self.x = x - mao.0 * self.mundo.escala;
            self.y = (y - mao.1 * self.mundo.escala).min(self.mundo.chao);
        }
    }

    pub fn empurrar(&mut self, lado: Lado, x: f64) {
        self.x = x;
        if self.estado != Estado::Brincando(Passo::Empurrando) || self.lado != lado {
            self.lado = lado;
            self.mudar(Estado::Brincando(Passo::Empurrando));
        }
    }

    /// Fica nesta pose e neste lugar, na hora, até a próxima chamada.
    pub fn posar(&mut self, anim: Anim, quadro: f64, (x, y): (f64, f64), lado: Lado) {
        let aberta =
            matches!(self.estado, Estado::Brincando(Passo::Encenando { anim: a, aberta: true }) if a == anim);
        self.trocar_de_pose(Estado::Brincando(Passo::Encenando { anim, aberta }), quadro);
        (self.x, self.y, self.lado) = (x, y.min(self.mundo.chao), lado);
    }

    /// A pose pedida em `posar` já aparece na tela.
    pub fn posou(&self) -> bool {
        !matches!(self.estado, Estado::Brincando(Passo::Encenando { aberta: false, .. }))
    }

    /// Caiu de costas no chão, e vê passarinhos.
    pub fn tontear(&mut self) {
        if self.brincando() {
            self.y = self.mundo.chao;
            self.trocar_de_pose(Estado::Tombo { voltas: 1 }, 1.0);
        }
    }

    /// Sem virar o corpo antes.
    fn trocar_de_pose(&mut self, estado: Estado, quadro: f64) {
        self.mudar(estado);
        (self.angulo, self.giro, self.quadro) = (self.anim().ficha().giro, None, quadro);
    }

    /// Acaba a brincadeira: no ar, cai; no chão, volta à vida normal.
    pub fn largar(&mut self) {
        if !self.brincando() {
            return;
        }
        if self.y < self.mundo.chao {
            self.mudar(Estado::Caindo { velocidade: 0.0, de: self.y });
            self.prender_na_tela();
        } else {
            self.ficar_parado();
        }
    }

    pub(super) fn fps_brincando(&self, passo: Passo) -> f64 {
        match passo {
            Passo::Esperando => passo.anim(self.lado).ficha().fps,
            _ => FPS_MOVIMENTO,
        }
    }

    pub(super) fn brincar(&mut self, passo: Passo, dt: f64) {
        let ficha = passo.anim(self.lado).ficha();
        match passo {
            Passo::Correndo { destino, velocidade } => {
                let anda = (velocidade * dt).round().max(1.0);
                let falta = destino - self.x;
                if falta.abs() <= anda {
                    self.x = destino;
                    self.mudar(Estado::Brincando(Passo::Esperando));
                    return;
                }
                self.x += anda.copysign(falta);
                self.correr(velocidade, dt);
            }
            Passo::Esperando => {
                self.avancar_quadro(ficha.fps * dt, ficha.quadros);
            }
            Passo::Pulando { velocidade, topo } => {
                self.y -= velocidade * dt;
                // Os braços sobem até a posição de agarrar e ficam nela.
                self.quadro = (self.quadro + ficha.fps * dt).min(balanco(0.0).0 + 0.5);
                let velocidade = velocidade - GRAVIDADE * self.mundo.escala * dt;
                let chegou = self.y <= topo || velocidade <= 0.0;
                self.estado = Estado::Brincando(if chegou {
                    self.y = topo;
                    Passo::Pendurado { passou: 0.0 }
                } else {
                    Passo::Pulando { velocidade, topo }
                });
            }
            Passo::Pendurado { passou } => {
                let passou = passou + dt;
                // Meio quadro a mais: `cena` arredonda para baixo.
                self.quadro = balanco(passou).0 + 0.5;
                self.estado = Estado::Brincando(Passo::Pendurado { passou });
            }
            Passo::Empurrando => {
                self.avancar_quadro(ficha.fps * ESFORCO * dt, ficha.quadros);
            }
            Passo::Fugindo { velocidade } => self.correr(velocidade, dt),
            Passo::Encenando { anim, .. } => {
                self.estado = Estado::Brincando(Passo::Encenando { anim, aberta: true });
            }
        }
    }

    /// Mexe as pernas no ritmo desta velocidade.
    fn correr(&mut self, velocidade: f64, dt: f64) {
        let ficha = Anim::Andar(self.lado).ficha();
        let ritmo = (velocidade / self.velocidade()).min(PERNAS_NO_MAXIMO);
        self.avancar_quadro(ficha.fps * ritmo * dt, ficha.quadros);
    }
}

#[cfg(test)]
mod testes {
    use super::super::testes::{MUNDO, ate, no_chao};
    use super::*;

    /// Se a animação da queda for refeita, este teste avisa que `MAO` precisa mudar junto.
    #[test]
    fn a_mao_esta_mesmo_onde_a_tabela_diz() {
        let folha = crate::mascote::sprites::Folha::abrir(Anim::Cair, 1.0, None);
        let ancora = &Anim::Cair.ficha().ancora;
        let mut pixels = Vec::new();
        for (i, mao) in MAO.iter().enumerate() {
            folha.compor(PRIMEIRO + i, [[0; 3]; 3], &mut pixels);
            let alfa = |dy: f64| {
                let (x, y) = (ancora.x + mao.0, ancora.y + mao.1 + dy);
                pixels[(y.round() as usize * folha.largura + x.round() as usize) * 4 + 3]
            };
            assert!(alfa(3.0) > 200, "sem mão no quadro {}", PRIMEIRO + i);
            assert!(alfa(-3.0) < 50, "a mão está mais alta no quadro {}", PRIMEIRO + i);
        }
    }

    #[test]
    fn corre_pula_e_se_pendura_na_altura_pedida() {
        for fps in [30.0, 40.0, 60.0, 144.0] {
            let mut p = no_chao(MUNDO, 3);
            p.correr_ate(900.0);
            ate(&mut p, |p| p.chegou());
            assert_eq!((p.x, p.y), (900.0, MUNDO.chao));
            p.pular_ate(500.0);
            for _ in 0..200 {
                p.tique(1.0 / fps);
            }
            assert!(p.pendurado());
            p.segurar(960.0, 500.0);
            let (_, mao) = match p.estado {
                Estado::Brincando(Passo::Pendurado { passou }) => balanco(passou),
                _ => unreachable!(),
            };
            assert!((p.x + mao.0 - 960.0).abs() < 1e-6 && (p.y + mao.1 - 500.0).abs() < 1e-6);
            p.largar();
            assert_eq!(p.cena().anim, Anim::Cair);
            ate(&mut p, |p| p.livre());
            assert_eq!(p.y, MUNDO.chao);
        }
    }

    #[test]
    fn pendurado_solta_se_o_monitor_muda() {
        let mut p = no_chao(MUNDO, 3);
        p.pular_ate(500.0);
        ate(&mut p, |p| p.pendurado());
        let menor = crate::mascote::estado::Mundo { direita: 1280.0, chao: 672.0, fundo: 720.0, ..MUNDO };
        p.mudaram_telas(vec![menor]);
        assert!(!p.brincando());
        assert_eq!(p.cena().y, menor.chao);
        assert!(p.cena().x <= 1220.0);
    }

    #[test]
    fn o_mouse_nao_assusta_no_meio_da_brincadeira() {
        let mut p = no_chao(MUNDO, 3);
        p.correr_ate(900.0);
        p.mouse_entrou();
        assert!(p.brincando());
        p.largar();
        assert!(!p.brincando());
    }
}
