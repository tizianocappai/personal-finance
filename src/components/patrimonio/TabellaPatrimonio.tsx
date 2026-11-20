import { useEffect, useRef, type ReactNode } from "react";
import { PlusIcon } from "lucide-react";

import type { CategoriaPatrimoniale } from "@/bindings/CategoriaPatrimoniale";
import type { CategoriaPatrimonioAnnuale } from "@/bindings/CategoriaPatrimonioAnnuale";
import type { LatoPatrimonio } from "@/bindings/LatoPatrimonio";
import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import { FormAggiungiVoce } from "@/components/patrimonio/FormAggiungiVoce";
import { Button } from "@/components/ui/button";
import { MESI } from "@/lib/filtro";
import { apriImpostazioni } from "@/lib/impostazioni";
import { NOMI_LATO } from "@/lib/patrimonio";
import { cn } from "@/lib/utils";

/** Quale «+ Aggiungi voce» è aperto: quello di un lato o quello in fondo a una Categoria. */
export type AggiuntaAperta = { lato: LatoPatrimonio["lato"] } | { categoriaId: number } | null;

type Props = {
  patrimonio: PatrimonioAnnuale;
  /** Tutte le Categorie patrimoniali: le attive di un lato sono la scelta dell'intestazione. */
  categorie: CategoriaPatrimoniale[];
  aggiunta: AggiuntaAperta;
  onAggiunta: (aggiunta: AggiuntaAperta) => void;
};

/**
 * Tabella del Patrimonio di un anno: righe = Voci, raggruppate per Categoria
 * patrimoniale e per lato (prima le Attività); colonne = i periodi. La prima
 * colonna resta fissa mentre i mesi scorrono in orizzontale.
 */
export function TabellaPatrimonio({ patrimonio, categorie, aggiunta, onAggiunta }: Props) {
  const colonne = patrimonio.periodi.length + 1;
  return (
    <div className="overflow-x-auto rounded-xl border">
      <table className="w-full border-collapse text-sm tabular-nums">
        <caption className="sr-only">
          Patrimonio {patrimonio.anno}: Valori di fine mese di ogni voce, in euro.
        </caption>
        <thead>
          <tr className="border-b text-xs text-muted-foreground">
            <th scope="col" className="sticky left-0 z-10 min-w-56 bg-background px-3 py-2 text-left font-medium">
              Voce
            </th>
            {patrimonio.periodi.map((periodo) => (
              <IntestazionePeriodo key={periodo.mese} periodo={periodo} />
            ))}
          </tr>
        </thead>
        {patrimonio.lati.map((lato) => (
          <GruppoLato
            key={lato.lato}
            lato={lato}
            colonne={colonne}
            periodi={patrimonio.periodi}
            attive={categorie.filter((c) => c.lato === lato.lato && !c.archiviata)}
            aggiunta={aggiunta}
            onAggiunta={onAggiunta}
          />
        ))}
      </table>
    </div>
  );
}

function IntestazionePeriodo({ periodo }: { periodo: PeriodoPatrimonio }) {
  const nome = MESI[periodo.mese - 1] ?? String(periodo.mese);
  return (
    <th scope="col" className="min-w-24 px-3 py-2 text-right font-medium">
      <span aria-hidden="true">{nome.slice(0, 3)}</span>
      <span className="sr-only">{nome}</span>
    </th>
  );
}

