//! Backup: copia fedele e consistente del database SQLite.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, ErrorCode, OpenFlags};

use crate::{Errore, schema};

/// Esporta in `destinazione` una copia consistente del database.
///
/// Rifiuta come destinazione `file_dati` (il file aperto in `conn`) e la sua
/// copia pre-import: sovrascriverli sostituirebbe i dati sotto la connessione
/// aperta o l'unico modo di annullare l'ultimo import.
pub(crate) fn esporta(
    conn: &Connection,
    file_dati: Option<&Path>,
    destinazione: &Path,
) -> Result<(), Errore> {
    if let Some(file) = file_dati
        && [file.to_path_buf(), copia_pre_import(file)]
            .iter()
            .any(|riservato| stesso_file(riservato, destinazione))
    {
        return Err(Errore::BackupSuiDatiDellApp);
    }
    scrivi_copia(conn, destinazione)
}

/// Scrive in `destinazione` una copia consistente del database.
///
/// `VACUUM INTO` rifiuta un file esistente: si scrive accanto e poi si
/// rinomina, così un file già presente viene sostituito solo a copia completa.
/// Qualsiasi errore di scrittura diventa [`Errore::BackupNonSalvato`].
fn scrivi_copia(conn: &Connection, destinazione: &Path) -> Result<(), Errore> {
    let parziale = con_suffisso(destinazione, ".parziale");
    let esito = percorso_sql(&parziale).and_then(|percorso| {
        rimuovi_se_esiste(&parziale)?;
        conn.execute("VACUUM INTO ?1", [percorso])
            .map_err(io::Error::other)?;
        fs::rename(&parziale, destinazione)
    });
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
/// Se `file` non si riapre, `conn` resta `None` (vedi [`sostituisci`]).
pub(crate) fn importa(
    conn: &mut Option<Connection>,
    file: &Path,
    sorgente: &Path,
) -> Result<(), Errore> {
    sostituisci_con(conn, file, sorgente, |conn| {
        scrivi_copia(conn, &copia_pre_import(file)).map_err(|_| Errore::BackupNonImportato)
    })
}

/// Rimette in `file` i dati presenti prima dell'ultimo import, con la stessa
/// sostituzione atomica dell'import. La copia pre-import resta al suo posto.
pub(crate) fn annulla_import(conn: &mut Option<Connection>, file: &Path) -> Result<(), Errore> {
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
    conn: &mut Option<Connection>,
    file: &Path,
    sorgente: &Path,
    prima_di_sostituire: impl FnOnce(&Connection) -> Result<(), Errore>,
) -> Result<(), Errore> {
    let candidato = con_suffisso(file, ".import");
    let esito = prepara_candidato(sorgente, &candidato)
        .and_then(|()| prima_di_sostituire(conn.as_ref().ok_or(Errore::DatiNonDisponibili)?))
        .and_then(|()| sostituisci(conn, file, &candidato));
    if esito.is_err() {
        let _ = fs::remove_file(&candidato);
    }
    esito
}

/// Valida il Backup, lo copia in `candidato` e gli applica le migrazioni
/// mancanti: dopo, al candidato manca solo il rename. Non tocca il database
/// dell'app.
fn prepara_candidato(sorgente: &Path, candidato: &Path) -> Result<(), Errore> {
    let backup = Connection::open_with_flags(sorgente, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(errore_lettura)?;
    valida(&backup)?;
    let percorso = percorso_sql(candidato).map_err(|_| Errore::BackupNonImportato)?;
    rimuovi_se_esiste(candidato).map_err(|_| Errore::BackupNonImportato)?;
    backup
        .execute("VACUUM INTO ?1", [percorso])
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

/// Chiude `conn`, mette `candidato` (già validato e migrato) al posto di
/// `file` e riapre `conn`.
///
/// Riuscito o no il rename, `file` è un database valido e già migrato: resta
/// solo da riaprirlo. Se nemmeno questo riesce, `conn` resta `None` e
/// l'errore è [`Errore::DatiNonDisponibili`]: mai continuare su un database
/// diverso da `file`.
fn sostituisci(conn: &mut Option<Connection>, file: &Path, candidato: &Path) -> Result<(), Errore> {
    // Il rename avviene a connessione chiusa.
    let attuale = conn.take().ok_or(Errore::DatiNonDisponibili)?;
    if let Err((attuale, _)) = attuale.close() {
        *conn = Some(attuale);
        return Err(Errore::BackupNonImportato);
    }
    // Journal mode di default (DELETE): a connessione chiusa non resta alcun
    // `-journal`, e uno rimasto da un crash SQLite lo annulla già alla prima
    // lettura. Se però ci fosse, alla riapertura SQLite lo applicherebbe al
    // file nuovo, danneggiandolo: lo si rimuove prima del rename.
    let spostato = rimuovi_se_esiste(&con_suffisso(file, "-journal"))
        .and_then(|()| fs::rename(candidato, file));
    *conn = riapri(file).ok();
    if conn.is_none() {
        return Err(Errore::DatiNonDisponibili);
    }
    spostato.map_err(|_| Errore::BackupNonImportato)
}

fn riapri(file: &Path) -> rusqlite::Result<Connection> {
    let mut conn = Connection::open(file)?;
    schema::prepara(&mut conn)?;
    Ok(conn)
}

/// `path` come testo per SQLite (`VACUUM INTO`): un path non UTF-8 è un
/// errore, mai una conversione che scriverebbe un file con un altro nome.
fn percorso_sql(path: &Path) -> io::Result<&str> {
    path.to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path non UTF-8"))
}

/// `a` e `b` indicano lo stesso file, anche se `b` non esiste ancora o ci si
/// arriva da un link o da un path relativo.
fn stesso_file(a: &Path, b: &Path) -> bool {
    matches!((assoluto(a), assoluto(b)), (Some(a), Some(b)) if a == b)
}

/// Path assoluto senza link; per un file che non esiste si risolve la cartella.
fn assoluto(path: &Path) -> Option<PathBuf> {
    if let Ok(assoluto) = fs::canonicalize(path) {
        return Some(assoluto);
    }
    let cartella = match path.parent() {
        Some(cartella) if !cartella.as_os_str().is_empty() => cartella,
        _ => Path::new("."),
    };
    Some(fs::canonicalize(cartella).ok()?.join(path.file_name()?))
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
