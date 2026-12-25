//! O que ocupa espaço: soma as pastas de um disco e mostra as maiores.
//!
//! Só olha: aqui não há nada que apague, mova ou mude arquivos. Atalhos do sistema de arquivos não são
//! seguidos, para nada contar duas vezes, e o que está só na nuvem não ocupa espaço aqui.

use std::fs::Metadata;
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use serde::Serialize;
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, w};

use crate::saude;

/// O que é menor que isto entra só na soma da pasta: são milhares e não resolvem nada.
const MENOR: u64 = 10 * 1024 * 1024;
/// Quantas pastas olhar ao mesmo tempo.
const JUNTAS: usize = 4;
/// Quantos itens mostrar de cada pasta.
const MOSTRAR: usize = 40;
/// O arquivo está na nuvem, e abri-lo o traria para cá.
const SO_NA_NUVEM: u32 = 0x0040_0000 | 0x0004_0000 | 0x1000;

static QUADRO: Mutex<Quadro> = Mutex::new(Quadro { medindo: None, pronto: None });

struct Quadro {
    medindo: Option<Arc<Medida>>,
    pronto: Option<Pronto>,
}

/// O que se sabe enquanto ele ainda está somando.
struct Medida {
    raiz: PathBuf,
    arquivos: AtomicU64,
    bytes: AtomicU64,
    /// Pastas em que o Windows não deixa entrar.
    fechadas: AtomicU64,
    parar: AtomicBool,
    /// Quantas linhas de execução ainda podem ser abertas.
    livres: AtomicUsize,
}

struct Pronto {
    raiz: PathBuf,
    no: No,
    arquivos: u64,
    fechadas: u64,
    segundos: f64,
}

/// Uma pasta ou um arquivo grande.
#[derive(Debug)]
struct No {
    nome: String,
    bytes: u64,
    pasta: bool,
    /// Do maior para o menor.
    filhos: Vec<No>,
}

#[derive(Serialize)]
pub struct Disco {
    raiz: String,
    total: u64,
    livre: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Retrato {
    medindo: bool,
    arquivos: u64,
    bytes: u64,
    fechadas: u64,
    segundos: f64,
    /// O disco ou a pasta que foi medida.
    raiz: String,
    /// A pasta que está sendo mostrada, se já houver resultado.
    pasta: Option<Pasta>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pasta {
    caminho: String,
    bytes: u64,
    itens: Vec<Item>,
    /// O que não aparece na lista, somado.
    resto: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    nome: String,
    bytes: u64,
    pasta: bool,
    /// Dá para entrar e ver o que há de grande dentro.
    abre: bool,
}

impl Medida {
    fn nova(raiz: PathBuf) -> Medida {
        Medida {
            raiz,
            arquivos: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            fechadas: AtomicU64::new(0),
            parar: AtomicBool::new(false),
            livres: AtomicUsize::new(JUNTAS - 1),
        }
    }

    fn pegar_vaga(&self) -> bool {
        self.livres.try_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1)).is_ok()
    }

    /// Soma uma pasta e tudo o que há dentro dela.
    fn somar(&self, caminho: &Path, nome: String) -> No {
        let mut no = No { nome, bytes: 0, pasta: true, filhos: Vec::new() };
        let Ok(itens) = std::fs::read_dir(caminho) else {
            self.fechadas.fetch_add(1, Ordering::Relaxed);
            return no;
        };
        let (mut arquivos, mut soltos) = (0, 0);
        let mut pastas = Vec::new();
        for item in itens.flatten() {
            if self.parar.load(Ordering::Relaxed) {
                return no;
            }
            // No Windows isto já veio na lista: não é preciso abrir cada arquivo.
            let (Ok(tipo), Ok(dados)) = (item.file_type(), item.metadata()) else { continue };
            if tipo.is_symlink() {
                continue;
            }
            let nome = item.file_name().to_string_lossy().into_owned();
            if tipo.is_dir() {
                pastas.push((item.path(), nome));
                continue;
            }
            let bytes = ocupa(&dados);
            arquivos += 1;
            soltos += bytes;
            if bytes >= MENOR {
                no.filhos.push(No { nome, bytes, pasta: false, filhos: Vec::new() });
            }
        }
        self.arquivos.fetch_add(arquivos, Ordering::Relaxed);
        self.bytes.fetch_add(soltos, Ordering::Relaxed);
        no.bytes = soltos;

        let mut prontas = Vec::with_capacity(pastas.len());
        std::thread::scope(|s| {
            let mut fora = Vec::new();
            let ultima = pastas.len().saturating_sub(1);
            for (i, (caminho, nome)) in pastas.into_iter().enumerate() {
                // A última fica com esta aqui mesmo, que senão só esperaria.
                if i < ultima && self.pegar_vaga() {
                    fora.push(s.spawn(move || {
                        devagar();
                        let no = self.somar(&caminho, nome);
                        self.livres.fetch_add(1, Ordering::AcqRel);
                        no
                    }));
                } else {
                    prontas.push(self.somar(&caminho, nome));
                }
            }
            prontas.extend(fora.into_iter().filter_map(|f| f.join().ok()));
        });
        for pasta in prontas {
            no.bytes += pasta.bytes;
            if pasta.bytes >= MENOR {
                no.filhos.push(pasta);
            }
        }
        no.filhos.sort_unstable_by_key(|no| std::cmp::Reverse(no.bytes));
        no.filhos.shrink_to_fit();
        no
    }
}

