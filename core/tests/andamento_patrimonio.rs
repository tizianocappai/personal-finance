//! Andamento del Patrimonio netto: il netto di ogni mese su tutti gli anni,
//! dal primo mese con un Valore al mese corrente.

use pf_core::{AndamentoPatrimonio, Finanze, MeseAndamento, Variazione, Vista};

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

/// L'Andamento letto nel mese corrente indicato.
fn andamento(finanze: &Finanze, anno_corrente: i32, mese_corrente: u32) -> AndamentoPatrimonio {
    finanze
        .andamento_patrimonio(anno_corrente, mese_corrente)
        .expect("lettura")
}

#[test]
fn senza_valori_l_andamento_non_ha_mesi() {
    let mut finanze = finanze();
    crea_voce(&mut finanze, "Conto corrente", "Liquidità");

    assert!(andamento(&finanze, 2026, 6).mesi.is_empty());
}

/// `(anno, mese, netto)` di ogni mese dell'Andamento.
fn netti(andamento: &AndamentoPatrimonio) -> Vec<(i32, u32, Option<i64>)> {
    andamento
        .mesi
        .iter()
        .map(|m| (m.anno, m.mese, m.netto))
        .collect()
}

#[test]
fn l_andamento_va_dal_primo_mese_con_un_valore_al_mese_corrente_anche_fra_anni() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2025, 11, "1.000");
    imposta(&mut finanze, conto, 2025, 12, "1.100");
    imposta(&mut finanze, conto, 2026, 2, "1.300");

    assert_eq!(
        netti(&andamento(&finanze, 2026, 3)),
        vec![
            (2025, 11, Some(100_000)),
            (2025, 12, Some(110_000)),
            (2026, 1, None),
            (2026, 2, Some(130_000)),
            (2026, 3, None),
        ]
    );
}

#[test]
fn con_valori_solo_in_mesi_futuri_l_andamento_non_ha_mesi() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 7, "1.000");

    assert!(andamento(&finanze, 2026, 6).mesi.is_empty());
}

#[test]
fn i_mesi_futuri_non_compaiono_anche_con_valori() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 5, "1.000");
    imposta(&mut finanze, conto, 2026, 8, "2.000");

    assert_eq!(
        netti(&andamento(&finanze, 2026, 6)),
        vec![(2026, 5, Some(100_000)), (2026, 6, None)]
    );
}

#[test]
fn il_netto_e_attivita_meno_passivita_anche_negativo() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, conto, 2026, 1, "10.000");
    imposta(&mut finanze, mutuo, 2026, 1, "4.000");
    imposta(&mut finanze, conto, 2026, 2, "1.000");
    imposta(&mut finanze, mutuo, 2026, 2, "3.500");

    assert_eq!(
        netti(&andamento(&finanze, 2026, 2)),
        vec![(2026, 1, Some(600_000)), (2026, 2, Some(-250_000))]
    );
}

fn parziali(andamento: &AndamentoPatrimonio) -> Vec<bool> {
    andamento.mesi.iter().map(|m| m.parziale).collect()
}

#[test]
fn un_mese_e_parziale_se_manca_il_valore_di_una_voce_che_vi_esiste() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let titoli = crea_voce(&mut finanze, "Titoli", "Investimenti");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, titoli, 2026, 1, "500");
    imposta(&mut finanze, conto, 2026, 2, "1.000");

    // Dicembre: Titoli non esiste ancora. Gennaio: manca il Conto. Febbraio:
    // mancano i Titoli. Marzo: mancano entrambi, anche senza netto.
    assert_eq!(
        parziali(&andamento(&finanze, 2026, 3)),
        vec![false, true, true, true]
    );
}

#[test]
fn una_voce_chiusa_dopo_il_suo_ultimo_valore_non_rende_parziale_il_mese() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let vecchio = crea_voce(&mut finanze, "Vecchio conto", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, vecchio, 2026, 1, "200");
    imposta(&mut finanze, conto, 2026, 2, "1.100");
    finanze
        .chiudi_voce_patrimoniale(vecchio)
        .expect("chiusura voce");

    assert_eq!(parziali(&andamento(&finanze, 2026, 2)), vec![false, false]);
}

fn variazioni(andamento: &AndamentoPatrimonio) -> Vec<Option<Variazione>> {
    andamento.mesi.iter().map(|m| m.variazione).collect()
}

fn variazione(delta: i64, per_mille: Option<i64>, parziale: bool) -> Option<Variazione> {
    Some(Variazione {
        delta,
        per_mille,
        parziale,
    })
}

