//! Limpar a pasta dos arquivos temporários.
//!
//! Fica o que está em uso e o que é das últimas 24 horas: pode ser de um programa aberto ou de uma
//! instalação que vai continuar depois de reiniciar. Atalhos para outras pastas nunca são seguidos.

use std::fs::{self, Metadata};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime};

const RECENTE: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Achado {
    pub arquivos: u64,
    pub bytes: u64,
}

impl Achado {
    /// "1.234 arquivos, 1,2 GB."
    pub fn resumo(&self) -> String {
        let quais = if self.arquivos == 1 { "arquivo" } else { "arquivos" };
        format!("{} {quais}, {}.", com_pontos(self.arquivos), tamanho(self.bytes))
    }
}

/// A pasta `%TEMP%`, se for mesmo uma. Um ajuste errado do Windows não pode custar outra pasta.
pub fn temporarios() -> Option<PathBuf> {
    let pasta = fs::canonicalize(std::env::temp_dir()).ok()?;
    parece_temporaria(&pasta).then_some(pasta)
}

fn parece_temporaria(pasta: &Path) -> bool {
    let nomes: Vec<_> = pasta
        .components()
        .filter_map(|c| match c {
            Component::Normal(nome) => Some(nome.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    nomes.iter().any(|nome| nome == "temp" || nome == "tmp")
}

/// Quanto dá para limpar, sem mexer em nada.
pub fn olhar(pasta: &Path) -> Achado {
    let mut achado = Achado::default();
    percorrer(pasta, SystemTime::now(), false, &mut achado);
    achado
}

/// Apaga e diz quanto foi. O que o Windows não deixar apagar está em uso e fica.
pub fn limpar(pasta: &Path) -> Achado {
    let mut achado = Achado::default();
    percorrer(pasta, SystemTime::now(), true, &mut achado);
    achado
}

fn percorrer(pasta: &Path, agora: SystemTime, apagar: bool, achado: &mut Achado) {
    let Ok(itens) = fs::read_dir(pasta) else { return };
    for item in itens.flatten() {
        // Estes dados são do próprio item: de um atalho, e não do lugar para onde ele leva.
        let Ok(dados) = item.metadata() else { continue };
        let velho = velho(&dados, agora);
        if dados.is_symlink() {
            continue;
        }
        if dados.is_dir() {
            percorrer(&item.path(), agora, apagar, achado);
            if apagar && velho {
                // Só apaga se ficou vazia.
                let _ = fs::remove_dir(item.path());
            }
        } else if velho && (!apagar || fs::remove_file(item.path()).is_ok()) {
            achado.arquivos += 1;
            achado.bytes += dados.len();
        }
    }
}

/// Um arquivo tirado de um pacote guarda a data antiga de mudança, mas foi criado agora.
fn velho(dados: &Metadata, agora: SystemTime) -> bool {
    [dados.modified(), dados.created()].into_iter().all(|quando| {
        quando.is_ok_and(|quando| agora.duration_since(quando).is_ok_and(|passou| passou > RECENTE))
    })
}

pub fn tamanho(bytes: u64) -> String {
    let mb = bytes as f64 / (1u64 << 20) as f64;
    match mb {
        0.0..1.0 => format!("{} KB", bytes.div_ceil(1024)),
        1.0..1024.0 => format!("{} MB", mb.floor()),
        _ => format!("{:.1} GB", mb / 1024.0).replace('.', ","),
    }
}

fn com_pontos(numero: u64) -> String {
    let algarismos = numero.to_string();
    let mut texto = String::new();
    for (i, letra) in algarismos.chars().enumerate() {
        if i > 0 && (algarismos.len() - i).is_multiple_of(3) {
            texto.push('.');
        }
        texto.push(letra);
    }
    texto
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs::{File, FileTimes};
    use std::os::windows::fs::{FileTimesExt, OpenOptionsExt};

    fn criar(arquivo: &Path, horas: [u64; 2]) {
        fs::create_dir_all(arquivo.parent().unwrap()).unwrap();
        fs::write(arquivo, [0; 1000]).unwrap();
        envelhecer(arquivo, horas);
    }

    /// Há quantas horas foi criado e mudado.
    fn envelhecer(caminho: &Path, [criado, mudado]: [u64; 2]) {
        let ha = |horas: u64| SystemTime::now() - Duration::from_secs(horas * 3600);
        // Sem isto o Windows não abre pastas.
        const PASTAS_TAMBEM: u32 = 0x0200_0000;
        let aberto = File::options().write(true).custom_flags(PASTAS_TAMBEM).open(caminho).unwrap();
        aberto.set_times(FileTimes::new().set_created(ha(criado)).set_modified(ha(mudado))).unwrap();
    }

    #[test]
    fn apaga_so_o_que_e_velho_e_nao_esta_em_uso() {
        let base = std::env::temp_dir().join(format!("pingo-faxina-{}", std::process::id()));
        let (temp, fora) = (base.join("Temp"), base.join("documentos"));
        criar(&temp.join("velho.txt"), [48, 48]);
        criar(&temp.join("de hoje.txt"), [48, 2]);
        criar(&temp.join("recém-extraído.txt"), [1, 9000]);
        criar(&temp.join("pasta velha/fundo/a.txt"), [48, 48]);
        criar(&temp.join("em uso.txt"), [48, 48]);
        criar(&fora.join("importante.txt"), [48, 48]);
        envelhecer(&temp.join("pasta velha/fundo"), [48, 48]);
        envelhecer(&temp.join("pasta velha"), [48, 48]);
        let atalho = temp.join("atalho");
        let feito = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([&atalho, &fora])
            .output()
            .unwrap();
        assert!(feito.status.success() && atalho.join("importante.txt").exists());

        let em_uso = File::options().read(true).share_mode(1).open(temp.join("em uso.txt")).unwrap();
        assert_eq!(olhar(&temp), Achado { arquivos: 3, bytes: 3000 });
        assert!(temp.join("velho.txt").exists(), "olhar não apaga");
        assert_eq!(limpar(&temp), Achado { arquivos: 2, bytes: 2000 });
        drop(em_uso);

        for (nome, fica) in [
            ("velho.txt", false),
            ("pasta velha", false),
            ("de hoje.txt", true),
            ("recém-extraído.txt", true),
            ("em uso.txt", true),
        ] {
            assert_eq!(temp.join(nome).exists(), fica, "{nome}");
        }
        assert!(fora.join("importante.txt").exists(), "seguiu o atalho");
        fs::remove_dir(&atalho).unwrap();
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn so_aceita_uma_pasta_de_temporarios() {
        for (pasta, sim) in [
            (r"C:\Users\Ana\AppData\Local\Temp", true),
            (r"C:\Users\Ana\AppData\Local\Temp\3", true),
            (r"\\?\D:\tmp", true),
            (r"C:\", false),
            (r"C:\Users\Ana", false),
            (r"C:\Users\Ana\Documents\Contemplar", false),
        ] {
            assert_eq!(parece_temporaria(Path::new(pasta)), sim, "{pasta}");
        }
    }

    #[test]
    fn numeros_como_se_escreve() {
        let achado = |arquivos, bytes| Achado { arquivos, bytes }.resumo();
        assert_eq!(achado(1, 500), "1 arquivo, 1 KB.");
        assert_eq!(achado(1234, 5 << 20), "1.234 arquivos, 5 MB.");
        assert_eq!(achado(1_234_567, 3 << 29), "1.234.567 arquivos, 1,5 GB.");
        assert!(achado(9_999_999, 999 << 30).chars().count() <= 34);
    }
}
