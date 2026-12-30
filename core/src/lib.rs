//! Dominio delle finanze personali.
//!
//! Unico punto d'ingresso: [`Finanze`], la facciata che possiede la connessione
//! SQLite. Nessuna dipendenza da Tauri: la UI chiama questa facciata tramite
//! comandi sottili.

mod backup;
mod categoria;
mod categoria_patrimoniale;
mod conto;
mod errore;
mod importo;
mod mese_corrente;
mod movimento;
mod patrimonio;
mod riepilogo;
mod schema;
mod valore;
mod voce_patrimoniale;

use std::path::{Path, PathBuf};

use rusqlite::Connection;

pub use categoria::{Categoria, FiltroCategorie, Tipo};
pub use categoria_patrimoniale::{CategoriaPatrimoniale, Lato};
pub use conto::Conto;
pub use errore::{CodiceErrore, Errore, ErroreApp};
pub use importo::Importo;
pub use movimento::{FiltroConto, FiltroMovimenti, Movimento, NuovoMovimento, TotaliMovimenti};
pub use patrimonio::{
    AndamentoPatrimonio, CategoriaNelPeriodo, CategoriaPatrimonioAnnuale, EstremoCategoria,
    LatoPatrimonio, MeseAndamento, PatrimonioAnnuale, PeriodoPatrimonio, SintesiPatrimonio,
    StatisticheCategoria, Variazione, Vista, VoceMancante, VocePatrimonioAnnuale,
};
pub use riepilogo::{
    Estremo, MeseRiepilogo, RiepilogoAnnuale, Statistica, StatisticheMensili, TotaleRiepilogo,
    VoceCategoria, VoceConto,
};
pub use voce_patrimoniale::VocePatrimoniale;

/// Facciata del dominio. Si apre su un file o in memoria.
pub struct Finanze {
    /// `None` solo se, dopo aver sostituito i dati, il file non si è potuto
    /// riaprire: ogni operazione restituisce [`Errore::DatiNonDisponibili`].
    conn: Option<Connection>,
    /// File da cui è stata aperta; `None` per il database in memoria.
    file: Option<PathBuf>,
}

impl Finanze {
    /// Apre (o crea) il database nel file indicato, applicando le migrazioni.
    pub fn apri(path: impl AsRef<Path>) -> Result<Self, Errore> {
        let file = path.as_ref().to_path_buf();
        Self::da_connessione(Connection::open(&file)?, Some(file))
    }

    /// Apre un database nuovo in memoria (usato nei test).
    pub fn in_memoria() -> Result<Self, Errore> {
        Self::da_connessione(Connection::open_in_memory()?, None)
    }

    fn da_connessione(mut conn: Connection, file: Option<PathBuf>) -> Result<Self, Errore> {
        schema::prepara(&mut conn)?;
        Ok(Self {
            conn: Some(conn),
            file,
        })
    }

    fn conn(&self) -> Result<&Connection, Errore> {
        self.conn.as_ref().ok_or(Errore::DatiNonDisponibili)
    }

    fn conn_mut(&mut self) -> Result<&mut Connection, Errore> {
        self.conn.as_mut().ok_or(Errore::DatiNonDisponibili)
    }

    /// File dei dati, da sostituire con un import o con il suo annullamento.
    fn file_sostituibile(&self) -> Result<PathBuf, Errore> {
        self.file.clone().ok_or(Errore::ImportNonDisponibile)
    }

    /// Le Categorie che rispettano il filtro (vedi [`FiltroCategorie`]; il
    /// filtro di default le dà tutte), ordinate per Tipo (prima Entrata) e poi per nome.
    pub fn elenca_categorie(&self, filtro: &FiltroCategorie) -> Result<Vec<Categoria>, Errore> {
        categoria::elenca(self.conn()?, filtro)
    }

    /// Archivia una Categoria: non si può più scegliere per nuovi Movimenti,
    /// ma resta su quelli esistenti. Archiviarla di nuovo non fa nulla.
    pub fn archivia_categoria(&mut self, id: i64) -> Result<Categoria, Errore> {
        categoria::imposta_archiviata(self.conn()?, id, true)
    }

    /// Riattiva una Categoria archiviata (la riporta in uso). Riattivarne una
    /// attiva non fa nulla.
    pub fn riattiva_categoria(&mut self, id: i64) -> Result<Categoria, Errore> {
        categoria::imposta_archiviata(self.conn()?, id, false)
    }

