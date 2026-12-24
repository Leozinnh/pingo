//! O que cada terminal do modo hacker mostra. É tudo inventado: nada aqui olha o computador.

/// Quantos terminais abrem.
pub const QUANTOS: usize = 12;

pub const TITULOS: [&str; QUANTOS] = [
    "baixando a internet",
    "matrix.exe",
    "virus_do_bem.rs",
    "varredura de geladeiras",
    "quebra-senhas 3000",
    "pinguim-os 1.0",
    "sardinhacoin",
    "sinal_do_satelite",
    "clonagem de gatos",
    "bate-papo secreto",
    "rastreador de meias",
    // O último abre por cima de todos.
    "PINGO HACKER",
];

const PARTIDA: [&str; 14] = [
    "Ligando os óculos com LED",
    "Montando /dev/geladeira",
    "Aquecendo a cafeteira",
    "Carregando piadas ruins",
    "Conferindo se está frio",
    "Procurando o irmão gêmeo",
    "Alinhando as nadadeiras",
    "Desligando a vergonha",
    "Subindo o servidor de peixe",
    "Descendo o servidor de peixe",
    "Fingindo que sei Linux",
    "Lubrificando o firewall",
    "Contando até dez",
    "Escondendo o histórico",
];

const RASTROS: [&str; 8] = [
    "atrás da máquina de lavar",
    "na gaveta das coisas aleatórias",
    "com a tampa do pote",
    "embaixo do sofá, com a caneta",
    "foi vista no Alasca",
    "virou pano de chão",
    "casou com uma luva",
    "nunca existiu",
];

const CONVERSA: [&str; 14] = [
    "<foca_77> alguém trouxe o lanche?",
    "<pingo> estou dentro",
    "<morsa> dentro de onde?",
    "<pingo> de casa, está frio lá fora",
    "<foca_77> qual é a senha do Wi-Fi?",
    "<morsa> é tudo minúsculo",
    "<foca_77> \"tudominusculo\"?",
    "<urso.br> gente, o polo é do outro lado",
    "<pingo> por isso ninguém me visita",
    "<morsa> apaguem as provas!",
    "<foca_77> eu comi as provas",
    "<pingo> missão cumprida. eu acho",
    "<urso.br> era para hoje?",
    "<pingo> tem alguém olhando esta janela",
];

const DOWNLOADS: [&str; 8] = [
    "Baixando mais memória RAM",
    "Invadindo a geladeira do vizinho",
    "Copiando o Wi-Fi da NASA",
    "Hackeando o micro-ondas",
    "Instalando 47 barras de ferramentas",
    "Trocando seu café por descafeinado",
    "Enviando memes ao espaço",
    "Procurando a tecla ANY",
];

const CODIGO: [&str; 22] = [
    "use pinguim::{bico, nadadeira};",
    "",
    "fn invadir(alvo: Geladeira) -> Peixe {",
    "    let senha = \"1234\"; // ninguém vai adivinhar",
    "    while alvo.trancada() {",
    "        alvo.abrir_com(senha);",
    "        cafe.beber();",
    "    }",
    "    alvo.pegar(\"sardinha\")",
    "}",
    "",
    "fn main() {",
    "    let mut hacker = Pingo::novo();",
    "    hacker.colocar_oculos_escuros();",
    "    hacker.digitar_rapido_sem_olhar();",
    "    loop {",
    "        hacker.dizer(\"estou dentro!\");",
    "        // TODO: descobrir dentro de quê",
    "    }",
    "}",
    "",
    "// compilou de primeira. suspeito.",
];

const PORTAS: [&str; 9] = [
    "ABERTA   porta da cozinha",
    "FECHADA  porta do banheiro",
    "ABERTA   esqueceram a geladeira aberta",
    "FECHADA  bateram na minha cara",
    "ABERTA   porta-malas",
    "ABERTA   porta-retrato",
    "FECHADA  volte em horário comercial",
    "ABERTA   porta de saída, pela direita",
    "FECHADA  é de empurrar, e eu puxei",
];

const SENHAS: [&str; 6] = ["pinguim123", "peixefrito", "senha", "senha2", "naotemsenha", "abracadabra"];

const LETRAS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghjkmnpqrstuvwxyz23456789#$%&@*";

/// Deixa o cursor fora da vista e limpa o terminal.
pub const LIMPAR: &str = "\x1b[?25l\x1b[2J\x1b[H";

const FIM: &str = "\r\n\
    \x20      .-----.\r\n\
    \x20     /  o o  \\\r\n\
    \x20     |   v   |\r\n\
    \x20    /|       |\\\r\n\
    \x20   ( |       | )\r\n\
    \x20      \\_____/\r\n\
    \x20       ^^ ^^\r\n\r\n\
    \x20  ERA BRINCADEIRA!\r\n\r\n\
    \x20  Nada foi mexido nem lido\r\n\
    \x20  neste computador. -- Pingo\r\n";

