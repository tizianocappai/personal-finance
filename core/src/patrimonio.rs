//! Patrimonio annuale: il modello già pronto da mostrare nella pagina
//! Patrimonio, unica fonte della tabella (ADR 0004).
//!
//! Subtotali, totali e netto sono `GROUP BY` in SQL su centesimi interi; qui
//! si collocano solo nel periodo giusto.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::mese_corrente::MeseCorrente;
use crate::{Errore, Importo, Lato, riepilogo, valore};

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
    /// Il periodo da cui parte la variazione da inizio anno: `None` se è
    /// dicembre dell'anno precedente (o se non c'è partenza); altrimenti la
    /// posizione in [`PatrimonioAnnuale::periodi`] del primo periodo con un
    /// netto, quando quel dicembre non ha Valori.
    pub periodo_di_partenza: Option<u32>,
    /// Patrimonio netto della partenza, in centesimi con segno: dicembre
    /// dell'anno precedente o, se non ha alcun Valore (o è futuro), il primo
    /// periodo dell'anno con un netto, se precede quello di riferimento;
    /// `None` altrimenti.
    pub netto_di_partenza: Option<i64>,
    /// La Variazione del netto da `netto_di_partenza`; `None` senza partenza.
    /// Parziale se lo è il periodo o la partenza.
    pub variazione: Option<Variazione>,
    /// La Variazione del totale delle Attività dalla stessa partenza del
    /// netto; `None` senza partenza o se il lato non ha Valori alla partenza
    /// o nel periodo.
    pub variazione_attivita: Option<Variazione>,
    /// Come [`Self::variazione_attivita`], sul totale delle Passività
    /// (un totale positivo: un delta positivo è debito che cresce).
    pub variazione_passivita: Option<Variazione>,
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
    /// La Variazione del netto rispetto al periodo precedente della vista
    /// (per il primo, dicembre dell'anno prima); `None` se questo periodo o
    /// il precedente non ha un netto.
    pub variazione: Option<Variazione>,
}

/// Di quanto cambia il Patrimonio netto (o, nella Sintesi, il totale di un
/// lato) da un periodo al precedente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Variazione {
    /// Valore del periodo − valore del precedente, in centesimi con segno.
    pub delta: i64,
    /// Il delta in millesimi del valore precedente in valore assoluto
    /// (25 = +2,5 %), arrotondato al più vicino; `None` se il valore
    /// precedente è zero.
    pub per_mille: Option<i64>,
    /// Il periodo o il precedente è parziale.
    pub parziale: bool,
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
#[serde(rename_all = "camelCase")]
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
    /// Valore, Variazione e Peso della Categoria nel periodo della Sintesi del
    /// Patrimonio, prima parte delle sue Statistiche per categoria; `None` se
    /// l'anno non ha Sintesi.
    pub nel_periodo: Option<CategoriaNelPeriodo>,
    /// Media, mediana, massimo e minimo del Valore della Categoria sui
    /// periodi validi dell'anno, seconda parte delle sue Statistiche per
    /// categoria; `None` se nessun periodo è valido (non futuro, con Valori e
    /// non parziale per la Categoria).
    pub statistiche: Option<StatisticheCategoria>,
}

/// Media, mediana, massimo e minimo del Valore di una Categoria patrimoniale
/// sui periodi validi dell'anno: non futuri, con Valori e non parziali per la
/// Categoria (un periodo vuoto non vale zero, ADR 0004).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StatisticheCategoria {
    /// In centesimi, arrotondata al più vicino (metà lontano da zero).
    pub media: i64,
    /// In centesimi; con un numero pari di periodi, la media dei due
    /// centrali, arrotondata come `media`.
    pub mediana: i64,
    pub massimo: EstremoCategoria,
    pub minimo: EstremoCategoria,
}

/// Il massimo o il minimo del Valore di una Categoria e il periodo in cui
/// cade; a parità, il primo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct EstremoCategoria {
    /// In centesimi.
    pub importo: i64,
    /// Posizione in [`PatrimonioAnnuale::periodi`].
    pub periodo: u32,
}