/// Deixa o resto do computador passar na frente.
fn devagar() {
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
}

fn ocupa(dados: &Metadata) -> u64 {
    if dados.file_attributes() & SO_NA_NUVEM != 0 { 0 } else { dados.file_size() }
}

impl Pronto {
    /// O item em `caminho`, que precisa estar dentro do que foi medido.
    fn achar(&self, caminho: &Path) -> Option<&No> {
        let mut no = &self.no;
        for parte in caminho.strip_prefix(&self.raiz).ok()?.components() {
            let Component::Normal(nome) = parte else { return None };
            let nome = nome.to_string_lossy();
            no = no.filhos.iter().find(|f| f.nome == nome)?;
        }
        Some(no)
    }

    fn mostrar(&self, caminho: &Path) -> Option<Pasta> {
        let no = self.achar(caminho).filter(|no| no.pasta)?;
        let itens: Vec<Item> = no
            .filhos
            .iter()
            .take(MOSTRAR)
            .map(|f| Item {
                nome: f.nome.clone(),
                bytes: f.bytes,
                pasta: f.pasta,
                abre: f.pasta && !f.filhos.is_empty(),
            })
            .collect();
        let somados: u64 = itens.iter().map(|i| i.bytes).sum();
        Some(Pasta {
            caminho: caminho.to_string_lossy().into_owned(),
            bytes: no.bytes,
            itens,
            resto: no.bytes.saturating_sub(somados),
        })
    }
}

fn quadro() -> MutexGuard<'static, Quadro> {
    QUADRO.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
pub fn espaco_discos() -> Vec<Disco> {
    saude::discos().map(|(letra, total, livre)| Disco { raiz: format!("{letra}:\\"), total, livre }).collect()
}

/// Como está a medida e, se ela já acabou, o que há em `caminho` (ou no começo de tudo).
#[tauri::command]
pub fn espaco(caminho: Option<String>) -> Retrato {
    let quadro = quadro();
    if let Some(m) = &quadro.medindo {
        return Retrato {
            medindo: true,
            arquivos: m.arquivos.load(Ordering::Relaxed),
            bytes: m.bytes.load(Ordering::Relaxed),
            fechadas: m.fechadas.load(Ordering::Relaxed),
            segundos: 0.0,
            raiz: m.raiz.to_string_lossy().into_owned(),
            pasta: None,
        };
    }
    let Some(p) = &quadro.pronto else {
        return Retrato {
            medindo: false,
            arquivos: 0,
            bytes: 0,
            fechadas: 0,
            segundos: 0.0,
            raiz: String::new(),
            pasta: None,
        };
    };
    let onde = caminho.map_or_else(|| p.raiz.clone(), PathBuf::from);
    Retrato {
        medindo: false,
        arquivos: p.arquivos,
        bytes: p.no.bytes,
        fechadas: p.fechadas,
        segundos: p.segundos,
        raiz: p.raiz.to_string_lossy().into_owned(),
        pasta: p.mostrar(&onde).or_else(|| p.mostrar(&p.raiz)),
    }
}

/// Começa a somar um dos discos. Se já estiver somando outro, larga aquele.
#[tauri::command]
pub fn espaco_medir(raiz: String) -> Result<(), String> {
    if !espaco_discos().iter().any(|d| d.raiz == raiz) {
        return Err("Não achei esse disco.".into());
    }
    medir(PathBuf::from(raiz)).map_err(|erro| format!("Não consegui começar: {erro}"))
}

