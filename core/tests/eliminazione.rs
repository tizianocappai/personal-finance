use pf_core::{Categoria, CodiceErrore, FiltroCategorie, Finanze, NuovoMovimento, Tipo};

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

#[test]
fn una_categoria_senza_movimenti_si_elimina() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");

    let eliminata = finanze.elimina_categoria(svago.id).expect("eliminazione");

    assert_eq!(eliminata, svago);
    let categorie = finanze
        .elenca_categorie(&FiltroCategorie::default())
        .unwrap();
    assert_eq!(categorie.len(), 9);
    assert!(categorie.iter().all(|c| c.id != svago.id));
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

#[test]
fn una_categoria_con_movimenti_non_si_elimina() {
    let mut finanze = finanze();
    let spesa = categoria(&finanze, "Spesa");
    let movimento = finanze.crea_movimento(nuovo(&spesa, "45")).unwrap();

    let errore = finanze.elimina_categoria(spesa.id).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaInUso);
    assert_eq!(
        errore.to_string(),
        "«Spesa» ha 1 movimento: archiviala per non usarla più, oppure riassegna prima i movimenti."
    );
    assert!(
        finanze
            .elenca_categorie(&FiltroCategorie::default())
            .unwrap()
            .iter()
            .any(|c| c.id == spesa.id)
    );
    assert_eq!(finanze.elenca_movimenti().unwrap(), vec![movimento]);
}

#[test]
fn eliminare_una_categoria_inesistente_e_un_errore() {
    let mut finanze = finanze();

    let errore = finanze.elimina_categoria(999).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaNonTrovata);
}

#[test]
fn i_movimenti_si_riassegnano_a_una_categoria_attiva_dello_stesso_tipo() {
    let mut finanze = finanze();
    let spesa = categoria(&finanze, "Spesa");
    let casa = categoria(&finanze, "Casa");
    let primo = finanze.crea_movimento(nuovo(&spesa, "45")).unwrap();
    let secondo = finanze.crea_movimento(nuovo(&spesa, "12,50")).unwrap();
    let gia_casa = finanze.crea_movimento(nuovo(&casa, "800")).unwrap();

    let riassegnati = finanze
        .riassegna_movimenti(spesa.id, casa.id)
        .expect("riassegnazione");

    assert_eq!(riassegnati, 2);
    assert_eq!(categoria(&finanze, "Spesa").movimenti, 0);
    assert_eq!(categoria(&finanze, "Casa").movimenti, 3);
    let movimenti = finanze.elenca_movimenti().unwrap();
    assert!(movimenti.iter().all(|m| m.categoria_id == casa.id));
    for originale in [&primo, &secondo, &gia_casa] {
        let ora = movimenti.iter().find(|m| m.id == originale.id).unwrap();
        assert_eq!(ora.importo, originale.importo);
        assert_eq!(ora.data, originale.data);
    }
    finanze
        .elimina_categoria(spesa.id)
        .expect("Spesa ora è vuota");
}

#[test]
fn la_riassegnazione_verso_un_altro_tipo_e_rifiutata() {
    let mut finanze = finanze();
    let spesa = categoria(&finanze, "Spesa");
    let stipendio = categoria(&finanze, "Stipendio");
    let movimento = finanze.crea_movimento(nuovo(&spesa, "45")).unwrap();

    let errore = finanze
        .riassegna_movimenti(spesa.id, stipendio.id)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaDiAltroTipo);
    assert_eq!(stipendio.tipo, Tipo::Entrata);
    assert_eq!(finanze.elenca_movimenti().unwrap(), vec![movimento]);
}

#[test]
fn la_riassegnazione_verso_una_categoria_archiviata_e_rifiutata() {
    let mut finanze = finanze();
    let spesa = categoria(&finanze, "Spesa");
    let casa = categoria(&finanze, "Casa");
    let movimento = finanze.crea_movimento(nuovo(&spesa, "45")).unwrap();
    finanze.archivia_categoria(casa.id).unwrap();

    let errore = finanze.riassegna_movimenti(spesa.id, casa.id).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaArchiviata);
    assert_eq!(finanze.elenca_movimenti().unwrap(), vec![movimento]);
}

#[test]
fn i_movimenti_di_una_categoria_archiviata_si_possono_riassegnare() {
    let mut finanze = finanze();
    let spesa = categoria(&finanze, "Spesa");
    let casa = categoria(&finanze, "Casa");
    finanze.crea_movimento(nuovo(&spesa, "45")).unwrap();
    finanze.archivia_categoria(spesa.id).unwrap();

    assert_eq!(finanze.riassegna_movimenti(spesa.id, casa.id).unwrap(), 1);
    assert_eq!(categoria(&finanze, "Casa").movimenti, 1);
}

#[test]
fn annullare_l_eliminazione_ricrea_la_categoria_com_era() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");
    finanze.archivia_categoria(svago.id).expect("archiviazione");
    let eliminata = finanze.elimina_categoria(svago.id).expect("eliminazione");

    let ricreata = finanze
        .annulla_eliminazione_categoria(&eliminata)
        .expect("annullamento");

    assert_eq!(ricreata.nome, "Svago");
    assert_eq!(ricreata.tipo, Tipo::Uscita);
    assert!(ricreata.archiviata);
    assert_eq!(ricreata.movimenti, 0);
    assert_eq!(categoria(&finanze, "Svago"), ricreata);
}

#[test]
fn annullare_l_eliminazione_con_il_nome_ormai_occupato_non_crea_nulla() {
    let mut finanze = finanze();
    let svago = categoria(&finanze, "Svago");
    let eliminata = finanze.elimina_categoria(svago.id).expect("eliminazione");
    finanze
        .crea_categoria("svago", Tipo::Uscita)
        .expect("nuova omonima");

    let errore = finanze
        .annulla_eliminazione_categoria(&eliminata)
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeCategoriaDuplicato);
    assert_eq!(
        finanze
            .elenca_categorie(&FiltroCategorie::default())
            .unwrap()
            .len(),
        10
    );
}