    /// Crea una Categoria attiva del Tipo indicato. Il nome perde gli spazi ai
    /// bordi; il Tipo non si potrà più cambiare (ADR 0001).
    pub fn crea_categoria(&mut self, nome: &str, tipo: Tipo) -> Result<Categoria, Errore> {
        categoria::crea(self.conn_mut()?, nome, tipo)
    }

    /// Cambia il nome di una Categoria (stesse regole della creazione). I
    /// Movimenti che la usano mostrano subito il nuovo nome; il Tipo non cambia.
    pub fn rinomina_categoria(&mut self, id: i64, nome: &str) -> Result<Categoria, Errore> {
        categoria::rinomina(self.conn_mut()?, id, nome)
    }

    /// Elimina definitivamente una Categoria senza Movimenti e la restituisce
    /// com'era. Se ha Movimenti: [`Errore::CategoriaInUso`] (archiviala o
    /// riassegnali prima).
    pub fn elimina_categoria(&mut self, id: i64) -> Result<Categoria, Errore> {
        categoria::elimina(self.conn_mut()?, id)
    }

    /// «Annulla» dopo [`Finanze::elimina_categoria`]: ricrea, in un'unica
    /// transazione, una Categoria con nome, Tipo e archiviazione di `eliminata`.
    /// Era senza Movimenti, quindi nessuno puntava al vecchio id. Se nel frattempo
    /// il nome è stato preso: [`Errore::NomeCategoriaDuplicato`] e nulla viene creato.
    pub fn annulla_eliminazione_categoria(
        &mut self,
        eliminata: &Categoria,
    ) -> Result<Categoria, Errore> {
        categoria::annulla_eliminazione(self.conn_mut()?, eliminata)
    }

    /// Sposta tutti i Movimenti della Categoria `da` sulla Categoria `a`, in
    /// un'unica transazione: `a` dev'essere attiva e dello stesso Tipo (`da`
    /// può essere archiviata). Restituisce quanti Movimenti sono stati spostati.
    pub fn riassegna_movimenti(&mut self, da: i64, a: i64) -> Result<u32, Errore> {
        categoria::riassegna_movimenti(self.conn_mut()?, da, a)
    }

    /// Tutti i Conti, archiviati compresi: prima gli attivi, poi gli
    /// archiviati, ognuno in ordine alfabetico. Nessun Conto è predefinito.
    pub fn elenca_conti(&self) -> Result<Vec<Conto>, Errore> {
        conto::elenca(self.conn()?)
    }

    /// Crea un Conto attivo. Il nome perde gli spazi ai bordi ed è unico
    /// senza distinguere maiuscole e spazi ([`Errore::NomeContoDuplicato`]).
    pub fn crea_conto(&mut self, nome: &str) -> Result<Conto, Errore> {
        conto::crea(self.conn_mut()?, nome)
    }

    /// Cambia il nome di un Conto (stesse regole della creazione). I Movimenti
    /// che lo usano mostrano subito il nuovo nome.
    pub fn rinomina_conto(&mut self, id: i64, nome: &str) -> Result<Conto, Errore> {
        conto::rinomina(self.conn_mut()?, id, nome)
    }

    /// Archivia un Conto: non si può più scegliere per nuovi Movimenti, ma
    /// resta su quelli esistenti. Archiviarlo di nuovo non fa nulla.
    pub fn archivia_conto(&mut self, id: i64) -> Result<Conto, Errore> {
        conto::imposta_archiviato(self.conn()?, id, true)
    }

    /// Riattiva un Conto archiviato (lo riporta in uso). Riattivarne uno
    /// attivo non fa nulla.
    pub fn riattiva_conto(&mut self, id: i64) -> Result<Conto, Errore> {
        conto::imposta_archiviato(self.conn()?, id, false)
    }

    /// Elimina definitivamente un Conto senza Movimenti e lo restituisce
    /// com'era. Se ha Movimenti: [`Errore::ContoInUso`] (archivialo o
    /// riassegnali prima).
    pub fn elimina_conto(&mut self, id: i64) -> Result<Conto, Errore> {
        conto::elimina(self.conn_mut()?, id)
    }

    /// «Annulla» dopo [`Finanze::elimina_conto`]: ricrea, in un'unica
    /// transazione, il Conto `eliminato` con nome, archiviazione e lo stesso id
    /// (uno nuovo solo se nel frattempo un altro Conto l'ha preso). Era senza
    /// Movimenti, quindi nessuno puntava al vecchio id. Se nel frattempo il nome
    /// è stato preso: [`Errore::NomeContoDuplicato`] e nulla viene creato.
    pub fn annulla_eliminazione_conto(&mut self, eliminato: &Conto) -> Result<Conto, Errore> {
        conto::annulla_eliminazione(self.conn_mut()?, eliminato)
    }

