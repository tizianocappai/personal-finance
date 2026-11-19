use pf_core::{CodiceErrore, Importo};

fn centesimi(testo: &str) -> i64 {
    Importo::da_testo(testo)
        .unwrap_or_else(|e| panic!("«{testo}» rifiutato: {e}"))
        .centesimi()
}

fn rifiuto(testo: &str) -> CodiceErrore {
    match Importo::da_testo(testo) {
        Ok(importo) => panic!("«{testo}» accettato come {} centesimi", importo.centesimi()),
        Err(errore) => errore.codice(),
    }
}

#[test]
fn accetta_interi_e_decimali_con_virgola_o_punto() {
    assert_eq!(centesimi("45"), 4500);
    assert_eq!(centesimi("45,9"), 4590);
    assert_eq!(centesimi("45,90"), 4590);
    assert_eq!(centesimi("0,01"), 1);
    assert_eq!(centesimi("1.5"), 150);
    assert_eq!(centesimi("1.50"), 150);
}

#[test]
fn con_la_virgola_i_punti_sono_separatori_delle_migliaia() {
    assert_eq!(centesimi("1.234,5"), 123_450);
    assert_eq!(centesimi("1.234.567,89"), 123_456_789);
    assert_eq!(centesimi("1234,56"), 123_456);
}

#[test]
fn senza_virgola_gruppi_da_tre_dopo_il_punto_sono_migliaia() {
    assert_eq!(centesimi("1.234"), 123_400);
    assert_eq!(centesimi("12.345.678"), 1_234_567_800);
}

#[test]
fn spazi_e_simbolo_euro_sono_ignorati() {
    assert_eq!(centesimi(" 1 234,56 € "), 123_456);
    assert_eq!(centesimi("€12"), 1200);
    assert_eq!(centesimi("12\u{a0}€"), 1200);
}

#[test]
fn il_massimo_e_999_999_999_99_euro() {
    assert_eq!(centesimi("999.999.999,99"), 99_999_999_999);
    assert_eq!(rifiuto("1.000.000.000"), CodiceErrore::ImportoTroppoGrande);
    assert_eq!(
        rifiuto("99999999999999999999"),
        CodiceErrore::ImportoTroppoGrande
    );
}

#[test]
fn rifiuta_importo_vuoto() {
    assert_eq!(rifiuto(""), CodiceErrore::ImportoMancante);
    assert_eq!(rifiuto("  € "), CodiceErrore::ImportoMancante);
}

#[test]
fn rifiuta_zero() {
    assert_eq!(rifiuto("0"), CodiceErrore::ImportoZero);
    assert_eq!(rifiuto("0,00"), CodiceErrore::ImportoZero);
}

#[test]
fn rifiuta_negativi() {
    assert_eq!(rifiuto("-5"), CodiceErrore::ImportoNegativo);
    assert_eq!(rifiuto("- 5,00 €"), CodiceErrore::ImportoNegativo);
}

#[test]
fn rifiuta_piu_di_due_decimali() {
    assert_eq!(rifiuto("1,234"), CodiceErrore::ImportoTroppiDecimali);
    assert_eq!(rifiuto("1.2345"), CodiceErrore::ImportoTroppiDecimali);
}

#[test]
fn rifiuta_testo_e_formati_ambigui() {
    for testo in [
        "abc", "12a", "1,2,3", "12.34,5", "1.2.3", "+5", "1e3", ",5", "1.234.5",
    ] {
        assert_eq!(rifiuto(testo), CodiceErrore::ImportoNonValido, "«{testo}»");
    }
}
