//! Statistiche per categoria: per ogni Categoria patrimoniale dell'anno, il
//! Valore, la Variazione e il Peso nel periodo della Sintesi del Patrimonio.

use pf_core::{CategoriaPatrimonioAnnuale, Finanze, Importo, PatrimonioAnnuale, Variazione, Vista};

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

/// La Categoria patrimoniale dell'anno col nome indicato.
fn categoria<'a>(patrimonio: &'a PatrimonioAnnuale, nome: &str) -> &'a CategoriaPatrimonioAnnuale {
    patrimonio
        .lati
        .iter()
        .flat_map(|l| &l.categorie)
        .find(|c| c.nome == nome)
        .expect("categoria nell'anno")
}

fn valore(patrimonio: &PatrimonioAnnuale, nome: &str) -> Option<i64> {
    categoria(patrimonio, nome)
        .nel_periodo
        .as_ref()
        .expect("categoria nel periodo della Sintesi")
        .valore
        .map(Importo::centesimi)
}

fn peso(patrimonio: &PatrimonioAnnuale, nome: &str) -> Option<i64> {
    categoria(patrimonio, nome)
        .nel_periodo
        .as_ref()
        .expect("categoria nel periodo della Sintesi")
        .peso_per_mille
}

fn parziale(patrimonio: &PatrimonioAnnuale, nome: &str) -> bool {
    categoria(patrimonio, nome)
        .nel_periodo
        .as_ref()
        .expect("categoria nel periodo della Sintesi")
        .parziale
}

#[test]
fn ogni_categoria_ha_valore_e_peso_nel_periodo_della_sintesi() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    let fondo = crea_voce(&mut finanze, "Fondo pensione", "Previdenza");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, deposito, 2026, 3, "999");
    imposta(&mut finanze, conto, 2026, 9, "3.000");
    imposta(&mut finanze, deposito, 2026, 9, "2.000");
    imposta(&mut finanze, etf, 2026, 9, "3.000");
    imposta(&mut finanze, fondo, 2026, 9, "2.000");
    imposta(&mut finanze, mutuo, 2026, 9, "80.000");
    // Dicembre è futuro a ottobre: il suo Valore non conta.
    imposta(&mut finanze, conto, 2026, 12, "99.999");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 10, Vista::Mese)
        .expect("lettura");

    assert_eq!(valore(&patrimonio, "Liquidità"), Some(500_000));
    assert_eq!(valore(&patrimonio, "Investimenti"), Some(300_000));
    assert_eq!(valore(&patrimonio, "Previdenza"), Some(200_000));
    assert_eq!(valore(&patrimonio, "Mutui"), Some(8_000_000));
    // 50 % + 30 % + 20 % = 100 % delle Attività.
    assert_eq!(peso(&patrimonio, "Liquidità"), Some(500));
    assert_eq!(peso(&patrimonio, "Investimenti"), Some(300));
    assert_eq!(peso(&patrimonio, "Previdenza"), Some(200));
    assert_eq!(peso(&patrimonio, "Mutui"), Some(1000));
    assert!(!parziale(&patrimonio, "Liquidità"));
}

#[test]
fn una_categoria_con_una_voce_mancante_e_parziale_e_mostra_lo_stesso_il_valore() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, deposito, 2026, 1, "500");
    imposta(&mut finanze, etf, 2026, 1, "500");
    imposta(&mut finanze, conto, 2026, 2, "1.500");
    imposta(&mut finanze, etf, 2026, 2, "500");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(valore(&patrimonio, "Liquidità"), Some(150_000));
    assert!(parziale(&patrimonio, "Liquidità"));
    assert_eq!(peso(&patrimonio, "Liquidità"), Some(750));
    assert!(!parziale(&patrimonio, "Investimenti"));
}

#[test]
fn una_voce_chiusa_che_esiste_nel_periodo_senza_valore_rende_parziale_la_categoria() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let vecchio = crea_voce(&mut finanze, "Vecchio conto", "Liquidità");
    imposta(&mut finanze, vecchio, 2026, 1, "100");
    imposta(&mut finanze, vecchio, 2026, 6, "100");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    finanze.chiudi_voce_patrimoniale(vecchio).expect("chiusura");

    let marzo = finanze
        .patrimonio_annuale(2026, 2026, 3, Vista::Mese)
        .expect("lettura");
    assert!(
        parziale(&marzo, "Liquidità"),
        "a marzo la Voce chiusa esiste"
    );

    imposta(&mut finanze, conto, 2026, 7, "1.000");
    let luglio = finanze
        .patrimonio_annuale(2026, 2026, 7, Vista::Mese)
        .expect("lettura");
    assert!(
        !parziale(&luglio, "Liquidità"),
        "dopo l'ultimo Valore la Voce chiusa non esiste più"
    );
}

