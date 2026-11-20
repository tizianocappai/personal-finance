//! Valori delle Voci patrimoniali: uno per Voce e mese (fine mese), sempre
//! positivo. Un mese senza Valore resta vuoto, non vale zero (ADR 0004).

use rusqlite::{Connection, params};

use crate::{Errore, Importo, voce_patrimoniale};

/// Imposta (crea o sovrascrive) il Valore di una Voce in un mese, in
/// un'unica transazione. Una Voce chiusa accetta Valori: servono a correggere
/// la storia.
pub(crate) fn imposta(
    conn: &mut Connection,
    voce_id: i64,
    anno: i32,
    mese: u32,
    testo: &str,
) -> Result<Importo, Errore> {
    valida_mese(mese)?;
    let importo = Importo::da_testo_anche_zero(testo).map_err(|errore| match errore {
        Errore::ImportoNegativo => Errore::ValoreNegativo,
        altro => altro,
    })?;
    let tx = conn.transaction()?;
    voce_patrimoniale::per_id(&tx, voce_id)?;
    tx.execute(
        "INSERT INTO valore (voce_id, anno, mese, centesimi) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (voce_id, anno, mese) DO UPDATE SET centesimi = excluded.centesimi",
        params![voce_id, anno, mese, importo.centesimi()],
    )?;
    tx.commit()?;
    Ok(importo)
}

/// Svuota il mese di una Voce. Un mese già vuoto resta vuoto.
pub(crate) fn cancella(
    conn: &mut Connection,
    voce_id: i64,
    anno: i32,
    mese: u32,
) -> Result<(), Errore> {
    valida_mese(mese)?;
    let tx = conn.transaction()?;
    voce_patrimoniale::per_id(&tx, voce_id)?;
    tx.execute(
        "DELETE FROM valore WHERE voce_id = ?1 AND anno = ?2 AND mese = ?3",
        params![voce_id, anno, mese],
    )?;
    tx.commit()?;
    Ok(())
}

fn valida_mese(mese: u32) -> Result<(), Errore> {
    if (1..=12).contains(&mese) {
        Ok(())
    } else {
        Err(Errore::MeseNonValido)
    }
}
