//! Ciclo di vita del Conto: rinomina, archiviazione e riattivazione,
//! eliminazione e suo annullamento.

use pf_core::{CodiceErrore, Conto, FiltroCategorie, Finanze, NuovoMovimento};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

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

// Rinomina

#[test]
fn un_conto_si_rinomina_e_i_movimenti_lo_seguono() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id)))
        .expect("creazione");

    let rinominato = finanze
        .rinomina_conto(contanti.id, "  Portafoglio ")
        .expect("rinomina");

    assert_eq!(rinominato.id, contanti.id);
    assert_eq!(rinominato.nome, "Portafoglio");
    assert_eq!(rinominato.movimenti, 1);
    assert_eq!(finanze.elenca_conti().expect("elenco"), [rinominato]);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

#[test]
fn un_conto_si_rinomina_cambiando_solo_le_maiuscole() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("contanti").expect("creazione conto");

    let rinominato = finanze
        .rinomina_conto(contanti.id, "Contanti")
        .expect("rinomina");

    assert_eq!(rinominato.nome, "Contanti");
}

#[test]
fn la_rinomina_verso_un_nome_vuoto_o_gia_usato_e_rifiutata() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let carta = finanze.crea_conto("Carta").expect("creazione conto");

    let vuoto = finanze.rinomina_conto(carta.id, "  ").unwrap_err();
    assert_eq!(vuoto.codice(), CodiceErrore::NomeVuoto);

    let duplicato = finanze.rinomina_conto(carta.id, " CONTANTI").unwrap_err();
    assert_eq!(duplicato.codice(), CodiceErrore::NomeContoDuplicato);
    assert_eq!(
        duplicato.to_string(),
        "Esiste già un conto chiamato «Contanti»."
    );

    assert_eq!(finanze.elenca_conti().expect("elenco"), [carta, contanti]);
}

#[test]
fn rinominare_un_conto_inesistente_e_un_errore() {
    let errore = finanze().rinomina_conto(999, "Contanti").unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoNonTrovato);
}

// Archiviazione e riattivazione

#[test]
fn un_conto_archiviato_resta_in_elenco_in_fondo_agli_attivi() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");

    let archiviato = finanze.archivia_conto(banca.id).expect("archiviazione");

    assert!(archiviato.archiviato);
    assert_eq!(archiviato.nome, "Banca");
    assert_eq!(
        finanze.elenca_conti().expect("elenco"),
        [contanti, archiviato]
    );
}

#[test]
fn un_conto_archiviato_si_riattiva_e_torna_tra_gli_attivi() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    finanze.archivia_conto(banca.id).expect("archiviazione");

    let riattivato = finanze.riattiva_conto(banca.id).expect("riattivazione");

    assert_eq!(riattivato, banca);
    assert_eq!(finanze.elenca_conti().expect("elenco"), [banca, contanti]);
}

#[test]
fn archiviare_e_riattivare_due_volte_non_cambia_nulla() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");

    finanze.archivia_conto(banca.id).expect("archiviazione");
    assert!(
        finanze
            .archivia_conto(banca.id)
            .expect("di nuovo")
            .archiviato
    );
    finanze.riattiva_conto(banca.id).expect("riattivazione");
    assert_eq!(finanze.riattiva_conto(banca.id).expect("di nuovo"), banca);
}

#[test]
fn archiviare_o_riattivare_un_conto_inesistente_e_un_errore() {
    let mut finanze = finanze();

    for errore in [
        finanze.archivia_conto(999).unwrap_err(),
        finanze.riattiva_conto(999).unwrap_err(),
    ] {
        assert_eq!(errore.codice(), CodiceErrore::ContoNonTrovato);
    }
}

#[test]
fn archiviare_un_conto_lascia_i_suoi_movimenti_come_sono() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(banca.id)))
        .expect("creazione");

    let archiviato = finanze.archivia_conto(banca.id).expect("archiviazione");

    assert_eq!(archiviato.movimenti, 1);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

#[test]
fn il_nome_di_un_conto_archiviato_non_si_riusa_e_si_suggerisce_di_riattivarlo() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    finanze.archivia_conto(banca.id).expect("archiviazione");
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");

    for errore in [
        finanze.crea_conto(" banca").unwrap_err(),
        finanze.rinomina_conto(contanti.id, "BANCA").unwrap_err(),
    ] {
        assert_eq!(errore.codice(), CodiceErrore::NomeContoDuplicatoArchiviato);
        assert_eq!(
            errore.to_string(),
            "Esiste già un conto chiamato «Banca», archiviato: riattivalo invece di ricrearlo."
        );
    }
    assert_eq!(finanze.elenca_conti().expect("elenco").len(), 2);
}

// Conto archiviato sul Movimento

#[test]
fn un_nuovo_movimento_non_puo_usare_un_conto_archiviato() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    finanze.archivia_conto(banca.id).expect("archiviazione");

    let errore = finanze
        .crea_movimento(movimento(&finanze, Some(banca.id)))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoArchiviato);
    assert_eq!(errore.to_string(), "Conto archiviato: scegline uno attivo.");
    assert!(finanze.elenca_movimenti().expect("elenco").is_empty());
}

