//! Ficha técnica de cada animação, lida do `sprites.json` gerado pelo estúdio.

use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lado {
    Esq,
    Dir,
}

impl Lado {
    /// Para onde o `x` da tela vai andando para este lado.
    pub fn sinal(self) -> f64 {
        if self == Lado::Dir { 1.0 } else { -1.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Anim {
    Andar(Lado),
    Parado(Lado),
    Sentar(Lado),
    Sentado(Lado),
    /// Virando o corpo; o quadro depende do ângulo.
    Girar,
    Susto,
    Festa,
    Arrastado,
    Cair,
    /// A batida no chão.
    Tombo,
    /// Sentado, com passarinhos em volta da cabeça.
    Tonto,
    Recuperar,
    /// Como `Parado` e `Sentado`, mexendo o bico.
    Falar(Lado),
    FalarSentado(Lado),
    SocoTopo,
    /// O lado da tela em que ele levou o soco.
    SocoRosto(Lado),
    SocoBarriga,
    SocoPe,
    /// Some em uma nuvem de fumaça: o último quadro é vazio. De trás para a frente, aparece.
    Puf,
    /// Tira algo da cartola.
    Magica,
    Varrer(Lado),
    /// Sentado, com o computador no colo.
    Digitar(Lado),
    /// O mesmo, com a roupa de hacker.
    Hacker(Lado),
    HackerOlha,
    /// Descobre um erro no programa e fica uma fera.
    Bug,
    CafeMaquina,
    CafeBeber,
    Ideia,
    Compilou,
    /// Dorme em cima do computador.
    Cochilo,
    /// Explica o problema para um pato de borracha.
    Pato,
    /// Dá tchauzinho com a asa.
    Acenar,
    /// Estica o corpo todo e boceja.
    Espreguicar,
    Dancar,
    /// Joga três bolinhas para o alto.
    Malabarismo,
    /// Tira uma foto dele mesmo, com flash.
    Selfie,
    Guitarra,
    /// Segura, segura… e espirra.
    Espirro,
    /// A bola cresce até estourar no bico.
    Chiclete,
    /// Molha a argola no potinho e sopra bolhas de sabão.
    Bolhas(Lado),
    /// Joga a bola de praia para o alto com as duas asas.
    Bola,
    /// Lança um aviãozinho de papel.
    Aviaozinho,
    Pizza,
    /// Procura o erro com uma lupa.
    Lupa,
    /// Lança um foguetinho.
    Deploy,
    /// O notebook pega fogo, e ele apaga com o extintor.
    Incendio,
    /// Pega a vara, arremessa a linha e recolhe aos trancos.
    Pesca(Lado),
    /// Chuta para a direita o que está na frente do pé.
    Chute,
    /// Equilibra-se na prancha, inclinando de um lado para o outro.
    Surfe,
}

#[derive(Deserialize, Debug)]
pub struct Ponto {
    pub x: f64,
    pub y: f64,
}

/// O último quadro em que o que ele solta ainda está no sprite, e onde, a partir dos pés.
/// Em `Pesca`, onde fica a ponta da vara em cada quadro; em `Chute`, onde o pé acerta.
#[derive(Deserialize, Debug)]
pub struct Solta {
    pub quadro: usize,
    pub x: f64,
    pub y: f64,
    pub raio: f64,
}

/// Medidas em pixels a 100% de escala.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Ficha {
    pub largura: f64,
    pub altura: f64,
    pub colunas: usize,
    pub quadros: usize,
    pub fps: f64,
    /// Ponto do quadro que fica no chão, entre os pés.
    pub ancora: Ponto,
    /// Para onde o corpo aponta, em radianos: positivo é a direita da tela.
    /// Em `Girar`, é o maior ângulo; a animação vai dele negativo ao positivo.
    pub giro: f64,
    /// Quanto o Pingo anda por ciclo de passos.
    #[serde(default)]
    pub avanco_por_ciclo: f64,
    /// O que sai da asa dele para a tela: bolhas, a bola, o aviãozinho.
    #[serde(default)]
    pub solta: Vec<Solta>,
}

impl Anim {
    /// As do passeio, na ordem em que são abertas: primeiro o que aparece ao iniciar.
    pub const COMUNS: [Anim; 16] = [
        Anim::Cair,
        Anim::Tombo,
        Anim::Tonto,
        Anim::Recuperar,
        Anim::Parado(Lado::Dir),
        Anim::Girar,
        Anim::Andar(Lado::Dir),
        Anim::Andar(Lado::Esq),
        Anim::Arrastado,
        Anim::Susto,
        Anim::Festa,
        Anim::Parado(Lado::Esq),
        Anim::Sentar(Lado::Dir),
        Anim::Sentado(Lado::Dir),
        Anim::Sentar(Lado::Esq),
        Anim::Sentado(Lado::Esq),
    ];

    /// Só são abertas quando aparecem, e não ficam na memória depois.
    pub const RARAS: [Anim; 45] = [
        Anim::Falar(Lado::Esq),
        Anim::Falar(Lado::Dir),
        Anim::FalarSentado(Lado::Esq),
        Anim::FalarSentado(Lado::Dir),
        Anim::SocoTopo,
        Anim::SocoRosto(Lado::Esq),
        Anim::SocoRosto(Lado::Dir),
        Anim::SocoBarriga,
        Anim::SocoPe,
        Anim::Puf,
        Anim::Magica,
        Anim::Varrer(Lado::Esq),
        Anim::Varrer(Lado::Dir),
        Anim::Digitar(Lado::Esq),
        Anim::Digitar(Lado::Dir),
        Anim::Hacker(Lado::Esq),
        Anim::Hacker(Lado::Dir),
        Anim::HackerOlha,
        Anim::Bug,
        Anim::CafeMaquina,
        Anim::CafeBeber,
        Anim::Ideia,
        Anim::Compilou,
        Anim::Cochilo,
        Anim::Pato,
        Anim::Acenar,
        Anim::Espreguicar,
        Anim::Dancar,
        Anim::Malabarismo,
        Anim::Selfie,
        Anim::Guitarra,
        Anim::Espirro,
        Anim::Chiclete,
        Anim::Bolhas(Lado::Esq),
        Anim::Bolhas(Lado::Dir),
        Anim::Bola,
        Anim::Aviaozinho,
        Anim::Pizza,
        Anim::Lupa,
        Anim::Deploy,
        Anim::Incendio,
        Anim::Pesca(Lado::Esq),
        Anim::Pesca(Lado::Dir),
        Anim::Chute,
        Anim::Surfe,
    ];

    /// Os que respondem a um clique, e por isso não podem demorar.
    pub const SOCOS: [Anim; 5] = [
        Anim::SocoTopo,
        Anim::SocoRosto(Lado::Esq),
        Anim::SocoRosto(Lado::Dir),
        Anim::SocoBarriga,
        Anim::SocoPe,
    ];

    pub fn todas() -> impl Iterator<Item = Anim> {
        Anim::COMUNS.into_iter().chain(Anim::RARAS)
    }

    pub fn nome(self) -> &'static str {
        match self {
            Anim::Andar(Lado::Esq) => "andar-esq",
            Anim::Andar(Lado::Dir) => "andar-dir",
            Anim::Parado(Lado::Esq) => "parado-esq",
            Anim::Parado(Lado::Dir) => "parado-dir",
            Anim::Sentar(Lado::Esq) => "sentar-esq",
            Anim::Sentar(Lado::Dir) => "sentar-dir",
            Anim::Sentado(Lado::Esq) => "sentado-esq",
            Anim::Sentado(Lado::Dir) => "sentado-dir",
            Anim::Girar => "girar",
            Anim::Susto => "susto",
            Anim::Festa => "festa",
            Anim::Arrastado => "arrastado",
            Anim::Cair => "cair",
            Anim::Tombo => "tombo",
            Anim::Tonto => "tonto",
            Anim::Recuperar => "recuperar",
            Anim::Falar(Lado::Esq) => "falar-esq",
            Anim::Falar(Lado::Dir) => "falar-dir",
            Anim::FalarSentado(Lado::Esq) => "falar-sentado-esq",
            Anim::FalarSentado(Lado::Dir) => "falar-sentado-dir",
            Anim::SocoTopo => "soco-topo",
            Anim::SocoRosto(Lado::Esq) => "soco-rosto-esq",
            Anim::SocoRosto(Lado::Dir) => "soco-rosto-dir",
            Anim::SocoBarriga => "soco-barriga",
            Anim::SocoPe => "soco-pe",
            Anim::Puf => "puf",
            Anim::Magica => "magica",
            Anim::Varrer(Lado::Esq) => "varrer-esq",
            Anim::Varrer(Lado::Dir) => "varrer-dir",
            Anim::Digitar(Lado::Esq) => "digitar-esq",
            Anim::Digitar(Lado::Dir) => "digitar-dir",
            Anim::Hacker(Lado::Esq) => "hacker-esq",
            Anim::Hacker(Lado::Dir) => "hacker-dir",
            Anim::HackerOlha => "hacker-olha",
            Anim::Bug => "bug",
            Anim::CafeMaquina => "cafe-maquina",
            Anim::CafeBeber => "cafe-beber",
            Anim::Ideia => "ideia",
            Anim::Compilou => "compilou",
            Anim::Cochilo => "cochilo",
            Anim::Pato => "pato",
            Anim::Acenar => "acenar",
            Anim::Espreguicar => "espreguicar",
            Anim::Dancar => "dancar",
            Anim::Malabarismo => "malabarismo",
            Anim::Selfie => "selfie",
            Anim::Guitarra => "guitarra",
            Anim::Espirro => "espirro",
            Anim::Chiclete => "chiclete",
            Anim::Bolhas(Lado::Esq) => "bolhas-esq",
            Anim::Bolhas(Lado::Dir) => "bolhas-dir",
            Anim::Bola => "bola",
            Anim::Aviaozinho => "aviaozinho",
            Anim::Pizza => "pizza",
            Anim::Lupa => "lupa",
            Anim::Deploy => "deploy",
            Anim::Incendio => "incendio",
            Anim::Pesca(Lado::Esq) => "pesca-esq",
            Anim::Pesca(Lado::Dir) => "pesca-dir",
            Anim::Chute => "chute",
            Anim::Surfe => "surfe",
        }
    }

    pub fn ficha(self) -> &'static Ficha {
        static FICHAS: OnceLock<Vec<Ficha>> = OnceLock::new();
        let fichas = FICHAS.get_or_init(|| {
            let mut todas: std::collections::HashMap<String, Ficha> =
                serde_json::from_str(include_str!("../../../../../assets/sprites/sprites.json"))
                    .expect("sprites.json inválido");
            Anim::todas().map(|a| todas.remove(a.nome()).expect("animação ausente no sprites.json")).collect()
        });
        let i = Anim::todas().position(|a| a == self).unwrap();
        &fichas[i]
    }
}