    /// Sposta tutti i Movimenti del Conto `da` sul Conto `a`, o su «Nessun
    /// conto» se `a` è `None`, in un'unica transazione: `a` dev'essere attivo e
    /// diverso da `da` (`da` può essere archiviato). Restituisce quanti
    /// Movimenti sono stati spostati.
    pub fn riassegna_movimenti_conto(&mut self, da: i64, a: Option<i64>) -> Result<u32, Errore> {
        conto::riassegna_movimenti(self.conn_mut()?, da, a)
    }

    /// Tutte le Categorie patrimoniali, archiviate comprese, con il numero di
    /// Voci: prima le Attività, poi le Passività, ognuna in ordine alfabetico.
    pub fn elenca_categorie_patrimoniali(&self) -> Result<Vec<CategoriaPatrimoniale>, Errore> {
        categoria_patrimoniale::elenca(self.conn()?)
    }

    /// Crea una Categoria patrimoniale attiva del lato indicato. Il nome perde
    /// gli spazi ai bordi ed è unico tra tutte le Categorie patrimoniali, senza
    /// distinguere maiuscole e spazi; il lato non si potrà più cambiare.
    pub fn crea_categoria_patrimoniale(
        &mut self,
        nome: &str,
        lato: Lato,
    ) -> Result<CategoriaPatrimoniale, Errore> {
        categoria_patrimoniale::crea(self.conn_mut()?, nome, lato)
    }

    /// Cambia il nome di una Categoria patrimoniale (stesse regole della
    /// creazione). Il lato non cambia: nessuna operazione lo modifica.
    pub fn rinomina_categoria_patrimoniale(
        &mut self,
        id: i64,
        nome: &str,
    ) -> Result<CategoriaPatrimoniale, Errore> {
        categoria_patrimoniale::rinomina(self.conn_mut()?, id, nome)
    }

    /// Archivia una Categoria patrimoniale: non si può più scegliere per nuove
    /// Voci. Archiviarla di nuovo non fa nulla. Con Voci aperte:
    /// [`Errore::CategoriaPatrimonialeConVociAperte`].
    pub fn archivia_categoria_patrimoniale(
        &mut self,
        id: i64,
    ) -> Result<CategoriaPatrimoniale, Errore> {
        categoria_patrimoniale::imposta_archiviata(self.conn_mut()?, id, true)
    }

    /// Riattiva una Categoria patrimoniale archiviata (la riporta in uso).
    /// Riattivarne una attiva non fa nulla.
    pub fn riattiva_categoria_patrimoniale(
        &mut self,
        id: i64,
    ) -> Result<CategoriaPatrimoniale, Errore> {
        categoria_patrimoniale::imposta_archiviata(self.conn_mut()?, id, false)
    }

    /// Elimina definitivamente una Categoria patrimoniale senza Voci e la
    /// restituisce com'era, per [`Finanze::annulla_eliminazione_categoria_patrimoniale`].
    /// Con Voci, chiuse comprese: [`Errore::CategoriaPatrimonialeInUso`].
    pub fn elimina_categoria_patrimoniale(
        &mut self,
        id: i64,
    ) -> Result<CategoriaPatrimoniale, Errore> {
        categoria_patrimoniale::elimina(self.conn_mut()?, id)
    }

    /// «Annulla» dopo [`Finanze::elimina_categoria_patrimoniale`]: ricrea, in
    /// un'unica transazione, la Categoria patrimoniale `eliminata` con nome,
    /// lato, archiviazione e lo stesso id (uno nuovo solo se nel frattempo
    /// un'altra l'ha preso). Se nel frattempo il nome è stato preso:
    /// [`Errore::NomeCategoriaPatrimonialeDuplicato`] e nulla viene creato.
    pub fn annulla_eliminazione_categoria_patrimoniale(
        &mut self,
        eliminata: &CategoriaPatrimoniale,
    ) -> Result<CategoriaPatrimoniale, Errore> {
        categoria_patrimoniale::annulla_eliminazione(self.conn_mut()?, eliminata)
    }

    /// Crea una Voce patrimoniale aperta nella Categoria patrimoniale indicata.
    pub fn crea_voce_patrimoniale(
        &mut self,
        nome: &str,
        categoria_id: i64,
    ) -> Result<VocePatrimoniale, Errore> {
        voce_patrimoniale::crea(self.conn_mut()?, nome, categoria_id)
    }

