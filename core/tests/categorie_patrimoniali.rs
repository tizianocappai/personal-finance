use pf_core::{CategoriaPatrimoniale, CodiceErrore, Finanze, Lato};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

fn nomi_per_lato(finanze: &Finanze, lato: Lato) -> Vec<String> {
    finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .filter(|c| c.lato == lato)
        .map(|c| c.nome)
        .collect()
}

#[test]
fn un_db_nuovo_contiene_le_categorie_patrimoniali_predefinite_divise_per_lato() {
    let finanze = finanze();

    assert_eq!(
        nomi_per_lato(&finanze, Lato::Attivita),
        [
            "Crediti",
            "Immobili",
            "Investimenti",
            "Liquidità",
            "Previdenza",
            "Veicoli"
        ]
    );
    assert_eq!(
        nomi_per_lato(&finanze, Lato::Passivita),
        ["Altri debiti", "Carte di credito", "Mutui", "Prestiti"]
    );
}

#[test]
fn le_categorie_patrimoniali_sono_elencate_prima_le_attivita_poi_le_passivita() {
    let lati: Vec<Lato> = finanze()
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .map(|c| c.lato)
        .collect();

    let prima_passivita = lati.iter().position(|l| *l == Lato::Passivita).unwrap();
    assert!(lati[..prima_passivita].iter().all(|l| *l == Lato::Attivita));
    assert!(
        lati[prima_passivita..]
            .iter()
            .all(|l| *l == Lato::Passivita)
    );
}

#[test]
fn le_categorie_patrimoniali_predefinite_sono_attive_e_senza_voci() {
    let categorie = finanze().elenca_categorie_patrimoniali().expect("elenco");

    assert!(
        categorie
            .iter()
            .all(|c: &CategoriaPatrimoniale| !c.archiviata && c.voci == 0)
    );
}

#[test]
fn le_categorie_patrimoniali_sono_distinte_dalle_categorie_dei_movimenti() {
    let finanze = finanze();

    let movimenti = finanze
        .elenca_categorie(&Default::default())
        .expect("elenco categorie");

    assert!(movimenti.iter().all(|c| c.nome != "Liquidità"));
    assert_eq!(movimenti.len(), 10);
}

// Creazione

#[test]
fn una_categoria_patrimoniale_creata_compare_nell_elenco_con_nome_ripulito_e_lato() {
    let mut finanze = finanze();

    let creata = finanze
        .crea_categoria_patrimoniale("  Arte ", Lato::Attivita)
        .expect("creazione");

    assert_eq!(creata.nome, "Arte");
    assert_eq!(creata.lato, Lato::Attivita);
    assert!(!creata.archiviata);
    assert_eq!(creata.voci, 0);
    assert!(
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco")
            .contains(&creata)
    );
}

#[test]
fn un_nome_vuoto_o_di_soli_spazi_e_rifiutato() {
    let mut finanze = finanze();

    for nome in ["", "   "] {
        let errore = finanze
            .crea_categoria_patrimoniale(nome, Lato::Passivita)
            .unwrap_err();
        assert_eq!(errore.codice(), CodiceErrore::NomeVuoto);
    }
    assert_eq!(
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco")
            .len(),
        10
    );
}

#[test]
fn il_nome_e_unico_ignorando_maiuscole_e_spazi_anche_tra_lati_diversi() {
    let mut finanze = finanze();

    let errore = finanze
        .crea_categoria_patrimoniale(" MUTUI  ", Lato::Attivita)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::NomeCategoriaPatrimonialeDuplicato
    );
    assert_eq!(
        errore.to_string(),
        "Esiste già una categoria patrimoniale chiamata «Mutui»."
    );
    assert_eq!(
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco")
            .len(),
        10
    );
}

#[test]
fn il_nome_unico_ignora_le_maiuscole_anche_fuori_dall_ascii() {
    let mut finanze = finanze();

    let errore = finanze
        .crea_categoria_patrimoniale("LIQUIDITÀ", Lato::Attivita)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::NomeCategoriaPatrimonialeDuplicato
    );
}

