//! As listas no disco: um arquivo SQLite no próprio computador.
//!
//! Nada é apagado de verdade: apagar só anota a data, para dar para desfazer e para a futura
//! sincronização saber o que saiu. Os textos são pessoais e nunca vão para mensagens de erro.

use std::fmt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::types::{Value as Valor, ValueRef};
use rusqlite::{Connection, ErrorCode, OptionalExtension, TransactionBehavior, params_from_iter};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::agenda::contas::{self, AJUSTE_DO_RELOGIO, Compromisso, Data, Repetir};
use crate::postit::juntar::juntar;
use crate::postit::{Cor, Lugar, Nota};

/// Uma linha de uma tabela, como o painel a recebe e envia.
pub type Registro = Map<String, Value>;

/// Cada texto leva o arquivo à versão seguinte. Os que já foram publicados não mudam mais: para
/// alterar uma tabela, acrescente outro no fim.
const MIGRACOES: &[&str] = &[
    "
    CREATE TABLE tarefas (
        id TEXT PRIMARY KEY NOT NULL CHECK (id <> ''),
        texto TEXT NOT NULL,
        prazo TEXT CHECK (prazo GLOB '[0-9][0-9][0-9][0-9]-[0-1][0-9]-[0-3][0-9]'),
        prioridade INTEGER NOT NULL CHECK (prioridade BETWEEN 0 AND 2),
        ordem REAL NOT NULL,
        concluida_em INTEGER,
        criado_em INTEGER NOT NULL, alterado_em INTEGER NOT NULL, apagado_em INTEGER
    ) STRICT;
    CREATE TABLE listas (
        id TEXT PRIMARY KEY NOT NULL CHECK (id <> ''),
        nome TEXT NOT NULL,
        ordem REAL NOT NULL,
        criado_em INTEGER NOT NULL, alterado_em INTEGER NOT NULL, apagado_em INTEGER
    ) STRICT;
    CREATE TABLE compras (
        id TEXT PRIMARY KEY NOT NULL CHECK (id <> ''),
        lista TEXT NOT NULL REFERENCES listas (id),
        texto TEXT NOT NULL,
        quantidade REAL CHECK (quantidade > 0),
        unidade TEXT,
        ordem REAL NOT NULL,
        comprado_em INTEGER,
        criado_em INTEGER NOT NULL, alterado_em INTEGER NOT NULL, apagado_em INTEGER
    ) STRICT;
    CREATE TABLE desejos (
        id TEXT PRIMARY KEY NOT NULL CHECK (id <> ''),
        texto TEXT NOT NULL,
        centavos INTEGER CHECK (centavos >= 0),
        link TEXT CHECK (link LIKE 'http://%' OR link LIKE 'https://%'),
        prioridade INTEGER NOT NULL CHECK (prioridade BETWEEN 0 AND 2),
        ordem REAL NOT NULL,
        realizado_em INTEGER,
        criado_em INTEGER NOT NULL, alterado_em INTEGER NOT NULL, apagado_em INTEGER
    ) STRICT;
    CREATE TABLE notas (
        id TEXT PRIMARY KEY NOT NULL CHECK (id <> ''),
        texto TEXT NOT NULL,
        fixada INTEGER NOT NULL CHECK (fixada IN (0, 1)),
        criado_em INTEGER NOT NULL, alterado_em INTEGER NOT NULL, apagado_em INTEGER
    ) STRICT;
    -- Identificadores fixos: em dois computadores são a mesma lista, e não duas repetidas.
    INSERT INTO listas (id, nome, ordem, criado_em, alterado_em) VALUES
        ('mercado', 'Mercado', 1, 0, 0),
        ('farmacia', 'Farmácia', 2, 0, 0);
",
    "
    CREATE TABLE compromissos (
        id TEXT PRIMARY KEY NOT NULL CHECK (id <> ''),
        texto TEXT NOT NULL,
        -- O primeiro dia. Os outros, se ele se repete, saem deste.
        dia TEXT NOT NULL CHECK (dia GLOB '[0-9][0-9][0-9][0-9]-[0-1][0-9]-[0-3][0-9]'),
        -- Sem hora, é o dia todo.
        hora TEXT CHECK (hora GLOB '[0-2][0-9]:[0-5][0-9]' AND hora < '24:00'),
        repetir TEXT NOT NULL CHECK (repetir IN ('nunca', 'semana', 'mes', 'ano')),
        -- A soma de: 1 na hora, 2 dez minutos, 4 uma hora e 8 um dia antes.
        avisos INTEGER NOT NULL CHECK (avisos BETWEEN 0 AND 15),
        -- Os avisos até este instante já foram dados, ou já tinham passado quando ele foi marcado.
        -- É do Pingo, e não do painel: quem o preenche são os gatilhos e o próprio aviso.
        avisado_ate INTEGER NOT NULL DEFAULT 0,
        criado_em INTEGER NOT NULL, alterado_em INTEGER NOT NULL, apagado_em INTEGER
    ) STRICT;
    CREATE TRIGGER compromisso_marcado AFTER INSERT ON compromissos BEGIN
        UPDATE compromissos SET avisado_ate = new.alterado_em WHERE id = new.id;
    END;
    CREATE TRIGGER compromisso_remarcado AFTER UPDATE OF dia, hora, repetir, avisos ON compromissos
    WHEN (old.dia, old.hora, old.repetir, old.avisos) IS NOT (new.dia, new.hora, new.repetir, new.avisos)
    BEGIN
        UPDATE compromissos SET avisado_ate = new.alterado_em WHERE id = new.id;
    END;
",
    "
    -- Onde a nota aparece: só no Pingo, na área de trabalho ou por cima de tudo.
    ALTER TABLE notas ADD COLUMN lugar TEXT NOT NULL DEFAULT 'app'
        CHECK (lugar IN ('app', 'area', 'tela'));
    ALTER TABLE notas ADD COLUMN cor TEXT NOT NULL DEFAULT 'amarelo'
        CHECK (cor IN ('amarelo', 'rosa', 'verde', 'azul', 'laranja', 'roxo'));
    -- O canto do papel na tela, em pixels, e o tamanho dele a 100%. São do post-it, e não do painel.
    ALTER TABLE notas ADD COLUMN postit_x INTEGER;
    ALTER TABLE notas ADD COLUMN postit_y INTEGER;
    ALTER TABLE notas ADD COLUMN postit_l INTEGER;
    ALTER TABLE notas ADD COLUMN postit_a INTEGER;
",
];

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    Tarefas,
    Listas,
    Compras,
    Desejos,
    Notas,
    Compromissos,
}

