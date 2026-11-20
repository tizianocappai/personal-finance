use pf_core::{CodiceErrore, Finanze, Importo, Vista, VocePatrimoniale};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

/// Crea una Voce nella Categoria patrimoniale (predefinita) indicata.
fn crea_voce(finanze: &mut Finanze, nome: &str, nome_categoria: &str) -> VocePatrimoniale {
    let categoria = finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .find(|c| c.nome == nome_categoria)
        .expect("categoria patrimoniale presente");
    finanze
        .crea_voce_patrimoniale(nome, categoria.id)
        .expect("creazione voce")
}

/// I Valori per periodo della Voce `id` nel Patrimonio dell'anno, in centesimi.
fn valori(finanze: &Finanze, anno: i32, id: i64) -> Vec<Option<i64>> {
    finanze
        .patrimonio_annuale(anno, anno, 12, Vista::Mese)
        .expect("lettura")
        .lati
        .iter()
        .flat_map(|l| &l.categorie)
        .flat_map(|c| &c.voci)
        .find(|v| v.id == id)
        .expect("voce mostrata")
        .valori
        .iter()
        .map(|v| v.map(Importo::centesimi))
        .collect()
}

/// Dodici periodi vuoti, tranne i mesi indicati.
fn mesi(pieni: &[(u32, i64)]) -> Vec<Option<i64>> {
    (1..=12)
        .map(|mese| pieni.iter().find(|(m, _)| *m == mese).map(|(_, c)| *c))
        .collect()
}

// Impostare un Valore

#[test]
fn un_valore_impostato_compare_nel_suo_mese_e_gli_altri_mesi_restano_vuoti() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    let valore = finanze
        .imposta_valore(conto.id, 2026, 3, "12.300,50")
        .expect("impostazione");

    assert_eq!(valore.centesimi(), 1_230_050);
    assert_eq!(valori(&finanze, 2026, conto.id), mesi(&[(3, 1_230_050)]));
    assert_eq!(valori(&finanze, 2025, conto.id), mesi(&[]));
}

#[test]
fn impostare_di_nuovo_lo_stesso_mese_sovrascrive_il_valore() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    finanze.imposta_valore(conto.id, 2026, 3, "100").unwrap();

    finanze.imposta_valore(conto.id, 2026, 3, "250,10").unwrap();

    assert_eq!(valori(&finanze, 2026, conto.id), mesi(&[(3, 25_010)]));
}

#[test]
fn zero_e_un_valore_valido_e_diverso_da_vuoto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    let valore = finanze.imposta_valore(conto.id, 2026, 4, "0").unwrap();

    assert_eq!(valore.centesimi(), 0);
    assert_eq!(valori(&finanze, 2026, conto.id), mesi(&[(4, 0)]));
}

#[test]
fn il_valore_di_una_passivita_si_inserisce_positivo() {
    let mut finanze = finanze();
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");

    finanze
        .imposta_valore(mutuo.id, 2026, 1, "150.000")
        .unwrap();

    assert_eq!(valori(&finanze, 2026, mutuo.id), mesi(&[(1, 15_000_000)]));
}

#[test]
fn un_valore_negativo_e_rifiutato_e_il_mese_resta_com_era() {
    let mut finanze = finanze();
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    finanze.imposta_valore(mutuo.id, 2026, 1, "1.000").unwrap();

    let errore = finanze
        .imposta_valore(mutuo.id, 2026, 1, "-500")
        .unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::ValoreNegativo);
    assert_eq!(
        errore.to_string(),
        "Il valore è sempre positivo, anche per le passività: il lato lo decide la categoria patrimoniale."
    );
    assert_eq!(valori(&finanze, 2026, mutuo.id), mesi(&[(1, 100_000)]));
}

#[test]
fn un_testo_non_valido_e_rifiutato_con_gli_errori_dell_importo() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    for (testo, codice) in [
        ("", CodiceErrore::ImportoMancante),
        ("dieci", CodiceErrore::ImportoNonValido),
        ("1,234", CodiceErrore::ImportoTroppiDecimali),
        ("1.000.000.000", CodiceErrore::ImportoTroppoGrande),
    ] {
        let errore = finanze
            .imposta_valore(conto.id, 2026, 1, testo)
            .unwrap_err();
        assert_eq!(errore.codice(), codice, "testo {testo:?}");
    }
    assert_eq!(valori(&finanze, 2026, conto.id), mesi(&[]));
}

#[test]
fn un_mese_fuori_intervallo_e_rifiutato() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    for mese in [0, 13] {
        let errore = finanze
            .imposta_valore(conto.id, 2026, mese, "100")
            .unwrap_err();
        assert_eq!(errore.codice(), CodiceErrore::MeseNonValido);
        assert_eq!(errore.to_string(), "Il mese va da 1 a 12.");
    }
}

#[test]
fn un_valore_per_una_voce_inesistente_e_rifiutato() {
    let mut finanze = finanze();

    let errore = finanze.imposta_valore(999, 2026, 1, "100").unwrap_err();

    assert_eq!(errore.codice(), CodiceErrore::VocePatrimonialeNonTrovata);
}

// Cancellare un Valore

#[test]
fn cancellare_un_valore_svuota_solo_quel_mese() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    finanze.imposta_valore(conto.id, 2026, 1, "100").unwrap();
    finanze.imposta_valore(conto.id, 2026, 2, "0").unwrap();

    finanze
        .cancella_valore(conto.id, 2026, 2)
        .expect("cancellazione");

    assert_eq!(valori(&finanze, 2026, conto.id), mesi(&[(1, 10_000)]));
}

#[test]
fn cancellare_un_mese_gia_vuoto_non_fa_nulla() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    finanze
        .cancella_valore(conto.id, 2026, 5)
        .expect("cancellazione");

    assert_eq!(valori(&finanze, 2026, conto.id), mesi(&[]));
}

#[test]
fn cancellare_con_mese_fuori_intervallo_o_voce_inesistente_e_rifiutato() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    assert_eq!(
        finanze
            .cancella_valore(conto.id, 2026, 13)
            .unwrap_err()
            .codice(),
        CodiceErrore::MeseNonValido
    );
    assert_eq!(
        finanze.cancella_valore(999, 2026, 1).unwrap_err().codice(),
        CodiceErrore::VocePatrimonialeNonTrovata
    );
}