fn categoria(finanze: &Finanze, nome: &str) -> CategoriaPatrimoniale {
    finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .find(|c| c.nome == nome)
        .expect("categoria patrimoniale presente")
}

// Rinomina

#[test]
fn rinominare_cambia_il_nome_ma_non_il_lato() {
    let mut finanze = finanze();
    let mutui = categoria(&finanze, "Mutui");

    let rinominata = finanze
        .rinomina_categoria_patrimoniale(mutui.id, " Mutuo casa ")
        .expect("rinomina");

    assert_eq!(rinominata.id, mutui.id);
    assert_eq!(rinominata.nome, "Mutuo casa");
    assert_eq!(rinominata.lato, Lato::Passivita);
    assert_eq!(categoria(&finanze, "Mutuo casa"), rinominata);
}

#[test]
fn rinominare_cambiando_solo_le_maiuscole_e_ammesso() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");

    let rinominata = finanze
        .rinomina_categoria_patrimoniale(veicoli.id, "VEICOLI")
        .expect("rinomina");

    assert_eq!(rinominata.nome, "VEICOLI");
}

#[test]
fn rinominare_col_nome_di_un_altra_categoria_patrimoniale_e_rifiutato() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");

    let errore = finanze
        .rinomina_categoria_patrimoniale(veicoli.id, "prestiti")
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::NomeCategoriaPatrimonialeDuplicato
    );
    assert_eq!(categoria(&finanze, "Veicoli"), veicoli);
}

#[test]
fn rinominare_una_categoria_patrimoniale_inesistente_e_un_errore() {
    let errore = finanze()
        .rinomina_categoria_patrimoniale(999, "Arte")
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeNonTrovata
    );
    assert_eq!(errore.to_string(), "Categoria patrimoniale non trovata.");
}

// Archiviazione

#[test]
fn una_categoria_patrimoniale_archiviata_resta_nell_elenco_come_archiviata() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");

    let archiviata = finanze
        .archivia_categoria_patrimoniale(veicoli.id)
        .expect("archiviazione");

    assert!(archiviata.archiviata);
    assert_eq!(archiviata.lato, Lato::Attivita);
    assert_eq!(categoria(&finanze, "Veicoli"), archiviata);
}

#[test]
fn riattivare_riporta_in_uso_e_ripetere_l_operazione_non_fa_nulla() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");

    finanze.archivia_categoria_patrimoniale(veicoli.id).unwrap();
    let ancora = finanze
        .archivia_categoria_patrimoniale(veicoli.id)
        .expect("seconda archiviazione");
    assert!(ancora.archiviata);

    let riattivata = finanze
        .riattiva_categoria_patrimoniale(veicoli.id)
        .expect("riattivazione");
    assert_eq!(riattivata, veicoli);
    let ancora = finanze
        .riattiva_categoria_patrimoniale(veicoli.id)
        .expect("seconda riattivazione");
    assert_eq!(ancora, veicoli);
}

#[test]
fn archiviare_o_riattivare_una_categoria_patrimoniale_inesistente_e_un_errore() {
    let mut finanze = finanze();

    let archivia = finanze.archivia_categoria_patrimoniale(999).unwrap_err();
    let riattiva = finanze.riattiva_categoria_patrimoniale(999).unwrap_err();

    assert_eq!(
        archivia.codice(),
        CodiceErrore::CategoriaPatrimonialeNonTrovata
    );
    assert_eq!(
        riattiva.codice(),
        CodiceErrore::CategoriaPatrimonialeNonTrovata
    );
}

