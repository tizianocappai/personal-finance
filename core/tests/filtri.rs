use pf_core::{
    Categoria, CodiceErrore, FiltroCategorie, FiltroConto, FiltroMovimenti, Finanze, Movimento,
    NuovoMovimento, Tipo, TotaliMovimenti,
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

/// Registra un Movimento nella Categoria predefinita indicata, senza Conto.
fn registra(finanze: &mut Finanze, data: &str, nome_categoria: &str, importo: &str) -> Movimento {
    registra_su(finanze, data, nome_categoria, None, importo)
}

/// Registra un Movimento nella Categoria predefinita e nel Conto indicati.
fn registra_su(
    finanze: &mut Finanze,
    data: &str,
    nome_categoria: &str,
    conto_id: Option<i64>,
    importo: &str,
) -> Movimento {
    let categoria = categoria(finanze, nome_categoria);
    finanze
        .crea_movimento(NuovoMovimento {
            data: data.into(),
            tipo: categoria.tipo,
            categoria_id: categoria.id,
            conto_id,
            importo: importo.into(),
            descrizione: None,
        })
        .expect("creazione")
}

fn anno(anno: i32) -> FiltroMovimenti {
    FiltroMovimenti {
        anno,
        mese: None,
        tipo: None,
        categoria_id: None,
        conto: None,
    }
}

fn date(movimenti: &[Movimento]) -> Vec<&str> {
    movimenti.iter().map(|m| m.data.as_str()).collect()
}

fn filtrati(finanze: &Finanze, filtro: &FiltroMovimenti) -> Vec<Movimento> {
    finanze
        .elenca_movimenti_filtrati(filtro)
        .expect("elenco filtrato")
}

#[test]
fn il_filtro_per_anno_tiene_solo_quell_anno_compresi_i_confini() {
    let mut finanze = finanze();
    registra(&mut finanze, "2025-12-31", "Spesa", "1");
    registra(&mut finanze, "2026-01-01", "Spesa", "2");
    registra(&mut finanze, "2026-12-31", "Stipendio", "3");
    registra(&mut finanze, "2027-01-01", "Spesa", "4");

    assert_eq!(
        date(&filtrati(&finanze, &anno(2026))),
        ["2026-12-31", "2026-01-01"]
    );
    assert_eq!(date(&filtrati(&finanze, &anno(2025))), ["2025-12-31"]);
    assert!(filtrati(&finanze, &anno(2024)).is_empty());
}

fn mese(anno_: i32, mese: u32) -> FiltroMovimenti {
    FiltroMovimenti {
        mese: Some(mese),
        ..anno(anno_)
    }
}

#[test]
fn il_filtro_per_mese_include_primo_e_ultimo_giorno() {
    let mut finanze = finanze();
    for data in [
        "2026-01-31",
        "2026-02-01",
        "2026-02-28",
        "2026-03-01",
        "2026-11-30",
        "2026-12-01",
        "2026-12-31",
        "2027-01-01",
    ] {
        registra(&mut finanze, data, "Spesa", "1");
    }

    assert_eq!(
        date(&filtrati(&finanze, &mese(2026, 2))),
        ["2026-02-28", "2026-02-01"]
    );
    assert_eq!(
        date(&filtrati(&finanze, &mese(2026, 12))),
        ["2026-12-31", "2026-12-01"]
    );
    assert_eq!(date(&filtrati(&finanze, &mese(2026, 1))), ["2026-01-31"]);
    assert!(filtrati(&finanze, &mese(2026, 6)).is_empty());
}

#[test]
fn il_filtro_per_mese_comprende_il_29_febbraio() {
    let mut finanze = finanze();
    registra(&mut finanze, "2028-02-29", "Spesa", "1");
    registra(&mut finanze, "2028-03-01", "Spesa", "1");

    assert_eq!(date(&filtrati(&finanze, &mese(2028, 2))), ["2028-02-29"]);
}

#[test]
fn il_filtro_per_tipo_tiene_solo_entrate_o_solo_uscite() {
    let mut finanze = finanze();
    let spesa = registra(&mut finanze, "2026-03-02", "Spesa", "10");
    let stipendio = registra(&mut finanze, "2026-03-01", "Stipendio", "100");
    let casa = registra(&mut finanze, "2026-02-01", "Casa", "50");

    let uscite = FiltroMovimenti {
        tipo: Some(Tipo::Uscita),
        ..anno(2026)
    };
    let entrate = FiltroMovimenti {
        tipo: Some(Tipo::Entrata),
        ..anno(2026)
    };

    assert_eq!(filtrati(&finanze, &uscite), [spesa, casa]);
    assert_eq!(filtrati(&finanze, &entrate), [stipendio]);
}

#[test]
fn il_filtro_per_categoria_tiene_solo_quella_categoria() {
    let mut finanze = finanze();
    let spesa = registra(&mut finanze, "2026-03-02", "Spesa", "10");
    registra(&mut finanze, "2026-03-03", "Casa", "50");
    let altra_spesa = registra(&mut finanze, "2026-01-05", "Spesa", "20");

    let filtro = FiltroMovimenti {
        categoria_id: Some(categoria(&finanze, "Spesa").id),
        ..anno(2026)
    };

    assert_eq!(filtrati(&finanze, &filtro), [spesa, altra_spesa]);
}

#[test]
fn i_filtri_si_combinano() {
    let mut finanze = finanze();
    let cercato = registra(&mut finanze, "2026-03-02", "Spesa", "10");
    registra(&mut finanze, "2026-04-02", "Spesa", "10"); // altro mese
    registra(&mut finanze, "2025-03-02", "Spesa", "10"); // altro anno
    registra(&mut finanze, "2026-03-05", "Casa", "10"); // altra Categoria
    registra(&mut finanze, "2026-03-06", "Stipendio", "10"); // altro Tipo
    let spesa = categoria(&finanze, "Spesa").id;

    let filtro = FiltroMovimenti {
        anno: 2026,
        mese: Some(3),
        tipo: Some(Tipo::Uscita),
        categoria_id: Some(spesa),
        conto: None,
    };
    assert_eq!(filtrati(&finanze, &filtro), [cercato]);

    // Categoria di Uscita con Tipo Entrata: nessun Movimento li rispetta entrambi.
    let incompatibile = FiltroMovimenti {
        tipo: Some(Tipo::Entrata),
        ..filtro
    };
    assert!(filtrati(&finanze, &incompatibile).is_empty());
}

fn totali(finanze: &Finanze, filtro: &FiltroMovimenti) -> TotaliMovimenti {
    finanze.totali_movimenti(filtro).expect("totali")
}

#[test]
fn i_totali_sommano_al_centesimo_entrate_uscite_e_saldo() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-03-01", "Stipendio", "1.850,10");
    registra(&mut finanze, "2026-03-15", "Rimborsi", "0,01");
    registra(&mut finanze, "2026-03-02", "Spesa", "45,90");
    registra(&mut finanze, "2026-03-03", "Casa", "0,10");
    registra(&mut finanze, "2026-03-04", "Bollette", "0,20");
    registra(&mut finanze, "2026-04-01", "Spesa", "999"); // fuori dal mese

    let marzo = totali(&finanze, &mese(2026, 3));

    assert_eq!(marzo.movimenti, 5);
    assert_eq!(marzo.entrate.centesimi(), 185_011);
    assert_eq!(marzo.uscite.centesimi(), 4_620);
    assert_eq!(marzo.saldo, 180_391);
}

