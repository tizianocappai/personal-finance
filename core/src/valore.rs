//! Valori delle Voci patrimoniali: uno per Voce e mese (fine mese), sempre
//! positivo. Un mese senza Valore resta vuoto, non vale zero (ADR 0004).

use rusqlite::{Connection, params};

use crate::{Errore, Importo, Vista, voce_patrimoniale};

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

/// Copia nel mese di destinazione, che deve chiudere un periodo della
/// `vista` ([`Vista::valida_mese`]), i Valori del periodo prima (il mese
/// precedente, o l'ultimo mese del trimestre precedente; dicembre dell'anno
/// prima per il primo periodo), in un'unica transazione. Riempie solo le Voci senza Valore nel mese di
/// destinazione che hanno un Valore nel mese sorgente: non sovrascrive mai.
/// Esclude le Voci chiuse: copiare ne allungherebbe l'esistenza.
/// Restituisce gli id delle Voci in cui ha copiato un Valore, uno per Valore
/// copiato.
pub(crate) fn copia_dal_precedente(
    conn: &mut Connection,
    anno: i32,
    mese: u32,
    vista: Vista,
) -> Result<Vec<i64>, Errore> {
    vista.valida_mese(mese)?;
    let Some((anno_sorgente, mese_sorgente)) = precedente(anno, mese, vista.distanza()) else {
        return Ok(Vec::new());
    };
    let tx = conn.transaction()?;
    let copiate = {
        let mut stmt = tx.prepare(
            "INSERT INTO valore (voce_id, anno, mese, centesimi)
             SELECT s.voce_id, ?1, ?2, s.centesimi
             FROM valore s JOIN voce_patrimoniale v ON v.id = s.voce_id
             WHERE s.anno = ?3 AND s.mese = ?4 AND NOT v.chiusa
             ON CONFLICT (voce_id, anno, mese) DO NOTHING
             RETURNING voce_id",
        )?;
        stmt.query_map(params![anno, mese, anno_sorgente, mese_sorgente], |riga| {
            riga.get(0)
        })?
        .collect::<Result<Vec<i64>, _>>()?
    };
    tx.commit()?;
    Ok(copiate)
}

/// Anno e mese che vengono `distanza` mesi prima di `mese` di `anno`;
/// `None` se cadono prima del primo anno rappresentabile.
pub(crate) fn precedente(anno: i32, mese: u32, distanza: u32) -> Option<(i32, u32)> {
    let indice = i64::from(anno) * 12 + i64::from(mese) - 1 - i64::from(distanza);
    let anno = i32::try_from(indice.div_euclid(12)).ok()?;
    let mese = u32::try_from(indice.rem_euclid(12)).expect("resto fra 0 e 11") + 1;
    Some((anno, mese))
}

fn valida_mese(mese: u32) -> Result<(), Errore> {
    if (1..=12).contains(&mese) {
        Ok(())
    } else {
        Err(Errore::MeseNonValido)
    }
}
