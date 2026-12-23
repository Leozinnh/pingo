//! A tela que cobre os monitores no jeito "obrigar", e o que garante que ela nunca prenda ninguém.
//!
//! Ela roda em outro processo (o próprio programa, aberto com `--descanso`), e some sozinha se:
//! o descanso acabar, o Pingo fechar, o Pingo parar de dar sinal, ou passar do limite, contado
//! em uma linha de execução que só faz isso. Se for ela que travar, o Pingo a encerra.

use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio, exit};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use super::ciclo::{MINUTO, Ms};
use super::{cobertura, relogio};

const ARGUMENTO: &str = "--descanso";
/// O maior descanso que a aba aceita.
const MAIOR: Ms = 60 * MINUTO;
/// Tolerância além da hora de acabar.
const FOLGA: Ms = 10_000;
/// Segundos sem sinal do Pingo até considerar que ele travou.
const SEM_SINAL: u32 = 10;
/// O processo saiu porque a pessoa segurou o botão ou Esc.
pub const SAIDA_DE_EMERGENCIA: i32 = 3;

pub enum Situacao {
    Aberta,
    Terminou,
    /// Pela saída de emergência, pelo Gerenciador de Tarefas ou por um erro.
    Interrompida,
}

/// A tela de descanso, vista do lado do Pingo. Fecha ao deixar de existir.
pub struct Capa {
    processo: Child,
}

impl Capa {
    pub fn abrir(resta: Ms) -> std::io::Result<Capa> {
        let processo = Command::new(std::env::current_exe()?)
            .args([ARGUMENTO, &resta.to_string()])
            .stdin(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()?;
        Ok(Capa { processo })
    }

    /// Diz à tela que o Pingo está bem e vê como ela está.
    pub fn conferir(&mut self) -> Situacao {
        if let Some(canal) = &mut self.processo.stdin {
            // Só falha se ela já tiver fechado, e isso aparece logo abaixo.
            let _ = canal.write_all(&[1]);
        }
        match self.processo.try_wait() {
            Ok(None) => Situacao::Aberta,
            Ok(Some(saida)) if saida.success() => Situacao::Terminou,
            Ok(Some(_)) | Err(_) => Situacao::Interrompida,
        }
    }
}

impl Drop for Capa {
    fn drop(&mut self) {
        // Fechar o canal manda a tela sair.
        drop(self.processo.stdin.take());
        for _ in 0..20 {
            if !matches!(self.processo.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.processo.kill();
        let _ = self.processo.wait();
    }
}

/// Quanto dura o descanso, se este processo foi aberto para ser a tela dele.
pub fn pedido() -> Option<Ms> {
    let mut argumentos = std::env::args().skip(1);
    if argumentos.next()? != ARGUMENTO {
        return None;
    }
    // Sem um tempo que faça sentido, não cobre nada.
    Some(argumentos.next().and_then(|v| v.parse().ok()).unwrap_or(0).min(MAIOR))
}

/// Decide quando a tela precisa sair, sem depender da janela nem do Pingo.
struct Vigia {
    limite: Ms,
    sem_sinal: u32,
}

impl Vigia {
    /// Chamado uma vez por segundo. Os segundos sem sinal são contados aqui, e não no relógio:
    /// com o PC suspenso ninguém dá sinal, e isso não é travar.
    fn deve_sair(&mut self, agora: Ms, teve_sinal: bool) -> bool {
        self.sem_sinal = if teve_sinal { 0 } else { self.sem_sinal + 1 };
        agora >= self.limite || self.sem_sinal >= SEM_SINAL
    }
}

/// A vida do processo da tela de descanso.
pub fn viver(resta: Ms) -> ! {
    let sinal = Arc::new(AtomicBool::new(true));
    let mut vigia = Vigia { limite: relogio::real() + resta + FOLGA, sem_sinal: 0 };
    let visto = sinal.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            if vigia.deve_sair(relogio::real(), visto.swap(false, Ordering::Relaxed)) {
                exit(0);
            }
        }
    });
    std::thread::spawn(move || {
        let mut canal = std::io::stdin().lock();
        while canal.read(&mut [0; 16]).is_ok_and(|lidos| lidos > 0) {
            sinal.store(true, Ordering::Relaxed);
        }
        // O canal fechou: o descanso acabou ou o Pingo não existe mais.
        exit(0);
    });
    if resta > 0
        && let Err(erro) = cobertura::cobrir(resta)
    {
        eprintln!("não consegui cobrir a tela: {erro}");
    }
    exit(0)
}

/// Uma ideia do que fazer no descanso. Muda com `vez`.
pub fn sugestao(vez: u64) -> (&'static str, &'static str) {
    const IDEIAS: [(&str, &str); 8] = [
        ("Olhe para longe", "Escolha algo a uns seis metros."),
        ("Beba água", "Um copo inteiro, sem pressa."),
        ("Solte os ombros", "Suba, segure um pouco e deixe cair."),
        ("Levante um pouco", "Dê uma volta e estique as pernas."),
        ("Estique os dedos", "Abra bem as mãos e feche devagar."),
        ("Gire o pescoço", "Devagar, um lado de cada vez."),
        ("Respire fundo", "Quatro segundos entrando, seis saindo."),
        ("Pisque bastante", "Olhando a tela, a gente pisca menos."),
    ];
    IDEIAS[(vez % IDEIAS.len() as u64) as usize]
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sai_no_limite_mesmo_com_o_pingo_dando_sinal() {
        let mut v = Vigia { limite: 5 * MINUTO, sem_sinal: 0 };
        let saiu = (1..).map(|s| s * 1000).find(|&agora| v.deve_sair(agora, true)).unwrap();
        assert_eq!(saiu, 5 * MINUTO);
    }

    #[test]
    fn sai_se_o_pingo_travar_mas_nao_por_um_atraso() {
        let mut v = Vigia { limite: Ms::MAX, sem_sinal: 0 };
        for _ in 0..100 {
            assert!((1..SEM_SINAL).all(|_| !v.deve_sair(0, false)));
            assert!(!v.deve_sair(0, true));
        }
        assert_eq!((1..).find(|_| v.deve_sair(0, false)), Some(SEM_SINAL));
    }

    #[test]
    fn suspensao_no_descanso_sai_so_se_ja_passou_da_hora() {
        let mut v = Vigia { limite: 10 * MINUTO, sem_sinal: 0 };
        assert!(!v.deve_sair(MINUTO, true));
        // Acordou quatro minutos depois, e o Pingo ainda não deu sinal.
        assert!(!v.deve_sair(5 * MINUTO, false));
        assert!(v.deve_sair(90 * MINUTO, true));
    }
}
