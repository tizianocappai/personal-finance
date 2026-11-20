import { useId, useState, type FormEvent, type KeyboardEvent } from "react";
import { toast } from "sonner";

import type { Conto } from "@/bindings/Conto";
import { Button } from "@/components/ui/button";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useConti, useRiassegnaMovimentiConto } from "@/lib/query";

/** Valore del select per «Nessun conto» ("" è il segnaposto «Scegli…»). */
const NESSUN_CONTO = "nessuno";

/** "1 movimento", "3 movimenti". */
export function conteggio(movimenti: number) {
  return `${movimenti} ${movimenti === 1 ? "movimento" : "movimenti"}`;
}

/**
 * Form inline della riga: sposta tutti i Movimenti del Conto su un altro Conto
 * attivo oppure su «Nessun conto». Esc annulla solo il form.
 */
export function RiassegnaConto({ conto, onChiudi }: { conto: Conto; onChiudi: (riassegnati: boolean) => void }) {
  const id = useId();
  const { data: conti = [] } = useConti();
  const destinazioni = conti.filter((c) => !c.archiviato && c.id !== conto.id);
  const [scelta, setScelta] = useState("");
  const [errore, setErrore] = useState<string | null>(null);
  const riassegna = useRiassegnaMovimentiConto();

  function invia(evento: FormEvent) {
    evento.preventDefault();
    const destinazione = scelta === NESSUN_CONTO ? null : destinazioni.find((c) => String(c.id) === scelta);
    if (destinazione === undefined) {
      setErrore("Scegli un conto.");
      return;
    }
    riassegna.mutateAsync({ da: conto.id, a: destinazione?.id ?? null }).then(
      (spostati) => {
        const verso = destinazione ? `su «${destinazione.nome}»` : "su «Nessun conto»";
        toast.success(
          `${spostati === 1 ? "1 movimento spostato" : `${spostati} movimenti spostati`} da «${conto.nome}» ${verso}.`,
        );
        onChiudi(true);
      },
      (e: Error) => toast.error(`Impossibile riassegnare i movimenti: ${e.message}`),
    );
  }

  function tasto(e: KeyboardEvent) {
    // Esc annulla la riassegnazione; la modale resta aperta (vedi Impostazioni).
    if (e.key === "Escape") onChiudi(false);
  }

  return (
    <form onSubmit={invia} onKeyDown={tasto} className="flex flex-col gap-1" noValidate>
      <label htmlFor={`${id}-destinazione`} className="text-xs text-muted-foreground">
        Sposta {conteggio(conto.movimenti)} di «{conto.nome}» su:
      </label>
      <div className="flex gap-1.5">
        <NativeSelect
          id={`${id}-destinazione`}
          className="min-w-0 flex-1"
          value={scelta}
          autoFocus
          aria-invalid={errore ? true : undefined}
          aria-describedby={errore ? `${id}-errore` : undefined}
          onChange={(e) => {
            setScelta(e.target.value);
            setErrore(null);
          }}
        >
          <NativeSelectOption value="">Scegli un conto</NativeSelectOption>
          <NativeSelectOption value={NESSUN_CONTO}>Nessun conto</NativeSelectOption>
          {destinazioni.map((c) => (
            <NativeSelectOption key={c.id} value={c.id}>
              {c.nome}
            </NativeSelectOption>
          ))}
        </NativeSelect>
        <Button type="submit" size="sm" className="h-8" disabled={riassegna.isPending}>
          Sposta
        </Button>
        <Button type="button" variant="ghost" size="sm" className="h-8" onClick={() => onChiudi(false)}>
          Annulla
        </Button>
      </div>
      {errore && (
        <p id={`${id}-errore`} role="alert" className="text-xs text-destructive">
          {errore}
        </p>
      )}
    </form>
  );
}
