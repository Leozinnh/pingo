//! Quantos quadros por segundo este computador aguenta com folga.
//!
//! Ao abrir, o Pingo olha os núcleos, a memória e a velocidade do processador e escolhe
//! um nível. Depois ele se vigia: se os quadros começarem a atrasar, baixa um nível, e
//! volta quando o computador folgar.

use std::hint::black_box;
use std::time::Instant;

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nivel {
    /// Só quando nem o nível fraco está dando conta.
    Minimo,
    Fraco,
    Medio,
    Forte,
}

impl Nivel {
    /// O máximo de quadros por segundo neste nível.
    pub fn fps(self) -> f64 {
        match self {
            Nivel::Minimo => 30.0,
            Nivel::Fraco => 40.0,
            Nivel::Medio => 50.0,
            Nivel::Forte => 60.0,
        }
    }

    fn abaixo(self) -> Nivel {
        match self {
            Nivel::Forte => Nivel::Medio,
            Nivel::Medio => Nivel::Fraco,
            _ => Nivel::Minimo,
        }
    }

    fn acima(self) -> Nivel {
        match self {
            Nivel::Minimo => Nivel::Fraco,
            Nivel::Fraco => Nivel::Medio,
            _ => Nivel::Forte,
        }
    }
}

/// O que se sabe do computador.
#[derive(Clone, Copy, Debug)]
struct Maquina {
    nucleos: usize,
    memoria_gb: f64,
    /// Milissegundos de um trabalho fixo, parecido com montar um quadro.
    teste_ms: f64,
}

impl Maquina {
    fn olhar() -> Maquina {
        let mut memoria =
            MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        // Se falhar, a memória fica em zero e o computador conta como mais fraco.
        unsafe {
            let _ = GlobalMemoryStatusEx(&mut memoria);
        }
        Maquina {
            nucleos: std::thread::available_parallelism().map_or(1, |n| n.get()),
            memoria_gb: memoria.ullTotalPhys as f64 / (1u64 << 30) as f64,
            teste_ms: testar_velocidade(),
        }
    }

    fn nivel(&self) -> Nivel {
        let nota = |bom: bool, medio: bool| if bom { 2 } else { medio as u32 };
        let total = nota(self.nucleos > 8, self.nucleos > 4)
            // Um PC de 8 GB informa um pouco menos que isso, e um de 16 GB também.
            + nota(self.memoria_gb > 14.0, self.memoria_gb > 6.5)
            + nota(self.teste_ms < TESTE_BOM, self.teste_ms < TESTE_MEDIO);
        match total {
            0..=2 => Nivel::Fraco,
            3..=4 => Nivel::Medio,
            _ => Nivel::Forte,
        }
    }
}

/// Um Ryzen 7 5700X faz o teste em cerca de 1 ms.
const TESTE_BOM: f64 = 1.6;
const TESTE_MEDIO: f64 = 2.6;

/// O menor tempo entre várias tentativas: as outras podem ter sido interrompidas.
fn testar_velocidade() -> f64 {
    let mut pixels = vec![97u8; 256 * 1024];
    (0..8)
        .map(|_| {
            let inicio = Instant::now();
            for volta in 1..=VOLTAS_TESTE {
                let mut antes = volta;
                for p in black_box(&mut pixels).iter_mut() {
                    // Cada conta depende da anterior, então mede um núcleo só, sem atalhos.
                    antes = (*p as u32 * 200 + antes * 55) >> 8;
                    *p = antes as u8;
                }
            }
            inicio.elapsed().as_secs_f64() * 1000.0
        })
        .fold(f64::INFINITY, f64::min)
}

const VOLTAS_TESTE: u32 = 3;

/// Quadros observados antes de decidir se está atrasando.
const JANELA: u32 = 240;
/// Janelas seguidas sem atraso para tentar o nível de cima.
const JANELAS_BOAS: u32 = 10;

pub struct Ritmo {
    detectado: Nivel,
    nivel: Nivel,
    economia: bool,
    /// Atualizações do monitor por segundo.
    pub hz: f64,
    /// Fração de atualização que ficou devendo quando a conta não é exata.
    sobra: f64,
    quadros: u32,
    atrasados: u32,
    boas: u32,
}

impl Ritmo {
    pub fn novo(hz: f64) -> Ritmo {
        // Para experimentar em um PC forte como fica em um fraco.
        let nivel = match std::env::var("PINGO_PC").as_deref() {
            Ok("fraco") => Nivel::Fraco,
            Ok("medio") => Nivel::Medio,
            Ok("forte") => Nivel::Forte,
            _ => Maquina::olhar().nivel(),
        };
        Ritmo::com_nivel(nivel, hz)
    }

    fn com_nivel(nivel: Nivel, hz: f64) -> Ritmo {
        Ritmo { detectado: nivel, nivel, economia: false, hz, sobra: 0.0, quadros: 0, atrasados: 0, boas: 0 }
    }

    fn nivel(&self) -> Nivel {
        if self.economia { self.nivel.min(Nivel::Fraco) } else { self.nivel }
    }

    /// O máximo de quadros por segundo agora.
    pub fn teto(&self) -> f64 {
        self.nivel().fps()
    }

    /// Com a economia de bateria do Windows ligada, ele também economiza.
    pub fn conferir_bateria(&mut self) {
        let mut energia = SYSTEM_POWER_STATUS::default();
        let lido = unsafe { GetSystemPowerStatus(&mut energia) };
        self.economia = lido.is_ok() && energia.SystemStatusFlag == 1;
    }

