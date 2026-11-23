//! Sintesi del Patrimonio annuale: i riquadri Attività, Passività e Patrimonio
//! netto sopra la tabella.

use pf_core::{Finanze, Importo, Variazione, Vista};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

/// Crea una Voce nella Categoria patrimoniale predefinita indicata e ne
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

#[test]
fn un_anno_senza_valori_non_ha_sintesi() {
    let mut finanze = finanze();
    crea_voce(&mut finanze, "Conto corrente", "Liquidità");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(patrimonio.sintesi, None);
}

#[test]
fn la_sintesi_si_riferisce_all_ultimo_periodo_non_futuro_con_almeno_un_valore() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, conto, 2026, 9, "12.300,50");
    imposta(&mut finanze, mutuo, 2026, 9, "100.000");
    // Dicembre è futuro a ottobre: il suo Valore non conta.
    imposta(&mut finanze, conto, 2026, 12, "99.999");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 10, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.periodo, 8, "settembre");
    assert_eq!(sintesi.attivita.map(Importo::centesimi), Some(1_230_050));
    assert_eq!(sintesi.passivita.map(Importo::centesimi), Some(10_000_000));
    assert_eq!(sintesi.netto, -8_769_950);
    assert!(!sintesi.parziale);
}

#[test]
fn la_sintesi_di_un_periodo_con_una_voce_mancante_e_parziale() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let fondo = crea_voce(&mut finanze, "Fondo pensione", "Previdenza");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, fondo, 2026, 1, "500");
    imposta(&mut finanze, conto, 2026, 2, "1.100");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.periodo, 1, "febbraio");
    assert_eq!(sintesi.attivita.map(Importo::centesimi), Some(110_000));
    assert_eq!(sintesi.passivita.map(Importo::centesimi), None);
    assert_eq!(sintesi.netto, 110_000);
    assert!(sintesi.parziale);
}

// Variazione rispetto a dicembre dell'anno precedente

#[test]
fn la_sintesi_confronta_il_netto_con_dicembre_dell_anno_precedente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2025, 11, "1");
    imposta(&mut finanze, conto, 2025, 12, "30.000");
    imposta(&mut finanze, mutuo, 2025, 12, "10.000");
    imposta(&mut finanze, conto, 2026, 6, "33.000");
    imposta(&mut finanze, mutuo, 2026, 6, "9.000");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.netto_di_partenza, Some(2_000_000));
    assert_eq!(sintesi.variazione.map(|v| v.delta), Some(400_000));
    // +20,0 %
    assert_eq!(sintesi.variazione.and_then(|v| v.per_mille), Some(200));
}

#[test]
fn la_variazione_percentuale_si_arrotonda_al_decimo_di_punto_rispetto_al_valore_assoluto() {
    let mut finanze = finanze();
    let prestito = crea_voce(&mut finanze, "Prestito auto", "Prestiti");
    imposta(&mut finanze, prestito, 2025, 12, "3");
    imposta(&mut finanze, prestito, 2026, 1, "2");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    // Da −3 a −2: il netto cresce di 1, +33,3 % del debito di partenza.
    assert_eq!(sintesi.netto_di_partenza, Some(-300));
    assert_eq!(sintesi.variazione.map(|v| v.delta), Some(100));
    assert_eq!(sintesi.variazione.and_then(|v| v.per_mille), Some(333));
}

#[test]
fn con_netto_a_dicembre_dell_anno_precedente_la_partenza_e_dicembre() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, conto, 2026, 1, "5.000");
    imposta(&mut finanze, conto, 2026, 4, "2.000");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.periodo_di_partenza, None, "dicembre 2025");
    assert_eq!(sintesi.netto_di_partenza, Some(100_000));
}

#[test]
fn senza_netto_a_dicembre_dell_anno_precedente_si_parte_dal_primo_periodo_con_un_netto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2025, 11, "1");
    imposta(&mut finanze, conto, 2026, 2, "1.000");
    imposta(&mut finanze, conto, 2026, 5, "1.500");
    imposta(&mut finanze, conto, 2026, 7, "1.250");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.periodo_di_partenza, Some(1), "febbraio");
    assert_eq!(sintesi.netto_di_partenza, Some(100_000));
    assert_eq!(sintesi.variazione.map(|v| v.delta), Some(25_000));
    // +25,0 %
    assert_eq!(sintesi.variazione.and_then(|v| v.per_mille), Some(250));
}

#[test]
fn in_vista_trimestre_senza_dicembre_precedente_si_parte_dal_primo_trimestre_con_un_netto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    // Febbraio non è fine trimestre: non conta.
    imposta(&mut finanze, conto, 2026, 2, "1");
    imposta(&mut finanze, conto, 2026, 6, "1.000");
    imposta(&mut finanze, conto, 2026, 9, "1.100");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Trimestre)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.periodo_di_partenza, Some(1), "2° trimestre");
    assert_eq!(sintesi.variazione.map(|v| v.delta), Some(10_000));
}

