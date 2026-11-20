use std::path::{Path, PathBuf};

use pf_core::{
    Categoria, CategoriaPatrimoniale, CodiceErrore, FiltroCategorie, Finanze, Lato, Movimento,
    NuovoMovimento, PatrimonioAnnuale, Vista,
};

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
            conto_id: None,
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

#[test]
fn esportare_sul_file_dei_dati_dell_app_viene_rifiutato_e_i_dati_restano_intatti() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let file = cartella.path().join("finanze.sqlite");
    let mut finanze = apri(&file);
    registra(&mut finanze, "2026-01-12", "Spesa", "45,90");
    let prima = finanze.elenca_movimenti().expect("elenco");

    let errore = finanze.esporta_backup(&file).expect_err("export rifiutato");

    assert_eq!(errore.codice(), CodiceErrore::BackupSuiDatiDellApp);
    assert_eq!(
        errore.to_string(),
        "Scegli un altro file: questo contiene i dati dell'app."
    );
    registra(&mut finanze, "2026-01-13", "Casa", "700");
    assert_eq!(finanze.elenca_movimenti().expect("elenco").len(), 2);
    drop(finanze);
    let riaperto = apri(&file).elenca_movimenti().expect("elenco");
    assert_eq!(riaperto.len(), 2);
    assert!(prima.iter().all(|m| riaperto.contains(m)));
}

#[test]
fn esportare_sulla_copia_di_prima_dell_import_viene_rifiutato() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let file = cartella.path().join("finanze.sqlite");
    let finanze = apri(&file);

    let errore = finanze
        .esporta_backup(cartella.path().join("finanze.prima-import.sqlite"))
        .expect_err("export rifiutato");

    assert_eq!(errore.codice(), CodiceErrore::BackupSuiDatiDellApp);
}

#[cfg(unix)]
#[test]
fn esportare_su_un_nome_non_utf8_e_un_errore_e_non_lascia_file() {
    use std::os::unix::ffi::OsStrExt;
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let finanze = apri(&cartella.path().join("finanze.sqlite"));
    let backup = cartella
        .path()
        .join(std::ffi::OsStr::from_bytes(b"backup-\xff.sqlite"));

    let errore = finanze
        .esporta_backup(&backup)
        .expect_err("export rifiutato");

    assert_eq!(errore.codice(), CodiceErrore::BackupNonSalvato);
    assert_eq!(
        std::fs::read_dir(cartella.path())
            .expect("cartella")
            .count(),
        1,
        "nessun file lasciato accanto al database"
    );
}

// Import

/// Un Backup salvato da una versione dell'app con una sola migrazione.
fn fixture(nome: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(nome)
}

/// Movimenti e Categorie, per confrontare i dati prima e dopo.
fn dati(finanze: &Finanze) -> (Vec<Movimento>, Vec<Categoria>) {
    (
        finanze.elenca_movimenti().expect("elenco"),
        categorie(finanze),
    )
}

#[test]
fn importare_un_backup_sostituisce_tutti_i_dati_con_quelli_del_backup_con_gli_stessi_id() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut origine = apri(&cartella.path().join("origine.sqlite"));
    registra(&mut origine, "2026-01-10", "Stipendio", "1.800,00");
    registra(&mut origine, "2026-01-12", "Spesa", "45,90");
    let palestra = origine
        .crea_categoria("Palestra", pf_core::Tipo::Uscita)
        .expect("creazione categoria");
    origine
        .archivia_categoria(palestra.id)
        .expect("archiviazione");
    let backup = cartella.path().join("backup.sqlite");
    origine.esporta_backup(&backup).expect("export");
    let mut destinazione = apri(&cartella.path().join("destinazione.sqlite"));
    registra(&mut destinazione, "2025-06-01", "Casa", "700");
    destinazione
        .crea_categoria("Viaggi", pf_core::Tipo::Uscita)
        .expect("creazione categoria");

    destinazione.importa_backup(&backup).expect("import");

    assert_eq!(dati(&destinazione), dati(&origine));
}

