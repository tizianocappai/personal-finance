use pf_core::{Finanze, Importo, Lato, PatrimonioAnnuale, Vista};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

/// Crea una Voce nella Categoria patrimoniale (predefinita o creata nel test)
/// indicata e ne restituisce l'id.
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

/// Imposta il Valore di una Voce in un mese del 2026.
fn imposta(finanze: &mut Finanze, voce_id: i64, mese: u32, importo: &str) {
    finanze
        .imposta_valore(voce_id, 2026, mese, importo)
        .expect("impostazione valore");
}

/// Importi per periodo in centesimi (`None`: vuoto).
fn centesimi(importi: &[Option<Importo>]) -> Vec<Option<i64>> {
    importi.iter().map(|i| i.map(Importo::centesimi)).collect()
}

/// Dodici periodi vuoti, tranne i mesi indicati.
fn mesi(pieni: &[(u32, i64)]) -> Vec<Option<i64>> {
    (1..=12)
        .map(|mese| pieni.iter().find(|(m, _)| *m == mese).map(|(_, c)| *c))
        .collect()
}

/// Una Categoria patrimoniale mostrata con i nomi delle sue Voci.
type CategoriaConVoci = (String, Vec<String>);

/// Per lato, le Categorie patrimoniali mostrate con i nomi delle loro Voci.
fn struttura(patrimonio: &PatrimonioAnnuale) -> Vec<(Lato, Vec<CategoriaConVoci>)> {
    patrimonio
        .lati
        .iter()
        .map(|l| {
            (
                l.lato,
                l.categorie
                    .iter()
                    .map(|c| {
                        (
                            c.nome.clone(),
                            c.voci.iter().map(|v| v.nome.clone()).collect(),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

#[test]
fn il_patrimonio_annuale_ha_dodici_periodi_mensili() {
    let patrimonio = finanze()
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(patrimonio.anno, 2026);
    let mesi: Vec<u32> = patrimonio.periodi.iter().map(|p| p.mese).collect();
    assert_eq!(mesi, (1..=12).collect::<Vec<_>>());
}

#[test]
fn senza_voci_ci_sono_entrambi_i_lati_senza_categorie_patrimoniali() {
    let patrimonio = finanze()
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        struttura(&patrimonio),
        [(Lato::Attivita, vec![]), (Lato::Passivita, vec![])]
    );
}

#[test]
fn le_voci_sono_raggruppate_per_categoria_patrimoniale_e_per_lato_in_ordine_alfabetico() {
    let mut finanze = finanze();
    crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    crea_voce(&mut finanze, "casa al mare", "Immobili");
    crea_voce(&mut finanze, "Contanti", "Liquidità");
    crea_voce(&mut finanze, "Appartamento", "Immobili");
    crea_voce(&mut finanze, "Carta Amex", "Carte di credito");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    let nomi = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        struttura(&patrimonio),
        [
            (
                Lato::Attivita,
                vec![
                    ("Immobili".into(), nomi(&["Appartamento", "casa al mare"])),
                    ("Liquidità".into(), nomi(&["Contanti", "Conto Fineco"])),
                ]
            ),
            (
                Lato::Passivita,
                vec![
                    ("Carte di credito".into(), nomi(&["Carta Amex"])),
                    ("Mutui".into(), nomi(&["Mutuo casa"])),
                ]
            ),
        ]
    );
}

#[test]
fn ogni_voce_mostrata_porta_id_e_stato_aperta() {
    let mut finanze = finanze();
    let liquidita = finanze
        .elenca_categorie_patrimoniali()
        .unwrap()
        .into_iter()
        .find(|c| c.nome == "Liquidità")
        .unwrap();
    let creata = finanze
        .crea_voce_patrimoniale("Conto Fineco", liquidita.id)
        .unwrap();

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    let categoria = &patrimonio.lati[0].categorie[0];
    assert_eq!(categoria.id, liquidita.id);
    assert!(!categoria.archiviata);
    let voce = &categoria.voci[0];
    assert_eq!(voce.id, creata.id);
    assert!(!voce.chiusa);
}

// Subtotali, totali e Patrimonio netto

#[test]
fn il_subtotale_di_una_categoria_somma_i_valori_delle_sue_voci_in_ogni_periodo() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let contanti = crea_voce(&mut finanze, "Contanti", "Liquidità");
    let casa = crea_voce(&mut finanze, "Appartamento", "Immobili");
    imposta(&mut finanze, fineco, 1, "1.000");
    imposta(&mut finanze, contanti, 1, "200,50");
    imposta(&mut finanze, fineco, 2, "1.100");
    imposta(&mut finanze, contanti, 3, "0");
    imposta(&mut finanze, casa, 1, "300.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    let attivita = &patrimonio.lati[0];
    let immobili = &attivita.categorie[0];
    let liquidita = &attivita.categorie[1];
    assert_eq!(liquidita.nome, "Liquidità");
    assert_eq!(
        centesimi(&liquidita.subtotali),
        mesi(&[(1, 120_050), (2, 110_000), (3, 0)])
    );
    assert_eq!(centesimi(&immobili.subtotali), mesi(&[(1, 30_000_000)]));
}

#[test]
fn il_totale_di_un_lato_somma_le_sue_categorie_e_le_passivita_restano_positive() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let casa = crea_voce(&mut finanze, "Appartamento", "Immobili");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    let carta = crea_voce(&mut finanze, "Carta Amex", "Carte di credito");
    imposta(&mut finanze, fineco, 1, "1.000");
    imposta(&mut finanze, casa, 1, "300.000");
    imposta(&mut finanze, mutuo, 1, "150.000");
    imposta(&mut finanze, carta, 1, "500");
    imposta(&mut finanze, carta, 2, "700");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        centesimi(&patrimonio.lati[0].totali),
        mesi(&[(1, 30_100_000)])
    );
    assert_eq!(
        centesimi(&patrimonio.lati[1].totali),
        mesi(&[(1, 15_050_000), (2, 70_000)])
    );
}

#[test]
fn il_patrimonio_netto_e_attivita_meno_passivita_e_manca_nei_periodi_senza_valori() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, fineco, 1, "10.000");
    imposta(&mut finanze, mutuo, 1, "150.000");
    imposta(&mut finanze, fineco, 2, "10.500,25");
    imposta(&mut finanze, mutuo, 3, "149.000");
    imposta(&mut finanze, fineco, 4, "0");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    let netti: Vec<Option<i64>> = patrimonio.periodi.iter().map(|p| p.netto).collect();
    let mut attesi = vec![None; 12];
    attesi[0] = Some(1_000_000 - 15_000_000);
    attesi[1] = Some(1_050_025);
    attesi[2] = Some(-14_900_000);
    attesi[3] = Some(0);
    assert_eq!(netti, attesi);
}

#[test]
fn i_valori_di_un_altro_anno_non_entrano_nei_totali() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    finanze.imposta_valore(fineco, 2025, 12, "5.000").unwrap();

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(centesimi(&patrimonio.lati[0].totali), mesi(&[]));
    assert!(patrimonio.periodi.iter().all(|p| p.netto.is_none()));
}

