use pf_core::{
    Categoria, Conto, Estremo, FiltroCategorie, Finanze, NuovoMovimento, RiepilogoAnnuale,
    Statistica, Tipo, VoceCategoria, VoceConto,
};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

fn categoria(finanze: &Finanze, nome: &str) -> Categoria {
    finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco categorie")
        .into_iter()
        .find(|c| c.nome == nome)
        .expect("categoria predefinita")
}

/// Registra un Movimento nella Categoria indicata (predefinita o creata nel test).
fn registra(finanze: &mut Finanze, data: &str, nome_categoria: &str, importo: &str) {
    registra_su(finanze, data, nome_categoria, None, importo);
}

/// Registra un Movimento nella Categoria e nel Conto indicati.
fn registra_su(
    finanze: &mut Finanze,
    data: &str,
    nome_categoria: &str,
    conto: Option<&Conto>,
    importo: &str,
) {
    let categoria = categoria(finanze, nome_categoria);
    finanze
        .crea_movimento(NuovoMovimento {
            data: data.into(),
            tipo: categoria.tipo,
            categoria_id: categoria.id,
            conto_id: conto.map(|c| c.id),
            importo: importo.into(),
            descrizione: None,
        })
        .expect("creazione");
}

/// Il Riepilogo di `anno` letto a gennaio dell'anno dopo: tutti i mesi chiusi.
fn riepilogo(finanze: &Finanze, anno: i32) -> RiepilogoAnnuale {
    riepilogo_al(finanze, anno, anno + 1, 1)
}

/// Il Riepilogo di `anno` letto nel mese corrente indicato.
fn riepilogo_al(
    finanze: &Finanze,
    anno: i32,
    anno_corrente: i32,
    mese_corrente: u32,
) -> RiepilogoAnnuale {
    finanze
        .riepilogo_annuale(anno, anno_corrente, mese_corrente)
        .expect("riepilogo")
}

/// `(nome Categoria, centesimi, quota %)` di una ripartizione, nell'ordine dato.
fn voci(finanze: &Finanze, voci: &[VoceCategoria]) -> Vec<(String, i64, u32)> {
    let categorie = finanze
        .elenca_categorie(&FiltroCategorie::default())
        .expect("elenco categorie");
    voci.iter()
        .map(|v| {
            let nome = categorie
                .iter()
                .find(|c| c.id == v.categoria_id)
                .expect("categoria della voce")
                .nome
                .clone();
            (nome, v.importo.centesimi(), v.quota)
        })
        .collect()
}

#[test]
fn un_anno_senza_movimenti_ha_dodici_mesi_vuoti_e_totali_a_zero() {
    let finanze = finanze();

    let r = riepilogo(&finanze, 2026);

    assert_eq!(r.anno, 2026);
    assert_eq!(
        r.mesi.iter().map(|m| m.mese).collect::<Vec<_>>(),
        (1..=12).collect::<Vec<_>>()
    );
    for mese in &r.mesi {
        assert_eq!(mese.movimenti, 0);
        assert_eq!(mese.entrate.centesimi(), 0);
        assert_eq!(mese.uscite.centesimi(), 0);
        assert_eq!(mese.saldo, 0);
        assert_eq!(mese.progressivo, 0);
        assert!(mese.categorie.is_empty());
    }
    assert_eq!(r.totale.movimenti, 0);
    assert_eq!(r.totale.saldo, 0);
    assert!(r.totale.categorie.is_empty());
}

#[test]
fn ogni_mese_ha_entrate_uscite_saldo_e_conteggio_dei_suoi_movimenti() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-03-27", "Stipendio", "2.000");
    registra(&mut finanze, "2026-03-02", "Spesa", "45,50");
    registra(&mut finanze, "2026-03-15", "Spesa", "4,50");
    registra(&mut finanze, "2026-05-01", "Casa", "800");

    let r = riepilogo(&finanze, 2026);

    let marzo = &r.mesi[2];
    assert_eq!(marzo.movimenti, 3);
    assert_eq!(marzo.entrate.centesimi(), 200_000);
    assert_eq!(marzo.uscite.centesimi(), 5_000);
    assert_eq!(marzo.saldo, 195_000);
    let maggio = &r.mesi[4];
    assert_eq!(maggio.movimenti, 1);
    assert_eq!(maggio.entrate.centesimi(), 0);
    assert_eq!(maggio.uscite.centesimi(), 80_000);
    assert_eq!(maggio.saldo, -80_000);
    assert_eq!(r.mesi[3].movimenti, 0, "aprile resta vuoto");
}

