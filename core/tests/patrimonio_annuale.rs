use pf_core::{Finanze, Lato, PatrimonioAnnuale};

fn finanze() -> Finanze {
    Finanze::in_memoria().expect("apertura in memoria")
}

/// Crea una Voce nella Categoria patrimoniale (predefinita o creata nel test) indicata.
fn crea_voce(finanze: &mut Finanze, nome: &str, nome_categoria: &str) {
    let categoria = finanze
        .elenca_categorie_patrimoniali()
        .expect("elenco")
        .into_iter()
        .find(|c| c.nome == nome_categoria)
        .expect("categoria patrimoniale presente");
    finanze
        .crea_voce_patrimoniale(nome, categoria.id)
        .expect("creazione voce");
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
    let patrimonio = finanze().patrimonio_annuale(2026).expect("lettura");

    assert_eq!(patrimonio.anno, 2026);
    let mesi: Vec<u32> = patrimonio.periodi.iter().map(|p| p.mese).collect();
    assert_eq!(mesi, (1..=12).collect::<Vec<_>>());
}

#[test]
fn senza_voci_ci_sono_entrambi_i_lati_senza_categorie_patrimoniali() {
    let patrimonio = finanze().patrimonio_annuale(2026).expect("lettura");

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

    let patrimonio = finanze.patrimonio_annuale(2026).expect("lettura");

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

    let patrimonio = finanze.patrimonio_annuale(2026).expect("lettura");

    let categoria = &patrimonio.lati[0].categorie[0];
    assert_eq!(categoria.id, liquidita.id);
    assert!(!categoria.archiviata);
    let voce = &categoria.voci[0];
    assert_eq!(voce.id, creata.id);
    assert!(!voce.chiusa);
}

// Anni disponibili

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