#[test]
fn export_e_import_conservano_i_conti_anche_archiviati_e_il_conto_dei_movimenti() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut origine = apri(&cartella.path().join("origine.sqlite"));
    let contanti = origine.crea_conto("Contanti").expect("creazione conto");
    let carta = origine
        .crea_conto("Carta di credito")
        .expect("creazione conto");
    origine.archivia_conto(carta.id).expect("archiviazione");
    let spesa = categoria(&origine, "Spesa");
    origine
        .crea_movimento(NuovoMovimento {
            data: "2026-01-12".into(),
            tipo: spesa.tipo,
            categoria_id: spesa.id,
            conto_id: Some(contanti.id),
            importo: "45,90".into(),
            descrizione: None,
        })
        .expect("creazione movimento");
    registra(&mut origine, "2026-01-13", "Casa", "700");
    let backup = cartella.path().join("backup.sqlite");
    origine.esporta_backup(&backup).expect("export");
    let mut destinazione = apri(&cartella.path().join("destinazione.sqlite"));
    destinazione
        .crea_conto("Conto corrente")
        .expect("creazione conto");

    destinazione.importa_backup(&backup).expect("import");

    let conti = destinazione.elenca_conti().expect("elenco conti");
    assert_eq!(conti, origine.elenca_conti().expect("elenco conti"));
    let archiviati: Vec<&str> = conti
        .iter()
        .filter(|c| c.archiviato)
        .map(|c| c.nome.as_str())
        .collect();
    assert_eq!(archiviati, ["Carta di credito"]);
    assert_eq!(dati(&destinazione), dati(&origine));
    let conti_dei_movimenti: Vec<Option<i64>> = destinazione
        .elenca_movimenti()
        .expect("elenco")
        .iter()
        .map(|m| m.conto_id)
        .collect();
    assert_eq!(conti_dei_movimenti, [None, Some(contanti.id)]);
}

#[test]
fn dopo_l_import_si_legge_e_si_scrive_senza_riaprire_e_i_dati_restano_nel_file() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut origine = apri(&cartella.path().join("origine.sqlite"));
    registra(&mut origine, "2026-01-12", "Spesa", "45,90");
    let backup = cartella.path().join("backup.sqlite");
    origine.esporta_backup(&backup).expect("export");
    let file = cartella.path().join("destinazione.sqlite");
    let mut destinazione = apri(&file);

    destinazione.importa_backup(&backup).expect("import");
    registra(&mut destinazione, "2026-01-13", "Casa", "700");

    assert_eq!(destinazione.elenca_movimenti().expect("elenco").len(), 2);
    drop(destinazione);
    assert_eq!(apri(&file).elenca_movimenti().expect("elenco").len(), 2);
}

#[test]
fn importare_un_backup_nel_database_in_memoria_e_un_errore_dedicato() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let backup = cartella.path().join("backup.sqlite");
    apri(&cartella.path().join("origine.sqlite"))
        .esporta_backup(&backup)
        .expect("export");
    let mut finanze = Finanze::in_memoria().expect("database in memoria");

    let errore = finanze
        .importa_backup(&backup)
        .expect_err("import rifiutato");

    assert_eq!(errore.codice(), CodiceErrore::ImportNonDisponibile);
    assert_eq!(
        errore.to_string(),
        "L'import di un Backup non è disponibile per il database in memoria."
    );
}

/// Import rifiutato con `codice`, senza toccare i dati né lasciare file accanto
/// al database.
fn assert_import_rifiutato(sorgente: &Path, codice: CodiceErrore, messaggio: &str) {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let file = cartella.path().join("finanze.sqlite");
    let mut finanze = apri(&file);
    registra(&mut finanze, "2026-01-12", "Spesa", "45,90");
    let prima = dati(&finanze);

    let errore = finanze
        .importa_backup(sorgente)
        .expect_err("import rifiutato");

    assert_eq!(errore.codice(), codice);
    assert_eq!(errore.to_string(), messaggio);
    assert_eq!(dati(&finanze), prima);
    drop(finanze);
    assert_eq!(dati(&apri(&file)), prima);
    assert_eq!(
        std::fs::read_dir(cartella.path())
            .expect("cartella")
            .count(),
        1,
        "nessun file lasciato accanto al database"
    );
}

const NON_VALIDO: &str =
    "Il file scelto non è un Backup di questa app: i dati attuali non sono cambiati.";

#[test]
fn un_file_che_non_e_sqlite_viene_rifiutato_e_i_dati_restano_intatti() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let testo = cartella.path().join("note.sqlite");
    std::fs::write(&testo, "solo testo, nessun database").expect("scrittura");

    assert_import_rifiutato(&testo, CodiceErrore::BackupNonValido, NON_VALIDO);
}

#[test]
fn un_file_vuoto_viene_rifiutato_e_i_dati_restano_intatti() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let vuoto = cartella.path().join("vuoto.sqlite");
    std::fs::write(&vuoto, "").expect("scrittura");

    assert_import_rifiutato(&vuoto, CodiceErrore::BackupNonValido, NON_VALIDO);
}

