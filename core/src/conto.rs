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

/// Nome ripulito, se non è vuoto e non è già usato da un altro Conto
/// (`escludi`: il Conto che si sta rinominando).
fn valida_nome<'a>(
    conn: &Connection,
    nome: &'a str,
    escludi: Option<i64>,
) -> Result<&'a str, Errore> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err(Errore::NomeVuoto);
    }
    let omonimo: Option<(String, bool)> = conn
        .query_row(
            "SELECT nome, archiviato FROM conto WHERE nome_chiave = ?1 AND id IS NOT ?2",
            params![chiave_nome(nome), escludi],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    match omonimo {
        None => Ok(nome),
        Some((nome, false)) => Err(Errore::NomeContoDuplicato { nome }),
        Some((nome, true)) => Err(Errore::NomeContoDuplicatoArchiviato { nome }),
    }
}

/// Crea un Conto attivo, in un'unica transazione.
pub(crate) fn crea(conn: &mut Connection, nome: &str) -> Result<Conto, Errore> {
    let tx = conn.transaction()?;
    let nome = valida_nome(&tx, nome, None)?;
    tx.execute(
        "INSERT INTO conto (nome, nome_chiave) VALUES (?1, ?2)",
        params![nome, chiave_nome(nome)],
    )?;
    let creato = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(creato)
}

pub(crate) fn rinomina(conn: &mut Connection, id: i64, nome: &str) -> Result<Conto, Errore> {
    let tx = conn.transaction()?;
    per_id(&tx, id)?;
    let nome = valida_nome(&tx, nome, Some(id))?;
    tx.execute(
        "UPDATE conto SET nome = ?1, nome_chiave = ?2 WHERE id = ?3",
        params![nome, chiave_nome(nome), id],
    )?;
    let rinominato = per_id(&tx, id)?;
    tx.commit()?;
    Ok(rinominato)
}

/// Elimina un Conto senza Movimenti e lo restituisce com'era.
pub(crate) fn elimina(conn: &mut Connection, id: i64) -> Result<Conto, Errore> {
    let tx = conn.transaction()?;
    let conto = per_id(&tx, id)?;
    if conto.movimenti > 0 {
        return Err(Errore::ContoInUso {
            nome: conto.nome,
            movimenti: conto.movimenti,
        });
    }
    tx.execute("DELETE FROM conto WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(conto)
}

/// Ricrea un Conto eliminato (era senza Movimenti) con nome e archiviazione,
/// e con il suo id se nessun Conto nuovo l'ha preso nel frattempo.
pub(crate) fn annulla_eliminazione(
    conn: &mut Connection,
    eliminato: &Conto,
) -> Result<Conto, Errore> {
    let tx = conn.transaction()?;
    let nome = valida_nome(&tx, &eliminato.nome, None)?;
    // Con `id` NULL SQLite ne assegna uno nuovo.
    tx.execute(
        "INSERT INTO conto (id, nome, nome_chiave, archiviato)
         VALUES ((SELECT ?1 WHERE NOT EXISTS (SELECT 1 FROM conto WHERE id = ?1)), ?2, ?3, ?4)",
        params![eliminato.id, nome, chiave_nome(nome), eliminato.archiviato],
    )?;
    let ricreato = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(ricreato)
}

/// Archivia (`true`) o riattiva (`false`) un Conto. Idempotente.
pub(crate) fn imposta_archiviato(
    conn: &Connection,
    id: i64,
    archiviato: bool,
) -> Result<Conto, Errore> {
    if conn.execute(
        "UPDATE conto SET archiviato = ?1 WHERE id = ?2",
        params![archiviato, id],
    )? == 0
    {
        return Err(Errore::ContoNonTrovato);
    }
    per_id(conn, id)
}

/// Sposta tutti i Movimenti del Conto `da` sul Conto `a` (`None`: «Nessun
/// conto»), in un'unica transazione. Restituisce quanti ne ha spostati.
pub(crate) fn riassegna_movimenti(
    conn: &mut Connection,
    da: i64,
    a: Option<i64>,
) -> Result<u32, Errore> {
    let tx = conn.transaction()?;
    per_id(&tx, da)?;
    if let Some(a) = a {
        if a == da {
            return Err(Errore::RiassegnazioneVersoStessoConto);
        }
        if per_id(&tx, a)?.archiviato {
            return Err(Errore::ContoArchiviato);
        }
    }
    let spostati = tx.execute(
        "UPDATE movimento SET conto_id = ?1 WHERE conto_id = ?2",
        params![a, da],
    )?;
    tx.commit()?;
    Ok(spostati as u32)
}
