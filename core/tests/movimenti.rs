use pf_core::{
    Categoria, CodiceErrore, Errore, FiltroCategorie, Finanze, Movimento, NuovoMovimento, Tipo,
};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

fn categoria(finanze: &Finanze, nome: &str) -> Categoria {
    finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco categorie")
        .into_iter()
        .find(|c| c.nome == nome)
        .expect("categoria predefinita")
}

fn nuovo(finanze: &Finanze, data: &str, nome_categoria: &str, importo: &str) -> NuovoMovimento {
    let categoria = categoria(finanze, nome_categoria);
    NuovoMovimento {
        data: data.into(),
        tipo: categoria.tipo,
        categoria_id: categoria.id,
        conto_id: None,
        importo: importo.into(),
        descrizione: None,
    }
}

#[test]
fn un_movimento_creato_compare_nel_registro() {
    let mut finanze = finanze();
    let spesa = categoria(&finanze, "Spesa");

    let creato = finanze
        .crea_movimento(NuovoMovimento {
            descrizione: Some("Supermercato".into()),
            ..nuovo(&finanze, "2026-03-02", "Spesa", "45,90")
        })
        .expect("creazione");

    assert_eq!(creato.data, "2026-03-02");
    assert_eq!(creato.tipo, Tipo::Uscita);
    assert_eq!(creato.categoria_id, spesa.id);
    assert_eq!(creato.importo.centesimi(), 4590);
    assert_eq!(creato.descrizione.as_deref(), Some("Supermercato"));
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

#[test]
fn un_db_nuovo_non_ha_movimenti() {
    assert!(finanze().elenca_movimenti().expect("elenco").is_empty());
}

fn errore_creando(finanze: &mut Finanze, nuovo: NuovoMovimento) -> Errore {
    let errore = finanze
        .crea_movimento(nuovo)
        .expect_err("creazione rifiutata");
    assert!(
        finanze.elenca_movimenti().expect("elenco").is_empty(),
        "nulla salvato"
    );
    errore
}

#[test]
fn rifiuta_una_categoria_di_tipo_diverso() {
    let mut finanze = finanze();
    let nuovo = NuovoMovimento {
        tipo: Tipo::Uscita,
        ..nuovo(&finanze, "2026-03-02", "Stipendio", "10")
    };

    let errore = errore_creando(&mut finanze, nuovo);

    assert_eq!(errore.codice(), CodiceErrore::CategoriaDiAltroTipo);
    assert_eq!(
        errore.to_string(),
        "«Stipendio» è una categoria di Entrata."
    );
}

#[test]
fn rifiuta_una_categoria_inesistente() {
    let mut finanze = finanze();
    let nuovo = NuovoMovimento {
        categoria_id: 9999,
        ..nuovo(&finanze, "2026-03-02", "Spesa", "10")
    };

    let errore = errore_creando(&mut finanze, nuovo);

    assert_eq!(errore.codice(), CodiceErrore::CategoriaNonTrovata);
}

#[test]
fn rifiuta_una_data_non_valida() {
    for data in [
        "",
        "2026-02-30",
        "2025-02-29",
        "2026-13-01",
        "02/03/2026",
        "2026-3-2",
        "2026-03-02T10:00",
    ] {
        let mut finanze = finanze();
        let nuovo = nuovo(&finanze, data, "Spesa", "10");

        let errore = errore_creando(&mut finanze, nuovo);

        assert_eq!(errore.codice(), CodiceErrore::DataNonValida, "«{data}»");
    }
}

#[test]
fn accetta_il_29_febbraio_degli_anni_bisestili() {
    let mut finanze = finanze();
    for data in ["2024-02-29", "2000-02-29"] {
        let nuovo = nuovo(&finanze, data, "Spesa", "10");
        finanze.crea_movimento(nuovo).expect(data);
    }
}

#[test]
fn rifiuta_un_importo_non_valido() {
    let mut finanze = finanze();
    let nuovo = nuovo(&finanze, "2026-03-02", "Spesa", "-3");

    let errore = errore_creando(&mut finanze, nuovo);

    assert_eq!(errore.codice(), CodiceErrore::ImportoNegativo);
}

fn con_descrizione(finanze: &mut Finanze, descrizione: &str) -> Result<Movimento, Errore> {
    let nuovo = NuovoMovimento {
        descrizione: Some(descrizione.into()),
        ..nuovo(finanze, "2026-03-02", "Spesa", "10")
    };
    finanze.crea_movimento(nuovo)
}

#[test]
fn la_descrizione_perde_gli_spazi_ai_bordi() {
    let mut finanze = finanze();

    let movimento = con_descrizione(&mut finanze, "  Pizza con amici ").expect("creazione");

    assert_eq!(movimento.descrizione.as_deref(), Some("Pizza con amici"));
}

#[test]
fn una_descrizione_di_soli_spazi_diventa_assente() {
    let mut finanze = finanze();

    let movimento = con_descrizione(&mut finanze, "   ").expect("creazione");

    assert_eq!(movimento.descrizione, None);
    assert_eq!(
        finanze.elenca_movimenti().expect("elenco")[0].descrizione,
        None
    );
}

#[test]
fn la_descrizione_ha_al_massimo_200_caratteri() {
    let mut finanze = finanze();
    con_descrizione(&mut finanze, &"è".repeat(200)).expect("200 caratteri accettati");

    let errore = con_descrizione(&mut finanze, &format!(" {} ", "è".repeat(201))).expect_err("201");

    assert_eq!(errore.codice(), CodiceErrore::DescrizioneTroppoLunga);
    assert_eq!(errore.to_string(), "Massimo 200 caratteri (ora 201).");
}

#[test]
fn la_descrizione_sta_su_una_sola_riga() {
    let mut finanze = finanze();

    let errore = con_descrizione(&mut finanze, "prima\nseconda").expect_err("a capo");

    assert_eq!(errore.codice(), CodiceErrore::DescrizioneSuPiuRighe);
}

#[test]
fn ogni_categoria_conta_i_suoi_movimenti_anche_dopo_la_rinomina() {
    let mut finanze = finanze();
    for _ in 0..3 {
        let nuovo = nuovo(&finanze, "2026-03-01", "Spesa", "10");
        finanze.crea_movimento(nuovo).expect("creazione");
    }
    let nuovo = nuovo(&finanze, "2026-03-01", "Stipendio", "1000");
    finanze.crea_movimento(nuovo).expect("creazione");

    assert_eq!(categoria(&finanze, "Spesa").movimenti, 3);
    assert_eq!(categoria(&finanze, "Stipendio").movimenti, 1);
    assert_eq!(categoria(&finanze, "Casa").movimenti, 0);

    let spesa = categoria(&finanze, "Spesa").id;
    let rinominata = finanze
        .rinomina_categoria(spesa, "Alimentari")
        .expect("rinomina");
    assert_eq!(rinominata.movimenti, 3);
}

#[test]
fn il_registro_va_dal_piu_recente_e_a_parita_di_data_dall_ultimo_inserito() {
    let mut finanze = finanze();
    let mut crea = |data: &str, importo: &str| {
        let nuovo = nuovo(&finanze, data, "Spesa", importo);
        finanze.crea_movimento(nuovo).expect("creazione").id
    };
    let vecchio = crea("2026-01-10", "1");
    let primo_del_giorno = crea("2026-03-02", "2");
    let recente = crea("2026-04-01", "3");
    let secondo_del_giorno = crea("2026-03-02", "4");

    let ordine: Vec<i64> = finanze
        .elenca_movimenti()
        .expect("elenco")
        .into_iter()
        .map(|m| m.id)
        .collect();

    assert_eq!(
        ordine,
        [recente, secondo_del_giorno, primo_del_giorno, vecchio]
    );
}

// Modifica ed eliminazione

fn crea(finanze: &mut Finanze, data: &str, nome_categoria: &str, importo: &str) -> Movimento {
    let nuovo = nuovo(finanze, data, nome_categoria, importo);
    finanze.crea_movimento(nuovo).expect("creazione")
}

#[test]
fn una_modifica_valida_cambia_tutti_i_campi_e_compare_nel_registro() {
    let mut finanze = finanze();
    let originale = crea(&mut finanze, "2026-03-02", "Spesa", "45,90");
    let altro = crea(&mut finanze, "2026-03-01", "Casa", "700");

    let modificato = finanze
        .modifica_movimento(
            originale.id,
            NuovoMovimento {
                descrizione: Some("  Mercato ".into()),
                ..nuovo(&finanze, "2026-03-05", "Svago", "1.234,5")
            },
        )
        .expect("modifica");

    assert_eq!(modificato.id, originale.id);
    assert_eq!(modificato.data, "2026-03-05");
    assert_eq!(modificato.tipo, Tipo::Uscita);
    assert_eq!(modificato.categoria_id, categoria(&finanze, "Svago").id);
    assert_eq!(modificato.importo.centesimi(), 123_450);
    assert_eq!(modificato.descrizione.as_deref(), Some("Mercato"));
    assert_eq!(
        finanze.elenca_movimenti().expect("elenco"),
        [modificato, altro]
    );
    assert_eq!(categoria(&finanze, "Spesa").movimenti, 0);
    assert_eq!(categoria(&finanze, "Svago").movimenti, 1);
}

fn errore_modificando(finanze: &mut Finanze, id: i64, modificato: NuovoMovimento) -> Errore {
    let prima = finanze.elenca_movimenti().expect("elenco");
    let errore = finanze
        .modifica_movimento(id, modificato)
        .expect_err("modifica rifiutata");
    assert_eq!(
        finanze.elenca_movimenti().expect("elenco"),
        prima,
        "nulla cambiato"
    );
    errore
}

#[test]
fn cambiare_il_tipo_senza_una_categoria_del_nuovo_tipo_e_rifiutato() {
    let mut finanze = finanze();
    let movimento = crea(&mut finanze, "2026-03-02", "Spesa", "10");
    let modificato = NuovoMovimento {
        tipo: Tipo::Entrata,
        ..nuovo(&finanze, "2026-03-02", "Spesa", "10")
    };

    let errore = errore_modificando(&mut finanze, movimento.id, modificato);

    assert_eq!(errore.codice(), CodiceErrore::CategoriaDiAltroTipo);
    assert_eq!(errore.to_string(), "«Spesa» è una categoria di Uscita.");
}

#[test]
fn cambiare_il_tipo_con_una_categoria_del_nuovo_tipo_e_accettato() {
    let mut finanze = finanze();
    let movimento = crea(&mut finanze, "2026-03-02", "Spesa", "10");

    let modificato = finanze
        .modifica_movimento(
            movimento.id,
            nuovo(&finanze, "2026-03-02", "Rimborsi", "10"),
        )
        .expect("modifica");

    assert_eq!(modificato.tipo, Tipo::Entrata);
    assert_eq!(modificato.categoria_id, categoria(&finanze, "Rimborsi").id);
}

#[test]
fn la_modifica_ha_le_stesse_validazioni_della_creazione() {
    let mut finanze = finanze();
    let movimento = crea(&mut finanze, "2026-03-02", "Spesa", "10");
    let casi = [
        (
            nuovo(&finanze, "2026-02-30", "Spesa", "10"),
            CodiceErrore::DataNonValida,
        ),
        (
            nuovo(&finanze, "2026-03-02", "Spesa", "0"),
            CodiceErrore::ImportoZero,
        ),
        (
            nuovo(&finanze, "2026-03-02", "Spesa", ""),
            CodiceErrore::ImportoMancante,
        ),
        (
            NuovoMovimento {
                categoria_id: 9999,
                ..nuovo(&finanze, "2026-03-02", "Spesa", "10")
            },
            CodiceErrore::CategoriaNonTrovata,
        ),
        (
            NuovoMovimento {
                descrizione: Some("a\nb".into()),
                ..nuovo(&finanze, "2026-03-02", "Spesa", "10")
            },
            CodiceErrore::DescrizioneSuPiuRighe,
        ),
    ];

    for (modificato, atteso) in casi {
        let errore = errore_modificando(&mut finanze, movimento.id, modificato);
        assert_eq!(errore.codice(), atteso);
    }
}

#[test]
fn modificare_un_movimento_inesistente_e_un_errore_dedicato() {
    let mut finanze = finanze();
    let modificato = nuovo(&finanze, "2026-03-02", "Spesa", "10");

    let errore = errore_modificando(&mut finanze, 9999, modificato);

    assert_eq!(errore.codice(), CodiceErrore::MovimentoNonTrovato);
}

#[test]
fn un_movimento_eliminato_sparisce_dal_registro() {
    let mut finanze = finanze();
    let eliminato = crea(&mut finanze, "2026-03-02", "Spesa", "10");
    let resta = crea(&mut finanze, "2026-03-01", "Spesa", "20");

    finanze
        .elimina_movimento(eliminato.id)
        .expect("eliminazione");

    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [resta]);
    assert_eq!(categoria(&finanze, "Spesa").movimenti, 1);
}