#[test]
fn un_database_sqlite_di_un_altra_app_viene_rifiutato_e_i_dati_restano_intatti() {
    assert_import_rifiutato(
        &fixture("altra-app.sqlite"),
        CodiceErrore::BackupNonValido,
        NON_VALIDO,
    );
}

#[test]
fn un_database_con_le_tabelle_dell_app_ma_senza_versione_viene_rifiutato() {
    assert_import_rifiutato(
        &fixture("senza-versione.sqlite"),
        CodiceErrore::BackupNonValido,
        NON_VALIDO,
    );
}

#[test]
fn un_file_inesistente_non_viene_importato_e_i_dati_restano_intatti() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");

    assert_import_rifiutato(
        &cartella.path().join("sparito.sqlite"),
        CodiceErrore::BackupNonImportato,
        "Backup non importato: i dati attuali non sono cambiati.",
    );
}

#[test]
fn un_backup_di_una_versione_piu_recente_viene_rifiutato_e_i_dati_restano_intatti() {
    assert_import_rifiutato(
        &fixture("backup-versione-futura.sqlite"),
        CodiceErrore::BackupPiuRecente,
        "Il Backup viene da una versione più recente dell'app: aggiorna l'app e riprova.",
    );
}

#[test]
fn un_backup_di_una_versione_precedente_viene_importato_e_migrato() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let file = cartella.path().join("finanze.sqlite");
    let mut finanze = apri(&file);
    let sorgente = fixture("backup-versione-1.sqlite");

    finanze.importa_backup(&sorgente).expect("import");

    let movimenti = finanze.elenca_movimenti().expect("elenco");
    assert_eq!(
        movimenti
            .iter()
            .map(|m| m.descrizione.as_deref().unwrap_or_default())
            .collect::<Vec<_>>(),
        [
            "Svago 2025-12-20",
            "Spesa 2025-12-05",
            "Stipendio 2025-12-01"
        ]
    );
    assert!(movimenti.iter().all(|m| m.conto_id.is_none()));
    assert!(finanze.elenca_conti().expect("elenco conti").is_empty());
    assert!(categoria(&finanze, "Palestra").archiviata);
    assert_eq!(
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco categorie patrimoniali")
            .len(),
        10,
        "il Patrimonio parte dalle Categorie patrimoniali predefinite"
    );
    registra(&mut finanze, "2026-01-02", "Casa", "700");
    // Un Backup esportato dopo la migrazione si importa a sua volta.
    let riesportato = cartella.path().join("riesportato.sqlite");
    finanze.esporta_backup(&riesportato).expect("export");
    let mut altro = apri(&cartella.path().join("altro.sqlite"));
    altro.importa_backup(&riesportato).expect("import");
    assert_eq!(dati(&altro), dati(&finanze));
    assert!(sorgente.exists(), "il Backup scelto non viene toccato");
}

// Annullamento dell'import

#[test]
fn annullare_senza_un_import_precedente_e_un_errore_dedicato() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut finanze = apri(&cartella.path().join("finanze.sqlite"));
    registra(&mut finanze, "2026-01-12", "Spesa", "45,90");
    let prima = dati(&finanze);

    let errore = finanze.annulla_import().expect_err("nulla da annullare");

    assert_eq!(errore.codice(), CodiceErrore::NessunImportDaAnnullare);
    assert_eq!(
        errore.to_string(),
        "Non c'è alcun import da annullare: i dati attuali non sono cambiati."
    );
    assert_eq!(dati(&finanze), prima);
}

#[test]
fn annullare_l_import_ripristina_esattamente_i_dati_di_prima() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut origine = apri(&cartella.path().join("origine.sqlite"));
    registra(&mut origine, "2026-01-10", "Stipendio", "1.800,00");
    let backup = cartella.path().join("backup.sqlite");
    origine.esporta_backup(&backup).expect("export");
    let file = cartella.path().join("finanze.sqlite");
    let mut finanze = apri(&file);
    registra(&mut finanze, "2025-06-01", "Casa", "700");
    registra(&mut finanze, "2025-06-02", "Spesa", "45,90");
    let viaggi = finanze
        .crea_categoria("Viaggi", pf_core::Tipo::Uscita)
        .expect("creazione categoria");
    finanze
        .archivia_categoria(viaggi.id)
        .expect("archiviazione");
    let prima = dati(&finanze);
    finanze.importa_backup(&backup).expect("import");

    finanze.annulla_import().expect("annullamento");

    assert_eq!(dati(&finanze), prima);
    registra(&mut finanze, "2025-06-03", "Svago", "20");
    assert_eq!(finanze.elenca_movimenti().expect("elenco").len(), 3);
    drop(finanze);
    assert_eq!(apri(&file).elenca_movimenti().expect("elenco").len(), 3);
}

