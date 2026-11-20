import { useRef } from "react";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { chiudiConfermaImport, importaBackup, useConfermaImportAperta } from "@/lib/backup";

/**
 * Conferma prima di «Importa backup…», montata una volta in `App`: la apre
 * `chiediImportBackup()` da qualsiasi ingresso. Il focus parte su «Annulla».
 */
export function ConfermaImportBackup() {
  const aperta = useConfermaImportAperta();
  // Azione distruttiva: il focus iniziale va sul pulsante sicuro.
  const annulla = useRef<HTMLButtonElement>(null);
  return (
    <AlertDialog
      open={aperta}
      onOpenChange={(open) => {
        if (!open) chiudiConfermaImport();
      }}
    >
      <AlertDialogContent initialFocus={annulla}>
        <AlertDialogHeader>
          <AlertDialogTitle>Importare un backup?</AlertDialogTitle>
          <AlertDialogDescription>
            Tutti i movimenti e le categorie di questo device verranno sostituiti da quelli del backup: i dati non
            vengono uniti. Il tema resta quello scelto qui.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel ref={annulla}>Annulla</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={() => void importaBackup()}>
            Scegli il backup…
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