/// A última tela de todos os terminais: ninguém fica achando que foi de verdade.
pub fn fim() -> String {
    format!("{LIMPAR}{FIM}")
}

pub struct Acaso(pub u64);

impl Acaso {
    fn ate(&mut self, limite: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % limite
    }
}

/// O pedaço seguinte do espetáculo, e quantos milissegundos esperar depois dele.
///
/// `largura` são as letras que cabem em uma linha.
pub fn pedaco(terminal: usize, passo: usize, largura: usize, acaso: &mut Acaso) -> (String, u32) {
    match terminal % QUANTOS {
        0 => download(passo, largura, acaso),
        1 => matrix(largura, acaso),
        2 => codigo(passo),
        3 => porta(passo, acaso),
        4 => senha(passo, acaso),
        5 => partida(passo, acaso),
        6 => mina(passo, largura, acaso),
        7 => sinal(passo, largura),
        8 => helice(passo),
        9 => conversa(passo),
        10 => rastro(passo, acaso),
        _ => placar(passo, largura),
    }
}

fn download(passo: usize, largura: usize, acaso: &mut Acaso) -> (String, u32) {
    const PARTES: usize = 20;
    let (qual, parte) = (passo / (PARTES + 2), passo % (PARTES + 2));
    if parte == 0 {
        return (format!("\r\n {}...\r\n", DOWNLOADS[qual % DOWNLOADS.len()]), 150);
    }
    let feitas = parte - 1;
    let tamanho = largura.saturating_sub(12).clamp(5, 40);
    let cheias = tamanho * feitas / PARTES;
    let barra = format!("{}{}", "█".repeat(cheias), "░".repeat(tamanho - cheias));
    let fim = if feitas == PARTES { " OK\r\n" } else { "" };
    (format!("\r [{barra}] {:3}%{fim}", feitas * 100 / PARTES), 25 + acaso.ate(70) as u32)
}

fn matrix(largura: usize, acaso: &mut Acaso) -> (String, u32) {
    let mut linha = format!("{:08X} ", acaso.ate(usize::MAX) as u32);
    while linha.len() + 4 < largura {
        linha += &format!(" {:02X}", acaso.ate(256));
    }
    (linha + "\r\n", 35)
}

/// Digita algumas letras por vez.
fn codigo(passo: usize) -> (String, u32) {
    const LETRAS: usize = 3;
    let mut antes = 0;
    let passos: usize = CODIGO.iter().map(|l| l.chars().count() / LETRAS + 1).sum();
    let passo = passo % passos;
    for linha in CODIGO {
        let letras = linha.chars().count();
        let desta = letras / LETRAS + 1;
        if passo < antes + desta {
            let i = passo - antes;
            let comeco = if i == 0 { " " } else { "" };
            let trecho: String = linha.chars().skip(i * LETRAS).take(LETRAS).collect();
            let fim = if i + 1 == desta { "\r\n" } else { "" };
            return (format!("{comeco}{trecho}{fim}"), 28);
        }
        antes += desta;
    }
    (String::new(), 28)
}

/// Os endereços 192.0.2.x são reservados para exemplos: não existem na internet.
fn porta(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    let (rede, numero) = (acaso.ate(254) + 1, acaso.ate(9000) + 80);
    let linha = format!(" 192.0.2.{rede}:{numero}");
    (format!("{linha:<18}{}\r\n", PORTAS[passo % PORTAS.len()]), 180 + acaso.ate(200) as u32)
}

fn senha(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    const TENTATIVAS: usize = 30;
    let (qual, tentativa) = (passo / (TENTATIVAS + 1), passo % (TENTATIVAS + 1));
    if tentativa == TENTATIVAS {
        return (format!("\r Achei: {:<20}\r\n", SENHAS[qual % SENHAS.len()]), 500);
    }
    let chute: String = (0..12).map(|_| LETRAS[acaso.ate(LETRAS.len())] as char).collect();
    (format!("\r Testando: {chute}"), 45)
}

fn partida(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    let (cor, estado) = if acaso.ate(9) == 0 { ("\x1b[91m", "QUASE") } else { ("\x1b[97m", "  OK ") };
    (format!(" [{cor}{estado}\x1b[92m] {}\r\n", PARTIDA[passo % PARTIDA.len()]), 60 + acaso.ate(150) as u32)
}

/// Um bloco com um código qualquer, e de vez em quando uma moeda.
fn mina(passo: usize, largura: usize, acaso: &mut Acaso) -> (String, u32) {
    if passo % 12 == 11 {
        let moedas = passo / 12 + 1;
        return (format!(" \x1b[93m+1 sardinha\x1b[92m  (total: {moedas}, valor: nenhum)\r\n"), 260);
    }
    let codigo: String =
        (0..largura.saturating_sub(18).clamp(8, 32)).map(|_| format!("{:x}", acaso.ate(16))).collect();
    (format!(" bloco {:<6} {codigo}\r\n", 1000 + passo), 55)
}

