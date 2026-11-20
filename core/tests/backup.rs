use std::path::Path;

use pf_core::{Categoria, CodiceErrore, FiltroCategorie, Finanze, NuovoMovimento};

fn apri(file: &Path) -> Finanze {
    Finanze::apri(file).expect("apertura")
}

fn categorie(finanze: &Finanze) -> Vec<Categoria> {
    finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco categorie")
}

fn categoria(finanze: &Finanze, nome: &str) -> Categoria {
    categorie(finanze)
        .into_iter()
        .find(|c| c.nome == nome)
        .expect("categoria")
}

fn registra(finanze: &mut Finanze, data: &str, nome_categoria: &str, importo: &str) {
    let categoria = categoria(finanze, nome_categoria);
    finanze
        .crea_movimento(NuovoMovimento {
            data: data.into(),
            tipo: categoria.tipo,
            categoria_id: categoria.id,
            importo: importo.into(),
            descrizione: Some(format!("{nome_categoria} {data}")),
        })
        .expect("creazione movimento");
}

#[test]
fn un_backup_esportato_contiene_gli_stessi_movimenti_e_categorie_con_gli_stessi_id() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut finanze = apri(&cartella.path().join("finanze.sqlite"));
    registra(&mut finanze, "2026-01-10", "Stipendio", "1.800,00");
    registra(&mut finanze, "2026-01-12", "Spesa", "45,90");
    registra(&mut finanze, "2026-02-03", "Svago", "20");
    let svago = categoria(&finanze, "Svago");
    finanze.archivia_categoria(svago.id).expect("archiviazione");
    let palestra = finanze
        .crea_categoria("Palestra", pf_core::Tipo::Uscita)
        .expect("creazione categoria");
    finanze
        .archivia_categoria(palestra.id)
        .expect("archiviazione");
    let backup = cartella.path().join("finanze-backup-2026-02-03.sqlite");

    finanze.esporta_backup(&backup).expect("export");

    let ripristinato = apri(&backup);
    assert_eq!(
        ripristinato.elenca_movimenti().expect("elenco"),
        finanze.elenca_movimenti().expect("elenco")
    );
    assert_eq!(categorie(&ripristinato), categorie(&finanze));
    assert!(categoria(&ripristinato, "Svago").archiviata);
    assert!(categoria(&ripristinato, "Palestra").archiviata);
}

#[test]
fn si_esporta_un_backup_anche_senza_movimenti() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let finanze = apri(&cartella.path().join("finanze.sqlite"));
    let backup = cartella.path().join("backup.sqlite");

    finanze.esporta_backup(&backup).expect("export");

    let ripristinato = apri(&backup);
    assert!(ripristinato.elenca_movimenti().expect("elenco").is_empty());
    assert_eq!(categorie(&ripristinato), categorie(&finanze));
}

#[test]
fn esportare_su_un_file_esistente_lo_sostituisce_con_il_backup() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut finanze = apri(&cartella.path().join("finanze.sqlite"));
    let backup = cartella.path().join("backup.sqlite");
    finanze.esporta_backup(&backup).expect("primo export");
    registra(&mut finanze, "2026-03-01", "Spesa", "12,50");

    finanze.esporta_backup(&backup).expect("secondo export");

    assert_eq!(
        apri(&backup).elenca_movimenti().expect("elenco"),
        finanze.elenca_movimenti().expect("elenco")
    );
}

#[test]
fn esportare_in_una_cartella_inesistente_e_un_errore_di_backup_non_salvato() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let finanze = apri(&cartella.path().join("finanze.sqlite"));
    let backup = cartella.path().join("non-esiste").join("backup.sqlite");

    let errore = finanze
        .esporta_backup(&backup)
        .expect_err("export rifiutato");

    assert_eq!(errore.codice(), CodiceErrore::BackupNonSalvato);
    assert_eq!(
        errore.to_string(),
        "Backup non salvato: controlla che la cartella esista e sia scrivibile."
    );
    assert!(!backup.exists());
    assert_eq!(
        std::fs::read_dir(cartella.path())
            .expect("cartella")
            .count(),
        1,
        "nessun file lasciato accanto al database"
    );
}
