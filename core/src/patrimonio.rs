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
    /// La vista in cui è letto: decide i `periodi`.
    pub vista: Vista,
    /// Le colonne della tabella: 12 mesi o 4 trimestri, secondo la [`Vista`].
    pub periodi: Vec<PeriodoPatrimonio>,
    /// Sempre entrambi: prima le Attività, poi le Passività.
    pub lati: Vec<LatoPatrimonio>,
    /// La sintesi dei riquadri sopra la tabella; `None` se nessun periodo ha
    /// un netto.
    pub sintesi: Option<SintesiPatrimonio>,
}

/// La sintesi dell'anno: il Patrimonio dell'ultimo periodo con un netto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SintesiPatrimonio {
    /// Posizione in [`PatrimonioAnnuale::periodi`] del periodo di riferimento:
    /// l'ultimo non futuro con almeno un Valore.
    pub periodo: u32,
    /// Totale delle Attività nel periodo; `None` se il lato non ha Valori.
    pub attivita: Option<Importo>,
    /// Totale delle Passività nel periodo, positivo; `None` se il lato non ha
    /// Valori.
    pub passivita: Option<Importo>,
    /// Patrimonio netto del periodo, in centesimi con segno.
    pub netto: i64,
    /// Il periodo è parziale: manca il Valore di una Voce che vi esiste.
    pub parziale: bool,
    /// Patrimonio netto di dicembre dell'anno precedente, in centesimi con
    /// segno; `None` se quel dicembre non ha alcun Valore (o è futuro).
    pub netto_precedente: Option<i64>,
    /// `netto − netto_precedente`, in centesimi; `None` senza netto precedente.
    pub variazione: Option<i64>,
    /// La variazione in millesimi del netto precedente in valore assoluto
    /// (200 = +20,0 %), arrotondata al più vicino; `None` senza netto
    /// precedente o se è zero.
    pub variazione_per_mille: Option<i64>,
    /// Il netto di ogni periodo, nell'ordine di [`PatrimonioAnnuale::periodi`]:
    /// i punti della sparkline; `None` dove il periodo non ha netto.
    pub serie: Vec<Option<i64>>,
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
    /// aperta vuota nel periodo con un Valore nel periodo precedente. Mai nei
    /// periodi futuri.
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
    /// Archiviata: nessuna nuova Voce (compare solo per Voci chiuse che
    /// esistono nell'anno).
    pub archiviata: bool,
    /// Le Voci mostrate nell'anno, in ordine alfabetico: le aperte e le chiuse
    /// che esistono nell'anno (fra l'anno del primo e dell'ultimo Valore).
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
    /// Mesi fra due periodi consecutivi della vista: 1 o 3.
    pub(crate) fn distanza(self) -> u32 {
        match self {
            Vista::Mese => 1,
            Vista::Trimestre => 3,
        }
    }

    /// `mese` è il mese di riferimento di un periodo della vista: ogni mese
    /// 1–12 in vista Mese, solo 3, 6, 9 e 12 in vista Trimestre.
    pub(crate) fn chiude_periodo(self, mese: u32) -> bool {
        (1..=12).contains(&mese) && mese.is_multiple_of(self.distanza())
    }

    /// Rifiuta un `mese` che non chiude un periodo della vista:
    /// [`Errore::MeseNonValido`] in vista Mese,
    /// [`Errore::MeseNonFineTrimestre`] in vista Trimestre.
    pub(crate) fn valida_mese(self, mese: u32) -> Result<(), Errore> {
        if self.chiude_periodo(mese) {
            return Ok(());
        }
        Err(match self {
            Vista::Mese => Errore::MeseNonValido,
            Vista::Trimestre => Errore::MeseNonFineTrimestre,
        })
    }

    /// Il mese di riferimento di ogni periodo della vista, in ordine.
    fn mesi(self) -> impl Iterator<Item = u32> {
        (1..=12).filter(move |&mese| self.chiude_periodo(mese))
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
    copie_disponibili(conn, anno, corrente, vista, &mut periodi)?;
    let sintesi = sintesi(conn, anno, corrente, &periodi, &lati)?;
    Ok(PatrimonioAnnuale {
        anno,
        vista,
        periodi,
        lati,
        sintesi,
    })
}

