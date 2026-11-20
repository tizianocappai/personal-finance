use pf_core::{CodiceErrore, FiltroCategorie, Finanze, Tipo};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

#[test]
fn una_categoria_creata_compare_nell_elenco_con_nome_ripulito_e_tipo() {
    let mut finanze = finanze();

    let creata = finanze
        .crea_categoria("  Regali ", Tipo::Uscita)
        .expect("creazione");

    assert_eq!(creata.nome, "Regali");
    assert_eq!(creata.tipo, Tipo::Uscita);
    assert!(!creata.archiviata);
    assert_eq!(creata.movimenti, 0);
    let elenco = finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco");
    assert!(elenco.contains(&creata));
}

#[test]
fn un_nome_vuoto_o_di_soli_spazi_e_rifiutato() {
    let mut finanze = finanze();

    for nome in ["", "   "] {
        let errore = finanze.crea_categoria(nome, Tipo::Entrata).unwrap_err();
        assert_eq!(errore.codice(), CodiceErrore::NomeVuoto);
    }
    assert_eq!(
        finanze
            .elenca_categorie(&FiltroCategorie::default())
            .expect("elenco")
            .len(),
        10
    );
}

#[test]
fn il_nome_e_unico_per_tipo_ignorando_maiuscole_e_spazi() {
    let mut finanze = finanze();

    let errore = finanze
        .crea_categoria(" spesa  ", Tipo::Uscita)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeCategoriaDuplicato);
    assert_eq!(
        errore.to_string(),
        "Esiste già una categoria di Uscita chiamata «Spesa»."
    );
}

#[test]
fn lo_stesso_nome_e_ammesso_in_tipi_diversi() {
    let mut finanze = finanze();

    let creata = finanze
        .crea_categoria("Spesa", Tipo::Entrata)
        .expect("creazione");

    assert_eq!(creata.tipo, Tipo::Entrata);
    let omonime = finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco")
        .into_iter()
        .filter(|c| c.nome == "Spesa")
        .count();
    assert_eq!(omonime, 2);
}

fn categoria_chiamata(finanze: &Finanze, nome: &str, tipo: Tipo) -> pf_core::Categoria {
    finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco")
        .into_iter()
        .find(|c| c.nome == nome && c.tipo == tipo)
        .unwrap_or_else(|| panic!("categoria {nome} assente"))
}

#[test]
fn rinominare_cambia_il_nome_e_mantiene_id_e_tipo() {
    let mut finanze = finanze();
    let svago = categoria_chiamata(&finanze, "Svago", Tipo::Uscita);

    let rinominata = finanze
        .rinomina_categoria(svago.id, " Tempo libero ")
        .expect("rinomina");

    assert_eq!(rinominata.id, svago.id);
    assert_eq!(rinominata.nome, "Tempo libero");
    assert_eq!(rinominata.tipo, Tipo::Uscita);
    assert_eq!(
        categoria_chiamata(&finanze, "Tempo libero", Tipo::Uscita),
        rinominata
    );
    assert!(
        finanze
            .elenca_categorie(&FiltroCategorie::default())
            .expect("elenco")
            .iter()
            .all(|c| c.nome != "Svago")
    );
}

#[test]
fn rinominare_cambiando_solo_le_maiuscole_e_ammesso() {
    let mut finanze = finanze();
    let casa = categoria_chiamata(&finanze, "Casa", Tipo::Uscita);

    let rinominata = finanze
        .rinomina_categoria(casa.id, "CASA")
        .expect("rinomina");

    assert_eq!(rinominata.nome, "CASA");
}

#[test]
fn rinominare_con_il_nome_di_un_altra_categoria_dello_stesso_tipo_e_rifiutato() {
    let mut finanze = finanze();
    let casa = categoria_chiamata(&finanze, "Casa", Tipo::Uscita);

    let errore = finanze.rinomina_categoria(casa.id, "bollette").unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeCategoriaDuplicato);
    assert_eq!(
        errore.to_string(),
        "Esiste già una categoria di Uscita chiamata «Bollette»."
    );
    assert_eq!(categoria_chiamata(&finanze, "Casa", Tipo::Uscita), casa);
}

#[test]
fn rinominare_con_il_nome_di_una_categoria_dell_altro_tipo_e_ammesso() {
    let mut finanze = finanze();
    let casa = categoria_chiamata(&finanze, "Casa", Tipo::Uscita);

    let rinominata = finanze
        .rinomina_categoria(casa.id, "Stipendio")
        .expect("rinomina");

    assert_eq!(rinominata.tipo, Tipo::Uscita);
}

#[test]
fn rinominare_con_nome_vuoto_e_rifiutato() {
    let mut finanze = finanze();
    let casa = categoria_chiamata(&finanze, "Casa", Tipo::Uscita);

    let errore = finanze.rinomina_categoria(casa.id, "  ").unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeVuoto);
}

#[test]
fn rinominare_una_categoria_inesistente_e_rifiutato() {
    let mut finanze = finanze();

    let errore = finanze.rinomina_categoria(9999, "Nuovo").unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaNonTrovata);
}

#[test]
fn una_categoria_senza_movimenti_ha_conteggio_zero() {
    // Il conteggio con Movimenti reali è provato in `core/src/lib.rs` (test
    // interno): la facciata non crea ancora Movimenti (ticket #9).
    let finanze = finanze();

    assert!(
        finanze
            .elenca_categorie(&FiltroCategorie::default())
            .expect("elenco")
            .iter()
            .all(|c| c.movimenti == 0)
    );
}
