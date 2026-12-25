//! O que o usuário escolheu nos menus, guardado em um arquivo entre uma abertura e outra.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::estado::Modo;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tamanho {
    Mini,
    Pequeno,
    #[default]
    Medio,
    Grande,
    MuitoGrande,
}

impl Tamanho {
    pub fn fator(self) -> f64 {
        match self {
            Tamanho::Mini => 0.5,
            Tamanho::Pequeno => 0.75,
            Tamanho::Medio => 1.0,
            Tamanho::Grande => 1.3,
            Tamanho::MuitoGrande => 1.6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub modo: Modo,
    pub tamanho: Tamanho,
    /// Contar piadas e mexer no mouse e nas janelas de vez em quando.
    pub brincar: bool,
    /// Dizer em voz alta o que fez e o que lembrou.
    pub falar: bool,
    /// Avisar quando a memória, o disco ou o processador passarem do limite.
    pub vigiar: bool,
    /// Aceitar os comandos úteis, como limpar o cache.
    pub comandos: bool,
    /// Programar junto quando há um editor de código aberto.
    pub programador: bool,
    /// Fazer bagunça na tela quando a pessoa sai.
    pub ausencia: bool,
    /// Contar como está o dia na primeira vez que a pessoa usa o computador.
    pub bom_dia: bool,
}

impl Default for Ajustes {
    fn default() -> Ajustes {
        Ajustes {
            modo: Modo::default(),
            tamanho: Tamanho::default(),
            brincar: false,
            falar: true,
            vigiar: true,
            comandos: false,
            programador: true,
            ausencia: true,
            bom_dia: true,
        }
    }
}

impl Ajustes {
    /// Sem arquivo, ou com um arquivo estragado, vale o padrão.
    pub fn ler(arquivo: &Path) -> Ajustes {
        std::fs::read_to_string(arquivo)
            .ok()
            .and_then(|texto| serde_json::from_str(&texto).ok())
            .unwrap_or_default()
    }

    pub fn salvar(&self, arquivo: &Path) -> std::io::Result<()> {
        if let Some(pasta) = arquivo.parent() {
            std::fs::create_dir_all(pasta)?;
        }
        std::fs::write(arquivo, serde_json::to_string_pretty(self)?)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn salva_le_e_ignora_arquivo_estragado() {
        let pasta = std::env::temp_dir().join(format!("pingo-teste-{}", std::process::id()));
        let arquivo = pasta.join("ajustes.json");
        assert_eq!(Ajustes::ler(&arquivo), Ajustes::default());
        let ajustes = Ajustes {
            modo: Modo::Cantinho,
            brincar: true,
            falar: false,
            comandos: true,
            ..Default::default()
        };
        ajustes.salvar(&arquivo).unwrap();
        assert_eq!(Ajustes::ler(&arquivo), ajustes);
        std::fs::write(&arquivo, "{ quebrado").unwrap();
        assert_eq!(Ajustes::ler(&arquivo), Ajustes::default());
        // Ajustes que ainda não existiam quando o arquivo foi salvo ficam no padrão.
        std::fs::write(&arquivo, r#"{ "modo": "parado" }"#).unwrap();
        assert_eq!(Ajustes::ler(&arquivo), Ajustes { modo: Modo::Parado, ..Default::default() });
        // Um arquivo de antes das brincadeiras e da voz abre sem elas e com ela.
        std::fs::write(&arquivo, r#"{ "modo": "cantinho", "tamanho": "grande" }"#).unwrap();
        let antigo = Ajustes::ler(&arquivo);
        assert!(!antigo.brincar && antigo.falar && antigo.vigiar && antigo.bom_dia && !antigo.comandos);
        std::fs::remove_dir_all(pasta).unwrap();
    }
}