// Netto parziale e mesi futuri

/// Per ogni periodo: parziale e nomi delle Voci mancanti.
fn parziali(patrimonio: &PatrimonioAnnuale) -> Vec<(bool, Vec<String>)> {
    patrimonio
        .periodi
        .iter()
        .map(|p| {
            (
                p.parziale,
                p.voci_mancanti.iter().map(|v| v.nome.clone()).collect(),
            )
        })
        .collect()
}

/// Dodici periodi completi, tranne quelli indicati con le Voci mancanti.
fn mancanti(periodi: &[(u32, &[&str])]) -> Vec<(bool, Vec<String>)> {
    (1..=12)
        .map(|mese| match periodi.iter().find(|(m, _)| *m == mese) {
            Some((_, nomi)) => (true, nomi.iter().map(|n| n.to_string()).collect()),
            None => (false, Vec::new()),
        })
        .collect()
}

#[test]
fn una_voce_senza_valore_in_un_mese_in_cui_esiste_rende_parziale_il_netto() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let contanti = crea_voce(&mut finanze, "Contanti", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    for mese in 1..=3 {
        imposta(&mut finanze, fineco, mese, "1.000");
    }
    imposta(&mut finanze, contanti, 1, "100");
    imposta(&mut finanze, contanti, 3, "0");
    imposta(&mut finanze, mutuo, 1, "500");
    imposta(&mut finanze, mutuo, 3, "400");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 3, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        parziali(&patrimonio),
        mancanti(&[(2, &["Contanti", "Mutuo casa"])])
    );
    assert_eq!(patrimonio.periodi[1].netto, Some(100_000));
}