    /// Cambia il nome di una Voce patrimoniale (stesse regole della
    /// creazione: unico tra tutte le Voci, chiuse comprese).
    pub fn rinomina_voce_patrimoniale(
        &mut self,
        id: i64,
        nome: &str,
    ) -> Result<VocePatrimoniale, Errore> {
        voce_patrimoniale::rinomina(self.conn_mut()?, id, nome)
    }

    /// Sposta una Voce patrimoniale in un'altra Categoria patrimoniale attiva
    /// dello stesso lato. I suoi Valori restano com'erano, e così i netti.
    pub fn sposta_voce_patrimoniale(
        &mut self,
        id: i64,
        categoria_id: i64,
    ) -> Result<VocePatrimoniale, Errore> {
        voce_patrimoniale::sposta(self.conn_mut()?, id, categoria_id)
    }

    /// Chiude una Voce patrimoniale (mutuo estinto, auto venduta): resta
    /// negli anni dal suo primo al suo ultimo Valore, sparisce dagli altri, e
    /// accetta ancora Valori per correggere la storia.
    pub fn chiudi_voce_patrimoniale(&mut self, id: i64) -> Result<VocePatrimoniale, Errore> {
        voce_patrimoniale::imposta_chiusa(self.conn_mut()?, id, true)
    }

    /// Riapre una Voce chiusa (la riporta in uso).
    pub fn riapri_voce_patrimoniale(&mut self, id: i64) -> Result<VocePatrimoniale, Errore> {
        voce_patrimoniale::imposta_chiusa(self.conn_mut()?, id, false)
    }

    /// Elimina definitivamente una Voce patrimoniale senza Valori e la
    /// restituisce com'era, per [`Finanze::annulla_eliminazione_voce_patrimoniale`].
    /// Una Voce con Valori non si elimina: si chiude.
    pub fn elimina_voce_patrimoniale(&mut self, id: i64) -> Result<VocePatrimoniale, Errore> {
        voce_patrimoniale::elimina(self.conn_mut()?, id)
    }

    /// «Annulla» dopo [`Finanze::elimina_voce_patrimoniale`]: ricrea, in
    /// un'unica transazione, la Voce `eliminata` con nome, Categoria
    /// patrimoniale e chiusura, e con il suo id se è ancora libero.
    pub fn annulla_eliminazione_voce_patrimoniale(
        &mut self,
        eliminata: &VocePatrimoniale,
    ) -> Result<VocePatrimoniale, Errore> {
        voce_patrimoniale::annulla_eliminazione(self.conn_mut()?, eliminata)
    }

    /// Imposta il Valore di una Voce patrimoniale in un mese (1–12): lo crea o
    /// sovrascrive quello che c'era. `importo` è il testo digitato, con le
    /// regole di [`Importo::da_testo`] tranne che zero è un Valore valido. Il
    /// Valore è sempre positivo, anche per le Passività: il lato lo decide la
    /// Categoria patrimoniale. Una Voce chiusa accetta Valori (correzioni).
    pub fn imposta_valore(
        &mut self,
        voce_id: i64,
        anno: i32,
        mese: u32,
        importo: &str,
    ) -> Result<Importo, Errore> {
        valore::imposta(self.conn_mut()?, voce_id, anno, mese, importo)
    }

    /// Cancella il Valore di una Voce patrimoniale in un mese (1–12): il mese
    /// torna vuoto, che non vale zero. Cancellare un mese vuoto non fa nulla.
    pub fn cancella_valore(&mut self, voce_id: i64, anno: i32, mese: u32) -> Result<(), Errore> {
        valore::cancella(self.conn_mut()?, voce_id, anno, mese)
    }

    /// «Copia dal mese precedente»: riempie il mese (1–12) di destinazione
    /// con i Valori del mese prima (dicembre dell'anno precedente per
    /// gennaio). Copia solo nelle Voci senza Valore nel mese di
    /// destinazione che hanno un Valore nel mese prima: non sovrascrive mai.
    /// I Valori copiati sono Valori a tutti gli effetti. Restituisce gli id
    /// delle Voci in cui ha copiato un Valore: tanti quanti i Valori copiati.
    pub fn copia_dal_mese_precedente(&mut self, anno: i32, mese: u32) -> Result<Vec<i64>, Errore> {
        valore::copia_dal_precedente(self.conn_mut()?, anno, mese, Vista::Mese)
    }

