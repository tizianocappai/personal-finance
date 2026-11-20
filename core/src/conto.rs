use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Errore;
use crate::categoria::chiave_nome;

/// Da dove esce o dove arriva il denaro di un Movimento (vedi `GLOSSARY.md`).
/// Vale per entrambi i Tipi e non ha saldo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Conto {
    pub id: i64,
    pub nome: String,
    pub archiviato: bool,
    /// Quanti Movimenti usano questo Conto.
    pub movimenti: u32,
}

impl Conto {
    fn da_riga(riga: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: riga.get("id")?,
            nome: riga.get("nome")?,
            archiviato: riga.get("archiviato")?,
            movimenti: riga.get("movimenti")?,
        })
    }
}

/// Colonne lette da [`Conto::da_riga`], conteggio dei Movimenti compreso.
const SELEZIONA: &str = "SELECT c.id, c.nome, c.archiviato,
        (SELECT count(*) FROM movimento m WHERE m.conto_id = c.id) AS movimenti
     FROM conto c";

/// Tutti i Conti: prima gli attivi, poi gli archiviati, ognuno per nome.
pub(crate) fn elenca(conn: &Connection) -> Result<Vec<Conto>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "{SELEZIONA} ORDER BY c.archiviato, c.nome_chiave, c.id"
    ))?;
    let conti = stmt
        .query_map([], Conto::da_riga)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(conti)
}

pub(crate) fn per_id(conn: &Connection, id: i64) -> Result<Conto, Errore> {
    conn.query_row(
        &format!("{SELEZIONA} WHERE c.id = ?1"),
        [id],
        Conto::da_riga,
    )
    .optional()?
    .ok_or(Errore::ContoNonTrovato)
}

/// Nome ripulito, se non è vuoto e non è già usato da un altro Conto.
fn valida_nome<'a>(conn: &Connection, nome: &'a str) -> Result<&'a str, Errore> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err(Errore::NomeVuoto);
    }
    let omonimo: Option<String> = conn
        .query_row(
            "SELECT nome FROM conto WHERE nome_chiave = ?1",
            [chiave_nome(nome)],
            |r| r.get(0),
        )
        .optional()?;
    match omonimo {
        None => Ok(nome),
        Some(nome) => Err(Errore::NomeContoDuplicato { nome }),
    }
}

/// Crea un Conto attivo, in un'unica transazione.
pub(crate) fn crea(conn: &mut Connection, nome: &str) -> Result<Conto, Errore> {
    let tx = conn.transaction()?;
    let nome = valida_nome(&tx, nome)?;
    tx.execute(
        "INSERT INTO conto (nome, nome_chiave) VALUES (?1, ?2)",
        params![nome, chiave_nome(nome)],
    )?;
    let creato = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(creato)
}