#[test]
fn eliminare_un_movimento_inesistente_e_un_errore_dedicato() {
    let mut finanze = finanze();
    let resta = crea(&mut finanze, "2026-03-01", "Spesa", "20");

    let errore = finanze.elimina_movimento(9999).expect_err("inesistente");

    assert_eq!(errore.codice(), CodiceErrore::MovimentoNonTrovato);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [resta]);
}

#[test]
fn un_movimento_duplicato_ha_gli_stessi_campi_e_compare_sopra_l_originale() {
    let mut finanze = finanze();
    let conto = finanze.crea_conto("Carta").expect("conto");
    let originale = finanze
        .crea_movimento(NuovoMovimento {
            conto_id: Some(conto.id),
            descrizione: Some("Supermercato".into()),
            ..nuovo(&finanze, "2026-03-02", "Spesa", "45,90")
        })
        .expect("creazione");

    let copia = finanze
        .duplica_movimento(originale.id)
        .expect("duplicazione");

    assert_ne!(copia.id, originale.id);
    assert_eq!(
        Movimento {
            id: originale.id,
            ..copia.clone()
        },
        originale
    );
    assert_eq!(
        finanze.elenca_movimenti().expect("elenco"),
        [copia, originale]
    );
    assert_eq!(categoria(&finanze, "Spesa").movimenti, 2);
}