    /// «Copia dal trimestre precedente», la stessa azione nella vista
    /// Trimestre: `mese` è l'ultimo mese del trimestre di destinazione (3, 6,
    /// 9 o 12, altrimenti [`Errore::MeseNonFineTrimestre`]) e la sorgente è
    /// l'ultimo mese del trimestre prima (dicembre dell'anno precedente per
    /// il primo trimestre). Stesse regole di
    /// [`Finanze::copia_dal_mese_precedente`].
    pub fn copia_dal_trimestre_precedente(
        &mut self,
        anno: i32,
        mese: u32,
    ) -> Result<Vec<i64>, Errore> {
        valore::copia_dal_precedente(self.conn_mut()?, anno, mese, Vista::Trimestre)
    }

    /// Il Patrimonio dell'anno, unica fonte della pagina Patrimonio: i
    /// periodi della `vista` (12 mesi, oppure 4 trimestri ciascuno con i
    /// Valori del suo ultimo mese) e, per lato (prima le Attività), le Categorie
    /// patrimoniali con almeno una Voce mostrata e le loro Voci, in ordine
    /// alfabetico. Una Voce è mostrata se è aperta o se l'anno è fra quello del suo primo e
    /// quello del suo ultimo Valore.
    /// Per ogni periodo: il Valore di ogni Voce, il subtotale di ogni
    /// Categoria, il totale di ogni lato (vuoti se non c'è alcun Valore) e il
    /// Patrimonio netto (Attività − Passività, assente senza Valori).
    ///
    /// `anno_corrente` e `mese_corrente` (decisi dal chiamante: la data
    /// locale) separano i periodi futuri, senza netto e mai parziali. Gli
    /// altri periodi sono parziali se manca il Valore di una Voce che vi
    /// esiste, cioè che ha un Valore in quel mese o prima; le Voci mancanti
    /// sono elencate nell'ordine della tabella.
    ///
    /// La `sintesi` (i riquadri sopra la tabella) riassume l'ultimo periodo con
    /// un netto: totali dei due lati, netto, parziale, il confronto con il
    /// netto di dicembre dell'anno precedente (se ha Valori) e la serie del
    /// netto per periodo. Assente se nessun periodo ha un netto.
    pub fn patrimonio_annuale(
        &self,
        anno: i32,
        anno_corrente: i32,
        mese_corrente: u32,
        vista: Vista,
    ) -> Result<PatrimonioAnnuale, Errore> {
        let corrente = mese_corrente::MeseCorrente {
            anno: anno_corrente,
            mese: mese_corrente,
        };
        patrimonio::annuale(self.conn()?, anno, corrente, vista)
    }

    /// L'Andamento del Patrimonio netto: il netto di ogni mese, dal primo
    /// mese con un Valore al mese corrente compreso, su tutti gli anni e
    /// indipendente dalla Vista. Ogni mese porta parzialità e Variazione
    /// rispetto al mese prima, con le stesse regole di
    /// [`Finanze::patrimonio_annuale`]; i mesi futuri non compaiono.
    pub fn andamento_patrimonio(
        &self,
        anno_corrente: i32,
        mese_corrente: u32,
    ) -> Result<AndamentoPatrimonio, Errore> {
        let corrente = mese_corrente::MeseCorrente {
            anno: anno_corrente,
            mese: mese_corrente,
        };
        patrimonio::andamento(self.conn()?, corrente)
    }

    /// Gli anni da offrire nella scelta Anno del Patrimonio: quelli con
    /// almeno un Valore, più `anno_corrente` e `anno_mostrato`, distinti, dal
    /// più recente.
    pub fn anni_disponibili_patrimonio(
        &self,
        anno_corrente: i32,
        anno_mostrato: i32,
    ) -> Result<Vec<i32>, Errore> {
        patrimonio::anni(self.conn()?, anno_corrente, anno_mostrato)
    }

    /// Registra un nuovo Movimento, validandone tutti i campi.
    pub fn crea_movimento(&mut self, nuovo: NuovoMovimento) -> Result<Movimento, Errore> {
        movimento::crea(self.conn_mut()?, nuovo)
    }

    /// Sostituisce tutti i campi di un Movimento, con le stesse regole della
    /// creazione: se cambia il Tipo, la Categoria deve essere del nuovo Tipo.
    pub fn modifica_movimento(
        &mut self,
        id: i64,
        modificato: NuovoMovimento,
    ) -> Result<Movimento, Errore> {
        movimento::modifica(self.conn_mut()?, id, modificato)
    }

