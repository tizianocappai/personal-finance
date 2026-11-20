//! Patrimonio annuale: il modello già pronto da mostrare nella pagina
//! Patrimonio, unica fonte della tabella (ADR 0004).
//!
//! Subtotali, totali e netto sono `GROUP BY` in SQL su centesimi interi; qui
//! si collocano solo nel periodo giusto.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Errore, Importo, Lato, valore};

/// Il Patrimonio di un anno: i periodi (colonne) e, per lato, le Categorie
/// patrimoniali con le loro Voci (righe).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PatrimonioAnnuale {
    pub anno: i32,
    /// Le colonne della tabella: 12 mesi o 4 trimestri, secondo la [`Vista`].
    pub periodi: Vec<PeriodoPatrimonio>,
    /// Sempre entrambi: prima le Attività, poi le Passività.
    pub lati: Vec<LatoPatrimonio>,
}

/// Una colonna della tabella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PeriodoPatrimonio {
    /// Mese di riferimento, 1–12: quello di cui la colonna mostra i Valori.
    pub mese: u32,
    /// In vista Trimestre, il numero del trimestre (1–4) di cui `mese` è
    /// l'ultimo mese; `None` in vista Mese.
    pub trimestre: Option<u32>,
    /// Patrimonio netto (Attività − Passività) in centesimi, negativo se i
    /// debiti superano i beni; `None` se il periodo non ha alcun Valore o è
    /// futuro.
    pub netto: Option<i64>,
    /// Manca il Valore di almeno una Voce che nel periodo esiste. Mai nei
    /// periodi futuri.
    pub parziale: bool,
    /// Le Voci che rendono parziale il periodo, nell'ordine della tabella.
    pub voci_mancanti: Vec<VoceMancante>,
    /// «Copia dal mese precedente» riempirebbe almeno una cella: c'è una Voce
    /// vuota nel periodo con un Valore nel periodo precedente.
    pub copia_disponibile: bool,
}

/// Una Voce che esiste nel periodo ma non ne ha il Valore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VoceMancante {
    pub id: i64,
    pub nome: String,
}

/// Un lato del Patrimonio con le sue Categorie patrimoniali mostrate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LatoPatrimonio {
    pub lato: Lato,
    /// Solo le Categorie con almeno una Voce mostrata, in ordine alfabetico.
    pub categorie: Vec<CategoriaPatrimonioAnnuale>,
    /// Somma dei Valori del lato in ogni periodo, sempre positiva anche per le
    /// Passività; `None` se il lato non ha Valori nel periodo.
    pub totali: Vec<Option<Importo>>,
}

/// Una Categoria patrimoniale nella tabella dell'anno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CategoriaPatrimonioAnnuale {
    pub id: i64,
    pub nome: String,
    /// Archiviata: nessuna nuova Voce (compare solo per Voci chiuse con Valori nell'anno).
    pub archiviata: bool,
    /// Le Voci mostrate nell'anno, in ordine alfabetico: le aperte e le chiuse
    /// con almeno un Valore nell'anno.
    pub voci: Vec<VocePatrimonioAnnuale>,
    /// Somma dei Valori delle sue Voci in ogni periodo; `None` se nessuna
    /// Voce ha un Valore nel periodo.
    pub subtotali: Vec<Option<Importo>>,
}

/// Una riga della tabella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VocePatrimonioAnnuale {
    pub id: i64,
    pub nome: String,
    pub chiusa: bool,
    /// Ha almeno un Valore in qualunque anno: allora non si elimina, si chiude.
    pub ha_valori: bool,
    /// Il Valore in ogni periodo, nell'ordine di [`PatrimonioAnnuale::periodi`];
    /// `None` se il mese di riferimento è vuoto (diverso da zero).
    pub valori: Vec<Option<Importo>>,
}

/// Come si leggono i Valori nelle colonne: per mese o per trimestre. Il
/// trimestre è solo una vista sui Valori mensili (ADR 0004): non cambia né
/// perde alcun Valore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Vista {
    /// 12 periodi, uno per mese.
    Mese,
    /// 4 periodi, ciascuno col Valore dell'ultimo mese del trimestre
    /// (marzo, giugno, settembre, dicembre).
    Trimestre,
}

