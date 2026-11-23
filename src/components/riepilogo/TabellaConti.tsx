import type { FiltroConto } from "@/bindings/FiltroConto";
import type { VoceConto } from "@/bindings/VoceConto";
import { ImportoCliccabile } from "@/components/riepilogo/ImportoCliccabile";
import { coloreSaldo, formattaNumeroConSegno } from "@/lib/formato";
import type { NomiRiepilogo } from "@/lib/riepilogo";
import { cn } from "@/lib/utils";

const ID_TITOLO = "titolo-per-conto";

/**
 * Sezione «Per conto»: Entrate, Uscite e Saldo dell'anno per Conto. Voci e
 * ordine arrivano già da `core` («Senza conto» per ultima). Nascosta se
 * nessun Movimento dell'anno ha un Conto.
 */
export function TabellaConti({
  anno,
  voci,
  nomi,
}: {
  anno: number;
  voci: VoceConto[];
  nomi: NomiRiepilogo;
}) {
  if (voci.every((v) => v.contoId === null)) return null;
  return (
    <section aria-labelledby={ID_TITOLO} className="flex flex-col gap-2">
      <h2 id={ID_TITOLO} className="text-lg font-semibold tracking-tight">
        Per conto
      </h2>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-md border-collapse text-sm tabular-nums">
          <caption className="sr-only">Totali {anno} per conto, importi in euro.</caption>
          <thead>
            <tr className="border-b text-xs text-muted-foreground">
              <th scope="col" className="sticky left-0 bg-background px-3 py-2 text-left font-medium">
                Conto
              </th>
              {["Entrate", "Uscite", "Saldo"].map((nome) => (
                <th key={nome} scope="col" className="px-3 py-2 text-right font-medium">
                  {nome}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {voci.map((voce) => (
              <RigaVoceConto key={voce.contoId ?? "senza"} anno={anno} voce={voce} nomi={nomi} />
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}

/** Una voce della sezione «Per conto»: nome del Conto (o «Senza conto») e importi. */
function RigaVoceConto({ anno, voce, nomi }: { anno: number; voce: VoceConto; nomi: NomiRiepilogo }) {
  const conto: FiltroConto =
    voce.contoId === null ? { tipo: "senzaConto" } : { tipo: "conto", id: voce.contoId };
  const dati = voce.contoId === null ? null : nomi.conti.get(voce.contoId);
  return (
    <tr className="border-b">
      <th scope="row" className="sticky left-0 bg-background px-3 py-2.5 text-left font-medium">
        {voce.contoId === null ? (
          <span className="text-muted-foreground">Senza conto</span>
        ) : (
          <>
            {dati?.nome ?? "Conto sconosciuto"}
            {dati?.archiviato && <span className="ml-2 text-xs font-normal text-muted-foreground">(archiviato)</span>}
          </>
        )}
      </th>
      <td className="px-3 py-2.5 text-right">
        <ImportoCliccabile
          centesimi={voce.entrate}
          destinazione={{ anno, tipo: "entrata", conto }}
          nomi={nomi}
          className="text-entrata"
        />
      </td>
      <td className="px-3 py-2.5 text-right">
        <ImportoCliccabile
          centesimi={voce.uscite}
          destinazione={{ anno, tipo: "uscita", conto }}
          nomi={nomi}
          className="text-uscita"
        />
      </td>
      <td className={cn("px-3 py-2.5 text-right", coloreSaldo(voce.saldo))}>
        {formattaNumeroConSegno(voce.saldo)}
      </td>
    </tr>
  );
}