fn medir(raiz: PathBuf) -> std::io::Result<()> {
    let medida = Arc::new(Medida::nova(raiz));
    if let Some(antes) = quadro().medindo.replace(medida.clone()) {
        antes.parar.store(true, Ordering::Relaxed);
    }
    std::thread::Builder::new().name("espaco".into()).spawn(move || {
        devagar();
        let inicio = Instant::now();
        let no = medida.somar(&medida.raiz, String::new());
        let mut quadro = quadro();
        // Outra pode ter começado no lugar desta.
        if !quadro.medindo.as_ref().is_some_and(|m| Arc::ptr_eq(m, &medida)) {
            return;
        }
        quadro.medindo = None;
        if !medida.parar.load(Ordering::Relaxed) {
            quadro.pronto = Some(Pronto {
                raiz: medida.raiz.clone(),
                no,
                arquivos: medida.arquivos.load(Ordering::Relaxed),
                fechadas: medida.fechadas.load(Ordering::Relaxed),
                segundos: inicio.elapsed().as_secs_f64(),
            });
        }
    })?;
    Ok(())
}

#[tauri::command]
pub fn espaco_parar() {
    if let Some(medida) = quadro().medindo.take() {
        medida.parar.store(true, Ordering::Relaxed);
    }
}

/// Abre no Explorador de Arquivos. Só vale para o que está no resultado, e só abre: não executa nada.
#[tauri::command]
pub fn espaco_abrir(caminho: String) -> Result<(), String> {
    let caminho = PathBuf::from(caminho);
    let pasta = {
        let quadro = quadro();
        let no = quadro.pronto.as_ref().and_then(|p| p.achar(&caminho)).ok_or("Isso não está na lista.")?;
        no.pasta
    };
    if !caminho.exists() {
        return Err("Isso não existe mais.".into());
    }
    // De um arquivo, mostra a pasta com ele marcado.
    let texto = caminho.to_string_lossy();
    let argumentos = if pasta { format!("\"{texto}\"") } else { format!("/select,\"{texto}\"") };
    let argumentos = HSTRING::from(argumentos);
    let abriu =
        unsafe { ShellExecuteW(None, w!("open"), w!("explorer.exe"), &argumentos, None, SW_SHOWNORMAL) };
    if abriu.0 as isize > 32 { Ok(()) } else { Err("Não consegui abrir.".into()) }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um arquivo do tamanho pedido que não ocupa espaço de verdade.
    fn arquivo(caminho: &Path, megas: u64) {
        std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        std::fs::File::create(caminho).unwrap().set_len(megas * 1024 * 1024).unwrap();
    }

    #[test]
    fn soma_ordena_e_junta_os_pequenos() {
        let raiz = std::env::temp_dir().join(format!("pingo-espaco-{}", std::process::id()));
        arquivo(&raiz.join("jogos/grande.bin"), 60);
        arquivo(&raiz.join("jogos/fase/mapa.bin"), 20);
        arquivo(&raiz.join("jogos/leia.txt"), 1);
        arquivo(&raiz.join("fotos/a.jpg"), 12);
        arquivo(&raiz.join("miudos/a.txt"), 2);
        arquivo(&raiz.join("solto.iso"), 30);
        let medida = Medida::nova(raiz.clone());
        let no = medida.somar(&raiz, String::new());
        assert_eq!(medida.livres.load(Ordering::Relaxed), JUNTAS - 1);
        let mb = |b: u64| b / 1024 / 1024;
        assert_eq!((mb(no.bytes), medida.arquivos.load(Ordering::Relaxed)), (125, 6));
        let pronto = Pronto { raiz: raiz.clone(), no, arquivos: 6, fechadas: 0, segundos: 0.0 };
        let tudo = pronto.mostrar(&raiz).unwrap();
        let nomes: Vec<_> = tudo.itens.iter().map(|i| (i.nome.as_str(), mb(i.bytes), i.abre)).collect();
        assert_eq!(nomes, [("jogos", 81, true), ("solto.iso", 30, false), ("fotos", 12, true)]);
        assert_eq!(mb(tudo.resto), 2);
        let jogos = pronto.mostrar(&raiz.join("jogos")).unwrap();
        assert_eq!((jogos.itens[0].nome.as_str(), mb(jogos.resto)), ("grande.bin", 1));
        // Fora do que foi medido, ou que é arquivo, não se entra.
        assert!(pronto.mostrar(&raiz.join("..")).is_none());
        assert!(pronto.mostrar(&raiz.join("solto.iso")).is_none());
        assert!(pronto.achar(Path::new("C:\\Windows")).is_none());
        std::fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn para_quando_pedem() {
        let medida = Medida::nova(std::env::temp_dir());
        medida.parar.store(true, Ordering::Relaxed);
        let inicio = Instant::now();
        medida.somar(&std::env::temp_dir(), String::new());
        assert!(inicio.elapsed().as_secs() < 2);
    }
}
