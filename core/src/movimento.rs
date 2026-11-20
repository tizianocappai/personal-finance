use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Errore, Importo, Tipo, categoria, conto};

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
    /// Il Conto, se indicato (`None`: «Nessun conto»).
    pub conto_id: Option<i64>,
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
    /// Conto attivo, oppure `None` per «Nessun conto».
    pub conto_id: Option<i64>,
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
            conto_id: riga.get("conto_id")?,
            importo: Importo::da_centesimi(riga.get("importo_centesimi")?),
            descrizione: riga.get("descrizione")?,
        })
    }
}

const COLONNE: &str = "id, data, tipo, categoria_id, conto_id, importo_centesimi, descrizione";

/// Lunghezza massima della descrizione, in caratteri.
const MAX_DESCRIZIONE: usize = 200;

/// Campi di un Movimento già validati, pronti per la scrittura.
struct CampiValidi {
    importo: Importo,
    descrizione: Option<String>,
}

/// Categoria e Conto già assegnati a un Movimento in modifica: restano validi
/// anche se nel frattempo sono stati archiviati.
struct GiaAssegnati {
    categoria_id: i64,
    conto_id: Option<i64>,
}

/// Stesse regole per creazione e modifica: data reale, Categoria esistente,
/// attiva e del Tipo del Movimento, Conto (se c'è) esistente e attivo, importo
/// e descrizione validi. In modifica `gia_assegnati` ammette Categoria e Conto
/// archiviati che il Movimento aveva già.
fn valida(
    conn: &Connection,
    nuovo: &NuovoMovimento,
    gia_assegnati: Option<&GiaAssegnati>,
) -> Result<CampiValidi, Errore> {
    valida_data(&nuovo.data)?;
    verifica_categoria(
        conn,
        nuovo.categoria_id,
        nuovo.tipo,
        gia_assegnati.map(|g| g.categoria_id),
    )?;
    if let Some(conto_id) = nuovo.conto_id {
        verifica_conto(conn, conto_id, gia_assegnati.and_then(|g| g.conto_id))?;
    }
    Ok(CampiValidi {
        importo: Importo::da_testo(&nuovo.importo)?,
        descrizione: normalizza_descrizione(nuovo.descrizione.as_deref())?,
    })
}

pub(crate) fn crea(conn: &mut Connection, nuovo: NuovoMovimento) -> Result<Movimento, Errore> {
    let tx = conn.transaction()?;
    let campi = valida(&tx, &nuovo, None)?;
    let movimento = tx.query_row(
        &format!(
            "INSERT INTO movimento (data, tipo, categoria_id, conto_id, importo_centesimi, descrizione)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING {COLONNE}"
        ),
        params![
            nuovo.data,
            nuovo.tipo,
            nuovo.categoria_id,
            nuovo.conto_id,
            campi.importo.centesimi(),
            campi.descrizione
        ],
        Movimento::da_riga,
    )?;
    tx.commit()?;
    Ok(movimento)
}

/// Sostituisce tutti i campi del Movimento `id`, con le regole della creazione.
pub(crate) fn modifica(
    conn: &mut Connection,
    id: i64,
    modificato: NuovoMovimento,
) -> Result<Movimento, Errore> {
    let tx = conn.transaction()?;
    let gia_assegnati = tx
        .query_row(
            "SELECT categoria_id, conto_id FROM movimento WHERE id = ?1",
            [id],
            |riga| {
                Ok(GiaAssegnati {
                    categoria_id: riga.get(0)?,
                    conto_id: riga.get(1)?,
                })
            },
        )
        .optional()?
        .ok_or(Errore::MovimentoNonTrovato)?;
    let campi = valida(&tx, &modificato, Some(&gia_assegnati))?;
    let movimento = tx
        .query_row(
            &format!(
                "UPDATE movimento
                 SET data = ?2, tipo = ?3, categoria_id = ?4, conto_id = ?5,
                     importo_centesimi = ?6, descrizione = ?7
                 WHERE id = ?1 RETURNING {COLONNE}"
            ),
            params![
                id,
                modificato.data,
                modificato.tipo,
                modificato.categoria_id,
                modificato.conto_id,
                campi.importo.centesimi(),
                campi.descrizione
            ],
            Movimento::da_riga,
        )
        .optional()?
        .ok_or(Errore::MovimentoNonTrovato)?;
    tx.commit()?;
    Ok(movimento)
}

