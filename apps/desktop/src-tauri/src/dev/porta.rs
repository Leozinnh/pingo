//! Quem está usando uma porta do computador, e como encerrá-lo depois da confirmação.

use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
use windows::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable, TCP_TABLE_OWNER_PID_LISTENER};
use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6};
use windows::Win32::System::Threading::{
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess,
    WaitForSingleObject,
};

use super::processos::Aberto;

#[derive(Clone, Debug, PartialEq)]
pub struct Dono {
    pub id: u32,
    /// "node.exe".
    pub nome: String,
    /// O começo da linha de comando, para saber qual dos programas é.
    pub linha: String,
    /// Do Windows, ou de outra conta: não oferecemos encerrar.
    pub protegido: bool,
}

/// Os números dos programas que esperam conexões nesta porta.
fn ouvindo(porta: u16) -> Vec<u32> {
    let mut donos = Vec::new();
    // O tamanho de cada linha e onde ficam a porta e o dono, em pedaços de 4 bytes.
    for (familia, linha, da_porta, do_dono) in [(AF_INET.0, 6, 2, 5), (AF_INET6.0, 14, 5, 13)] {
        let mut memoria = vec![0u32; 1024];
        for _ in 0..4 {
            let mut tamanho = memoria.len() as u32 * 4;
            let codigo = unsafe {
                GetExtendedTcpTable(
                    Some(memoria.as_mut_ptr().cast()),
                    &mut tamanho,
                    false,
                    familia as u32,
                    TCP_TABLE_OWNER_PID_LISTENER,
                    0,
                )
            };
            if codigo == ERROR_INSUFFICIENT_BUFFER.0 {
                memoria = vec![0; tamanho as usize / 4 + 256];
                continue;
            }
            if codigo == 0 {
                let quantas = memoria[0] as usize;
                for l in memoria[1..].chunks_exact(linha).take(quantas) {
                    // A porta vem na ordem da rede, nos dois primeiros bytes.
                    let esta = u16::from_be_bytes([l[da_porta] as u8, (l[da_porta] >> 8) as u8]);
                    if esta == porta && !donos.contains(&l[do_dono]) {
                        donos.push(l[do_dono]);
                    }
                }
            }
            break;
        }
    }
    donos
}

/// `None` se a porta está livre.
pub fn quem(porta: u16) -> Option<Dono> {
    let id = *ouvindo(porta).first()?;
    Some(conhecer(id))
}

fn conhecer(id: u32) -> Dono {
    let aberto = Aberto::novo(id);
    let caminho = aberto.as_ref().and_then(Aberto::caminho).unwrap_or_default();
    let nome = caminho.rsplit('\\').next().unwrap_or("").to_string();
    let linha = aberto.as_ref().and_then(Aberto::linha).unwrap_or_default();
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
    let protegido = id <= 4
        || id == std::process::id()
        || caminho.is_empty()
        || caminho.to_lowercase().starts_with(&format!("{windows}\\"))
        || Aberto::com(id, PROCESS_TERMINATE).is_none();
    let nome = if nome.is_empty() { "o próprio Windows".into() } else { nome };
    Dono { id, nome, linha, protegido }
}

pub enum Erro {
    /// A porta já não é dele.
    Mudou,
    Recusado,
}

/// Encerra o programa, se ele ainda for o dono da porta: entre a pergunta e o sim, pode ter mudado.
pub fn encerrar(porta: u16, id: u32) -> Result<String, Erro> {
    if !ouvindo(porta).contains(&id) {
        return Err(Erro::Mudou);
    }
    let dono = conhecer(id);
    if dono.protegido {
        return Err(Erro::Recusado);
    }
    let direitos = PROCESS_TERMINATE | PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION;
    let aberto = Aberto::com(id, direitos).ok_or(Erro::Recusado)?;
    unsafe {
        TerminateProcess(aberto.cabo(), 1).map_err(|_| Erro::Recusado)?;
        WaitForSingleObject(aberto.cabo(), 3000);
    }
    Ok(dono.nome)
}

/// O que ele está rodando, para caber em uma linha do balão: "node server.js".
pub fn resumo(dono: &Dono) -> String {
    let partes = super::tarefas::separar(&dono.linha);
    let curto = |p: &String| p.replace('/', "\\").rsplit('\\').next().unwrap_or(p).to_string();
    let texto = partes
        .iter()
        .skip(1)
        .filter(|p| !p.starts_with('-'))
        .take(3)
        .map(curto)
        .collect::<Vec<_>>()
        .join(" ");
    let texto = if texto.is_empty() { format!("número {}", dono.id) } else { texto };
    if texto.chars().count() <= 32 { texto } else { texto.chars().take(31).chain(['…']).collect() }
}

#[cfg(test)]
mod testes {
    use std::net::TcpListener;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn acha_quem_esta_na_porta_nos_dois_enderecos() {
        for endereco in ["127.0.0.1:0", "[::1]:0"] {
            let Ok(ouvinte) = TcpListener::bind(endereco) else { continue };
            let porta = ouvinte.local_addr().unwrap().port();
            let dono = quem(porta).expect("estou ouvindo nela");
            assert_eq!(dono.id, std::process::id());
            assert!(dono.protegido, "ele nunca encerra a si mesmo");
            assert!(matches!(encerrar(porta, dono.id), Err(Erro::Recusado)));
            drop(ouvinte);
            assert_eq!(quem(porta), None);
        }
    }

    #[test]
    fn so_encerra_quem_ainda_e_o_dono() {
        // Um servidor de verdade, em outro programa.
        let livre = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = livre.local_addr().unwrap().port();
        drop(livre);
        let codigo = format!("require('net').createServer().listen({porta},'127.0.0.1')");
        let Ok(mut filho) = Command::new("node").args(["-e", &codigo]).creation_flags(0x0800_0000).spawn()
        else {
            return;
        };
        let comeco = Instant::now();
        while quem(porta).is_none() && comeco.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(50));
        }
        let dono = quem(porta).unwrap();
        assert_eq!((dono.id, dono.nome.as_str(), dono.protegido), (filho.id(), "node.exe", false));
        assert!(matches!(encerrar(porta, std::process::id()), Err(Erro::Mudou)));
        assert_eq!(encerrar(porta, dono.id).ok().unwrap(), "node.exe");
        filho.wait().unwrap();
        assert_eq!(quem(porta), None);
    }

    #[test]
    fn o_resumo_cabe_no_balao() {
        let dono =
            |linha: &str| Dono { id: 9, nome: "node.exe".into(), linha: linha.into(), protegido: false };
        assert_eq!(
            resumo(&dono(r#""C:\Program Files\nodejs\node.exe" --inspect D:\loja\server.js dev"#)),
            "server.js dev"
        );
        assert_eq!(resumo(&dono("node")), "número 9");
        assert!(resumo(&dono(&format!("node {}", "a".repeat(90)))).chars().count() <= 32);
    }
}
