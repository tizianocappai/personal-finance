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

// Rinomina

#[test]
fn rinominare_una_voce_cambia_il_nome_ripulito_e_lascia_la_categoria() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let voce = finanze
        .crea_voce_patrimoniale("Conto Fineco", liquidita.id)
        .unwrap();

    let rinominata = finanze
        .rinomina_voce_patrimoniale(voce.id, "  Conto Fineco cointestato ")
        .expect("rinomina");

    assert_eq!(rinominata.nome, "Conto Fineco cointestato");
    assert_eq!(rinominata.categoria_id, liquidita.id);
}

#[test]
fn una_voce_si_puo_rinominare_cambiando_solo_le_maiuscole() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let voce = finanze
        .crea_voce_patrimoniale("conto fineco", liquidita.id)
        .unwrap();

    let rinominata = finanze
        .rinomina_voce_patrimoniale(voce.id, "Conto Fineco")
        .expect("rinomina");

    assert_eq!(rinominata.nome, "Conto Fineco");
}

#[test]
fn rinominare_una_voce_col_nome_di_un_altra_e_rifiutato() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    finanze
        .crea_voce_patrimoniale("Conto Fineco", liquidita.id)
        .unwrap();
    let contanti = finanze
        .crea_voce_patrimoniale("Contanti", liquidita.id)
        .unwrap();

    let errore = finanze
        .rinomina_voce_patrimoniale(contanti.id, "CONTO FINECO")
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeVocePatrimonialeDuplicato);
}

#[test]
fn rinominare_una_voce_inesistente_e_un_errore() {
    let errore = finanze()
        .rinomina_voce_patrimoniale(999, "Auto")
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::VocePatrimonialeNonTrovata);
}

// Chiusura e riapertura

#[test]
fn chiudere_una_voce_la_rende_chiusa_e_riaprirla_la_riporta_in_uso() {
    let mut finanze = finanze();
    let mutui = categoria(&finanze, "Mutui");
    let voce = finanze
        .crea_voce_patrimoniale("Mutuo casa", mutui.id)
        .unwrap();

    let chiusa = finanze.chiudi_voce_patrimoniale(voce.id).expect("chiusura");
    assert!(chiusa.chiusa);

    let riaperta = finanze
        .riapri_voce_patrimoniale(voce.id)
        .expect("riapertura");
    assert!(!riaperta.chiusa);
}

#[test]
fn il_nome_di_una_voce_chiusa_resta_occupato_per_creare_e_per_rinominare() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    let auto = finanze.crea_voce_patrimoniale("Auto", veicoli.id).unwrap();
    finanze.chiudi_voce_patrimoniale(auto.id).unwrap();
    let moto = finanze.crea_voce_patrimoniale("Moto", veicoli.id).unwrap();

    let creazione = finanze
        .crea_voce_patrimoniale("auto", veicoli.id)
        .unwrap_err();
    let rinomina = finanze
        .rinomina_voce_patrimoniale(moto.id, "AUTO")
        .unwrap_err();

    for errore in [creazione, rinomina] {
        assert_eq!(
            errore.codice(),
            CodiceErrore::NomeVocePatrimonialeDuplicatoChiusa
        );
        assert_eq!(
            errore.to_string(),
            "Esiste già una voce patrimoniale chiamata «Auto», chiusa: riaprila invece di ricrearla."
        );
    }
}

#[test]
fn una_voce_chiusa_accetta_ancora_valori_per_correggere_la_storia() {
    let mut finanze = finanze();
    let mutui = categoria(&finanze, "Mutui");
    let mutuo = finanze
        .crea_voce_patrimoniale("Mutuo casa", mutui.id)
        .unwrap();
    finanze.chiudi_voce_patrimoniale(mutuo.id).unwrap();

    let valore = finanze
        .imposta_valore(mutuo.id, 2025, 6, "1.200")
        .expect("valore su voce chiusa");

    assert_eq!(valore.centesimi(), 120_000);
}

