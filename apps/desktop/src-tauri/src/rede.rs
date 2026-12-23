//! A internet, pelo próprio Windows: sem biblioteca a mais e com o proxy que o PC já usa.
//!
//! Só endereços `https`. Nada da pessoa vai junto: nem nome, nem listas, nem identificador.

use std::ffi::c_void;
use std::fs::File;
use std::io::Write;
use std::path::Path;

use tauri::Url;
use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
};
use windows::Win32::Security::Cryptography::{
    BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALG_HANDLE, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
    BCryptHashData,
};
use windows::core::{Error, HSTRING, w};

const SEM_INTERNET: &str = "A internet não respondeu.";

/// Um arquivo que só vale se for exatamente o esperado.
#[derive(Clone, Debug, PartialEq)]
pub struct Arquivo {
    pub endereco: String,
    pub tamanho: u64,
    /// Em hexadecimal.
    pub sha256: String,
}

/// Lê uma resposta curta, com no máximo `limite` bytes.
pub fn ler(endereco: &str, limite: usize) -> Result<Vec<u8>, String> {
    let mut tudo = Vec::new();
    receber(endereco, |parte| {
        tudo.extend_from_slice(parte);
        if tudo.len() > limite { Err("A resposta veio grande demais.".into()) } else { Ok(()) }
    })?;
    Ok(tudo)
}

/// Baixa e confere. O arquivo só aparece em `destino` depois de conferido.
///
/// `andamento` recebe os bytes que já vieram e responde se é para continuar.
pub fn baixar(arquivo: &Arquivo, destino: &Path, andamento: impl Fn(u64) -> bool) -> Result<(), String> {
    let parcial = destino.with_extension("parcial");
    let resultado = baixar_em(&parcial, arquivo, andamento).and_then(|()| {
        std::fs::rename(&parcial, destino).map_err(|erro| format!("Não consegui guardar: {erro}"))
    });
    if resultado.is_err() {
        let _ = std::fs::remove_file(parcial);
    }
    resultado
}

fn baixar_em(parcial: &Path, arquivo: &Arquivo, andamento: impl Fn(u64) -> bool) -> Result<(), String> {
    let disco = |_| "Não consegui gravar no disco.".to_string();
    if let Some(pasta) = parcial.parent() {
        std::fs::create_dir_all(pasta).map_err(disco)?;
    }
    let mut saida = File::create(parcial).map_err(disco)?;
    let mut resumo = Resumo::novo().map_err(|erro| erro.message())?;
    let mut vieram = 0;
    receber(&arquivo.endereco, |parte| {
        vieram += parte.len() as u64;
        if vieram > arquivo.tamanho {
            return Err("O arquivo não é o esperado.".into());
        }
        resumo.somar(parte).map_err(|erro| erro.message())?;
        saida.write_all(parte).map_err(disco)?;
        if andamento(vieram) { Ok(()) } else { Err("Cancelado.".into()) }
    })?;
    saida.sync_all().map_err(disco)?;
    let certo = vieram == arquivo.tamanho
        && resumo.fim().map_err(|erro| erro.message())?.eq_ignore_ascii_case(&arquivo.sha256);
    if certo { Ok(()) } else { Err("O arquivo não chegou inteiro.".into()) }
}