#[test]
fn una_categoria_senza_valori_nel_periodo_non_ha_valore_ne_peso() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2026, 1, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(valore(&patrimonio, "Investimenti"), None);
    assert_eq!(peso(&patrimonio, "Investimenti"), None);
    assert!(!parziale(&patrimonio, "Investimenti"));
    assert_eq!(peso(&patrimonio, "Liquidità"), Some(1000));
}

#[test]
fn con_il_totale_del_lato_a_zero_non_c_e_peso() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, mutuo, 2026, 1, "0");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(valore(&patrimonio, "Mutui"), Some(0));
    assert_eq!(peso(&patrimonio, "Mutui"), None);
}

#[test]
fn un_anno_senza_sintesi_non_ha_statistiche_per_categoria() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    // Solo un Valore futuro: nessun periodo ha un netto.
    imposta(&mut finanze, conto, 2026, 12, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 6, Vista::Mese)
        .expect("lettura");

    assert_eq!(patrimonio.sintesi, None);
    assert_eq!(categoria(&patrimonio, "Liquidità").nel_periodo, None);
}

#[test]
fn in_vista_trimestre_il_periodo_e_il_trimestre_della_sintesi() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2026, 6, "1.000");
    imposta(&mut finanze, etf, 2026, 6, "3.000");
    // Agosto non chiude un trimestre: non conta.
    imposta(&mut finanze, conto, 2026, 8, "9.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 8, Vista::Trimestre)
        .expect("lettura");

    assert_eq!(patrimonio.sintesi.as_ref().map(|s| s.periodo), Some(1));
    assert_eq!(valore(&patrimonio, "Liquidità"), Some(100_000));
    assert_eq!(peso(&patrimonio, "Liquidità"), Some(250));
    assert_eq!(peso(&patrimonio, "Investimenti"), Some(750));
}

#[test]
fn una_categoria_archiviata_con_una_voce_chiusa_nell_anno_ha_le_sue_statistiche() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let auto = crea_voce(&mut finanze, "Auto", "Veicoli");
    imposta(&mut finanze, conto, 2026, 1, "3.000");
    imposta(&mut finanze, auto, 2026, 1, "1.000");
    imposta(&mut finanze, conto, 2026, 2, "3.000");
    finanze.chiudi_voce_patrimoniale(auto).expect("chiusura");
    let veicoli = categoria(
        &finanze
            .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
            .expect("lettura"),
        "Veicoli",
    )
    .id;
    finanze
        .archivia_categoria_patrimoniale(veicoli)
        .expect("archiviazione");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert!(categoria(&patrimonio, "Veicoli").archiviata);
    assert_eq!(
        valore(&patrimonio, "Veicoli"),
        None,
        "febbraio senza Valori"
    );
    assert!(!parziale(&patrimonio, "Veicoli"));
    let gennaio = finanze
        .patrimonio_annuale(2026, 2026, 1, Vista::Mese)
        .expect("lettura");
    assert_eq!(valore(&gennaio, "Veicoli"), Some(100_000));
    assert_eq!(peso(&gennaio, "Veicoli"), Some(250));
}

fn variazione_di(patrimonio: &PatrimonioAnnuale, nome: &str) -> Option<Variazione> {
    categoria(patrimonio, nome)
        .nel_periodo
        .as_ref()
        .expect("categoria nel periodo della Sintesi")
        .variazione
}

fn variazione(delta: i64, per_mille: Option<i64>, parziale: bool) -> Option<Variazione> {
    Some(Variazione {
        delta,
        per_mille,
        parziale,
    })
}

