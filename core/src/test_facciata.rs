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

#[test]
fn il_riepilogo_include_le_categorie_archiviate_con_movimenti_nel_periodo() {
    let mut finanze = Finanze::in_memoria().unwrap();
    let categorie = finanze.elenca_categorie().unwrap();
    let id = |nome: &str| categorie.iter().find(|c| c.nome == nome).unwrap().id;
    for (data, nome, importo) in [("2026-02-05", "Svago", "45"), ("2026-02-06", "Spesa", "15")] {
        finanze
            .crea_movimento(NuovoMovimento {
                data: data.into(),
                tipo: Tipo::Uscita,
                categoria_id: id(nome),
                importo: importo.into(),
                descrizione: None,
            })
            .unwrap();
    }
    archivia(&finanze, "Svago");
    archivia(&finanze, "Salute");

    let r = finanze.riepilogo_annuale(2026).unwrap();

    let febbraio: Vec<(i64, u32)> = r.mesi[1]
        .categorie
        .iter()
        .map(|v| (v.categoria_id, v.quota))
        .collect();
    assert_eq!(febbraio, [(id("Svago"), 75), (id("Spesa"), 25)]);
    let anno: Vec<i64> = r.totale.categorie.iter().map(|v| v.categoria_id).collect();
    assert_eq!(
        anno,
        [id("Svago"), id("Spesa")],
        "Salute archiviata senza Movimenti esclusa"
    );
}
