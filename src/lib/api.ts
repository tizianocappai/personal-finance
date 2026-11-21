// Unico punto in cui il frontend chiama i comandi Tauri.
// Ogni funzione corrisponde a un comando in `src-tauri/src/lib.rs` e quindi a
// un'operazione della facciata `pf_core::Finanze`. I tipi vengono da
// `src/bindings/` (generati da ts-rs con `pnpm bindings`, mai scritti a mano).
import { invoke } from "@tauri-apps/api/core";

import type { AndamentoPatrimonio } from "@/bindings/AndamentoPatrimonio";
import type { Categoria } from "@/bindings/Categoria";
import type { CategoriaPatrimoniale } from "@/bindings/CategoriaPatrimoniale";
import type { Conto } from "@/bindings/Conto";
import type { ErroreApp } from "@/bindings/ErroreApp";
import type { FiltroCategorie } from "@/bindings/FiltroCategorie";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Importo } from "@/bindings/Importo";
import type { Lato } from "@/bindings/Lato";
import type { TotaliMovimenti } from "@/bindings/TotaliMovimenti";
import type { Movimento } from "@/bindings/Movimento";
import type { NuovoMovimento } from "@/bindings/NuovoMovimento";
import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { RiepilogoAnnuale } from "@/bindings/RiepilogoAnnuale";
import type { Tipo } from "@/bindings/Tipo";
import type { VocePatrimoniale } from "@/bindings/VocePatrimoniale";
import type { Vista } from "@/bindings/Vista";

/** Errore restituito da un comando: porta il codice stabile di `core`. */
export class ErroreComando extends Error {
  readonly codice: ErroreApp["codice"] | "sconosciuto";

  constructor(errore: unknown) {
    const app = comeErroreApp(errore);
    super(app?.messaggio ?? String(errore));
    this.name = "ErroreComando";
    this.codice = app?.codice ?? "sconosciuto";
  }
}

function comeErroreApp(valore: unknown): ErroreApp | null {
  if (typeof valore === "object" && valore !== null && "codice" in valore && "messaggio" in valore) {
    return valore as ErroreApp;
  }
  return null;
}

async function comando<T>(nome: string, argomenti?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(nome, argomenti);
  } catch (errore) {
    throw new ErroreComando(errore);
  }
}

