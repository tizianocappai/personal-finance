// Flussi UI del Backup, condivisi da tutti gli ingressi (menu «⋯» e menu
// nativo, `src/lib/menuNativo.ts`). Le regole stanno in `core`: qui solo dialog e toast.
import { open, save } from "@tauri-apps/plugin-dialog";
import { useSyncExternalStore } from "react";
import { toast } from "sonner";

import { api, ErroreComando } from "@/lib/api";
import { oggi } from "@/lib/formato";
import { queryClient } from "@/lib/query";

const filtroBackup = [{ name: "Backup", extensions: ["sqlite"] }];

/** Nome proposto per un Backup esportato oggi: `finanze-backup-AAAA-MM-GG.sqlite`. */
function nomeBackup(): string {
  return `finanze-backup-${oggi()}.sqlite`;
}

/** Ultimo segmento di un path (separatori macOS/Linux e Windows). */
function nomeFile(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** Gli errori di `core` hanno già un messaggio in italiano; gli altri (dialog) no. */
function messaggioErrore(errore: unknown, generico: string): string {
  return errore instanceof ErroreComando ? errore.message : generico;
}

/**
 * «Esporta backup…»: dialog di salvataggio del sistema, poi export.
 * Annullare il dialog non fa nulla; esito ed errori arrivano come toast.
 */
export async function esportaBackup(): Promise<void> {
  try {
    const destinazione = await save({ defaultPath: nomeBackup(), filters: filtroBackup });
    if (destinazione === null) return;
    await api.esportaBackup(destinazione);
    toast.success("Backup salvato", { description: nomeFile(destinazione) });
  } catch (errore) {
    toast.error(messaggioErrore(errore, "Backup non salvato: impossibile aprire il dialog di salvataggio."));
  }
}

// Stato condiviso con React: conferma dell'import aperta e generazione dei
// dati (cresce a ogni sostituzione e fa rimontare le pagine).
type Stato = { confermaImport: boolean; generazioneDati: number };
let stato: Stato = { confermaImport: false, generazioneDati: 0 };
const ascoltatori = new Set<() => void>();

function aggiorna(modifica: Partial<Stato>) {
  stato = { ...stato, ...modifica };
  for (const ascoltatore of ascoltatori) ascoltatore();
}

function iscrivi(ascoltatore: () => void) {
  ascoltatori.add(ascoltatore);
  return () => ascoltatori.delete(ascoltatore);
}

/** Se la conferma dell'import è aperta (letto da `ConfermaImportBackup`). */
export function useConfermaImportAperta(): boolean {
  return useSyncExternalStore(iscrivi, () => stato.confermaImport);
}

/** Chiude la conferma senza importare. */
export function chiudiConfermaImport(): void {
  aggiorna({ confermaImport: false });
}

/**
 * Chiave da dare al contenuto delle pagine: cambia quando i dati vengono
 * sostituiti, così ogni pagina si rimonta da zero (dialog e form chiusi).
 */
export function useGenerazioneDati(): number {
  return useSyncExternalStore(iscrivi, () => stato.generazioneDati);
}

/**
 * «Importa backup…»: apre la conferma (alert dialog). Unico ingresso per ogni
 * punto dell'app (menu «⋯», menu nativo): il resto del flusso parte da lì.
 */
export function chiediImportBackup(): void {
  aggiorna({ confermaImport: true });
}

// Una sola sostituzione dei dati alla volta (import o annullamento): un
// secondo click mentre la prima è in corso non fa nulla.
let sostituzioneInCorso = false;

/**
 * Dopo la conferma: dialog di apertura del sistema, poi import. Annullare il
 * dialog non fa nulla; se `core` rifiuta il file i dati restano intatti e
 * l'errore arriva come toast.
 */
export async function importaBackup(): Promise<void> {
  chiudiConfermaImport();
  if (sostituzioneInCorso) return;
  sostituzioneInCorso = true;
  try {
    const sorgente = await open({ multiple: false, directory: false, filters: filtroBackup });
    if (sorgente === null) return;
    await api.importaBackup(sorgente);
    datiSostituiti();
    toast.success("Backup importato", {
      description: nomeFile(sorgente),
      action: { label: "Annulla", onClick: () => void annullaImport() },
    });
  } catch (errore) {
    toast.error(messaggioErrore(errore, "Backup non importato: impossibile aprire il dialog di apertura."));
  } finally {
    sostituzioneInCorso = false;
  }
}

/** «Annulla» sul toast dell'import: `core` ripristina i dati di prima dell'import. */
async function annullaImport(): Promise<void> {
  if (sostituzioneInCorso) return;
  sostituzioneInCorso = true;
  try {
    await api.annullaImport();
    datiSostituiti();
    toast.success("Import annullato", { description: "Ripristinati i dati di prima dell'import." });
  } catch (errore) {
    toast.error(messaggioErrore(errore, "Import non annullato: i dati attuali non sono cambiati."));
  } finally {
    sostituzioneInCorso = false;
  }
}

/**
 * Riporta la UI a uno stato pulito dopo che `core` ha sostituito tutti i dati:
 * pagine rimontate (dialog e form chiusi), Registro senza filtri, tutte le
 * query invalidate. Il tema (localStorage) non cambia.
 */
function datiSostituiti(): void {
  aggiorna({ generazioneDati: stato.generazioneDati + 1 });
  window.location.hash = "#/registro";
  void queryClient.invalidateQueries();
}
