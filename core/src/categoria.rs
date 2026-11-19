use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use rusqlite::{Connection, Row};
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
}

impl Categoria {
    fn da_riga(riga: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: riga.get("id")?,
            nome: riga.get("nome")?,
            tipo: riga.get("tipo")?,
            archiviata: riga.get("archiviata")?,
        })
    }
}

/// Chiave di unicità del nome: spazi ai bordi rimossi, maiuscole ignorate.
pub(crate) fn chiave_nome(nome: &str) -> String {
    nome.trim().to_lowercase()
}

pub(crate) fn elenca(conn: &Connection) -> Result<Vec<Categoria>, Errore> {
    let mut stmt = conn.prepare(
        "SELECT id, nome, tipo, archiviata FROM categoria
         ORDER BY tipo = 'uscita', nome_chiave, id",
    )?;
    let categorie = stmt
        .query_map([], Categoria::da_riga)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(categorie)
}
