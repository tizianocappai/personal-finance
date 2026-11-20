import type { Conto } from "@/bindings/Conto";
import { Badge } from "@/components/ui/badge";

function conteggio(movimenti: number) {
  return `${movimenti} ${movimenti === 1 ? "movimento" : "movimenti"}`;
}

/** Un Conto nell'elenco del tab «Conti»: nome, stato archiviato e n. Movimenti. */
export function RigaConto({ conto }: { conto: Conto }) {
  return (
    <li className="flex min-h-10 flex-wrap items-center gap-x-2 gap-y-1 py-1.5">
      <div className="min-w-32 flex-1">
        <div className="flex items-center gap-2">
          <span className={`truncate ${conto.archiviato ? "text-muted-foreground" : ""}`}>{conto.nome}</span>
          {conto.archiviato && <Badge variant="secondary">Archiviato</Badge>}
        </div>
        <p className="text-xs text-muted-foreground tabular-nums">{conteggio(conto.movimenti)}</p>
      </div>
    </li>
  );
}
