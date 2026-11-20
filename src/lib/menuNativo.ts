// Voci del menu nativo (costruito in `src-tauri/src/lib.rs`): la shell emette
// un evento, qui si avvia lo stesso flusso dei pulsanti dell'app.
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";

import { chiediImportBackup, esportaBackup } from "@/lib/backup";
import { apriImpostazioni } from "@/lib/impostazioni";

/** Eventi delle voci del menu nativo: stessi nomi delle costanti `MENU_*` della shell. */
type EventoMenu = "menu-esporta-backup" | "menu-importa-backup" | "menu-impostazioni";

const azioni: Record<EventoMenu, () => void> = {
  "menu-esporta-backup": () => void esportaBackup(),
  "menu-importa-backup": chiediImportBackup,
  "menu-impostazioni": apriImpostazioni,
};

/** Ascolta le voci del menu nativo finché il componente resta montato (una volta, in `App`). */
export function useMenuNativo(): void {
  useEffect(() => {
    const rimozioni = Object.entries(azioni).map(([evento, azione]) => listen(evento, azione));
    return () => {
      for (const rimozione of rimozioni) void rimozione.then((rimuovi) => rimuovi());
    };
  }, []);
}
