import { useEffect, useRef, useState } from "react";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { Movimento } from "@/bindings/Movimento";
import { AzioniMovimento } from "@/components/movimenti/AzioniMovimento";
import { RigaModificaMovimento } from "@/components/movimenti/RigaModificaMovimento";
import { Badge } from "@/components/ui/badge";
import { formattaData, formattaImportoConSegno } from "@/lib/formato";
import { cn } from "@/lib/utils";

const COLONNE = 6;

type Azione = "modifica" | "elimina";

/**
 * Elenco dei Movimenti nell'ordine dato da `core` (dal più recente). Una sola
 * riga alla volta è in modifica o in conferma di eliminazione; alla chiusura il
 * focus torna sul pulsante che l'ha aperta.
 */
export function TabellaMovimenti({
  movimenti,
  categorie,
  conti,
}: {
  movimenti: Movimento[];
  categorie: Categoria[];
  conti: Conto[];
}) {
  const perId = new Map(categorie.map((c) => [c.id, c]));
  const contiPerId = new Map(conti.map((c) => [c.id, c]));
  const [attiva, setAttiva] = useState<{ id: number; azione: Azione } | null>(null);
  const pulsanti = useRef(new Map<string, HTMLButtonElement>());
  const tabella = useRef<HTMLTableElement>(null);
  const daFocalizzare = useRef<{ id: number; azione: Azione } | null>(null);

  useEffect(() => {
    const bersaglio = daFocalizzare.current;
    if (!bersaglio) return;
    daFocalizzare.current = null;
    // Riga sparita (eliminata): il focus resta nella tabella invece di perdersi.
    (pulsanti.current.get(`${bersaglio.id}-${bersaglio.azione}`) ?? tabella.current)?.focus();
  });

  // Chiude solo se quella riga è ancora l'attiva (un'eliminazione può finire
  // dopo che l'utente ha aperto un'altra riga).
  function chiudi(id: number) {
    setAttiva((corrente) => {
      if (corrente?.id !== id) return corrente;
      daFocalizzare.current = corrente;
      return null;
    });
  }

  return (
    <table ref={tabella} tabIndex={-1} className="w-full table-fixed border-collapse text-sm outline-none">
      <caption className="sr-only">Movimenti, dal più recente</caption>
      <thead>
        <tr className="border-b text-left text-xs text-muted-foreground">
          <th scope="col" className="w-28 py-2 pr-3 font-medium">
            Data
          </th>
          <th scope="col" className="w-48 py-2 pr-3 font-medium">
            Categoria
          </th>
          <th scope="col" className="w-36 py-2 pr-3 font-medium">
            Conto
          </th>
          <th scope="col" className="py-2 pr-3 font-medium">
            Descrizione
          </th>
          <th scope="col" className="w-40 py-2 text-right font-medium">
            Importo
          </th>
          <th scope="col" className="w-44 py-2 pl-3 font-medium">
            <span className="sr-only">Azioni</span>
          </th>
        </tr>
      </thead>
      <tbody>
        {movimenti.map((m) => {
          const categoria = perId.get(m.categoriaId);
          const conto = m.contoId === null ? undefined : contiPerId.get(m.contoId);
          if (attiva?.id === m.id && attiva.azione === "modifica") {
            return (
              <RigaModificaMovimento
                key={m.id}
                movimento={m}
                categorie={categorie}
                conti={conti}
                colonne={COLONNE}
                onChiudi={() => chiudi(m.id)}
              />
            );
          }
          return (
            <tr key={m.id} className="border-b last:border-b-0">
              <td className="py-2 pr-3 tabular-nums">{formattaData(m.data)}</td>
              <td className="py-2 pr-3">
                <span className="flex min-w-0 items-center gap-2">
                  <span className="truncate">{categoria?.nome ?? "—"}</span>
                  {categoria?.archiviata && <Badge variant="secondary">Archiviata</Badge>}
                </span>
              </td>
              <td className="py-2 pr-3">
                {conto ? (
                  <span className="flex min-w-0 items-center gap-2">
                    <span className="truncate" title={conto.nome}>
                      {conto.nome}
                    </span>
                    {conto.archiviato && <Badge variant="secondary">Archiviato</Badge>}
                  </span>
                ) : (
                  // Vuota a vista; chi usa uno screen reader sente «Nessun conto».
                  <span className="sr-only">Nessun conto</span>
                )}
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
              <td className="py-1 pl-3">
                <AzioniMovimento
                  movimento={m}
                  inConferma={attiva?.id === m.id && attiva.azione === "elimina"}
                  onModifica={() => setAttiva({ id: m.id, azione: "modifica" })}
                  onChiediConferma={() => setAttiva({ id: m.id, azione: "elimina" })}
                  onAnnullaConferma={() => chiudi(m.id)}
                  refPulsante={(azione, el) => {
                    const chiave = `${m.id}-${azione}`;
                    if (el) pulsanti.current.set(chiave, el);
                    else pulsanti.current.delete(chiave);
                  }}
                />
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