#[test]
fn una_voce_iniziata_a_giugno_non_rende_parziali_i_mesi_da_gennaio_a_maggio() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let fondo = crea_voce(&mut finanze, "Fondo pensione", "Previdenza");
    for mese in 1..=7 {
        imposta(&mut finanze, fineco, mese, "1.000");
    }
    imposta(&mut finanze, fondo, 6, "5.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 7, Vista::Mese)
        .expect("lettura");

    assert_eq!(parziali(&patrimonio), mancanti(&[(7, &["Fondo pensione"])]));
}

#[test]
fn una_voce_iniziata_in_un_anno_precedente_esiste_da_gennaio() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let casa = crea_voce(&mut finanze, "Appartamento", "Immobili");
    finanze.imposta_valore(casa, 2025, 12, "300.000").unwrap();
    imposta(&mut finanze, fineco, 1, "1.000");
    imposta(&mut finanze, casa, 2, "300.000");
    imposta(&mut finanze, fineco, 2, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 2, Vista::Mese)
        .expect("lettura");

    assert_eq!(parziali(&patrimonio), mancanti(&[(1, &["Appartamento"])]));
}

#[test]
fn una_voce_senza_valori_non_rende_parziale_nessun_mese() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    crea_voce(&mut finanze, "Contanti", "Liquidità");
    for mese in 1..=12 {
        imposta(&mut finanze, fineco, mese, "1.000");
    }

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(parziali(&patrimonio), mancanti(&[]));
}

#[test]
fn una_voce_mancante_rende_parziale_anche_un_mese_senza_alcun_valore() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, fineco, 1, "1.000");
    imposta(&mut finanze, fineco, 3, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 3, Vista::Mese)
        .expect("lettura");

    assert_eq!(parziali(&patrimonio), mancanti(&[(2, &["Conto Fineco"])]));
    assert_eq!(patrimonio.periodi[1].netto, None);
}

#[test]
fn una_voce_chiusa_esiste_solo_fino_al_mese_del_suo_ultimo_valore() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let contanti = crea_voce(&mut finanze, "Contanti", "Liquidità");
    imposta(&mut finanze, fineco, 1, "1.000");
    imposta(&mut finanze, fineco, 3, "1.000");
    for mese in 1..=6 {
        imposta(&mut finanze, contanti, mese, "100");
    }
    finanze.chiudi_voce_patrimoniale(fineco).expect("chiusura");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert_eq!(
        parziali(&patrimonio),
        mancanti(&[
            (2, &["Conto Fineco"]),
            (7, &["Contanti"]),
            (8, &["Contanti"]),
            (9, &["Contanti"]),
            (10, &["Contanti"]),
            (11, &["Contanti"]),
            (12, &["Contanti"]),
        ])
    );
}

