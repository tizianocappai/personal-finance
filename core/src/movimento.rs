use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Errore, Importo, Tipo};

/// Una registrazione di denaro che entra o esce (vedi `GLOSSARY.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Movimento {
    pub id: i64,
    /// Giorno, senza ora, nel formato `AAAA-MM-GG`.
    pub data: String,
    pub tipo: Tipo,
    pub categoria_id: i64,
    pub importo: Importo,
    pub descrizione: Option<String>,
}

/// Dati di un nuovo Movimento così come arrivano dal form: l'importo è il testo
/// digitato dall'utente, interpretato da [`Importo::da_testo`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NuovoMovimento {
    /// Giorno nel formato `AAAA-MM-GG`.
    pub data: String,
    pub tipo: Tipo,
    pub categoria_id: i64,
    pub importo: String,
    pub descrizione: Option<String>,
}

impl Movimento {
    fn da_riga(riga: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: riga.get("id")?,
            data: riga.get("data")?,
            tipo: riga.get("tipo")?,
            categoria_id: riga.get("categoria_id")?,
            importo: Importo::da_centesimi(riga.get("importo_centesimi")?),
            descrizione: riga.get("descrizione")?,
        })
    }
}

const COLONNE: &str = "id, data, tipo, categoria_id, importo_centesimi, descrizione";

/// Lunghezza massima della descrizione, in caratteri.
const MAX_DESCRIZIONE: usize = 200;

pub(crate) fn crea(conn: &mut Connection, nuovo: NuovoMovimento) -> Result<Movimento, Errore> {
    valida_data(&nuovo.data)?;
    let tx = conn.transaction()?;
    verifica_categoria(&tx, nuovo.categoria_id, nuovo.tipo)?;
    let importo = Importo::da_testo(&nuovo.importo)?;
    let descrizione = normalizza_descrizione(nuovo.descrizione.as_deref())?;
    let movimento = tx.query_row(
        &format!(
            "INSERT INTO movimento (data, tipo, categoria_id, importo_centesimi, descrizione)
             VALUES (?1, ?2, ?3, ?4, ?5) RETURNING {COLONNE}"
        ),
        params![
            nuovo.data,
            nuovo.tipo,
            nuovo.categoria_id,
            importo.centesimi(),
            descrizione
        ],
        Movimento::da_riga,
    )?;
    tx.commit()?;
    Ok(movimento)
}

/// Un giorno reale nel formato `AAAA-MM-GG`.
fn valida_data(data: &str) -> Result<(), Errore> {
    let parti: Vec<&str> = data.split('-').collect();
    let [anno, mese, giorno] = parti.as_slice() else {
        return Err(Errore::DataNonValida);
    };
    let numero = |testo: &str, cifre: usize| -> Option<u32> {
        (testo.len() == cifre && testo.bytes().all(|b| b.is_ascii_digit()))
            .then(|| testo.parse().ok())
            .flatten()
    };
    let (Some(anno), Some(mese), Some(giorno)) =
        (numero(anno, 4), numero(mese, 2), numero(giorno, 2))
    else {
        return Err(Errore::DataNonValida);
    };
    let bisestile = (anno % 4 == 0 && anno % 100 != 0) || anno % 400 == 0;
    let giorni_del_mese = match mese {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bisestile => 29,
        2 => 28,
        _ => return Err(Errore::DataNonValida),
    };
    if (1..=giorni_del_mese).contains(&giorno) {
        Ok(())
    } else {
        Err(Errore::DataNonValida)
    }
}

/// La Categoria deve esistere, essere attiva ed essere del Tipo del Movimento.
fn verifica_categoria(conn: &Connection, categoria_id: i64, tipo: Tipo) -> Result<(), Errore> {
    let categoria = conn
        .query_row(
            "SELECT nome, tipo, archiviata FROM categoria WHERE id = ?1",
            [categoria_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Tipo>(1)?,
                    r.get::<_, bool>(2)?,
                ))
            },
        )
        .optional()?;
    match categoria {
        None => Err(Errore::CategoriaInesistente),
        Some((nome, tipo_categoria, _)) if tipo_categoria != tipo => {
            Err(Errore::CategoriaDiAltroTipo {
                nome,
                tipo: tipo_categoria,
            })
        }
        Some((_, _, true)) => Err(Errore::CategoriaArchiviata),
        Some(_) => Ok(()),
    }
}

/// Spazi ai bordi rimossi; vuota diventa assente; una sola riga, max 200 caratteri.
fn normalizza_descrizione(descrizione: Option<&str>) -> Result<Option<String>, Errore> {
    let Some(testo) = descrizione.map(str::trim).filter(|t| !t.is_empty()) else {
        return Ok(None);
    };
    if testo.contains(['\n', '\r']) {
        return Err(Errore::DescrizioneSuPiuRighe);
    }
    let lunghezza = testo.chars().count();
    if lunghezza > MAX_DESCRIZIONE {
        return Err(Errore::DescrizioneTroppoLunga { lunghezza });
    }
    Ok(Some(testo.to_owned()))
}

/// Dal più recente; a parità di data, dall'ultimo inserito.
pub(crate) fn elenca(conn: &Connection) -> Result<Vec<Movimento>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLONNE} FROM movimento ORDER BY data DESC, id DESC"
    ))?;
    let movimenti = stmt
        .query_map([], Movimento::da_riga)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(movimenti)
}