#[test]
fn il_progressivo_accumula_i_saldi_e_resta_fermo_nei_mesi_vuoti() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Stipendio", "1000");
    registra(&mut finanze, "2026-02-10", "Spesa", "300");
    registra(&mut finanze, "2026-04-10", "Casa", "900");

    let r = riepilogo(&finanze, 2026);

    let progressivi: Vec<i64> = r.mesi.iter().map(|m| m.progressivo).collect();
    assert_eq!(
        progressivi,
        [
            100_000, 70_000, 70_000, -20_000, -20_000, -20_000, -20_000, -20_000, -20_000, -20_000,
            -20_000, -20_000
        ]
    );
}

#[test]
fn i_confini_d_anno_contano_31_12_e_1_1_nel_proprio_anno() {
    let mut finanze = finanze();
    registra(&mut finanze, "2025-12-31", "Spesa", "1");
    registra(&mut finanze, "2026-01-01", "Spesa", "2");
    registra(&mut finanze, "2026-12-31", "Stipendio", "3");
    registra(&mut finanze, "2027-01-01", "Spesa", "4");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(r.mesi[0].movimenti, 1);
    assert_eq!(r.mesi[0].uscite.centesimi(), 200);
    assert_eq!(r.mesi[11].movimenti, 1);
    assert_eq!(r.mesi[11].entrate.centesimi(), 300);
    assert_eq!(r.totale.movimenti, 2);
    assert_eq!(r.totale.entrate.centesimi(), 300);
    assert_eq!(r.totale.uscite.centesimi(), 200);
    assert_eq!(r.totale.saldo, 100);

    let precedente = riepilogo(&finanze, 2025);
    assert_eq!(precedente.totale.movimenti, 1);
    assert_eq!(precedente.mesi[11].uscite.centesimi(), 100);
}

#[test]
fn il_totale_dell_anno_somma_tutti_i_mesi() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-27", "Stipendio", "2000");
    registra(&mut finanze, "2026-02-27", "Stipendio", "2000");
    registra(&mut finanze, "2026-02-03", "Casa", "850");
    registra(&mut finanze, "2026-11-20", "Svago", "0,10");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(r.totale.movimenti, 4);
    assert_eq!(r.totale.entrate.centesimi(), 400_000);
    assert_eq!(r.totale.uscite.centesimi(), 85_010);
    assert_eq!(r.totale.saldo, 314_990);
    assert_eq!(r.mesi[11].progressivo, r.totale.saldo);
}

#[test]
fn la_ripartizione_del_mese_ha_solo_le_categorie_con_movimenti_prima_le_entrate_poi_per_importo() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-03-27", "Stipendio", "2000");
    registra(&mut finanze, "2026-03-14", "Rimborsi", "129,90");
    registra(&mut finanze, "2026-03-01", "Casa", "850");
    registra(&mut finanze, "2026-03-05", "Spesa", "100");
    registra(&mut finanze, "2026-03-20", "Spesa", "50");
    registra(&mut finanze, "2026-03-09", "Trasporti", "39");
    registra(&mut finanze, "2026-04-02", "Svago", "20");

    let r = riepilogo(&finanze, 2026);

    // quote: 2000/2129,90 = 93,9% → 94; 129,90/2129,90 = 6,1% → 6;
    // 850/1039 = 81,8% → 82; 150/1039 = 14,4% → 14; 39/1039 = 3,75% → 4
    assert_eq!(
        voci(&finanze, &r.mesi[2].categorie),
        [
            ("Stipendio".into(), 200_000, 94),
            ("Rimborsi".into(), 12_990, 6),
            ("Casa".into(), 85_000, 82),
            ("Spesa".into(), 15_000, 14),
            ("Trasporti".into(), 3_900, 4),
        ]
    );
    let tipi: Vec<Tipo> = r.mesi[2].categorie.iter().map(|v| v.tipo).collect();
    assert_eq!(
        tipi,
        [
            Tipo::Entrata,
            Tipo::Entrata,
            Tipo::Uscita,
            Tipo::Uscita,
            Tipo::Uscita
        ]
    );
    assert_eq!(
        voci(&finanze, &r.mesi[3].categorie),
        [("Svago".into(), 2_000, 100)]
    );
    assert!(r.mesi[4].categorie.is_empty());
}