#[test]
fn i_mesi_futuri_non_hanno_netto_e_non_sono_parziali() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, fineco, 1, "1.000");
    imposta(&mut finanze, fineco, 6, "2.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 4, Vista::Mese)
        .expect("lettura");

    let netti: Vec<Option<i64>> = patrimonio.periodi.iter().map(|p| p.netto).collect();
    assert_eq!(netti, mesi(&[(1, 100_000)]));
    assert_eq!(
        parziali(&patrimonio),
        mancanti(&[
            (2, &["Conto Fineco"]),
            (3, &["Conto Fineco"]),
            (4, &["Conto Fineco"])
        ])
    );
    assert_eq!(
        centesimi(&patrimonio.lati[0].categorie[0].voci[0].valori),
        mesi(&[(1, 100_000), (6, 200_000)]),
        "i Valori dei mesi futuri restano visibili"
    );
}

#[test]
fn in_un_anno_successivo_al_corrente_tutti_i_mesi_sono_futuri() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    imposta(&mut finanze, fineco, 1, "1.000");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2025, 12, Vista::Mese)
        .expect("lettura");

    assert!(patrimonio.periodi.iter().all(|p| p.netto.is_none()));
    assert_eq!(parziali(&patrimonio), mancanti(&[]));
}

// Anni disponibili

#[test]
fn gli_anni_del_patrimonio_includono_quelli_con_almeno_un_valore() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    finanze.imposta_valore(fineco, 2023, 6, "100").unwrap();
    finanze.imposta_valore(fineco, 2024, 1, "0").unwrap();
    finanze.imposta_valore(fineco, 2024, 2, "200").unwrap();

    assert_eq!(
        finanze
            .anni_disponibili_patrimonio(2026, 2026)
            .expect("anni"),
        [2026, 2024, 2023]
    );

    finanze.cancella_valore(fineco, 2023, 6).unwrap();
    assert_eq!(
        finanze
            .anni_disponibili_patrimonio(2026, 2026)
            .expect("anni"),
        [2026, 2024]
    );
}

#[test]
fn senza_valori_gli_anni_del_patrimonio_sono_il_corrente_e_quello_mostrato() {
    let finanze = finanze();

    assert_eq!(
        finanze
            .anni_disponibili_patrimonio(2026, 2024)
            .expect("anni"),
        [2026, 2024]
    );
    assert_eq!(
        finanze
            .anni_disponibili_patrimonio(2026, 2026)
            .expect("anni"),
        [2026]
    );
}

#[test]
fn una_voce_chiusa_e_mostrata_solo_negli_anni_in_cui_ha_valori() {
    let mut finanze = finanze();
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    crea_voce(&mut finanze, "Prestito auto", "Prestiti");
    imposta(&mut finanze, mutuo, 3, "1.000");
    finanze.chiudi_voce_patrimoniale(mutuo).unwrap();

    let con_valori = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .unwrap();
    let dopo = finanze
        .patrimonio_annuale(2027, 2027, 12, Vista::Mese)
        .unwrap();
    let prima = finanze
        .patrimonio_annuale(2025, 2025, 12, Vista::Mese)
        .unwrap();

    let passivita = &con_valori.lati[1];
    assert_eq!(passivita.categorie[0].nome, "Mutui");
    let voce = &passivita.categorie[0].voci[0];
    assert_eq!(
        (voce.id, voce.nome.as_str(), voce.chiusa),
        (mutuo, "Mutuo casa", true)
    );
    for patrimonio in [dopo, prima] {
        assert_eq!(
            struttura(&patrimonio),
            vec![
                (Lato::Attivita, vec![]),
                (
                    Lato::Passivita,
                    vec![("Prestiti".into(), vec!["Prestito auto".into()])]
                ),
            ]
        );
    }
}

