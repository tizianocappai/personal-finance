import type { ReactNode } from "react";

import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { SparklineNetto } from "@/components/patrimonio/SparklineNetto";
import { nomePeriodo } from "@/components/patrimonio/TabellaPatrimonio";
import { coloreSaldo, formattaEuro, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { cn } from "@/lib/utils";

/**
 * I tre riquadri sopra la tabella: Attività, Passività e Patrimonio netto
 * dell'ultimo periodo dell'anno con un netto (`sintesi` di `core`). Il netto
 * porta la variazione da dicembre dell'anno prima, l'avviso se il periodo è
 * parziale e la sparkline dei periodi della vista.
 */
export function RiquadriPatrimonio({ patrimonio }: { patrimonio: PatrimonioAnnuale }) {
  const { sintesi, anno, periodi } = patrimonio;
  if (!sintesi) {
    return (
      <div className="rounded-xl border border-dashed px-4 py-6 text-center text-muted-foreground">
        <p className="font-medium text-foreground">Nessun valore nel {anno}</p>
        <p className="mx-auto mt-1 max-w-prose">
          Fai clic su una cella della tabella e inserisci il valore di una voce a fine mese. Dal mese dopo, «Copia dal
          mese precedente» riporta i valori che non cambiano.
        </p>
      </div>
    );
  }

  const periodo = periodi[sintesi.periodo];
  // `core` dà sempre la posizione di un periodo esistente.
  if (!periodo) return null;
  const nome = nomePeriodo(periodo);
  // «a marzo 2026», ma «al 1° trimestre 2026».
  const riferimento = `${periodo.trimestre === null ? "a" : "al"} ${nome.toLowerCase()} ${anno}`;

  return (
    <dl className="grid grid-cols-1 gap-3 sm:grid-cols-3">
      <Riquadro titolo="Attività" riferimento={riferimento}>
        <Cifra className="text-entrata">{sintesi.attivita === null ? <SenzaValori /> : formattaEuro(sintesi.attivita)}</Cifra>
      </Riquadro>
      <Riquadro titolo="Passività" riferimento={riferimento}>
        <Cifra className="text-uscita">{sintesi.passivita === null ? <SenzaValori /> : formattaEuro(sintesi.passivita)}</Cifra>
      </Riquadro>
      <Riquadro titolo="Patrimonio netto" riferimento={riferimento}>
        <div className="flex items-center justify-between gap-2">
          <Cifra className={coloreSaldo(sintesi.netto)}>{formattaSaldo(sintesi.netto)}</Cifra>
          {sintesi.parziale && <AvvisoParziale nomePeriodo={`${nome} ${anno}`} voci={periodo.vociMancanti} />}
        </div>
        {sintesi.variazione !== null && (
          <p className="text-sm text-muted-foreground">
            <span className={cn("font-medium tabular-nums", coloreSaldo(sintesi.variazione))}>
              {formattaSaldo(sintesi.variazione)}
              {sintesi.variazionePerMille !== null && ` (${formattaPerMilleConSegno(sintesi.variazionePerMille)})`}
            </span>{" "}
            rispetto a dicembre {anno - 1}
          </p>
        )}
        <div className="mt-2">
          <SparklineNetto serie={sintesi.serie} nomi={periodi.map(nomePeriodo)} />
        </div>
      </Riquadro>
    </dl>
  );
}

function Riquadro({ titolo, riferimento, children }: { titolo: string; riferimento: string; children: ReactNode }) {
  return (
    <div className="flex flex-col rounded-xl border px-4 py-3">
      <dt className="text-sm text-muted-foreground">
        <span className="font-medium text-foreground">{titolo}</span> {riferimento}
      </dt>
      <dd className="mt-1 flex flex-col gap-0.5">{children}</dd>
    </div>
  );
}

function Cifra({ className, children }: { className?: string; children: ReactNode }) {
  return <span className={cn("text-xl font-semibold tabular-nums", className)}>{children}</span>;
}

/** Il lato non ha Valori nel periodo: trattino a schermo, testo per lo screen reader. */
function SenzaValori() {
  return (
    <>
      <span aria-hidden="true" className="text-muted-foreground/50">
        –
      </span>
      <span className="sr-only">nessun valore</span>
    </>
  );
}
