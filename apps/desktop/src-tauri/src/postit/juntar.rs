//! Junta o que o post-it e o painel escreveram na mesma nota, sem um apagar o que o outro fez.

use std::ops::Range;

/// O trecho de `base` que mudou, e o que ficou no lugar dele.
fn mudanca<'a>(base: &str, novo: &'a str) -> (Range<usize>, &'a str) {
    let letras = base.chars().zip(novo.chars());
    let comeco: usize = letras.take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    let letras = base[comeco..].chars().rev().zip(novo[comeco..].chars().rev());
    let fim: usize = letras.take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    (comeco..base.len() - fim, &novo[comeco..novo.len() - fim])
}

/// Aplica em `base` as mudanças dos dois lados. Se os dois mexeram no mesmo trecho, ficam os dois,
/// um embaixo do outro: é melhor sobrar texto do que sumir.
pub fn juntar(base: &str, meu: &str, outro: &str) -> String {
    if meu == outro || outro == base {
        return meu.into();
    }
    if meu == base {
        return outro.into();
    }
    let ((aqui, minha), (la, dele)) = (mudanca(base, meu), mudanca(base, outro));
    // No mesmo lugar, quem continua a linha vem antes de quem começa outra.
    let continuo = aqui == la && aqui.is_empty() && !minha.starts_with('\n') && dele.starts_with('\n');
    if la.end <= aqui.start && !continuo {
        return [&base[..la.start], dele, &base[la.end..aqui.start], minha, &base[aqui.end..]].concat();
    }
    if aqui.end <= la.start {
        return [&base[..aqui.start], minha, &base[aqui.end..la.start], dele, &base[la.end..]].concat();
    }
    // A linha inteira, para não cortar uma palavra no meio.
    let (inicio, fim) = (aqui.start.min(la.start), aqui.end.max(la.end));
    let inicio = base[..inicio].rfind('\n').map_or(0, |i| i + 1);
    let fim = base[fim..].find('\n').map_or(base.len(), |i| fim + i);
    let minha = [&base[inicio..aqui.start], minha, &base[aqui.end..fim]].concat();
    let dele = [&base[inicio..la.start], dele, &base[la.end..fim]].concat();
    let trecho = if dele.contains(&minha) {
        dele
    } else if minha.contains(&dele) {
        minha
    } else {
        format!("{dele}\n{minha}")
    };
    [&base[..inicio], &trecho, &base[fim..]].concat()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn com_um_lado_so_vale_o_que_mudou() {
        assert_eq!(juntar("a", "a b", "a"), "a b");
        assert_eq!(juntar("a", "a", "a c"), "a c");
        assert_eq!(juntar("a", "", "a"), "");
        assert_eq!(juntar("a", "igual", "igual"), "igual");
    }

    #[test]
    fn mudancas_em_lugares_diferentes_ficam_as_duas() {
        let base = "leite\npão\ncafé";
        assert_eq!(juntar(base, "leite\npão\ncafé\nsal", "2 leites\npão\ncafé"), "2 leites\npão\ncafé\nsal");
        assert_eq!(juntar(base, "2 leites\npão\ncafé", "leite\npão\ncafé\nsal"), "2 leites\npão\ncafé\nsal");
        // Uma linha tirada de um lado e outra escrita do outro.
        assert_eq!(juntar(base, "leite\ncafé", "leite\npão\ncafé preto"), "leite\ncafé preto");
        // As duas no fim: nenhuma se perde.
        assert_eq!(juntar("ovo", "ovo\nsal", "ovo\nmel"), "ovo\nmel\nsal");
        assert_eq!(juntar("ovo", "ovo e sal", "ovo\nmel"), "ovo e sal\nmel");
    }

    #[test]
    fn no_mesmo_trecho_ficam_as_duas_versoes() {
        assert_eq!(juntar("ligar às 9h", "ligar às 10h", "ligar às 15h"), "ligar às 15h\nligar às 10h");
        assert_eq!(juntar("oi", "oi, tudo bem", "olá"), "olá, tudo bem");
        assert_eq!(juntar("ação", "", "acção"), "acção");
    }
}