#[test]
fn ogni_uscita_ha_anche_la_quota_sulle_entrate_del_periodo() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-03-27", "Stipendio", "2000");
    registra(&mut finanze, "2026-03-01", "Casa", "850");
    registra(&mut finanze, "2026-03-09", "Trasporti", "39");
    registra(&mut finanze, "2026-04-02", "Svago", "20");
    registra(&mut finanze, "2026-05-27", "Stipendio", "100");
    registra(&mut finanze, "2026-05-02", "Casa", "250");

    let r = riepilogo(&finanze, 2026);

    let quote = |voci: &[VoceCategoria]| -> Vec<Option<u32>> {
        voci.iter().map(|v| v.quota_entrate).collect()
    };
    // Entrate: nessuna quota sulle entrate (coinciderebbe con `quota`).
    // 850/2000 = 42,5% → 43; 39/2000 = 1,95% → 2.
    assert_eq!(quote(&r.mesi[2].categorie), [None, Some(43), Some(2)]);
    // Senza Entrate nel periodo la quota non c'è.
    assert_eq!(quote(&r.mesi[3].categorie), [None]);
    // Uscite oltre le Entrate: la quota supera 100.
    assert_eq!(quote(&r.mesi[4].categorie), [None, Some(250)]);
    // Anno: Casa 1100/2100 = 52,4% → 52; Trasporti 39/2100 = 1,86% → 2;
    // Svago 20/2100 = 0,95% → 1.
    assert_eq!(
        quote(&r.totale.categorie),
        [None, Some(52), Some(2), Some(1)]
    );
}

#[test]
fn a_parita_di_importo_le_categorie_seguono_il_nome() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-06-01", "Trasporti", "10");
    registra(&mut finanze, "2026-06-01", "Bollette", "10");
    registra(&mut finanze, "2026-06-01", "Salute", "10");

    let r = riepilogo(&finanze, 2026);

    let nomi: Vec<String> = voci(&finanze, &r.mesi[5].categorie)
        .into_iter()
        .map(|(nome, _, _)| nome)
        .collect();
    assert_eq!(nomi, ["Bollette", "Salute", "Trasporti"]);
}

#[test]
fn la_ripartizione_dell_anno_somma_ogni_categoria_su_tutti_i_mesi() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Spesa", "30");
    registra(&mut finanze, "2026-02-10", "Spesa", "30");
    registra(&mut finanze, "2026-02-01", "Casa", "40");
    registra(&mut finanze, "2026-07-27", "Stipendio", "1000");
    registra(&mut finanze, "2025-07-27", "Rimborsi", "5");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        voci(&finanze, &r.totale.categorie),
        [
            ("Stipendio".into(), 100_000, 100),
            ("Spesa".into(), 6_000, 60),
            ("Casa".into(), 4_000, 40),
        ]
    );
}

#[test]
fn una_categoria_rinominata_compare_una_volta_sola() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-02-01", "Svago", "10");
    let svago = categoria(&finanze, "Svago");
    finanze
        .rinomina_categoria(svago.id, "Tempo libero")
        .expect("rinomina");
    registra(&mut finanze, "2026-02-02", "Tempo libero", "5");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        voci(&finanze, &r.mesi[1].categorie),
        [("Tempo libero".into(), 1_500, 100)]
    );
}

