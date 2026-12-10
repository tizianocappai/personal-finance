import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon } from "lucide-react";
import { useEffect, useRef, useState, type MouseEvent, type ReactNode } from "react";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { Movimento } from "@/bindings/Movimento";
import { AzioniMovimento } from "@/components/movimenti/AzioniMovimento";
import { CellaInModifica } from "@/components/movimenti/CellaInModifica";
import { RigaModificaMovimento } from "@/components/movimenti/RigaModificaMovimento";
import { Badge } from "@/components/ui/badge";
import { fineEvidenza, useMovimentoEvidenziato } from "@/lib/evidenza";
import { formattaData, formattaImportoConSegno } from "@/lib/formato";
import type { CampoMovimento } from "@/lib/movimento";
import {
  descriviOrdinamento,
  ordinaMovimenti,
  type ColonnaOrdinabile,
  type Ordinamento,
} from "@/lib/ordinamento";
import { cn } from "@/lib/utils";

const COLONNE = 6;

const AIUTO_CELLA = "Doppio clic per modificare";

const INTESTAZIONI: { colonna: ColonnaOrdinabile; etichetta: string; className: string }[] = [
  { colonna: "data", etichetta: "Data", className: "w-24 pr-3" },
  { colonna: "categoria", etichetta: "Categoria", className: "w-40 pr-3" },
  { colonna: "conto", etichetta: "Conto", className: "w-32 pr-3" },
  { colonna: "descrizione", etichetta: "Descrizione", className: "pr-3" },
  { colonna: "importo", etichetta: "Importo", className: "w-32 text-right" },
];

type Attiva =
  | { id: number; azione: "modifica" | "elimina" }
  | { id: number; azione: "cella"; campo: CampoMovimento };

/**
 * Elenco dei Movimenti, ordinati secondo `ordinamento` (clic sulle
 * intestazioni; il predefinito è quello di `core`, dal più recente). Una sola
 * riga alla volta è in modifica (intera o una cella, col doppio clic) o in
 * conferma di eliminazione; alla chiusura il focus torna sul pulsante che l'ha
 * aperta, o sulla tabella. La riga appena salvata viene evidenziata.
 */