#[test]
fn in_modifica_un_movimento_tiene_il_suo_conto_archiviato() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(banca.id)))
        .expect("creazione");
    finanze.archivia_conto(banca.id).expect("archiviazione");

    let modificato = finanze
        .modifica_movimento(
            creato.id,
            NuovoMovimento {
                importo: "25".into(),
                ..movimento(&finanze, Some(banca.id))
            },
        )
        .expect("modifica");

    assert_eq!(modificato.conto_id, Some(banca.id));
    assert_eq!(modificato.importo.centesimi(), 2500);
    assert_eq!(conto(&finanze, banca.id).movimenti, 1);
}

#[test]
fn in_modifica_passare_a_un_altro_conto_archiviato_e_rifiutato() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let vecchia_carta = finanze
        .crea_conto("Vecchia carta")
        .expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(banca.id)))
        .expect("creazione");
    finanze
        .archivia_conto(vecchia_carta.id)
        .expect("archiviazione");

    let errore = finanze
        .modifica_movimento(creato.id, movimento(&finanze, Some(vecchia_carta.id)))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoArchiviato);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

#[test]
fn in_modifica_un_movimento_senza_conto_non_puo_prenderne_uno_archiviato() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    finanze.archivia_conto(banca.id).expect("archiviazione");
    let creato = finanze
        .crea_movimento(movimento(&finanze, None))
        .expect("creazione");

    let errore = finanze
        .modifica_movimento(creato.id, movimento(&finanze, Some(banca.id)))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoArchiviato);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

// Eliminazione e annullamento

#[test]
fn un_conto_senza_movimenti_si_elimina() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");

    let eliminato = finanze.elimina_conto(banca.id).expect("eliminazione");

    assert_eq!(eliminato, banca);
    assert_eq!(finanze.elenca_conti().expect("elenco"), [contanti]);
}

#[test]
fn un_conto_con_movimenti_non_si_elimina() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(banca.id)))
        .expect("creazione");
    finanze
        .crea_movimento(movimento(&finanze, Some(banca.id)))
        .expect("creazione");

    let errore = finanze.elimina_conto(banca.id).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoInUso);
    assert_eq!(
        errore.to_string(),
        "«Banca» ha 2 movimenti: archivialo per non usarlo più, oppure riassegna prima i movimenti."
    );
    assert_eq!(conto(&finanze, banca.id).movimenti, 2);
    assert!(
        finanze
            .elenca_movimenti()
            .expect("elenco")
            .contains(&creato)
    );
}

#[test]
fn un_conto_archiviato_con_movimenti_non_si_elimina() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    finanze
        .crea_movimento(movimento(&finanze, Some(banca.id)))
        .expect("creazione");
    finanze.archivia_conto(banca.id).expect("archiviazione");

    let errore = finanze.elimina_conto(banca.id).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoInUso);
    assert_eq!(
        errore.to_string(),
        "«Banca» ha 1 movimento: archivialo per non usarlo più, oppure riassegna prima i movimenti."
    );
}

#[test]
fn eliminare_un_conto_inesistente_e_un_errore() {
    let errore = finanze().elimina_conto(999).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoNonTrovato);
}

#[test]
fn annullare_l_eliminazione_ricrea_il_conto_com_era_con_lo_stesso_id() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let archiviato = finanze.archivia_conto(banca.id).expect("archiviazione");
    let eliminato = finanze.elimina_conto(banca.id).expect("eliminazione");

    let ricreato = finanze
        .annulla_eliminazione_conto(&eliminato)
        .expect("annullamento");

    assert_eq!(ricreato, archiviato);
    assert_eq!(
        finanze.elenca_conti().expect("elenco"),
        [contanti, ricreato]
    );
}

#[test]
fn annullare_l_eliminazione_con_l_id_ormai_preso_ricrea_il_conto_con_un_id_nuovo() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let eliminato = finanze.elimina_conto(banca.id).expect("eliminazione");
    let altro = finanze.crea_conto("Contanti").expect("creazione conto");

    let ricreato = finanze
        .annulla_eliminazione_conto(&eliminato)
        .expect("annullamento");

    assert_eq!(ricreato.nome, "Banca");
    assert_ne!(ricreato.id, altro.id);
    assert_eq!(finanze.elenca_conti().expect("elenco"), [ricreato, altro]);
}

#[test]
fn annullare_l_eliminazione_con_il_nome_ormai_occupato_non_crea_nulla() {
    let mut finanze = finanze();
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let eliminato = finanze.elimina_conto(banca.id).expect("eliminazione");
    let omonimo = finanze.crea_conto("banca").expect("nuovo omonimo");

    let errore = finanze.annulla_eliminazione_conto(&eliminato).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeContoDuplicato);
    assert_eq!(finanze.elenca_conti().expect("elenco"), [omonimo]);
}