#[test]
fn senza_dicembre_precedente_con_un_solo_periodo_con_netto_la_variazione_e_assente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    // Un Valore nel 2025, ma non a dicembre.
    imposta(&mut finanze, conto, 2025, 11, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "2.000");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.periodo_di_partenza, None);
    assert_eq!(sintesi.netto_di_partenza, None);
    assert_eq!(sintesi.variazione, None);
}

#[test]
fn con_netto_di_partenza_zero_la_variazione_percentuale_e_assente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "0");
    imposta(&mut finanze, conto, 2026, 3, "2.000");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(sintesi.netto_di_partenza, Some(0));
    assert_eq!(sintesi.variazione.map(|v| v.delta), Some(200_000));
    assert_eq!(sintesi.variazione.and_then(|v| v.per_mille), None);
}

// Variazione dei due lati, con la stessa partenza del netto

#[test]
fn attivita_e_passivita_si_confrontano_con_dicembre_dell_anno_precedente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2025, 12, "30.000");
    imposta(&mut finanze, mutuo, 2025, 12, "10.000");
    imposta(&mut finanze, conto, 2026, 6, "33.000");
    imposta(&mut finanze, mutuo, 2026, 6, "9.000");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(
        sintesi.variazione_attivita,
        Some(Variazione {
            delta: 300_000,
            per_mille: Some(100),
            parziale: false
        })
    );
    // Il debito scende di 1.000: −10,0 %.
    assert_eq!(
        sintesi.variazione_passivita,
        Some(Variazione {
            delta: -100_000,
            per_mille: Some(-100),
            parziale: false
        })
    );
}

#[test]
fn senza_dicembre_precedente_i_lati_si_confrontano_col_primo_periodo_con_un_netto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2026, 2, "1.000");
    imposta(&mut finanze, mutuo, 2026, 2, "500");
    imposta(&mut finanze, conto, 2026, 5, "1.500");
    imposta(&mut finanze, mutuo, 2026, 5, "600");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!(
        sintesi.variazione_attivita,
        Some(Variazione {
            delta: 50_000,
            per_mille: Some(500),
            parziale: false
        })
    );
    assert_eq!(
        sintesi.variazione_passivita,
        Some(Variazione {
            delta: 10_000,
            per_mille: Some(200),
            parziale: false
        })
    );
}

#[test]
fn un_lato_senza_valori_alla_partenza_o_al_riferimento_non_ha_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    // Il mutuo nasce nel 2026: a dicembre 2025 le Passività non hanno Valori.
    imposta(&mut finanze, conto, 2026, 3, "2.000");
    imposta(&mut finanze, mutuo, 2026, 3, "100.000");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert!(sintesi.variazione_attivita.is_some());
    assert_eq!(sintesi.variazione_passivita, None);
}

#[test]
fn la_variazione_e_parziale_se_lo_e_dicembre_dell_anno_precedente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let fondo = crea_voce(&mut finanze, "Fondo pensione", "Previdenza");
    imposta(&mut finanze, conto, 2025, 11, "1.000");
    imposta(&mut finanze, fondo, 2025, 11, "500");
    // A dicembre manca il fondo, che esiste ancora (ha un Valore nel 2026).
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "1.200");
    imposta(&mut finanze, fondo, 2026, 3, "600");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert!(!sintesi.parziale, "marzo è completo");
    assert_eq!(sintesi.variazione.map(|v| v.parziale), Some(true));
    assert_eq!(sintesi.variazione_attivita.map(|v| v.parziale), Some(true));
}

// Andamento

#[test]
fn la_serie_del_netto_segue_i_periodi_vuota_nei_periodi_senza_netto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "100");
    imposta(&mut finanze, conto, 2026, 3, "300");
    // Futuro a marzo.
    imposta(&mut finanze, conto, 2026, 4, "400");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 3, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    let mut attesa = vec![None; 12];
    attesa[0] = Some(10_000);
    attesa[2] = Some(30_000);
    assert_eq!(sintesi.serie, attesa);
}

#[test]
fn al_primo_anno_rappresentabile_la_sintesi_non_ha_netto_di_partenza() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, i32::MIN, 1, "100");

    let sintesi = finanze
        .patrimonio_annuale(i32::MIN, 2026, 12, Vista::Mese)
        .expect("lettura")
        .sintesi
        .expect("sintesi");

    assert_eq!((sintesi.netto, sintesi.netto_di_partenza), (10_000, None));
}

#[test]
fn in_vista_trimestre_la_sintesi_indica_il_trimestre_di_riferimento() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 6, "1.000");

    let sintesi = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Trimestre)
        .expect("lettura")
        .sintesi
        .expect("sintesi presente");

    assert_eq!((sintesi.periodo, sintesi.netto), (1, 100_000));
}
