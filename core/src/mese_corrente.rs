//! Il mese della data locale, deciso dal frontend: separa i mesi chiusi
//! (Statistiche mensili) e i periodi futuri (Patrimonio).

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy)]
pub(crate) struct MeseCorrente {
    pub anno: i32,
    pub mese: u32,
}

impl MeseCorrente {
    /// Il mese `mese` di `anno` viene dopo il mese corrente: è futuro.
    pub(crate) fn precede(self, anno: i32, mese: u32) -> bool {
        (self.anno, self.mese) < (anno, mese)
    }

    /// Quanti mesi di `anno` sono chiusi, cioè già terminati: 0–12.
    pub(crate) fn mesi_chiusi(self, anno: i32) -> u32 {
        match anno.cmp(&self.anno) {
            Ordering::Less => 12,
            Ordering::Equal => self.mese.saturating_sub(1).min(12),
            Ordering::Greater => 0,
        }
    }
}
