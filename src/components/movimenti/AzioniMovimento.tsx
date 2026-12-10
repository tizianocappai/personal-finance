import { useEffect, useRef, type KeyboardEvent } from "react";
import { toast } from "sonner";

import type { Movimento } from "@/bindings/Movimento";
import { Button } from "@/components/ui/button";
import { evidenziaMovimento } from "@/lib/evidenza";
import { formattaData, formattaImportoConSegno } from "@/lib/formato";
import { useDuplicaMovimento, useEliminaMovimento } from "@/lib/query";

/**
 * Azioni di una riga del Registro: «Modifica», «Duplica» ed «Elimina».
 * «Duplica» crea subito una copia identica, che compare sopra l'originale ed è
 * evidenziata (ha gli stessi campi, quindi passa gli stessi filtri); il focus
 * resta su «Duplica». «Elimina» chiede conferma nella riga («Eliminare?
 * [Elimina] [Annulla]»): focus su Elimina, Esc annulla. Nessun undo.
 */
export function AzioniMovimento({
  movimento,
  inConferma,
  onModifica,
  onChiediConferma,
  onAnnullaConferma,
  refPulsante,
}: {
  movimento: Movimento;
  inConferma: boolean;
  onModifica: () => void;
  onChiediConferma: () => void;
  onAnnullaConferma: () => void;
  /** Per riportare il focus sul pulsante che ha aperto modifica o conferma. */
  refPulsante: (azione: "modifica" | "elimina", el: HTMLButtonElement | null) => void;
}) {
  const duplica = useDuplicaMovimento();
  const descritto = `${formattaData(movimento.data)}, ${formattaImportoConSegno(movimento.importo, movimento.tipo)}`;

  function duplicaMovimento() {
    if (duplica.isPending) return;
    // `mutateAsync`: la riga può sparire (es. eliminata) prima che finisca.
    duplica.mutateAsync(movimento.id).then(
      (copia) => {
        evidenziaMovimento(copia.id);
        toast.success(`Duplicato: ${formattaData(copia.data)} · ${formattaImportoConSegno(copia.importo, copia.tipo)}`);
      },
      (errore: Error) => toast.error(`Movimento non duplicato: ${errore.message}`),
    );
  }

  if (inConferma) {
    return <ConfermaEliminazione movimento={movimento} descritto={descritto} onAnnulla={onAnnullaConferma} />;
  }
  return (
    <div className="flex justify-end gap-1 text-muted-foreground group-hover/riga:text-foreground group-focus-within/riga:text-foreground">
      <Button
        ref={(el) => refPulsante("modifica", el)}
        variant="ghost"
        size="sm"
        onClick={onModifica}
        aria-label={`Modifica ${descritto}`}
      >
        Modifica
      </Button>
      <Button variant="ghost" size="sm" onClick={duplicaMovimento} aria-label={`Duplica ${descritto}`}>
        Duplica
      </Button>
      <Button
        ref={(el) => refPulsante("elimina", el)}
        variant="ghost"
        size="sm"
        onClick={onChiediConferma}
        aria-label={`Elimina ${descritto}`}
      >
        Elimina
      </Button>
    </div>
  );
}

function ConfermaEliminazione({
  movimento,
  descritto,
  onAnnulla,
}: {
  movimento: Movimento;
  descritto: string;
  onAnnulla: () => void;
}) {
  const elimina = useEliminaMovimento();
  const conferma = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    conferma.current?.focus();
  }, []);

  function tastiera(evento: KeyboardEvent<HTMLDivElement>) {
    if (evento.key === "Escape") {
      evento.preventDefault();
      onAnnulla();
    }
  }

  function eliminaMovimento() {
    if (elimina.isPending) return;
    // `mutateAsync`, non le callback di `mutate`: la riga sparisce col refetch e
    // le callback di un componente smontato non vengono chiamate.
    elimina
      .mutateAsync(movimento.id)
      .then(
        () => toast.success(`Movimento eliminato: ${formattaImportoConSegno(movimento.importo, movimento.tipo)}`),
        (errore: Error) => toast.error(`Movimento non eliminato: ${errore.message}`),
      )
      .finally(onAnnulla);
  }

  return (
    <div
      role="group"
      aria-label={`Conferma eliminazione ${descritto}`}
      onKeyDown={tastiera}
      className="flex items-center justify-end gap-1"
    >
      <span className="mr-1 text-sm">Eliminare?</span>
      <Button ref={conferma} variant="destructive" size="sm" disabled={elimina.isPending} onClick={eliminaMovimento}>
        Elimina
      </Button>
      <Button variant="ghost" size="sm" onClick={onAnnulla}>
        Annulla
      </Button>
    </div>
  );
}