#[test]
fn il_saldo_e_negativo_se_le_uscite_superano_le_entrate() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-03-01", "Stipendio", "10");
    registra(&mut finanze, "2026-03-02", "Casa", "800,55");

    let marzo = totali(&finanze, &mese(2026, 3));

    assert_eq!(marzo.saldo, -79_055);
}

#[test]
fn i_totali_seguono_il_filtro_per_tipo_e_categoria() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-03-01", "Stipendio", "2000");
    registra(&mut finanze, "2026-03-02", "Spesa", "30");
    registra(&mut finanze, "2026-05-02", "Spesa", "12,34");
    registra(&mut finanze, "2026-03-03", "Casa", "700");

    let solo_spesa = totali(
        &finanze,
        &FiltroMovimenti {
            categoria_id: Some(categoria(&finanze, "Spesa").id),
            ..anno(2026)
        },
    );
    assert_eq!(solo_spesa.movimenti, 2);
    assert_eq!(solo_spesa.entrate.centesimi(), 0);
    assert_eq!(solo_spesa.uscite.centesimi(), 4_234);
    assert_eq!(solo_spesa.saldo, -4_234);

    let solo_entrate = totali(
        &finanze,
        &FiltroMovimenti {
            tipo: Some(Tipo::Entrata),
            ..anno(2026)
        },
    );
    assert_eq!(solo_entrate.movimenti, 1);
    assert_eq!(solo_entrate.entrate.centesimi(), 200_000);
    assert_eq!(solo_entrate.uscite.centesimi(), 0);
    assert_eq!(solo_entrate.saldo, 200_000);
}

