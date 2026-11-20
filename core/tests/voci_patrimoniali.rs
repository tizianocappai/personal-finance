use pf_core::{CategoriaPatrimoniale, CodiceErrore, Finanze};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

fn categoria(finanze: &Finanze, nome: &str) -> CategoriaPatrimoniale {
    finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .find(|c| c.nome == nome)
        .expect("categoria patrimoniale presente")
}

// Creazione

#[test]
fn una_voce_creata_ha_nome_ripulito_la_sua_categoria_ed_e_aperta() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");

    let voce = finanze
        .crea_voce_patrimoniale("  Conto Fineco ", liquidita.id)
        .expect("creazione");

    assert_eq!(voce.nome, "Conto Fineco");
    assert_eq!(voce.categoria_id, liquidita.id);
    assert!(!voce.chiusa);
}

#[test]
fn creare_una_voce_aggiorna_il_conteggio_delle_voci_della_sua_categoria() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");

    finanze
        .crea_voce_patrimoniale("Conto Fineco", liquidita.id)
        .unwrap();
    finanze
        .crea_voce_patrimoniale("Contanti", liquidita.id)
        .unwrap();

    assert_eq!(categoria(&finanze, "Liquidità").voci, 2);
    assert_eq!(categoria(&finanze, "Immobili").voci, 0);
}

#[test]
fn un_nome_vuoto_o_di_soli_spazi_e_rifiutato() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");

    for nome in ["", "   "] {
        let errore = finanze
            .crea_voce_patrimoniale(nome, liquidita.id)
            .unwrap_err();
        assert_eq!(errore.codice(), CodiceErrore::NomeVuoto);
    }
    assert_eq!(categoria(&finanze, "Liquidità").voci, 0);
}

#[test]
fn il_nome_della_voce_e_unico_tra_tutte_le_voci_ignorando_maiuscole_e_spazi() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let investimenti = categoria(&finanze, "Investimenti");
    finanze
        .crea_voce_patrimoniale("Conto Fineco", liquidita.id)
        .unwrap();

    let errore = finanze
        .crea_voce_patrimoniale("  CONTO fineco ", investimenti.id)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeVocePatrimonialeDuplicato);
    assert_eq!(
        errore.to_string(),
        "Esiste già una voce patrimoniale chiamata «Conto Fineco»."
    );
    assert_eq!(categoria(&finanze, "Investimenti").voci, 0);
}

#[test]
fn il_nome_unico_della_voce_ignora_le_maiuscole_anche_fuori_dall_ascii() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    finanze
        .crea_voce_patrimoniale("Città car", veicoli.id)
        .unwrap();

    let errore = finanze
        .crea_voce_patrimoniale("CITTÀ CAR", veicoli.id)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeVocePatrimonialeDuplicato);
}

#[test]
fn una_voce_puo_avere_lo_stesso_nome_di_una_categoria_patrimoniale() {
    let mut finanze = finanze();
    let immobili = categoria(&finanze, "Immobili");

    let voce = finanze
        .crea_voce_patrimoniale("Immobili", immobili.id)
        .expect("creazione");

    assert_eq!(voce.nome, "Immobili");
}

#[test]
fn creare_una_voce_in_una_categoria_patrimoniale_archiviata_e_rifiutato() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    finanze.archivia_categoria_patrimoniale(veicoli.id).unwrap();

    let errore = finanze
        .crea_voce_patrimoniale("Auto", veicoli.id)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeArchiviata
    );
    assert_eq!(
        errore.to_string(),
        "Categoria patrimoniale archiviata: scegline una attiva."
    );
    assert_eq!(categoria(&finanze, "Veicoli").voci, 0);
}

#[test]
fn creare_una_voce_in_una_categoria_patrimoniale_inesistente_e_un_errore() {
    let errore = finanze().crea_voce_patrimoniale("Auto", 999).unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeNonTrovata
    );
}