#[test]
fn una_voce_chiusa_e_mostrata_e_rende_parziali_gli_anni_vuoti_fra_il_primo_e_l_ultimo_valore() {
    let mut finanze = finanze();
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    finanze.imposta_valore(mutuo, 2025, 12, "90.000").unwrap();
    finanze.imposta_valore(mutuo, 2027, 1, "80.000").unwrap();
    finanze.chiudi_voce_patrimoniale(mutuo).unwrap();

    let in_mezzo = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .unwrap();
    let dopo = finanze
        .patrimonio_annuale(2028, 2028, 12, Vista::Mese)
        .unwrap();

    assert_eq!(
        struttura(&in_mezzo),
        vec![
            (Lato::Attivita, vec![]),
            (
                Lato::Passivita,
                vec![("Mutui".into(), vec!["Mutuo casa".into()])]
            ),
        ]
    );
    let tutti_i_mesi: Vec<(u32, &[&str])> = (1..=12).map(|m| (m, &["Mutuo casa"][..])).collect();
    assert_eq!(parziali(&in_mezzo), mancanti(&tutti_i_mesi));
    assert_eq!(
        struttura(&dopo),
        vec![(Lato::Attivita, vec![]), (Lato::Passivita, vec![])]
    );
}

#[test]
fn una_voce_chiusa_senza_valori_non_e_mostrata_e_riaprendola_torna() {
    let mut finanze = finanze();
    let auto = crea_voce(&mut finanze, "Auto", "Veicoli");
    finanze.chiudi_voce_patrimoniale(auto).unwrap();

    let chiusa = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .unwrap();
    assert_eq!(
        struttura(&chiusa),
        vec![(Lato::Attivita, vec![]), (Lato::Passivita, vec![])]
    );

    finanze.riapri_voce_patrimoniale(auto).unwrap();
    let riaperta = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .unwrap();
    assert_eq!(
        struttura(&riaperta),
        vec![
            (
                Lato::Attivita,
                vec![("Veicoli".into(), vec!["Auto".into()])]
            ),
            (Lato::Passivita, vec![]),
        ]
    );
}

#[test]
fn spostare_una_voce_la_mostra_nella_nuova_categoria_con_i_suoi_valori() {
    let mut finanze = finanze();
    let deposito = crea_voce(&mut finanze, "Conto deposito", "Liquidità");
    imposta(&mut finanze, deposito, 1, "500");
    let investimenti = finanze
        .elenca_categorie_patrimoniali()
        .unwrap()
        .into_iter()
        .find(|c| c.nome == "Investimenti")
        .unwrap();

    finanze
        .sposta_voce_patrimoniale(deposito, investimenti.id)
        .unwrap();

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .unwrap();
    let categoria = &patrimonio.lati[0].categorie[0];
    assert_eq!(categoria.nome, "Investimenti");
    assert_eq!(centesimi(&categoria.voci[0].valori), mesi(&[(1, 50_000)]));
    assert_eq!(patrimonio.periodi[0].netto, Some(50_000));
}

#[test]
fn ogni_voce_mostrata_dice_se_ha_valori_in_qualunque_anno() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    crea_voce(&mut finanze, "Contanti", "Liquidità");
    finanze.imposta_valore(fineco, 2024, 5, "10").unwrap();

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .unwrap();

    let voci: Vec<(&str, bool)> = patrimonio.lati[0].categorie[0]
        .voci
        .iter()
        .map(|v| (v.nome.as_str(), v.ha_valori))
        .collect();
    assert_eq!(voci, vec![("Contanti", false), ("Conto Fineco", true)]);
}

// Vista Trimestre

#[test]
fn in_vista_trimestre_ci_sono_quattro_periodi_con_l_ultimo_mese_come_riferimento() {
    let patrimonio = finanze()
        .patrimonio_annuale(2026, 2026, 12, Vista::Trimestre)
        .expect("lettura");

    let periodi: Vec<(u32, Option<u32>)> = patrimonio
        .periodi
        .iter()
        .map(|p| (p.mese, p.trimestre))
        .collect();
    assert_eq!(
        periodi,
        vec![(3, Some(1)), (6, Some(2)), (9, Some(3)), (12, Some(4))]
    );
}

