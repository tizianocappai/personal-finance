//! Backup: copia fedele e consistente del database SQLite.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, ErrorCode, OpenFlags};

use crate::{Errore, schema};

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

/// Sostituisce i dati del database `file` (aperto in `conn`) con quelli del
/// Backup `sorgente`.
///
/// Il Backup viene copiato e migrato in un file accanto a `file`; solo se
/// tutto riesce si salva la copia pre-import (vedi [`annulla_import`]), si
/// chiude `conn`, si rinomina la copia su `file` (operazione atomica) e si
/// riapre `conn`. Se qualcosa fallisce prima del rename, `file` resta com'era.
pub(crate) fn importa(conn: &mut Connection, file: &Path, sorgente: &Path) -> Result<(), Errore> {
    sostituisci_con(conn, file, sorgente, |conn| {
        esporta(conn, &copia_pre_import(file)).map_err(|_| Errore::BackupNonImportato)
    })
}

/// Rimette in `file` i dati presenti prima dell'ultimo import, con la stessa
/// sostituzione atomica dell'import. La copia pre-import resta al suo posto.
pub(crate) fn annulla_import(conn: &mut Connection, file: &Path) -> Result<(), Errore> {
    let copia = copia_pre_import(file);
    if !copia.exists() {
        return Err(Errore::NessunImportDaAnnullare);
    }
    sostituisci_con(conn, file, &copia, |_| Ok(()))
}

/// Copia dei dati presenti prima dell'ultimo import, accanto a `file`
/// (`finanze.sqlite` diventa `finanze.prima-import.sqlite`). Si tiene solo
/// l'ultima.
fn copia_pre_import(file: &Path) -> PathBuf {
    file.with_extension("prima-import.sqlite")
}

/// Prepara `sorgente` come candidato, esegue `prima_di_sostituire` sui dati
/// attuali e mette il candidato al posto di `file`. Su errore `file` resta
/// com'era e il candidato viene rimosso.
fn sostituisci_con(
    conn: &mut Connection,
    file: &Path,
    sorgente: &Path,
    prima_di_sostituire: impl FnOnce(&Connection) -> Result<(), Errore>,
) -> Result<(), Errore> {
    let candidato = con_suffisso(file, ".import");
    let esito = prepara_candidato(sorgente, &candidato)
        .and_then(|()| prima_di_sostituire(conn))
        .and_then(|()| sostituisci(conn, file, &candidato));
    if esito.is_err() {
        let _ = fs::remove_file(&candidato);
    }
    esito
}

/// Valida il Backup, lo copia in `candidato` e gli applica le migrazioni
/// mancanti. Non tocca il database dell'app.
fn prepara_candidato(sorgente: &Path, candidato: &Path) -> Result<(), Errore> {
    let backup = Connection::open_with_flags(sorgente, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(errore_lettura)?;
    valida(&backup)?;
    rimuovi_se_esiste(candidato).map_err(|_| Errore::BackupNonImportato)?;
    backup
        .execute("VACUUM INTO ?1", [candidato.to_string_lossy()])
        .map_err(errore_lettura)?;
    drop(backup);
    let mut copia = Connection::open(candidato).map_err(errore_lettura)?;
    schema::prepara(&mut copia).map_err(errore_lettura)
}

/// Un Backup valido è un database SQLite dell'app con uno schema non più
/// recente di quello che questa versione sa gestire.
fn valida(backup: &Connection) -> Result<(), Errore> {
    if !schema::e_dell_app(backup).map_err(errore_lettura)? {
        return Err(Errore::BackupNonValido);
    }
    if schema::versione(backup).map_err(errore_lettura)? > schema::versione_corrente() {
        return Err(Errore::BackupPiuRecente);
    }
    Ok(())
}

/// File che non è un database (o è danneggiato): non valido; altri errori
/// (file sparito, permessi, disco): non importato.
fn errore_lettura(errore: rusqlite::Error) -> Errore {
    match errore.sqlite_error_code() {
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Errore::BackupNonValido,
        _ => Errore::BackupNonImportato,
    }
}

/// Chiude `conn`, mette `candidato` al posto di `file` e riapre `conn`.
fn sostituisci(conn: &mut Connection, file: &Path, candidato: &Path) -> Result<(), Errore> {
    // Il rename avviene a connessione chiusa.
    let attuale = std::mem::replace(conn, Connection::open_in_memory()?);
    if let Err((attuale, errore)) = attuale.close() {
        *conn = attuale;
        return Err(errore.into());
    }
    let spostato = fs::rename(candidato, file);
    // Riuscito o no il rename, `file` è un database valido: lo si riapre.
    *conn = Connection::open(file)?;
    schema::prepara(conn)?;
    spostato.map_err(|_| Errore::BackupNonImportato)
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
