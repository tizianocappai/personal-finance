import type { Statistica } from "@/bindings/Statistica";
import type { StatisticheMensili } from "@/bindings/StatisticheMensili";
import { Trattino } from "@/components/riepilogo/ImportoCliccabile";
import { MESI } from "@/lib/filtro";
import { coloreSaldo, formattaNumero, formattaNumeroConSegno } from "@/lib/formato";
import { cn } from "@/lib/utils";

/** Il valore di una riga: l'importo e, per Max e Min, il mese (1–12) in cui cade. */
type Valore = { importo: number; mese?: number };

const RIGHE: readonly { nome: string; valore: (s: Statistica) => Valore }[] = [
  { nome: "Media", valore: (s) => ({ importo: s.media }) },
  { nome: "Mediana", valore: (s) => ({ importo: s.mediana }) },
  { nome: "Max", valore: (s) => s.massimo },
  { nome: "Min", valore: (s) => s.minimo },
];

/**
 * Le Statistiche mensili nel piede del Riepilogo annuale: un'etichetta con i
 * mesi chiusi considerati e le righe Media, Mediana, Max, Min allineate a
 * Entrate, Uscite e Saldo. Il Progressivo resta vuoto. Senza mesi chiusi,
 * trattini.
 */
export function RigheStatistiche({ statistiche }: { statistiche: StatisticheMensili | null }) {
  return (
    <>
      <tr>
        <td colSpan={5} className="sticky left-0 bg-background px-3 pt-4 pb-1 text-xs font-medium text-muted-foreground">
          Statistiche mensili{" "}
          <span className="font-normal">
            ·{" "}
            {statistiche
              ? `su ${statistiche.mesiChiusi} ${statistiche.mesiChiusi === 1 ? "mese chiuso" : "mesi chiusi"}`
              : "nessun mese chiuso"}
          </span>
        </td>
      </tr>
      {RIGHE.map(({ nome, valore }) => {
        const saldo = statistiche && valore(statistiche.saldo);
        return (
          <tr key={nome} className="border-b last:border-b-0">
            <th
              scope="row"
              className="sticky left-0 bg-background px-3 py-2 text-left font-normal whitespace-nowrap text-muted-foreground"
            >
              {nome}
            </th>
            <Cella className="text-entrata" valore={statistiche && valore(statistiche.entrate)} formatta={formattaNumero} />
            <Cella className="text-uscita" valore={statistiche && valore(statistiche.uscite)} formatta={formattaNumero} />
            <Cella className={saldo ? coloreSaldo(saldo.importo) : undefined} valore={saldo} formatta={formattaNumeroConSegno} />
            <td />
          </tr>
        );
      })}
    </>
  );
}

/** Importo e, per Max e Min, il mese abbreviato (per esteso allo screen reader); trattino senza valore. */
function Cella({
  className,
  valore,
  formatta,
}: {
  className?: string;
  valore: Valore | null;
  formatta: (centesimi: number) => string;
}) {
  const mese = valore?.mese === undefined ? null : (MESI[valore.mese - 1] ?? String(valore.mese));
  return (
    <td className={cn("px-3 py-2 text-right", className)}>
      {valore === null ? (
        <Trattino />
      ) : (
        <>
          {formatta(valore.importo)}
          {mese && (
            <>
              <span aria-hidden="true" className="ml-1.5 text-xs text-muted-foreground">
                · {mese.slice(0, 3).toLowerCase()}
              </span>
              <span className="sr-only">, {mese.toLowerCase()}</span>
            </>
          )}
        </>
      )}
    </td>
  );
}
