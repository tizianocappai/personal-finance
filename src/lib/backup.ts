// Flussi UI del Backup, condivisi da tutti gli ingressi (menu «⋯» e, in
// futuro, menu nativo). Le regole stanno in `core`: qui solo dialog e toast.
import { save } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";

import { api, ErroreComando } from "@/lib/api";
import { oggi } from "@/lib/formato";

const filtroBackup = [{ name: "Backup", extensions: ["sqlite"] }];

/** Nome proposto per un Backup esportato oggi: `finanze-backup-AAAA-MM-GG.sqlite`. */
function nomeBackup(): string {
  return `finanze-backup-${oggi()}.sqlite`;
}

/** Ultimo segmento di un path (separatori macOS/Linux e Windows). */
function nomeFile(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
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
    // Gli errori di `core` hanno già un messaggio in italiano; gli altri (dialog) no.
    toast.error(
      errore instanceof ErroreComando ? errore.message : "Backup non salvato: impossibile aprire il dialog di salvataggio.",
    );
  }
}
