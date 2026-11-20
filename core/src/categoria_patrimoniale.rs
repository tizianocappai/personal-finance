use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Errore;
use crate::categoria::chiave_nome;

/// Parte del Patrimonio a cui appartiene una Categoria patrimoniale (vedi
/// `GLOSSARY.md`). Non cambia dopo la creazione, come il [`crate::Tipo`] di
/// una Categoria (ADR 0001).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Lato {
    Attivita,
    Passivita,
}

impl Lato {
    pub(crate) fn come_testo(self) -> &'static str {
        match self {
            Lato::Attivita => "attivita",
            Lato::Passivita => "passivita",
        }
    }
}

impl ToSql for Lato {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.come_testo().into())
    }
}

impl FromSql for Lato {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "attivita" => Ok(Lato::Attivita),
            "passivita" => Ok(Lato::Passivita),
            altro => Err(FromSqlError::Other(
                format!("lato sconosciuto: {altro}").into(),
            )),
        }
    }
}

/// Etichetta che raggruppa le Voci patrimoniali; distinta dalle Categorie dei
/// Movimenti.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CategoriaPatrimoniale {
    pub id: i64,
    pub nome: String,
    pub lato: Lato,
    pub archiviata: bool,
    /// Quante Voci patrimoniali, chiuse comprese, appartengono a questa Categoria.
    pub voci: u32,
}

impl CategoriaPatrimoniale {
    fn da_riga(riga: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: riga.get("id")?,
            nome: riga.get("nome")?,
            lato: riga.get("lato")?,
            archiviata: riga.get("archiviata")?,
            voci: riga.get("voci")?,
        })
    }
}

/// Colonne lette da [`CategoriaPatrimoniale::da_riga`], conteggio delle Voci compreso.
const SELEZIONA: &str = "SELECT c.id, c.nome, c.lato, c.archiviata,
        (SELECT count(*) FROM voce_patrimoniale v WHERE v.categoria_id = c.id) AS voci
     FROM categoria_patrimoniale c";

/// Tutte le Categorie patrimoniali: prima le Attività, poi le Passività,
/// ognuna per nome.
pub(crate) fn elenca(conn: &Connection) -> Result<Vec<CategoriaPatrimoniale>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "{SELEZIONA} ORDER BY c.lato = 'passivita', c.nome_chiave, c.id"
    ))?;
    let categorie = stmt
        .query_map([], CategoriaPatrimoniale::da_riga)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(categorie)
}

pub(crate) fn per_id(conn: &Connection, id: i64) -> Result<CategoriaPatrimoniale, Errore> {
    conn.query_row(
        &format!("{SELEZIONA} WHERE c.id = ?1"),
        [id],
        CategoriaPatrimoniale::da_riga,
    )
    .optional()?
    .ok_or(Errore::CategoriaPatrimonialeNonTrovata)
}

/// Nome ripulito, se non è vuoto e non è già usato da un'altra Categoria
/// patrimoniale di qualunque lato (`escludi`: quella che si sta rinominando).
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
            "SELECT nome, archiviata FROM categoria_patrimoniale
             WHERE nome_chiave = ?1 AND id IS NOT ?2",
            params![chiave_nome(nome), escludi],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    match omonima {
        None => Ok(nome),
        Some((nome, false)) => Err(Errore::NomeCategoriaPatrimonialeDuplicato { nome }),
        Some((nome, true)) => Err(Errore::NomeCategoriaPatrimonialeDuplicatoArchiviata { nome }),
    }
}

/// Crea una Categoria patrimoniale attiva, in un'unica transazione.
pub(crate) fn crea(
    conn: &mut Connection,
    nome: &str,
    lato: Lato,
) -> Result<CategoriaPatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let nome = valida_nome(&tx, nome, None)?;
    tx.execute(
        "INSERT INTO categoria_patrimoniale (nome, nome_chiave, lato) VALUES (?1, ?2, ?3)",
        params![nome, chiave_nome(nome), lato],
    )?;
    let creata = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(creata)
}

/// Cambia il nome; il lato resta quello della creazione.
pub(crate) fn rinomina(
    conn: &mut Connection,
    id: i64,
    nome: &str,
) -> Result<CategoriaPatrimoniale, Errore> {
    let tx = conn.transaction()?;
    per_id(&tx, id)?;
    let nome = valida_nome(&tx, nome, Some(id))?;
    tx.execute(
        "UPDATE categoria_patrimoniale SET nome = ?1, nome_chiave = ?2 WHERE id = ?3",
        params![nome, chiave_nome(nome), id],
    )?;
    let rinominata = per_id(&tx, id)?;
    tx.commit()?;
    Ok(rinominata)
}

/// Archivia (`true`) o riattiva (`false`) una Categoria patrimoniale. Idempotente.
/// Si archivia solo quando tutte le sue Voci sono chiuse.
pub(crate) fn imposta_archiviata(
    conn: &mut Connection,
    id: i64,
    archiviata: bool,
) -> Result<CategoriaPatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let categoria = per_id(&tx, id)?;
    if archiviata {
        let voci_aperte: u32 = tx.query_row(
            "SELECT count(*) FROM voce_patrimoniale WHERE categoria_id = ?1 AND NOT chiusa",
            [id],
            |r| r.get(0),
        )?;
        if voci_aperte > 0 {
            return Err(Errore::CategoriaPatrimonialeConVociAperte {
                nome: categoria.nome,
                voci_aperte,
            });
        }
    }
    tx.execute(
        "UPDATE categoria_patrimoniale SET archiviata = ?1 WHERE id = ?2",
        params![archiviata, id],
    )?;
    let aggiornata = per_id(&tx, id)?;
    tx.commit()?;
    Ok(aggiornata)
}

/// Elimina una Categoria patrimoniale senza Voci e la restituisce com'era.
pub(crate) fn elimina(conn: &mut Connection, id: i64) -> Result<CategoriaPatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let categoria = per_id(&tx, id)?;
    if categoria.voci > 0 {
        return Err(Errore::CategoriaPatrimonialeInUso {
            nome: categoria.nome,
            voci: categoria.voci,
        });
    }
    tx.execute("DELETE FROM categoria_patrimoniale WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(categoria)
}

/// Ricrea una Categoria patrimoniale eliminata con nome, lato e archiviazione,
/// e con il suo id se nessuna Categoria patrimoniale nuova l'ha preso nel frattempo.
pub(crate) fn annulla_eliminazione(
    conn: &mut Connection,
    eliminata: &CategoriaPatrimoniale,
) -> Result<CategoriaPatrimoniale, Errore> {
    let tx = conn.transaction()?;
    let nome = valida_nome(&tx, &eliminata.nome, None)?;
    // Con `id` NULL SQLite ne assegna uno nuovo.
    tx.execute(
        "INSERT INTO categoria_patrimoniale (id, nome, nome_chiave, lato, archiviata)
         VALUES ((SELECT ?1 WHERE NOT EXISTS (SELECT 1 FROM categoria_patrimoniale WHERE id = ?1)),
                 ?2, ?3, ?4, ?5)",
        params![
            eliminata.id,
            nome,
            chiave_nome(nome),
            eliminata.lato,
            eliminata.archiviata
        ],
    )?;
    let ricreata = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(ricreata)
}