impl Tipo {
    const TODOS: [Tipo; 6] =
        [Tipo::Tarefas, Tipo::Listas, Tipo::Compras, Tipo::Desejos, Tipo::Notas, Tipo::Compromissos];

    /// A tabela e as colunas que o painel preenche. Só estes nomes entram nos comandos do banco.
    fn tabela(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Tipo::Tarefas => ("tarefas", &["texto", "prazo", "prioridade", "ordem", "concluida_em"]),
            Tipo::Listas => ("listas", &["nome", "ordem"]),
            Tipo::Compras => {
                ("compras", &["lista", "texto", "quantidade", "unidade", "ordem", "comprado_em"])
            }
            Tipo::Desejos => {
                ("desejos", &["texto", "centavos", "link", "prioridade", "ordem", "realizado_em"])
            }
            Tipo::Notas => ("notas", &["texto", "fixada", "lugar", "cor"]),
            Tipo::Compromissos => ("compromissos", &["texto", "dia", "hora", "repetir", "avisos"]),
        }
    }
}

#[derive(Debug)]
pub enum Erro {
    /// O arquivo foi criado por um Pingo mais novo que este.
    VersaoNova,
    Pasta,
    Sqlite(rusqlite::Error),
}

impl From<rusqlite::Error> for Erro {
    fn from(erro: rusqlite::Error) -> Erro {
        Erro::Sqlite(erro)
    }
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let codigo = match self {
            Erro::Sqlite(erro) => erro.sqlite_error_code(),
            _ => None,
        };
        f.write_str(match (self, codigo) {
            (Erro::VersaoNova, _) => "o arquivo é de uma versão mais nova do Pingo; atualize o Pingo",
            (Erro::Pasta, _) => "não consegui criar a pasta dos dados",
            (_, Some(ErrorCode::DiskFull)) => "o disco está cheio",
            (_, Some(ErrorCode::ReadOnly | ErrorCode::PermissionDenied)) => {
                "o Windows não deixou gravar no arquivo"
            }
            (_, Some(ErrorCode::CannotOpen)) => "não consegui abrir o arquivo",
            (_, Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)) => {
                "outro programa está usando o arquivo"
            }
            (_, Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)) => "o arquivo está estragado",
            (_, Some(ErrorCode::ConstraintViolation)) => "um dos valores não é aceito",
            _ => "erro inesperado no arquivo",
        })
    }
}

pub type Resultado<T> = Result<T, Erro>;

pub struct Banco(Connection);

impl Banco {
    /// Abre o arquivo, criando ou atualizando as tabelas se for preciso.
    pub fn abrir(arquivo: &Path) -> Resultado<Banco> {
        if let Some(pasta) = arquivo.parent() {
            std::fs::create_dir_all(pasta).map_err(|_| Erro::Pasta)?;
        }
        let mut conexao = Connection::open(arquivo)?;
        // Quem grava não estraga o arquivo se o programa cair no meio, e com FULL nem uma falta
        // de luz leva o que já foi gravado.
        conexao.pragma_update(None, "journal_mode", "WAL")?;
        conexao.pragma_update(None, "synchronous", "FULL")?;
        conexao.pragma_update(None, "foreign_keys", true)?;
        migrar(&mut conexao, MIGRACOES)?;
        Ok(Banco(conexao))
    }

    /// Tudo o que não foi apagado, por tabela.
    pub fn ler(&self) -> Resultado<Value> {
        let mut tudo = Map::new();
        for tipo in Tipo::TODOS {
            let (tabela, colunas) = tipo.tabela();
            let sql = format!(
                "SELECT id, alterado_em, {} FROM {tabela} WHERE apagado_em IS NULL",
                colunas.join(", ")
            );
            let mut consulta = self.0.prepare(&sql)?;
            let linhas = consulta.query_map([], |linha| {
                let nomes = ["id", "alterado_em"].iter().chain(colunas);
                nomes
                    .enumerate()
                    .map(|(i, nome)| Ok((nome.to_string(), para_json(linha.get_ref(i)?))))
                    .collect::<rusqlite::Result<Registro>>()
            })?;
            let linhas = linhas.map(|l| l.map(Value::Object)).collect::<rusqlite::Result<Vec<_>>>()?;
            tudo.insert(tabela.into(), linhas.into());
        }
        Ok(tudo.into())
    }

