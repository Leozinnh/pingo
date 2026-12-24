//! Transforma o som em texto com o whisper.cpp, no próprio computador.
//!
//! Ele roda em um processo à parte, que abre, responde e fecha: a memória que ele usa volta
//! para o Windows, e o Pingo continua leve. O som vai direto de um programa para o outro.

use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::System::Threading::CREATE_NO_WINDOW;

use super::microfone::TAXA;

/// Mais que isto, algo travou.
const LIMITE: Duration = Duration::from_secs(40);
/// Mostra a ele o nome do Pingo e o tipo de frase que vem.
const DICA: &str = "Ei Pingo, adicione na lista de tarefas: revisar o contrato. Ei Pingo, coloca leite na lista de compras. \
     Ei Pingo, limpa meu cache. Ei Pingo, limpa meu DNS. Ei Pingo, abracadabra. \
     Ei Pingo, que horas são? Ei Pingo, hackeie tudo! Ei Pingo, hackeia o computador.";

/// O programa vem junto com o Pingo, na mesma pasta.
pub fn programa() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name("whisper-cli.exe")).filter(|p| p.is_file())
}

/// O whisper.cpp foi preparado para estes processadores, que existem desde 2013.
pub fn computador_serve() -> bool {
    std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("fma")
        && std::is_x86_feature_detected!("f16c")
}

/// Uma transcrição que corre enquanto ele ainda escuta. Quem a larga, cancela.
pub struct Transcricao {
    linha: Option<JoinHandle<std::io::Result<String>>>,
    desistir: Arc<AtomicBool>,
}

impl Transcricao {
    pub fn comecar(modelo: PathBuf, som: Vec<i16>) -> Transcricao {
        let desistir = Arc::new(AtomicBool::new(false));
        let desistiu = desistir.clone();
        let linha = std::thread::spawn(move || {
            let programa = programa().ok_or(std::io::ErrorKind::NotFound)?;
            transcrever(&programa, &modelo, &som, &desistiu)
        });
        Transcricao { linha: Some(linha), desistir }
    }

    pub fn terminar(mut self) -> std::io::Result<String> {
        let linha = self.linha.take().ok_or(std::io::ErrorKind::NotFound)?;
        linha.join().unwrap_or_else(|_| Err(std::io::Error::other("a transcrição quebrou")))
    }
}

impl Drop for Transcricao {
    fn drop(&mut self) {
        self.desistir.store(true, Relaxed);
    }
}

fn transcrever(
    programa: &Path,
    modelo: &Path,
    som: &[i16],
    desistir: &AtomicBool,
) -> std::io::Result<String> {
    // Metade dos processadores: rápido, sem travar o que a pessoa está fazendo.
    let nucleos = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(2, 8);
    let mut filho = Command::new(programa)
        .arg("--model")
        .arg(modelo)
        // Lendo o som da entrada, ele só escreve o texto na saída com `--output-txt`.
        .args([
            "--file",
            "-",
            "--output-txt",
            "--language",
            "pt",
            "--no-timestamps",
            "--no-prints",
            "--no-fallback",
        ])
        .args(["--beam-size", "1", "--best-of", "1", "--suppress-nst", "--prompt", DICA])
        .args(["--threads", &nucleos.to_string(), "--audio-ctx", &contexto(som.len()).to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()?;
    // Se ele fechar antes de ler tudo, o motivo aparece no fim.
    let mandado = filho.stdin.take().map_or(Ok(()), |mut entrada| entrada.write_all(&em_wav(som)));
    let comecou = Instant::now();
    let fim = loop {
        if let Some(fim) = filho.try_wait()? {
            break fim;
        }
        if comecou.elapsed() > LIMITE || desistir.load(Relaxed) {
            filho.kill()?;
            filho.wait()?;
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(15));
    };
    if !fim.success() {
        mandado?;
        return Err(std::io::Error::other(format!("o whisper terminou com {fim}")));
    }
    let mut texto = Vec::new();
    if let Some(mut saida) = filho.stdout.take() {
        saida.read_to_end(&mut texto)?;
    }
    Ok(limpar(&String::from_utf8_lossy(&texto)))
}

/// Quanto do tempo de 30 segundos do modelo usar: 50 partes por segundo de som, com folga.
/// Sem isto, uma frase de 3 segundos custaria o mesmo que 30.
fn contexto(amostras: usize) -> usize {
    (amostras * 50 / TAXA + 128).next_multiple_of(64).clamp(384, 1500)
}

/// As linhas em uma só, sem as marcas de ruído, como "[Música]" e "(risos)".
fn limpar(texto: &str) -> String {
    let mut limpo = String::new();
    let mut dentro = 0;
    for letra in texto.chars() {
        match letra {
            '[' | '(' => dentro += 1,
            ']' | ')' => dentro = (dentro - 1).max(0),
            _ if dentro == 0 => limpo.push(letra),
            _ => {}
        }
    }
    limpo.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn em_wav(som: &[i16]) -> Vec<u8> {
    let (taxa, bytes) = (TAXA as u32, som.len() as u32 * 2);
    let mut wav = Vec::with_capacity(44 + bytes as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    // Sem compressão, um canal.
    wav.extend([1, 0, 1, 0]);
    wav.extend(taxa.to_le_bytes());
    wav.extend((taxa * 2).to_le_bytes());
    // Dois bytes, 16 bits por amostra.
    wav.extend([2, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    wav.extend(som.iter().flat_map(|a| a.to_le_bytes()));
    wav
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn limpa_marcas_e_quebras_de_linha() {
        assert_eq!(limpar("\r\n [Música] Ei Pingo,\r\n anota (risos) isso.\n"), "Ei Pingo, anota isso.");
        assert_eq!(limpar("[BLANK_AUDIO]"), "");
        assert_eq!(limpar("a) comprar pão"), "a comprar pão");
    }

    /// `PINGO_SOM` é um WAV de 16 kHz, e `PINGO_ESPERA`, um pedaço do que ele diz.
    #[test]
    #[ignore = "precisa do whisper-cli, do modelo e de uma gravação"]
    fn entende_uma_gravacao() {
        let caminho = |nome| PathBuf::from(std::env::var(nome).unwrap());
        let wav = std::fs::read(caminho("PINGO_SOM")).unwrap();
        let som: Vec<i16> = wav[44..].as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
        let texto =
            transcrever(&caminho("PINGO_WHISPER"), &caminho("PINGO_MODELO"), &som, &AtomicBool::new(false))
                .unwrap();
        println!("{texto}");
        assert!(texto.contains(&std::env::var("PINGO_ESPERA").unwrap()), "{texto}");
    }

    #[test]
    fn wav_tem_o_tamanho_certo() {
        let wav = em_wav(&[1, -1, 256]);
        assert_eq!(wav.len(), 50);
        assert_eq!(wav[4..8], 42u32.to_le_bytes());
        assert_eq!(wav[44..], [1, 0, 255, 255, 0, 1]);
    }

    #[test]
    fn o_contexto_acompanha_o_som() {
        assert_eq!(contexto(TAXA), 384);
        assert_eq!(contexto(TAXA * 10), 640);
        assert_eq!(contexto(TAXA * 60), 1500);
    }
}
