//! Riassegnazione dei Movimenti di un Conto verso un altro Conto attivo o
//! verso «Nessun conto».

use pf_core::{CodiceErrore, Conto, FiltroCategorie, Finanze, NuovoMovimento};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

fn movimento(finanze: &Finanze, conto_id: Option<i64>, importo: &str) -> NuovoMovimento {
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
        importo: importo.into(),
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
fn i_movimenti_si_riassegnano_a_un_altro_conto_attivo() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let primo = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id), "45"))
        .expect("creazione");
    let secondo = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id), "12,50"))
        .expect("creazione");
    let gia_banca = finanze
        .crea_movimento(movimento(&finanze, Some(banca.id), "800"))
        .expect("creazione");
    let senza_conto = finanze
        .crea_movimento(movimento(&finanze, None, "3"))
        .expect("creazione");

    let riassegnati = finanze
        .riassegna_movimenti_conto(contanti.id, Some(banca.id))
        .expect("riassegnazione");

    assert_eq!(riassegnati, 2);
    assert_eq!(conto(&finanze, contanti.id).movimenti, 0);
    assert_eq!(conto(&finanze, banca.id).movimenti, 3);
    let movimenti = finanze.elenca_movimenti().expect("elenco");
    for originale in [&primo, &secondo, &gia_banca] {
        let ora = movimenti.iter().find(|m| m.id == originale.id).unwrap();
        assert_eq!(ora.conto_id, Some(banca.id));
        assert_eq!(ora.importo, originale.importo);
        assert_eq!(ora.data, originale.data);
    }
    let ora = movimenti.iter().find(|m| m.id == senza_conto.id).unwrap();
    assert_eq!(ora.conto_id, None);
    finanze
        .elimina_conto(contanti.id)
        .expect("Contanti ora è vuoto");
}

#[test]
fn i_movimenti_si_riassegnano_a_nessun_conto() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id), "45"))
        .expect("creazione");
    let gia_banca = finanze
        .crea_movimento(movimento(&finanze, Some(banca.id), "800"))
        .expect("creazione");

    let riassegnati = finanze
        .riassegna_movimenti_conto(contanti.id, None)
        .expect("riassegnazione");

    assert_eq!(riassegnati, 1);
    assert_eq!(conto(&finanze, contanti.id).movimenti, 0);
    let movimenti = finanze.elenca_movimenti().expect("elenco");
    let ora = movimenti.iter().find(|m| m.id == creato.id).unwrap();
    assert_eq!(ora.conto_id, None);
    assert_eq!(ora.importo, creato.importo);
    assert!(movimenti.contains(&gia_banca));
}

#[test]
fn i_movimenti_di_un_conto_archiviato_si_possono_riassegnare() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id), "45"))
        .expect("creazione");
    finanze.archivia_conto(contanti.id).expect("archiviazione");

    let riassegnati = finanze
        .riassegna_movimenti_conto(contanti.id, Some(banca.id))
        .expect("riassegnazione");

    assert_eq!(riassegnati, 1);
    assert_eq!(conto(&finanze, banca.id).movimenti, 1);
}

#[test]
fn la_riassegnazione_verso_un_conto_archiviato_e_rifiutata() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let banca = finanze.crea_conto("Banca").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id), "45"))
        .expect("creazione");
    finanze.archivia_conto(banca.id).expect("archiviazione");

    let errore = finanze
        .riassegna_movimenti_conto(contanti.id, Some(banca.id))
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ContoArchiviato);
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

#[test]
fn la_riassegnazione_verso_lo_stesso_conto_e_rifiutata() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");
    let creato = finanze
        .crea_movimento(movimento(&finanze, Some(contanti.id), "45"))
        .expect("creazione");

    let errore = finanze
        .riassegna_movimenti_conto(contanti.id, Some(contanti.id))
        .unwrap_err();

    assert_eq!(
        errore.codice(),
        CodiceErrore::RiassegnazioneVersoStessoConto
    );
    assert_eq!(
        errore.to_string(),
        "Scegli un conto diverso da quello di partenza."
    );
    assert_eq!(finanze.elenca_movimenti().expect("elenco"), [creato]);
}

#[test]
fn la_riassegnazione_da_o_verso_un_conto_inesistente_e_un_errore() {
    let mut finanze = finanze();
    let contanti = finanze.crea_conto("Contanti").expect("creazione conto");

    let verso = finanze
        .riassegna_movimenti_conto(contanti.id, Some(999))
        .unwrap_err();
    let da = finanze.riassegna_movimenti_conto(999, None).unwrap_err();

    assert_eq!(verso.codice(), CodiceErrore::ContoNonTrovato);
    assert_eq!(da.codice(), CodiceErrore::ContoNonTrovato);
}
