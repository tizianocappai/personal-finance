//! Shell Tauri. Nessuna logica di dominio: ogni comando deserializza l'input,
//! chiama la facciata `pf_core::Finanze` e restituisce il risultato o l'errore
//! (serializzato come `ErroreApp`).

use std::sync::{Mutex, MutexGuard};

use pf_core::{Categoria, Errore, Finanze};
use tauri::{Manager, State};

const FILE_DATI: &str = "finanze.sqlite";

struct Stato(Mutex<Finanze>);

impl Stato {
    fn finanze(&self) -> MutexGuard<'_, Finanze> {
        // Un panic durante un comando non lascia dati a metà (le scritture sono
        // transazionali), quindi si può riusare la connessione.
        self.0.lock().unwrap_or_else(|avvelenato| avvelenato.into_inner())
    }
}

#[tauri::command]
fn elenca_categorie(stato: State<'_, Stato>) -> Result<Vec<Categoria>, Errore> {
    stato.finanze().elenca_categorie()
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
        .invoke_handler(tauri::generate_handler![elenca_categorie])
        .run(tauri::generate_context!())
        .expect("errore all'avvio dell'app");
}
