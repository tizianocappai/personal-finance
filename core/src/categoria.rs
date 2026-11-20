use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Errore;

/// Direzione di un Movimento. Una Categoria appartiene a un solo Tipo (ADR 0001).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Tipo {
    Entrata,
    Uscita,
}

impl Tipo {
    pub(crate) fn come_testo(self) -> &'static str {
        match self {
            Tipo::Entrata => "entrata",
            Tipo::Uscita => "uscita",
        }
    }
}

/// "Entrata" / "Uscita", per i messaggi all'utente.
impl std::fmt::Display for Tipo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Tipo::Entrata => "Entrata",
            Tipo::Uscita => "Uscita",
        })
    }
}

impl ToSql for Tipo {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.come_testo().into())
    }
}

impl FromSql for Tipo {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "entrata" => Ok(Tipo::Entrata),
            "uscita" => Ok(Tipo::Uscita),
            altro => Err(FromSqlError::Other(
                format!("tipo sconosciuto: {altro}").into(),
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Categoria {
    pub id: i64,
    pub nome: String,
    pub tipo: Tipo,
    pub archiviata: bool,
    /// Quanti Movimenti usano questa Categoria.
    pub movimenti: u32,
}

impl Categoria {
    fn da_riga(riga: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: riga.get("id")?,
            nome: riga.get("nome")?,
            tipo: riga.get("tipo")?,
            archiviata: riga.get("archiviata")?,
            movimenti: riga.get("movimenti")?,
        })
    }
}

/// Chiave di unicità del nome: spazi ai bordi rimossi, maiuscole ignorate.
pub(crate) fn chiave_nome(nome: &str) -> String {
    nome.trim().to_lowercase()
}

/// Colonne lette da [`Categoria::da_riga`], conteggio dei Movimenti compreso.
const SELEZIONA: &str = "SELECT c.id, c.nome, c.tipo, c.archiviata,
        (SELECT count(*) FROM movimento m WHERE m.categoria_id = c.id) AS movimenti
     FROM categoria c";

/// Quali Categorie elencare. Il valore di default (nessun Tipo, `solo_attive`
/// falso) le comprende tutte.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FiltroCategorie {
    /// Solo le Categorie di questo Tipo.
    pub tipo: Option<Tipo>,
    /// Solo le Categorie non archiviate (le scelte per un nuovo Movimento).
    pub solo_attive: bool,
}

pub(crate) fn elenca(
    conn: &Connection,
    filtro: &FiltroCategorie,
) -> Result<Vec<Categoria>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "{SELEZIONA} WHERE (?1 IS NULL OR c.tipo = ?1) AND (NOT ?2 OR NOT c.archiviata)
         ORDER BY c.tipo = 'uscita', c.nome_chiave, c.id"
    ))?;
    let categorie = stmt
        .query_map(params![filtro.tipo, filtro.solo_attive], Categoria::da_riga)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(categorie)
}

pub(crate) fn per_id(conn: &Connection, id: i64) -> Result<Categoria, Errore> {
    conn.query_row(
        &format!("{SELEZIONA} WHERE c.id = ?1"),
        [id],
        Categoria::da_riga,
    )
    .optional()?
    .ok_or(Errore::CategoriaNonTrovata)
}

/// Nome ripulito, se non è vuoto e non è già usato da un'altra Categoria dello
/// stesso Tipo (`escludi`: la Categoria che si sta rinominando).
fn valida_nome<'a>(
    conn: &Connection,
    nome: &'a str,
    tipo: Tipo,
    escludi: Option<i64>,
) -> Result<&'a str, Errore> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err(Errore::NomeVuoto);
    }
    let omonima: Option<(String, bool)> = conn
        .query_row(
            "SELECT nome, archiviata FROM categoria
             WHERE tipo = ?1 AND nome_chiave = ?2 AND id IS NOT ?3",
            params![tipo, chiave_nome(nome), escludi],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    match omonima {
        None => Ok(nome),
        Some((nome, false)) => Err(Errore::NomeCategoriaDuplicato { tipo, nome }),
        Some((nome, true)) => Err(Errore::NomeCategoriaDuplicatoArchiviata { tipo, nome }),
    }
}

