import { CircleAlertIcon } from "lucide-react";

import type { VoceMancante } from "@/bindings/VoceMancante";
import { Button } from "@/components/ui/button";
import { Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger } from "@/components/ui/popover";

/**
 * Indicatore «parziale» sotto il Patrimonio netto (o la Variazione) di un
 * periodo, o accanto al nome di una Categoria nelle Statistiche per
 * categoria (con il suo `titolo`): è un bottone (raggiungibile con Tab) che apre l'elenco delle Voci
 * a cui manca il Valore, preceduto dalla `nota` se c'è. Icona e testo, non solo
 * colore: l'importo ha già il suo colore di segno.
 */
export function AvvisoParziale({
  nomePeriodo,
  voci,
  oggetto = "Netto",
  nota,
  titolo = `${oggetto} di ${nomePeriodo} parziale`,
}: {
  nomePeriodo: string;
  voci: VoceMancante[];
  /** Che cosa è parziale. */
  oggetto?: "Netto" | "Variazione";
  nota?: string;
  /** Al posto di «<oggetto> di <nomePeriodo> parziale». */
  titolo?: string;
}) {
  const quante = voci.length === 1 ? "1 voce mancante" : `${voci.length} voci mancanti`;
  return (
    <Popover>
      <PopoverTrigger
        render={
          <Button
            variant="ghost"
            size="xs"
            className="-mr-2 font-normal text-muted-foreground"
            aria-label={voci.length > 0 ? `${titolo}: ${quante}` : titolo}
          />
        }
      >
        <CircleAlertIcon aria-hidden="true" />
        parziale
      </PopoverTrigger>
      <PopoverContent side="top" align="end" className="w-64 text-left font-normal">
        <div className="flex flex-col gap-0.5">
          <PopoverTitle>{titolo}</PopoverTitle>
          {nota && <PopoverDescription>{nota}</PopoverDescription>}
          {voci.length > 0 && (
            <PopoverDescription>
              {nota ? "In questo periodo manca" : "Manca"} il valore di {voci.length === 1 ? "questa voce" : "queste voci"}:
            </PopoverDescription>
          )}
        </div>
        {voci.length > 0 && (
          <ul className="flex list-disc flex-col gap-0.5 pl-5">
            {voci.map((voce) => (
              <li key={voce.id}>{voce.nome}</li>
            ))}
          </ul>
        )}
      </PopoverContent>
    </Popover>
  );
}
