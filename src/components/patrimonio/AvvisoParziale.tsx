import { CircleAlertIcon } from "lucide-react";

import type { VoceMancante } from "@/bindings/VoceMancante";
import { Button } from "@/components/ui/button";
import { Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger } from "@/components/ui/popover";

/**
 * Indicatore «parziale» sotto il Patrimonio netto di un periodo: è un bottone
 * (raggiungibile con Tab) che apre l'elenco delle Voci a cui manca il Valore.
 * Icona e testo, non solo colore: il netto ha già il suo colore di segno.
 */
export function AvvisoParziale({ nomePeriodo, voci }: { nomePeriodo: string; voci: VoceMancante[] }) {
  const quante = voci.length === 1 ? "1 voce mancante" : `${voci.length} voci mancanti`;
  return (
    <Popover>
      <PopoverTrigger
        render={
          <Button
            variant="ghost"
            size="xs"
            className="-mr-2 font-normal text-muted-foreground"
            aria-label={`Netto di ${nomePeriodo} parziale: ${quante}`}
          />
        }
      >
        <CircleAlertIcon aria-hidden="true" />
        parziale
      </PopoverTrigger>
      <PopoverContent side="top" align="end" className="w-64 text-left font-normal">
        <div className="flex flex-col gap-0.5">
          <PopoverTitle>Netto di {nomePeriodo} parziale</PopoverTitle>
          <PopoverDescription>Manca il valore di {voci.length === 1 ? "questa voce" : "queste voci"}:</PopoverDescription>
        </div>
        <ul className="flex list-disc flex-col gap-0.5 pl-5">
          {voci.map((voce) => (
            <li key={voce.id}>{voce.nome}</li>
          ))}
        </ul>
      </PopoverContent>
    </Popover>
  );
}