#[test]
fn un_duplicato_archiviato_suggerisce_di_riattivarlo() {
    let mut finanze = finanze();
    let veicoli = categoria(&finanze, "Veicoli");
    finanze.archivia_categoria_patrimoniale(veicoli.id).unwrap();

    let errore = finanze
        .crea_categoria_patrimoniale("veicoli", Lato::Attivita)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::NomeCategoriaPatrimonialeDuplicatoArchiviata
    );
    assert_eq!(
        errore.to_string(),
        "Esiste già una categoria patrimoniale chiamata «Veicoli», archiviata: riattivala invece di ricrearla."
    );
}

// Eliminazione

#[test]
fn una_categoria_patrimoniale_senza_voci_si_elimina_e_viene_restituita_com_era() {
    let mut finanze = finanze();
    let crediti = categoria(&finanze, "Crediti");

    let eliminata = finanze
        .elimina_categoria_patrimoniale(crediti.id)
        .expect("eliminazione");

    assert_eq!(eliminata, crediti);
    assert!(
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco")
            .iter()
            .all(|c| c.id != crediti.id)
    );
}

#[test]
fn eliminare_una_categoria_patrimoniale_inesistente_e_un_errore() {
    let errore = finanze().elimina_categoria_patrimoniale(999).unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeNonTrovata
    );
}

#[test]
fn annullare_l_eliminazione_ricrea_la_categoria_patrimoniale_con_lato_archiviazione_e_id() {
    let mut finanze = finanze();
    let prestiti = categoria(&finanze, "Prestiti");
    finanze
        .archivia_categoria_patrimoniale(prestiti.id)
        .unwrap();
    let eliminata = finanze
        .elimina_categoria_patrimoniale(prestiti.id)
        .expect("eliminazione");

    let ricreata = finanze
        .annulla_eliminazione_categoria_patrimoniale(&eliminata)
        .expect("annullamento");

    assert_eq!(ricreata, eliminata);
    assert_eq!(ricreata.lato, Lato::Passivita);
    assert!(ricreata.archiviata);
    assert_eq!(categoria(&finanze, "Prestiti"), ricreata);
}

#[test]
fn annullare_l_eliminazione_quando_il_nome_e_stato_preso_non_crea_nulla() {
    let mut finanze = finanze();
    let crediti = categoria(&finanze, "Crediti");
    let eliminata = finanze.elimina_categoria_patrimoniale(crediti.id).unwrap();
    finanze
        .crea_categoria_patrimoniale("CREDITI", Lato::Attivita)
        .expect("creazione omonima");

    let errore = finanze
        .annulla_eliminazione_categoria_patrimoniale(&eliminata)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::NomeCategoriaPatrimonialeDuplicato
    );
    assert_eq!(
        finanze
            .elenca_categorie_patrimoniali()
            .expect("elenco")
            .len(),
        10
    );
}

#[test]
fn una_categoria_patrimoniale_con_voci_non_si_elimina() {
    let mut finanze = finanze();
    let immobili = categoria(&finanze, "Immobili");
    finanze.crea_voce_patrimoniale("Casa", immobili.id).unwrap();

    let errore = finanze
        .elimina_categoria_patrimoniale(immobili.id)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaPatrimonialeInUso);
    assert_eq!(
        errore.to_string(),
        "«Immobili» ha 1 voce: archiviala quando tutte le sue voci sono chiuse."
    );
    assert_eq!(categoria(&finanze, "Immobili").voci, 1);
}

#[test]
fn una_categoria_patrimoniale_con_voci_aperte_non_si_archivia() {
    let mut finanze = finanze();
    let immobili = categoria(&finanze, "Immobili");
    finanze.crea_voce_patrimoniale("Casa", immobili.id).unwrap();
    finanze.crea_voce_patrimoniale("Box", immobili.id).unwrap();

    let errore = finanze
        .archivia_categoria_patrimoniale(immobili.id)
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::CategoriaPatrimonialeConVociAperte
    );
    assert_eq!(
        errore.to_string(),
        "«Immobili» ha 2 voci aperte: archiviala quando tutte le sue voci sono chiuse."
    );
    assert!(!categoria(&finanze, "Immobili").archiviata);
}
