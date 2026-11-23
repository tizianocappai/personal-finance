import type { Tipo } from "@/bindings/Tipo";
import type { VoceCategoria } from "@/bindings/VoceCategoria";
import { ImportoCliccabile } from "@/components/riepilogo/ImportoCliccabile";
import { Badge } from "@/components/ui/badge";
import { ETICHETTA_TIPO, type NomiRiepilogo } from "@/lib/riepilogo";

const TIPI: Tipo[] = ["entrata", "uscita"];

/**
 * Ripartizione per Categoria di un periodo (un mese o l'anno, `mese` null),
 * sotto la riga che la apre. Ordine, importi e quote (anche quella delle
 * Uscite sulle Entrate) arrivano già da `core`;
 * qui si raggruppa solo per Tipo e si disegna la barretta (relativa alla
 * Categoria più grande dello stesso Tipo).
 */
export function RigheCategorie({
  voci,
  anno,
  mese,
  nomi,
}: {
  voci: VoceCategoria[];
  anno: number;
  mese: number | null;
  nomi: NomiRiepilogo;
}) {
  return TIPI.map((tipo) => {
    const delTipo = voci.filter((v) => v.tipo === tipo);
    const massimo = delTipo[0]?.importo;
    if (massimo === undefined) return null;
    return [
      <tr key={tipo} className="bg-muted motion-safe:animate-in motion-safe:fade-in">
        <th
          scope="colgroup"
          colSpan={5}
          className="sticky left-0 bg-muted px-3 pt-2.5 pb-1 pl-10 text-left text-[0.7rem] font-medium tracking-wider text-muted-foreground uppercase"
        >
          {ETICHETTA_TIPO[tipo]}
        </th>
      </tr>,
      ...delTipo.map((voce) => {
        const categoria = nomi.categorie.get(voce.categoriaId);
        const destinazione = { anno, mese, tipo, categoriaId: voce.categoriaId };
        const importo = (
          <ImportoCliccabile centesimi={voce.importo} destinazione={destinazione} nomi={nomi} />
        );
        return (
          <tr
            key={`${tipo}-${voce.categoriaId}`}
            className="border-b border-border/60 bg-muted text-[0.8rem] motion-safe:animate-in motion-safe:fade-in"
          >
            <th scope="row" className="sticky left-0 bg-muted px-3 py-1.5 pl-10 text-left font-normal">
              <span className="inline-flex flex-wrap items-center gap-x-2 gap-y-1">
                <span>{categoria?.nome ?? "Categoria sconosciuta"}</span>
                {categoria?.archiviata && <Badge variant="secondary">Archiviata</Badge>}
                <span
                  aria-hidden="true"
                  className="h-1.5 w-20 overflow-hidden rounded-full"
                >
                  <span
                    className="block h-full rounded-full bg-muted-foreground/40"
                    style={{ width: `${Math.max(5, Math.round((100 * voce.importo) / massimo))}%` }}
                  />
                </span>
              </span>
            </th>
            <td className="px-3 py-1.5 text-right">{tipo === "entrata" && importo}</td>
            <td className="px-3 py-1.5 text-right">{tipo === "uscita" && importo}</td>
            <td colSpan={2} className="px-3 py-1.5 text-left text-xs whitespace-nowrap text-muted-foreground">
              {voce.quota}% delle {ETICHETTA_TIPO[tipo].toLowerCase()}
              {voce.quotaEntrate !== null && (
                <>
                  <span aria-hidden="true"> · </span>
                  <span className="sr-only">, </span>
                  {voce.quotaEntrate}% delle {ETICHETTA_TIPO.entrata.toLowerCase()}
                </>
              )}
            </td>
          </tr>
        );
      }),
    ];
  });
}
