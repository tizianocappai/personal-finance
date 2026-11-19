use serde::{Serialize, Serializer};
use ts_rs::TS;

use crate::Tipo;

/// Errori di dominio. Ogni variante ha un [`CodiceErrore`] stabile e un
/// messaggio in italiano; verso il frontend viaggia come [`ErroreApp`].
#[derive(Debug, thiserror::Error)]
pub enum Errore {
    #[error("Errore del database: {0}")]
    Database(#[from] rusqlite::Error),

    // Movimento
    #[error("Inserisci una data valida.")]
    DataNonValida,
    #[error("Scegli una categoria.")]
    CategoriaInesistente,
    #[error("Categoria archiviata: scegline una attiva.")]
    CategoriaArchiviata,
    #[error("«{nome}» è una categoria di {}.", etichetta_tipo(*.tipo))]
    CategoriaDiAltroTipo { nome: String, tipo: Tipo },
    #[error("Inserisci un importo.")]
    ImportoMancante,
    #[error("Importo non valido: usa il formato 1.234,56")]
    ImportoNonValido,
    #[error("L'importo è sempre positivo: il segno lo decide il Tipo.")]
    ImportoNegativo,
    #[error("L'importo deve essere maggiore di zero.")]
    ImportoZero,
    #[error("Al massimo due decimali.")]
    ImportoTroppiDecimali,
    #[error("Massimo 999.999.999,99 €.")]
    ImportoTroppoGrande,
    #[error("La descrizione sta su una sola riga.")]
    DescrizioneSuPiuRighe,
    #[error("Massimo 200 caratteri (ora {lunghezza}).")]
    DescrizioneTroppoLunga { lunghezza: usize },
}

fn etichetta_tipo(tipo: Tipo) -> &'static str {
    match tipo {
        Tipo::Entrata => "Entrata",
        Tipo::Uscita => "Uscita",
    }
}

/// Codice stabile, su cui il frontend può fare `switch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CodiceErrore {
    Database,
    // Movimento
    DataNonValida,
    CategoriaInesistente,
    CategoriaArchiviata,
    CategoriaDiAltroTipo,
    ImportoMancante,
    ImportoNonValido,
    ImportoNegativo,
    ImportoZero,
    ImportoTroppiDecimali,
    ImportoTroppoGrande,
    DescrizioneSuPiuRighe,
    DescrizioneTroppoLunga,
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
            // Movimento
            Errore::DataNonValida => CodiceErrore::DataNonValida,
            Errore::CategoriaInesistente => CodiceErrore::CategoriaInesistente,
            Errore::CategoriaArchiviata => CodiceErrore::CategoriaArchiviata,
            Errore::CategoriaDiAltroTipo { .. } => CodiceErrore::CategoriaDiAltroTipo,
            Errore::ImportoMancante => CodiceErrore::ImportoMancante,
            Errore::ImportoNonValido => CodiceErrore::ImportoNonValido,
            Errore::ImportoNegativo => CodiceErrore::ImportoNegativo,
            Errore::ImportoZero => CodiceErrore::ImportoZero,
            Errore::ImportoTroppiDecimali => CodiceErrore::ImportoTroppiDecimali,
            Errore::ImportoTroppoGrande => CodiceErrore::ImportoTroppoGrande,
            Errore::DescrizioneSuPiuRighe => CodiceErrore::DescrizioneSuPiuRighe,
            Errore::DescrizioneTroppoLunga { .. } => CodiceErrore::DescrizioneTroppoLunga,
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