    /// Um número inteiro de atualizações do monitor que dê quase `fps`, se houver: é o mais liso.
    fn divisor(&self, fps: f64) -> Option<f64> {
        let vezes = (self.hz / fps).round().max(1.0);
        let real = self.hz / vezes;
        let maximo = if self.nivel() == Nivel::Forte { 1.25 } else { 1.1 };
        // Nunca menos de 30, o mínimo que ainda parece movimento.
        let minimo = (fps * 0.85).max(fps.min(29.9));
        (minimo..=fps * maximo).contains(&real).then_some(vezes)
    }

    /// Quantas atualizações do monitor esperar até o próximo quadro.
    ///
    /// Sem divisor exato, alterna: 40 FPS em um monitor de 60 Hz são 1, 2, 1, 2...
    pub fn esperar(&mut self, fps: f64) -> u32 {
        if let Some(vezes) = self.divisor(fps) {
            self.sobra = 0.0;
            return vezes as u32;
        }
        let ideal = self.hz / fps + self.sobra;
        let vezes = ideal.floor().max(1.0);
        self.sobra = (ideal - vezes).clamp(0.0, 1.0);
        vezes as u32
    }

    /// Anota um quadro em movimento e muda de nível se for preciso.
    pub fn anotar(&mut self, atrasou: bool) {
        self.quadros += 1;
        self.atrasados += atrasou as u32;
        if self.quadros < JANELA {
            return;
        }
        let ruim = self.atrasados * 10 > JANELA;
        let boa = self.atrasados * 50 < JANELA;
        (self.quadros, self.atrasados) = (0, 0);
        self.boas = if boa { self.boas + 1 } else { 0 };
        if ruim {
            self.nivel = self.nivel.abaixo();
        } else if self.boas >= JANELAS_BOAS {
            self.boas = 0;
            self.nivel = self.nivel.acima().min(self.detectado);
        }
    }

    /// Uma linha para mostrar no menu.
    pub fn resumo(&self) -> String {
        let pc = match self.detectado {
            Nivel::Forte => "PC forte",
            Nivel::Medio => "PC médio",
            _ => "PC fraco",
        };
        let fps = self.divisor(self.teto()).map_or(self.teto(), |vezes| self.hz / vezes);
        let motivo = if self.economia { " · bateria" } else { "" };
        format!("{pc} · {fps:.0} FPS{motivo}")
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Quadros por segundo de verdade, contando dez segundos.
    fn fps_real(nivel: Nivel, hz: f64) -> f64 {
        let mut ritmo = Ritmo::com_nivel(nivel, hz);
        let (mut atualizacoes, mut quadros) = (0, 0);
        while (atualizacoes as f64) < hz * 10.0 {
            atualizacoes += ritmo.esperar(ritmo.teto());
            quadros += 1;
        }
        quadros as f64 / 10.0
    }

    #[test]
    fn cada_nivel_fica_na_sua_faixa_em_qualquer_monitor() {
        for hz in [59.94, 60.0, 75.0, 100.0, 120.0, 144.0, 165.0, 240.0] {
            for (nivel, min, max) in [
                (Nivel::Forte, 54.0, 76.0),
                (Nivel::Medio, 45.0, 55.5),
                (Nivel::Fraco, 35.9, 44.5),
                (Nivel::Minimo, 29.9, 33.5),
            ] {
                let fps = fps_real(nivel, hz);
                println!("{nivel:?} em {hz} Hz: {fps:.1}");
                assert!((min..=max).contains(&fps), "{nivel:?} em {hz} Hz deu {fps}");
            }
        }
    }

    #[test]
    fn classifica_computadores_conhecidos() {
        let nivel = |nucleos, memoria_gb, teste_ms| Maquina { nucleos, memoria_gb, teste_ms }.nivel();
        assert_eq!(nivel(16, 31.9, 1.0), Nivel::Forte);
        assert_eq!(nivel(12, 15.8, 1.2), Nivel::Forte);
        assert_eq!(nivel(8, 7.8, 1.8), Nivel::Medio);
        assert_eq!(nivel(8, 15.8, 2.0), Nivel::Medio);
        assert_eq!(nivel(4, 7.8, 2.0), Nivel::Fraco);
        assert_eq!(nivel(4, 3.9, 3.5), Nivel::Fraco);
        assert_eq!(nivel(2, 0.0, 9.0), Nivel::Fraco);
    }

    #[test]
    fn baixa_quando_atrasa_e_volta_quando_folga_sem_passar_do_detectado() {
        let mut ritmo = Ritmo::com_nivel(Nivel::Medio, 60.0);
        let janela = |ritmo: &mut Ritmo, um_em: u32| (0..JANELA).for_each(|i| ritmo.anotar(i % um_em == 0));
        janela(&mut ritmo, 4);
        assert_eq!(ritmo.nivel, Nivel::Fraco);
        for _ in 0..5 {
            janela(&mut ritmo, 2);
        }
        assert_eq!(ritmo.nivel, Nivel::Minimo, "nunca menos de 30");
        for _ in 0..JANELAS_BOAS * 5 {
            janela(&mut ritmo, JANELA);
        }
        assert_eq!(ritmo.nivel, Nivel::Medio);
    }

    #[test]
    fn economia_de_bateria_limita_sem_perder_o_nivel() {
        let mut ritmo = Ritmo::com_nivel(Nivel::Forte, 60.0);
        ritmo.economia = true;
        assert_eq!(ritmo.teto(), 40.0);
        ritmo.economia = false;
        assert_eq!(ritmo.teto(), 60.0);
    }

    #[test]
    fn mostra_este_computador() {
        let maquina = Maquina::olhar();
        println!("{maquina:?} -> {:?}", maquina.nivel());
        assert!(maquina.memoria_gb > 0.5 && maquina.teste_ms > 0.0);
    }
}