#[test]
fn le_categorie_archiviate_compaiono_solo_se_hanno_movimenti_nel_periodo() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-02-05", "Svago", "45");
    registra(&mut finanze, "2026-02-06", "Spesa", "15");
    let svago = categoria(&finanze, "Svago");
    let salute = categoria(&finanze, "Salute");
    finanze
        .archivia_categoria(svago.id)
        .expect("archivia Svago");
    finanze
        .archivia_categoria(salute.id)
        .expect("archivia Salute");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        voci(&finanze, &r.mesi[1].categorie),
        [("Svago".into(), 4_500, 75), ("Spesa".into(), 1_500, 25)]
    );
    assert_eq!(
        voci(&finanze, &r.totale.categorie),
        [("Svago".into(), 4_500, 75), ("Spesa".into(), 1_500, 25)],
        "Salute, archiviata senza Movimenti, esclusa"
    );
}

#[test]
fn gli_anni_disponibili_sono_quelli_con_movimenti_dal_piu_recente() {
    let mut finanze = finanze();
    assert_eq!(finanze.anni_disponibili(2025, 2025).unwrap(), [2025]);
    registra(&mut finanze, "2024-05-01", "Spesa", "1");
    registra(&mut finanze, "2026-01-01", "Spesa", "1");
    registra(&mut finanze, "2026-12-31", "Spesa", "1");

    assert_eq!(
        finanze.anni_disponibili(2025, 2025).unwrap(),
        [2026, 2025, 2024]
    );
}

// --- Ripartizione per Conto ---

fn conto(finanze: &mut Finanze, nome: &str) -> Conto {
    finanze.crea_conto(nome).expect("creazione conto")
}

/// `(nome del Conto o «Senza conto», entrate, uscite, saldo)` in centesimi,
/// nell'ordine della ripartizione.
fn per_conto(finanze: &Finanze, voci: &[VoceConto]) -> Vec<(String, i64, i64, i64)> {
    let conti = finanze.elenca_conti().expect("elenco conti");
    voci.iter()
        .map(|v| {
            let nome = match v.conto_id {
                Some(id) => conti
                    .iter()
                    .find(|c| c.id == id)
                    .expect("conto della voce")
                    .nome
                    .clone(),
                None => "Senza conto".into(),
            };
            (nome, v.entrate.centesimi(), v.uscite.centesimi(), v.saldo)
        })
        .collect()
}

#[test]
fn la_ripartizione_per_conto_somma_entrate_uscite_e_saldo_dell_anno() {
    let mut finanze = finanze();
    let corrente = conto(&mut finanze, "Conto corrente");
    registra_su(
        &mut finanze,
        "2026-01-27",
        "Stipendio",
        Some(&corrente),
        "2000",
    );
    registra_su(
        &mut finanze,
        "2026-03-10",
        "Spesa",
        Some(&corrente),
        "150,50",
    );
    registra_su(
        &mut finanze,
        "2026-12-31",
        "Svago",
        Some(&corrente),
        "49,50",
    );
    registra_su(&mut finanze, "2025-12-31", "Spesa", Some(&corrente), "999");
    registra_su(&mut finanze, "2027-01-01", "Spesa", Some(&corrente), "999");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        per_conto(&finanze, &r.conti),
        [("Conto corrente".into(), 200_000, 20_000, 180_000)]
    );
}

#[test]
fn i_movimenti_senza_conto_hanno_una_voce_propria_in_fondo() {
    let mut finanze = finanze();
    let contanti = conto(&mut finanze, "Contanti");
    registra(&mut finanze, "2026-02-01", "Spesa", "500");
    registra(&mut finanze, "2026-02-02", "Stipendio", "100");
    registra_su(&mut finanze, "2026-02-03", "Svago", Some(&contanti), "20");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        per_conto(&finanze, &r.conti),
        [
            ("Contanti".into(), 0, 2_000, -2_000),
            ("Senza conto".into(), 10_000, 50_000, -40_000),
        ],
        "«Senza conto» ultima anche con più Uscite"
    );
}

