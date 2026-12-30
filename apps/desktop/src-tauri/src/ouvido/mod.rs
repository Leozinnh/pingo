//! O ouvido: a pessoa diz "ei Pingo, adicione na lista de tarefas…" e ele anota.
//!
//! Tudo acontece neste computador. `microfone` recebe o som, `chamado` espera o nome dele com o
//! reconhecedor do Windows, `fala` percebe quando a pessoa terminou e `transcricao` transforma
//! aquele trecho em texto. Quem entende o texto é `painel/src/listas/comando.ts`, em uma janela
//! escondida que só vive por um instante. Nenhum som é gravado em arquivo nem sai daqui. O texto também
//! não, a não ser que a pessoa ligue a conversa: aí, o que ele não souber fazer vai para `ia`.
//!
//! Começa desligado: até a pessoa ligar no menu, o microfone nunca é aberto.

mod chamado;
mod fala;
mod microfone;
mod transcricao;

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects};

use crate::banco::Tipo;
use crate::bomdia::{self, Resumo};
use crate::comandos::{self, Comando};
use crate::ia::{self, Falha};
use crate::listas::Listas;
use crate::mascote::{self, Pedido};
use crate::painel::{self, Aba};
use crate::pomodoro::balao::{Aviso, Toque};
use crate::rede::{self, Arquivo};
use crate::voz::{self, Fala};
use chamado::{Chamado, Trecho};
use microfone::{Falta, Microfone};
use transcricao::Transcricao;

/// O modelo que transforma som em texto. Pesa demais para vir no instalador.
const MODELO: &str = "ggml-small-q5_1.bin";
const TAMANHO_DO_MODELO: u64 = 190_085_487;
/// A edição do modelo no Hugging Face, para o arquivo não mudar com o tempo.
const EDICAO: &str = "5359861c739e955e79d9a303bcbc70fb988958b1";
/// Sem som por este tempo, o microfone foi desligado ou trocado.
const MUDO: Duration = Duration::from_secs(3);
/// Entre uma tentativa e outra de abrir o microfone.
const TENTAR: Duration = Duration::from_secs(5);
/// De quanto em quanto tempo ver se a pessoa voltou ao computador.
const VOLTOU: Duration = Duration::from_secs(2);
/// Quanto esperar a janela escondida anotar.
const ANOTAR: Duration = Duration::from_secs(20);
/// O maior pedido, mais o tempo de virar texto.
const FALANDO: Duration = Duration::from_secs(70);

fn modelo() -> Arquivo {
    Arquivo {
        endereco: format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/{EDICAO}/{MODELO}"),
        tamanho: TAMANHO_DO_MODELO,
        sha256: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb".into(),
    }
}

/// O que a janela escondida fez, como em `painel/src/ouvido.ts`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "fim", rename_all = "snake_case")]
pub enum Feito {
    Anotado {
        tipo: Tipo,
        ids: Vec<String>,
        linhas: [String; 2],
    },
    /// A pessoa contou que já fez, já comprou ou já realizou.
    Concluido {
        tipo: Tipo,
        ids: Vec<String>,
        linhas: [String; 2],
    },
    /// Não é para anotar: é um dos comandos úteis.
    Comando {
        comando: Comando,
    },
    /// Ele mesmo sabe: a hora, o dia e o que está nas listas.
    Resposta {
        texto: String,
    },
    /// Falaram com ele, mas não é nada que ele saiba fazer.
    Conversa {
        texto: String,
    },
    SemDia,
    NaoEntendi,
    Erro {
        motivo: String,
    },
}

/// O que fica em `ouvido.json`.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Ajustes {
    ligado: bool,
}

#[derive(Default)]
struct Estado {
    ligado: bool,
    /// Acabou de ser ligado: falta dizer oi.
    oi: bool,
    /// Quanto por cento do modelo já veio.
    baixando: Option<u64>,
    /// Muda a cada download começado ou cancelado, para o anterior perceber que não vale mais.
    vez: u32,
    baixador: Option<JoinHandle<()>>,
    /// O que a pessoa disse, à espera da janela escondida.
    frase: Option<String>,
    /// Muda a cada janela escondida aberta ou fechada, para a anterior não levar a frase da nova.
    janela: u32,
    feito: Option<Feito>,
    /// O último pedido anotado, para desfazer.
    ultimo: Option<Ultimo>,
    /// Falta preparar este resumo do dia.
    resumo: Option<Resumo>,
}

