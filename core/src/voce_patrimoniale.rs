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
    /// Voce chiusa: non esiste più, ma resta negli anni in cui ha Valori.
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
/// comprese.
fn valida_nome<'a>(conn: &Connection, nome: &'a str) -> Result<&'a str, Errore> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err(Errore::NomeVuoto);
    }
    let omonima: Option<String> = conn
        .query_row(
            "SELECT nome FROM voce_patrimoniale WHERE nome_chiave = ?1",
            [chiave_nome(nome)],
            |r| r.get(0),
        )
        .optional()?;
    match omonima {
        None => Ok(nome),
        Some(nome) => Err(Errore::NomeVocePatrimonialeDuplicato { nome }),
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
    let nome = valida_nome(&tx, nome)?;
    tx.execute(
        "INSERT INTO voce_patrimoniale (nome, nome_chiave, categoria_id) VALUES (?1, ?2, ?3)",
        params![nome, chiave_nome(nome), categoria_id],
    )?;
    let creata = per_id(&tx, tx.last_insert_rowid())?;
    tx.commit()?;
    Ok(creata)
}