#[test]
fn senza_movimenti_senza_conto_non_c_e_la_voce_senza_conto() {
    let mut finanze = finanze();
    let contanti = conto(&mut finanze, "Contanti");
    registra_su(&mut finanze, "2026-02-03", "Svago", Some(&contanti), "20");
    registra(&mut finanze, "2025-02-01", "Spesa", "500");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        per_conto(&finanze, &r.conti),
        [("Contanti".into(), 0, 2_000, -2_000)]
    );
}

#[test]
fn i_conti_seguono_le_uscite_decrescenti_e_poi_il_nome() {
    let mut finanze = finanze();
    let carta = conto(&mut finanze, "carta");
    let banca = conto(&mut finanze, "Banca");
    let contanti = conto(&mut finanze, "Contanti");
    registra_su(&mut finanze, "2026-04-01", "Spesa", Some(&contanti), "30");
    registra_su(&mut finanze, "2026-04-02", "Spesa", Some(&carta), "30");
    registra_su(
        &mut finanze,
        "2026-04-03",
        "Stipendio",
        Some(&banca),
        "3000",
    );
    registra_su(&mut finanze, "2026-04-04", "Spesa", Some(&banca), "10");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        per_conto(&finanze, &r.conti),
        [
            ("carta".into(), 0, 3_000, -3_000),
            ("Contanti".into(), 0, 3_000, -3_000),
            ("Banca".into(), 300_000, 1_000, 299_000),
        ],
        "a parità di Uscite il nome, senza distinguere le maiuscole"
    );
}

#[test]
fn i_conti_senza_movimenti_nell_anno_non_compaiono() {
    let mut finanze = finanze();
    let vecchio = conto(&mut finanze, "Vecchio conto");
    conto(&mut finanze, "Mai usato");
    registra_su(&mut finanze, "2025-06-01", "Spesa", Some(&vecchio), "10");

    let r = riepilogo(&finanze, 2026);

    assert!(r.conti.is_empty());
}

#[test]
fn i_conti_archiviati_compaiono_se_hanno_movimenti_nell_anno() {
    let mut finanze = finanze();
    let carta = conto(&mut finanze, "Carta");
    let vecchia = conto(&mut finanze, "Vecchia carta");
    registra_su(&mut finanze, "2026-05-01", "Spesa", Some(&carta), "10");
    finanze.archivia_conto(carta.id).expect("archivia Carta");
    finanze
        .archivia_conto(vecchia.id)
        .expect("archivia Vecchia carta");

    let r = riepilogo(&finanze, 2026);

    assert_eq!(
        per_conto(&finanze, &r.conti),
        [("Carta".into(), 0, 1_000, -1_000)],
        "Vecchia carta, archiviata senza Movimenti, esclusa"
    );
}

// Statistiche mensili

fn estremo(importo: i64, mese: u32) -> Estremo {
    Estremo { importo, mese }
}

#[test]
fn in_un_anno_passato_le_statistiche_mensili_considerano_tutti_e_12_i_mesi() {
    let mut finanze = finanze();
    registra(&mut finanze, "2025-01-27", "Stipendio", "1.000");
    registra(&mut finanze, "2025-03-27", "Stipendio", "3.000");

    let statistiche = riepilogo_al(&finanze, 2025, 2026, 5)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.mesi_chiusi, 12);
    assert_eq!(
        statistiche.entrate,
        Statistica {
            media: 33_333,
            mediana: 0,
            massimo: estremo(300_000, 3),
            minimo: estremo(0, 2),
        },
        "a parità di minimo, il primo mese (febbraio)"
    );
}

#[test]
fn nell_anno_corrente_le_statistiche_mensili_escludono_il_mese_in_corso_e_i_futuri() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-27", "Stipendio", "1.000");
    registra(&mut finanze, "2026-02-27", "Stipendio", "2.000");
    registra(&mut finanze, "2026-03-27", "Stipendio", "3.000");
    // Aprile è il mese in corso, dicembre è futuro: non contano.
    registra(&mut finanze, "2026-04-02", "Stipendio", "10");
    registra(&mut finanze, "2026-12-01", "Stipendio", "50.000");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 4)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.mesi_chiusi, 3);
    assert_eq!(
        statistiche.entrate,
        Statistica {
            media: 200_000,
            mediana: 200_000,
            massimo: estremo(300_000, 3),
            minimo: estremo(100_000, 1),
        }
    );
}

