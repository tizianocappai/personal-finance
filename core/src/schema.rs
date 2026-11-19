//! Schema SQLite e migrazioni versionate con `PRAGMA user_version`.
//!
//! La migrazione N porta il database dalla versione N-1 alla N. Per cambiare lo
//! schema si aggiunge una migrazione in coda a [`MIGRAZIONI`]: quelle già
//! rilasciate non si modificano mai.

use rusqlite::{Connection, Transaction, params};

use crate::categoria::{Tipo, chiave_nome};

type Migrazione = fn(&Transaction<'_>) -> rusqlite::Result<()>;

const MIGRAZIONI: &[Migrazione] = &[schema_iniziale];

/// Attiva le foreign keys e applica le migrazioni mancanti, ognuna in una
/// transazione.
pub(crate) fn prepara(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    let versione: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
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
