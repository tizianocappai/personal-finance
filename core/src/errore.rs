use serde::{Serialize, Serializer};
use ts_rs::TS;

/// Errori di dominio. Ogni variante ha un [`CodiceErrore`] stabile e un
/// messaggio in italiano; verso il frontend viaggia come [`ErroreApp`].
#[derive(Debug, thiserror::Error)]
pub enum Errore {
    #[error("Errore del database: {0}")]
    Database(#[from] rusqlite::Error),
}

/// Codice stabile, su cui il frontend può fare `switch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CodiceErrore {
    Database,
}

/// Forma serializzata di [`Errore`] (quella che riceve il frontend).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ErroreApp {
    pub codice: CodiceErrore,
    pub messaggio: String,
}

impl Errore {
    pub fn codice(&self) -> CodiceErrore {
        match self {
            Errore::Database(_) => CodiceErrore::Database,
        }
    }
}

impl From<&Errore> for ErroreApp {
    fn from(errore: &Errore) -> Self {
        Self {
            codice: errore.codice(),
            messaggio: errore.to_string(),
        }
    }
}

impl Serialize for Errore {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        ErroreApp::from(self).serialize(serializer)
    }
}