impl Vista {
    /// Il mese di riferimento di ogni periodo della vista, in ordine.
    fn mesi(self) -> impl Iterator<Item = u32> {
        let passo = match self {
            Vista::Mese => 1,
            Vista::Trimestre => 3,
        };
        (passo..=12).step_by(passo as usize)
    }
}

/// Il mese della data locale: i periodi successivi sono futuri.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MeseCorrente {
    pub anno: i32,
    pub mese: u32,
}

impl MeseCorrente {
    fn precede(self, anno: i32, mese: u32) -> bool {
        (self.anno, self.mese) < (anno, mese)
    }
}

pub(crate) fn annuale(
    conn: &Connection,
    anno: i32,
    corrente: MeseCorrente,
    vista: Vista,
) -> Result<PatrimonioAnnuale, Errore> {
    let mut periodi: Vec<PeriodoPatrimonio> = vista
        .mesi()
        .map(|mese| PeriodoPatrimonio {
            mese,
            trimestre: (vista == Vista::Trimestre).then_some(mese / 3),
            netto: None,
            parziale: false,
            voci_mancanti: Vec::new(),
            copia_disponibile: false,
        })
        .collect();
    let mut lati = righe(conn, anno, periodi.len())?;
    valori(conn, anno, &periodi, &mut lati)?;
    subtotali(conn, anno, &periodi, &mut lati)?;
    totali(conn, anno, &periodi, &mut lati)?;
    netti(conn, anno, &mut periodi)?;
    senza_futuri(anno, corrente, &mut periodi);
    parziali(conn, anno, corrente, &lati, &mut periodi)?;
    copie_disponibili(conn, anno, &mut periodi)?;
    Ok(PatrimonioAnnuale {
        anno,
        periodi,
        lati,
    })
}

/// Entrambi i lati con le Categorie e le Voci mostrate nell'anno, tutte le
/// celle ancora vuote.
fn righe(conn: &Connection, anno: i32, periodi: usize) -> Result<Vec<LatoPatrimonio>, Errore> {
    let mut lati: Vec<LatoPatrimonio> = [Lato::Attivita, Lato::Passivita]
        .into_iter()
        .map(|lato| LatoPatrimonio {
            lato,
            categorie: Vec::new(),
            totali: vec![None; periodi],
        })
        .collect();

    let mut stmt = conn.prepare(
        "SELECT c.lato, c.id AS categoria_id, c.nome AS categoria_nome, c.archiviata,
                v.id, v.nome, v.chiusa,
                EXISTS (SELECT 1 FROM valore x WHERE x.voce_id = v.id) AS ha_valori
         FROM voce_patrimoniale v
         JOIN categoria_patrimoniale c ON c.id = v.categoria_id
         WHERE NOT v.chiusa
            OR EXISTS (SELECT 1 FROM valore x WHERE x.voce_id = v.id AND x.anno = ?1)
         ORDER BY c.lato = 'passivita', c.nome_chiave, c.id, v.nome_chiave, v.id",
    )?;
    let mut righe = stmt.query(params![anno])?;
    while let Some(riga) = righe.next()? {
        let lato: Lato = riga.get("lato")?;
        let categoria_id: i64 = riga.get("categoria_id")?;
        let categorie = &mut lato_mut(&mut lati, lato).categorie;
        if categorie.last().is_none_or(|c| c.id != categoria_id) {
            categorie.push(CategoriaPatrimonioAnnuale {
                id: categoria_id,
                nome: riga.get("categoria_nome")?,
                archiviata: riga.get("archiviata")?,
                voci: Vec::new(),
                subtotali: vec![None; periodi],
            });
        }
        let categoria = categorie.last_mut().expect("appena aggiunta");
        categoria.voci.push(VocePatrimonioAnnuale {
            id: riga.get("id")?,
            nome: riga.get("nome")?,
            chiusa: riga.get("chiusa")?,
            ha_valori: riga.get("ha_valori")?,
            valori: vec![None; periodi],
        });
    }
    Ok(lati)
}

