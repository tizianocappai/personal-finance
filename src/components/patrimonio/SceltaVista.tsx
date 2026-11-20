import { useId } from "react";

import type { Vista } from "@/bindings/Vista";
import { NOMI_VISTA, VISTE } from "@/lib/patrimonio";

/**
 * Interruttore «Mese | Trimestre»: due radio nascosti nello stile segmentato
 * del Tipo di «Nuovo movimento». Le frecce passano da una vista all'altra.
 */
export function SceltaVista({ vista, onCambia }: { vista: Vista; onCambia: (vista: Vista) => void }) {
  const nome = useId();
  return (
    <fieldset className="flex items-center gap-2">
      <legend className="sr-only">Vista</legend>
      <div className="inline-flex h-8 w-fit rounded-lg border bg-muted p-0.5">
        {VISTE.map((v) => (
          <label
            key={v}
            className="relative flex cursor-pointer items-center rounded-md px-3 text-sm text-muted-foreground transition-colors select-none hover:text-foreground has-checked:bg-background has-checked:font-medium has-checked:text-foreground has-checked:shadow-xs has-focus-visible:ring-3 has-focus-visible:ring-ring/50 motion-reduce:transition-none"
          >
            <input
              type="radio"
              name={nome}
              value={v}
              checked={vista === v}
              onChange={() => onCambia(v)}
              className="sr-only"
            />
            {NOMI_VISTA[v]}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