pub(crate) fn crea(conn: &mut Connection, nome: &str, tipo: Tipo) -> Result<Categoria, Errore> {
    inserisci(conn, nome, tipo, false)
}

/// Ricrea una Categoria eliminata (era senza Movimenti) con nome, Tipo e archiviazione.
pub(crate) fn annulla_eliminazione(
    conn: &mut Connection,
    eliminata: &Categoria,
) -> Result<Categoria, Errore> {
    inserisci(conn, &eliminata.nome, eliminata.tipo, eliminata.archiviata)
}

/// Inserisce una Categoria in un'unica transazione, validandone il nome.
fn inserisci(
    conn: &mut Connection,
    nome: &str,
    tipo: Tipo,
    archiviata: bool,
) -> Result<Categoria, Errore> {
    let tx = conn.transaction()?;
    let nome = valida_nome(&tx, nome, tipo, None)?;
    tx.execute(
        "INSERT INTO categoria (nome, nome_chiave, tipo, archiviata) VALUES (?1, ?2, ?3, ?4)",
        params![nome, chiave_nome(nome), tipo, archiviata],
    )?;
    let creata = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(creata)
}

pub(crate) fn rinomina(conn: &mut Connection, id: i64, nome: &str) -> Result<Categoria, Errore> {
    let tx = conn.transaction()?;
    let tipo = per_id(&tx, id)?.tipo;
    let nome = valida_nome(&tx, nome, tipo, Some(id))?;
    tx.execute(
        "UPDATE categoria SET nome = ?1, nome_chiave = ?2 WHERE id = ?3",
        params![nome, chiave_nome(nome), id],
    )?;
    let rinominata = per_id(&tx, id)?;
    tx.commit()?;
    Ok(rinominata)
}

/// Archivia (`true`) o riattiva (`false`) una Categoria. Idempotente.
pub(crate) fn imposta_archiviata(
    conn: &Connection,
    id: i64,
    archiviata: bool,
) -> Result<Categoria, Errore> {
    if conn.execute(
        "UPDATE categoria SET archiviata = ?1 WHERE id = ?2",
        params![archiviata, id],
    )? == 0
    {
        return Err(Errore::CategoriaNonTrovata);
    }
    per_id(conn, id)
}

/// Elimina una Categoria senza Movimenti e la restituisce com'era.
pub(crate) fn elimina(conn: &mut Connection, id: i64) -> Result<Categoria, Errore> {
    let tx = conn.transaction()?;
    let categoria = per_id(&tx, id)?;
    if categoria.movimenti > 0 {
        return Err(Errore::CategoriaInUso {
            nome: categoria.nome,
            movimenti: categoria.movimenti,
        });
    }
    tx.execute("DELETE FROM categoria WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(categoria)
}

/// Sposta tutti i Movimenti di `da` su `a`, in un'unica transazione.
/// `a` dev'essere attiva e dello stesso Tipo; `da` può essere archiviata.
/// Restituisce quanti Movimenti sono stati spostati.
pub(crate) fn riassegna_movimenti(conn: &mut Connection, da: i64, a: i64) -> Result<u32, Errore> {
    let tx = conn.transaction()?;
    let origine = per_id(&tx, da)?;
    let destinazione = per_id(&tx, a)?;
    if destinazione.tipo != origine.tipo {
        return Err(Errore::CategoriaDiAltroTipo {
            nome: destinazione.nome,
            tipo: destinazione.tipo,
        });
    }
    if destinazione.archiviata {
        return Err(Errore::CategoriaArchiviata);
    }
    let spostati = tx.execute(
        "UPDATE movimento SET categoria_id = ?1 WHERE categoria_id = ?2",
        params![a, da],
    )?;
    tx.commit()?;
    Ok(spostati as u32)
}