struct Ultimo {
    tipo: Tipo,
    ids: Vec<String>,
    /// Foi dado como feito, e não anotado.
    concluiu: bool,
}

struct Dentro {
    arquivo: PathBuf,
    modelo: PathBuf,
    estado: Mutex<Estado>,
    anotou: Condvar,
    mudou: Evento,
}

/// Um sinal do Windows que acorda a linha de execução do ouvido.
struct Evento(HANDLE);

// Sinais podem ser usados de qualquer linha de execução.
unsafe impl Send for Evento {}
unsafe impl Sync for Evento {}

/// Por que ele parou de escutar.
enum Fim {
    /// A pessoa chamou e já fez o pedido.
    Ouviu(Pedindo),
    /// Foi desligado ou a pessoa saiu do computador.
    Pausa,
    /// Outro programa está com o microfone só para ele.
    Emprestado,
    SemMicrofone,
}

/// O que se adianta enquanto a pessoa ainda fala, para a resposta não demorar.
struct Pedindo {
    trecho: Trecho,
    janela: Escondida,
    /// O texto do que ela disse até aqui, e o bloco em que se calou.
    texto: Option<(usize, Transcricao)>,
}

/// A janela que entende a frase. Abrir leva mais de um segundo, por isso ela abre junto com o chamado.
struct Escondida {
    controle: Controle,
    abrindo: Option<JoinHandle<tauri::Result<WebviewWindow>>>,
}

impl Escondida {
    fn abrir(controle: &Controle, programa: &AppHandle) -> Escondida {
        let mut estado = controle.estado();
        estado.janela += 1;
        estado.frase = None;
        estado.feito = None;
        drop(estado);
        let programa = programa.clone();
        let abrindo = std::thread::spawn(move || painel::escondida(&programa, "ouvido", "ouvido.html"));
        Escondida { controle: controle.clone(), abrindo: Some(abrindo) }
    }

    /// Espera abrir, se ainda estiver abrindo. Na segunda vez já não há o que esperar.
    fn aberta(&mut self) -> Option<tauri::Result<WebviewWindow>> {
        self.abrindo.take()?.join().ok()
    }
}

impl Drop for Escondida {
    fn drop(&mut self) {
        self.controle.estado().janela += 1;
        self.controle.0.anotou.notify_all();
        if let Some(Ok(janela)) = self.aberta() {
            fechar(&janela);
        }
    }
}

fn fechar(janela: &WebviewWindow) {
    if let Err(motivo) = janela.destroy() {
        eprintln!("não consegui fechar a janela do ouvido: {motivo}");
    }
}

/// Comanda o ouvido a partir do menu e do balão.
#[derive(Clone)]
pub struct Controle(Arc<Dentro>);

impl Controle {
    /// `pasta_do_modelo` é separada porque o modelo é grande e dá para baixar de novo.
    pub fn novo(arquivo: PathBuf, pasta_do_modelo: PathBuf) -> windows::core::Result<Controle> {
        let ajustes: Ajustes = std::fs::read_to_string(&arquivo)
            .ok()
            .and_then(|texto| serde_json::from_str(&texto).ok())
            .unwrap_or_default();
        Ok(Controle(Arc::new(Dentro {
            arquivo,
            modelo: pasta_do_modelo.join(MODELO),
            estado: Mutex::new(Estado { ligado: ajustes.ligado, ..Estado::default() }),
            anotou: Condvar::new(),
            mudou: Evento(unsafe { CreateEventW(None, false, false, None) }?),
        })))
    }

    fn estado(&self) -> MutexGuard<'_, Estado> {
        self.0.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn ligado(&self) -> bool {
        self.estado().ligado
    }

    /// Quanto do download já veio, para o alto do menu.
    pub fn resumo(&self) -> Option<String> {
        self.estado().baixando.map(|quanto| format!("Baixando o ouvido: {quanto}%"))
    }

