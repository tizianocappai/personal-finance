//! Schema SQLite e migrazioni versionate con `PRAGMA user_version`.
//!
//! La migrazione N porta il database dalla versione N-1 alla N. Per cambiare lo
//! schema si aggiunge una migrazione in coda a [`MIGRAZIONI`]: quelle già
//! rilasciate non si modificano mai.

use rusqlite::{Connection, Transaction, params};

use crate::categoria::{Tipo, chiave_nome};
use crate::categoria_patrimoniale::Lato;

type Migrazione = fn(&Transaction<'_>) -> rusqlite::Result<()>;

const MIGRAZIONI: &[Migrazione] = &[schema_iniziale, riconoscimento_backup, conti, patrimonio];

/// `PRAGMA application_id` dei database dell'app ("PFNZ"): riconosce un Backup.
const APPLICATION_ID: i32 = 0x5046_4E5A;

/// Versione dello schema che questa versione dell'app sa gestire.
pub(crate) fn versione_corrente() -> i64 {
    MIGRAZIONI.len() as i64
}

/// Il database è dell'app: ha il suo `application_id` oppure, se è di una
/// versione precedente alla migrazione 2 (`application_id` ancora 0), la
/// versione 1 dello schema e le sue tabelle. Con `user_version` 0 le tabelle
/// non bastano: le migrazioni proverebbero a ricrearle.
pub(crate) fn e_dell_app(conn: &Connection) -> rusqlite::Result<bool> {
    let application_id: i32 = conn.pragma_query_value(None, "application_id", |r| r.get(0))?;
    if application_id != 0 {
        return Ok(application_id == APPLICATION_ID);
    }
    if versione(conn)? < 1 {
        return Ok(false);
    }
    let tabelle: i64 = conn.query_row(
        "SELECT count(*) FROM sqlite_schema
         WHERE type = 'table' AND name IN ('categoria', 'movimento')",
        [],
        |r| r.get(0),
    )?;
    Ok(tabelle == 2)
}

/// Versione dello schema del database (`PRAGMA user_version`).
pub(crate) fn versione(conn: &Connection) -> rusqlite::Result<i64> {
    conn.pragma_query_value(None, "user_version", |r| r.get(0))
}

/// Attiva le foreign keys e applica le migrazioni mancanti, ognuna in una
/// transazione.
pub(crate) fn prepara(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    let versione = versione(conn)?;
    for (indice, migrazione) in MIGRAZIONI.iter().enumerate().skip(versione as usize) {
        let tx = conn.transaction()?;
        migrazione(&tx)?;
        tx.pragma_update(None, "user_version", (indice + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

const CATEGORIE_PREDEFINITE: &[(&str, Tipo)] = &[
    ("Stipendio", Tipo::Entrata),
    ("Rimborsi", Tipo::Entrata),
    ("Altre entrate", Tipo::Entrata),
    ("Spesa", Tipo::Uscita),
    ("Casa", Tipo::Uscita),
    ("Bollette", Tipo::Uscita),
    ("Trasporti", Tipo::Uscita),
    ("Salute", Tipo::Uscita),
    ("Svago", Tipo::Uscita),
    ("Altre uscite", Tipo::Uscita),
];

/// Versione 1: tabelle Categoria e Movimento, più le Categorie predefinite
/// (inserite solo qui, cioè solo alla creazione del database).
fn schema_iniziale(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute_batch(
        "CREATE TABLE categoria (
            id          INTEGER PRIMARY KEY,
            nome        TEXT    NOT NULL CHECK (length(trim(nome)) > 0),
            -- nome trim + minuscolo, calcolato in Rust (lower() di SQLite è solo ASCII)
            nome_chiave TEXT    NOT NULL,
            tipo        TEXT    NOT NULL CHECK (tipo IN ('entrata', 'uscita')),
            archiviata  INTEGER NOT NULL DEFAULT 0 CHECK (archiviata IN (0, 1)),
            creata_il   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
            UNIQUE (tipo, nome_chiave),
            -- destinazione della FK composta da movimento: garantisce Tipo coerente
            UNIQUE (id, tipo)
        );

        CREATE TABLE movimento (
            id                INTEGER PRIMARY KEY,
            data              TEXT    NOT NULL
                CHECK (data GLOB '[0-9][0-9][0-9][0-9]-[0-1][0-9]-[0-3][0-9]'),
            tipo              TEXT    NOT NULL CHECK (tipo IN ('entrata', 'uscita')),
            categoria_id      INTEGER NOT NULL,
            importo_centesimi INTEGER NOT NULL CHECK (importo_centesimi > 0),
            descrizione       TEXT,
            creato_il         TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
            FOREIGN KEY (categoria_id, tipo) REFERENCES categoria (id, tipo)
                ON DELETE RESTRICT ON UPDATE RESTRICT
        );

        CREATE INDEX movimento_per_data ON movimento (data);
        CREATE INDEX movimento_per_categoria ON movimento (categoria_id, tipo);",
    )?;

    let mut inserisci =
        tx.prepare("INSERT INTO categoria (nome, nome_chiave, tipo) VALUES (?1, ?2, ?3)")?;
    for (nome, tipo) in CATEGORIE_PREDEFINITE {
        inserisci.execute(params![nome, chiave_nome(nome), tipo])?;
    }
    Ok(())
}

/// Versione 2: `application_id` dell'app, per riconoscere un Backup.
fn riconoscimento_backup(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.pragma_update(None, "application_id", APPLICATION_ID)
}

/// Versione 3: tabella Conto (nessun Conto predefinito) e Conto opzionale sul
/// Movimento. I Movimenti già presenti restano senza Conto.
fn conti(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute_batch(
        "CREATE TABLE conto (
            id          INTEGER PRIMARY KEY,
            nome        TEXT    NOT NULL CHECK (length(trim(nome)) > 0),
            -- nome trim + minuscolo, calcolato in Rust (lower() di SQLite è solo ASCII)
            nome_chiave TEXT    NOT NULL UNIQUE,
            archiviato  INTEGER NOT NULL DEFAULT 0 CHECK (archiviato IN (0, 1)),
            creato_il   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        );

        ALTER TABLE movimento ADD COLUMN conto_id INTEGER
            REFERENCES conto (id) ON DELETE RESTRICT ON UPDATE RESTRICT;

        CREATE INDEX movimento_per_conto ON movimento (conto_id);",
    )
}

const CATEGORIE_PATRIMONIALI_PREDEFINITE: &[(&str, Lato)] = &[
    ("Liquidità", Lato::Attivita),
    ("Investimenti", Lato::Attivita),
    ("Previdenza", Lato::Attivita),
    ("Immobili", Lato::Attivita),
    ("Veicoli", Lato::Attivita),
    ("Crediti", Lato::Attivita),
    ("Mutui", Lato::Passivita),
    ("Prestiti", Lato::Passivita),
    ("Carte di credito", Lato::Passivita),
    ("Altri debiti", Lato::Passivita),
];

/// Versione 4: Patrimonio. Tabelle Categoria patrimoniale (con le predefinite),
/// Voce patrimoniale e Valore. Il lato sta solo sulla Categoria patrimoniale:
/// una Voce è un'Attività o una Passività in base alla sua Categoria. Un
/// Valore assente (nessuna riga) è vuoto; zero è una riga.
fn patrimonio(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute_batch(
        "CREATE TABLE categoria_patrimoniale (
            id          INTEGER PRIMARY KEY,
            nome        TEXT    NOT NULL CHECK (length(trim(nome)) > 0),
            -- nome trim + minuscolo, calcolato in Rust (lower() di SQLite è solo ASCII)
            nome_chiave TEXT    NOT NULL UNIQUE,
            lato        TEXT    NOT NULL CHECK (lato IN ('attivita', 'passivita')),
            archiviata  INTEGER NOT NULL DEFAULT 0 CHECK (archiviata IN (0, 1)),
            creata_il   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        );

        CREATE TABLE voce_patrimoniale (
            id           INTEGER PRIMARY KEY,
            nome         TEXT    NOT NULL CHECK (length(trim(nome)) > 0),
            -- nome trim + minuscolo, calcolato in Rust; unico anche tra le Voci chiuse
            nome_chiave  TEXT    NOT NULL UNIQUE,
            categoria_id INTEGER NOT NULL REFERENCES categoria_patrimoniale (id)
                ON DELETE RESTRICT ON UPDATE RESTRICT,
            chiusa       INTEGER NOT NULL DEFAULT 0 CHECK (chiusa IN (0, 1)),
            creata_il    TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        );

        CREATE INDEX voce_patrimoniale_per_categoria ON voce_patrimoniale (categoria_id);

        CREATE TABLE valore (
            voce_id    INTEGER NOT NULL REFERENCES voce_patrimoniale (id)
                ON DELETE RESTRICT ON UPDATE RESTRICT,
            anno       INTEGER NOT NULL,
            mese       INTEGER NOT NULL CHECK (mese BETWEEN 1 AND 12),
            centesimi  INTEGER NOT NULL CHECK (centesimi >= 0),
            PRIMARY KEY (voce_id, anno, mese)
        ) WITHOUT ROWID;",
    )?;

    let mut inserisci = tx.prepare(
        "INSERT INTO categoria_patrimoniale (nome, nome_chiave, lato) VALUES (?1, ?2, ?3)",
    )?;
    for (nome, lato) in CATEGORIE_PATRIMONIALI_PREDEFINITE {
        inserisci.execute(params![nome, chiave_nome(nome), lato])?;
    }
    Ok(())
}