/// Il Valore di ogni cella. Ogni Voce con Valori nell'anno è mostrata.
fn valori(
    conn: &Connection,
    anno: i32,
    periodi: &[PeriodoPatrimonio],
    lati: &mut [LatoPatrimonio],
) -> Result<(), Errore> {
    let mut stmt = conn.prepare("SELECT voce_id, mese, centesimi FROM valore WHERE anno = ?1")?;
    let mut righe = stmt.query(params![anno])?;
    while let Some(riga) = righe.next()? {
        let Some(indice) = indice_periodo(periodi, riga.get("mese")?) else {
            continue;
        };
        let voce_id: i64 = riga.get("voce_id")?;
        if let Some(voce) = lati
            .iter_mut()
            .flat_map(|l| &mut l.categorie)
            .flat_map(|c| &mut c.voci)
            .find(|v| v.id == voce_id)
        {
            voce.valori[indice] = Some(Importo::da_centesimi(riga.get("centesimi")?));
        }
    }
    Ok(())
}

fn subtotali(
    conn: &Connection,
    anno: i32,
    periodi: &[PeriodoPatrimonio],
    lati: &mut [LatoPatrimonio],
) -> Result<(), Errore> {
    let mut stmt = conn.prepare(
        "SELECT v.categoria_id, x.mese, SUM(x.centesimi) AS centesimi
         FROM valore x JOIN voce_patrimoniale v ON v.id = x.voce_id
         WHERE x.anno = ?1
         GROUP BY v.categoria_id, x.mese",
    )?;
    let mut righe = stmt.query(params![anno])?;
    while let Some(riga) = righe.next()? {
        let Some(indice) = indice_periodo(periodi, riga.get("mese")?) else {
            continue;
        };
        let categoria_id: i64 = riga.get("categoria_id")?;
        if let Some(categoria) = lati
            .iter_mut()
            .flat_map(|l| &mut l.categorie)
            .find(|c| c.id == categoria_id)
        {
            categoria.subtotali[indice] = Some(Importo::da_centesimi(riga.get("centesimi")?));
        }
    }
    Ok(())
}

fn totali(
    conn: &Connection,
    anno: i32,
    periodi: &[PeriodoPatrimonio],
    lati: &mut [LatoPatrimonio],
) -> Result<(), Errore> {
    let mut stmt = conn.prepare(
        "SELECT c.lato, x.mese, SUM(x.centesimi) AS centesimi
         FROM valore x
         JOIN voce_patrimoniale v ON v.id = x.voce_id
         JOIN categoria_patrimoniale c ON c.id = v.categoria_id
         WHERE x.anno = ?1
         GROUP BY c.lato, x.mese",
    )?;
    let mut righe = stmt.query(params![anno])?;
    while let Some(riga) = righe.next()? {
        let Some(indice) = indice_periodo(periodi, riga.get("mese")?) else {
            continue;
        };
        lato_mut(lati, riga.get("lato")?).totali[indice] =
            Some(Importo::da_centesimi(riga.get("centesimi")?));
    }
    Ok(())
}

/// Attività − Passività per mese, solo nei mesi con almeno un Valore.
fn netti(conn: &Connection, anno: i32, periodi: &mut [PeriodoPatrimonio]) -> Result<(), Errore> {
    let mut stmt = conn.prepare(
        "SELECT x.mese,
                SUM(CASE c.lato WHEN 'attivita' THEN x.centesimi ELSE -x.centesimi END) AS netto
         FROM valore x
         JOIN voce_patrimoniale v ON v.id = x.voce_id
         JOIN categoria_patrimoniale c ON c.id = v.categoria_id
         WHERE x.anno = ?1
         GROUP BY x.mese",
    )?;
    let mut righe = stmt.query(params![anno])?;
    while let Some(riga) = righe.next()? {
        if let Some(indice) = indice_periodo(periodi, riga.get("mese")?) {
            periodi[indice].netto = Some(riga.get("netto")?);
        }
    }
    Ok(())
}

