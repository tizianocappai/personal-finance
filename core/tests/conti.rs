use pf_core::{CodiceErrore, Finanze};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

#[test]
fn un_db_nuovo_non_ha_conti() {
    assert!(finanze().elenca_conti().expect("elenco").is_empty());
}

#[test]
fn un_conto_creato_compare_nell_elenco_con_nome_ripulito_attivo_e_senza_movimenti() {
    let mut finanze = finanze();

    let creato = finanze.crea_conto("  Conto corrente ").expect("creazione");

    assert_eq!(creato.nome, "Conto corrente");
    assert!(!creato.archiviato);
    assert_eq!(creato.movimenti, 0);
    assert_eq!(finanze.elenca_conti().expect("elenco"), [creato]);
}

#[test]
fn i_conti_sono_elencati_in_ordine_alfabetico_ignorando_le_maiuscole() {
    let mut finanze = finanze();
    for nome in ["contanti", "Carta di credito", "Conto corrente"] {
        finanze.crea_conto(nome).expect("creazione");
    }

    let nomi: Vec<String> = finanze
        .elenca_conti()
        .expect("elenco")
        .into_iter()
        .map(|c| c.nome)
        .collect();

    assert_eq!(nomi, ["Carta di credito", "contanti", "Conto corrente"]);
}

#[test]
fn un_nome_vuoto_o_di_soli_spazi_e_rifiutato() {
    let mut finanze = finanze();

    for nome in ["", "   "] {
        let errore = finanze.crea_conto(nome).unwrap_err();
        assert_eq!(errore.codice(), CodiceErrore::NomeVuoto);
        assert_eq!(errore.to_string(), "Inserisci un nome.");
    }
    assert!(finanze.elenca_conti().expect("elenco").is_empty());
}

#[test]
fn il_nome_e_unico_ignorando_maiuscole_e_spazi() {
    let mut finanze = finanze();
    finanze.crea_conto("Contanti").expect("creazione");

    let errore = finanze.crea_conto(" CONTANTI  ").unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeContoDuplicato);
    assert_eq!(
        errore.to_string(),
        "Esiste già un conto chiamato «Contanti»."
    );
    assert_eq!(finanze.elenca_conti().expect("elenco").len(), 1);
}