#[test]
fn il_patrimonio_annuale_dice_in_quale_vista_e_letto() {
    let finanze = finanze();

    for vista in [Vista::Mese, Vista::Trimestre] {
        let patrimonio = finanze
            .patrimonio_annuale(2026, 2026, 12, vista)
            .expect("lettura");
        assert_eq!(patrimonio.vista, vista);
    }
}

#[test]
fn in_vista_mese_i_periodi_non_sono_trimestri() {
    let patrimonio = finanze()
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");

    assert!(patrimonio.periodi.iter().all(|p| p.trimestre.is_none()));
}

#[test]
fn una_cella_trimestrale_mostra_il_valore_dell_ultimo_mese_del_trimestre() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let mutuo = crea_voce(&mut finanze, "Mutuo casa", "Mutui");
    imposta(&mut finanze, fineco, 1, "100");
    imposta(&mut finanze, fineco, 3, "1.000");
    imposta(&mut finanze, fineco, 5, "2.000");
    imposta(&mut finanze, fineco, 9, "3.000");
    imposta(&mut finanze, mutuo, 3, "400");
    imposta(&mut finanze, mutuo, 12, "300");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Trimestre)
        .expect("lettura");

    let attivita = &patrimonio.lati[0];
    assert_eq!(
        centesimi(&attivita.categorie[0].voci[0].valori),
        vec![Some(100_000), None, Some(300_000), None],
        "giugno è vuoto anche se maggio ha un Valore"
    );
    assert_eq!(
        centesimi(&attivita.categorie[0].subtotali),
        vec![Some(100_000), None, Some(300_000), None]
    );
    assert_eq!(
        centesimi(&patrimonio.lati[1].totali),
        vec![Some(40_000), None, None, Some(30_000)]
    );
    let netti: Vec<Option<i64>> = patrimonio.periodi.iter().map(|p| p.netto).collect();
    assert_eq!(
        netti,
        vec![Some(60_000), None, Some(300_000), Some(-30_000)]
    );
}

#[test]
fn una_cella_trimestrale_scrive_il_valore_del_mese_di_fine_trimestre() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let trimestre = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Trimestre)
        .expect("lettura");

    imposta(&mut finanze, fineco, trimestre.periodi[1].mese, "1.500");

    let mensile = finanze
        .patrimonio_annuale(2026, 2026, 12, Vista::Mese)
        .expect("lettura");
    assert_eq!(
        centesimi(&mensile.lati[0].categorie[0].voci[0].valori),
        mesi(&[(6, 150_000)])
    );
}

#[test]
fn in_vista_trimestre_il_parziale_e_i_trimestri_futuri_seguono_l_ultimo_mese() {
    let mut finanze = finanze();
    let fineco = crea_voce(&mut finanze, "Conto Fineco", "Liquidità");
    let fondo = crea_voce(&mut finanze, "Fondo pensione", "Previdenza");
    imposta(&mut finanze, fineco, 3, "1.000");
    imposta(&mut finanze, fineco, 6, "1.000");
    imposta(&mut finanze, fineco, 9, "1.000");
    imposta(&mut finanze, fondo, 2, "500");
    imposta(&mut finanze, fondo, 6, "500");

    let patrimonio = finanze
        .patrimonio_annuale(2026, 2026, 11, Vista::Trimestre)
        .expect("lettura");

    let attesi: Vec<(bool, Vec<String>)> = vec![
        (true, vec!["Fondo pensione".to_string()]),
        (false, Vec::new()),
        (true, vec!["Fondo pensione".to_string()]),
        (false, Vec::new()),
    ];
    assert_eq!(parziali(&patrimonio), attesi);
    assert_eq!(
        patrimonio.periodi[3].netto, None,
        "a novembre il quarto trimestre è futuro"
    );
}