    /// Copia il Movimento `id` in un nuovo Movimento con gli stessi campi.
    pub fn duplica_movimento(&mut self, id: i64) -> Result<Movimento, Errore> {
        movimento::duplica(self.conn_mut()?, id)
    }

    /// Elimina definitivamente un Movimento (nessun undo).
    pub fn elimina_movimento(&mut self, id: i64) -> Result<(), Errore> {
        movimento::elimina(self.conn()?, id)
    }

    /// Tutti i Movimenti, dal più recente (a parità di data, l'ultimo inserito).
    pub fn elenca_movimenti(&self) -> Result<Vec<Movimento>, Errore> {
        movimento::elenca(self.conn()?)
    }

    /// I Movimenti che rispettano il filtro, nello stesso ordine di
    /// [`Finanze::elenca_movimenti`].
    pub fn elenca_movimenti_filtrati(
        &self,
        filtro: &FiltroMovimenti,
    ) -> Result<Vec<Movimento>, Errore> {
        movimento::elenca_filtrati(self.conn()?, filtro)
    }

    /// Numero, totale Entrate, totale Uscite e saldo dei Movimenti che
    /// rispettano il filtro.
    pub fn totali_movimenti(&self, filtro: &FiltroMovimenti) -> Result<TotaliMovimenti, Errore> {
        movimento::totali(self.conn()?, filtro)
    }

    /// Gli anni da offrire nelle scelte Anno: quelli con almeno un Movimento,
    /// più `anno_corrente` (deciso dal chiamante) e `anno_mostrato` (quello
    /// scelto ora, anche se vuoto), distinti, dal più recente.
    pub fn anni_disponibili(
        &self,
        anno_corrente: i32,
        anno_mostrato: i32,
    ) -> Result<Vec<i32>, Errore> {
        movimento::anni(self.conn()?, anno_corrente, anno_mostrato)
    }

    /// Riepilogo annuale dell'anno: per ognuno dei 12 mesi Entrate, Uscite,
    /// saldo, progressivo, conteggio e ripartizione per Categoria; lo stesso
    /// per l'anno intero. Gli anni disponibili sono [`Finanze::anni_disponibili`].
    ///
    /// Le `statistiche` (Statistiche mensili) si calcolano sui soli mesi
    /// chiusi rispetto ad `anno_corrente` e `mese_corrente` (la data locale):
    /// il mese in corso e i futuri non lo sono. Assenti senza mesi chiusi.
    pub fn riepilogo_annuale(
        &self,
        anno: i32,
        anno_corrente: i32,
        mese_corrente: u32,
    ) -> Result<RiepilogoAnnuale, Errore> {
        let corrente = mese_corrente::MeseCorrente {
            anno: anno_corrente,
            mese: mese_corrente,
        };
        riepilogo::annuale(self.conn()?, anno, corrente)
    }

    /// Esporta un Backup: scrive in `destinazione` una copia consistente di
    /// tutti i dati (Movimenti, Categorie e Conti, archiviati compresi, con i
    /// loro id). Il file dei dati dell'app e la sua copia pre-import non sono una
    /// destinazione valida ([`Errore::BackupSuiDatiDellApp`]).
    pub fn esporta_backup(&self, destinazione: impl AsRef<Path>) -> Result<(), Errore> {
        backup::esporta(self.conn()?, self.file.as_deref(), destinazione.as_ref())
    }

    /// Importa un Backup: sostituisce tutti i dati (mai unione) con quelli di
    /// `sorgente`, migrandolo se viene da una versione precedente dell'app.
    /// La sostituzione è atomica: se fallisce, i dati attuali restano com'erano.
    /// `Finanze` resta utilizzabile senza essere riaperta; solo se il file dei
    /// dati non si riapre dopo la sostituzione l'errore è
    /// [`Errore::DatiNonDisponibili`], come per ogni operazione successiva.
    pub fn importa_backup(&mut self, sorgente: impl AsRef<Path>) -> Result<(), Errore> {
        let file = self.file_sostituibile()?;
        backup::importa(&mut self.conn, &file, sorgente.as_ref())
    }

    /// Annulla l'ultimo import: ripristina i dati presenti prima, con la
    /// stessa sostituzione atomica dell'import.
    pub fn annulla_import(&mut self) -> Result<(), Errore> {
        let file = self.file_sostituibile()?;
        backup::annulla_import(&mut self.conn, &file)
    }
}
