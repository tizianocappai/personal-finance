use serde::{Serialize, Serializer};
use ts_rs::TS;

use crate::Tipo;

/// Errori di dominio. Ogni variante ha un [`CodiceErrore`] stabile e un
/// messaggio in italiano; verso il frontend viaggia come [`ErroreApp`].
#[derive(Debug, thiserror::Error)]
pub enum Errore {
    #[error("Errore del database: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Categoria non trovata.")]
    CategoriaNonTrovata,

    #[error("Inserisci un nome.")]
    NomeVuoto,

    #[error("Esiste già una categoria di {tipo} chiamata «{nome}».")]
    NomeDuplicato { tipo: Tipo, nome: String },

    #[error(
        "Esiste già una categoria di {tipo} chiamata «{nome}», archiviata: riattivala invece di ricrearla."
    )]
    NomeDuplicatoArchiviata { tipo: Tipo, nome: String },
}

/// Codice stabile, su cui il frontend può fare `switch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CodiceErrore {
    Database,
    CategoriaNonTrovata,
    NomeVuoto,
    NomeDuplicato,
    NomeDuplicatoArchiviata,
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
            Errore::CategoriaNonTrovata => CodiceErrore::CategoriaNonTrovata,
            Errore::NomeVuoto => CodiceErrore::NomeVuoto,
            Errore::NomeDuplicato { .. } => CodiceErrore::NomeDuplicato,
            Errore::NomeDuplicatoArchiviata { .. } => CodiceErrore::NomeDuplicatoArchiviata,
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