/// Crea una copia del Movimento `id`, con gli stessi campi e un nuovo id. Come
/// un nuovo Movimento, Categoria e Conto (se c'è) devono essere attivi.
pub(crate) fn duplica(conn: &mut Connection, id: i64) -> Result<Movimento, Errore> {
    let tx = conn.transaction()?;
    let originale = tx
        .query_row(
            &format!("SELECT {COLONNE} FROM movimento WHERE id = ?1"),
            [id],
            Movimento::da_riga,
        )
        .optional()?
        .ok_or(Errore::MovimentoNonTrovato)?;
    verifica_categoria(&tx, originale.categoria_id, originale.tipo, None)?;
    if let Some(conto_id) = originale.conto_id {
        verifica_conto(&tx, conto_id, None)?;
    }
    let copia = tx.query_row(
        &format!(
            "INSERT INTO movimento (data, tipo, categoria_id, conto_id, importo_centesimi, descrizione)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING {COLONNE}"
        ),
        params![
            originale.data,
            originale.tipo,
            originale.categoria_id,
            originale.conto_id,
            originale.importo.centesimi(),
            originale.descrizione
        ],
        Movimento::da_riga,
    )?;
    tx.commit()?;
    Ok(copia)
}

pub(crate) fn elimina(conn: &Connection, id: i64) -> Result<(), Errore> {
    match conn.execute("DELETE FROM movimento WHERE id = ?1", [id])? {
        0 => Err(Errore::MovimentoNonTrovato),
        _ => Ok(()),
    }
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

/// La Categoria deve esistere, essere del Tipo del Movimento ed essere attiva
/// (o essere `archiviata_ammessa`).
fn verifica_categoria(
    conn: &Connection,
    categoria_id: i64,
    tipo: Tipo,
    archiviata_ammessa: Option<i64>,
) -> Result<(), Errore> {
    let categoria = categoria::per_id(conn, categoria_id)?;
    if categoria.tipo != tipo {
        return Err(Errore::CategoriaDiAltroTipo {
            nome: categoria.nome,
            tipo: categoria.tipo,
        });
    }
    if categoria.archiviata && archiviata_ammessa != Some(categoria_id) {
        return Err(Errore::CategoriaArchiviata);
    }
    Ok(())
}

/// Il Conto deve esistere ed essere attivo (o essere `archiviato_ammesso`).
fn verifica_conto(
    conn: &Connection,
    conto_id: i64,
    archiviato_ammesso: Option<i64>,
) -> Result<(), Errore> {
    let conto = conto::per_id(conn, conto_id)?;
    if conto.archiviato && archiviato_ammesso != Some(conto_id) {
        return Err(Errore::ContoArchiviato);
    }
    Ok(())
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

/// Conteggio e somme dei Movimenti che rispettano un filtro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TotaliMovimenti {
    pub movimenti: u32,
    pub entrate: Importo,
    pub uscite: Importo,
    /// Entrate − Uscite, in centesimi: negativo se si è speso più di quanto entrato.
    pub saldo: i64,
}

/// Anni distinti con almeno un Movimento, più `corrente` e `mostrato`, dal più recente.
pub(crate) fn anni(conn: &Connection, corrente: i32, mostrato: i32) -> Result<Vec<i32>, Errore> {
    let mut stmt = conn.prepare(
        "SELECT CAST(substr(data, 1, 4) AS INTEGER) AS anno FROM movimento
         UNION SELECT ?1 UNION SELECT ?2
         ORDER BY anno DESC",
    )?;
    let anni = stmt
        .query_map([corrente, mostrato], |riga| riga.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(anni)
}

/// Somme calcolate in SQL su centesimi interi.
pub(crate) fn totali(
    conn: &Connection,
    filtro: &FiltroMovimenti,
) -> Result<TotaliMovimenti, Errore> {
    let totali = conn.query_row(
        &format!(
            "SELECT COUNT(*) AS movimenti,
                    COALESCE(SUM(CASE WHEN tipo = 'entrata' THEN importo_centesimi END), 0) AS entrate,
                    COALESCE(SUM(CASE WHEN tipo = 'uscita' THEN importo_centesimi END), 0) AS uscite,
                    COALESCE(SUM(CASE WHEN tipo = 'entrata' THEN importo_centesimi
                                      ELSE -importo_centesimi END), 0) AS saldo
             FROM movimento WHERE {DOVE_FILTRO}"
        ),
        filtro.parametri()?,
        |riga| {
            Ok(TotaliMovimenti {
                movimenti: riga.get("movimenti")?,
                entrate: Importo::da_centesimi(riga.get("entrate")?),
                uscite: Importo::da_centesimi(riga.get("uscite")?),
                saldo: riga.get("saldo")?,
            })
        },
    )?;
    Ok(totali)
}

/// Quali Movimenti mostrare nel Registro: un anno e, facoltativamente, un mese
/// (1–12, altrimenti [`Errore::MeseNonValido`]), un Tipo, una Categoria e un
/// Conto (o «Senza conto»). I campi assenti non filtrano.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FiltroMovimenti {
    pub anno: i32,
    pub mese: Option<u32>,
    pub tipo: Option<Tipo>,
    pub categoria_id: Option<i64>,
    pub conto: Option<FiltroConto>,
}

/// Filtro del Registro sul Conto: uno specifico Conto (anche archiviato) o i
/// Movimenti senza Conto. In JSON: `{ "tipo": "conto", "id": 3 }` oppure
/// `{ "tipo": "senzaConto" }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "tipo", rename_all = "camelCase")]
#[ts(export)]
pub enum FiltroConto {
    Conto { id: i64 },
    SenzaConto,
}

impl FiltroMovimenti {
    /// Intervallo di date `[dal, al)` coperto dal filtro, come testo
    /// `AAAA-MM-GG`: confrontabile come stringa, usa l'indice su `data`.
    /// [`Errore::MeseNonValido`] se il mese è fuori da 1–12.
    fn intervallo(&self) -> Result<(String, String), Errore> {
        let anno = self.anno;
        Ok(match self.mese {
            Some(mese) if !(1..=12).contains(&mese) => return Err(Errore::MeseNonValido),
            None => (format!("{anno:04}-01-01"), format!("{:04}-01-01", anno + 1)),
            Some(12) => (format!("{anno:04}-12-01"), format!("{:04}-01-01", anno + 1)),
            Some(mese) => (
                format!("{anno:04}-{mese:02}-01"),
                format!("{anno:04}-{:02}-01", mese + 1),
            ),
        })
    }

    /// Parametri `?1`–`?6` di [`DOVE_FILTRO`], nello stesso ordine.
    /// [`Errore::MeseNonValido`] se il mese è fuori da 1–12.
    fn parametri(&self) -> Result<ParametriFiltro, Errore> {
        let (dal, al) = self.intervallo()?;
        let (senza_conto, conto_id) = match self.conto {
            None => (false, None),
            Some(FiltroConto::SenzaConto) => (true, None),
            Some(FiltroConto::Conto { id }) => (false, Some(id)),
        };
        Ok((dal, al, self.tipo, self.categoria_id, senza_conto, conto_id))
    }
}

/// Valori di [`DOVE_FILTRO`]: dal, al, Tipo, Categoria, solo senza Conto, Conto.
type ParametriFiltro = (String, String, Option<Tipo>, Option<i64>, bool, Option<i64>);

/// Condizione SQL del filtro: `?1` dal, `?2` al (escluso), `?3` Tipo, `?4`
/// Categoria, `?5` solo senza Conto, `?6` Conto.
const DOVE_FILTRO: &str = "data >= ?1 AND data < ?2
    AND (?3 IS NULL OR tipo = ?3)
    AND (?4 IS NULL OR categoria_id = ?4)
    AND (NOT ?5 OR conto_id IS NULL)
    AND (?6 IS NULL OR conto_id = ?6)";

/// Come [`elenca`], ristretto al filtro.
pub(crate) fn elenca_filtrati(
    conn: &Connection,
    filtro: &FiltroMovimenti,
) -> Result<Vec<Movimento>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLONNE} FROM movimento WHERE {DOVE_FILTRO} ORDER BY data DESC, id DESC"
    ))?;
    let movimenti = stmt
        .query_map(filtro.parametri()?, Movimento::da_riga)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(movimenti)
}
