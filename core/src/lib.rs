//! Dominio delle finanze personali.
//!
//! Unico punto d'ingresso: [`Finanze`], la facciata che possiede la connessione
//! SQLite. Nessuna dipendenza da Tauri: la UI chiama questa facciata tramite
//! comandi sottili.

mod categoria;
mod errore;
mod schema;

use std::path::Path;

use rusqlite::Connection;

pub use categoria::{Categoria, Tipo};
pub use errore::{CodiceErrore, Errore, ErroreApp};

/// Facciata del dominio. Si apre su un file o in memoria.
pub struct Finanze {
    conn: Connection,
}

impl Finanze {
    /// Apre (o crea) il database nel file indicato, applicando le migrazioni.
    pub fn apri(path: impl AsRef<Path>) -> Result<Self, Errore> {
        Self::da_connessione(Connection::open(path)?)
    }

    /// Apre un database nuovo in memoria (usato nei test).
    pub fn in_memoria() -> Result<Self, Errore> {
        Self::da_connessione(Connection::open_in_memory()?)
    }

    fn da_connessione(mut conn: Connection) -> Result<Self, Errore> {
        schema::prepara(&mut conn)?;
        Ok(Self { conn })
    }

    /// Tutte le Categorie, ordinate per Tipo (prima Entrata) e poi per nome.
    pub fn elenca_categorie(&self) -> Result<Vec<Categoria>, Errore> {
        categoria::elenca(&self.conn)
    }
}
