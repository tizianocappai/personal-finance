//! Riepilogo annuale: totali per mese e per Categoria di un anno solare.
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

/// Riga di un `GROUP BY` per Categoria; `mese` è 0 per l'anno intero.
struct Somma {
    mese: u32,
    categoria_id: i64,
    tipo: Tipo,
    movimenti: u32,
    centesimi: i64,
}

pub(crate) fn annuale(conn: &Connection, anno: i32) -> Result<RiepilogoAnnuale, Errore> {
    let dal = format!("{anno:04}-01-01");
    let al = format!("{:04}-01-01", anno + 1);
    let per_mese = somme(conn, "CAST(substr(m.data, 6, 2) AS INTEGER)", &dal, &al)?;
    let per_anno = somme(conn, "0", &dal, &al)?;

    let mut progressivo = 0;
    let mesi = (1..=12)
        .map(|mese| {
            let righe: Vec<&Somma> = per_mese.iter().filter(|s| s.mese == mese).collect();
            let periodo = Periodo::da_somme(&righe);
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

    let righe: Vec<&Somma> = per_anno.iter().collect();
    let periodo = Periodo::da_somme(&righe);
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
    })
}

/// Somme per (periodo, Categoria) nell'intervallo `[dal, al)`, già nell'ordine
/// delle ripartizioni. `periodo` è l'espressione SQL del raggruppamento.
fn somme(conn: &Connection, periodo: &str, dal: &str, al: &str) -> Result<Vec<Somma>, Errore> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {periodo} AS mese, m.categoria_id, m.tipo,
                COUNT(*) AS movimenti, SUM(m.importo_centesimi) AS centesimi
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
                movimenti: riga.get("movimenti")?,
                centesimi: riga.get("centesimi")?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(somme)
}

/// Totali per Tipo di un periodo, dalle somme per Categoria (interi).
struct Periodo {
    movimenti: u32,
    entrate: i64,
    uscite: i64,
}

impl Periodo {
    fn da_somme(righe: &[&Somma]) -> Self {
        let del_tipo = |tipo| {
            righe
                .iter()
                .filter(|s| s.tipo == tipo)
                .map(|s| s.centesimi)
                .sum()
        };
        Self {
            movimenti: righe.iter().map(|s| s.movimenti).sum(),
            entrate: del_tipo(Tipo::Entrata),
            uscite: del_tipo(Tipo::Uscita),
        }
    }

    fn saldo(&self) -> i64 {
        self.entrate - self.uscite
    }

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
