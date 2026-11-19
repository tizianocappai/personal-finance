//! Dominio delle finanze personali.
//!
//! Unico punto d'ingresso: [`Finanze`], la facciata che possiede la connessione
//! SQLite. Nessuna dipendenza da Tauri: la UI chiama questa facciata tramite
//! comandi sottili.

mod categoria;
mod errore;
mod importo;
mod movimento;
mod riepilogo;
mod schema;

use std::path::Path;

use rusqlite::Connection;

pub use categoria::{Categoria, Tipo};
pub use errore::{CodiceErrore, Errore, ErroreApp};
pub use importo::Importo;
pub use movimento::{FiltroMovimenti, Movimento, NuovoMovimento, TotaliMovimenti};
pub use riepilogo::{MeseRiepilogo, RiepilogoAnnuale, TotaleRiepilogo, VoceCategoria};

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
        categoria::elenca(&self.conn, false)
    }

    /// Solo le Categorie non archiviate (le scelte per un nuovo Movimento),
    /// nello stesso ordine di [`Finanze::elenca_categorie`].
    pub fn elenca_categorie_attive(&self) -> Result<Vec<Categoria>, Errore> {
        categoria::elenca(&self.conn, true)
    }

    /// Archivia una Categoria: non si può più scegliere per nuovi Movimenti,
    /// ma resta su quelli esistenti. Archiviarla di nuovo non fa nulla.
    pub fn archivia_categoria(&mut self, id: i64) -> Result<Categoria, Errore> {
        categoria::imposta_archiviata(&self.conn, id, true)
    }

    /// Riattiva una Categoria archiviata. Ripristinarne una attiva non fa nulla.
    pub fn ripristina_categoria(&mut self, id: i64) -> Result<Categoria, Errore> {
        categoria::imposta_archiviata(&self.conn, id, false)
    }

    /// Crea una Categoria attiva del Tipo indicato. Il nome perde gli spazi ai
    /// bordi; il Tipo non si potrà più cambiare (ADR 0001).
    pub fn crea_categoria(&mut self, nome: &str, tipo: Tipo) -> Result<Categoria, Errore> {
        categoria::crea(&mut self.conn, nome, tipo)
    }

    /// Cambia il nome di una Categoria (stesse regole della creazione). I
    /// Movimenti che la usano mostrano subito il nuovo nome; il Tipo non cambia.
    pub fn rinomina_categoria(&mut self, id: i64, nome: &str) -> Result<Categoria, Errore> {
        categoria::rinomina(&mut self.conn, id, nome)
    }

    /// Elimina definitivamente una Categoria senza Movimenti e la restituisce
    /// com'era. Se ha Movimenti: [`Errore::CategoriaInUso`] (archiviala o
    /// riassegnali prima).
    pub fn elimina_categoria(&mut self, id: i64) -> Result<Categoria, Errore> {
        categoria::elimina(&mut self.conn, id)
    }

    /// Sposta tutti i Movimenti della Categoria `da` sulla Categoria `a`, in
    /// un'unica transazione: `a` dev'essere attiva e dello stesso Tipo (`da`
    /// può essere archiviata). Restituisce quanti Movimenti sono stati spostati.
    pub fn riassegna_movimenti(&mut self, da: i64, a: i64) -> Result<u32, Errore> {
        categoria::riassegna_movimenti(&mut self.conn, da, a)
    }

    /// Registra un nuovo Movimento, validandone tutti i campi.
    pub fn crea_movimento(&mut self, nuovo: NuovoMovimento) -> Result<Movimento, Errore> {
        movimento::crea(&mut self.conn, nuovo)
    }

    /// Sostituisce tutti i campi di un Movimento, con le stesse regole della
    /// creazione: se cambia il Tipo, la Categoria deve essere del nuovo Tipo.
    pub fn modifica_movimento(
        &mut self,
        id: i64,
        modificato: NuovoMovimento,
    ) -> Result<Movimento, Errore> {
        movimento::modifica(&mut self.conn, id, modificato)
    }

    /// Elimina definitivamente un Movimento (nessun undo).
    pub fn elimina_movimento(&mut self, id: i64) -> Result<(), Errore> {
        movimento::elimina(&self.conn, id)
    }

    /// Tutti i Movimenti, dal più recente (a parità di data, l'ultimo inserito).
    pub fn elenca_movimenti(&self) -> Result<Vec<Movimento>, Errore> {
        movimento::elenca(&self.conn)
    }

    /// I Movimenti che rispettano il filtro, nello stesso ordine di
    /// [`Finanze::elenca_movimenti`].
    pub fn elenca_movimenti_filtrati(
        &self,
        filtro: &FiltroMovimenti,
    ) -> Result<Vec<Movimento>, Errore> {
        movimento::elenca_filtrati(&self.conn, filtro)
    }

    /// Numero, totale Entrate, totale Uscite e saldo dei Movimenti che
    /// rispettano il filtro.
    pub fn totali_movimenti(&self, filtro: &FiltroMovimenti) -> Result<TotaliMovimenti, Errore> {
        movimento::totali(&self.conn, filtro)
    }

    /// Gli anni in cui c'è almeno un Movimento, dal più recente (per il filtro Anno).
    pub fn anni_con_movimenti(&self) -> Result<Vec<i32>, Errore> {
        movimento::anni(&self.conn)
    }

    /// Riepilogo annuale dell'anno: per ognuno dei 12 mesi Entrate, Uscite,
    /// saldo, progressivo, conteggio e ripartizione per Categoria; lo stesso
    /// per l'anno intero. Gli anni disponibili sono [`Finanze::anni_con_movimenti`].
    pub fn riepilogo_annuale(&self, anno: i32) -> Result<RiepilogoAnnuale, Errore> {
        riepilogo::annuale(&self.conn, anno)
    }
}