export function TabellaMovimenti({
  movimenti,
  categorie,
  conti,
  ordinamento,
  onOrdina,
}: {
  movimenti: Movimento[];
  categorie: Categoria[];
  conti: Conto[];
  ordinamento: Ordinamento;
  onOrdina: (colonna: ColonnaOrdinabile) => void;
}) {
  const perId = new Map(categorie.map((c) => [c.id, c]));
  const contiPerId = new Map(conti.map((c) => [c.id, c]));
  const [attiva, setAttiva] = useState<Attiva | null>(null);
  const evidenziato = useMovimentoEvidenziato();
  const pulsanti = useRef(new Map<string, HTMLButtonElement>());
  const tabella = useRef<HTMLTableElement>(null);
  const daFocalizzare = useRef<Attiva | null>(null);

  useEffect(() => {
    const bersaglio = daFocalizzare.current;
    if (!bersaglio) return;
    daFocalizzare.current = null;
    // Focus già altrove (es. clic su un altro campo mentre una cella salvava): resta lì.
    const attuale = document.activeElement;
    if (attuale && attuale !== document.body && !tabella.current?.contains(attuale)) return;
    // Cella chiusa o riga sparita (eliminata): il focus resta nella tabella invece di perdersi.
    (pulsanti.current.get(`${bersaglio.id}-${bersaglio.azione}`) ?? tabella.current)?.focus();
  });

  // Chiude solo se `quella` è ancora l'attiva: un salvataggio o un'eliminazione
  // può finire dopo che l'utente ha aperto un'altra riga o cella.
  function chiudi(quella: Attiva) {
    setAttiva((corrente) => {
      if (corrente !== quella) return corrente;
      daFocalizzare.current = corrente;
      return null;
    });
  }

  return (
    <div className="relative overflow-x-auto">
      <table ref={tabella} tabIndex={-1} className="w-full min-w-[56rem] table-fixed border-collapse text-sm outline-none">
        <caption className="sr-only">Movimenti, {descriviOrdinamento(ordinamento)}</caption>
        <thead>
          <tr className="border-b border-foreground text-left text-xs text-muted-foreground">
            {INTESTAZIONI.map(({ colonna, etichetta, className }) => (
              <IntestazioneOrdinabile
                key={colonna}
                colonna={colonna}
                ordinamento={ordinamento}
                onOrdina={onOrdina}
                className={className}
              >
                {etichetta}
              </IntestazioneOrdinabile>
            ))}
            <th scope="col" className="w-56 py-2 pl-4 font-medium">
              <span className="sr-only">Azioni</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {ordinaMovimenti(movimenti, ordinamento, categorie, conti).map((m) => {
            const categoria = perId.get(m.categoriaId);
            const conto = m.contoId === null ? undefined : contiPerId.get(m.contoId);
            const attivaQui = attiva?.id === m.id ? attiva : null;
            if (attivaQui?.azione === "modifica") {
              return (
                <RigaModificaMovimento
                  key={m.id}
                  movimento={m}
                  categorie={categorie}
                  conti={conti}
                  colonne={COLONNE}
                  onChiudi={() => chiudi(attivaQui)}
                />
              );
            }

            /** Props di una cella che si modifica col doppio clic. */
            const cella = (campo: CampoMovimento) => {
              const inModifica = attivaQui?.azione === "cella" && attivaQui.campo === campo;
              return {
                editor: inModifica ? (
                  <CellaInModifica
                    movimento={m}
                    campo={campo}
                    categorie={categorie}
                    conti={conti}
                    onChiudi={() => chiudi(attivaQui)}
                  />
                ) : null,
                onApri: () => setAttiva({ id: m.id, azione: "cella", campo }),
              };
            };

            return (
              <tr
                key={m.id}
                data-evidenziato={evidenziato === m.id || undefined}
                onAnimationEnd={evidenziato === m.id ? fineEvidenza : undefined}
                className="group/riga border-b transition-colors last:border-b-0 hover:bg-muted/40 data-evidenziato:animate-[evidenzia-riga_1.6s_ease-out]"
              >
                <CellaModificabile {...cella("data")} className="py-2 pr-3 tabular-nums">
                  {formattaData(m.data)}
                </CellaModificabile>
                <CellaModificabile {...cella("categoria")} className="py-2 pr-3">
                  <span className="flex min-w-0 items-center gap-2">
                    <span className="truncate">{categoria?.nome ?? "—"}</span>
                    {categoria?.archiviata && <Badge variant="secondary">Archiviata</Badge>}
                  </span>
                </CellaModificabile>
                <CellaModificabile {...cella("conto")} className="py-2 pr-3">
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
                </CellaModificabile>
                <CellaModificabile
                  {...cella("descrizione")}
                  className="truncate py-2 pr-3"
                  title={m.descrizione ?? undefined}
                >
                  {m.descrizione ?? <span className="text-muted-foreground">—</span>}
                </CellaModificabile>
                <CellaModificabile
                  {...cella("importo")}
                  className={cn(
                    "py-2 text-right font-medium whitespace-nowrap tabular-nums",
                    m.tipo === "entrata" ? "text-entrata" : "text-uscita",
                  )}
                >
                  <span className="sr-only">{m.tipo === "entrata" ? "Entrata " : "Uscita "}</span>
                  {formattaImportoConSegno(m.importo, m.tipo)}
                </CellaModificabile>
                <td className="py-1 pl-4">
                  <AzioniMovimento
                    movimento={m}
                    inConferma={attivaQui?.azione === "elimina"}
                    onModifica={() => setAttiva({ id: m.id, azione: "modifica" })}
                    onChiediConferma={() => setAttiva({ id: m.id, azione: "elimina" })}
                    onAnnullaConferma={() => attivaQui && chiudi(attivaQui)}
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
    </div>
  );
}

/**
 * Cella che col doppio clic diventa un campo (`editor`). Solo puntatore: da
 * tastiera c'è «Modifica» sulla riga. Il doppio clic non seleziona il testo.
 */
function CellaModificabile({
  editor,
  onApri,
  className,
  title = AIUTO_CELLA,
  children,
}: {
  editor: ReactNode;
  onApri: () => void;
  className: string;
  title?: string;
  children: ReactNode;
}) {
  if (editor) {
    // `py-1` + controllo alto 28px: la riga resta alta uguale.
    return <td className={cn(className, "overflow-visible py-1 text-foreground")}>{editor}</td>;
  }
  return (
    <td
      className={cn(className, "cursor-default")}
      title={title}
      onMouseDown={(e: MouseEvent) => {
        if (e.detail > 1) e.preventDefault();
      }}
      onDoubleClick={onApri}
    >
      {children}
    </td>
  );
}

/**
 * Intestazione con un pulsante che cambia l'ordinamento. Sulla colonna attiva
 * la freccia indica il verso (e `aria-sort` lo dice agli screen reader); sulle
 * altre una freccia neutra compare al passaggio o al focus.
 */
function IntestazioneOrdinabile({
  colonna,
  ordinamento,
  onOrdina,
  className,
  children,
}: {
  colonna: ColonnaOrdinabile;
  ordinamento: Ordinamento;
  onOrdina: (colonna: ColonnaOrdinabile) => void;
  className: string;
  children: string;
}) {
  const attiva = ordinamento.colonna === colonna;
  const Freccia = !attiva ? ArrowUpDownIcon : ordinamento.verso === "asc" ? ArrowUpIcon : ArrowDownIcon;
  const aDestra = colonna === "importo";
  return (
    <th
      scope="col"
      aria-sort={attiva ? (ordinamento.verso === "asc" ? "ascending" : "descending") : undefined}
      className={cn("py-1 font-medium", className)}
    >
      <button
        type="button"
        onClick={() => onOrdina(colonna)}
        className={cn(
          "group -mx-1 inline-flex items-center gap-1 rounded-sm px-1 py-1 outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50",
          aDestra && "flex-row-reverse",
          attiva && "text-foreground",
        )}
      >
        {children}
        <Freccia
          aria-hidden
          className={cn(
            "size-3.5 shrink-0",
            !attiva && "opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100",
          )}
        />
      </button>
    </th>
  );
}