    /// Cria os registros novos e atualiza os que já existem: ou todos, ou nenhum.
    pub fn salvar(&mut self, tipo: Tipo, registros: &[Registro]) -> Resultado<()> {
        let transacao = self.0.transaction()?;
        gravar(&transacao, tipo, registros)?;
        Ok(transacao.commit()?)
    }

    /// O mesmo, para as notas, que também mudam nos post-its. Em `base` vem a nota como o painel a
    /// conhecia: o que ele não mudou fica como está no arquivo, e o texto dos dois é juntado.
    /// Devolve as que ficaram diferentes do que o painel mandou.
    pub fn salvar_notas(&mut self, mut registros: Vec<Registro>) -> Resultado<Vec<String>> {
        let colunas = Tipo::Notas.tabela().1;
        let sql = format!("SELECT {} FROM notas WHERE id = ?1", colunas.join(", "));
        let mut juntadas = Vec::new();
        // Lê e grava: sem isto, o post-it poderia gravar no meio.
        let transacao = self.0.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for registro in &mut registros {
            let Some(Value::Object(base)) = registro.remove("base") else { continue };
            let Some(id) = registro.get("id").and_then(Value::as_str).map(str::to_owned) else { continue };
            let no_arquivo = transacao
                .query_row(&sql, [&id], |linha| {
                    let valores = colunas.iter().enumerate();
                    valores
                        .map(|(i, _)| Ok(para_json(linha.get_ref(i)?)))
                        .collect::<rusqlite::Result<Vec<_>>>()
                })
                .optional()?;
            let Some(no_arquivo) = no_arquivo else { continue };
            let mut mudou = false;
            for (coluna, atual) in colunas.iter().zip(no_arquivo) {
                let (Some(antes), Some(novo)) = (base.get(*coluna), registro.get(*coluna)) else { continue };
                let fica = match (antes, novo, &atual) {
                    (Value::String(antes), Value::String(novo), Value::String(atual))
                        if *coluna == "texto" =>
                    {
                        juntar(antes, novo, atual).into()
                    }
                    _ if antes == novo => atual,
                    _ => novo.clone(),
                };
                mudou |= fica != *novo;
                registro.insert(coluna.to_string(), fica);
            }
            if mudou {
                juntadas.push(id);
            }
        }
        gravar(&transacao, Tipo::Notas, &registros)?;
        transacao.commit()?;
        Ok(juntadas)
    }

    /// Uma nota nova, feita fora do painel.
    pub fn criar_nota(&mut self, id: &str, texto: &str, lugar: Lugar, cor: Cor) -> Resultado<()> {
        let campos = [
            ("id", id.into()),
            ("texto", texto.into()),
            ("fixada", 0.into()),
            ("lugar", lugar.nome().into()),
            ("cor", cor.nome().into()),
        ];
        let nota = campos.into_iter().map(|(nome, valor): (&str, Value)| (nome.into(), valor)).collect();
        self.salvar(Tipo::Notas, &[nota])
    }

