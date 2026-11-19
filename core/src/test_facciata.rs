//! Test della facciata per comportamenti che dipendono da operazioni non
//! ancora esposte (inserire Movimenti: ticket #9; archiviare: ticket #11).
//! Il solo setup passa da SQL diretto; le verifiche usano la facciata.
//! Quando quelle operazioni esisteranno, spostare questi test in `core/tests/`
//! usando la facciata anche per il setup ed eliminare il file.

use rusqlite::params;

use crate::{CodiceErrore, Finanze, Tipo};

fn id_di(finanze: &Finanze, nome: &str, tipo: Tipo) -> i64 {
    finanze
        .elenca_categorie()
        .unwrap()
        .into_iter()
        .find(|c| c.nome == nome && c.tipo == tipo)
        .unwrap()
        .id
}

fn inserisci_movimento(finanze: &Finanze, categoria_id: i64, tipo: Tipo) {
    finanze
        .conn
        .execute(
            "INSERT INTO movimento (data, tipo, categoria_id, importo_centesimi)
             VALUES ('2026-03-01', ?1, ?2, 1000)",
            params![tipo, categoria_id],
        )
        .unwrap();
}

fn movimenti_di(finanze: &Finanze, id: i64) -> u32 {
    finanze
        .elenca_categorie()
        .unwrap()
        .into_iter()
        .find(|c| c.id == id)
        .unwrap()
        .movimenti
}

#[test]
fn l_elenco_conta_i_movimenti_di_ogni_categoria() {
    let mut finanze = Finanze::in_memoria().unwrap();
    let spesa = id_di(&finanze, "Spesa", Tipo::Uscita);
    let stipendio = id_di(&finanze, "Stipendio", Tipo::Entrata);
    for _ in 0..3 {
        inserisci_movimento(&finanze, spesa, Tipo::Uscita);
    }
    inserisci_movimento(&finanze, stipendio, Tipo::Entrata);

    assert_eq!(movimenti_di(&finanze, spesa), 3);
    assert_eq!(movimenti_di(&finanze, stipendio), 1);
    assert_eq!(
        movimenti_di(&finanze, id_di(&finanze, "Casa", Tipo::Uscita)),
        0
    );

    let rinominata = finanze.rinomina_categoria(spesa, "Alimentari").unwrap();
    assert_eq!(rinominata.movimenti, 3);
}

#[test]
fn un_duplicato_archiviato_suggerisce_di_riattivarlo() {
    let mut finanze = Finanze::in_memoria().unwrap();
    finanze
        .conn
        .execute(
            "UPDATE categoria SET archiviata = 1 WHERE nome = 'Svago'",
            [],
        )
        .unwrap();

    let errore = finanze.crea_categoria("svago", Tipo::Uscita).unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::NomeDuplicatoArchiviata);
    assert_eq!(
        errore.to_string(),
        "Esiste già una categoria di Uscita chiamata «Svago», archiviata: riattivala invece di ricrearla."
    );
}
