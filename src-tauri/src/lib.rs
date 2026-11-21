//! Shell Tauri. Nessuna logica di dominio: ogni comando deserializza l'input,
//! chiama la facciata `pf_core::Finanze` e restituisce il risultato o l'errore
//! (serializzato come `ErroreApp`).

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use pf_core::{
    AndamentoPatrimonio, Categoria, CategoriaPatrimoniale, Conto, Errore, FiltroCategorie,
    FiltroMovimenti, Finanze, Importo, Lato, Movimento, NuovoMovimento, PatrimonioAnnuale,
    RiepilogoAnnuale, Tipo, TotaliMovimenti, Vista, VocePatrimoniale,
};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, State, Wry};

const FILE_DATI: &str = "finanze.sqlite";

// Voci del menu nativo: ognuna emette verso il frontend l'evento con lo stesso
// nome, che avvia lo stesso flusso del menu «⋯». Stessi nomi del tipo
// `EventoMenu` in `src/lib/menuNativo.ts`.
const MENU_ESPORTA_BACKUP: &str = "menu-esporta-backup";
const MENU_IMPORTA_BACKUP: &str = "menu-importa-backup";
const MENU_IMPOSTAZIONI: &str = "menu-impostazioni";
const VOCI_MENU: [&str; 3] = [MENU_ESPORTA_BACKUP, MENU_IMPORTA_BACKUP, MENU_IMPOSTAZIONI];

/// Menu di default di Tauri (su macOS tiene Modifica › Copia/Incolla e le
/// scorciatoie) con «Esporta backup…» e «Importa backup…» in cima al menu File
/// e «Impostazioni…» (⌘,).
fn menu_nativo(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::default(app)?;
    let impostazioni = MenuItem::with_id(
        app,
        MENU_IMPOSTAZIONI,
        "Impostazioni…",
        true,
        Some("CmdOrCtrl+,"),
    )?;
    let esporta = MenuItem::with_id(
        app,
        MENU_ESPORTA_BACKUP,
        "Esporta backup…",
        true,
        None::<&str>,
    )?;
    let importa = MenuItem::with_id(
        app,
        MENU_IMPORTA_BACKUP,
        "Importa backup…",
        true,
        None::<&str>,
    )?;

    let file = menu
        .items()?
        .into_iter()
        .filter_map(|voce| voce.as_submenu().cloned())
        .find(|sottomenu| sottomenu.text().is_ok_and(|testo| testo == "File"));
    match file {
        // Un separatore divide le voci di Backup da quelle già presenti.
        Some(file) => {
            file.prepend_items(&[&esporta, &importa, &PredefinedMenuItem::separator(app)?])?
        }
        // Linux: il menu di default non ha File; lo si crea con le sole voci
        // di Backup, quindi senza separatore.
        None => menu.prepend(&Submenu::with_items(
            app,
            "File",
            true,
            &[&esporta, &importa],
        )?)?,
    }
    aggiungi_impostazioni(app, &menu, &impostazioni)?;
    Ok(menu)
}

/// macOS: «Impostazioni…» nel menu dell'app, dopo «Informazioni su…», come
/// vuole la convenzione del sistema.
#[cfg(target_os = "macos")]
fn aggiungi_impostazioni(
    app: &AppHandle,
    menu: &Menu<Wry>,
    impostazioni: &MenuItem<Wry>,
) -> tauri::Result<()> {
    match menu
        .items()?
        .first()
        .and_then(|voce| voce.as_submenu().cloned())
    {
        // Dopo «Informazioni su…» e il suo separatore; un nuovo separatore la
        // divide da «Servizi».
        Some(menu_app) => {
            menu_app.insert_items(&[impostazioni, &PredefinedMenuItem::separator(app)?], 2)
        }
        None => menu.prepend(impostazioni),
    }
}

/// Altre piattaforme: «Impostazioni…» nel menu File, dopo le voci di Backup.
#[cfg(not(target_os = "macos"))]
fn aggiungi_impostazioni(
    _app: &AppHandle,
    menu: &Menu<Wry>,
    impostazioni: &MenuItem<Wry>,
) -> tauri::Result<()> {
    match menu
        .items()?
        .into_iter()
        .filter_map(|voce| voce.as_submenu().cloned())
        .find(|sottomenu| sottomenu.text().is_ok_and(|testo| testo == "File"))
    {
        Some(file) => file.insert(impostazioni, 2),
        None => menu.append(impostazioni),
    }
}

/// Inoltra al frontend i click sulle voci aggiunte al menu nativo.
fn inoltra_voce_menu(app: &AppHandle, id: &str) {
    if VOCI_MENU.contains(&id) {
        // L'emit fallisce solo se la finestra non c'è più: nulla da avviare.
        let _ = app.emit(id, ());
    }
}

