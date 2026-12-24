//! Dois Pingos varrem os pixels da tela até não sobrar nenhum.

use super::super::papel::{Papel, Sorte, espalhar};
use super::{Cena, Elenco, Lugar, sinal};
use crate::mascote::{Anim, Lado};

const VAZIO: [u8; 3] = [16, 16, 24];
const POEIRA: [[u8; 3]; 4] = [[250, 120, 90], [90, 200, 250], [250, 220, 110], [170, 130, 250]];

struct Faxineiro {
    linhas: Vec<usize>,
    lado: Lado,
    andou: f64,
}

struct Grao {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    vida: f64,
    cor: [u8; 3],
}

pub struct Faxina {
    lugar: Lugar,
    sorte: Sorte,
    t: f64,
    /// Tamanho do Pingo: uma linha de varrição tem a altura dele.
    escala: f64,
    altura: f64,
    equipe: [Faxineiro; 2],
    poeira: Vec<Grao>,
    brilhos: Vec<(f64, f64)>,
    limpo: f64,
}

impl Faxina {
    pub fn nova(lugar: Lugar, mut sorte: Sorte) -> Faxina {
        let linhas = (lugar.a / (280.0 * lugar.e)).round().clamp(2.0, 8.0) as usize;
        let altura = lugar.a / linhas as f64;
        let meio = linhas.div_ceil(2);
        let brilhos =
            (0..5).map(|_| (sorte.entre(0.1, 0.9) * lugar.l, sorte.entre(0.15, 0.85) * lugar.a)).collect();
        // Um desce a partir do alto e o outro sobe a partir do chão. As linhas saem do fim da lista.
        let equipe = [
            Faxineiro { linhas: (0..meio).rev().collect(), lado: Lado::Dir, andou: 0.0 },
            Faxineiro { linhas: (meio..linhas).collect(), lado: Lado::Esq, andou: 0.0 },
        ];
        Faxina {
            lugar,
            sorte,
            t: 0.0,
            escala: (altura / 178.0 * 100.0).round() / 100.0,
            altura,
            equipe,
            poeira: Vec::new(),
            brilhos,
            limpo: 0.0,
        }
    }

    fn folga(&self) -> f64 {
        150.0 * self.escala
    }

    /// Onde estão os pés de quem já andou isto, e a vassoura.
    fn lugar_de(&self, lado: Lado, andou: f64) -> (f64, f64) {
        let x = match lado {
            Lado::Dir => andou - self.folga(),
            Lado::Esq => self.lugar.l + self.folga() - andou,
        };
        (x, x + sinal(lado) * 58.0 * self.escala)
    }
}

impl Cena for Faxina {
    fn avancar(&mut self, dt: f64, fundo: &mut Papel) {
        self.t += dt;
        let passo = 130.0 * self.escala * dt;
        let lado_do_bloco = (14.0 * self.lugar.e).round();
        let desfiado = 80.0 * self.escala;
        let total = self.lugar.l + 2.0 * self.folga();
        for i in 0..self.equipe.len() {
            let Some(&linha) = self.equipe[i].linhas.last() else { continue };
            let (lado, antes) = (self.equipe[i].lado, self.equipe[i].andou);
            let agora = antes + passo;
            let topo = (linha as f64 * self.altura).round();
            let base = ((linha + 1) as f64 * self.altura).round();
            let (de, ate) = (self.lugar_de(lado, antes).1, self.lugar_de(lado, agora).1);
            // Cada bloco some um pouco antes ou depois, para a borda ficar desfiada.
            let (menor, maior) = (de.min(ate) - desfiado, de.max(ate) + desfiado);
            let ultima = (self.lugar.l / lado_do_bloco).ceil();
            let colunas =
                ((menor / lado_do_bloco).floor().max(0.0), (maior / lado_do_bloco).ceil().min(ultima));
            for c in colunas.0 as i64..colunas.1.max(0.0) as i64 {
                let x = c as f64 * lado_do_bloco;
                for l in 0..((base - topo) / lado_do_bloco).ceil() as i64 {
                    let limite =
                        x + sinal(lado) * desfiado * espalhar(c as u64, l as u64 + linha as u64 * 99);
                    if (de < limite) != (ate < limite) {
                        let y = topo + l as f64 * lado_do_bloco;
                        let y1 = (y + lado_do_bloco).min(base);
                        fundo.encher(x, y, x + lado_do_bloco, y1, VAZIO, 1.0);
                    }
                }
            }
            if self.sorte.fracao() < dt * 22.0 && (0.0..self.lugar.l).contains(&ate) {
                self.poeira.push(Grao {
                    x: ate,
                    y: base - 8.0 * self.escala,
                    vx: sinal(lado) * self.sorte.entre(20.0, 130.0) * self.escala,
                    vy: -self.sorte.entre(30.0, 110.0) * self.escala,
                    vida: 0.9,
                    cor: self.sorte.um_de(&POEIRA),
                });
            }
            let quem = &mut self.equipe[i];
            quem.andou = agora;
            if agora >= total {
                quem.linhas.pop();
                quem.andou = 0.0;
                quem.lado = if lado == Lado::Dir { Lado::Esq } else { Lado::Dir };
            }
        }
        for g in &mut self.poeira {
            g.x += g.vx * dt;
            g.y += g.vy * dt;
            g.vy += 180.0 * self.escala * dt;
            g.vida -= dt;
        }
        self.poeira.retain(|g| g.vida > 0.0);
        if self.equipe.iter().all(|f| f.linhas.is_empty()) {
            self.limpo += dt;
        }
    }

    fn frente(&mut self, papel: &mut Papel, elenco: &mut Elenco) {
        let s = self.escala;
        for quem in &self.equipe {
            let Some(&linha) = quem.linhas.last() else { continue };
            let chao = ((linha + 1) as f64 * self.altura).round() - 10.0 * s;
            let (x, _) = self.lugar_de(quem.lado, quem.andou);
            elenco.andando_como(papel, Anim::Varrer(quem.lado), quem.andou, (x, chao), s);
        }
        for g in &self.poeira {
            papel.placa((g.x, g.y), (3.5 * s, 3.5 * s), 0.0, 0.0, g.cor, g.vida.min(0.5) * 2.0);
        }
        // Tudo limpo: uns brilhos, um depois do outro.
        for (i, &(x, y)) in self.brilhos.iter().enumerate() {
            let t = (self.limpo - 0.4 - i as f64 * 0.55) / 1.2;
            if (0.0..1.0).contains(&t) {
                let raio = (t * std::f64::consts::PI).sin() * 34.0 * self.lugar.e;
                papel.risco((x - raio, y), (x + raio, y), 3.0 * self.lugar.e, [230, 240, 255], 1.0);
                papel.risco((x, y - raio), (x, y + raio), 3.0 * self.lugar.e, [230, 240, 255], 1.0);
                papel.brilho(x, y, raio + 1.0, [200, 225, 255], 0.8);
            }
        }
    }

    fn acabou(&self) -> bool {
        self.limpo > 5.0
    }
}