#[test]
fn senza_mesi_chiusi_non_ci_sono_statistiche_mensili() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Stipendio", "1.000");

    assert_eq!(
        riepilogo_al(&finanze, 2026, 2026, 1).statistiche,
        None,
        "gennaio dell'anno in corso"
    );
    assert_eq!(
        riepilogo_al(&finanze, 2027, 2026, 6).statistiche,
        None,
        "anno futuro"
    );
}

#[test]
fn un_mese_chiuso_senza_movimenti_conta_come_zero() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Spesa", "300");
    registra(&mut finanze, "2026-03-10", "Spesa", "600");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 4)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.uscite.media, 30_000);
    assert_eq!(statistiche.uscite.mediana, 30_000);
    assert_eq!(statistiche.uscite.minimo, estremo(0, 2));
}

#[test]
fn con_un_numero_pari_di_mesi_la_mediana_e_la_media_dei_due_centrali() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Spesa", "100");
    registra(&mut finanze, "2026-02-10", "Spesa", "400");
    registra(&mut finanze, "2026-03-10", "Spesa", "200");
    registra(&mut finanze, "2026-04-10", "Spesa", "1.000");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 5)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.uscite.mediana, 30_000, "(200 + 400) / 2");
}

#[test]
fn media_e_mediana_arrotondano_la_meta_del_centesimo_lontano_da_zero() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Spesa", "0,01");
    registra(&mut finanze, "2026-02-10", "Spesa", "0,02");
    registra(&mut finanze, "2026-02-10", "Stipendio", "0,04");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 3)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.uscite.media, 2, "1,5 centesimi");
    assert_eq!(statistiche.uscite.mediana, 2, "1,5 centesimi");
    // Saldi: gennaio −1, febbraio +2 → media +0,5 → +1.
    assert_eq!(statistiche.saldo.media, 1);
}

#[test]
fn la_media_negativa_a_meta_centesimo_si_arrotonda_lontano_da_zero() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Spesa", "0,03");
    registra(&mut finanze, "2026-02-10", "Stipendio", "0,02");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 3)
        .statistiche
        .expect("statistiche presenti");

    // Saldi: −3 e +2 → media −0,5 → −1.
    assert_eq!(statistiche.saldo.media, -1);
    assert_eq!(statistiche.saldo.mediana, -1);
}

#[test]
fn a_parita_di_massimo_vale_il_primo_mese() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-02-10", "Stipendio", "500");
    registra(&mut finanze, "2026-05-10", "Stipendio", "500");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 7)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.entrate.massimo, estremo(50_000, 2));
    assert_eq!(statistiche.entrate.minimo, estremo(0, 1));
}

#[test]
fn il_saldo_minimo_puo_essere_negativo() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-01-10", "Stipendio", "2.000");
    registra(&mut finanze, "2026-02-10", "Casa", "900");
    registra(&mut finanze, "2026-02-20", "Stipendio", "100");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 3)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.saldo.massimo, estremo(200_000, 1));
    assert_eq!(statistiche.saldo.minimo, estremo(-80_000, 2));
}

#[test]
fn le_statistiche_mensili_contano_categorie_e_conti_archiviati() {
    let mut finanze = finanze();
    let carta = conto(&mut finanze, "Carta");
    registra_su(&mut finanze, "2026-01-10", "Svago", Some(&carta), "200");
    let svago = categoria(&finanze, "Svago");
    finanze
        .archivia_categoria(svago.id)
        .expect("archivia Svago");
    finanze.archivia_conto(carta.id).expect("archivia Carta");

    let statistiche = riepilogo_al(&finanze, 2026, 2026, 2)
        .statistiche
        .expect("statistiche presenti");

    assert_eq!(statistiche.uscite.massimo, estremo(20_000, 1));
}