    /// A pessoa mexeu na chave do menu.
    pub fn escutar(&self, ligar: bool, pingo: mascote::Controle) {
        if self.estado().baixando.is_some() {
            // Durante o download a chave cancela.
            let mut estado = self.estado();
            estado.baixando = None;
            estado.vez += 1;
            drop(estado);
            self.guardar(false);
            return pingo.dizer(Some(entendi(
                "Download cancelado",
                ["Quando quiser, é só ligar", "de novo no menu."],
            )));
        }
        if !ligar {
            return self.guardar(false);
        }
        let aviso = if let Some(motivo) = impedido() {
            motivo
        } else if !self.0.modelo.is_file() {
            Aviso {
                titulo: "Preciso aprender a ouvir",
                linhas: [
                    format!("Baixo {} MB uma vez só. Depois", TAMANHO_DO_MODELO / 1_000_000),
                    "funciona até sem internet.".into(),
                ],
                botoes: vec![("Baixar", Toque::Pedir(Pedido::BaixarOuvido)), ("Agora não", Toque::Fechar)],
                segundos: 60,
            }
        } else {
            self.guardar(true);
            de_ouvido()
        };
        pingo.dizer(Some(aviso));
    }

    /// Liga ou desliga, e lembra para a próxima vez.
    fn guardar(&self, ligado: bool) {
        let mut estado = self.estado();
        (estado.ligado, estado.oi) = (ligado, ligado);
        drop(estado);
        let salvo = self.0.arquivo.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| {
            std::fs::write(&self.0.arquivo, serde_json::to_string_pretty(&Ajustes { ligado })?)
        });
        if let Err(erro) = salvo {
            eprintln!("não consegui salvar os ajustes do ouvido: {erro}");
        }
        self.acordar();
    }

    /// Já veio ligado, mas o modelo não está aqui: quem instalou deixou assim, ou a pasta foi
    /// limpa. A escolha já foi feita, e por isso baixa sem perguntar.
    fn completar(&self, pingo: mascote::Controle) {
        if !self.ligado() || self.0.modelo.is_file() {
            return;
        }
        match impedido() {
            Some(motivo) => pingo.dizer(Some(motivo)),
            None => self.baixar(pingo),
        }
    }

    /// Ligado e com tudo o que precisa.
    fn pronto(&self) -> bool {
        self.ligado() && self.0.modelo.is_file()
    }

    fn acordar(&self) {
        unsafe {
            let _ = SetEvent(self.0.mudou.0);
        }
    }

    /// Baixa o modelo e, no fim, já começa a escutar.
    pub fn baixar(&self, pingo: mascote::Controle) {
        let mut estado = self.estado();
        if estado.baixando.is_some() {
            return;
        }
        estado.baixando = Some(0);
        estado.vez += 1;
        let (vez, anterior, controle) = (estado.vez, estado.baixador.take(), self.clone());
        estado.baixador = Some(std::thread::spawn(move || {
            // O cancelado pode ainda estar com o arquivo aberto.
            if let Some(anterior) = anterior {
                let _ = anterior.join();
            }
            controle.baixar_agora(vez, pingo);
        }));
        drop(estado);
        pingo.dizer(Some(entendi(
            "Baixando o meu ouvido",
            ["Pode continuar o que está", "fazendo. Eu aviso no fim."],
        )));
    }

    fn baixar_agora(&self, vez: u32, pingo: mascote::Controle) {
        let modelo = modelo();
        let baixado = rede::baixar(&modelo, &self.0.modelo, |vieram| {
            let mut estado = self.estado();
            if estado.vez == vez {
                estado.baixando = Some(vieram * 100 / modelo.tamanho);
            }
            estado.vez == vez
        });
        let mut estado = self.estado();
        if estado.vez != vez {
            return;
        }
        estado.baixando = None;
        drop(estado);
        pingo.dizer(Some(match baixado {
            Ok(()) => {
                self.guardar(true);
                de_ouvido()
            }
            Err(motivo) => Aviso {
                titulo: "O download não terminou",
                linhas: [motivo, "Quer tentar de novo?".into()],
                botoes: vec![("Tentar", Toque::Pedir(Pedido::BaixarOuvido)), ("Agora não", Toque::Fechar)],
                segundos: 60,
            },
        }));
    }

    /// Desfaz o último pedido: tira das listas o que anotou, ou reabre o que deu como feito.
    pub fn desfazer(&self, programa: &AppHandle, pingo: mascote::Controle) {
        let Some(Ultimo { tipo, ids, concluiu }) = self.estado().ultimo.take() else { return };
        let programa = programa.clone();
        std::thread::spawn(move || {
            let listas = programa.state::<Listas>();
            let desfez = if concluiu { listas.reabrir(tipo, &ids) } else { listas.tirar(tipo, &ids) };
            let fala = if desfez.is_ok() { Fala::Desfeito } else { Fala::Falhou };
            let contou = if concluiu { "Voltou para a lista." } else { "Tirei da lista." };
            let aviso = match desfez {
                Ok(()) => Aviso {
                    titulo: "Desfeito",
                    linhas: [contou.into(), String::new()],
                    botoes: vec![],
                    segundos: 4,
                },
                Err(erro) => entendi("Não consegui desfazer", [&erro, ""]),
            };
            mudaram(&programa, &ids);
            pingo.dizer(Some(aviso));
            voz::falar(fala);
        });
    }

    /// Prepara o resumo do dia e o entrega a `bomdia`. Funciona até com a escuta desligada.
    pub fn preparar_resumo(&self, qual: Resumo) {
        self.estado().resumo = Some(qual);
        self.acordar();
    }

    /// O mesmo texto de quem diz "ei Pingo, bom dia" ou "ei Pingo, boa noite".
    fn resumir_o_dia(&self, qual: Resumo, programa: &AppHandle, pingo: mascote::Controle) {
        match self.anotar(Escondida::abrir(self, programa), qual.frase()) {
            Feito::Resposta { texto } => {
                bomdia::chegou(qual, texto);
                pingo.avisar();
            }
            outro => eprintln!("não consegui preparar o resumo do dia: {outro:?}"),
        }
        // Só leu: sem o painel, o banco não precisa ficar aberto.
        if !painel::aberto(programa) {
            programa.state::<Listas>().fechar();
        }
    }

    /// Começa a esperar, em uma linha de execução própria. Desligado, não gasta nada.
    pub fn iniciar(&self, programa: AppHandle, pingo: mascote::Controle) -> std::io::Result<()> {
        self.completar(pingo);
        let controle = self.clone();
        std::thread::Builder::new().name("ouvido".into()).spawn(move || controle.viver(&programa, pingo))?;
        Ok(())
    }

    fn viver(&self, programa: &AppHandle, pingo: mascote::Controle) {
        // Só falha se a linha de execução já usasse o COM de outro jeito.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut avisou = false;
        loop {
            let resumo = self.estado().resumo.take();
            if let Some(qual) = resumo {
                self.resumir_o_dia(qual, programa, pingo);
            }
            if !self.pronto() {
                avisou = false;
                self.dormir(None);
                continue;
            }
            if std::mem::take(&mut self.estado().oi) {
                voz::falar_ate_o_fim(Fala::Oi);
            }
            // O microfone aberto não deixa o PC dormir: longe do computador, ele descansa também.
            if mascote::ausente() {
                self.dormir(Some(VOLTOU));
                continue;
            }
            match self.escutar_ate(programa, pingo) {
                Fim::Pausa => {}
                Fim::Ouviu(pedido) => {
                    avisou = false;
                    self.atender(programa, pingo, pedido);
                }
                // É dele por enquanto. Sem avisar: a pessoa está em um jogo ou em uma chamada.
                Fim::Emprestado => self.dormir(Some(TENTAR)),
                Fim::SemMicrofone => {
                    if !avisou {
                        avisou = true;
                        let linhas = ["Confira se ele está ligado e se o", "Windows deixa os apps usarem."];
                        pingo.dizer(Some(entendi("Não achei o microfone", linhas)));
                    }
                    self.dormir(Some(TENTAR));
                }
            }
        }
    }

    /// Dorme até algo mudar, ou por este tempo.
    fn dormir(&self, tempo: Option<Duration>) {
        esperar(&[self.0.mudou.0], tempo);
    }

    fn escutar_ate(&self, programa: &AppHandle, pingo: mascote::Controle) -> Fim {
        let mut microfone = match Microfone::abrir() {
            Ok(microfone) => microfone,
            Err(Falta::Emprestado) => return Fim::Emprestado,
            Err(Falta::SemMicrofone) => return Fim::SemMicrofone,
        };
        let chamado = match Chamado::novo() {
            Ok(chamado) => chamado,
            Err(erro) => {
                eprintln!("não consegui esperar o chamado: {erro}");
                return Fim::SemMicrofone;
            }
        };
        let mut memoria = fala::Memoria::default();
        let mut pedido: Option<Pedindo> = None;
        let (mut som, mut conferi) = (Instant::now(), Instant::now());
        loop {
            esperar(&[microfone.chegou(), chamado.avisos(), self.0.mudou.0], Some(Duration::from_secs(1)));
            if !self.ligado() || pedido.is_none() && self.estado().resumo.is_some() {
                return Fim::Pausa;
            }
            if pedido.is_none() && conferi.elapsed() > VOLTOU {
                conferi = Instant::now();
                if mascote::ausente() || microfone.trocaram() {
                    return Fim::Pausa;
                }
            }
            let lido = microfone.ler(|bloco| {
                memoria.guardar(bloco);
                if pedido.is_none() {
                    chamado.ouvir(bloco);
                }
            });
            match lido {
                Ok(true) => som = Instant::now(),
                Ok(false) if som.elapsed() > MUDO => return Fim::SemMicrofone,
                Ok(false) => {}
                // Abrir de novo dirá se ele foi emprestado ou desligado.
                Err(_) => {
                    pingo.dizer(None);
                    return Fim::Emprestado;
                }
            }
            if pedido.is_none() {
                pedido = chamado.chamaram().map(|trecho| Pedindo {
                    trecho,
                    janela: Escondida::abrir(self, programa),
                    texto: None,
                });
                if pedido.is_some() {
                    let linhas = ["Pode pedir, perguntar ou", "contar o que já fez."];
                    pingo.dizer(Some(calado("Estou ouvindo!", linhas, 20)));
                }
            }
            if let Some(p) = &mut pedido {
                let Trecho { inicio, fim } = p.trecho;
                let ja = p.texto.as_ref().map(|(onde, _)| *onde);
                if let Some((onde, som)) = memoria.pausou(inicio, fim, ja) {
                    p.texto = Some((onde, Transcricao::comecar(self.0.modelo.clone(), som)));
                }
                match memoria.pedido(inicio, fim) {
                    fala::Pedido::Falando => {}
                    fala::Pedido::Pronto(som) => {
                        // Só no lugar barulhento, em que ela nunca fez uma pausa, falta começar.
                        if p.texto.as_ref().is_none_or(|(onde, _)| !memoria.calou_em(inicio, fim, *onde)) {
                            p.texto = Some((0, Transcricao::comecar(self.0.modelo.clone(), som)));
                        }
                        return pedido.map_or(Fim::Pausa, Fim::Ouviu);
                    }
                    fala::Pedido::Vazio => {
                        pingo.dizer(None);
                        return Fim::Pausa;
                    }
                }
            }
        }
    }

    /// Entende o que foi dito, anota e conta o que fez.
    fn atender(&self, programa: &AppHandle, pingo: mascote::Controle, pedido: Pedindo) {
        pingo.dizer(Some(calado("Um instante", ["Estou entendendo o que você", "disse."], 60)));
        let Pedindo { texto, janela, .. } = pedido;
        let relogio = Instant::now();
        let ouvido = texto
            .map_or_else(|| Err(std::io::ErrorKind::NotFound.into()), |(_, texto)| texto.terminar())
            // O som mandado ao Whisper começa no "ei Pingo"; às vezes ele sai na transcrição. Tira o
            // chamado do começo para não virar parte do pedido ("Ei Pingo, hackei. Hackei.").
            .map(|frase| sem_chamado(&frase));
        let (frase, feito) = match ouvido {
            Ok(frase) if frase.is_empty() => (frase, Feito::NaoEntendi),
            Ok(frase) => {
                let feito = self.anotar(janela, &frase);
                (frase, feito)
            }
            Err(erro) => (String::new(), Feito::Erro { motivo: erro.to_string() }),
        };
        if cfg!(debug_assertions) {
            eprintln!("entendi {feito:?} em {} ms depois da pausa", relogio.elapsed().as_millis());
        }
        match &feito {
            Feito::Anotado { tipo, ids, .. } => {
                self.estado().ultimo = Some(Ultimo { tipo: *tipo, ids: ids.clone(), concluiu: false });
                mudaram(programa, &[]);
                pingo.comemorar();
            }
            Feito::Concluido { tipo, ids, .. } => {
                self.estado().ultimo = Some(Ultimo { tipo: *tipo, ids: ids.clone(), concluiu: true });
                mudaram(programa, ids);
                pingo.comemorar();
            }
            _ => {}
        }
        match feito {
            Feito::Comando { comando } => return comandos::pedir(comando, pingo),
            Feito::Resposta { texto } => return pingo.responder(texto),
            Feito::Conversa { texto } if programa.state::<ia::Controle>().ligada() => {
                let ouvi = format!("“{}”", encurtar(&texto, 30));
                pingo.dizer(Some(calado("Deixa eu pensar...", [&ouvi, ""], 60)));
                return match programa.state::<ia::Controle>().perguntar(&texto) {
                    Ok(resposta) => pingo.responder(resposta),
                    Err(falha) => {
                        pingo.dizer(Some(sem_resposta(falha)));
                        voz::falar_ate_o_fim(Fala::Falhou);
                    }
                };
            }
            _ => {}
        }
        let fala = fala(&feito);
        pingo.dizer(Some(contar(feito, &frase)));
        voz::falar_ate_o_fim(fala);
    }

    /// Entrega a frase à janela escondida, que grava na lista certa.
    fn anotar(&self, mut escondida: Escondida, frase: &str) -> Feito {
        let erro = |motivo: String| Feito::Erro { motivo };
        self.estado().frase = Some(frase.into());
        self.0.anotou.notify_all();
        let janela = match escondida.aberta() {
            Some(Ok(janela)) => janela,
            Some(Err(motivo)) => return erro(motivo.to_string()),
            None => return erro("a janela não abriu".into()),
        };
        let (mut estado, _) = self
            .0
            .anotou
            .wait_timeout_while(self.estado(), ANOTAR, |estado| estado.feito.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        let feito = estado.feito.take();
        estado.frase = None;
        drop(estado);
        fechar(&janela);
        feito.unwrap_or_else(|| erro("demorou demais".into()))
    }
}