#[test]
fn senza_risultati_i_totali_sono_zero() {
    let mut finanze = finanze();
    registra(&mut finanze, "2026-03-01", "Stipendio", "10");

    let vuoto = totali(&finanze, &mese(2026, 7));

    assert_eq!(vuoto.movimenti, 0);
    assert_eq!(vuoto.entrate.centesimi(), 0);
    assert_eq!(vuoto.uscite.centesimi(), 0);
    assert_eq!(vuoto.saldo, 0);
}

#[test]
fn gli_anni_disponibili_sono_quelli_con_movimenti_piu_l_anno_corrente_e_quello_mostrato() {
    let mut finanze = finanze();
    assert_eq!(finanze.anni_disponibili(2026, 2026).expect("anni"), [2026]);

    registra(&mut finanze, "2024-06-01", "Spesa", "1");
    registra(&mut finanze, "2026-01-01", "Spesa", "1");
    registra(&mut finanze, "2026-12-31", "Stipendio", "1");
    registra(&mut finanze, "2025-02-03", "Casa", "1");

    assert_eq!(
        finanze.anni_disponibili(2026, 2026).expect("anni"),
        [2026, 2025, 2024]
    );
    assert_eq!(
        finanze.anni_disponibili(2027, 2026).expect("anni"),
        [2027, 2026, 2025, 2024]
    );
    assert_eq!(
        finanze.anni_disponibili(2026, 2020).expect("anni"),
        [2026, 2025, 2024, 2020]
    );
}

#[test]
fn un_mese_fuori_da_1_12_e_un_errore() {
    let finanze = finanze();
    for mese in [0, 13] {
        let filtro = FiltroMovimenti {
            mese: Some(mese),
            ..anno(2026)
        };

        let errore = finanze.elenca_movimenti_filtrati(&filtro).unwrap_err();
        assert_eq!(errore.codice(), CodiceErrore::MeseNonValido);
        assert_eq!(errore.to_string(), "Il mese va da 1 a 12.");
        let errore = finanze.totali_movimenti(&filtro).unwrap_err();
        assert_eq!(errore.codice(), CodiceErrore::MeseNonValido);
    }
}

fn conto(finanze: &mut Finanze, nome: &str) -> i64 {
    finanze.crea_conto(nome).expect("creazione conto").id
}

#[test]
fn il_filtro_per_conto_tiene_solo_i_movimenti_di_quel_conto() {
    let mut finanze = finanze();
    let corrente = conto(&mut finanze, "Conto corrente");
    let contanti = conto(&mut finanze, "Contanti");
    let stipendio = registra_su(
        &mut finanze,
        "2026-03-01",
        "Stipendio",
        Some(corrente),
        "100",
    );
    registra_su(&mut finanze, "2026-03-02", "Spesa", Some(contanti), "10");
    registra(&mut finanze, "2026-03-03", "Spesa", "20");
    let spesa = registra_su(&mut finanze, "2026-02-01", "Spesa", Some(corrente), "30");

    let filtro = FiltroMovimenti {
        conto: Some(FiltroConto::Conto { id: corrente }),
        ..anno(2026)
    };

    assert_eq!(filtrati(&finanze, &filtro), [stipendio, spesa]);
}

