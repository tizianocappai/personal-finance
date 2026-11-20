use serde::{Serialize, Serializer};
use ts_rs::TS;

use crate::{Lato, Tipo};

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
    NomeCategoriaDuplicato { tipo: Tipo, nome: String },

    #[error(
        "Esiste già una categoria di {tipo} chiamata «{nome}», archiviata: riattivala invece di ricrearla."
    )]
    NomeCategoriaDuplicatoArchiviata { tipo: Tipo, nome: String },

    // Conto
    #[error("Conto non trovato.")]
    ContoNonTrovato,
    #[error("Esiste già un conto chiamato «{nome}».")]
    NomeContoDuplicato { nome: String },
    #[error("Esiste già un conto chiamato «{nome}», archiviato: riattivalo invece di ricrearlo.")]
    NomeContoDuplicatoArchiviato { nome: String },
    #[error("Conto archiviato: scegline uno attivo.")]
    ContoArchiviato,

    // Categoria patrimoniale
    #[error("Categoria patrimoniale non trovata.")]
    CategoriaPatrimonialeNonTrovata,
    #[error("Esiste già una categoria patrimoniale chiamata «{nome}».")]
    NomeCategoriaPatrimonialeDuplicato { nome: String },
    #[error(
        "Esiste già una categoria patrimoniale chiamata «{nome}», archiviata: riattivala invece di ricrearla."
    )]
    NomeCategoriaPatrimonialeDuplicatoArchiviata { nome: String },
    #[error("Categoria patrimoniale archiviata: scegline una attiva.")]
    CategoriaPatrimonialeArchiviata,
    #[error(
        "«{nome}» ha {}: archiviala quando tutte le sue voci sono chiuse.",
        conteggio_voci(*voci, "voce", "voci")
    )]
    CategoriaPatrimonialeInUso { nome: String, voci: u32 },
    #[error(
        "«{nome}» ha {}: archiviala quando tutte le sue voci sono chiuse.",
        conteggio_voci(*voci_aperte, "voce aperta", "voci aperte")
    )]
    CategoriaPatrimonialeConVociAperte { nome: String, voci_aperte: u32 },

    // Voce patrimoniale
    #[error("Voce patrimoniale non trovata.")]
    VocePatrimonialeNonTrovata,
    #[error("Esiste già una voce patrimoniale chiamata «{nome}».")]
    NomeVocePatrimonialeDuplicato { nome: String },
    #[error(
        "Esiste già una voce patrimoniale chiamata «{nome}», chiusa: riaprila invece di ricrearla."
    )]
    NomeVocePatrimonialeDuplicatoChiusa { nome: String },
    #[error(
        "«{categoria}» è una categoria patrimoniale delle {}: una voce si sposta solo tra categorie dello stesso lato.",
        nome_lato(*lato)
    )]
    SpostamentoVoceAltroLato { categoria: String, lato: Lato },
    #[error(
        "«{categoria}» è archiviata: riattivala o sposta la voce in una categoria patrimoniale attiva prima di riaprirla."
    )]
    RiaperturaVoceInCategoriaArchiviata { categoria: String },
    #[error(
        "«{nome}» ha {}: per toglierla dagli anni successivi chiudila.",
        conteggio_voci(*valori, "valore", "valori")
    )]
    VocePatrimonialeConValori { nome: String, valori: u32 },

    // Valore (il mese fuori intervallo è [`Errore::MeseNonValido`])
    #[error(
        "Il valore è sempre positivo, anche per le passività: il lato lo decide la categoria patrimoniale."
    )]
    ValoreNegativo,

    // Movimento
    #[error("Movimento non trovato.")]
    MovimentoNonTrovato,
    #[error("Inserisci una data valida.")]
    DataNonValida,
    #[error("Categoria archiviata: scegline una attiva.")]
    CategoriaArchiviata,
    #[error("«{nome}» è una categoria di {tipo}.")]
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

    // Filtri e Valori
    #[error("Il mese va da 1 a 12.")]
    MeseNonValido,
    #[error("Un trimestre finisce a marzo, giugno, settembre o dicembre.")]
    MeseNonFineTrimestre,

    // Eliminazione e riassegnazione di Categoria
    #[error(
        "«{nome}» ha {}: archiviala per non usarla più, oppure riassegna prima i movimenti.",
        conteggio_movimenti(*movimenti)
    )]
    CategoriaInUso { nome: String, movimenti: u32 },

    // Eliminazione di Conto
    #[error(
        "«{nome}» ha {}: archivialo per non usarlo più, oppure riassegna prima i movimenti.",
        conteggio_movimenti(*movimenti)
    )]
    ContoInUso { nome: String, movimenti: u32 },

    // Riassegnazione di Conto
    #[error("Scegli un conto diverso da quello di partenza.")]
    RiassegnazioneVersoStessoConto,

    // Backup
    #[error("Backup non salvato: controlla che la cartella esista e sia scrivibile.")]
    BackupNonSalvato,
    #[error("Scegli un altro file: questo contiene i dati dell'app.")]
    BackupSuiDatiDellApp,
    #[error("Il file scelto non è un Backup di questa app: i dati attuali non sono cambiati.")]
    BackupNonValido,
    #[error("Il Backup viene da una versione più recente dell'app: aggiorna l'app e riprova.")]
    BackupPiuRecente,
    #[error("Backup non importato: i dati attuali non sono cambiati.")]
    BackupNonImportato,
    #[error("L'import di un Backup non è disponibile per il database in memoria.")]
    ImportNonDisponibile,
    #[error("Non c'è alcun import da annullare: i dati attuali non sono cambiati.")]
    NessunImportDaAnnullare,
    #[error("I dati non sono più leggibili da questa sessione: riavvia l'app.")]
    DatiNonDisponibili,
}