fn esperar(sinais: &[HANDLE], tempo: Option<Duration>) {
    unsafe { WaitForMultipleObjects(sinais, false, tempo.map_or(u32::MAX, |t| t.as_millis() as u32)) };
}

/// As listas mudaram por fora: o painel lê de novo, se estiver aberto. Sem ele, o banco fecha.
/// Os `velhos` são os que ele já conhecia e precisa esquecer antes.
fn mudaram(programa: &AppHandle, velhos: &[String]) {
    if painel::aberto(programa) {
        let _ = programa.emit_to(painel::NOME, "listas-mudaram", json!({ "velhos": velhos }));
    } else {
        programa.state::<Listas>().fechar();
    }
}

/// Por que este computador não consegue ouvir, se não conseguir.
fn impedido() -> Option<Aviso> {
    if !chamado::tem_portugues() {
        Some(entendi("Falta o português", ["Instale a fala em português nas", "Configurações do Windows."]))
    } else if !transcricao::computador_serve() || transcricao::programa().is_none() {
        Some(entendi(
            "Aqui eu não consigo ouvir",
            ["Este computador não tem o que", "eu preciso para entender a fala."],
        ))
    } else {
        None
    }
}

fn calado(titulo: &'static str, linhas: [&str; 2], segundos: u32) -> Aviso {
    Aviso { titulo, linhas: linhas.map(Into::into), botoes: vec![], segundos }
}

