use pf_core::{FiltroCategorie, Finanze, Tipo};

fn nomi_per_tipo(finanze: &Finanze, tipo: Tipo) -> Vec<String> {
    finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco categorie")
        .into_iter()
        .filter(|c| c.tipo == tipo)
        .map(|c| c.nome)
        .collect()
}

#[test]
fn un_db_nuovo_contiene_le_categorie_predefinite_divise_per_tipo() {
    let finanze = Finanze::in_memoria().expect("apertura in memoria");

    assert_eq!(
        nomi_per_tipo(&finanze, Tipo::Entrata),
        ["Altre entrate", "Rimborsi", "Stipendio"]
    );
    assert_eq!(
        nomi_per_tipo(&finanze, Tipo::Uscita),
        [
            "Altre uscite",
            "Bollette",
            "Casa",
            "Salute",
            "Spesa",
            "Svago",
            "Trasporti"
        ]
    );
}

#[test]
fn le_categorie_predefinite_sono_attive() {
    let finanze = Finanze::in_memoria().expect("apertura in memoria");

    let categorie = finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco");

    assert!(categorie.iter().all(|c| !c.archiviata));
}

#[test]
fn riaprire_un_db_esistente_non_duplica_le_categorie_predefinite() {
    let cartella = tempfile::tempdir().expect("cartella temporanea");
    let file = cartella.path().join("finanze.sqlite");

    let prima = Finanze::apri(&file)
        .expect("prima apertura")
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco");
    let dopo = Finanze::apri(&file)
        .expect("seconda apertura")
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco");

    assert_eq!(prima.len(), 10);
    assert_eq!(dopo, prima);
}