#[test]
fn una_categoria_patrimoniale_si_archivia_quando_tutte_le_sue_voci_sono_chiuse() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    let auto = finanze.crea_voce_patrimoniale("Auto", veicoli.id).unwrap();
    let moto = finanze.crea_voce_patrimoniale("Moto", veicoli.id).unwrap();
    finanze.chiudi_voce_patrimoniale(auto.id).unwrap();

    let errore = finanze
        .archivia_categoria_patrimoniale(veicoli.id)
        .unwrap_err();
    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeConVociAperte
    );

    finanze.chiudi_voce_patrimoniale(moto.id).unwrap();
    let archiviata = finanze
        .archivia_categoria_patrimoniale(veicoli.id)
        .expect("archiviazione");
    assert!(archiviata.archiviata);
}

// Spostamento

#[test]
fn spostare_una_voce_la_porta_in_un_altra_categoria_dello_stesso_lato() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let investimenti = categoria(&finanze, "Investimenti");
    let voce = finanze
        .crea_voce_patrimoniale("Conto deposito", liquidita.id)
        .unwrap();

    let spostata = finanze
        .sposta_voce_patrimoniale(voce.id, investimenti.id)
        .expect("spostamento");

    assert_eq!(spostata.categoria_id, investimenti.id);
    assert_eq!(categoria(&finanze, "Liquidità").voci, 0);
    assert_eq!(categoria(&finanze, "Investimenti").voci, 1);
}

#[test]
fn spostare_una_voce_verso_l_altro_lato_e_rifiutato() {
    let mut finanze = finanze();
    let immobili = categoria(&finanze, "Immobili");
    let mutui = categoria(&finanze, "Mutui");
    let voce = finanze.crea_voce_patrimoniale("Casa", immobili.id).unwrap();

    let errore = finanze
        .sposta_voce_patrimoniale(voce.id, mutui.id)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::SpostamentoVoceAltroLato);
    assert_eq!(
        errore.to_string(),
        "«Mutui» è una categoria patrimoniale delle passività: una voce si sposta solo tra categorie dello stesso lato."
    );
    assert_eq!(categoria(&finanze, "Immobili").voci, 1);
}

#[test]
fn spostare_una_voce_in_una_categoria_patrimoniale_archiviata_e_rifiutato() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let crediti = categoria(&finanze, "Crediti");
    finanze.archivia_categoria_patrimoniale(crediti.id).unwrap();
    let voce = finanze
        .crea_voce_patrimoniale("Prestito a Marco", liquidita.id)
        .unwrap();

    let errore = finanze
        .sposta_voce_patrimoniale(voce.id, crediti.id)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeArchiviata
    );
}

#[test]
fn spostare_una_voce_in_una_categoria_patrimoniale_inesistente_e_un_errore() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let voce = finanze
        .crea_voce_patrimoniale("Contanti", liquidita.id)
        .unwrap();

    let errore = finanze.sposta_voce_patrimoniale(voce.id, 999).unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeNonTrovata
    );
}

#[test]
fn riaprire_una_voce_di_una_categoria_patrimoniale_archiviata_e_rifiutato() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    let auto = finanze.crea_voce_patrimoniale("Auto", veicoli.id).unwrap();
    finanze.chiudi_voce_patrimoniale(auto.id).unwrap();
    finanze.archivia_categoria_patrimoniale(veicoli.id).unwrap();

    let errore = finanze.riapri_voce_patrimoniale(auto.id).unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::RiaperturaVoceInCategoriaArchiviata
    );
    assert_eq!(
        errore.to_string(),
        "«Veicoli» è archiviata: riattivala o sposta la voce in una categoria patrimoniale attiva prima di riaprirla."
    );
}