fn entendi(titulo: &'static str, linhas: [&str; 2]) -> Aviso {
    Aviso { botoes: vec![("Entendi", Toque::Fechar)], ..calado(titulo, linhas, 20) }
}

/// A conversa está ligada, mas a resposta não veio.
fn sem_resposta(falha: Falha) -> Aviso {
    let aviso = entendi("Não consegui responder", falha.linhas);
    if !falha.tem_ajuste {
        return aviso;
    }
    let botoes = vec![("Ajustar", Toque::Pedir(Pedido::Abrir(Aba::Conversa))), ("Agora não", Toque::Fechar)];
    Aviso { botoes, ..aviso }
}

fn de_ouvido() -> Aviso {
    Aviso {
        segundos: 30,
        ..entendi("Estou de ouvido!", ["Diga “ei Pingo, adicione nas", "tarefas” e o que fazer."])
    }
}

/// O mesmo que `contar`, em voz alta.
fn fala(feito: &Feito) -> Fala {
    match feito {
        Feito::Anotado { tipo: Tipo::Compromissos, .. } => Fala::Agenda,
        Feito::Anotado { tipo: Tipo::Notas, .. } => Fala::Anotado,
        Feito::Anotado { .. } | Feito::Concluido { .. } => Fala::Pronto,
        Feito::SemDia => Fala::FaltouODia,
        Feito::NaoEntendi | Feito::Conversa { .. } | Feito::Resposta { .. } => Fala::NaoEntendi,
        Feito::Comando { .. } => Fala::Posso,
        Feito::Erro { .. } => Fala::Falhou,
    }
}

