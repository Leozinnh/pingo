//! Descobre quando a pessoa parou de falar, só pelo volume.

use std::collections::VecDeque;

use super::microfone::{BLOCO, TAXA};

const BLOCOS_POR_SEGUNDO: usize = TAXA / BLOCO;
/// O que fica na memória: nada disto vai para o disco.
const GUARDAR: usize = 20 * BLOCOS_POR_SEGUNDO;
/// Uma pausa deste tamanho encerra o pedido. As pausas do meio de uma frase são menores.
const PAUSA: usize = 15;
/// Com esta já dá para ir entendendo, enquanto se espera a outra.
const PAUSA_CURTA: usize = 5;
/// Quem chama e não diz nada tem este tempo para começar.
const PENSANDO: usize = 5 * BLOCOS_POR_SEGUNDO;
/// O maior pedido, para um lugar barulhento em que o silêncio nunca chega.
const MAXIMO: usize = 15 * BLOCOS_POR_SEGUNDO;
/// Menos que isto de som é um estalo ou uma tosse.
const MINIMO: usize = 3;
/// O que vai a mais de cada lado, para não cortar o começo nem o fim de uma palavra.
const FOLGA: usize = 3;

struct Bloco {
    amostras: Vec<i16>,
    volume: f32,
}

/// Os últimos segundos do microfone.
#[derive(Default)]
pub struct Memoria {
    blocos: VecDeque<Bloco>,
    /// Quantos blocos já saíram dela.
    sairam: usize,
}

#[derive(Debug, PartialEq)]
pub enum Pedido {
    /// Ainda está falando, ou pensando no que dizer.
    Falando,
    /// Chamou e não pediu nada.
    Vazio,
    /// O som do pedido, do "ei Pingo" até o fim.
    Pronto(Vec<i16>),
}

impl Memoria {
    pub fn guardar(&mut self, amostras: &[i16]) {
        let soma: f64 = amostras.iter().map(|a| (*a as f64).powi(2)).sum();
        let volume = (soma / amostras.len().max(1) as f64).sqrt() as f32;
        self.blocos.push_back(Bloco { amostras: amostras.to_vec(), volume });
        if self.blocos.len() > GUARDAR {
            self.blocos.pop_front();
            self.sairam += 1;
        }
    }

    /// Como está o pedido de quem disse "ei Pingo" neste trecho, contado em amostras.
    pub fn pedido(&self, inicio: u64, fim: u64) -> Pedido {
        let posicao = |amostra: u64| (amostra as usize / BLOCO).saturating_sub(self.sairam);
        let total = self.blocos.len();
        let inicio = posicao(inicio).min(total);
        let fim = posicao(fim).clamp(inicio, total);
        let limite = self.limite(inicio, fim);
        let mut faladas = (fim..total).filter(|i| self.blocos[*i].volume > limite);
        let quantas = faladas.clone().count();
        let ultima = faladas.next_back().unwrap_or(fim);

        let ate = if total - inicio >= MAXIMO {
            total
        } else if quantas >= MINIMO && total - ultima > PAUSA {
            (ultima + 1 + FOLGA).min(total)
        } else if quantas < MINIMO && total - fim >= PENSANDO {
            return Pedido::Vazio;
        } else {
            return Pedido::Falando;
        };
        Pedido::Pronto(self.som(inicio, ate))
    }

    /// O pedido até aqui, se a pessoa fez uma pausa e pode ter acabado. O número diz em que bloco ela
    /// se calou: se ele for `ja`, nada mudou desde a última vez.
    pub fn pausou(&self, inicio: u64, fim: u64, ja: Option<usize>) -> Option<(usize, Vec<i16>)> {
        let posicao = |amostra: u64| (amostra as usize / BLOCO).saturating_sub(self.sairam);
        let total = self.blocos.len();
        let inicio = posicao(inicio).min(total);
        let fim = posicao(fim).clamp(inicio, total);
        let limite = self.limite(inicio, fim);
        let mut faladas = (fim..total).filter(|i| self.blocos[*i].volume > limite);
        let quantas = faladas.clone().count();
        let ultima = faladas.next_back()?;
        let onde = ultima + self.sairam;
        if quantas < MINIMO || total - ultima <= PAUSA_CURTA || ja == Some(onde) {
            return None;
        }
        Some((onde, self.som(inicio, ultima + 1 + FOLGA)))
    }

    /// Se a última coisa dita foi mesmo neste bloco.
    pub fn calou_em(&self, inicio: u64, fim: u64, onde: usize) -> bool {
        self.pausou(inicio, fim, None).is_some_and(|(ultima, _)| ultima == onde)
    }

    /// O som do pedido, com a folga antes do começo.
    fn som(&self, inicio: usize, ate: usize) -> Vec<i16> {
        let de = inicio.saturating_sub(FOLGA);
        self.blocos.range(de..ate).flat_map(|b| b.amostras.iter().copied()).collect()
    }

