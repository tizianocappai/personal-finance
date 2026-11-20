use pf_core::{CodiceErrore, Finanze, Importo, Vista};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

/// Crea una Voce nella Categoria patrimoniale (predefinita) indicata e ne
/// restituisce l'id.
fn crea_voce(finanze: &mut Finanze, nome: &str, nome_categoria: &str) -> i64 {
    let categoria = finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .find(|c| c.nome == nome_categoria)
        .expect("categoria patrimoniale presente");
    finanze
        .crea_voce_patrimoniale(nome, categoria.id)
        .expect("creazione voce")
        .id
}

fn imposta(finanze: &mut Finanze, voce_id: i64, anno: i32, mese: u32, importo: &str) {
    finanze
        .imposta_valore(voce_id, anno, mese, importo)
        .expect("impostazione valore");
}

/// Il Valore della Voce `id` nel mese indicato, in centesimi.
fn valore(finanze: &Finanze, id: i64, anno: i32, mese: u32) -> Option<i64> {
    let patrimonio = finanze
        .patrimonio_annuale(anno, anno, 12, Vista::Mese)
        .expect("lettura");
    let indice = patrimonio
        .periodi
        .iter()
        .position(|p| p.mese == mese)
        .expect("periodo presente");
    patrimonio
        .lati
        .iter()
        .flat_map(|l| &l.categorie)
        .flat_map(|c| &c.voci)
        .find(|v| v.id == id)
        .expect("voce mostrata")
        .valori[indice]
        .map(Importo::centesimi)
}

fn ordinati(mut id: Vec<i64>) -> Vec<i64> {
    id.sort_unstable();
    id
}

#[test]
fn copiare_dal_mese_precedente_riempie_le_celle_vuote_con_i_valori_del_mese_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2026, 3, "1.200,50");
    imposta(&mut finanze, mutuo, 2026, 3, "90.000");

    let copiati = finanze.copia_dal_mese_precedente(2026, 4).expect("copia");

    assert_eq!(ordinati(copiati), ordinati(vec![conto, mutuo]));
    assert_eq!(valore(&finanze, conto, 2026, 4), Some(120_050));
    assert_eq!(valore(&finanze, mutuo, 2026, 4), Some(9_000_000));
    assert_eq!(valore(&finanze, conto, 2026, 3), Some(120_050));
}

#[test]
fn copiare_dal_mese_precedente_non_sovrascrive_i_valori_gia_inseriti() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF World", "Investimenti");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, etf, 2026, 3, "5.000");
    imposta(&mut finanze, conto, 2026, 4, "1.100");

    let copiati = finanze.copia_dal_mese_precedente(2026, 4).expect("copia");

    assert_eq!(copiati, vec![etf]);
    assert_eq!(valore(&finanze, conto, 2026, 4), Some(110_000));
    assert_eq!(valore(&finanze, etf, 2026, 4), Some(500_000));
}

#[test]
fn una_voce_vuota_nel_mese_prima_resta_vuota() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF World", "Investimenti");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, etf, 2026, 2, "5.000");

    let copiati = finanze.copia_dal_mese_precedente(2026, 4).expect("copia");

    assert_eq!(copiati, vec![conto]);
    assert_eq!(valore(&finanze, etf, 2026, 4), None);
}

#[test]
fn zero_si_copia_come_ogni_altro_valore() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, conto, 2026, 3, "0");

    let copiati = finanze.copia_dal_mese_precedente(2026, 4).expect("copia");

    assert_eq!(copiati, vec![conto]);
    assert_eq!(valore(&finanze, conto, 2026, 4), Some(0));
}

#[test]
fn gennaio_copia_da_dicembre_dell_anno_precedente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "2.500");
    imposta(&mut finanze, conto, 2026, 12, "9.999");

    let copiati = finanze.copia_dal_mese_precedente(2026, 1).expect("copia");

    assert_eq!(copiati, vec![conto]);
    assert_eq!(valore(&finanze, conto, 2026, 1), Some(250_000));
}

#[test]
fn senza_valori_da_copiare_non_si_copia_nulla() {
    let mut finanze = finanze();
    crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    let copiati = finanze.copia_dal_mese_precedente(2026, 4).expect("copia");

    assert!(copiati.is_empty());
}

#[test]
fn copiare_in_un_mese_fuori_intervallo_e_rifiutato() {
    let mut finanze = finanze();

    for mese in [0, 13] {
        let errore = finanze
            .copia_dal_mese_precedente(2026, mese)
            .expect_err("mese non valido");
        assert_eq!(errore.codice(), CodiceErrore::MeseNonValido);
    }
}

/// Il flag «copia disponibile» di ogni mese del 2026, da gennaio a dicembre.
fn copie_disponibili(finanze: &Finanze) -> Vec<bool> {
    finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .periodi
        .iter()
        .map(|p| p.copia_disponibile)
        .collect()
}

#[test]
fn senza_valori_nessun_mese_ha_la_copia_disponibile() {
    let mut finanze = finanze();
    crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    assert_eq!(copie_disponibili(&finanze), vec![false; 12]);
}

