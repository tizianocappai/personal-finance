import { useRef } from "react";
import { CopyIcon } from "lucide-react";
import { toast } from "sonner";

import type { Vista } from "@/bindings/Vista";
import { Button } from "@/components/ui/button";
import { chiaveCella, evidenziaValori } from "@/lib/evidenza";
import { MESI } from "@/lib/filtro";
import { useCopiaDalMesePrecedente, useCopiaDalTrimestrePrecedente } from "@/lib/query";

type Props = {
  anno: number;
  /** Mese di destinazione (1–12): in vista Trimestre, l'ultimo mese del trimestre. */
  mese: number;
  /** La vista della tabella: decide se si copia dal mese o dal trimestre precedente. */
  vista: Vista;
  /** Nome del periodo di destinazione, per lo screen reader. */
  nomePeriodo: string;
};

/**
 * «Copia dal mese precedente» nell'intestazione di un mese: riempie le celle
 * vuote con i Valori del mese prima (dicembre dell'anno prima per gennaio).
 * In vista Trimestre è «Copia dal trimestre precedente»: dall'ultimo mese del
 * trimestre prima (dicembre dell'anno prima per il primo) all'ultimo mese di
 * questo. La tabella lo mostra solo se c'è qualcosa da copiare; dopo la copia
 * le celle copiate si evidenziano e un toast dice quante sono. Il bottone
 * sparisce con la copia: il focus resta sull'intestazione del periodo.
 */
export function CopiaDalPeriodoPrecedente({ anno, mese, vista, nomePeriodo }: Props) {
  const copiaMese = useCopiaDalMesePrecedente();
  const copiaTrimestre = useCopiaDalTrimestrePrecedente();
  const copia = vista === "mese" ? copiaMese : copiaTrimestre;
  const bottone = useRef<HTMLButtonElement>(null);
  const { azione, sorgente, daSorgente } =
    vista === "mese" ? descriviMese(anno, mese) : descriviTrimestre(anno, mese / 3);
  const etichetta = `${azione} (${sorgente}) in ${nomePeriodo.toLowerCase()}`;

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
            voci.length === 1 ? `1 Valore copiato ${daSorgente}.` : `${voci.length} Valori copiati ${daSorgente}.`,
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

function descriviMese(anno: number, mese: number) {
  const sorgente = mese === 1 ? `dicembre ${anno - 1}` : (MESI[mese - 2] ?? String(mese - 1)).toLowerCase();
  return { azione: "Copia dal mese precedente", sorgente, daSorgente: `da ${sorgente}` };
}

function descriviTrimestre(anno: number, trimestre: number) {
  const sorgente = trimestre === 1 ? `4° trimestre ${anno - 1}` : `${trimestre - 1}° trimestre`;
  return { azione: "Copia dal trimestre precedente", sorgente, daSorgente: `dal ${sorgente}` };
}