/// Tira o chamado ("ei Pingo", "oi Pingo"...) do começo da frase. O trecho mandado ao Whisper começa
/// no chamado, então ele às vezes aparece transcrito; corta até o primeiro "pingo" que estiver no
/// comecinho, com a pontuação que vier logo depois. Um "pingo" mais adiante na frase fica intacto.
fn sem_chamado(frase: &str) -> String {
    /// Até que caractere do começo procurar o chamado. O "ei Pingo" fica sempre bem no início.
    const ALCANCE: usize = 18;
    for (n, (i, _)) in frase.char_indices().enumerate() {
        if n > ALCANCE {
            break;
        }
        if frase[i..].to_lowercase().starts_with("pingo") {
            let depois = &frase[i + "pingo".len()..];
            let resto = depois.trim_start_matches(|c: char| c.is_whitespace() || ",.!?;:…".contains(c));
            return resto.to_string();
        }
    }
    frase.to_string()
}

/// As palavras do Pingo depois de um pedido.
fn contar(feito: Feito, frase: &str) -> Aviso {
    let (tipo, linhas, concluiu) = match feito {
        Feito::Anotado { tipo, linhas, .. } => (tipo, linhas, false),
        Feito::Concluido { tipo, linhas, .. } => (tipo, linhas, true),
        Feito::SemDia => {
            return entendi(
                "Faltou o dia",
                ["Diga de novo com o dia, como", "“dentista sexta às 14 horas”."],
            );
        }
        Feito::Comando { .. } => return calado("Um instante", ["", ""], 5),
        Feito::NaoEntendi if frase.is_empty() => {
            return entendi("Não entendi", ["Pode chamar e falar de novo,", "mais perto do microfone?"]);
        }
        Feito::NaoEntendi | Feito::Conversa { .. } | Feito::Resposta { .. } => {
            let ouvi = format!("Ouvi “{}”", encurtar(frase, 26));
            return entendi("Não entendi", [&ouvi, "Diga “adicione nas tarefas…”"]);
        }
        Feito::Erro { motivo } => {
            eprintln!("não consegui anotar: {motivo}");
            return entendi("Não consegui anotar", ["Algo deu errado aqui.", "Pode tentar de novo?"]);
        }
    };
    let (titulo, aba) = match tipo {
        Tipo::Tarefas => ("Anotei nas tarefas", Aba::Listas),
        Tipo::Compras | Tipo::Listas => ("Anotei nas compras", Aba::Compras),
        Tipo::Desejos => ("Anotei nos desejos", Aba::Desejos),
        Tipo::Notas => ("Anotei nas notas", Aba::Notas),
        Tipo::Compromissos => ("Anotei na agenda", Aba::Agenda),
    };
    let titulo = match tipo {
        Tipo::Tarefas if concluiu => "Menos uma tarefa!",
        Tipo::Compras if concluiu => "Risquei das compras",
        Tipo::Desejos if concluiu => "Desejo realizado!",
        _ => titulo,
    };
    let botoes =
        vec![("Desfazer", Toque::Pedir(Pedido::Desfazer)), ("Abrir", Toque::Pedir(Pedido::Abrir(aba)))];
    Aviso { titulo, linhas, botoes, segundos: 12 }
}

