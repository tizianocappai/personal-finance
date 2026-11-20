use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Errore;
use crate::categoria::chiave_nome;
use crate::categoria_patrimoniale;

/// Una singola cosa posseduta o dovuta, in una Categoria patrimoniale (vedi
/// `GLOSSARY.md`). È un'Attività o una Passività secondo la sua Categoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VocePatrimoniale {
    pub id: i64,
    pub nome: String,
    pub categoria_id: i64,
    /// Voce chiusa: non esiste più, ma resta negli anni dal suo primo al suo
    /// ultimo Valore.
    pub chiusa: bool,
}

impl VocePatrimoniale {
    fn da_riga(riga: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: riga.get("id")?,
            nome: riga.get("nome")?,
            categoria_id: riga.get("categoria_id")?,
            chiusa: riga.get("chiusa")?,
        })
    }
}

pub(crate) fn per_id(conn: &Connection, id: i64) -> Result<VocePatrimoniale, Errore> {
    conn.query_row(
        "SELECT id, nome, categoria_id, chiusa FROM voce_patrimoniale WHERE id = ?1",
        [id],
        VocePatrimoniale::da_riga,
    )
    .optional()?
    .ok_or(Errore::VocePatrimonialeNonTrovata)
}

/// Nome ripulito, se non è vuoto e non è già usato da un'altra Voce, chiuse
/// comprese (`escludi`: quella che si sta rinominando).
fn valida_nome<'a>(
    conn: &Connection,
    nome: &'a str,
    escludi: Option<i64>,
) -> Result<&'a str, Errore> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err(Errore::NomeVuoto);
    }
    let omonima: Option<(String, bool)> = conn
        .query_row(
            "SELECT nome, chiusa FROM voce_patrimoniale WHERE nome_chiave = ?1 AND id IS NOT ?2",
            params![chiave_nome(nome), escludi],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    match omonima {
        None => Ok(nome),
        Some((nome, false)) => Err(Errore::NomeVocePatrimonialeDuplicato { nome }),
        Some((nome, true)) => Err(Errore::NomeVocePatrimonialeDuplicatoChiusa { nome }),
    }
}

/// Crea una Voce aperta nella Categoria patrimoniale indicata, in un'unica
/// transazione.
pub(crate) fn crea(
    conn: &mut Connection,
    nome: &str,
    categoria_id: i64,
) -> Result<VocePatrimoniale, Errore> {
    let tx = conn.transaction()?;
    if categoria_patrimoniale::per_id(&tx, categoria_id)?.archiviata {
        return Err(Errore::CategoriaPatrimonialeArchiviata);
    }
    let nome = valida_nome(&tx, nome, None)?;
    tx.execute(
        "INSERT INTO voce_patrimoniale (nome, nome_chiave, categoria_id) VALUES (?1, ?2, ?3)",
        params![nome, chiave_nome(nome), categoria_id],
    )?;
    let creata = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(creata)
}

/// Cambia il nome; la Categoria patrimoniale resta la stessa.
pub(crate) fn rinomina(
    conn: &mut Connection,
    id: i64,
    nome: &str,
) -> Result<VocePatrimoniale, Errore> {
    let tx = conn.transaction()?;
    per_id(&tx, id)?;
    let nome = valida_nome(&tx, nome, Some(id))?;
    tx.execute(
        "UPDATE voce_patrimoniale SET nome = ?1, nome_chiave = ?2 WHERE id = ?3",
        params![nome, chiave_nome(nome), id],
    )?;
    let rinominata = per_id(&tx, id)?;
    tx.commit()?;
    Ok(rinominata)
}

/// Chiude (`true`) o riapre (`false`) una Voce. Idempotente. La chiusura è
/// solo uno stato, non una data: la Voce continua ad accettare Valori. Una
/// Categoria patrimoniale archiviata ha solo Voci chiuse, quindi lì non si
/// riapre.
pub(crate) fn imposta_chiusa(
    conn: &mut Connection,
    id: i64,
    chiusa: bool,
) -> Result<VocePatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let voce = per_id(&tx, id)?;
    if !chiusa {
        let categoria = categoria_patrimoniale::per_id(&tx, voce.categoria_id)?;
        if categoria.archiviata {
            return Err(Errore::RiaperturaVoceInCategoriaArchiviata {
                categoria: categoria.nome,
            });
        }
    }
    tx.execute(
        "UPDATE voce_patrimoniale SET chiusa = ?1 WHERE id = ?2",
        params![chiusa, id],
    )?;
    let aggiornata = per_id(&tx, id)?;
    tx.commit()?;
    Ok(aggiornata)
}

/// Porta la Voce in un'altra Categoria patrimoniale attiva dello stesso lato:
/// cambiare lato ribalterebbe il segno di tutta la sua storia.
pub(crate) fn sposta(
    conn: &mut Connection,
    id: i64,
    categoria_id: i64,
) -> Result<VocePatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let voce = per_id(&tx, id)?;
    let attuale = categoria_patrimoniale::per_id(&tx, voce.categoria_id)?;
    let destinazione = categoria_patrimoniale::per_id(&tx, categoria_id)?;
    if destinazione.lato != attuale.lato {
        return Err(Errore::SpostamentoVoceAltroLato {
            categoria: destinazione.nome,
            lato: destinazione.lato,
        });
    }
    if destinazione.archiviata {
        return Err(Errore::CategoriaPatrimonialeArchiviata);
    }
    tx.execute(
        "UPDATE voce_patrimoniale SET categoria_id = ?1 WHERE id = ?2",
        params![categoria_id, id],
    )?;
    let spostata = per_id(&tx, id)?;
    tx.commit()?;
    Ok(spostata)
}

/// Elimina una Voce senza Valori e la restituisce com'era. Una Voce con
/// Valori non si elimina: si chiude, così la storia del Patrimonio resta.
pub(crate) fn elimina(conn: &mut Connection, id: i64) -> Result<VocePatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let voce = per_id(&tx, id)?;
    let valori: u32 = tx.query_row(
        "SELECT count(*) FROM valore WHERE voce_id = ?1",
        [id],
        |r| r.get(0),
    )?;
    if valori > 0 {
        return Err(Errore::VocePatrimonialeConValori {
            nome: voce.nome,
            valori,
        });
    }
    tx.execute("DELETE FROM voce_patrimoniale WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(voce)
}

/// Ricrea una Voce eliminata con nome, Categoria patrimoniale e chiusura, e
/// con il suo id se nessuna Voce nuova l'ha preso nel frattempo. Una Voce
/// aperta non torna in una Categoria patrimoniale archiviata nel frattempo.
pub(crate) fn annulla_eliminazione(
    conn: &mut Connection,
    eliminata: &VocePatrimoniale,
) -> Result<VocePatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let categoria = categoria_patrimoniale::per_id(&tx, eliminata.categoria_id)?;
    if categoria.archiviata && !eliminata.chiusa {
        return Err(Errore::CategoriaPatrimonialeArchiviata);
    }
    let nome = valida_nome(&tx, &eliminata.nome, None)?;
    // Con `id` NULL SQLite ne assegna uno nuovo.
    tx.execute(
        "INSERT INTO voce_patrimoniale (id, nome, nome_chiave, categoria_id, chiusa)
         VALUES ((SELECT ?1 WHERE NOT EXISTS (SELECT 1 FROM voce_patrimoniale WHERE id = ?1)),
                 ?2, ?3, ?4, ?5)",
        params![
            eliminata.id,
            nome,
            chiave_nome(nome),
            eliminata.categoria_id,
            eliminata.chiusa
        ],
    )?;
    let ricreata = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(ricreata)
}
