import { useRef } from "react";
import { CopyIcon } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { chiaveCella, evidenziaValori } from "@/lib/evidenza";
import { MESI } from "@/lib/filtro";
import { useCopiaDalMesePrecedente } from "@/lib/query";

type Props = {
  anno: number;
  /** Mese di destinazione (1–12). */
  mese: number;
  /** Nome del mese di destinazione, per lo screen reader. */
  nomePeriodo: string;
};

/**
 * «Copia dal mese precedente» nell'intestazione di un mese: riempie le celle
 * vuote con i Valori del mese prima (dicembre dell'anno prima per gennaio).
 * La tabella lo mostra solo se c'è qualcosa da copiare; dopo la copia le
 * celle copiate si evidenziano e un toast dice quante sono. Il bottone
 * sparisce con la copia: il focus resta sull'intestazione del mese.
 */
export function CopiaDalMesePrecedente({ anno, mese, nomePeriodo }: Props) {
  const copia = useCopiaDalMesePrecedente();
  const bottone = useRef<HTMLButtonElement>(null);
  const sorgente = mese === 1 ? `dicembre ${anno - 1}` : (MESI[mese - 2] ?? String(mese - 1)).toLowerCase();
  const etichetta = `Copia dal mese precedente (${sorgente}) in ${nomePeriodo.toLowerCase()}`;

  function copiaValori() {
    const intestazione = bottone.current?.closest<HTMLElement>("th");
    // `mutateAsync`: dopo il refetch il bottone non c'è più.
    copia.mutateAsync({ anno, mese }).then(
      (voci) => {
        intestazione?.focus();
        evidenziaValori(voci.map((voceId) => chiaveCella(voceId, anno, mese)));
        if (voci.length === 0) toast.info("Nessun Valore da copiare.");
        else
          toast.success(
            voci.length === 1
              ? `1 Valore copiato da ${sorgente}.`
              : `${voci.length} Valori copiati da ${sorgente}.`,
          );
      },
      (e: Error) => toast.error(`Impossibile copiare i Valori: ${e.message}`),
    );
  }

  return (
    <Button
      ref={bottone}
      type="button"
      variant="ghost"
      size="icon-xs"
      aria-label={etichetta}
      title={etichetta}
      disabled={copia.isPending}
      className="text-muted-foreground hover:text-foreground"
      onClick={copiaValori}
    >
      <CopyIcon aria-hidden="true" />
    </Button>
  );
}
