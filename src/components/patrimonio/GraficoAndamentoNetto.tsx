import { useId } from "react";
import {
  CartesianGrid,
  Line,
  LineChart,
  ReferenceArea,
  ReferenceLine,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import type { TooltipContentProps, XAxisTickContentProps } from "recharts";

import type { MeseAndamento } from "@/bindings/MeseAndamento";
import { coloreSaldo, formattaEuroInteri, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { nomeMese } from "@/lib/patrimonio";
import { cn } from "@/lib/utils";

/** Fino a quanti mesi l'asse orizzontale ha una tacca per mese; oltre, una per anno. */
const MAX_MESI_CON_TACCA = 24;

/** Un mese sull'asse: `indice` è la posizione nella serie continua di `core`. Importi in centesimi. */
type Punto = { indice: number; mese: MeseAndamento; netto: number | null };

/** «marzo 2026». */
function nomeMeseAnno({ anno, mese }: MeseAndamento): string {
  return `${nomeMese(mese).toLowerCase()} ${anno}`;
}

/**
 * Riassunto per lo screen reader: primo e ultimo mese con netto, con i loro
 * netti, e i mesi del massimo e del minimo (a parità, il primo).
 */
function descrizione(mesi: MeseAndamento[]): string {
  const conNetto = mesi.flatMap((m) => (m.netto === null ? [] : [{ mese: m, netto: m.netto }]));
  const [primo] = conNetto;
  if (!primo) return "Andamento del Patrimonio netto: nessun mese con netto";
  const ultimo = conNetto.at(-1) ?? primo;
  if (conNetto.length === 1) {
    return `Andamento del Patrimonio netto: un solo mese, ${nomeMeseAnno(primo.mese)}: ${formattaSaldo(primo.netto)}`;
  }
  const massimo = conNetto.reduce((a, b) => (b.netto > a.netto ? b : a));
  const minimo = conNetto.reduce((a, b) => (b.netto < a.netto ? b : a));
  return (
    `Andamento del Patrimonio netto. Primo mese, ${nomeMeseAnno(primo.mese)}: ${formattaSaldo(primo.netto)}. ` +
    `Ultimo mese, ${nomeMeseAnno(ultimo.mese)}: ${formattaSaldo(ultimo.netto)}. ` +
    `Massimo, ${nomeMeseAnno(massimo.mese)}: ${formattaSaldo(massimo.netto)}. ` +
    `Minimo, ${nomeMeseAnno(minimo.mese)}: ${formattaSaldo(minimo.netto)}.`
  );
}

/**
 * Andamento del Patrimonio netto su tutti gli anni (`andamento` di `core`,
 * sempre mensile, indipendente dalla Vista): linea tenue interrotta dove un
 * mese non ha Valori (ADR 0004), punto vuoto sui mesi parziali, banda tenue
 * sull'`anno` mostrato nella pagina e zero tratteggiato solo se attraversato.
 * La tabella sotto resta l'alternativa testuale dell'anno.
 */
export function GraficoAndamentoNetto({ mesi, anno }: { mesi: MeseAndamento[]; anno: number }) {
  const idTitolo = `${useId()}-titolo`;
  const dati: Punto[] = mesi.map((mese, indice) => ({ indice, mese, netto: mese.netto }));
  const netti = mesi.flatMap((m) => (m.netto === null ? [] : [m.netto]));
  const attraversaZero = Math.min(...netti) < 0 && Math.max(...netti) > 0;
  const parziali = mesi.some((m) => m.parziale && m.netto !== null);

  const anni = new Map<number, { primo: number; ultimo: number }>();
  dati.forEach(({ indice, mese }) => {
    const estremi = anni.get(mese.anno);
    anni.set(mese.anno, { primo: estremi?.primo ?? indice, ultimo: indice });
  });
  // Serie corta: una tacca per mese, con l'anno sotto il primo mese e sotto gennaio.
  // Serie lunga: un'etichetta per anno, al centro dei suoi mesi.
  const perMese = dati.length <= MAX_MESI_CON_TACCA;
  const tacche = perMese
    ? dati.map((d) => d.indice)
    : [...anni.values()].map(({ primo, ultimo }) => (primo + ultimo) / 2);
  // Con un solo anno la banda coprirebbe tutto il grafico: evidenzia solo se c'è altro da cui distinguerlo.
  const mostrato = anni.size > 1 ? anni.get(anno) : undefined;

  return (
    <figure aria-labelledby={idTitolo} className="flex flex-col gap-3 rounded-xl border px-4 py-3">
      <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
        <figcaption id={idTitolo} className="text-sm font-medium">
          Andamento del Patrimonio netto
        </figcaption>
        <div className="flex items-center gap-4 text-xs text-muted-foreground">
          {parziali && (
            <p className="flex items-center gap-1.5">
              <svg aria-hidden="true" className="size-3" viewBox="0 0 12 12">
                <circle cx="6" cy="6" r="4" strokeWidth="2" className="fill-background stroke-muted-foreground" />
              </svg>
              Mese parziale
            </p>
          )}
          <p>Importi in €</p>
        </div>
      </div>

      <div role="img" aria-label={descrizione(mesi)} className="h-48 w-full">
        <ResponsiveContainer width="100%" height="100%">
          <LineChart data={dati} accessibilityLayer={false} margin={{ top: 8, right: 8, bottom: 0, left: 0 }}>
            <CartesianGrid vertical={false} stroke="var(--border)" />
            {mostrato && (
              <ReferenceArea
                x1={mostrato.primo - 0.5}
                x2={mostrato.ultimo + 0.5}
                fill="var(--muted)"
                fillOpacity={0.6}
                stroke="none"
              />
            )}
            {attraversaZero && <ReferenceLine y={0} stroke="var(--muted-foreground)" strokeDasharray="2 3" />}
            <XAxis
              dataKey="indice"
              type="number"
              domain={[-0.5, dati.length - 0.5]}
              ticks={tacche}
              interval="preserveStartEnd"
              minTickGap={8}
              height={perMese ? 40 : 30}
              tickLine={false}
              axisLine={{ stroke: "var(--border)" }}
              tick={(props: XAxisTickContentProps) => (
                <TaccaAsse
                  key={String(props.payload.value)}
                  x={Number(props.x)}
                  y={Number(props.y)}
                  posizione={Number(props.payload.value)}
                  dati={dati}
                  perMese={perMese}
                />
              )}
            />
            <YAxis
              // La linea mostra la variazione: l'asse segue minimo e massimo e include lo zero solo se attraversato.
              domain={["auto", "auto"]}
              tickLine={false}
              axisLine={false}
              width="auto"
              tick={{ fill: "var(--muted-foreground)", fontSize: 12 }}
              tickFormatter={formattaEuroInteri}
            />
            <Tooltip
              content={ContenutoTooltip}
              cursor={{ stroke: "var(--border)" }}
              isAnimationActive={false}
            />
            <Line
              dataKey="netto"
              name="Patrimonio netto"
              type="linear"
              stroke="var(--muted-foreground)"
              strokeWidth={2}
              connectNulls={false}
              isAnimationActive={false}
              dot={(props: { cx?: number; cy?: number; index?: number }) => (
                <PuntoMese key={props.index} cx={props.cx} cy={props.cy} indice={props.index} dati={dati} />
              )}
              activeDot={{ r: 4, fill: "var(--foreground)", stroke: "var(--background)", strokeWidth: 2 }}
            />
          </LineChart>
        </ResponsiveContainer>
      </div>
    </figure>
  );
}

/**
 * Etichetta dell'asse orizzontale. Per mese: il mese abbreviato (come nel
 * Riepilogo), con l'anno sotto il primo mese della serie e sotto gennaio. Per
 * anno: l'anno, al centro dei suoi mesi.
 */
function TaccaAsse({
  x,
  y,
  posizione,
  dati,
  perMese,
}: {
  x?: number;
  y?: number;
  posizione?: number;
  dati: Punto[];
  perMese: boolean;
}) {
  const punto = posizione === undefined ? undefined : dati[Math.round(posizione)];
  if (!punto || x === undefined || y === undefined) return <g />;
  const { anno, mese } = punto.mese;
  const conAnno = perMese && (punto.indice === 0 || mese === 1);
  return (
    <text x={x} y={y} textAnchor="middle" fill="var(--muted-foreground)" fontSize={12}>
      <tspan x={x} dy="0.9em">
        {perMese ? nomeMese(mese).slice(0, 3) : anno}
      </tspan>
      {conAnno && (
        <tspan x={x} dy="1.3em">
          {anno}
        </tspan>
      )}
    </text>
  );
}

/**
 * Il segno di un mese con netto: vuoto se parziale, pieno se isolato (senza
 * vicini con netto la linea non si vede); nessuno altrove.
 */
function PuntoMese({ cx, cy, indice, dati }: { cx?: number; cy?: number; indice?: number; dati: Punto[] }) {
  const punto = indice === undefined ? undefined : dati[indice];
  if (!punto || punto.netto === null || cx === undefined || cy === undefined) return <g />;
  if (punto.mese.parziale) {
    return <circle cx={cx} cy={cy} r={3.5} strokeWidth={2} className="fill-background stroke-muted-foreground" />;
  }
  const isolato = dati[punto.indice - 1]?.netto == null && dati[punto.indice + 1]?.netto == null;
  if (isolato) return <circle cx={cx} cy={cy} r={3} className="fill-muted-foreground" />;
  return <g />;
}

function ContenutoTooltip({ active, payload }: TooltipContentProps) {
  const punto = payload?.[0]?.payload as Punto | undefined;
  if (!active || !punto) return null;
  const { mese } = punto;
  const { variazione } = mese;
  return (
    <div className="rounded-lg border bg-popover px-3 py-2 text-xs text-popover-foreground shadow-sm">
      <p className="mb-1 font-medium">
        {nomeMeseAnno(mese)}
        {mese.parziale && mese.netto !== null && <span className="ml-1.5 font-normal text-muted-foreground">(parziale)</span>}
      </p>
      <dl className="grid grid-cols-[auto_auto] gap-x-4 gap-y-0.5 tabular-nums">
        <dt className="text-muted-foreground">Patrimonio netto</dt>
        <dd className="text-right">{mese.netto === null ? "nessun valore" : formattaSaldo(mese.netto)}</dd>
        <dt className="text-muted-foreground">Variazione €</dt>
        <dd className={cn("text-right", variazione && coloreSaldo(variazione.delta))}>
          {variazione ? formattaSaldo(variazione.delta) : "–"}
          {variazione?.parziale && <span className="ml-1.5 text-muted-foreground">(parziale)</span>}
        </dd>
        <dt className="text-muted-foreground">Variazione %</dt>
        <dd className={cn("text-right", variazione?.perMille != null && coloreSaldo(variazione.delta))}>
          {variazione?.perMille == null ? "–" : formattaPerMilleConSegno(variazione.perMille)}
        </dd>
      </dl>
    </div>
  );
}