#[test]
fn una_voce_chiusa_si_sposta_da_una_categoria_archiviata_e_poi_si_riapre() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    let crediti = categoria(&finanze, "Crediti");
    let auto = finanze.crea_voce_patrimoniale("Auto", veicoli.id).unwrap();
    finanze.chiudi_voce_patrimoniale(auto.id).unwrap();
    finanze.archivia_categoria_patrimoniale(veicoli.id).unwrap();

    finanze
        .sposta_voce_patrimoniale(auto.id, crediti.id)
        .expect("spostamento");
    let riaperta = finanze
        .riapri_voce_patrimoniale(auto.id)
        .expect("riapertura");

    assert!(!riaperta.chiusa);
    assert_eq!(riaperta.categoria_id, crediti.id);
}

// Eliminazione

#[test]
fn eliminare_una_voce_senza_valori_la_toglie_e_la_restituisce_com_era() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let voce = finanze
        .crea_voce_patrimoniale("Conto sbagliato", liquidita.id)
        .unwrap();

    let eliminata = finanze
        .elimina_voce_patrimoniale(voce.id)
        .expect("eliminazione");

    assert_eq!(eliminata, voce);
    assert_eq!(categoria(&finanze, "Liquidità").voci, 0);
    let errore = finanze
        .rinomina_voce_patrimoniale(voce.id, "Altro")
        .unwrap_err();
    assert_eq!(errore.codice(), CodiceErrore::VocePatrimonialeNonTrovata);
}

#[test]
fn eliminare_una_voce_con_valori_e_rifiutato() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let voce = finanze
        .crea_voce_patrimoniale("Conto Fineco", liquidita.id)
        .unwrap();
    finanze.imposta_valore(voce.id, 2025, 12, "0").unwrap();
    finanze.imposta_valore(voce.id, 2026, 1, "100").unwrap();

    let errore = finanze.elimina_voce_patrimoniale(voce.id).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::VocePatrimonialeConValori);
    assert_eq!(
        errore.to_string(),
        "«Conto Fineco» ha 2 valori: per toglierla dagli anni successivi chiudila."
    );
    assert_eq!(categoria(&finanze, "Liquidità").voci, 1);
}

#[test]
fn annullare_l_eliminazione_ricrea_la_voce_con_lo_stesso_id_e_stato() {
    let mut finanze = finanze();
    let mutui = categoria(&finanze, "Mutui");
    let voce = finanze
        .crea_voce_patrimoniale("Mutuo casa", mutui.id)
        .unwrap();
    let chiusa = finanze.chiudi_voce_patrimoniale(voce.id).unwrap();
    let eliminata = finanze.elimina_voce_patrimoniale(voce.id).unwrap();

    let ricreata = finanze
        .annulla_eliminazione_voce_patrimoniale(&eliminata)
        .expect("annulla");

    assert_eq!(ricreata, chiusa);
    assert_eq!(categoria(&finanze, "Mutui").voci, 1);
}

#[test]
fn annullare_l_eliminazione_rifiuta_un_nome_preso_nel_frattempo() {
    let mut finanze = finanze();
    let liquidita = categoria(&finanze, "Liquidità");
    let voce = finanze
        .crea_voce_patrimoniale("Contanti", liquidita.id)
        .unwrap();
    let eliminata = finanze.elimina_voce_patrimoniale(voce.id).unwrap();
    finanze
        .crea_voce_patrimoniale("contanti", liquidita.id)
        .unwrap();

    let errore = finanze
        .annulla_eliminazione_voce_patrimoniale(&eliminata)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeVocePatrimonialeDuplicato);
}

#[test]
fn annullare_l_eliminazione_di_una_voce_aperta_in_una_categoria_ora_archiviata_e_rifiutato() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    let voce = finanze.crea_voce_patrimoniale("Auto", veicoli.id).unwrap();
    let eliminata = finanze.elimina_voce_patrimoniale(voce.id).unwrap();
    finanze.archivia_categoria_patrimoniale(veicoli.id).unwrap();

    let errore = finanze
        .annulla_eliminazione_voce_patrimoniale(&eliminata)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeArchiviata
    );
    assert_eq!(categoria(&finanze, "Veicoli").voci, 0);
}
