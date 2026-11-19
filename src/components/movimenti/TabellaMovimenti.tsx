import type { Categoria } from "@/bindings/Categoria";
import type { Movimento } from "@/bindings/Movimento";
import { Badge } from "@/components/ui/badge";
import { formattaData, formattaImportoConSegno } from "@/lib/formato";
import { cn } from "@/lib/utils";

/** Elenco dei Movimenti nell'ordine dato da `core` (dal più recente). */
export function TabellaMovimenti({ movimenti, categorie }: { movimenti: Movimento[]; categorie: Categoria[] }) {
  const perId = new Map(categorie.map((c) => [c.id, c]));

  return (
    <table className="w-full table-fixed border-collapse text-sm">
      <caption className="sr-only">Movimenti, dal più recente</caption>
      <thead>
        <tr className="border-b text-left text-xs text-muted-foreground">
          <th scope="col" className="w-28 py-2 pr-3 font-medium">
            Data
          </th>
          <th scope="col" className="w-48 py-2 pr-3 font-medium">
            Categoria
          </th>
          <th scope="col" className="py-2 pr-3 font-medium">
            Descrizione
          </th>
          <th scope="col" className="w-40 py-2 text-right font-medium">
            Importo
          </th>
        </tr>
      </thead>
      <tbody>
        {movimenti.map((m) => {
          const categoria = perId.get(m.categoriaId);
          return (
            <tr key={m.id} className="border-b last:border-b-0">
              <td className="py-2 pr-3 tabular-nums">{formattaData(m.data)}</td>
              <td className="py-2 pr-3">
                <span className="flex min-w-0 items-center gap-2">
                  <span className="truncate">{categoria?.nome ?? "—"}</span>
                  {categoria?.archiviata && <Badge variant="secondary">Archiviata</Badge>}
                </span>
              </td>
              <td className="truncate py-2 pr-3" title={m.descrizione ?? undefined}>
                {m.descrizione ?? <span className="text-muted-foreground">—</span>}
              </td>
              <td
                className={cn(
                  "py-2 text-right font-medium whitespace-nowrap tabular-nums",
                  m.tipo === "entrata" ? "text-entrata" : "text-uscita",
                )}
              >
                <span className="sr-only">{m.tipo === "entrata" ? "Entrata " : "Uscita "}</span>
                {formattaImportoConSegno(m.importo, m.tipo)}
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