/// La Categoria patrimoniale nel periodo della [`SintesiPatrimonio`], con la
/// stessa partenza: Valore, Variazione e Peso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CategoriaNelPeriodo {
    /// Somma dei Valori delle sue Voci nel periodo; `None` se nessuna Voce vi
    /// ha un Valore.
    pub valore: Option<Importo>,
    /// Manca il Valore di una sua Voce che nel periodo esiste. Rende parziale
    /// anche il Peso e la Variazione.
    pub parziale: bool,
    /// La Variazione di `valore` dalla stessa partenza della Sintesi; `None`
    /// senza partenza o se la Categoria non ha Valori alla partenza o nel
    /// periodo. Parziale se la Categoria lo è nel periodo o alla partenza.
    pub variazione: Option<Variazione>,
    /// Il Peso: `valore` in millesimi del totale del suo lato nel periodo
    /// (500 = 50,0 %), arrotondato al più vicino; `None` senza `valore` o se
    /// il totale del lato è zero o assente.
    pub peso_per_mille: Option<i64>,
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

/// L'Andamento del Patrimonio netto: il netto di ogni mese su tutti gli
/// anni, sempre mensile, indipendente dalla [`Vista`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct AndamentoPatrimonio {
    /// Mesi consecutivi dal primo con un Valore al mese corrente compreso;
    /// vuoto se nessun mese non futuro ha un Valore.
    pub mesi: Vec<MeseAndamento>,
}

/// Un mese dell'[`AndamentoPatrimonio`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MeseAndamento {
    pub anno: i32,
    /// 1–12.
    pub mese: u32,
    /// Patrimonio netto in centesimi con segno; `None` se il mese non ha
    /// alcun Valore (un mese vuoto non vale zero, ADR 0004).
    pub netto: Option<i64>,
    /// Manca il Valore di almeno una Voce che nel mese esiste, con la stessa
    /// regola della tabella.
    pub parziale: bool,
    /// La Variazione rispetto al mese prima; `None` se questo mese o il
    /// precedente non ha un netto.
    pub variazione: Option<Variazione>,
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
            variazione: None,
        })
        .collect();
    let mut lati = righe(conn, anno, periodi.len())?;
    valori(conn, anno, &periodi, &mut lati)?;
    subtotali(conn, anno, &periodi, &mut lati)?;
    totali(conn, anno, &periodi, &mut lati)?;
    netti(conn, anno, &mut periodi)?;
    senza_futuri(anno, corrente, &mut periodi);
    parziali(conn, anno, corrente, &lati, &mut periodi)?;
    variazioni(conn, anno, corrente, &mut periodi)?;
    copie_disponibili(conn, anno, corrente, vista, &mut periodi)?;
    let sintesi = match sintesi(conn, anno, corrente, &periodi, &lati)? {
        Some((sintesi, partenza)) => {
            let indice = usize::try_from(sintesi.periodo).expect("al più 12 periodi");
            categorie_nel_periodo(conn, anno, &periodi, indice, partenza.as_ref(), &mut lati)?;
            Some(sintesi)
        }
        None => None,
    };
    statistiche_categorie(anno, corrente, &periodi, &mut lati);
    Ok(PatrimonioAnnuale {
        anno,
        vista,
        periodi,
        lati,
        sintesi,
    })
}