#[test]
fn la_variazione_confronta_ogni_mese_con_il_mese_prima_anche_fra_anni() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2025, 12, "1.000");
    imposta(&mut finanze, conto, 2026, 1, "1.250");
    imposta(&mut finanze, conto, 2026, 2, "1.000");

    assert_eq!(
        variazioni(&andamento(&finanze, 2026, 2)),
        vec![
            None,
            variazione(25_000, Some(250), false),
            variazione(-25_000, Some(-200), false),
        ]
    );
}

#[test]
fn dopo_un_mese_senza_valori_non_c_e_variazione() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, conto, 2026, 3, "1.200");

    assert_eq!(
        variazioni(&andamento(&finanze, 2026, 3)),
        vec![None, None, None]
    );
}

#[test]
fn con_netto_precedente_zero_la_variazione_non_ha_percentuale() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    imposta(&mut finanze, conto, 2026, 1, "0");
    imposta(&mut finanze, conto, 2026, 2, "300");

    assert_eq!(
        variazioni(&andamento(&finanze, 2026, 2))[1],
        variazione(30_000, None, false)
    );
}

#[test]
fn la_variazione_e_parziale_se_lo_e_uno_dei_due_mesi() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let titoli = crea_voce(&mut finanze, "Titoli", "Investimenti");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, titoli, 2026, 1, "500");
    imposta(&mut finanze, conto, 2026, 2, "1.100");
    imposta(&mut finanze, titoli, 2026, 3, "600");

    assert_eq!(
        variazioni(&andamento(&finanze, 2026, 3)),
        vec![
            None,
            variazione(-40_000, Some(-267), true),
            variazione(-50_000, Some(-455), true),
        ]
    );
}

#[test]
fn voci_chiuse_e_categorie_archiviate_contano_nel_netto() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let auto = crea_voce(&mut finanze, "Auto", "Veicoli");
    imposta(&mut finanze, conto, 2026, 1, "1.000");
    imposta(&mut finanze, auto, 2026, 1, "5.000");
    finanze
        .chiudi_voce_patrimoniale(auto)
        .expect("chiusura voce");
    let veicoli = finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .find(|c| c.nome == "Veicoli")
        .expect("categoria presente");
    finanze
        .archivia_categoria_patrimoniale(veicoli.id)
        .expect("archiviazione");

    assert_eq!(
        netti(&andamento(&finanze, 2026, 1)),
        vec![(2026, 1, Some(600_000))]
    );
}

#[test]
fn ogni_mese_ha_netto_e_parzialita_della_tabella_nella_vista_mese() {
    let mut finanze = finanze();
    let conto = crea_voce(&mut finanze, "Conto corrente", "Liquidità");
    let titoli = crea_voce(&mut finanze, "Titoli", "Investimenti");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    let vecchio = crea_voce(&mut finanze, "Vecchio conto", "Liquidità");
    imposta(&mut finanze, vecchio, 2025, 10, "300");
    imposta(&mut finanze, conto, 2025, 11, "1.000");
    imposta(&mut finanze, mutuo, 2026, 1, "8.000");
    imposta(&mut finanze, conto, 2026, 2, "1.500");
    imposta(&mut finanze, titoli, 2026, 2, "700");
    imposta(&mut finanze, vecchio, 2026, 3, "100");
    imposta(&mut finanze, conto, 2026, 5, "1.600");
    imposta(&mut finanze, mutuo, 2026, 5, "7.900");
    imposta(&mut finanze, titoli, 2026, 9, "800");
    finanze
        .chiudi_voce_patrimoniale(vecchio)
        .expect("chiusura voce");

    let andamento = andamento(&finanze, 2026, 6);
    for anno in [2025, 2026] {
        let tabella = finanze
            .patrimonio_annuale(anno, 2026, 6, Vista::Mese)
            .expect("lettura");
        for periodo in &tabella.periodi {
            let mese: Option<&MeseAndamento> = andamento
                .mesi
                .iter()
                .find(|m| m.anno == anno && m.mese == periodo.mese);
            match mese {
                Some(mese) => {
                    assert_eq!(mese.netto, periodo.netto, "{anno}-{}", periodo.mese);
                    assert_eq!(mese.parziale, periodo.parziale, "{anno}-{}", periodo.mese);
                    assert_eq!(
                        mese.variazione, periodo.variazione,
                        "{anno}-{}",
                        periodo.mese
                    );
                }
                // Prima del primo Valore o futuro: nessun netto in tabella.
                None => assert_eq!(periodo.netto, None, "{anno}-{}", periodo.mese),
            }
        }
    }
}