/// Esporta in `cartella/nome` un Backup con un solo Movimento.
fn backup_con(cartella: &Path, nome: &str, data: &str) -> PathBuf {
    let mut origine = apri(&cartella.join(format!("origine-{nome}")));
    registra(&mut origine, data, "Spesa", "10");
    let backup = cartella.join(nome);
    origine.esporta_backup(&backup).expect("export");
    backup
}

#[test]
fn annullare_dopo_due_import_ripristina_i_dati_di_prima_dell_ultimo() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let primo = backup_con(cartella.path(), "primo.sqlite", "2026-01-01");
    let secondo = backup_con(cartella.path(), "secondo.sqlite", "2026-02-01");
    let mut finanze = apri(&cartella.path().join("finanze.sqlite"));
    registra(&mut finanze, "2025-06-01", "Casa", "700");
    finanze.importa_backup(&primo).expect("primo import");
    let dopo_il_primo = dati(&finanze);
    finanze.importa_backup(&secondo).expect("secondo import");

    finanze.annulla_import().expect("annullamento");

    assert_eq!(dati(&finanze), dopo_il_primo);
}

#[test]
fn un_import_rifiutato_non_sovrascrive_la_copia_dell_import_precedente() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let backup = backup_con(cartella.path(), "backup.sqlite", "2026-01-01");
    let mut finanze = apri(&cartella.path().join("finanze.sqlite"));
    registra(&mut finanze, "2025-06-01", "Casa", "700");
    let prima = dati(&finanze);
    finanze.importa_backup(&backup).expect("import");
    finanze
        .importa_backup(fixture("altra-app.sqlite"))
        .expect_err("import rifiutato");

    finanze.annulla_import().expect("annullamento");

    assert_eq!(dati(&finanze), prima);
}

#[test]
fn annullare_l_import_nel_database_in_memoria_e_un_errore_dedicato() {
    let mut finanze = Finanze::in_memoria().expect("database in memoria");

    let errore = finanze
        .annulla_import()
        .expect_err("annullamento rifiutato");

    assert_eq!(errore.codice(), CodiceErrore::ImportNonDisponibile);
}

// Patrimonio

/// Il Patrimonio di un anno: unico punto che legge `patrimonio_annuale`.
fn patrimonio_dell_anno(finanze: &Finanze, anno: i32) -> PatrimonioAnnuale {
    finanze
        .patrimonio_annuale(anno, 2026, 12, Vista::Mese)
        .expect("lettura patrimonio")
}

/// Categorie patrimoniali, anni con Valori e Patrimonio di ognuno, per
/// confrontare i dati del Patrimonio prima e dopo.
type DatiPatrimonio = (Vec<CategoriaPatrimoniale>, Vec<i32>, Vec<PatrimonioAnnuale>);

fn dati_patrimonio(finanze: &Finanze) -> DatiPatrimonio {
    let anni = finanze
        .anni_disponibili_patrimonio(2026, 2026)
        .expect("anni patrimonio");
    let patrimoni = anni
        .iter()
        .map(|&anno| patrimonio_dell_anno(finanze, anno))
        .collect();
    (
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco categorie patrimoniali"),
        anni,
        patrimoni,
    )
}

fn categoria_patrimoniale(finanze: &Finanze, nome: &str) -> CategoriaPatrimoniale {
    finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco categorie patrimoniali")
        .into_iter()
        .find(|c| c.nome == nome)
        .expect("categoria patrimoniale")
}

/// Crea una Voce nella Categoria patrimoniale indicata e ne imposta i Valori
/// `(anno, mese, importo)`; ne restituisce l'id.
fn voce_con_valori(
    finanze: &mut Finanze,
    nome: &str,
    nome_categoria: &str,
    valori: &[(i32, u32, &str)],
) -> i64 {
    let categoria = categoria_patrimoniale(finanze, nome_categoria);
    let voce = finanze
        .crea_voce_patrimoniale(nome, categoria.id)
        .expect("creazione voce");
    for &(anno, mese, importo) in valori {
        finanze
            .imposta_valore(voce.id, anno, mese, importo)
            .expect("impostazione valore");
    }
    voce.id
}