#[test]
fn la_copia_e_disponibile_nel_mese_dopo_un_valore_finche_ha_celle_vuote_da_riempire() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF World", "Investimenti");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, etf, 2026, 3, "5.000");
    imposta(&mut finanze, conto, 2026, 4, "1.100");

    let mut attesi = vec![false; 12];
    attesi[3] = true; // aprile: ETF World è vuoto
    attesi[4] = true; // maggio: Conto Fineco vuoto, aprile ha un Valore
    assert_eq!(copie_disponibili(&finanze), attesi);

    finanze.copia_dal_mese_precedente(2026, 4).expect("copia");

    attesi[3] = false;
    assert_eq!(copie_disponibili(&finanze), attesi);
}

#[test]
fn la_copia_di_gennaio_e_disponibile_con_un_valore_a_dicembre_dell_anno_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "2.500");

    let mut attesi = vec![false; 12];
    attesi[0] = true;
    assert_eq!(copie_disponibili(&finanze), attesi);
}

#[test]
fn copiare_dal_mese_precedente_non_copia_nelle_voci_chiuse() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF World", "Investimenti");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, etf, 2026, 3, "5.000");
    finanze.chiudi_voce_patrimoniale(etf).expect("chiusura");

    let copiati = finanze.copia_dal_mese_precedente(2026, 4).expect("copia");

    assert_eq!(copiati, vec![conto]);
    assert_eq!(valore(&finanze, etf, 2026, 4), None);
}

#[test]
fn una_voce_chiusa_non_rende_disponibile_la_copia() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF World", "Investimenti");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, conto, 2026, 4, "1.000");
    imposta(&mut finanze, etf, 2026, 3, "5.000");
    finanze.chiudi_voce_patrimoniale(etf).expect("chiusura");

    let mut attesi = vec![false; 12];
    attesi[4] = true; // maggio: Conto Fineco vuoto, aprile ha un Valore
    assert_eq!(copie_disponibili(&finanze), attesi);
}

// Copia dal trimestre precedente

#[test]
fn copiare_dal_trimestre_precedente_copia_dall_ultimo_mese_del_trimestre_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF World", "Investimenti");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, etf, 2026, 3, "5.000");
    imposta(&mut finanze, mutuo, 2026, 5, "90.000");
    imposta(&mut finanze, etf, 2026, 6, "5.500");

    let copiati = finanze
        .copia_dal_trimestre_precedente(2026, 6)
        .expect("copia");

    assert_eq!(copiati, vec![conto]);
    assert_eq!(valore(&finanze, conto, 2026, 6), Some(100_000));
    assert_eq!(valore(&finanze, etf, 2026, 6), Some(550_000));
    assert_eq!(valore(&finanze, mutuo, 2026, 6), None);
}

#[test]
fn il_primo_trimestre_copia_da_dicembre_dell_anno_precedente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "2.500");

    let copiati = finanze
        .copia_dal_trimestre_precedente(2026, 3)
        .expect("copia");

    assert_eq!(copiati, vec![conto]);
    assert_eq!(valore(&finanze, conto, 2026, 3), Some(250_000));
}

#[test]
fn copiare_dal_trimestre_precedente_fuori_da_un_fine_trimestre_e_rifiutato() {
    let mut finanze = finanze();

    for mese in [0, 1, 5, 13] {
        let errore = finanze
            .copia_dal_trimestre_precedente(2026, mese)
            .expect_err("mese non di fine trimestre");
        assert_eq!(errore.codice(), CodiceErrore::MeseNonFineTrimestre);
    }
}

#[test]
fn in_vista_trimestre_la_copia_e_disponibile_dopo_un_valore_di_fine_trimestre() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "2.000");
    imposta(&mut finanze, conto, 2026, 2, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, conto, 2026, 6, "1.000");

    let disponibili: Vec<bool> = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Trimestre)
        .expect("lettura")
        .periodi
        .iter()
        .map(|p| p.copia_disponibile)
        .collect();

    assert_eq!(disponibili, vec![false, false, true, false]);
}

#[test]
fn nei_periodi_futuri_la_copia_non_e_disponibile() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, conto, 2026, 6, "1.000");

    let disponibili = |vista| -> Vec<bool> {
        finanze
            .patrimonio_annuale(2026, 2026, 3, vista)
            .expect("lettura")
            .periodi
            .iter()
            .map(|p| p.copia_disponibile)
            .collect()
    };

    assert_eq!(disponibili(Vista::Mese), vec![false; 12]);
    assert_eq!(disponibili(Vista::Trimestre), vec![false; 4]);
}

#[test]
fn al_primo_anno_rappresentabile_non_c_e_un_periodo_precedente_da_copiare() {
    let mut finanze = finanze();
    crea_voce(&mut finanze, "Conto Fineco", "Liquidità");

    assert_eq!(
        finanze
            .copia_dal_mese_precedente(i32::MIN, 1)
            .expect("copia"),
        Vec::<i64>::new()
    );
    assert_eq!(
        finanze
            .copia_dal_trimestre_precedente(i32::MIN, 3)
            .expect("copia"),
        Vec::<i64>::new()
    );
    let patrimonio = finanze
        .patrimonio_annuale(i32::MIN, 2026, 12, Vista::Mese)
        .expect("lettura");
    assert!(patrimonio.periodi.iter().all(|p| !p.copia_disponibile));
}
