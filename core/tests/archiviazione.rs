use pf_core::{Categoria, CodiceErrore, FiltroCategorie, Finanze, Movimento, NuovoMovimento, Tipo};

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

fn nuovo(categoria: &Categoria, importo: &str) -> NuovoMovimento {
    NuovoMovimento {
        data: "2026-03-02".into(),
        tipo: categoria.tipo,
        categoria_id: categoria.id,
        conto_id: None,
        importo: importo.into(),
        descrizione: None,
    }
}

/// Un Movimento registrato su `nome`, poi la Categoria viene archiviata.
fn movimento_su_archiviata(finanze: &mut Finanze, nome: &str) -> (Categoria, Movimento) {
    let categoria = categoria(finanze, nome);
    let movimento = finanze
        .crea_movimento(nuovo(&categoria, "10"))
        .expect("creazione");
    let archiviata = finanze
        .archivia_categoria(categoria.id)
        .expect("archiviazione");
    (archiviata, movimento)
}

#[test]
fn una_categoria_archiviata_resta_nell_elenco_ma_non_tra_le_attive() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");

    let archiviata = finanze.archivia_categoria(svago.id).expect("archiviazione");

    assert!(archiviata.archiviata);
    assert_eq!(archiviata.nome, "Svago");
    assert!(
        finanze
            .elenca_categorie(&FiltroCategorie::default())
            .unwrap()
            .contains(&archiviata)
    );
    let attive = finanze.elenca_categorie(&attive()).expect("attive");
    assert_eq!(attive.len(), 9);
    assert!(attive.iter().all(|c| c.id != svago.id && !c.archiviata));
}

#[test]
fn una_categoria_riattivata_torna_tra_le_attive() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");
    finanze.archivia_categoria(svago.id).expect("archiviazione");

    let riattivata = finanze.riattiva_categoria(svago.id).expect("riattivazione");

    assert_eq!(riattivata, svago);
    assert!(
        finanze
            .elenca_categorie(&attive())
            .unwrap()
            .contains(&svago)
    );
}

#[test]
fn archiviare_o_riattivare_una_categoria_inesistente_e_un_errore() {
    let mut finanze = finanze();

    let archivia = finanze.archivia_categoria(999).unwrap_err();
    let riattiva = finanze.riattiva_categoria(999).unwrap_err();

    assert_eq!(archivia.codice(), CodiceErrore::CategoriaNonTrovata);
    assert_eq!(riattiva.codice(), CodiceErrore::CategoriaNonTrovata);
}

#[test]
fn una_categoria_archiviata_resta_sui_movimenti_esistenti() {
    let mut finanze = finanze();

    let (svago, movimento) = movimento_su_archiviata(&mut finanze, "Svago");

    assert_eq!(finanze.elenca_movimenti().unwrap(), [movimento]);
    assert_eq!(svago.movimenti, 1);
}

#[test]
fn un_duplicato_archiviato_suggerisce_di_riattivarlo() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");
    finanze.archivia_categoria(svago.id).expect("archiviazione");

    let errore = finanze.crea_categoria("svago", Tipo::Uscita).unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::NomeCategoriaDuplicatoArchiviata
    );
    assert_eq!(
        errore.to_string(),
        "Esiste già una categoria di Uscita chiamata «Svago», archiviata: riattivala invece di ricrearla."
    );
}

#[test]
fn un_nuovo_movimento_non_puo_usare_una_categoria_archiviata() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");
    finanze.archivia_categoria(svago.id).expect("archiviazione");

    let errore = finanze.crea_movimento(nuovo(&svago, "10")).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaArchiviata);
    assert!(finanze.elenca_movimenti().unwrap().is_empty());
}

#[test]
fn un_movimento_con_categoria_archiviata_si_modifica_negli_altri_campi() {
    let mut finanze = finanze();
    let (svago, movimento) = movimento_su_archiviata(&mut finanze, "Svago");

    let modificato = finanze
        .modifica_movimento(
            movimento.id,
            NuovoMovimento {
                data: "2026-03-05".into(),
                descrizione: Some("Cinema".into()),
                ..nuovo(&svago, "12,50")
            },
        )
        .expect("modifica");

    assert_eq!(modificato.categoria_id, svago.id);
    assert_eq!(modificato.data, "2026-03-05");
    assert_eq!(modificato.importo.centesimi(), 1250);
    assert_eq!(modificato.descrizione.as_deref(), Some("Cinema"));
}

#[test]
fn modificando_un_movimento_non_si_sceglie_un_altra_categoria_archiviata() {
    let mut finanze = finanze();
    let (_, movimento) = movimento_su_archiviata(&mut finanze, "Svago");
    let casa = categoria(&finanze, "Casa");
    finanze.archivia_categoria(casa.id).expect("archiviazione");

    let errore = finanze
        .modifica_movimento(movimento.id, nuovo(&casa, "10"))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaArchiviata);
    assert_eq!(finanze.elenca_movimenti().unwrap(), [movimento]);
}

#[test]
fn modificando_un_movimento_attivo_non_si_sceglie_una_categoria_archiviata() {
    let mut finanze = finanze();
    let spesa = categoria(&finanze, "Spesa");
    let movimento = finanze
        .crea_movimento(nuovo(&spesa, "10"))
        .expect("creazione");
    let svago = categoria(&finanze, "Svago");
    finanze.archivia_categoria(svago.id).expect("archiviazione");

    let errore = finanze
        .modifica_movimento(movimento.id, nuovo(&svago, "10"))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaArchiviata);
    assert_eq!(finanze.elenca_movimenti().unwrap(), [movimento]);
}

fn attive() -> FiltroCategorie {
    FiltroCategorie {
        tipo: None,
        solo_attive: true,
    }
}

#[test]
fn le_categorie_si_filtrano_per_tipo_e_solo_attive() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");
    finanze.archivia_categoria(svago.id).expect("archiviazione");

    let nomi = |filtro: FiltroCategorie| -> Vec<String> {
        finanze
            .elenca_categorie(&filtro)
            .expect("elenco")
            .into_iter()
            .map(|c| c.nome)
            .collect()
    };

    assert_eq!(
        nomi(FiltroCategorie {
            tipo: Some(Tipo::Entrata),
            solo_attive: false,
        }),
        ["Altre entrate", "Rimborsi", "Stipendio"]
    );
    assert_eq!(
        nomi(FiltroCategorie {
            tipo: Some(Tipo::Uscita),
            solo_attive: true,
        }),
        [
            "Altre uscite",
            "Bollette",
            "Casa",
            "Salute",
            "Spesa",
            "Trasporti"
        ]
    );
    assert_eq!(
        nomi(FiltroCategorie {
            tipo: Some(Tipo::Uscita),
            solo_attive: false,
        })
        .len(),
        7
    );
}