#[test]
fn export_e_import_conservano_categorie_patrimoniali_voci_e_valori() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut origine = apri(&cartella.path().join("origine.sqlite"));
    voce_con_valori(
        &mut origine,
        "Conto Fineco",
        "Liquidità",
        &[
            (2025, 12, "4.200,00"),
            (2026, 1, "4.350,50"),
            (2026, 2, "0"),
        ],
    );
    voce_con_valori(&mut origine, "Mutuo casa", "Mutui", &[(2026, 1, "120.000")]);
    let unicredit = voce_con_valori(
        &mut origine,
        "Conto Unicredit",
        "Liquidità",
        &[(2025, 6, "300")],
    );
    origine
        .chiudi_voce_patrimoniale(unicredit)
        .expect("chiusura");
    let arte = origine
        .crea_categoria_patrimoniale("Arte", Lato::Attivita)
        .expect("creazione categoria patrimoniale");
    origine
        .archivia_categoria_patrimoniale(arte.id)
        .expect("archiviazione");
    let backup = cartella.path().join("backup.sqlite");
    origine.esporta_backup(&backup).expect("export");
    let mut destinazione = apri(&cartella.path().join("destinazione.sqlite"));

    destinazione.importa_backup(&backup).expect("import");

    let dati = dati_patrimonio(&destinazione);
    assert_eq!(dati, dati_patrimonio(&origine));
    let (_, anni, patrimoni) = dati;
    assert_eq!(anni, [2026, 2025]);
    assert!(categoria_patrimoniale(&destinazione, "Arte").archiviata);
    let voci_2026: Vec<&str> = patrimoni[0].lati[0]
        .categorie
        .iter()
        .flat_map(|c| &c.voci)
        .map(|v| v.nome.as_str())
        .collect();
    assert_eq!(
        voci_2026,
        ["Conto Fineco"],
        "la Voce chiusa non compare nel 2026"
    );
    let unicredit = patrimoni[1].lati[0]
        .categorie
        .iter()
        .flat_map(|c| &c.voci)
        .find(|v| v.nome == "Conto Unicredit")
        .expect("la Voce chiusa compare nel 2025");
    assert!(unicredit.chiusa);
    let netti: Vec<Option<i64>> = patrimoni[0].periodi.iter().map(|p| p.netto).collect();
    assert_eq!(netti[..3], [Some(-11_564_950), Some(0), None]);
}

#[test]
fn importare_un_backup_sostituisce_anche_il_patrimonio_e_annullare_lo_ripristina() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut origine = apri(&cartella.path().join("origine.sqlite"));
    voce_con_valori(
        &mut origine,
        "Conto Fineco",
        "Liquidità",
        &[(2026, 1, "100")],
    );
    let backup = cartella.path().join("backup.sqlite");
    origine.esporta_backup(&backup).expect("export");
    let mut destinazione = apri(&cartella.path().join("destinazione.sqlite"));
    voce_con_valori(
        &mut destinazione,
        "Appartamento",
        "Immobili",
        &[(2024, 6, "250.000")],
    );
    destinazione
        .crea_categoria_patrimoniale("Orologi", Lato::Attivita)
        .expect("creazione categoria patrimoniale");
    let prima = dati_patrimonio(&destinazione);

    destinazione.importa_backup(&backup).expect("import");

    assert_eq!(dati_patrimonio(&destinazione), dati_patrimonio(&origine));
    destinazione.annulla_import().expect("annullamento");
    assert_eq!(dati_patrimonio(&destinazione), prima);
}

#[test]
fn un_backup_della_versione_1_mostra_un_patrimonio_vuoto() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let mut finanze = apri(&cartella.path().join("finanze.sqlite"));
    voce_con_valori(
        &mut finanze,
        "Conto Fineco",
        "Liquidità",
        &[(2025, 3, "100")],
    );

    finanze
        .importa_backup(fixture("backup-versione-1.sqlite"))
        .expect("import");

    assert_eq!(
        finanze
            .anni_disponibili_patrimonio(2026, 2026)
            .expect("anni patrimonio"),
        [2026]
    );
    let patrimonio = patrimonio_dell_anno(&finanze, 2026);
    assert!(patrimonio.lati.iter().all(|l| l.categorie.is_empty()));
    assert!(patrimonio.periodi.iter().all(|p| p.netto.is_none()));
    assert!(
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco categorie patrimoniali")
            .iter()
            .all(|c| c.voci == 0 && !c.archiviata)
    );
}
