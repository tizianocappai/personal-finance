import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

export type Totale = { nome: string; valore: ReactNode; className?: string; nota?: ReactNode };

/**
 * Il periodo scritto grande, allineato a sinistra, e i suoi totali a destra,
 * allineati alla base e con le cifre a bandiera destra. `classeTotali` sposta
 * il bordo destro dei totali (nel Registro: sul bordo della colonna Importo).
 * Sotto il periodo, in piccolo, il dettaglio (anno, numero di movimenti, filtri).
 */
export function PeriodoETotali({
  periodo,
  dettaglio,
  totali,
  classeTotali,
}: {
  periodo: string;
  dettaglio?: ReactNode;
  totali: Totale[];
  classeTotali?: string;
}) {
  return (
    <div className="grid grid-cols-1 items-end gap-x-6 gap-y-5 md:grid-cols-12">
      <div className="md:col-span-4">
        <p className="text-5xl leading-none font-semibold tracking-[-0.04em] lg:text-[4rem]">{periodo}</p>
        {dettaglio && <p className="mt-2 text-sm text-muted-foreground">{dettaglio}</p>}
      </div>
      <dl className={cn("flex flex-wrap gap-x-8 gap-y-4 md:col-span-8 md:justify-end", classeTotali)}>
        {totali.map((t) => (
          <div key={t.nome} className="flex min-w-0 flex-col items-end text-right">
            <dt className="text-xs text-muted-foreground">{t.nome}</dt>
            <dd className={cn("text-xl font-semibold whitespace-nowrap tabular-nums", t.className)}>{t.valore}</dd>
            {t.nota && <dd className="mt-0.5 text-xs text-muted-foreground">{t.nota}</dd>}
          </div>
        ))}
      </dl>
    </div>
  );
}