/// "1 movimento", "3 movimenti".
fn conteggio_movimenti(movimenti: u32) -> String {
    if movimenti == 1 {
        "1 movimento".into()
    } else {
        format!("{movimenti} movimenti")
    }
}

/// "attività", "passività": il lato come si legge in una frase.
fn nome_lato(lato: Lato) -> &'static str {
    match lato {
        Lato::Attivita => "attività",
        Lato::Passivita => "passività",
    }
}

/// "1 voce", "3 voci aperte", "2 valori".
fn conteggio_voci(voci: u32, singolare: &str, plurale: &str) -> String {
    if voci == 1 {
        format!("1 {singolare}")
    } else {
        format!("{voci} {plurale}")
    }
}

/// Codice stabile, su cui il frontend può fare `switch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CodiceErrore {
    Database,
    CategoriaNonTrovata,
    NomeVuoto,
    NomeCategoriaDuplicato,
    NomeCategoriaDuplicatoArchiviata,
    // Conto
    ContoNonTrovato,
    NomeContoDuplicato,
    NomeContoDuplicatoArchiviato,
    ContoArchiviato,
    // Categoria patrimoniale
    CategoriaPatrimonialeNonTrovata,
    NomeCategoriaPatrimonialeDuplicato,
    NomeCategoriaPatrimonialeDuplicatoArchiviata,
    CategoriaPatrimonialeArchiviata,
    CategoriaPatrimonialeInUso,
    CategoriaPatrimonialeConVociAperte,
    // Voce patrimoniale
    VocePatrimonialeNonTrovata,
    NomeVocePatrimonialeDuplicato,
    NomeVocePatrimonialeDuplicatoChiusa,
    SpostamentoVoceAltroLato,
    RiaperturaVoceInCategoriaArchiviata,
    VocePatrimonialeConValori,
    // Valore
    ValoreNegativo,
    // Movimento
    MovimentoNonTrovato,
    DataNonValida,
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
    // Filtri
    MeseNonValido,
    MeseNonFineTrimestre,
    // Eliminazione e riassegnazione di Categoria
    CategoriaInUso,
    // Eliminazione di Conto
    ContoInUso,
    // Riassegnazione di Conto
    RiassegnazioneVersoStessoConto,
    // Backup
    BackupNonSalvato,
    BackupSuiDatiDellApp,
    BackupNonValido,
    BackupPiuRecente,
    BackupNonImportato,
    ImportNonDisponibile,
    NessunImportDaAnnullare,
    DatiNonDisponibili,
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
            Errore::NomeCategoriaDuplicato { .. } => CodiceErrore::NomeCategoriaDuplicato,
            Errore::NomeCategoriaDuplicatoArchiviata { .. } => {
                CodiceErrore::NomeCategoriaDuplicatoArchiviata
            }
            // Conto
            Errore::ContoNonTrovato => CodiceErrore::ContoNonTrovato,
            Errore::NomeContoDuplicato { .. } => CodiceErrore::NomeContoDuplicato,
            Errore::NomeContoDuplicatoArchiviato { .. } => {
                CodiceErrore::NomeContoDuplicatoArchiviato
            }
            Errore::ContoArchiviato => CodiceErrore::ContoArchiviato,
            // Categoria patrimoniale
            Errore::CategoriaPatrimonialeNonTrovata => {
                CodiceErrore::CategoriaPatrimonialeNonTrovata
            }
            Errore::NomeCategoriaPatrimonialeDuplicato { .. } => {
                CodiceErrore::NomeCategoriaPatrimonialeDuplicato
            }
            Errore::NomeCategoriaPatrimonialeDuplicatoArchiviata { .. } => {
                CodiceErrore::NomeCategoriaPatrimonialeDuplicatoArchiviata
            }
            Errore::CategoriaPatrimonialeArchiviata => {
                CodiceErrore::CategoriaPatrimonialeArchiviata
            }
            Errore::CategoriaPatrimonialeInUso { .. } => CodiceErrore::CategoriaPatrimonialeInUso,
            Errore::CategoriaPatrimonialeConVociAperte { .. } => {
                CodiceErrore::CategoriaPatrimonialeConVociAperte
            }
            // Voce patrimoniale
            Errore::VocePatrimonialeNonTrovata => CodiceErrore::VocePatrimonialeNonTrovata,
            Errore::NomeVocePatrimonialeDuplicato { .. } => {
                CodiceErrore::NomeVocePatrimonialeDuplicato
            }
            Errore::NomeVocePatrimonialeDuplicatoChiusa { .. } => {
                CodiceErrore::NomeVocePatrimonialeDuplicatoChiusa
            }
            Errore::SpostamentoVoceAltroLato { .. } => CodiceErrore::SpostamentoVoceAltroLato,
            Errore::RiaperturaVoceInCategoriaArchiviata { .. } => {
                CodiceErrore::RiaperturaVoceInCategoriaArchiviata
            }
            Errore::VocePatrimonialeConValori { .. } => CodiceErrore::VocePatrimonialeConValori,
            // Valore
            Errore::ValoreNegativo => CodiceErrore::ValoreNegativo,
            // Movimento
            Errore::MovimentoNonTrovato => CodiceErrore::MovimentoNonTrovato,
            Errore::DataNonValida => CodiceErrore::DataNonValida,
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
            // Filtri
            Errore::MeseNonValido => CodiceErrore::MeseNonValido,
            Errore::MeseNonFineTrimestre => CodiceErrore::MeseNonFineTrimestre,
            // Eliminazione e riassegnazione di Categoria
            Errore::CategoriaInUso { .. } => CodiceErrore::CategoriaInUso,
            // Eliminazione di Conto
            Errore::ContoInUso { .. } => CodiceErrore::ContoInUso,
            // Riassegnazione di Conto
            Errore::RiassegnazioneVersoStessoConto => CodiceErrore::RiassegnazioneVersoStessoConto,
            // Backup
            Errore::BackupNonSalvato => CodiceErrore::BackupNonSalvato,
            Errore::BackupSuiDatiDellApp => CodiceErrore::BackupSuiDatiDellApp,
            Errore::BackupNonValido => CodiceErrore::BackupNonValido,
            Errore::BackupPiuRecente => CodiceErrore::BackupPiuRecente,
            Errore::BackupNonImportato => CodiceErrore::BackupNonImportato,
            Errore::ImportNonDisponibile => CodiceErrore::ImportNonDisponibile,
            Errore::NessunImportDaAnnullare => CodiceErrore::NessunImportDaAnnullare,
            Errore::DatiNonDisponibili => CodiceErrore::DatiNonDisponibili,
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
