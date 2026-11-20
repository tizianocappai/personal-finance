//! Patrimonio annuale: il modello già pronto da mostrare nella pagina
//! Patrimonio, unica fonte della tabella (ADR 0004).

use rusqlite::{Connection, params};
use serde::Serialize;
use ts_rs::TS;

use crate::{Errore, Lato};

/// Il Patrimonio di un anno: i periodi (colonne) e, per lato, le Categorie
/// patrimoniali con le loro Voci (righe).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PatrimonioAnnuale {
    pub anno: i32,
    /// Le colonne della tabella: 12 mesi, da gennaio a dicembre.
    pub periodi: Vec<PeriodoPatrimonio>,
    /// Sempre entrambi: prima le Attività, poi le Passività.
    pub lati: Vec<LatoPatrimonio>,
}

/// Una colonna della tabella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PeriodoPatrimonio {
    /// Mese di riferimento, 1–12: quello di cui la colonna mostra i Valori.
    pub mese: u32,
}

/// Un lato del Patrimonio con le sue Categorie patrimoniali mostrate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LatoPatrimonio {
    pub lato: Lato,
    /// Solo le Categorie con almeno una Voce mostrata, in ordine alfabetico.
    pub categorie: Vec<CategoriaPatrimonioAnnuale>,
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
}

/// Una riga della tabella.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VocePatrimonioAnnuale {
    pub id: i64,
    pub nome: String,
    pub chiusa: bool,
}

pub(crate) fn annuale(conn: &Connection, anno: i32) -> Result<PatrimonioAnnuale, Errore> {
    let mut lati: Vec<LatoPatrimonio> = [Lato::Attivita, Lato::Passivita]
        .into_iter()
        .map(|lato| LatoPatrimonio {
            lato,
            categorie: Vec::new(),
        })
        .collect();

    let mut stmt = conn.prepare(
        "SELECT c.lato, c.id AS categoria_id, c.nome AS categoria_nome, c.archiviata,
                v.id, v.nome, v.chiusa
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
        let categorie = &mut lati
            .iter_mut()
            .find(|l| l.lato == lato)
            .expect("entrambi i lati presenti")
            .categorie;
        if categorie.last().is_none_or(|c| c.id != categoria_id) {
            categorie.push(CategoriaPatrimonioAnnuale {
                id: categoria_id,
                nome: riga.get("categoria_nome")?,
                archiviata: riga.get("archiviata")?,
                voci: Vec::new(),
            });
        }
        let categoria = categorie.last_mut().expect("appena aggiunta");
        categoria.voci.push(VocePatrimonioAnnuale {
            id: riga.get("id")?,
            nome: riga.get("nome")?,
            chiusa: riga.get("chiusa")?,
        });
    }

    Ok(PatrimonioAnnuale {
        anno,
        periodi: (1..=12).map(|mese| PeriodoPatrimonio { mese }).collect(),
        lati,
    })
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