fn encurtar(texto: &str, letras: usize) -> String {
    if texto.chars().count() <= letras {
        return texto.into();
    }
    let curto: String = texto.chars().take(letras - 1).collect();
    format!("{}…", curto.trim_end())
}

/// Espera a pessoa terminar de falar, fora da linha de execução das janelas.
#[tauri::command(async)]
pub fn ouvido_frase(ouvido: tauri::State<Controle>) -> Result<String, String> {
    let estado = ouvido.estado();
    let minha = estado.janela;
    let (mut estado, _) = ouvido
        .0
        .anotou
        .wait_timeout_while(estado, FALANDO, |estado| estado.frase.is_none() && estado.janela == minha)
        .unwrap_or_else(PoisonError::into_inner);
    if estado.janela != minha {
        return Err("a pessoa desistiu".into());
    }
    estado.frase.take().ok_or_else(|| "ninguém pediu nada".into())
}

#[tauri::command]
pub fn ouvido_feito(feito: Feito, ouvido: tauri::State<Controle>) {
    ouvido.estado().feito = Some(feito);
    ouvido.0.anotou.notify_all();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn comeca_desligado_e_lembra_a_escolha() {
        let pasta = std::env::temp_dir().join(format!("pingo-ouvido-{}", std::process::id()));
        let novo = || Controle::novo(pasta.join("ouvido.json"), pasta.join("modelo")).unwrap();
        assert!(!novo().ligado());
        novo().guardar(true);
        assert!(novo().ligado());
        // Sem o modelo, ligado não basta para abrir o microfone.
        assert!(!novo().pronto());
        std::fs::create_dir_all(pasta.join("modelo")).unwrap();
        std::fs::write(pasta.join("modelo").join(MODELO), "").unwrap();
        assert!(novo().pronto());
        novo().guardar(false);
        assert!(!novo().ligado());
        std::fs::write(pasta.join("ouvido.json"), "{ quebrado").unwrap();
        assert!(!novo().ligado());
        std::fs::remove_dir_all(pasta).unwrap();
    }

    #[test]
    fn entende_a_resposta_da_janela() {
        let ler = |texto| serde_json::from_str::<Feito>(texto).unwrap();
        assert_eq!(
            ler(r#"{"fim":"anotado","tipo":"compras","ids":["a"],"linhas":["Leite","Na lista Mercado"]}"#),
            Feito::Anotado {
                tipo: Tipo::Compras,
                ids: vec!["a".into()],
                linhas: ["Leite".into(), "Na lista Mercado".into()]
            }
        );
        assert_eq!(
            ler(r#"{"fim":"concluido","tipo":"tarefas","ids":["a"],"linhas":["Pagar a luz",""]}"#),
            Feito::Concluido {
                tipo: Tipo::Tarefas,
                ids: vec!["a".into()],
                linhas: ["Pagar a luz".into(), String::new()]
            }
        );
        assert_eq!(ler(r#"{"fim":"comando","comando":"dns"}"#), Feito::Comando { comando: Comando::Dns });
        assert_eq!(
            ler(r#"{"fim":"resposta","texto":"São 10:00."}"#),
            Feito::Resposta { texto: "São 10:00.".into() }
        );
        assert_eq!(
            ler(r#"{"fim":"conversa","texto":"Tudo bem?"}"#),
            Feito::Conversa { texto: "Tudo bem?".into() }
        );
        assert_eq!(ler(r#"{"fim":"sem_dia"}"#), Feito::SemDia);
        assert_eq!(ler(r#"{"fim":"nao_entendi"}"#), Feito::NaoEntendi);
        assert_eq!(ler(r#"{"fim":"erro","motivo":"x"}"#), Feito::Erro { motivo: "x".into() });
    }

    #[test]
    fn tira_o_chamado_do_comeco() {
        assert_eq!(sem_chamado("Ei Pingo, hackei. Hackei."), "hackei. Hackei.");
        assert_eq!(sem_chamado("Oi Pingo adicione leite"), "adicione leite");
        assert_eq!(sem_chamado("Pingo, que horas são?"), "que horas são?");
        // Um "pingo" mais adiante na frase não é cortado.
        assert_eq!(sem_chamado("Ei Pingo, o que é o Pingo?"), "o que é o Pingo?");
        // Sem chamado transcrito, a frase fica inteira.
        assert_eq!(sem_chamado("adicione pão na lista"), "adicione pão na lista");
        // Só o chamado vira frase vazia (que depois conta como não entendeu).
        assert_eq!(sem_chamado("Ei Pingo."), "");
    }

    #[test]
    fn as_frases_cabem_no_balao() {
        let comprida = "ê ".repeat(40);
        for aviso in [
            contar(Feito::NaoEntendi, &comprida),
            contar(Feito::NaoEntendi, ""),
            // Com a conversa desligada.
            contar(Feito::Conversa { texto: comprida.clone() }, &comprida),
            contar(Feito::SemDia, ""),
            contar(Feito::Erro { motivo: "x".into() }, ""),
            de_ouvido(),
        ] {
            assert!(aviso.linhas.iter().all(|l| l.chars().count() <= 34), "{aviso:?}");
        }
    }
}
