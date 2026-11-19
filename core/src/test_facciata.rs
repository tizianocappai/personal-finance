//! Test della facciata per comportamenti che dipendono da un'operazione non
//! ancora esposta: archiviare una Categoria (ticket #13).
//! Il solo setup passa da SQL diretto; le verifiche usano la facciata.
//! Quando l'archiviazione esisterà, spostare questi test in `core/tests/`
//! usando la facciata anche per il setup ed eliminare il file.

use crate::{CodiceErrore, Finanze, NuovoMovimento, Tipo};

fn archivia(finanze: &Finanze, nome: &str) {
    finanze
        .conn
        .execute(
            "UPDATE categoria SET archiviata = 1 WHERE nome = ?1",
            [nome],
        )
        .unwrap();
}

#[test]
fn un_duplicato_archiviato_suggerisce_di_riattivarlo() {
    let mut finanze = Finanze::in_memoria().unwrap();
    archivia(&finanze, "Svago");

    let errore = finanze.crea_categoria("svago", Tipo::Uscita).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeDuplicatoArchiviata);
    assert_eq!(
        errore.to_string(),
        "Esiste già una categoria di Uscita chiamata «Svago», archiviata: riattivala invece di ricrearla."
    );
}

#[test]
fn un_nuovo_movimento_non_puo_usare_una_categoria_archiviata() {
    let mut finanze = Finanze::in_memoria().unwrap();
    let svago = finanze
        .elenca_categorie()
        .unwrap()
        .into_iter()
        .find(|c| c.nome == "Svago")
        .unwrap();
    archivia(&finanze, "Svago");

    let errore = finanze
        .crea_movimento(NuovoMovimento {
            data: "2026-03-02".into(),
            tipo: Tipo::Uscita,
            categoria_id: svago.id,
            importo: "10".into(),
            descrizione: None,
        })
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::CategoriaArchiviata);
    assert!(finanze.elenca_movimenti().unwrap().is_empty());
}