#[test]
fn la_variazione_di_ogni_categoria_parte_da_dicembre_dell_anno_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2025, 12, "2.000");
    imposta(&mut finanze, etf, 2025, 12, "1.000");
    imposta(&mut finanze, mutuo, 2025, 12, "80.000");
    // Gennaio non è la partenza: dicembre dell'anno prima ha Valori.
    imposta(&mut finanze, conto, 2026, 1, "9.999");
    imposta(&mut finanze, etf, 2026, 1, "9.999");
    imposta(&mut finanze, mutuo, 2026, 1, "99.999");
    imposta(&mut finanze, conto, 2026, 6, "2.500");
    imposta(&mut finanze, etf, 2026, 6, "900");
    imposta(&mut finanze, mutuo, 2026, 6, "76.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 6, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        variazione_di(&patrimonio, "Liquidità"),
        variazione(50_000, Some(250), false)
    );
    assert_eq!(
        variazione_di(&patrimonio, "Investimenti"),
        variazione(-10_000, Some(-100), false)
    );
    // Passività positive: il debito che cala ha delta negativo.
    assert_eq!(
        variazione_di(&patrimonio, "Mutui"),
        variazione(-400_000, Some(-50), false)
    );
}

#[test]
fn senza_valori_a_dicembre_la_variazione_parte_dal_primo_periodo_con_un_netto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 2, "1.000");
    imposta(&mut finanze, conto, 2026, 5, "1.200");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 6, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        variazione_di(&patrimonio, "Liquidità"),
        variazione(20_000, Some(200), false)
    );
}

#[test]
fn una_categoria_senza_valori_alla_partenza_non_ha_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, etf, 2026, 3, "500");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 3, Vista::Mese)
        .expect("lettura");

    assert_eq!(valore(&patrimonio, "Investimenti"), Some(50_000));
    assert_eq!(variazione_di(&patrimonio, "Investimenti"), None);
    assert_eq!(
        variazione_di(&patrimonio, "Liquidità"),
        variazione(0, Some(0), false)
    );
}

#[test]
fn una_categoria_senza_valori_nel_periodo_non_ha_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, etf, 2026, 1, "500");
    imposta(&mut finanze, conto, 2026, 2, "1.000");
    finanze.chiudi_voce_patrimoniale(etf).expect("chiusura");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 2, Vista::Mese)
        .expect("lettura");

    assert_eq!(valore(&patrimonio, "Investimenti"), None);
    assert_eq!(variazione_di(&patrimonio, "Investimenti"), None);
}

#[test]
fn senza_partenza_nessuna_categoria_ha_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 4, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 6, Vista::Mese)
        .expect("lettura");

    assert_eq!(valore(&patrimonio, "Liquidità"), Some(100_000));
    assert_eq!(variazione_di(&patrimonio, "Liquidità"), None);
}

#[test]
fn con_partenza_a_zero_c_e_il_delta_ma_non_la_percentuale() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, etf, 2025, 12, "0");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, etf, 2026, 1, "300");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 1, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        variazione_di(&patrimonio, "Investimenti"),
        variazione(30_000, None, false)
    );
}

#[test]
fn la_variazione_e_parziale_se_la_categoria_lo_e_nel_periodo() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, deposito, 2026, 1, "1.000");
    imposta(&mut finanze, etf, 2026, 1, "1.000");
    imposta(&mut finanze, conto, 2026, 2, "1.500");
    imposta(&mut finanze, etf, 2026, 2, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 2, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        variazione_di(&patrimonio, "Liquidità"),
        variazione(-50_000, Some(-250), true)
    );
    assert_eq!(
        variazione_di(&patrimonio, "Investimenti"),
        variazione(0, Some(0), false)
    );
}

#[test]
fn la_variazione_e_parziale_se_la_categoria_lo_e_a_dicembre_dell_anno_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, deposito, 2025, 11, "500");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, etf, 2025, 12, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "1.000");
    imposta(&mut finanze, deposito, 2026, 3, "500");
    imposta(&mut finanze, etf, 2026, 3, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 3, Vista::Mese)
        .expect("lettura");

    assert!(!parziale(&patrimonio, "Liquidità"));
    assert_eq!(
        variazione_di(&patrimonio, "Liquidità"),
        variazione(50_000, Some(500), true)
    );
    assert_eq!(
        variazione_di(&patrimonio, "Investimenti"),
        variazione(0, Some(0), false)
    );
}

#[test]
fn la_variazione_e_parziale_se_la_categoria_lo_e_nel_primo_periodo_con_un_netto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    // Dicembre senza Valori: la partenza è gennaio, dove il conto deposito
    // esiste senza Valore.
    imposta(&mut finanze, deposito, 2025, 11, "500");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, conto, 2026, 4, "1.000");
    imposta(&mut finanze, deposito, 2026, 4, "500");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 4, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        patrimonio
            .sintesi
            .as_ref()
            .and_then(|s| s.periodo_di_partenza),
        Some(0)
    );
    assert!(!parziale(&patrimonio, "Liquidità"));
    assert_eq!(
        variazione_di(&patrimonio, "Liquidità"),
        variazione(50_000, Some(500), true)
    );
}

