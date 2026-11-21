//! Variazione del Patrimonio netto da un periodo al precedente della Vista.

use pf_core::{Finanze, PatrimonioAnnuale, Variazione, Vista};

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

/// Il Patrimonio di `anno` letto a dicembre 2026, nella vista indicata.
fn patrimonio(finanze: &Finanze, anno: i32, vista: Vista) -> PatrimonioAnnuale {
    finanze
        .patrimonio_annuale(anno, 2026, 12, vista)
        .expect("lettura")
}

fn variazioni(patrimonio: &PatrimonioAnnuale) -> Vec<Option<Variazione>> {
    patrimonio.periodi.iter().map(|p| p.variazione).collect()
}

fn variazione(delta: i64, per_mille: Option<i64>, parziale: bool) -> Option<Variazione> {
    Some(Variazione {
        delta,
        per_mille,
        parziale,
    })
}

#[test]
fn la_variazione_confronta_il_netto_di_ogni_mese_con_quello_del_mese_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, conto, 2026, 2, "1.250");
    imposta(&mut finanze, conto, 2026, 3, "1.000");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Mese));

    assert_eq!(v[1], variazione(25_000, Some(250), false));
    assert_eq!(v[2], variazione(-25_000, Some(-200), false));
}

#[test]
fn gennaio_si_confronta_con_dicembre_dell_anno_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "2.000");
    imposta(&mut finanze, conto, 2026, 1, "2.100");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Mese));

    assert_eq!(v[0], variazione(10_000, Some(50), false));
}

#[test]
fn nella_vista_trimestre_ogni_trimestre_si_confronta_con_il_precedente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, conto, 2026, 2, "9.999");
    imposta(&mut finanze, conto, 2026, 3, "1.100");
    imposta(&mut finanze, conto, 2026, 6, "1.210");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Trimestre));

    assert_eq!(
        v,
        [
            variazione(10_000, Some(100), false),
            variazione(11_000, Some(100), false),
            None,
            None,
        ],
        "il primo trimestre con dicembre dell'anno prima; febbraio non conta"
    );
}

#[test]
fn senza_netto_nel_periodo_precedente_non_c_e_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "1.500");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Mese));

    assert_eq!(v[0], None, "dicembre 2025 senza Valori");
    assert_eq!(v[1], None, "febbraio senza netto");
    assert_eq!(
        v[2], None,
        "marzo non salta il buco per confrontarsi con gennaio"
    );
}

#[test]
fn nei_periodi_futuri_non_c_e_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 9, "1.000");
    imposta(&mut finanze, conto, 2026, 10, "1.100");
    imposta(&mut finanze, conto, 2026, 11, "1.200");

    let v: Vec<_> = finanze
        .patrimonio_annuale(2026, 2026, 10, Vista::Mese)
        .expect("lettura")
        .periodi
        .iter()
        .map(|p| p.variazione)
        .collect();

    assert_eq!(v[9], variazione(10_000, Some(100), false));
    assert_eq!(v[10], None, "novembre è futuro");
}

#[test]
fn gennaio_dell_anno_dopo_il_corrente_non_si_confronta_con_un_dicembre_futuro() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 12, "1.000");
    imposta(&mut finanze, conto, 2027, 1, "1.100");

    let v: Vec<_> = finanze
        .patrimonio_annuale(2027, 2026, 6, Vista::Mese)
        .expect("lettura")
        .periodi
        .iter()
        .map(|p| p.variazione)
        .collect();

    assert_eq!(v, vec![None; 12]);
}

#[test]
fn con_netto_precedente_zero_c_e_il_delta_ma_non_la_percentuale() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "0");
    imposta(&mut finanze, conto, 2026, 2, "300");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Mese));

    assert_eq!(v[1], variazione(30_000, None, false));
}

#[test]
fn la_percentuale_si_calcola_sul_valore_assoluto_del_netto_precedente_al_decimo() {
    let mut finanze = finanze();
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    // Netti: −3.000, poi −2.000 (sale di 1.000: +33,3 %), poi −2.999,99.
    imposta(&mut finanze, mutuo, 2026, 1, "3.000");
    imposta(&mut finanze, mutuo, 2026, 2, "2.000");
    imposta(&mut finanze, mutuo, 2026, 3, "2.999,99");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Mese));

    assert_eq!(v[1], variazione(100_000, Some(333), false));
    // −99.999 / 200.000 = −499,995 millesimi → −500.
    assert_eq!(v[2], variazione(-99_999, Some(-500), false));
}

#[test]
fn la_variazione_e_parziale_se_lo_e_il_periodo_o_il_precedente() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, deposito, 2026, 1, "500");
    imposta(&mut finanze, conto, 2026, 2, "1.100");
    // Febbraio è parziale: manca il deposito.
    imposta(&mut finanze, conto, 2026, 3, "1.200");
    imposta(&mut finanze, deposito, 2026, 3, "500");
    imposta(&mut finanze, conto, 2026, 4, "1.300");
    imposta(&mut finanze, deposito, 2026, 4, "500");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Mese));

    assert_eq!(v[1].map(|v| v.parziale), Some(true), "febbraio parziale");
    assert_eq!(v[2].map(|v| v.parziale), Some(true), "precedente parziale");
    assert_eq!(v[3].map(|v| v.parziale), Some(false));
}

#[test]
fn la_variazione_di_gennaio_e_parziale_se_lo_e_dicembre_dell_anno_prima() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    imposta(&mut finanze, deposito, 2025, 11, "500");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, deposito, 2026, 1, "500");

    let v = variazioni(&patrimonio(&finanze, 2026, Vista::Mese));

    assert_eq!(v[0], variazione(50_000, Some(500), true));
}

#[test]
fn al_primo_anno_rappresentabile_gennaio_non_ha_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, i32::MIN, 1, "1.000");

    let v = variazioni(
        &finanze
            .patrimonio_annuale(i32::MIN, 2026, 12, Vista::Mese)
            .expect("lettura"),
    );

    assert_eq!(v[0], None);
}