#[test]
fn il_filtro_senza_conto_tiene_solo_i_movimenti_senza_conto() {
    let mut finanze = finanze();
    let corrente = conto(&mut finanze, "Conto corrente");
    registra_su(
        &mut finanze,
        "2026-03-01",
        "Stipendio",
        Some(corrente),
        "100",
    );
    let spesa = registra(&mut finanze, "2026-03-02", "Spesa", "10");
    let rimborso = registra(&mut finanze, "2026-01-05", "Rimborsi", "5");

    let filtro = FiltroMovimenti {
        conto: Some(FiltroConto::SenzaConto),
        ..anno(2026)
    };

    assert_eq!(filtrati(&finanze, &filtro), [spesa, rimborso]);
}

#[test]
fn il_filtro_per_conto_si_combina_con_tipo_e_categoria() {
    let mut finanze = finanze();
    let corrente = conto(&mut finanze, "Conto corrente");
    let cercato = registra_su(&mut finanze, "2026-03-02", "Spesa", Some(corrente), "10");
    registra_su(&mut finanze, "2026-03-03", "Casa", Some(corrente), "50"); // altra Categoria
    registra_su(
        &mut finanze,
        "2026-03-04",
        "Stipendio",
        Some(corrente),
        "100",
    ); // altro Tipo
    registra(&mut finanze, "2026-03-05", "Spesa", "20"); // senza Conto
    let senza = registra(&mut finanze, "2026-03-06", "Stipendio", "7");
    let spesa = categoria(&finanze, "Spesa").id;

    let per_conto = FiltroMovimenti {
        tipo: Some(Tipo::Uscita),
        categoria_id: Some(spesa),
        conto: Some(FiltroConto::Conto { id: corrente }),
        ..anno(2026)
    };
    assert_eq!(filtrati(&finanze, &per_conto), [cercato]);

    let entrate_senza_conto = FiltroMovimenti {
        tipo: Some(Tipo::Entrata),
        conto: Some(FiltroConto::SenzaConto),
        ..anno(2026)
    };
    assert_eq!(filtrati(&finanze, &entrate_senza_conto), [senza]);
}

#[test]
fn i_totali_seguono_il_filtro_per_conto_e_senza_conto() {
    let mut finanze = finanze();
    let corrente = conto(&mut finanze, "Conto corrente");
    registra_su(
        &mut finanze,
        "2026-03-01",
        "Stipendio",
        Some(corrente),
        "2000",
    );
    registra_su(&mut finanze, "2026-03-02", "Spesa", Some(corrente), "30,50");
    registra_su(&mut finanze, "2026-03-03", "Casa", Some(corrente), "700");
    registra(&mut finanze, "2026-03-04", "Spesa", "12,34");
    registra(&mut finanze, "2026-03-05", "Rimborsi", "5");

    let del_conto = totali(
        &finanze,
        &FiltroMovimenti {
            conto: Some(FiltroConto::Conto { id: corrente }),
            ..anno(2026)
        },
    );
    assert_eq!(del_conto.movimenti, 3);
    assert_eq!(del_conto.entrate.centesimi(), 200_000);
    assert_eq!(del_conto.uscite.centesimi(), 73_050);
    assert_eq!(del_conto.saldo, 126_950);

    let senza_conto = totali(
        &finanze,
        &FiltroMovimenti {
            conto: Some(FiltroConto::SenzaConto),
            ..anno(2026)
        },
    );
    assert_eq!(senza_conto.movimenti, 2);
    assert_eq!(senza_conto.entrate.centesimi(), 500);
    assert_eq!(senza_conto.uscite.centesimi(), 1_234);
    assert_eq!(senza_conto.saldo, -734);

    let uscite_spesa_del_conto = totali(
        &finanze,
        &FiltroMovimenti {
            tipo: Some(Tipo::Uscita),
            categoria_id: Some(categoria(&finanze, "Spesa").id),
            conto: Some(FiltroConto::Conto { id: corrente }),
            ..anno(2026)
        },
    );
    assert_eq!(uscite_spesa_del_conto.movimenti, 1);
    assert_eq!(uscite_spesa_del_conto.uscite.centesimi(), 3_050);
    assert_eq!(uscite_spesa_del_conto.saldo, -3_050);
}