/// Media, mediana, (massimo, periodo) e (minimo, periodo), in centesimi.
type Statistiche = (i64, i64, (i64, u32), (i64, u32));

/// Le statistiche annuali della categoria.
fn statistiche(patrimonio: &PatrimonioAnnuale, nome: &str) -> Option<Statistiche> {
    categoria(patrimonio, nome).statistiche.as_ref().map(|s| {
        (
            s.media,
            s.mediana,
            (s.massimo.importo, s.massimo.periodo),
            (s.minimo.importo, s.minimo.periodo),
        )
    })
}

#[test]
fn le_statistiche_annuali_ignorano_i_periodi_futuri() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "100");
    imposta(&mut finanze, conto, 2026, 2, "300");
    imposta(&mut finanze, conto, 2026, 3, "200");
    // Dicembre è futuro a ottobre: non conta.
    imposta(&mut finanze, conto, 2026, 12, "9.999");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 10, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        statistiche(&patrimonio, "Liquidità"),
        Some((20_000, 20_000, (30_000, 1), (10_000, 0)))
    );
}

#[test]
fn le_statistiche_annuali_ignorano_i_periodi_vuoti_e_quelli_parziali() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    imposta(&mut finanze, conto, 2026, 1, "100");
    imposta(&mut finanze, deposito, 2026, 1, "50");
    // Marzo è parziale per la Liquidità: il deposito manca e il minimo non
    // crolla a 10 €.
    imposta(&mut finanze, conto, 2026, 3, "10");
    imposta(&mut finanze, conto, 2026, 4, "100,01");
    imposta(&mut finanze, deposito, 2026, 4, "50");
    // Gennaio–marzo l'ETF non esiste ancora: vuoti, non zero.
    imposta(&mut finanze, etf, 2026, 4, "500");
    imposta(&mut finanze, etf, 2026, 5, "700");
    imposta(&mut finanze, etf, 2026, 6, "600");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 6, Vista::Mese)
        .expect("lettura");

    // Mediana pari: media di 150,00 e 150,01, arrotondata al centesimo.
    assert_eq!(
        statistiche(&patrimonio, "Liquidità"),
        Some((15_001, 15_001, (15_001, 3), (15_000, 0)))
    );
    assert_eq!(
        statistiche(&patrimonio, "Investimenti"),
        Some((60_000, 60_000, (70_000, 4), (50_000, 3)))
    );
}

#[test]
fn a_parita_massimo_e_minimo_cadono_nel_primo_periodo() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "100");
    imposta(&mut finanze, conto, 2026, 2, "300");
    imposta(&mut finanze, conto, 2026, 3, "100");
    imposta(&mut finanze, conto, 2026, 4, "300");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 4, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        statistiche(&patrimonio, "Liquidità"),
        Some((20_000, 20_000, (30_000, 1), (10_000, 0)))
    );
}

#[test]
fn una_categoria_senza_periodi_validi_non_ha_statistiche_annuali() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    let etf = crea_voce(&mut finanze, "ETF", "Investimenti");
    // La Liquidità ha Valori solo in un periodo parziale.
    imposta(&mut finanze, deposito, 2025, 12, "50");
    imposta(&mut finanze, conto, 2026, 1, "100");
    // L'ETF ha solo un Valore futuro.
    imposta(&mut finanze, etf, 2026, 12, "500");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 1, Vista::Mese)
        .expect("lettura");

    assert_eq!(statistiche(&patrimonio, "Liquidità"), None);
    assert_eq!(statistiche(&patrimonio, "Investimenti"), None);
}

#[test]
fn in_vista_trimestre_le_statistiche_annuali_usano_i_trimestri() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 3, "100");
    imposta(&mut finanze, conto, 2026, 6, "300");
    // Agosto non chiude un trimestre: non conta.
    imposta(&mut finanze, conto, 2026, 8, "9.999");
    imposta(&mut finanze, conto, 2026, 9, "250");
    // Il quarto trimestre è futuro a ottobre.
    imposta(&mut finanze, conto, 2026, 12, "1");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 10, Vista::Trimestre)
        .expect("lettura");

    assert_eq!(
        statistiche(&patrimonio, "Liquidità"),
        Some((21_667, 25_000, (30_000, 1), (10_000, 0)))
    );
}
