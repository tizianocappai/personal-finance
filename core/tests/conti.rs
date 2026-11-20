use pf_core::{CodiceErrore, Conto, FiltroCategorie, Finanze, NuovoMovimento};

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

// Conto sul Movimento

fn movimento(finanze: &Finanze, conto_id: Option<i64>) -> NuovoMovimento {
    let spesa = finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco categorie")
        .into_iter()
        .find(|c| c.nome == "Spesa")
        .expect("categoria predefinita");
    NuovoMovimento {
        data: "2026-03-02".into(),
        tipo: spesa.tipo,
        categoria_id: spesa.id,
        conto_id,
        importo: "10".into(),
        descrizione: None,
    }
}

fn conto(finanze: &Finanze, id: i64) -> Conto {
    finanze
        .elenca_conti()
        .expect("elenco")
        .into_iter()
        .find(|c| c.id == id)
        .expect("conto")
}

#[test]
fn un_movimento_si_registra_senza_conto() {
    let mut finanze = finanze();

    let creato = finanze
        .crea_movimento(movimento(&finanze, None))
        .expect("creazione");

    assert_eq!(creato.conto_id, None);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

#[test]
fn un_movimento_si_registra_con_un_conto_che_ne_conta_i_movimenti() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");

    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id)))
        .expect("creazione");

    assert_eq!(creato.conto_id, Some(contanti.id));
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
    assert_eq!(conto(&finanze, contanti.id).movimenti, 1);
}

#[test]
fn lo_stesso_conto_vale_per_entrate_e_uscite() {
    let mut finanze = finanze();
    let corrente = finanze
        .crea_conto("Conto corrente")
        .expect("creazione conto");
    let stipendio = finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco categorie")
        .into_iter()
        .find(|c| c.nome == "Stipendio")
        .expect("categoria predefinita");

    finanze
        .crea_movimento(movimento(&finanze, Some(corrente.id)))
        .expect("uscita");
    finanze
        .crea_movimento(NuovoMovimento {
            tipo: stipendio.tipo,
            categoria_id: stipendio.id,
            ..movimento(&finanze, Some(corrente.id))
        })
        .expect("entrata");

    assert_eq!(conto(&finanze, corrente.id).movimenti, 2);
}

#[test]
fn un_movimento_con_un_conto_inesistente_e_rifiutato() {
    let mut finanze = finanze();

    let errore = finanze
        .crea_movimento(movimento(&finanze, Some(9999)))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoNonTrovato);
    assert_eq!(errore.to_string(), "Conto non trovato.");
    assert!(finanze.elenca_movimenti().expect("elenco").is_empty());
}

#[test]
fn in_modifica_il_conto_si_cambia_o_si_toglie() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let carta = finanze
        .crea_conto("Carta di credito")
        .expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id)))
        .expect("creazione");

    let cambiato = finanze
        .modifica_movimento(creato.id, movimento(&finanze, Some(carta.id)))
        .expect("cambio conto");
    assert_eq!(cambiato.conto_id, Some(carta.id));
    assert_eq!(conto(&finanze, contanti.id).movimenti, 0);
    assert_eq!(conto(&finanze, carta.id).movimenti, 1);

    let tolto = finanze
        .modifica_movimento(creato.id, movimento(&finanze, None))
        .expect("rimozione conto");
    assert_eq!(tolto.conto_id, None);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [tolto]);
}

#[test]
fn in_modifica_un_conto_inesistente_e_rifiutato_e_il_movimento_resta_com_era() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id)))
        .expect("creazione");

    let errore = finanze
        .modifica_movimento(creato.id, movimento(&finanze, Some(9999)))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoNonTrovato);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}