pub(crate) fn andamento(
    conn: &Connection,
    corrente: MeseCorrente,
) -> Result<AndamentoPatrimonio, Errore> {
    let mut stmt = conn.prepare(
        "SELECT x.anno * 12 + x.mese - 1 AS mese_assoluto,
                SUM(CASE c.lato WHEN 'attivita' THEN x.centesimi ELSE -x.centesimi END) AS netto,
                COUNT(*) AS valori
         FROM valore x
         JOIN voce_patrimoniale v ON v.id = x.voce_id
         JOIN categoria_patrimoniale c ON c.id = v.categoria_id
         WHERE x.anno * 12 + x.mese - 1 <= ?1
         GROUP BY x.anno, x.mese",
    )?;
    let fine = mese_assoluto(corrente.anno, corrente.mese);
    // Per mese assoluto: il netto e quante Voci vi hanno un Valore.
    let netti: HashMap<i64, (i64, i64)> = stmt
        .query_map(params![fine], |riga| {
            Ok((
                riga.get("mese_assoluto")?,
                (riga.get("netto")?, riga.get("valori")?),
            ))
        })?
        .collect::<Result<_, _>>()?;
    let Some(&inizio) = netti.keys().min() else {
        return Ok(AndamentoPatrimonio { mesi: Vec::new() });
    };
    let esistenze = esistenze(conn)?;
    let mut mesi: Vec<MeseAndamento> = (inizio..=fine)
        .map(|assoluto| {
            let (netto, valori) = netti
                .get(&assoluto)
                .map_or((None, 0), |&(netto, valori)| (Some(netto), valori));
            MeseAndamento {
                anno: i32::try_from(assoluto.div_euclid(12)).expect("anno di un Valore"),
                mese: u32::try_from(assoluto.rem_euclid(12) + 1).expect("mese 1–12"),
                netto,
                parziale: voci_esistenti(&esistenze, assoluto) > valori,
                variazione: None,
            }
        })
        .collect();
    // Il primo mese non ha un precedente con netto: è il primo con un Valore.
    let mut precedente = None;
    for mese in &mut mesi {
        let attuale = mese.netto.map(|netto| (netto, mese.parziale));
        mese.variazione = variazione(attuale, precedente);
        precedente = attuale;
    }
    Ok(AndamentoPatrimonio { mesi })
}

/// Il mese contato dall'anno zero (gennaio dell'anno 0 = 0): due mesi
/// consecutivi differiscono di 1 anche a cavallo d'anno.
fn mese_assoluto(anno: i32, mese: u32) -> i64 {
    i64::from(anno) * 12 + i64::from(mese) - 1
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
                nel_periodo: None,
                statistiche: None,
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
    let esistenze = esistenze(conn)?;
    let voci = || lati.iter().flat_map(|l| &l.categorie).flat_map(|c| &c.voci);
    for (indice, periodo) in periodi.iter_mut().enumerate() {
        if corrente.precede(anno, periodo.mese) {
            continue;
        }
        let mese = mese_assoluto(anno, periodo.mese);
        periodo.voci_mancanti = voci()
            .filter(|v| v.valori[indice].is_none())
            .filter(|v| esistenze.get(&v.id).is_some_and(|e| e.esiste_in(mese)))
            .map(|v| VoceMancante {
                id: v.id,
                nome: v.nome.clone(),
            })
            .collect();
        periodo.parziale = !periodo.voci_mancanti.is_empty();
    }
    Ok(())
}

/// Da quale a quale mese (assoluti, compresi) esiste una Voce con Valori.
struct Esistenza {
    /// Il mese del primo Valore.
    inizio: i64,
    /// Il mese dell'ultimo Valore.
    fine: i64,
    chiusa: bool,
}

impl Esistenza {
    /// La Voce esiste nel mese: dal suo primo Valore in poi, se chiusa solo
    /// fino al suo ultimo Valore compreso.
    fn esiste_in(&self, mese_assoluto: i64) -> bool {
        self.inizio <= mese_assoluto && (!self.chiusa || mese_assoluto <= self.fine)
    }
}