export const api = {
  elencaCategorie: (filtro: FiltroCategorie) => comando<Categoria[]>("elenca_categorie", { filtro }),
  creaCategoria: (nome: string, tipo: Tipo) => comando<Categoria>("crea_categoria", { nome, tipo }),
  rinominaCategoria: (id: number, nome: string) => comando<Categoria>("rinomina_categoria", { id, nome }),
  archiviaCategoria: (id: number) => comando<Categoria>("archivia_categoria", { id }),
  riattivaCategoria: (id: number) => comando<Categoria>("riattiva_categoria", { id }),
  // Conti
  /** Tutti i Conti: prima gli attivi, poi gli archiviati, ognuno in ordine alfabetico. */
  elencaConti: () => comando<Conto[]>("elenca_conti"),
  creaConto: (nome: string) => comando<Conto>("crea_conto", { nome }),
  rinominaConto: (id: number, nome: string) => comando<Conto>("rinomina_conto", { id, nome }),
  archiviaConto: (id: number) => comando<Conto>("archivia_conto", { id }),
  riattivaConto: (id: number) => comando<Conto>("riattiva_conto", { id }),
  eliminaConto: (id: number) => comando<Conto>("elimina_conto", { id }),
  /** «Annulla» dopo `eliminaConto`: ricrea il Conto com'era, con lo stesso id (un'unica operazione di `core`). */
  annullaEliminazioneConto: (eliminato: Conto) => comando<Conto>("annulla_eliminazione_conto", { eliminato }),
  /** Sposta i Movimenti dal Conto `da` al Conto `a` (`null`: «Nessun conto»); restituisce quanti. */
  riassegnaMovimentiConto: ({ da, a }: { da: Conto["id"]; a: Conto["id"] | null }) =>
    comando<number>("riassegna_movimenti_conto", { da, a }),
  // Categorie patrimoniali
  /** Tutte, archiviate comprese, con il numero di Voci: prima le Attività, poi le Passività, per nome. */
  elencaCategoriePatrimoniali: () => comando<CategoriaPatrimoniale[]>("elenca_categorie_patrimoniali"),
  creaCategoriaPatrimoniale: (nome: string, lato: Lato) =>
    comando<CategoriaPatrimoniale>("crea_categoria_patrimoniale", { nome, lato }),
  rinominaCategoriaPatrimoniale: (id: number, nome: string) =>
    comando<CategoriaPatrimoniale>("rinomina_categoria_patrimoniale", { id, nome }),
  archiviaCategoriaPatrimoniale: (id: number) =>
    comando<CategoriaPatrimoniale>("archivia_categoria_patrimoniale", { id }),
  riattivaCategoriaPatrimoniale: (id: number) =>
    comando<CategoriaPatrimoniale>("riattiva_categoria_patrimoniale", { id }),
  eliminaCategoriaPatrimoniale: (id: number) =>
    comando<CategoriaPatrimoniale>("elimina_categoria_patrimoniale", { id }),
  /** «Annulla» dopo `eliminaCategoriaPatrimoniale`: la ricrea com'era, con lo stesso id (un'unica operazione di `core`). */
  annullaEliminazioneCategoriaPatrimoniale: (eliminata: CategoriaPatrimoniale) =>
    comando<CategoriaPatrimoniale>("annulla_eliminazione_categoria_patrimoniale", { eliminata }),
  // Patrimonio
  creaVocePatrimoniale: (nome: string, categoriaId: number) =>
    comando<VocePatrimoniale>("crea_voce_patrimoniale", { nome, categoriaId }),
  rinominaVocePatrimoniale: (id: number, nome: string) =>
    comando<VocePatrimoniale>("rinomina_voce_patrimoniale", { id, nome }),
  /** Sposta una Voce in un'altra Categoria patrimoniale attiva dello stesso lato. */
  spostaVocePatrimoniale: (id: number, categoriaId: number) =>
    comando<VocePatrimoniale>("sposta_voce_patrimoniale", { id, categoriaId }),
  chiudiVocePatrimoniale: (id: number) => comando<VocePatrimoniale>("chiudi_voce_patrimoniale", { id }),
  riapriVocePatrimoniale: (id: number) => comando<VocePatrimoniale>("riapri_voce_patrimoniale", { id }),
  /** Elimina una Voce senza Valori; la restituisce com'era (per «Annulla»). */
  eliminaVocePatrimoniale: (id: number) => comando<VocePatrimoniale>("elimina_voce_patrimoniale", { id }),
  /** «Annulla» dopo `eliminaVocePatrimoniale`: la ricrea com'era, con lo stesso id (un'unica operazione di `core`). */
  annullaEliminazioneVocePatrimoniale: (eliminata: VocePatrimoniale) =>
    comando<VocePatrimoniale>("annulla_eliminazione_voce_patrimoniale", { eliminata }),
  /** Crea o sovrascrive il Valore di una Voce in un mese; `importo` è il testo digitato (zero ammesso). */
  impostaValore: (voceId: number, anno: number, mese: number, importo: string) =>
    comando<Importo>("imposta_valore", { voceId, anno, mese, importo }),
  /** Svuota il mese di una Voce (vuoto non è zero). */
  cancellaValore: (voceId: number, anno: number, mese: number) =>
    comando<void>("cancella_valore", { voceId, anno, mese }),
  /** «Copia dal mese precedente» nel mese (1–12): riempie solo le celle vuote; gli id delle Voci copiate. */
  copiaDalMesePrecedente: (anno: number, mese: number) =>
    comando<number[]>("copia_dal_mese_precedente", { anno, mese }),
  /** «Copia dal trimestre precedente» nell'ultimo mese del trimestre (3, 6, 9, 12); gli id delle Voci copiate. */
  copiaDalTrimestrePrecedente: (anno: number, mese: number) =>
    comando<number[]>("copia_dal_trimestre_precedente", { anno, mese }),
  /** Il modello della pagina Patrimonio per l'anno nella `vista`; i mesi dopo `annoCorrente`/`meseCorrente` sono futuri. */
  patrimonioAnnuale: (anno: number, annoCorrente: number, meseCorrente: number, vista: Vista) =>
    comando<PatrimonioAnnuale>("patrimonio_annuale", { anno, annoCorrente, meseCorrente, vista }),
  /** Il netto di ogni mese su tutti gli anni, dal primo con un Valore a `annoCorrente`/`meseCorrente`. */
  andamentoPatrimonio: (annoCorrente: number, meseCorrente: number) =>
    comando<AndamentoPatrimonio>("andamento_patrimonio", { annoCorrente, meseCorrente }),
  /** Anni con Valori più `annoCorrente` e `annoMostrato`, dal più recente. */
  anniDisponibiliPatrimonio: (annoCorrente: number, annoMostrato: number) =>
    comando<number[]>("anni_disponibili_patrimonio", { annoCorrente, annoMostrato }),
  // Movimenti
  creaMovimento: (nuovo: NuovoMovimento) => comando<Movimento>("crea_movimento", { nuovo }),
  modificaMovimento: (id: number, modificato: NuovoMovimento) =>
    comando<Movimento>("modifica_movimento", { id, modificato }),
  duplicaMovimento: (id: number) => comando<Movimento>("duplica_movimento", { id }),
  eliminaMovimento: (id: number) => comando<void>("elimina_movimento", { id }),
  elencaMovimentiFiltrati: (filtro: FiltroMovimenti) =>
    comando<Movimento[]>("elenca_movimenti_filtrati", { filtro }),
  totaliMovimenti: (filtro: FiltroMovimenti) => comando<TotaliMovimenti>("totali_movimenti", { filtro }),
  /** Anni con Movimenti più `annoCorrente` e `annoMostrato`, dal più recente. */
  anniDisponibili: (annoCorrente: number, annoMostrato: number) =>
    comando<number[]>("anni_disponibili", { annoCorrente, annoMostrato }),
  // Eliminazione e riassegnazione di Categoria
  eliminaCategoria: (id: number) => comando<Categoria>("elimina_categoria", { id }),
  /** «Annulla» dopo `eliminaCategoria`: ricrea la Categoria com'era (un'unica operazione di `core`). */
  annullaEliminazioneCategoria: (eliminata: Categoria) =>
    comando<Categoria>("annulla_eliminazione_categoria", { eliminata }),
  /** Sposta i Movimenti dalla Categoria `da` alla Categoria `a`; restituisce quanti. */
  riassegnaMovimenti: ({ da, a }: { da: Categoria["id"]; a: Categoria["id"] }) =>
    comando<number>("riassegna_movimenti", { da, a }),
  // Riepilogo annuale
  /** Il Riepilogo dell'anno; le Statistiche mensili contano solo i mesi prima di `annoCorrente`/`meseCorrente`. */
  riepilogoAnnuale: (anno: number, annoCorrente: number, meseCorrente: number) =>
    comando<RiepilogoAnnuale>("riepilogo_annuale", { anno, annoCorrente, meseCorrente }),
  // Backup
  /** Scrive un Backup di tutti i dati nel file `destinazione` (sostituendolo se esiste). */
  esportaBackup: (destinazione: string) => comando<void>("esporta_backup", { destinazione }),
  /** Sostituisce tutti i dati con quelli del Backup `sorgente` (validato da `core`; se fallisce, nulla cambia). */
  importaBackup: (sorgente: string) => comando<void>("importa_backup", { sorgente }),
  /** Ripristina i dati presenti prima dell'ultimo import (errore dedicato se non c'è nulla da annullare). */
  annullaImport: () => comando<void>("annulla_import"),
};
