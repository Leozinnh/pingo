//! "Explica esse erro": manda à DeepSeek o erro que a pessoa acabou de copiar.
//!
//! Só lê a área de transferência quando ela pede. Senhas e chaves são cobertas antes de enviar.

use super::segredo;
use crate::copiados;
use crate::ia::Falha;
use crate::mascote::Controle;

/// O começo de um erro diz o que foi; o fim, onde foi.
const COMECO: usize = 1000;
const FIM: usize = 2000;

pub fn explicar(pingo: Controle) -> Result<String, Falha> {
    let copiado = copiados::ler(pingo.janela()).unwrap_or_default();
    let texto = preparar(&copiado)?;
    let ia = super::ia().ok_or(Falha::nova("Ainda estou acordando.", "Tente de novo daqui a pouco."))?;
    ia.explicar(&texto)
}

fn preparar(copiado: &str) -> Result<String, Falha> {
    let copiado = copiado.trim();
    if copiado.is_empty() {
        return Err(Falha::nova("Não achei nada copiado.", "Copie o erro e peça de novo."));
    }
    // Uma palavra só com cara de senha não é um erro.
    if !copiado.contains(char::is_whitespace) && copiados::secreto(copiado) {
        return Err(Falha::nova("Isso parece uma senha!", "Não mando para ninguém."));
    }
    let letras: Vec<char> = segredo::mascarar(copiado).chars().collect();
    if letras.len() <= COMECO + FIM {
        return Ok(letras.into_iter().collect());
    }
    let junto = |parte: &[char]| parte.iter().collect::<String>();
    Ok(format!("{}\n[…]\n{}", junto(&letras[..COMECO]), junto(&letras[letras.len() - FIM..])))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corta_o_meio_e_cobre_os_segredos() {
        assert!(preparar("  \n ").is_err());
        assert!(preparar("Xk9#mPq2vL7!").is_err());
        let erro =
            "TypeError: Cannot read properties of undefined (reading 'map')\n    at App (src/App.tsx:12:7)";
        assert_eq!(preparar(erro).unwrap(), erro);
        let chave = format!("sk-{}", "a1B2c3D4".repeat(5));
        assert!(!preparar(&format!("erro 401 com a chave {chave} em api.ts")).unwrap().contains(&chave));
        let grande = format!("COMECO {} FIM", "linha do erro ".repeat(1000));
        let cortado = preparar(&grande).unwrap();
        assert!(cortado.starts_with("COMECO") && cortado.ends_with("FIM") && cortado.chars().count() < 3100);
    }
}