/// Nei periodi futuri non c'è netto: i loro Valori non sono ancora un
/// Patrimonio avvenuto.
fn senza_futuri(anno: i32, corrente: MeseCorrente, periodi: &mut [PeriodoPatrimonio]) {
    for periodo in periodi.iter_mut() {
        if corrente.precede(anno, periodo.mese) {
            periodo.netto = None;
        }
    }
}

/// Le Voci mancanti di ogni periodo non futuro. Una Voce esiste dal mese del
/// suo primo Valore (anche di un anno precedente) in poi; senza Valori non
/// esiste mai.
fn parziali(
    conn: &Connection,
    anno: i32,
    corrente: MeseCorrente,
    lati: &[LatoPatrimonio],
    periodi: &mut [PeriodoPatrimonio],
) -> Result<(), Errore> {
    let mut stmt = conn.prepare(
        "SELECT voce_id, MIN(anno * 12 + mese - 1) AS inizio FROM valore GROUP BY voce_id",
    )?;
    let inizi: HashMap<i64, i64> = stmt
        .query_map([], |riga| Ok((riga.get("voce_id")?, riga.get("inizio")?)))?
        .collect::<Result<_, _>>()?;

    let voci = || lati.iter().flat_map(|l| &l.categorie).flat_map(|c| &c.voci);
    for (indice, periodo) in periodi.iter_mut().enumerate() {
        if corrente.precede(anno, periodo.mese) {
            continue;
        }
        let mese_assoluto = i64::from(anno) * 12 + i64::from(periodo.mese) - 1;
        periodo.voci_mancanti = voci()
            .filter(|v| v.valori[indice].is_none())
            .filter(|v| {
                inizi
                    .get(&v.id)
                    .is_some_and(|&inizio| inizio <= mese_assoluto)
            })
            .map(|v| VoceMancante {
                id: v.id,
                nome: v.nome.clone(),
            })
            .collect();
        periodo.parziale = !periodo.voci_mancanti.is_empty();
    }
    Ok(())
}

/// Per ogni periodo, se la copia dal periodo precedente (stessa distanza fra
/// le colonne) riempirebbe almeno una cella: stessa regola di
/// [`valore::copia_dal_precedente`].
fn copie_disponibili(
    conn: &Connection,
    anno: i32,
    periodi: &mut [PeriodoPatrimonio],
) -> Result<(), Errore> {
    let distanza = 12 / u32::try_from(periodi.len()).expect("al più 12 periodi");
    let mut stmt = conn.prepare(
        "SELECT EXISTS (
             SELECT 1 FROM valore s
             WHERE s.anno = ?3 AND s.mese = ?4
               AND NOT EXISTS (SELECT 1 FROM valore d
                               WHERE d.voce_id = s.voce_id AND d.anno = ?1 AND d.mese = ?2))",
    )?;
    for periodo in periodi {
        let (anno_sorgente, mese_sorgente) = valore::precedente(anno, periodo.mese, distanza);
        periodo.copia_disponibile = stmt.query_row(
            params![anno, periodo.mese, anno_sorgente, mese_sorgente],
            |riga| riga.get(0),
        )?;
    }
    Ok(())
}

/// Posizione del periodo che mostra i Valori di `mese`, se c'è.
fn indice_periodo(periodi: &[PeriodoPatrimonio], mese: u32) -> Option<usize> {
    periodi.iter().position(|p| p.mese == mese)
}

fn lato_mut(lati: &mut [LatoPatrimonio], lato: Lato) -> &mut LatoPatrimonio {
    lati.iter_mut()
        .find(|l| l.lato == lato)
        .expect("entrambi i lati presenti")
}

/// Anni con almeno un Valore, più `corrente` e `mostrato`, dal più recente.
pub(crate) fn anni(conn: &Connection, corrente: i32, mostrato: i32) -> Result<Vec<i32>, Errore> {
    let mut stmt =
        conn.prepare("SELECT anno FROM valore UNION SELECT ?1 UNION SELECT ?2 ORDER BY anno DESC")?;
    let anni = stmt
        .query_map([corrente, mostrato], |riga| riga.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(anni)
}
