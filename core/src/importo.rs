use serde::Serialize;
use ts_rs::TS;

use crate::Errore;

/// Importo in euro, mai negativo, in centesimi interi. Il segno lo decide il
/// Tipo del Movimento o, per un Valore, il lato della Categoria patrimoniale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, TS)]
#[ts(export)]
pub struct Importo(i64);

impl Importo {
    pub fn centesimi(self) -> i64 {
        self.0
    }

    pub(crate) fn da_centesimi(centesimi: i64) -> Self {
        Self(centesimi)
    }

    /// Interpreta l'importo digitato dall'utente, in formato italiano.
    ///
    /// - Spazi e `€` sono ignorati; il segno meno è rifiutato.
    /// - Con la virgola, la virgola è il decimale e i punti separano le
    ///   migliaia (`1.234,5`).
    /// - Senza virgola, gruppi da tre dopo il punto sono migliaia (`1.234`),
    ///   altrimenti il punto è il decimale (`1.5`).
    /// - Al massimo due decimali, al massimo [`Importo::MASSIMO`].
    /// - Zero è rifiutato: un Movimento sposta sempre del denaro.
    pub fn da_testo(testo: &str) -> Result<Self, Errore> {
        let importo = Self::da_testo_anche_zero(testo)?;
        if importo.0 == 0 {
            return Err(Errore::ImportoZero);
        }
        Ok(importo)
    }

    /// Come [`Importo::da_testo`], ma zero è ammesso (il Valore di un conto
    /// svuotato ma ancora aperto).
    pub(crate) fn da_testo_anche_zero(testo: &str) -> Result<Self, Errore> {
        let pulito: String = testo
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '€')
            .collect();
        if pulito.is_empty() {
            return Err(Errore::ImportoMancante);
        }
        if pulito.starts_with('-') {
            return Err(Errore::ImportoNegativo);
        }

        let (interi, decimali) = if let Some((interi, decimali)) = pulito.split_once(',') {
            if !(solo_cifre(interi) || a_gruppi_di_migliaia(interi))
                || !solo_cifre_o_vuoto(decimali)
            {
                return Err(Errore::ImportoNonValido);
            }
            (interi.replace('.', ""), decimali)
        } else if a_gruppi_di_migliaia(&pulito) {
            (pulito.replace('.', ""), "")
        } else {
            let (interi, decimali) = pulito.split_once('.').unwrap_or((&pulito, ""));
            if !solo_cifre(interi) || !solo_cifre_o_vuoto(decimali) {
                return Err(Errore::ImportoNonValido);
            }
            (interi.to_owned(), decimali)
        };

        if decimali.len() > 2 {
            return Err(Errore::ImportoTroppiDecimali);
        }
        let interi = interi.trim_start_matches('0');
        // 12 cifre bastano a superare il massimo senza rischiare overflow
        if interi.len() > 12 {
            return Err(Errore::ImportoTroppoGrande);
        }
        let euro: i64 = if interi.is_empty() {
            0
        } else {
            interi.parse().map_err(|_| Errore::ImportoNonValido)?
        };
        let cent: i64 = format!("{decimali:0<2}")
            .parse()
            .map_err(|_| Errore::ImportoNonValido)?;
        let centesimi = euro * 100 + cent;

        if centesimi > Self::MASSIMO.0 {
            return Err(Errore::ImportoTroppoGrande);
        }
        Ok(Self(centesimi))
    }

    /// 999.999.999,99 €.
    pub const MASSIMO: Importo = Importo(99_999_999_999);
}

fn solo_cifre(testo: &str) -> bool {
    !testo.is_empty() && solo_cifre_o_vuoto(testo)
}

fn solo_cifre_o_vuoto(testo: &str) -> bool {
    testo.bytes().all(|b| b.is_ascii_digit())
}

/// `1.234`, `12.345.678`: un primo gruppo da 1-3 cifre, poi gruppi da 3.
fn a_gruppi_di_migliaia(testo: &str) -> bool {
    let mut gruppi = testo.split('.');
    let primo = gruppi.next().unwrap_or_default();
    let mut altri = gruppi.peekable();
    altri.peek().is_some()
        && solo_cifre(primo)
        && primo.len() <= 3
        && altri.all(|g| g.len() == 3 && solo_cifre(g))
}
