import { useId } from "react";
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import type { TooltipContentProps } from "recharts";

import type { MeseRiepilogo } from "@/bindings/MeseRiepilogo";
import { MESI } from "@/lib/filtro";
import { formattaEuro, formattaSaldo } from "@/lib/formato";

// Tick dell'asse in euro interi: `0`, `1.500`, `12.000`.
const tick = new Intl.NumberFormat("it-IT", { maximumFractionDigits: 0, useGrouping: "always" });

type Punto = { etichetta: string; mese: MeseRiepilogo; entrate: number; uscite: number };

/**
 * Barre Entrate/Uscite per mese, dai dati del Riepilogo annuale di `core`
 * (nessuna aggregazione qui: solo centesimi → euro per l'asse).
 * Le Uscite sono anche tratteggiate, così le serie non si distinguono solo per
 * colore (verde/rosso è debole per chi ha deficit rosso-verde).
 * La tabella `idTabella` è l'alternativa testuale.
 */
export function GraficoMesi({ anno, mesi, idTabella }: { anno: number; mesi: MeseRiepilogo[]; idTabella: string }) {
  const id = useId();
  const idTitolo = `${id}-titolo`;
  const idTratteggio = `${id}-tratteggio`.replace(/:/g, "");
  const dati: Punto[] = mesi.map((m) => ({
    etichetta: (MESI[m.mese - 1] ?? "").slice(0, 3),
    mese: m,
    entrate: m.entrate / 100,
    uscite: m.uscite / 100,
  }));

  return (
    <figure aria-labelledby={idTitolo} aria-describedby={idTabella} className="flex flex-col gap-3 rounded-xl border px-4 py-3">
      <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
        <figcaption id={idTitolo} className="text-sm font-medium">
          Entrate e Uscite per mese, {anno}
        </figcaption>
        <ul className="flex gap-4 text-xs text-muted-foreground" aria-label="Legenda">
          <li className="flex items-center gap-1.5">
            <svg aria-hidden="true" className="size-3 rounded-[3px]" viewBox="0 0 12 12">
              <rect width="12" height="12" className="fill-entrata" />
            </svg>
            Entrate
          </li>
          <li className="flex items-center gap-1.5">
            <svg aria-hidden="true" className="size-3 rounded-[3px]" viewBox="0 0 12 12">
              <rect width="12" height="12" fill={`url(#${idTratteggio})`} />
            </svg>
            Uscite (tratteggiate)
          </li>
        </ul>
      </div>

      {/* Pattern condiviso da barre e legenda (stesso documento, quindi `url(#…)` funziona tra svg). */}
      <svg aria-hidden="true" width="0" height="0" className="absolute">
        <defs>
          <pattern id={idTratteggio} width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
            <rect width="6" height="6" className="fill-uscita" />
            <line x1="0" y1="0" x2="0" y2="6" strokeWidth="2.5" className="stroke-background/70" />
          </pattern>
        </defs>
      </svg>

      <div className="h-60 w-full">
        <ResponsiveContainer width="100%" height="100%">
          <BarChart data={dati} barGap={2} barCategoryGap="20%" margin={{ top: 4, right: 0, bottom: 0, left: 0 }}>
            <CartesianGrid vertical={false} stroke="var(--border)" />
            <XAxis
              dataKey="etichetta"
              tickLine={false}
              axisLine={{ stroke: "var(--border)" }}
              tick={{ fill: "var(--muted-foreground)", fontSize: 12 }}
              interval={0}
            />
            <YAxis
              tickLine={false}
              axisLine={false}
              width="auto"
              tick={{ fill: "var(--muted-foreground)", fontSize: 12 }}
              tickFormatter={(v: number) => tick.format(v)}
            />
            <Tooltip content={ContenutoTooltip} cursor={{ fill: "var(--muted)" }} isAnimationActive={false} />
            <Bar
              dataKey="entrate"
              name="Entrate"
              fill="var(--entrata)"
              radius={[4, 4, 0, 0]}
              maxBarSize={24}
              isAnimationActive={false}
            />
            <Bar
              dataKey="uscite"
              name="Uscite"
              fill={`url(#${idTratteggio})`}
              radius={[4, 4, 0, 0]}
              maxBarSize={24}
              isAnimationActive={false}
            />
          </BarChart>
        </ResponsiveContainer>
      </div>
      <p className="text-xs text-muted-foreground">Gli stessi importi, per mese, sono nella tabella qui sotto.</p>
    </figure>
  );
}

function ContenutoTooltip({ active, payload }: TooltipContentProps) {
  const punto = payload?.[0]?.payload as Punto | undefined;
  if (!active || !punto) return null;
  const { mese } = punto;
  return (
    <div className="rounded-lg border bg-popover px-3 py-2 text-xs text-popover-foreground shadow-sm">
      <p className="mb-1 font-medium">{MESI[mese.mese - 1]}</p>
      <dl className="grid grid-cols-[auto_auto] gap-x-4 gap-y-0.5 tabular-nums">
        <dt className="text-muted-foreground">Entrate</dt>
        <dd className="text-right">{formattaEuro(mese.entrate)}</dd>
        <dt className="text-muted-foreground">Uscite</dt>
        <dd className="text-right">{formattaEuro(mese.uscite)}</dd>
        <dt className="text-muted-foreground">Saldo</dt>
        <dd className="text-right">{formattaSaldo(mese.saldo)}</dd>
      </dl>
    </div>
  );
}