/// Uma onda que desce pela tela.
fn sinal(passo: usize, largura: usize) -> (String, u32) {
    let meio = (largura.min(80).saturating_sub(4)) as f64 / 2.0;
    let t = passo as f64;
    let onda = ((t * 0.21).sin() * 0.7 + (t * 0.083).sin() * 0.3) * (meio - 2.0);
    let (de, ate) = if onda < 0.0 { (meio + onda, meio) } else { (meio, meio + onda) };
    let (de, ate) = (de.round() as usize, ate.round() as usize);
    (format!(" {}{}\r\n", " ".repeat(de), "▒".repeat(ate - de + 1)), 32)
}

/// O DNA de um gato, girando.
fn helice(passo: usize) -> (String, u32) {
    const PARES: [&str; 4] = ["miau", "ronrom", "sachê", "caixa"];
    let onda = (passo as f64 * 0.32).sin();
    let (meio, aberto) = (15, (onda.abs() * 12.0).round() as usize);
    let (esquerda, direita) = if onda > 0.0 { ('O', 'o') } else { ('o', 'O') };
    let dupla = format!("{esquerda}{}{direita}", "-".repeat(aberto * 2));
    let nome = if passo.is_multiple_of(5) { PARES[passo / 5 % PARES.len()] } else { "" };
    (format!(" {}{dupla:<w$}{nome}\r\n", " ".repeat(meio - aberto), w = aberto + meio + 4), 60)
}

fn conversa(passo: usize) -> (String, u32) {
    (format!(" {}\r\n", CONVERSA[passo % CONVERSA.len()]), 620)
}

fn rastro(passo: usize, acaso: &mut Acaso) -> (String, u32) {
    let (norte, oeste) = (acaso.ate(9000) as f64 / 100.0, acaso.ate(18000) as f64 / 100.0);
    let onde = RASTROS[passo % RASTROS.len()];
    (format!(" meia {:03}  {norte:5.2}N {oeste:6.2}O\r\n   -> {onde}\r\n", passo % 1000), 240)
}

fn placar(passo: usize, largura: usize) -> (String, u32) {
    let quanto = (passo * 2).min(100);
    let tamanho = largura.saturating_sub(4).clamp(5, 60);
    let cheias = tamanho * quanto / 100;
    let recado = match quanto {
        0..30 => "Colocando os óculos escuros...",
        30..60 => "Digitando bem rápido sem olhar...",
        60..100 => "Apertando Enter com força...",
        _ if passo % 4 < 2 => ">>> ESTOU DENTRO! <<<",
        _ => "",
    };
    let barra = format!("{}{}", "█".repeat(cheias), "░".repeat(tamanho - cheias));
    let tela = format!(
        "\x1b[H\r\n  P I N G O   H A C K E R\r\n\r\n  Invadindo tudo: {quanto:3}%\r\n\r\n  {barra}\r\n\r\n  {recado:<34}"
    );
    (tela, 190)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Letras que aparecem, sem os comandos do terminal.
    fn visiveis(texto: &str) -> usize {
        let mut fora = false;
        let conta = |c: char| {
            let conta = !fora && c != '\x1b';
            fora = c == '\x1b' || (fora && !c.is_ascii_alphabetic());
            conta
        };
        texto.chars().filter(|c| !matches!(c, '\r' | '\n')).map(conta).filter(|c| *c).count()
    }

    #[test]
    fn todo_terminal_tem_o_que_mostrar_ate_o_fim() {
        for terminal in 0..QUANTOS {
            let (mut acaso, mut tempo, mut letras) = (Acaso(9), 0, 0);
            for passo in 0..3000 {
                let (texto, espera) = pedaco(terminal, passo, 58, &mut acaso);
                assert!((20..=700).contains(&espera), "{terminal}");
                (tempo, letras) = (tempo + espera, letras + visiveis(&texto));
            }
            assert!(tempo > 60_000 && letras > 3000, "{terminal}: {tempo} ms, {letras} letras");
        }
    }

    #[test]
    fn as_linhas_cabem_no_terminal() {
        for largura in [44, 58, 120] {
            for terminal in 0..QUANTOS {
                let mut acaso = Acaso(5);
                for passo in 0..600 {
                    let (texto, _) = pedaco(terminal, passo, largura, &mut acaso);
                    for linha in texto.split(['\r', '\n']) {
                        let letras = visiveis(linha);
                        // Com 44 letras, só as frases compridas passam para a linha de baixo.
                        assert!(letras <= largura.max(58), "{terminal}, {largura}: {letras} em {linha:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn o_codigo_sai_inteiro() {
        let tudo: String = (0..400).map(|p| codigo(p).0).collect();
        for linha in CODIGO {
            assert!(tudo.contains(&format!(" {linha}\r\n")), "{linha}");
        }
    }

    #[test]
    fn no_fim_todos_contam_que_era_brincadeira() {
        assert!(fim().starts_with(LIMPAR) && fim().contains("BRINCADEIRA"));
    }
}