struct Stato(Mutex<Finanze>);

impl Stato {
    fn finanze(&self) -> MutexGuard<'_, Finanze> {
        // Un panic durante un comando non lascia dati a metà (le scritture sono
        // transazionali), quindi si può riusare la connessione.
        self.0
            .lock()
            .unwrap_or_else(|avvelenato| avvelenato.into_inner())
    }
}

#[tauri::command]
fn elenca_categorie(
    stato: State<'_, Stato>,
    filtro: FiltroCategorie,
) -> Result<Vec<Categoria>, Errore> {
    stato.finanze().elenca_categorie(&filtro)
}

#[tauri::command]
fn crea_categoria(stato: State<'_, Stato>, nome: String, tipo: Tipo) -> Result<Categoria, Errore> {
    stato.finanze().crea_categoria(&nome, tipo)
}

#[tauri::command]
fn rinomina_categoria(stato: State<'_, Stato>, id: i64, nome: String) -> Result<Categoria, Errore> {
    stato.finanze().rinomina_categoria(id, &nome)
}

#[tauri::command]
fn archivia_categoria(stato: State<'_, Stato>, id: i64) -> Result<Categoria, Errore> {
    stato.finanze().archivia_categoria(id)
}

#[tauri::command]
fn riattiva_categoria(stato: State<'_, Stato>, id: i64) -> Result<Categoria, Errore> {
    stato.finanze().riattiva_categoria(id)
}

#[tauri::command]
fn annulla_eliminazione_categoria(
    stato: State<'_, Stato>,
    eliminata: Categoria,
) -> Result<Categoria, Errore> {
    stato.finanze().annulla_eliminazione_categoria(&eliminata)
}

#[tauri::command]
fn elenca_categorie_patrimoniali(
    stato: State<'_, Stato>,
) -> Result<Vec<CategoriaPatrimoniale>, Errore> {
    stato.finanze().elenca_categorie_patrimoniali()
}

#[tauri::command]
fn crea_categoria_patrimoniale(
    stato: State<'_, Stato>,
    nome: String,
    lato: Lato,
) -> Result<CategoriaPatrimoniale, Errore> {
    stato.finanze().crea_categoria_patrimoniale(&nome, lato)
}

#[tauri::command]
fn rinomina_categoria_patrimoniale(
    stato: State<'_, Stato>,
    id: i64,
    nome: String,
) -> Result<CategoriaPatrimoniale, Errore> {
    stato.finanze().rinomina_categoria_patrimoniale(id, &nome)
}

#[tauri::command]
fn archivia_categoria_patrimoniale(
    stato: State<'_, Stato>,
    id: i64,
) -> Result<CategoriaPatrimoniale, Errore> {
    stato.finanze().archivia_categoria_patrimoniale(id)
}

#[tauri::command]
fn riattiva_categoria_patrimoniale(
    stato: State<'_, Stato>,
    id: i64,
) -> Result<CategoriaPatrimoniale, Errore> {
    stato.finanze().riattiva_categoria_patrimoniale(id)
}

#[tauri::command]
fn elimina_categoria_patrimoniale(
    stato: State<'_, Stato>,
    id: i64,
) -> Result<CategoriaPatrimoniale, Errore> {
    stato.finanze().elimina_categoria_patrimoniale(id)
}

#[tauri::command]
fn annulla_eliminazione_categoria_patrimoniale(
    stato: State<'_, Stato>,
    eliminata: CategoriaPatrimoniale,
) -> Result<CategoriaPatrimoniale, Errore> {
    stato
        .finanze()
        .annulla_eliminazione_categoria_patrimoniale(&eliminata)
}

#[tauri::command]
fn crea_voce_patrimoniale(
    stato: State<'_, Stato>,
    nome: String,
    categoria_id: i64,
) -> Result<VocePatrimoniale, Errore> {
    stato.finanze().crea_voce_patrimoniale(&nome, categoria_id)
}

#[tauri::command]
fn rinomina_voce_patrimoniale(
    stato: State<'_, Stato>,
    id: i64,
    nome: String,
) -> Result<VocePatrimoniale, Errore> {
    stato.finanze().rinomina_voce_patrimoniale(id, &nome)
}

#[tauri::command]
fn sposta_voce_patrimoniale(
    stato: State<'_, Stato>,
    id: i64,
    categoria_id: i64,
) -> Result<VocePatrimoniale, Errore> {
    stato.finanze().sposta_voce_patrimoniale(id, categoria_id)
}

#[tauri::command]
fn chiudi_voce_patrimoniale(stato: State<'_, Stato>, id: i64) -> Result<VocePatrimoniale, Errore> {
    stato.finanze().chiudi_voce_patrimoniale(id)
}