/// Entrambi i lati con le Categorie e le Voci mostrate nell'anno, tutte le
/// celle ancora vuote. Una Voce chiusa è mostrata in ogni anno della sua
/// esistenza, dall'anno del primo Valore a quello dell'ultimo, anche se in
/// mezzo c'è un anno senza Valori.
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
            OR ?1 BETWEEN (SELECT MIN(x.anno) FROM valore x WHERE x.voce_id = v.id)
                      AND (SELECT MAX(x.anno) FROM valore x WHERE x.voce_id = v.id)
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
/// suo primo Valore (anche di un anno precedente) in poi, se chiusa solo fino
/// al mese del suo ultimo Valore compreso; senza Valori non esiste mai.
fn parziali(
    conn: &Connection,
    anno: i32,
    corrente: MeseCorrente,
    lati: &[LatoPatrimonio],
    periodi: &mut [PeriodoPatrimonio],
) -> Result<(), Errore> {
    let mut stmt = conn.prepare(
        "SELECT voce_id, MIN(anno * 12 + mese - 1) AS inizio, MAX(anno * 12 + mese - 1) AS fine
         FROM valore GROUP BY voce_id",
    )?;
    let esistenze: HashMap<i64, (i64, i64)> = stmt
        .query_map([], |riga| {
            Ok((
                riga.get("voce_id")?,
                (riga.get("inizio")?, riga.get("fine")?),
            ))
        })?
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
                esistenze.get(&v.id).is_some_and(|&(inizio, fine)| {
                    inizio <= mese_assoluto && (!v.chiusa || mese_assoluto <= fine)
                })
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

/// Per ogni periodo, se la copia dal periodo precedente della vista
/// riempirebbe almeno una cella: stessa regola di
/// [`valore::copia_dal_precedente`]. Mai nei periodi futuri: non hanno
/// ancora un Patrimonio da riportare.
fn copie_disponibili(
    conn: &Connection,
    anno: i32,
    corrente: MeseCorrente,
    vista: Vista,
    periodi: &mut [PeriodoPatrimonio],
) -> Result<(), Errore> {
    let mut stmt = conn.prepare(
        "SELECT EXISTS (
             SELECT 1 FROM valore s JOIN voce_patrimoniale v ON v.id = s.voce_id
             WHERE s.anno = ?3 AND s.mese = ?4 AND NOT v.chiusa
               AND NOT EXISTS (SELECT 1 FROM valore d
                               WHERE d.voce_id = s.voce_id AND d.anno = ?1 AND d.mese = ?2))",
    )?;
    for periodo in periodi {
        if corrente.precede(anno, periodo.mese) {
            continue;
        }
        let Some((anno_sorgente, mese_sorgente)) =
            valore::precedente(anno, periodo.mese, vista.distanza())
        else {
            continue;
        };
        periodo.copia_disponibile = stmt.query_row(
            params![anno, periodo.mese, anno_sorgente, mese_sorgente],
            |riga| riga.get(0),
        )?;
    }
    Ok(())
}

/// La sintesi sull'ultimo periodo con un netto (quindi non futuro e con almeno
/// un Valore), a pipeline completata, confrontata con dicembre dell'anno
/// precedente.
fn sintesi(
    conn: &Connection,
    anno: i32,
    corrente: MeseCorrente,
    periodi: &[PeriodoPatrimonio],
    lati: &[LatoPatrimonio],
) -> Result<Option<SintesiPatrimonio>, Errore> {
    let Some(indice) = periodi.iter().rposition(|p| p.netto.is_some()) else {
        return Ok(None);
    };
    let periodo = &periodi[indice];
    let netto = periodo.netto.expect("periodo con netto");
    let totale = |lato| {
        lati.iter()
            .find(|l| l.lato == lato)
            .and_then(|l| l.totali[indice])
    };
    let netto_precedente = match anno.checked_sub(1) {
        Some(precedente) if !corrente.precede(precedente, 12) => {
            netto_del_mese(conn, precedente, 12)?
        }
        _ => None,
    };
    let variazione = netto_precedente.map(|precedente| netto - precedente);
    Ok(Some(SintesiPatrimonio {
        periodo: u32::try_from(indice).expect("al più 12 periodi"),
        attivita: totale(Lato::Attivita),
        passivita: totale(Lato::Passivita),
        netto,
        parziale: periodo.parziale,
        netto_precedente,
        variazione,
        variazione_per_mille: netto_precedente
            .zip(variazione)
            .and_then(|(precedente, variazione)| per_mille(variazione, precedente.abs())),
        serie: periodi.iter().map(|p| p.netto).collect(),
    }))
}

/// Attività − Passività di un mese, in centesimi; `None` senza Valori.
fn netto_del_mese(conn: &Connection, anno: i32, mese: u32) -> Result<Option<i64>, Errore> {
    let netto = conn.query_row(
        "SELECT SUM(CASE c.lato WHEN 'attivita' THEN x.centesimi ELSE -x.centesimi END)
         FROM valore x
         JOIN voce_patrimoniale v ON v.id = x.voce_id
         JOIN categoria_patrimoniale c ON c.id = v.categoria_id
         WHERE x.anno = ?1 AND x.mese = ?2",
        params![anno, mese],
        |riga| riga.get(0),
    )?;
    Ok(netto)
}

/// `parte / base` in millesimi, arrotondato al più vicino (metà lontano da
/// zero), in aritmetica intera; `None` se `base` è zero.
fn per_mille(parte: i64, base: i64) -> Option<i64> {
    if base == 0 {
        return None;
    }
    let (parte, base) = (i128::from(parte) * 1000, i128::from(base));
    let arrotondato = (parte * 2 + parte.signum() * base) / (base * 2);
    Some(i64::try_from(arrotondato).expect("millesimi entro i64"))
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