    /// As notas que têm post-it, da mais antiga à mais nova.
    pub fn postits(&self) -> Resultado<Vec<Nota>> {
        let mut consulta = self.0.prepare(
            "SELECT id, texto, lugar, cor, postit_x, postit_y, postit_l, postit_a FROM notas
             WHERE lugar <> 'app' AND apagado_em IS NULL ORDER BY criado_em, id",
        )?;
        let linhas = consulta.query_map([], |l| {
            Ok(Nota {
                id: l.get(0)?,
                texto: l.get(1)?,
                lugar: Lugar::ler(&l.get::<_, String>(2)?),
                cor: Cor::ler(&l.get::<_, String>(3)?),
                canto: l.get::<_, Option<i32>>(4)?.zip(l.get(5)?),
                tamanho: l.get::<_, Option<i32>>(6)?.zip(l.get(7)?),
            })
        })?;
        Ok(linhas.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Grava o que foi escrito no post-it, juntando com o que o painel tenha escrito desde `base`.
    /// Devolve o texto que ficou.
    pub fn escrever_nota(&mut self, id: &str, base: &str, texto: &str) -> Resultado<String> {
        let transacao = self.0.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let atual: Option<String> =
            transacao.query_row("SELECT texto FROM notas WHERE id = ?1", [id], |l| l.get(0)).optional()?;
        let Some(atual) = atual else { return Ok(texto.into()) };
        let fica = juntar(base, texto, &atual);
        if fica != atual {
            transacao.execute(
                "UPDATE notas SET texto = ?2, alterado_em = ?3 WHERE id = ?1",
                (id, &fica, agora()),
            )?;
        }
        transacao.commit()?;
        Ok(fica)
    }

    pub fn mudar_postit(&mut self, id: &str, lugar: Lugar, cor: Cor) -> Resultado<()> {
        self.0.execute(
            "UPDATE notas SET lugar = ?2, cor = ?3, alterado_em = ?4 WHERE id = ?1",
            (id, lugar.nome(), cor.nome(), agora()),
        )?;
        Ok(())
    }

    /// Onde o post-it ficou. Não muda a data da nota: arrastar o papel não é escrever nele.
    pub fn guardar_postit(&mut self, id: &str, canto: (i32, i32), tamanho: (i32, i32)) -> Resultado<()> {
        self.0.execute(
            "UPDATE notas SET postit_x = ?2, postit_y = ?3, postit_l = ?4, postit_a = ?5 WHERE id = ?1",
            (id, canto.0, canto.1, tamanho.0, tamanho.1),
        )?;
        Ok(())
    }

    /// Marca como apagados, ou desfaz isso.
    pub fn apagar(&mut self, tipo: Tipo, ids: &[String], apagar: bool) -> Resultado<()> {
        let tabela = tipo.tabela().0;
        let agora = agora();
        let transacao = self.0.transaction()?;
        for id in ids {
            transacao.execute(
                &format!("UPDATE {tabela} SET apagado_em = ?2, alterado_em = ?3 WHERE id = ?1"),
                (id, apagar.then_some(agora), agora),
            )?;
        }
        Ok(transacao.commit()?)
    }

    /// Volta para o que está por fazer, comprar ou realizar.
    pub fn reabrir(&mut self, tipo: Tipo, ids: &[String]) -> Resultado<()> {
        let quando = match tipo {
            Tipo::Tarefas => "concluida_em",
            Tipo::Compras => "comprado_em",
            Tipo::Desejos => "realizado_em",
            Tipo::Listas | Tipo::Notas | Tipo::Compromissos => return Ok(()),
        };
        let tabela = tipo.tabela().0;
        let agora = agora();
        let transacao = self.0.transaction()?;
        for id in ids {
            transacao.execute(
                &format!("UPDATE {tabela} SET {quando} = NULL, alterado_em = ?2 WHERE id = ?1"),
                (id, agora),
            )?;
        }
        Ok(transacao.commit()?)
    }

    pub fn link_do_desejo(&self, id: &str) -> Resultado<Option<String>> {
        let link = self.0.query_row("SELECT link FROM desejos WHERE id = ?1", [id], |l| l.get(0));
        Ok(link.optional()?.flatten())
    }

    /// Os compromissos que ainda podem ter algum aviso a dar.
    pub fn compromissos(&self) -> Resultado<Vec<Compromisso>> {
        let mut consulta = self.0.prepare(
            "SELECT id, texto, dia, hora, repetir, avisos, avisado_ate FROM compromissos
             WHERE apagado_em IS NULL AND avisos <> 0",
        )?;
        let linhas = consulta.query_map([], |l| {
            let (dia, hora): (String, Option<String>) = (l.get(2)?, l.get(3)?);
            let repetir: String = l.get(4)?;
            // O banco só confere o formato; um 31/02 fica de fora.
            let Some(dia) = Data::ler(&dia) else { return Ok(None) };
            Ok(Some(Compromisso {
                id: l.get(0)?,
                texto: l.get(1)?,
                dia,
                hora: hora.as_deref().and_then(contas::ler_hora),
                repetir: Repetir::ler(&repetir),
                avisos: l.get(5)?,
                avisado_ate: l.get(6)?,
            }))
        })?;
        Ok(linhas.collect::<rusqlite::Result<Vec<_>>>()?.into_iter().flatten().collect())
    }

    /// Anota que os avisos destes compromissos, até este instante, já foram dados.
    pub fn avisados(&mut self, vistos: &[(String, i64)]) -> Resultado<()> {
        let transacao = self.0.transaction()?;
        for (id, ate) in vistos {
            // Se ele foi remarcado enquanto isso, vale o mais novo; a não ser que o relógio
            // estivesse adiantado.
            transacao.execute(
                "UPDATE compromissos SET avisado_ate = ?2
                 WHERE id = ?1 AND avisado_ate NOT BETWEEN ?2 AND ?2 + ?3",
                (id, ate, AJUSTE_DO_RELOGIO),
            )?;
        }
        Ok(transacao.commit()?)
    }
}

fn gravar(conexao: &Connection, tipo: Tipo, registros: &[Registro]) -> Resultado<()> {
    let (tabela, colunas) = tipo.tabela();
    let trocas: String = colunas.iter().map(|c| format!("{c} = excluded.{c}, ")).collect();
    let sql = format!(
        "INSERT INTO {tabela} (id, criado_em, alterado_em, {}) VALUES (?1, ?2, ?2{})
         ON CONFLICT (id) DO UPDATE SET {trocas} alterado_em = excluded.alterado_em",
        colunas.join(", "),
        (3..colunas.len() + 3).map(|n| format!(", ?{n}")).collect::<String>(),
    );
    let agora = Valor::Integer(agora());
    let mut comando = conexao.prepare(&sql)?;
    for registro in registros {
        let valores = colunas.iter().map(|c| para_sql(registro.get(*c)));
        let id = para_sql(registro.get("id"));
        comando.execute(params_from_iter([id, agora.clone()].into_iter().chain(valores)))?;
    }
    Ok(())
}

/// Aplica as migrações que faltam. Se uma falhar, o arquivo fica como estava antes dela.
fn migrar(conexao: &mut Connection, migracoes: &[&str]) -> Resultado<()> {
    let versao: u32 = conexao.pragma_query_value(None, "user_version", |l| l.get(0))?;
    let versao = versao as usize;
    if versao > migracoes.len() {
        return Err(Erro::VersaoNova);
    }
    for (i, sql) in migracoes.iter().enumerate().skip(versao) {
        let transacao = conexao.transaction_with_behavior(TransactionBehavior::Immediate)?;
        // A agenda e o painel abrem o arquivo cada um por si; o outro pode ter chegado antes.
        let versao: u32 = transacao.pragma_query_value(None, "user_version", |l| l.get(0))?;
        if versao as usize > i {
            continue;
        }
        transacao.execute_batch(sql)?;
        transacao.pragma_update(None, "user_version", i as u32 + 1)?;
        transacao.commit()?;
    }
    Ok(())
}

/// Milissegundos desde 1970, como o `Date.now()` do painel.
fn agora() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// As tabelas são STRICT: um valor do tipo errado vira erro no banco, e não dado estragado.
fn para_sql(valor: Option<&Value>) -> Valor {
    match valor {
        Some(Value::String(texto)) => Valor::Text(texto.clone()),
        Some(Value::Number(n)) => {
            n.as_i64().map_or_else(|| Valor::Real(n.as_f64().unwrap_or(f64::NAN)), Valor::Integer)
        }
        _ => Valor::Null,
    }
}

fn para_json(valor: ValueRef) -> Value {
    match valor {
        ValueRef::Integer(n) => n.into(),
        ValueRef::Real(n) => n.into(),
        ValueRef::Text(texto) => String::from_utf8_lossy(texto).into(),
        ValueRef::Null | ValueRef::Blob(_) => Value::Null,
    }
}

#[cfg(test)]
mod testes {
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;

    /// Um arquivo só deste teste, apagado no fim.
    struct Pasta(PathBuf);

    impl Pasta {
        fn nova(nome: &str) -> Pasta {
            let pasta = std::env::temp_dir().join(format!("pingo-banco-{nome}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&pasta);
            Pasta(pasta)
        }

        fn arquivo(&self) -> PathBuf {
            self.0.join("pingo.db")
        }

        fn abrir(&self) -> Banco {
            Banco::abrir(&self.arquivo()).unwrap()
        }
    }

    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn registro(valor: Value) -> Registro {
        valor.as_object().unwrap().clone()
    }

    fn tarefa(id: &str, texto: &str, ordem: f64) -> Registro {
        registro(json!({ "id": id, "texto": texto, "prazo": null, "prioridade": 0, "ordem": ordem,
                         "concluida_em": null }))
    }

    /// Os textos das tarefas, na ordem em que o painel mostra.
    fn textos(banco: &Banco) -> Vec<String> {
        let tudo = banco.ler().unwrap();
        let mut tarefas = tudo["tarefas"].as_array().unwrap().clone();
        tarefas.sort_by(|a, b| a["ordem"].as_f64().unwrap().total_cmp(&b["ordem"].as_f64().unwrap()));
        tarefas.iter().map(|t| t["texto"].as_str().unwrap().into()).collect()
    }

    #[test]
    fn cria_edita_apaga_desfaz_e_continua_la_ao_reabrir() {
        let pasta = Pasta::nova("ciclo");
        let mut banco = pasta.abrir();
        let duas = [tarefa("a", "pagar luz", 1.0), tarefa("b", "comprar pão", 2.0)];
        banco.salvar(Tipo::Tarefas, &duas).unwrap();
        banco.salvar(Tipo::Tarefas, &[tarefa("a", "pagar água <img onerror=x>", 1.0)]).unwrap();
        assert_eq!(textos(&banco), ["pagar água <img onerror=x>", "comprar pão"]);

        banco.apagar(Tipo::Tarefas, &["a".into()], true).unwrap();
        // Uma gravação atrasada não traz de volta o que foi apagado.
        banco.salvar(Tipo::Tarefas, &[tarefa("a", "pagar água", 1.0)]).unwrap();
        assert_eq!(textos(&banco), ["comprar pão"]);
        drop(banco);

        let mut banco = pasta.abrir();
        assert_eq!(textos(&banco), ["comprar pão"]);
        banco.apagar(Tipo::Tarefas, &["a".into()], false).unwrap();
        assert_eq!(textos(&banco), ["pagar água", "comprar pão"]);
    }

    #[test]
    fn reordena_e_guarda_as_datas_de_cada_registro() {
        let pasta = Pasta::nova("ordem");
        let mut banco = pasta.abrir();
        let tres = [tarefa("a", "A", 1.0), tarefa("b", "B", 2.0), tarefa("c", "C", 3.0)];
        banco.salvar(Tipo::Tarefas, &tres).unwrap();
        banco.0.execute("UPDATE tarefas SET criado_em = 5, alterado_em = 5", []).unwrap();
        banco.salvar(Tipo::Tarefas, &[tarefa("c", "C", 1.5)]).unwrap();
        assert_eq!(textos(&banco), ["A", "C", "B"]);
        let datas: (i64, i64, Option<i64>) = banco
            .0
            .query_row("SELECT criado_em, alterado_em, apagado_em FROM tarefas WHERE id = 'c'", [], |l| {
                Ok((l.get(0)?, l.get(1)?, l.get(2)?))
            })
            .unwrap();
        assert_eq!((datas.0, datas.2), (5, None));
        assert!(datas.1 > 5);
    }

    #[test]
    fn reabre_so_o_que_foi_concluido_por_engano() {
        let pasta = Pasta::nova("reabre");
        let mut banco = pasta.abrir();
        let feita = |id: &str| {
            let mut tarefa = tarefa(id, id, 1.0);
            tarefa.insert("concluida_em".into(), json!(1_700_000_000_000_i64));
            tarefa
        };
        banco.salvar(Tipo::Tarefas, &[feita("a"), feita("b")]).unwrap();
        banco.reabrir(Tipo::Tarefas, &["a".into()]).unwrap();
        let tudo = banco.ler().unwrap();
        let concluida = |id| {
            let tarefas = tudo["tarefas"].as_array().unwrap();
            tarefas.iter().find(|t| t["id"] == id).unwrap()["concluida_em"].clone()
        };
        assert_eq!((concluida("a"), concluida("b")), (Value::Null, json!(1_700_000_000_000_i64)));
        // Uma nota não tem o que reabrir.
        banco.reabrir(Tipo::Notas, &["a".into()]).unwrap();
    }

    #[test]
    fn compras_desejos_e_notas_voltam_iguais() {
        let pasta = Pasta::nova("tipos");
        let mut banco = pasta.abrir();
        let compra = json!({ "id": "c", "lista": "mercado", "texto": "arroz", "quantidade": 1.5,
                             "unidade": "kg", "ordem": 1.0, "comprado_em": 9 });
        let desejo = json!({ "id": "d", "texto": "teclado", "centavos": 35000,
                             "link": "https://exemplo.com/a?b=c", "prioridade": 2, "ordem": 1.0,
                             "realizado_em": null });
        let nota = json!({ "id": "n", "texto": "linha 1\nlinha 2", "fixada": 1, "lugar": "tela",
                           "cor": "roxo" });
        for (tipo, valor) in [(Tipo::Compras, &compra), (Tipo::Desejos, &desejo), (Tipo::Notas, &nota)] {
            banco.salvar(tipo, &[registro(valor.clone())]).unwrap();
        }
        let mut tudo = banco.ler().unwrap();
        for (tabela, valor) in [("compras", compra), ("desejos", desejo), ("notas", nota)] {
            let lido = tudo[tabela][0].as_object_mut().unwrap();
            assert!(lido.remove("alterado_em").is_some());
            assert_eq!(*lido, registro(valor));
        }
        assert_eq!(tudo["listas"].as_array().unwrap().len(), 2);
        assert_eq!(banco.link_do_desejo("d").unwrap().unwrap(), "https://exemplo.com/a?b=c");
        assert_eq!(banco.link_do_desejo("outro").unwrap(), None);
    }

    #[test]
    fn valor_invalido_nao_grava_nada_do_grupo() {
        let pasta = Pasta::nova("invalido");
        let mut banco = pasta.abrir();
        let mut ruim = tarefa("b", "B", 2.0);
        ruim.insert("prazo".into(), "amanhã".into());
        assert!(banco.salvar(Tipo::Tarefas, &[tarefa("a", "A", 1.0), ruim]).is_err());
        assert!(textos(&banco).is_empty());
        let desejo = json!({ "id": "d", "texto": "x", "centavos": null, "link": "javascript:alert(1)",
                             "prioridade": 0, "ordem": 1.0, "realizado_em": null });
        assert!(banco.salvar(Tipo::Desejos, &[registro(desejo)]).is_err());
    }

    #[test]
    fn migracao_nova_conserva_os_dados_e_a_que_falha_nao_muda_nada() {
        let pasta = Pasta::nova("migracao");
        let mut banco = pasta.abrir();
        banco.salvar(Tipo::Tarefas, &[tarefa("a", "A", 1.0)]).unwrap();
        let quebrada = "ALTER TABLE tarefas ADD COLUMN x TEXT; isto não é SQL";
        let com = |nova| [MIGRACOES, &[nova]].concat();
        let publicadas = MIGRACOES.len() as u32;
        assert!(migrar(&mut banco.0, &com(quebrada)).is_err());
        let versao = |b: &Banco| b.0.pragma_query_value(None, "user_version", |l| l.get::<_, u32>(0));
        assert_eq!(versao(&banco), Ok(publicadas));
        assert!(banco.0.prepare("SELECT x FROM tarefas").is_err());

        let boa = "ALTER TABLE tarefas ADD COLUMN x TEXT;";
        migrar(&mut banco.0, &com(boa)).unwrap();
        assert_eq!(versao(&banco), Ok(publicadas + 1));
        assert_eq!(textos(&banco), ["A"]);
        drop(banco);
        // Agora o arquivo é de um Pingo mais novo: este não mexe nele.
        assert!(matches!(Banco::abrir(&pasta.arquivo()), Err(Erro::VersaoNova)));
    }

    #[test]
    fn arquivo_da_versao_anterior_ganha_a_agenda_sem_perder_nada() {
        let pasta = Pasta::nova("anterior");
        std::fs::create_dir_all(&pasta.0).unwrap();
        let mut antigo = Connection::open(pasta.arquivo()).unwrap();
        migrar(&mut antigo, &MIGRACOES[..1]).unwrap();
        antigo
            .execute(
                "INSERT INTO tarefas (id, texto, prioridade, ordem, criado_em, alterado_em)
                 VALUES ('a', 'A', 0, 1.0, 1, 1)",
                [],
            )
            .unwrap();
        drop(antigo);
        let banco = pasta.abrir();
        assert_eq!(textos(&banco), ["A"]);
        assert_eq!(banco.ler().unwrap()["compromissos"], json!([]));
    }

    #[test]
    fn notas_de_antes_ficam_so_no_app_e_amarelas() {
        let pasta = Pasta::nova("sem-postit");
        std::fs::create_dir_all(&pasta.0).unwrap();
        let mut antigo = Connection::open(pasta.arquivo()).unwrap();
        migrar(&mut antigo, &MIGRACOES[..2]).unwrap();
        antigo
            .execute(
                "INSERT INTO notas (id, texto, fixada, criado_em, alterado_em) VALUES ('n', 'ideia', 1, 1, 7)",
                [],
            )
            .unwrap();
        drop(antigo);
        let banco = pasta.abrir();
        let nota = json!({ "id": "n", "alterado_em": 7, "texto": "ideia", "fixada": 1, "lugar": "app",
                           "cor": "amarelo" });
        assert_eq!(banco.ler().unwrap()["notas"], json!([nota]));
        assert!(banco.postits().unwrap().is_empty());
    }

    fn nota(texto: &str, lugar: &str, cor: &str) -> Value {
        json!({ "id": "n", "texto": texto, "fixada": 0, "lugar": lugar, "cor": cor })
    }

    #[test]
    fn postit_guarda_lugar_cor_e_posicao_e_some_e_volta_com_a_nota() {
        let pasta = Pasta::nova("postit");
        let mut banco = pasta.abrir();
        banco.salvar(Tipo::Notas, &[registro(nota("oi", "area", "rosa"))]).unwrap();
        let lido = banco.postits().unwrap().remove(0);
        assert_eq!((lido.lugar, lido.cor), (Lugar::Area, Cor::Rosa));
        assert_eq!((lido.canto, lido.tamanho), (None, None));

        banco.guardar_postit("n", (-1200, 40), (230, 260)).unwrap();
        banco.mudar_postit("n", Lugar::Tela, Cor::Azul).unwrap();
        // O painel grava a nota inteira, e a posição continua.
        banco.salvar(Tipo::Notas, &[registro(nota("oi, oi", "tela", "azul"))]).unwrap();
        let lido = banco.postits().unwrap().remove(0);
        assert_eq!((lido.texto.as_str(), lido.lugar, lido.cor), ("oi, oi", Lugar::Tela, Cor::Azul));
        assert_eq!((lido.canto, lido.tamanho), (Some((-1200, 40)), Some((230, 260))));

        banco.apagar(Tipo::Notas, &["n".into()], true).unwrap();
        assert!(banco.postits().unwrap().is_empty());
        banco.apagar(Tipo::Notas, &["n".into()], false).unwrap();
        assert_eq!(banco.postits().unwrap()[0].canto, Some((-1200, 40)));
        // Tirar da tela não apaga: ela só volta a ficar no aplicativo.
        banco.mudar_postit("n", Lugar::App, Cor::Azul).unwrap();
        assert!(banco.postits().unwrap().is_empty());
        assert_eq!(banco.ler().unwrap()["notas"][0]["texto"], "oi, oi");
    }

    #[test]
    fn nota_criada_fora_do_painel_so_vira_postit_se_for_para_a_area() {
        let pasta = Pasta::nova("nota-nova");
        let mut banco = pasta.abrir();
        banco.criar_nota("a", "ligar para o João\nàs 15h", Lugar::Area, Cor::Amarelo).unwrap();
        banco.criar_nota("b", "só no app", Lugar::App, Cor::Rosa).unwrap();
        let postits = banco.postits().unwrap();
        assert_eq!(postits.len(), 1);
        assert_eq!((postits[0].id.as_str(), postits[0].texto.as_str()), ("a", "ligar para o João\nàs 15h"));
        assert_eq!((postits[0].lugar, postits[0].cor, postits[0].canto), (Lugar::Area, Cor::Amarelo, None));
        let tudo = banco.ler().unwrap();
        let outra = tudo["notas"].as_array().unwrap().iter().find(|n| n["id"] == "b").unwrap();
        assert_eq!((&outra["texto"], &outra["lugar"]), (&json!("só no app"), &json!("app")));
        assert_eq!((&outra["cor"], &outra["fixada"]), (&json!("rosa"), &json!(0)));
        // Sem identificador, ela não teria como ser achada depois.
        assert!(banco.criar_nota("", "x", Lugar::App, Cor::Rosa).is_err());
    }

    #[test]
    fn painel_e_postit_nao_apagam_o_que_o_outro_escreveu() {
        let pasta = Pasta::nova("dois-lados");
        let mut banco = pasta.abrir();
        let com_base = |novo: Value, base: Value| {
            let mut novo = registro(novo);
            novo.insert("base".into(), base);
            vec![novo]
        };
        let primeira = nota("leite", "tela", "amarelo");
        assert!(banco.salvar_notas(vec![registro(primeira.clone())]).unwrap().is_empty());
        // O post-it muda o texto e a cor; o painel, sem saber, escreve mais uma linha.
        assert_eq!(banco.escrever_nota("n", "leite", "comprar leite").unwrap(), "comprar leite");
        banco.mudar_postit("n", Lugar::Tela, Cor::Verde).unwrap();
        let do_painel = nota("leite\npão", "tela", "amarelo");
        assert_eq!(banco.salvar_notas(com_base(do_painel, primeira)).unwrap(), ["n"]);
        let lida = |banco: &Banco| banco.ler().unwrap()["notas"][0].clone();
        assert_eq!(
            (&lida(&banco)["texto"], &lida(&banco)["cor"]),
            (&json!("comprar leite\npão"), &json!("verde"))
        );
        // E o contrário: o post-it ainda não sabia do pão.
        assert_eq!(
            banco.escrever_nota("n", "comprar leite", "comprar leite e café").unwrap(),
            "comprar leite e café\npão"
        );
        // Sem ninguém no meio, vale o que o painel mandou.
        let base = lida(&banco);
        let sozinho = nota("só isto", "app", "verde");
        assert!(banco.salvar_notas(com_base(sozinho, base)).unwrap().is_empty());
        assert_eq!((&lida(&banco)["texto"], &lida(&banco)["lugar"]), (&json!("só isto"), &json!("app")));
        assert!(banco.salvar_notas(vec![registro(nota("x", "parede", "verde"))]).is_err());
    }

    fn compromisso(dia: &str, hora: Value, avisos: i64) -> Registro {
        registro(json!({ "id": "c", "texto": "dentista", "dia": dia, "hora": hora, "repetir": "nunca",
                         "avisos": avisos }))
    }

    #[test]
    fn compromisso_volta_igual_e_so_remarcar_esquece_o_que_ja_avisou() {
        let pasta = Pasta::nova("agenda");
        let mut banco = pasta.abrir();
        let salvo = compromisso("2026-12-31", "14:30".into(), 12);
        banco.salvar(Tipo::Compromissos, std::slice::from_ref(&salvo)).unwrap();
        let mut lido = banco.ler().unwrap()["compromissos"][0].as_object().unwrap().clone();
        assert!(lido.remove("alterado_em").is_some());
        assert_eq!(lido, salvo);

        let ate = |banco: &Banco| banco.compromissos().unwrap()[0].avisado_ate;
        // O que já tinha passado quando ele foi marcado não vira aviso.
        assert!(ate(&banco) > 0);
        let futuro = agora() + 1_000_000;
        banco.avisados(&[("c".into(), futuro)]).unwrap();
        banco.avisados(&[("c".into(), futuro - 5)]).unwrap();
        // Trocar só o nome não faz avisar de novo.
        let mut outro_nome = salvo.clone();
        outro_nome.insert("texto".into(), "dentista da Ana".into());
        banco.salvar(Tipo::Compromissos, &[outro_nome]).unwrap();
        assert_eq!((ate(&banco), banco.compromissos().unwrap()[0].hora), (futuro, Some(14 * 60 + 30)));
        banco.salvar(Tipo::Compromissos, &[compromisso("2027-01-02", Value::Null, 8)]).unwrap();
        assert!(ate(&banco) < futuro);
        // Anotado com o relógio adiantado, volta atrás.
        banco.avisados(&[("c".into(), 5)]).unwrap();
        assert_eq!(ate(&banco), 5);

        banco.apagar(Tipo::Compromissos, &["c".into()], true).unwrap();
        assert!(banco.compromissos().unwrap().is_empty());
    }

    #[test]
    fn compromisso_invalido_e_recusado() {
        let pasta = Pasta::nova("agenda-invalida");
        let mut banco = pasta.abrir();
        for ruim in [
            compromisso("amanhã", Value::Null, 8),
            compromisso("2026-12-31", "24:00".into(), 8),
            compromisso("2026-12-31", "9:30".into(), 8),
            compromisso("2026-12-31", Value::Null, 16),
        ] {
            assert!(banco.salvar(Tipo::Compromissos, &[ruim]).is_err());
        }
        // Passa no formato, mas não existe no calendário.
        banco.salvar(Tipo::Compromissos, &[compromisso("2026-02-31", Value::Null, 8)]).unwrap();
        assert!(banco.compromissos().unwrap().is_empty());
    }

    #[test]
    fn arquivo_estragado_vira_erro_e_nao_e_substituido() {
        let pasta = Pasta::nova("estragado");
        std::fs::create_dir_all(&pasta.0).unwrap();
        let lixo = "isto não é um banco de dados ".repeat(200);
        std::fs::write(pasta.arquivo(), &lixo).unwrap();
        let erro = Banco::abrir(&pasta.arquivo()).err().unwrap();
        assert_eq!(erro.to_string(), "o arquivo está estragado");
        assert_eq!(std::fs::read_to_string(pasta.arquivo()).unwrap(), lixo);
    }
}