#[tauri::command]
fn riapri_voce_patrimoniale(stato: State<'_, Stato>, id: i64) -> Result<VocePatrimoniale, Errore> {
    stato.finanze().riapri_voce_patrimoniale(id)
}

#[tauri::command]
fn elimina_voce_patrimoniale(stato: State<'_, Stato>, id: i64) -> Result<VocePatrimoniale, Errore> {
    stato.finanze().elimina_voce_patrimoniale(id)
}

#[tauri::command]
fn annulla_eliminazione_voce_patrimoniale(
    stato: State<'_, Stato>,
    eliminata: VocePatrimoniale,
) -> Result<VocePatrimoniale, Errore> {
    stato
        .finanze()
        .annulla_eliminazione_voce_patrimoniale(&eliminata)
}

#[tauri::command]
fn imposta_valore(
    stato: State<'_, Stato>,
    voce_id: i64,
    anno: i32,
    mese: u32,
    importo: String,
) -> Result<Importo, Errore> {
    stato
        .finanze()
        .imposta_valore(voce_id, anno, mese, &importo)
}

#[tauri::command]
fn cancella_valore(
    stato: State<'_, Stato>,
    voce_id: i64,
    anno: i32,
    mese: u32,
) -> Result<(), Errore> {
    stato.finanze().cancella_valore(voce_id, anno, mese)
}

#[tauri::command]
fn copia_dal_mese_precedente(
    stato: State<'_, Stato>,
    anno: i32,
    mese: u32,
) -> Result<Vec<i64>, Errore> {
    stato.finanze().copia_dal_mese_precedente(anno, mese)
}

#[tauri::command]
fn copia_dal_trimestre_precedente(
    stato: State<'_, Stato>,
    anno: i32,
    mese: u32,
) -> Result<Vec<i64>, Errore> {
    stato.finanze().copia_dal_trimestre_precedente(anno, mese)
}

#[tauri::command]
fn patrimonio_annuale(
    stato: State<'_, Stato>,
    anno: i32,
    anno_corrente: i32,
    mese_corrente: u32,
    vista: Vista,
) -> Result<PatrimonioAnnuale, Errore> {
    stato
        .finanze()
        .patrimonio_annuale(anno, anno_corrente, mese_corrente, vista)
}

#[tauri::command]
fn andamento_patrimonio(
    stato: State<'_, Stato>,
    anno_corrente: i32,
    mese_corrente: u32,
) -> Result<AndamentoPatrimonio, Errore> {
    stato
        .finanze()
        .andamento_patrimonio(anno_corrente, mese_corrente)
}

#[tauri::command]
fn anni_disponibili_patrimonio(
    stato: State<'_, Stato>,
    anno_corrente: i32,
    anno_mostrato: i32,
) -> Result<Vec<i32>, Errore> {
    stato
        .finanze()
        .anni_disponibili_patrimonio(anno_corrente, anno_mostrato)
}

#[tauri::command]
fn elenca_conti(stato: State<'_, Stato>) -> Result<Vec<Conto>, Errore> {
    stato.finanze().elenca_conti()
}

#[tauri::command]
fn crea_conto(stato: State<'_, Stato>, nome: String) -> Result<Conto, Errore> {
    stato.finanze().crea_conto(&nome)
}

#[tauri::command]
fn rinomina_conto(stato: State<'_, Stato>, id: i64, nome: String) -> Result<Conto, Errore> {
    stato.finanze().rinomina_conto(id, &nome)
}

#[tauri::command]
fn archivia_conto(stato: State<'_, Stato>, id: i64) -> Result<Conto, Errore> {
    stato.finanze().archivia_conto(id)
}

#[tauri::command]
fn riattiva_conto(stato: State<'_, Stato>, id: i64) -> Result<Conto, Errore> {
    stato.finanze().riattiva_conto(id)
}

#[tauri::command]
fn elimina_conto(stato: State<'_, Stato>, id: i64) -> Result<Conto, Errore> {
    stato.finanze().elimina_conto(id)
}

#[tauri::command]
fn annulla_eliminazione_conto(stato: State<'_, Stato>, eliminato: Conto) -> Result<Conto, Errore> {
    stato.finanze().annulla_eliminazione_conto(&eliminato)
}

#[tauri::command]
fn riassegna_movimenti_conto(
    stato: State<'_, Stato>,
    da: i64,
    a: Option<i64>,
) -> Result<u32, Errore> {
    stato.finanze().riassegna_movimenti_conto(da, a)
}

#[tauri::command]
fn crea_movimento(stato: State<'_, Stato>, nuovo: NuovoMovimento) -> Result<Movimento, Errore> {
    stato.finanze().crea_movimento(nuovo)
}