/// L'[`Esistenza`] di ogni Voce con almeno un Valore, per id; una Voce senza
/// Valori non esiste mai.
fn esistenze(conn: &Connection) -> Result<HashMap<i64, Esistenza>, Errore> {
    let mut stmt = conn.prepare(
        "SELECT x.voce_id, MIN(x.anno * 12 + x.mese - 1) AS inizio,
                MAX(x.anno * 12 + x.mese - 1) AS fine, v.chiusa
         FROM valore x JOIN voce_patrimoniale v ON v.id = x.voce_id
         GROUP BY x.voce_id",
    )?;
    let esistenze = stmt
        .query_map([], |riga| {
            Ok((
                riga.get("voce_id")?,
                Esistenza {
                    inizio: riga.get("inizio")?,
                    fine: riga.get("fine")?,
                    chiusa: riga.get("chiusa")?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?;
    Ok(esistenze)
}

/// La Variazione di ogni periodo con un netto rispetto al precedente della
/// vista. Il precedente del primo periodo è dicembre dell'anno prima, con il
/// netto e la parzialità letti come in un periodo dell'anno.
fn variazioni(
    conn: &Connection,
    anno: i32,
    corrente: MeseCorrente,
    periodi: &mut [PeriodoPatrimonio],
) -> Result<(), Errore> {
    let mut precedente = match anno.checked_sub(1) {
        Some(anno_prima) if !corrente.precede(anno_prima, 12) => {
            match netto_del_mese(conn, anno_prima, 12)? {
                Some(netto) => Some((netto, parziale_del_mese(conn, anno_prima, 12)?)),
                None => None,
            }
        }
        _ => None,
    };
    for periodo in periodi {
        let attuale = periodo.netto.map(|netto| (netto, periodo.parziale));
        periodo.variazione = variazione(attuale, precedente);
        precedente = attuale;
    }
    Ok(())
}

/// La Variazione fra due periodi dati come `(netto, parziale)`; `None` se uno
/// dei due non ha netto.
fn variazione(attuale: Option<(i64, bool)>, precedente: Option<(i64, bool)>) -> Option<Variazione> {
    let ((netto, parziale), (netto_prima, parziale_prima)) = attuale.zip(precedente)?;
    let (delta, per_mille) = delta_e_per_mille(netto, netto_prima);
    Some(Variazione {
        delta,
        per_mille,
        parziale: parziale || parziale_prima,
    })
}

/// Manca il Valore di `mese` di almeno una Voce che in quel mese esiste,
/// con la stessa regola di esistenza di [`parziali`].
fn parziale_del_mese(conn: &Connection, anno: i32, mese: u32) -> Result<bool, Errore> {
    let valori: i64 = conn.query_row(
        "SELECT COUNT(*) FROM valore WHERE anno = ?1 AND mese = ?2",
        params![anno, mese],
        |riga| riga.get(0),
    )?;
    Ok(voci_esistenti(&esistenze(conn)?, mese_assoluto(anno, mese)) > valori)
}

/// Quante Voci esistono nel mese. Ogni Voce con un Valore nel mese vi
/// esiste: il mese è parziale se ne esistono più di quante hanno un Valore.
fn voci_esistenti(esistenze: &HashMap<i64, Esistenza>, mese_assoluto: i64) -> i64 {
    let esistenti = esistenze
        .values()
        .filter(|e| e.esiste_in(mese_assoluto))
        .count();
    i64::try_from(esistenti).expect("Voci entro i64")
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
/// precedente o, se quel dicembre non ha Valori, col primo periodo dell'anno
/// con un netto. Dà anche la [`Partenza`], che le Categorie riusano.
fn sintesi(
    conn: &Connection,
    anno: i32,
    corrente: MeseCorrente,
    periodi: &[PeriodoPatrimonio],
    lati: &[LatoPatrimonio],
) -> Result<Option<(SintesiPatrimonio, Option<Partenza>)>, Errore> {
    let Some(indice) = periodi.iter().rposition(|p| p.netto.is_some()) else {
        return Ok(None);
    };
    let periodo = &periodi[indice];
    let netto = periodo.netto.expect("periodo con netto");
    let totale = |lato, indice: usize| {
        lati.iter()
            .find(|l| l.lato == lato)
            .and_then(|l| l.totali[indice])
            .map(Importo::centesimi)
    };
    let dicembre_precedente = match anno.checked_sub(1) {
        Some(precedente) if !corrente.precede(precedente, 12) => {
            netto_del_mese(conn, precedente, 12)?.map(|netto| (precedente, netto))
        }
        _ => None,
    };
    let primo = periodi
        .iter()
        .position(|p| p.netto.is_some())
        .filter(|&primo| primo < indice);
    let partenza = match (dicembre_precedente, primo) {
        (Some((precedente, netto)), _) => Some(Partenza {
            periodo: None,
            netto,
            attivita: totale_del_mese(conn, precedente, 12, Lato::Attivita)?,
            passivita: totale_del_mese(conn, precedente, 12, Lato::Passivita)?,
            parziale: parziale_del_mese(conn, precedente, 12)?,
        }),
        (None, Some(primo)) => Some(Partenza {
            periodo: Some(primo),
            netto: periodi[primo].netto.expect("periodo con netto"),
            attivita: totale(Lato::Attivita, primo),
            passivita: totale(Lato::Passivita, primo),
            parziale: periodi[primo].parziale,
        }),
        (None, None) => None,
    };
    let variazione_lato = |lato| {
        let partenza = partenza.as_ref()?;
        let prima = match lato {
            Lato::Attivita => partenza.attivita,
            Lato::Passivita => partenza.passivita,
        };
        variazione(
            totale(lato, indice).map(|t| (t, periodo.parziale)),
            prima.map(|t| (t, partenza.parziale)),
        )
    };
    let sintesi = SintesiPatrimonio {
        periodo: u32::try_from(indice).expect("al più 12 periodi"),
        attivita: totale(Lato::Attivita, indice).map(Importo::da_centesimi),
        passivita: totale(Lato::Passivita, indice).map(Importo::da_centesimi),
        netto,
        parziale: periodo.parziale,
        periodo_di_partenza: partenza
            .as_ref()
            .and_then(|p| p.periodo)
            .map(|primo| u32::try_from(primo).expect("al più 12 periodi")),
        netto_di_partenza: partenza.as_ref().map(|p| p.netto),
        variazione: partenza
            .as_ref()
            .and_then(|p| variazione(Some((netto, periodo.parziale)), Some((p.netto, p.parziale)))),
        variazione_attivita: variazione_lato(Lato::Attivita),
        variazione_passivita: variazione_lato(Lato::Passivita),
        serie: periodi.iter().map(|p| p.netto).collect(),
    };
    Ok(Some((sintesi, partenza)))
}

/// Valore, parzialità, Variazione e Peso di ogni Categoria patrimoniale nel
/// periodo `indice` della Sintesi, con la Variazione dalla stessa `partenza`.
fn categorie_nel_periodo(
    conn: &Connection,
    anno: i32,
    periodi: &[PeriodoPatrimonio],
    indice: usize,
    partenza: Option<&Partenza>,
    lati: &mut [LatoPatrimonio],
) -> Result<(), Errore> {
    let dicembre_precedente = match partenza {
        Some(Partenza { periodo: None, .. }) => categorie_del_mese(conn, anno - 1, 12)?,
        _ => HashMap::new(),
    };
    for lato in lati {
        let totale = lato.totali[indice].map(Importo::centesimi);
        for categoria in &mut lato.categorie {
            let valore = categoria.subtotali[indice];
            let parziale = parziale_nel_periodo(categoria, &periodi[indice]);
            let prima = partenza.and_then(|p| match p.periodo {
                None => dicembre_precedente.get(&categoria.id).copied(),
                Some(primo) => categoria.subtotali[primo].map(|v| {
                    (
                        v.centesimi(),
                        parziale_nel_periodo(categoria, &periodi[primo]),
                    )
                }),
            });
            categoria.nel_periodo = Some(CategoriaNelPeriodo {
                valore,
                parziale,
                variazione: variazione(valore.map(|v| (v.centesimi(), parziale)), prima),
                peso_per_mille: valore
                    .zip(totale)
                    .and_then(|(valore, totale)| per_mille(valore.centesimi(), totale)),
            });
        }
    }
    Ok(())
}

/// Una delle Voci mancanti del periodo è della Categoria.
fn parziale_nel_periodo(
    categoria: &CategoriaPatrimonioAnnuale,
    periodo: &PeriodoPatrimonio,
) -> bool {
    categoria
        .voci
        .iter()
        .any(|v| periodo.voci_mancanti.iter().any(|m| m.id == v.id))
}

/// Per ogni Categoria patrimoniale con Valori nel mese, `(valore, parziale)`:
/// la somma dei Valori delle sue Voci e se manca il Valore di una sua Voce
/// che nel mese esiste, con la stessa regola di esistenza di [`parziali`].
fn categorie_del_mese(
    conn: &Connection,
    anno: i32,
    mese: u32,
) -> Result<HashMap<i64, (i64, bool)>, Errore> {
    let mut stmt = conn.prepare(
        "SELECT v.categoria_id, SUM(x.centesimi)
         FROM valore x
         JOIN voce_patrimoniale v ON v.id = x.voce_id
         WHERE x.anno = ?1 AND x.mese = ?2
         GROUP BY v.categoria_id",
    )?;
    let valori: HashMap<i64, i64> = stmt
        .query_map(params![anno, mese], |riga| Ok((riga.get(0)?, riga.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let esistenze = esistenze(conn)?;
    let mese_assoluto = mese_assoluto(anno, mese);
    let mut stmt = conn.prepare(
        "SELECT v.id, v.categoria_id
         FROM voce_patrimoniale v
         WHERE NOT EXISTS (SELECT 1 FROM valore x
                           WHERE x.voce_id = v.id AND x.anno = ?1 AND x.mese = ?2)",
    )?;
    let senza_valore = stmt
        .query_map(params![anno, mese], |riga| {
            Ok((riga.get::<_, i64>(0)?, riga.get::<_, i64>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let parziali: HashSet<i64> = senza_valore
        .into_iter()
        .filter(|(voce, _)| {
            esistenze
                .get(voce)
                .is_some_and(|e| e.esiste_in(mese_assoluto))
        })
        .map(|(_, categoria)| categoria)
        .collect();
    Ok(valori
        .into_iter()
        .map(|(categoria, valore)| (categoria, (valore, parziali.contains(&categoria))))
        .collect())
}

/// Le statistiche annuali di ogni Categoria patrimoniale sui suoi periodi
/// validi: non futuri, con un subtotale e senza sue Voci mancanti.
fn statistiche_categorie(
    anno: i32,
    corrente: MeseCorrente,
    periodi: &[PeriodoPatrimonio],
    lati: &mut [LatoPatrimonio],
) {
    for categoria in lati.iter_mut().flat_map(|l| &mut l.categorie) {
        let validi: Vec<(u32, i64)> = periodi
            .iter()
            .zip(&categoria.subtotali)
            .enumerate()
            .filter(|(_, (periodo, _))| !corrente.precede(anno, periodo.mese))
            .filter(|(_, (periodo, _))| !parziale_nel_periodo(categoria, periodo))
            .filter_map(|(i, (_, subtotale))| {
                let i = u32::try_from(i).expect("al più 12 periodi");
                subtotale.map(|s| (i, s.centesimi()))
            })
            .collect();
        categoria.statistiche = (!validi.is_empty()).then(|| {
            // Il «mese» di `Statistica` qui è la posizione del periodo.
            let s = riepilogo::statistica(validi);
            let estremo = |e: riepilogo::Estremo| EstremoCategoria {
                importo: e.importo,
                periodo: e.mese,
            };
            StatisticheCategoria {
                media: s.media,
                mediana: s.mediana,
                massimo: estremo(s.massimo),
                minimo: estremo(s.minimo),
            }
        });
    }
}

/// Da dove parte la variazione della Sintesi: dicembre dell'anno precedente
/// (`periodo` `None`) o il primo periodo dell'anno con un netto.
struct Partenza {
    periodo: Option<usize>,
    netto: i64,
    attivita: Option<i64>,
    passivita: Option<i64>,
    parziale: bool,
}

/// Il totale di un lato in un mese, in centesimi; `None` se il lato non ha
/// Valori nel mese.
fn totale_del_mese(
    conn: &Connection,
    anno: i32,
    mese: u32,
    lato: Lato,
) -> Result<Option<i64>, Errore> {
    let totale = conn.query_row(
        "SELECT SUM(x.centesimi)
         FROM valore x
         JOIN voce_patrimoniale v ON v.id = x.voce_id
         JOIN categoria_patrimoniale c ON c.id = v.categoria_id
         WHERE x.anno = ?1 AND x.mese = ?2 AND c.lato = ?3",
        params![anno, mese, lato],
        |riga| riga.get(0),
    )?;
    Ok(totale)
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

/// `netto − precedente` in centesimi e, in millesimi del precedente in valore
/// assoluto, la stessa differenza (`None` se il precedente è zero).
fn delta_e_per_mille(netto: i64, precedente: i64) -> (i64, Option<i64>) {
    let delta = netto - precedente;
    (delta, per_mille(delta, precedente.abs()))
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
