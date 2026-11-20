//! Backup: copia fedele e consistente del database SQLite.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::Errore;

/// Scrive in `destinazione` una copia consistente del database.
///
/// `VACUUM INTO` rifiuta un file esistente: si scrive accanto e poi si
/// rinomina, così un file già presente viene sostituito solo a copia completa.
/// Qualsiasi errore di scrittura diventa [`Errore::BackupNonSalvato`].
pub(crate) fn esporta(conn: &Connection, destinazione: &Path) -> Result<(), Errore> {
    let parziale = con_suffisso(destinazione, ".parziale");
    let esito = rimuovi_se_esiste(&parziale)
        .and_then(|()| {
            conn.execute("VACUUM INTO ?1", [parziale.to_string_lossy()])
                .map_err(io::Error::other)
        })
        .and_then(|_| fs::rename(&parziale, destinazione));
    if esito.is_err() {
        let _ = fs::remove_file(&parziale);
    }
    esito.map_err(|_| Errore::BackupNonSalvato)
}

fn con_suffisso(path: &Path, suffisso: &str) -> PathBuf {
    let mut nome = OsString::from(path.as_os_str());
    nome.push(suffisso);
    PathBuf::from(nome)
}

fn rimuovi_se_esiste(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
