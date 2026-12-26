//! A visita: o Pingo de um amigo entra andando, entrega o recado e vai embora acenando.

use super::cenas::{Cena, Elenco, Lugar};
use super::letreiro::{Letra, Letreiro};
use super::papel::{Cor, Papel, suave};
use crate::mascote::{Anim, Lado};

const FUNDO: Cor = [49, 32, 89];
const CONTORNO: Cor = [118, 82, 206];
const TEXTO: Cor = [245, 242, 255];
const NOME: Cor = [96, 205, 255];

pub struct Visita {
    lugar: Lugar,
    /// Onde é o chão: a barra de tarefas fica de fora.
    chao: f64,
    /// Lê o recado por este tempo.
    le: f64,
    t: f64,
    andou: f64,
    x: f64,
    nome: Option<Letreiro>,
    recado: Option<Letreiro>,
}

impl Visita {
    pub fn nova(lugar: Lugar, chao: f64, nome: &str, recado: &str) -> Visita {
        let Lugar { l, e, .. } = lugar;
        let letra = |altura: f64, cor| Letra { altura: altura * e, cor, borda: None, cabe: 340.0 * e };
        Visita {
            lugar,
            chao,
            le: (5.0 + recado.chars().count() as f64 * 0.09).min(20.0),
            t: 0.0,
            andou: 0.0,
            x: l + 80.0 * e,
            nome: Letreiro::novo(&format!("O Pingo de {nome}"), &letra(15.0, NOME)),
            recado: Letreiro::novo(recado, &letra(18.0, TEXTO)),
        }
    }

    fn anda(&self) -> f64 {
        150.0 * self.lugar.e
    }

    fn para_em(&self) -> f64 {
        self.lugar.l * 0.72
    }

    /// Quando ele chega ao lugar do recado.
    fn chega(&self) -> f64 {
        (self.lugar.l + 80.0 * self.lugar.e - self.para_em()) / self.anda()
    }
}

impl Cena for Visita {
    fn avancar(&mut self, dt: f64, _: &mut Papel) {
        self.t += dt;
        let (chega, sai) = (self.chega(), self.chega() + self.le);
        if self.t < chega {
            self.x -= self.anda() * dt;
            self.andou += self.anda() * dt;
        } else if self.t > sai {
            self.x += self.anda() * dt;
            self.andou += self.anda() * dt;
        }
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let e = self.lugar.e;
        let (chega, sai) = (self.chega(), self.chega() + self.le);
        let (onde, tamanho) = ((self.x, self.chao), 0.8 * e);
        if self.t < chega {
            return elenco.andando(papel, Lado::Esq, self.andou, onde, tamanho);
        }
        if self.t > sai {
            return elenco.andando(papel, Lado::Dir, self.andou, onde, tamanho);
        }
        let aqui = self.t - chega;
        let acenando = aqui < 2.4 || self.t > sai - 2.0;
        let anim = if acenando { Anim::Acenar } else { Anim::Falar(Lado::Esq) };
        elenco.repetindo(papel, anim, aqui, onde, tamanho);

        // O balão, acima da cabeça.
        let (Some(nome), Some(recado)) = (&self.nome, &self.recado) else { return };
        let opaco = suave((aqui / 0.3).min(1.0)) * suave(((sai - self.t) / 0.3).clamp(0.0, 1.0));
        let (l, a) =
            (nome.l.max(recado.l) as f64 / 2.0 + 18.0 * e, (nome.a + recado.a) as f64 / 2.0 + 16.0 * e);
        let base = self.chao - 190.0 * e;
        let y = base - a;
        let bico = [
            (self.x - 12.0 * e, base - 4.0 * e),
            (self.x + 12.0 * e, base - 4.0 * e),
            (self.x, base + 14.0 * e),
        ];
        papel.placa((self.x, y), (l + 2.0 * e, a + 2.0 * e), 0.0, 16.0 * e, CONTORNO, opaco);
        papel.poligono(&bico, CONTORNO, opaco);
        papel.placa((self.x, y), (l, a), 0.0, 14.0 * e, FUNDO, opaco);
        nome.carimbar(papel, self.x, y - a + 10.0 * e + nome.a as f64 / 2.0, opaco);
        recado.carimbar(papel, self.x, y + a - 10.0 * e - recado.a as f64 / 2.0, opaco);
    }

    fn acabou(&self) -> bool {
        self.t > self.chega() + self.le && self.x > self.lugar.l + 60.0 * self.lugar.e
    }
}