#[tauri::command]
fn modifica_movimento(
    stato: State<'_, Stato>,
    id: i64,
    modificato: NuovoMovimento,
) -> Result<Movimento, Errore> {
    stato.finanze().modifica_movimento(id, modificato)
}

#[tauri::command]
fn duplica_movimento(stato: State<'_, Stato>, id: i64) -> Result<Movimento, Errore> {
    stato.finanze().duplica_movimento(id)
}

#[tauri::command]
fn elimina_movimento(stato: State<'_, Stato>, id: i64) -> Result<(), Errore> {
    stato.finanze().elimina_movimento(id)
}

#[tauri::command]
fn elenca_movimenti_filtrati(
    stato: State<'_, Stato>,
    filtro: FiltroMovimenti,
) -> Result<Vec<Movimento>, Errore> {
    stato.finanze().elenca_movimenti_filtrati(&filtro)
}

#[tauri::command]
fn totali_movimenti(
    stato: State<'_, Stato>,
    filtro: FiltroMovimenti,
) -> Result<TotaliMovimenti, Errore> {
    stato.finanze().totali_movimenti(&filtro)
}

#[tauri::command]
fn anni_disponibili(
    stato: State<'_, Stato>,
    anno_corrente: i32,
    anno_mostrato: i32,
) -> Result<Vec<i32>, Errore> {
    stato
        .finanze()
        .anni_disponibili(anno_corrente, anno_mostrato)
}

#[tauri::command]
fn elimina_categoria(stato: State<'_, Stato>, id: i64) -> Result<Categoria, Errore> {
    stato.finanze().elimina_categoria(id)
}

#[tauri::command]
fn riassegna_movimenti(stato: State<'_, Stato>, da: i64, a: i64) -> Result<u32, Errore> {
    stato.finanze().riassegna_movimenti(da, a)
}

#[tauri::command]
fn riepilogo_annuale(
    stato: State<'_, Stato>,
    anno: i32,
    anno_corrente: i32,
    mese_corrente: u32,
) -> Result<RiepilogoAnnuale, Errore> {
    stato
        .finanze()
        .riepilogo_annuale(anno, anno_corrente, mese_corrente)
}

#[tauri::command]
fn esporta_backup(stato: State<'_, Stato>, destinazione: PathBuf) -> Result<(), Errore> {
    stato.finanze().esporta_backup(destinazione)
}

#[tauri::command]
fn importa_backup(stato: State<'_, Stato>, sorgente: PathBuf) -> Result<(), Errore> {
    stato.finanze().importa_backup(sorgente)
}

#[tauri::command]
fn annulla_import(stato: State<'_, Stato>) -> Result<(), Errore> {
    stato.finanze().annulla_import()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .menu(menu_nativo)
        .on_menu_event(|app, evento| inoltra_voce_menu(app, evento.id().as_ref()))
        .setup(|app| {
            let cartella = app.path().app_data_dir()?;
            std::fs::create_dir_all(&cartella)?;
            let finanze = Finanze::apri(cartella.join(FILE_DATI))?;
            app.manage(Stato(Mutex::new(finanze)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            elenca_categorie,
            crea_categoria,
            rinomina_categoria,
            archivia_categoria,
            riattiva_categoria,
            annulla_eliminazione_categoria,
            elenca_conti,
            crea_conto,
            rinomina_conto,
            archivia_conto,
            riattiva_conto,
            elimina_conto,
            annulla_eliminazione_conto,
            riassegna_movimenti_conto,
            elenca_categorie_patrimoniali,
            crea_categoria_patrimoniale,
            rinomina_categoria_patrimoniale,
            archivia_categoria_patrimoniale,
            riattiva_categoria_patrimoniale,
            elimina_categoria_patrimoniale,
            annulla_eliminazione_categoria_patrimoniale,
            crea_voce_patrimoniale,
            rinomina_voce_patrimoniale,
            sposta_voce_patrimoniale,
            chiudi_voce_patrimoniale,
            riapri_voce_patrimoniale,
            elimina_voce_patrimoniale,
            annulla_eliminazione_voce_patrimoniale,
            imposta_valore,
            cancella_valore,
            copia_dal_mese_precedente,
            copia_dal_trimestre_precedente,
            patrimonio_annuale,
            andamento_patrimonio,
            anni_disponibili_patrimonio,
            crea_movimento,
            modifica_movimento,
            duplica_movimento,
            elimina_movimento,
            elenca_movimenti_filtrati,
            totali_movimenti,
            anni_disponibili,
            elimina_categoria,
            riassegna_movimenti,
            riepilogo_annuale,
            esporta_backup,
            importa_backup,
            annulla_import,
        ])
        .run(tauri::generate_context!())
        .expect("errore all'avvio dell'app");
}
