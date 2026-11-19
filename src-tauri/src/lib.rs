//! Shell Tauri. Nessuna logica di dominio: ogni comando deserializza l'input,
//! chiama la facciata `pf_core::Finanze` e restituisce il risultato o l'errore
//! (serializzato come `ErroreApp`).

use std::sync::{Mutex, MutexGuard};

use pf_core::{
    Categoria, Errore, FiltroMovimenti, Finanze, Movimento, NuovoMovimento, RiepilogoAnnuale, Tipo,
    TotaliMovimenti,
};
use tauri::{Manager, State};

const FILE_DATI: &str = "finanze.sqlite";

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
fn elenca_categorie(stato: State<'_, Stato>) -> Result<Vec<Categoria>, Errore> {
    stato.finanze().elenca_categorie()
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
fn elenca_categorie_attive(stato: State<'_, Stato>) -> Result<Vec<Categoria>, Errore> {
    stato.finanze().elenca_categorie_attive()
}

#[tauri::command]
fn archivia_categoria(stato: State<'_, Stato>, id: i64) -> Result<Categoria, Errore> {
    stato.finanze().archivia_categoria(id)
}

#[tauri::command]
fn ripristina_categoria(stato: State<'_, Stato>, id: i64) -> Result<Categoria, Errore> {
    stato.finanze().ripristina_categoria(id)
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
fn elimina_movimento(stato: State<'_, Stato>, id: i64) -> Result<(), Errore> {
    stato.finanze().elimina_movimento(id)
}

#[tauri::command]
fn elenca_movimenti(stato: State<'_, Stato>) -> Result<Vec<Movimento>, Errore> {
    stato.finanze().elenca_movimenti()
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
fn anni_con_movimenti(stato: State<'_, Stato>) -> Result<Vec<i32>, Errore> {
    stato.finanze().anni_con_movimenti()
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
fn riepilogo_annuale(stato: State<'_, Stato>, anno: i32) -> Result<RiepilogoAnnuale, Errore> {
    stato.finanze().riepilogo_annuale(anno)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
            elenca_categorie_attive,
            archivia_categoria,
            ripristina_categoria,
            crea_movimento,
            elenca_movimenti,
            modifica_movimento,
            elimina_movimento,
            elenca_movimenti_filtrati,
            totali_movimenti,
            anni_con_movimenti,
            elimina_categoria,
            riassegna_movimenti,
            riepilogo_annuale,
        ])
        .run(tauri::generate_context!())
        .expect("errore all'avvio dell'app");
}
