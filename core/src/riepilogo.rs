//! Riepilogo annuale: totali per mese, per Categoria e per Conto di un anno solare.
//! Tutte le somme sono `GROUP BY` in SQL su centesimi interi; il frontend
//! non aggrega nulla (lo stesso dato alimenta tabella e grafico).

use rusqlite::{Connection, params};
use serde::Serialize;
use ts_rs::TS;

use crate::{Errore, Importo, Tipo};

/// Il Riepilogo annuale di un anno: dodici mesi e il totale dell'anno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RiepilogoAnnuale {
    pub anno: i32,
    /// Sempre 12, da gennaio (`mese` 1) a dicembre (`mese` 12), anche vuoti.
    pub mesi: Vec<MeseRiepilogo>,
    pub totale: TotaleRiepilogo,
    /// Ripartizione dell'anno per Conto (vedi [`VoceConto`]).
    pub conti: Vec<VoceConto>,
}

/// Totali di un mese. Un mese senza Movimenti ha tutto a zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MeseRiepilogo {
    /// 1–12.
    pub mese: u32,
    pub movimenti: u32,
    pub entrate: Importo,
    pub uscite: Importo,
    /// Entrate − Uscite del mese, in centesimi.
    pub saldo: i64,
    /// Somma dei saldi da gennaio a questo mese compreso, in centesimi.
    pub progressivo: i64,
    /// Ripartizione per Categoria (vedi [`VoceCategoria`]).
    pub categorie: Vec<VoceCategoria>,
}

/// Totali dell'anno intero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TotaleRiepilogo {
    pub movimenti: u32,
    pub entrate: Importo,
    pub uscite: Importo,
    /// Entrate − Uscite dell'anno, in centesimi.
    pub saldo: i64,
    /// Ripartizione per Categoria sull'anno (vedi [`VoceCategoria`]).
    pub categorie: Vec<VoceCategoria>,
}

/// Quanto pesa una Categoria in un periodo. Nelle ripartizioni compaiono solo
/// le Categorie con Movimenti nel periodo (archiviate comprese), prima le
/// Entrate poi le Uscite, per importo decrescente e poi per nome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VoceCategoria {
    pub categoria_id: i64,
    pub tipo: Tipo,
    pub importo: Importo,
    /// Percentuale (0–100, arrotondata) sul totale del suo Tipo nel periodo.
    pub quota: u32,
}

/// Quanto è passato da un Conto nell'anno. Nella ripartizione compaiono solo i
/// Conti con Movimenti nell'anno (archiviati compresi), per Uscite decrescenti
/// e poi per nome; la voce senza Conto, se c'è, è l'ultima.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VoceConto {
    /// `None` per i Movimenti senza Conto.
    pub conto_id: Option<i64>,
    pub entrate: Importo,
    pub uscite: Importo,
    /// Entrate − Uscite, in centesimi.
    pub saldo: i64,
}

/// Riga di un `GROUP BY` per Categoria; `mese` è 0 per l'anno intero.
struct Somma {
    mese: u32,
    categoria_id: i64,
    tipo: Tipo,
    centesimi: i64,
}

/// Riga di un `GROUP BY` per periodo: conteggio e totali per Tipo, in centesimi.
#[derive(Clone, Copy, Default)]
struct Periodo {
    mese: u32,
    movimenti: u32,
    entrate: i64,
    uscite: i64,
}

/// Espressioni SQL del raggruppamento: per mese (1–12) o per anno intero (0).
const PER_MESE: &str = "CAST(substr(m.data, 6, 2) AS INTEGER)";
const PER_ANNO: &str = "0";

pub(crate) fn annuale(conn: &Connection, anno: i32) -> Result<RiepilogoAnnuale, Errore> {
    let dal = format!("{anno:04}-01-01");
    let al = format!("{:04}-01-01", anno + 1);
    let somme_mesi = somme(conn, PER_MESE, &dal, &al)?;
    let periodi_mesi = periodi(conn, PER_MESE, &dal, &al)?;

    let mut progressivo = 0;
    let mesi = (1..=12)
        .map(|mese| {
            let periodo = periodi_mesi
                .iter()
                .find(|p| p.mese == mese)
                .copied()
                .unwrap_or_default();
            let righe: Vec<&Somma> = somme_mesi.iter().filter(|s| s.mese == mese).collect();
            progressivo += periodo.saldo();
            MeseRiepilogo {
                mese,
                movimenti: periodo.movimenti,
                entrate: Importo::da_centesimi(periodo.entrate),
                uscite: Importo::da_centesimi(periodo.uscite),
                saldo: periodo.saldo(),
                progressivo,
                categorie: periodo.voci(&righe),
            }
        })
        .collect();

    let somme_anno = somme(conn, PER_ANNO, &dal, &al)?;
    let periodo = periodi(conn, PER_ANNO, &dal, &al)?
        .pop()
        .unwrap_or_default();
    let righe: Vec<&Somma> = somme_anno.iter().collect();
    Ok(RiepilogoAnnuale {
        anno,
        mesi,
        totale: TotaleRiepilogo {
            movimenti: periodo.movimenti,
            entrate: Importo::da_centesimi(periodo.entrate),
            uscite: Importo::da_centesimi(periodo.uscite),
            saldo: periodo.saldo(),
            categorie: periodo.voci(&righe),
        },
        conti: conti(conn, &dal, &al)?,
    })
}