function GruppoLato({
  lato,
  colonne,
  periodi,
  attive,
  aggiunta,
  onAggiunta,
}: {
  lato: LatoPatrimonio;
  colonne: number;
  periodi: PeriodoPatrimonio[];
  attive: CategoriaPatrimoniale[];
  aggiunta: AggiuntaAperta;
  onAggiunta: (aggiunta: AggiuntaAperta) => void;
}) {
  const nome = NOMI_LATO[lato.lato];
  const aperta = aggiunta !== null && "lato" in aggiunta && aggiunta.lato === lato.lato;
  return (
    <tbody className="border-b last:border-b-0">
      <tr className="bg-muted/50">
        <th scope="colgroup" colSpan={colonne} className="p-0 text-left">
          <CellaFissa className="flex-wrap gap-x-3 gap-y-2 py-2">
            <span className="text-xs font-semibold tracking-wide uppercase">{nome}</span>
            {attive.length === 0 ? (
              <span className="text-xs font-normal text-muted-foreground">
                Nessuna categoria patrimoniale attiva tra le {nome}.{" "}
                <button
                  type="button"
                  className="underline underline-offset-2 hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                  onClick={apriImpostazioni}
                >
                  Aggiungine una nelle Impostazioni
                </button>
                , tab «Patrimonio».
              </span>
            ) : (
              <AggiungiVoce
                etichetta={`Aggiungi voce alle ${nome}`}
                aperta={aperta}
                onApri={() => onAggiunta({ lato: lato.lato })}
              >
                <FormAggiungiVoce categoria={{ scelta: attive }} onChiudi={() => onAggiunta(null)} />
              </AggiungiVoce>
            )}
          </CellaFissa>
        </th>
      </tr>
      {lato.categorie.length === 0 ? (
        <tr>
          <td colSpan={colonne} className="p-0">
            <CellaFissa className="py-2 text-muted-foreground">Nessuna voce tra le {nome}.</CellaFissa>
          </td>
        </tr>
      ) : (
        lato.categorie.map((categoria) => (
          <GruppoCategoria
            key={categoria.id}
            categoria={categoria}
            colonne={colonne}
            periodi={periodi}
            aperta={aggiunta !== null && "categoriaId" in aggiunta && aggiunta.categoriaId === categoria.id}
            onAggiunta={onAggiunta}
          />
        ))
      )}
    </tbody>
  );
}

function GruppoCategoria({
  categoria,
  colonne,
  periodi,
  aperta,
  onAggiunta,
}: {
  categoria: CategoriaPatrimonioAnnuale;
  colonne: number;
  periodi: PeriodoPatrimonio[];
  aperta: boolean;
  onAggiunta: (aggiunta: AggiuntaAperta) => void;
}) {
  return (
    <>
      <tr className="border-t">
        <th scope="rowgroup" colSpan={colonne} className="p-0 text-left">
          <CellaFissa className="pt-2.5 pb-1 text-xs font-medium text-muted-foreground">{categoria.nome}</CellaFissa>
        </th>
      </tr>
      {categoria.voci.map((voce) => (
        <tr key={voce.id} className="hover:bg-muted/30">
          <th scope="row" className="sticky left-0 z-10 bg-background px-3 py-1.5 pl-6 text-left font-normal">
            <span className={cn(voce.chiusa && "text-muted-foreground")}>{voce.nome}</span>
          </th>
          {periodi.map((periodo) => (
            <td key={periodo.mese} className="px-3 py-1.5 text-right">
              <span className="sr-only">vuoto</span>
            </td>
          ))}
        </tr>
      ))}
      {!categoria.archiviata && (
        <tr>
          <td colSpan={colonne} className="p-0">
            <CellaFissa className="py-1 pl-4">
              <AggiungiVoce
                etichetta={`Aggiungi voce a «${categoria.nome}»`}
                aperta={aperta}
                onApri={() => onAggiunta({ categoriaId: categoria.id })}
              >
                <FormAggiungiVoce
                  categoria={{ fissa: { id: categoria.id, nome: categoria.nome } }}
                  onChiudi={() => onAggiunta(null)}
                />
              </AggiungiVoce>
            </CellaFissa>
          </td>
        </tr>
      )}
    </>
  );
}

/**
 * Contenuto di una cella che occupa tutta la riga: resta attaccato al bordo
 * sinistro mentre i mesi scorrono.
 */
function CellaFissa({ className, children }: { className?: string; children: ReactNode }) {
  return <div className={cn("sticky left-0 flex w-max items-center px-3", className)}>{children}</div>;
}

/** Bottone «+ Aggiungi voce» che lascia il posto al form; chiuso il form, il focus torna al bottone. */
function AggiungiVoce({
  etichetta,
  aperta,
  onApri,
  children,
}: {
  etichetta: string;
  aperta: boolean;
  onApri: () => void;
  children: ReactNode;
}) {
  const bottone = useRef<HTMLButtonElement>(null);
  const eraAperta = useRef(aperta);
  useEffect(() => {
    // Il bottone riappare quando il form si chiude: il focus torna lì.
    if (eraAperta.current && !aperta) bottone.current?.focus();
    eraAperta.current = aperta;
  }, [aperta]);
  if (aperta) return children;
  return (
    <Button
      ref={bottone}
      variant="ghost"
      size="sm"
      className="text-muted-foreground"
      aria-label={etichetta}
      onClick={onApri}
    >
      <PlusIcon aria-hidden="true" />
      Aggiungi voce
    </Button>
  );
}