/// Pede o endereço e entrega a resposta em partes.
fn receber(endereco: &str, mut usar: impl FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
    let url = Url::parse(endereco).ok().filter(|u| u.scheme() == "https").ok_or("Endereço estranho.")?;
    let servidor = HSTRING::from(url.host_str().ok_or("Endereço estranho.")?);
    let porta = url.port_or_known_default().unwrap_or(443);
    let caminho = match url.query() {
        Some(busca) => HSTRING::from(format!("{}?{busca}", url.path())),
        None => HSTRING::from(url.path()),
    };
    unsafe {
        let falha = |_: Error| SEM_INTERNET.to_string();
        let sessao =
            Ligacao::nova(WinHttpOpen(w!("Pingo"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(sessao.0, 10_000, 10_000, 15_000, 30_000).map_err(falha)?;
        let conexao = Ligacao::nova(WinHttpConnect(sessao.0, &servidor, porta, 0))?;
        // Os redirecionamentos são seguidos, menos os que saem do `https`.
        let pedido = Ligacao::nova(WinHttpOpenRequest(
            conexao.0,
            w!("GET"),
            &caminho,
            None,
            None,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(pedido.0, None, None, 0, 0, 0).map_err(falha)?;
        WinHttpReceiveResponse(pedido.0, std::ptr::null_mut()).map_err(falha)?;
        let mut situacao = 0u32;
        let mut bytes = size_of_val(&situacao) as u32;
        WinHttpQueryHeaders(
            pedido.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            None,
            Some((&raw mut situacao).cast()),
            &mut bytes,
            std::ptr::null_mut(),
        )
        .map_err(falha)?;
        if situacao != 200 {
            return Err(format!("O site respondeu {situacao}."));
        }
        let mut parte = vec![0u8; 64 * 1024];
        loop {
            let mut lidos = 0;
            WinHttpReadData(pedido.0, parte.as_mut_ptr().cast(), parte.len() as u32, &mut lidos)
                .map_err(falha)?;
            if lidos == 0 {
                return Ok(());
            }
            usar(&parte[..lidos as usize])?;
        }
    }
}

/// O que o WinHTTP abre e precisa ser fechado, na ordem contrária.
struct Ligacao(*mut c_void);

impl Ligacao {
    fn nova(aberta: *mut c_void) -> Result<Ligacao, String> {
        if aberta.is_null() { Err(SEM_INTERNET.into()) } else { Ok(Ligacao(aberta)) }
    }
}

impl Drop for Ligacao {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

/// O SHA-256 de algo que chega aos poucos.
struct Resumo(BCRYPT_HASH_HANDLE);

impl Resumo {
    fn novo() -> windows::core::Result<Resumo> {
        let mut resumo = Resumo(BCRYPT_HASH_HANDLE::default());
        unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut resumo.0, None, None, 0) }.ok()?;
        Ok(resumo)
    }

    fn somar(&mut self, parte: &[u8]) -> windows::core::Result<()> {
        unsafe { BCryptHashData(self.0, parte, 0) }.ok()
    }

    fn fim(self) -> windows::core::Result<String> {
        let mut bytes = [0u8; 32];
        unsafe { BCryptFinishHash(self.0, &mut bytes, 0) }.ok()?;
        Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }
}

impl Drop for Resumo {
    fn drop(&mut self) {
        unsafe {
            let _ = BCryptDestroyHash(self.0);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sha256_em_partes() {
        let mut resumo = Resumo::novo().unwrap();
        resumo.somar(b"a").unwrap();
        resumo.somar(b"bc").unwrap();
        assert_eq!(resumo.fim().unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn so_aceita_https() {
        for ruim in ["http://exemplo.com/a", "file:///C:/a", "ftp://exemplo.com", "nada", ""] {
            assert_eq!(ler(ruim, 10), Err("Endereço estranho.".into()), "{ruim}");
        }
    }

    /// Lê um arquivo pequeno do repositório do projeto.
    #[test]
    #[ignore = "usa a internet"]
    fn baixa_confere_e_nao_deixa_sobras() {
        let endereco = "https://raw.githubusercontent.com/Leozinnh/pingo/main/README.md";
        let texto = ler(endereco, 1 << 20).unwrap();
        assert!(ler(endereco, 10).is_err());
        assert_eq!(
            ler("https://github.com/Leozinnh/pingo/nao-existe", 1 << 20),
            Err("O site respondeu 404.".into())
        );

        let pasta = std::env::temp_dir().join(format!("pingo-rede-{}", std::process::id()));
        let destino = pasta.join("leia.md");
        let mut resumo = Resumo::novo().unwrap();
        resumo.somar(&texto).unwrap();
        let certo =
            Arquivo { endereco: endereco.into(), tamanho: texto.len() as u64, sha256: resumo.fim().unwrap() };
        let errado = Arquivo { sha256: "00".repeat(32), ..certo.clone() };
        assert!(baixar(&errado, &destino, |_| true).is_err());
        assert!(baixar(&certo, &destino, |_| false).is_err());
        assert_eq!(std::fs::read_dir(&pasta).unwrap().count(), 0);
        baixar(&certo, &destino, |_| true).unwrap();
        assert_eq!(std::fs::read(&destino).unwrap(), texto);
        assert_eq!(std::fs::read_dir(&pasta).unwrap().count(), 1);
        std::fs::remove_dir_all(pasta).unwrap();
    }
}