    /// O volume que separa a voz do barulho do lugar: no meio do caminho entre os dois.
    fn limite(&self, inicio: usize, fim: usize) -> f32 {
        let volumes = |de: usize, ate: usize| {
            let mut v: Vec<f32> = self.blocos.range(de..ate).map(|b| b.volume).collect();
            v.sort_by(f32::total_cmp);
            v
        };
        // Quem chamou acabou de mostrar em que volume fala.
        let voz = volumes(inicio, fim);
        let voz = voz.get(voz.len() * 3 / 4).copied().unwrap_or(0.0).max(1.0);
        // Antes do chamado, os momentos mais quietos são o barulho do lugar.
        let lugar = volumes(0, inicio);
        let lugar = lugar.get(lugar.len() / 5).copied().unwrap_or(0.0).max(voz * 0.01);
        (lugar * voz).sqrt().clamp(voz * 0.08, voz * 0.4)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Cada letra é um décimo de segundo: `F` fala, `.` só o barulho do lugar.
    fn ouvir(cena: &str, voz: i16, lugar: i16) -> Pedido {
        let mut memoria = Memoria::default();
        for letra in cena.chars() {
            let volume = if letra == '.' { lugar } else { voz };
            memoria.guardar(&[volume; BLOCO]);
        }
        // O chamado está entre as letras 10 e 20.
        memoria.pedido(10 * BLOCO as u64, 20 * BLOCO as u64)
    }

    fn blocos(pedido: Pedido) -> usize {
        match pedido {
            Pedido::Pronto(som) => som.len() / BLOCO,
            outro => panic!("{outro:?}"),
        }
    }

    const CHAMOU: &str = "..........FFFFFFFFFF";

    #[test]
    fn espera_a_pausa_e_corta_o_silencio() {
        for (voz, lugar) in [(8000, 300), (900, 40), (2000, 0), (3000, 900)] {
            let falando = format!("{CHAMOU}...FFFFFFFFFF.......FFFFFFFFFF..............");
            assert_eq!(ouvir(&falando, voz, lugar), Pedido::Falando, "voz {voz} lugar {lugar}");
            // Do chamado ao fim são 40 blocos, com a folga dos dois lados.
            assert_eq!(blocos(ouvir(&format!("{falando}.."), voz, lugar)), 40 + 2 * FOLGA);
        }
    }

    #[test]
    fn a_pausa_curta_ja_traz_o_mesmo_som() {
        let mut memoria = Memoria::default();
        let falar = |memoria: &mut Memoria, cena: &str| {
            for (i, letra) in cena.chars().enumerate() {
                memoria.guardar(&[if letra == 'F' { 5000 + i as i16 } else { 50 }; BLOCO]);
            }
        };
        let (inicio, fim) = (10 * BLOCO as u64, 20 * BLOCO as u64);
        falar(&mut memoria, &format!("{CHAMOU}..FFFFF...."));
        assert!(memoria.pausou(inicio, fim, None).is_none());
        falar(&mut memoria, ".");
        let (onde, som) = memoria.pausou(inicio, fim, None).unwrap();
        assert!(memoria.pausou(inicio, fim, Some(onde)).is_none());
        assert_eq!(memoria.pedido(inicio, fim), Pedido::Falando);
        falar(&mut memoria, "..........");
        assert_eq!(memoria.pedido(inicio, fim), Pedido::Pronto(som));
        // Ela continuou: o que foi adiantado não vale mais.
        falar(&mut memoria, "FFFF......");
        assert_ne!(memoria.pausou(inicio, fim, Some(onde)).unwrap().0, onde);
    }

    #[test]
    fn so_o_chamado_e_vazio_depois_de_um_tempo() {
        assert_eq!(ouvir(&format!("{CHAMOU}{}", ".".repeat(49)), 5000, 100), Pedido::Falando);
        assert_eq!(ouvir(&format!("{CHAMOU}{}", ".".repeat(50)), 5000, 100), Pedido::Vazio);
        // Um estalo não é um pedido.
        assert_eq!(ouvir(&format!("{CHAMOU}....F{}", ".".repeat(45)), 5000, 100), Pedido::Vazio);
    }

    #[test]
    fn com_barulho_sem_fim_nao_grava_para_sempre() {
        assert_eq!(ouvir(&format!("{CHAMOU}{}", "F".repeat(139)), 5000, 100), Pedido::Falando);
        assert_eq!(blocos(ouvir(&format!("{CHAMOU}{}", "F".repeat(140)), 5000, 100)), 150 + FOLGA);
    }

    #[test]
    fn as_posicoes_valem_depois_que_a_memoria_encheu() {
        let mut memoria = Memoria::default();
        let cena = format!("{}{CHAMOU}FFFFF{}", ".".repeat(500), ".".repeat(PAUSA));
        for letra in cena.chars() {
            memoria.guardar(&[if letra == 'F' { 5000 } else { 50 }; BLOCO]);
        }
        assert_eq!(memoria.blocos.len(), GUARDAR);
        let pedido = memoria.pedido(510 * BLOCO as u64, 520 * BLOCO as u64);
        assert_eq!(blocos(pedido), 15 + 2 * FOLGA);
    }
}