#[test]
fn duplicare_con_categoria_o_conto_archiviati_e_rifiutato() {
    let mut finanze = finanze();
    let conto = finanze.crea_conto("Carta").expect("conto");
    let con_conto = finanze
        .crea_movimento(NuovoMovimento {
            conto_id: Some(conto.id),
            ..nuovo(&finanze, "2026-03-02", "Spesa", "10")
        })
        .expect("creazione");
    let svago = crea(&mut finanze, "2026-03-01", "Svago", "20");
    finanze
        .archivia_conto(conto.id)
        .expect("archiviazione conto");
    finanze
        .archivia_categoria(categoria(&finanze, "Svago").id)
        .expect("archiviazione categoria");
    let prima = finanze.elenca_movimenti().expect("elenco");

    let errore_conto = finanze.duplica_movimento(con_conto.id).unwrap_err();
    let errore_categoria = finanze.duplica_movimento(svago.id).unwrap_err();

    assert_eq!(errore_conto.codice(), CodiceErrore::ContoArchiviato);
    assert_eq!(errore_categoria.codice(), CodiceErrore::CategoriaArchiviata);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), prima);
}

#[test]
fn duplicare_un_movimento_inesistente_e_un_errore_dedicato() {
    let mut finanze = finanze();

    let errore = finanze.duplica_movimento(9999).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::MovimentoNonTrovato);
    assert!(finanze.elenca_movimenti().expect("elenco").is_empty());
}