/// Ripartizione per Conto dei Movimenti in `[dal, al)`, già ordinata.
fn conti(conn: &Connection, dal: &str, al: &str) -> Result<Vec<VoceConto>, Errore> {
    let mut stmt = conn.prepare(
        "SELECT m.conto_id,
                COALESCE(SUM(CASE WHEN m.tipo = 'entrata' THEN m.importo_centesimi END), 0) AS entrate,
                COALESCE(SUM(CASE WHEN m.tipo = 'uscita' THEN m.importo_centesimi END), 0) AS uscite
         FROM movimento m LEFT JOIN conto c ON c.id = m.conto_id
         WHERE m.data >= ?1 AND m.data < ?2
         GROUP BY m.conto_id
         ORDER BY m.conto_id IS NULL, uscite DESC, c.nome_chiave, c.id",
    )?;
    let voci = stmt
        .query_map(params![dal, al], |riga| {
            let entrate: i64 = riga.get("entrate")?;
            let uscite: i64 = riga.get("uscite")?;
            Ok(VoceConto {
                conto_id: riga.get("conto_id")?,
                entrate: Importo::da_centesimi(entrate),
                uscite: Importo::da_centesimi(uscite),
                saldo: entrate - uscite,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(voci)
}

/// Somme per (periodo, Categoria) nell'intervallo `[dal, al)`, già nell'ordine
/// delle ripartizioni. `periodo` è l'espressione SQL del raggruppamento.
fn somme(conn: &Connection, periodo: &str, dal: &str, al: &str) -> Result<Vec<Somma>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {periodo} AS mese, m.categoria_id, m.tipo,
                SUM(m.importo_centesimi) AS centesimi
         FROM movimento m JOIN categoria c ON c.id = m.categoria_id
         WHERE m.data >= ?1 AND m.data < ?2
         GROUP BY mese, m.categoria_id
         ORDER BY mese, m.tipo = 'uscita', centesimi DESC, c.nome_chiave, c.id"
    ))?;
    let somme = stmt
        .query_map(params![dal, al], |riga| {
            Ok(Somma {
                mese: riga.get("mese")?,
                categoria_id: riga.get("categoria_id")?,
                tipo: riga.get("tipo")?,
                centesimi: riga.get("centesimi")?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(somme)
}

/// Conteggio e totali per Tipo di ogni periodo con Movimenti in `[dal, al)`.
fn periodi(conn: &Connection, periodo: &str, dal: &str, al: &str) -> Result<Vec<Periodo>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {periodo} AS mese, COUNT(*) AS movimenti,
                COALESCE(SUM(CASE WHEN m.tipo = 'entrata' THEN m.importo_centesimi END), 0) AS entrate,
                COALESCE(SUM(CASE WHEN m.tipo = 'uscita' THEN m.importo_centesimi END), 0) AS uscite
         FROM movimento m
         WHERE m.data >= ?1 AND m.data < ?2
         GROUP BY mese"
    ))?;
    let periodi = stmt
        .query_map(params![dal, al], |riga| {
            Ok(Periodo {
                mese: riga.get("mese")?,
                movimenti: riga.get("movimenti")?,
                entrate: riga.get("entrate")?,
                uscite: riga.get("uscite")?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(periodi)
}

impl Periodo {
    fn saldo(&self) -> i64 {
        self.entrate - self.uscite
    }

    /// Ripartizione per Categoria: quota sul totale del Tipo nel periodo.
    fn voci(&self, righe: &[&Somma]) -> Vec<VoceCategoria> {
        righe
            .iter()
            .map(|s| {
                let totale = match s.tipo {
                    Tipo::Entrata => self.entrate,
                    Tipo::Uscita => self.uscite,
                };
                VoceCategoria {
                    categoria_id: s.categoria_id,
                    tipo: s.tipo,
                    importo: Importo::da_centesimi(s.centesimi),
                    quota: percentuale(s.centesimi, totale),
                }
            })
            .collect()
    }
}

/// `parte / totale` in percento, arrotondato al più vicino (metà per eccesso),
/// in aritmetica intera. `totale` > 0 quando c'è almeno una parte.
fn percentuale(parte: i64, totale: i64) -> u32 {
    if totale == 0 {
        return 0;
    }
    ((parte * 200 + totale) / (totale * 2)) as u32
}
