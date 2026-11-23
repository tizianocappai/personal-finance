import type { ReactNode } from "react";

import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import type { Variazione } from "@/bindings/Variazione";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { SparklineNetto } from "@/components/patrimonio/SparklineNetto";
import { coloreSaldo, formattaEuro, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { nomePeriodo } from "@/lib/patrimonio";
import { cn } from "@/lib/utils";

/**
 * I tre riquadri sopra la tabella: Attività, Passività e Patrimonio netto
 * dell'ultimo periodo dell'anno con un netto (`sintesi` di `core`). Ognuno
 * porta la variazione da inizio anno: da dicembre dell'anno prima o, se non ha
 * Valori, dal primo periodo dell'anno con un netto. Il netto porta anche
 * l'avviso se il periodo è parziale e la sparkline dei periodi della vista.
 */
export function RiquadriPatrimonio({ patrimonio }: { patrimonio: PatrimonioAnnuale }) {
  const { sintesi, anno, periodi } = patrimonio;
  if (!sintesi) return <SenzaSintesi patrimonio={patrimonio} />;

  const periodo = periodi[sintesi.periodo];
  // `core` dà sempre la posizione di un periodo esistente.
  if (!periodo) return null;
  const nome = nomePeriodo(periodo);
  const riferimento = aPeriodo(periodo, anno);
  const primo = sintesi.periodoDiPartenza === null ? undefined : periodi[sintesi.periodoDiPartenza];
  // Senza un primo periodo, la partenza è dicembre dell'anno prima.
  const partenza = primo ? aPeriodo(primo, anno) : `a dicembre ${anno - 1}`;

  return (
    <dl className="grid grid-cols-1 gap-3 sm:grid-cols-3">
      <Riquadro titolo="Attività" riferimento={riferimento}>
        <Cifra className="text-entrata">{sintesi.attivita === null ? <SenzaValori /> : formattaEuro(sintesi.attivita)}</Cifra>
        <RigaVariazione variazione={sintesi.variazioneAttivita} partenza={partenza} />
      </Riquadro>
      <Riquadro titolo="Passività" riferimento={riferimento}>
        <Cifra className="text-uscita">{sintesi.passivita === null ? <SenzaValori /> : formattaEuro(sintesi.passivita)}</Cifra>
        {/* Debito che cresce: in rosso. */}
        <RigaVariazione variazione={sintesi.variazionePassivita} partenza={partenza} invertiColore />
      </Riquadro>
      <Riquadro titolo="Patrimonio netto" riferimento={riferimento}>
        <div className="flex items-center justify-between gap-2">
          <Cifra className={coloreSaldo(sintesi.netto)}>{formattaSaldo(sintesi.netto)}</Cifra>
          {sintesi.parziale && <AvvisoParziale nomePeriodo={`${nome} ${anno}`} voci={periodo.vociMancanti} />}
        </div>
        <RigaVariazione variazione={sintesi.variazione} partenza={partenza} />
        <div className="mt-2">
          <SparklineNetto serie={sintesi.serie} nomi={periodi.map(nomePeriodo)} />
        </div>
      </Riquadro>
    </dl>
  );
}

/**
 * «+1.000,00 € (+10,0 %) rispetto a dicembre 2025», col colore del segno
 * (`invertiColore` per le Passività) e «(parziale)» se lo è il periodo o la
 * partenza. Niente senza Variazione.
 */
function RigaVariazione({
  variazione,
  partenza,
  invertiColore = false,
}: {
  variazione: Variazione | null;
  partenza: string;
  invertiColore?: boolean;
}) {
  if (variazione === null) return null;
  const { delta, perMille, parziale } = variazione;
  return (
    <p className="text-sm text-muted-foreground">
      <span className={cn("font-medium tabular-nums", coloreSaldo(invertiColore ? -delta : delta))}>
        {formattaSaldo(delta)}
        {perMille !== null && ` (${formattaPerMilleConSegno(perMille)})`}
      </span>{" "}
      rispetto {partenza}
      {parziale && " (parziale)"}
    </p>
  );
}

/**
 * Stato vuoto quando nessun periodo ha un netto. Distingue i Valori solo in
 * periodi futuri (il netto arriverà) dall'assenza di Valori nei periodi della
 * vista: in vista Trimestre contano solo i mesi di fine trimestre.
 */
function SenzaSintesi({ patrimonio }: { patrimonio: PatrimonioAnnuale }) {
  const { anno, vista, lati } = patrimonio;
  const trimestre = vista === "trimestre";
  // Senza netto in nessun periodo, un Valore mostrato può stare solo in un periodo futuro.
  const soloFuturi = lati.some((l) => l.categorie.some((c) => c.voci.some((v) => v.valori.some((x) => x !== null))));
  const [titolo, testo] = soloFuturi
    ? [
        `Nessun patrimonio netto nel ${anno}`,
        `I valori mostrati sono tutti in ${trimestre ? "trimestri" : "mesi"} futuri: il patrimonio netto di un periodo si calcola quando il periodo arriva.`,
      ]
    : trimestre
      ? [
          `Nessun valore di fine trimestre nel ${anno}`,
          "In vista Trimestre contano solo i valori di marzo, giugno, settembre e dicembre. Fai clic su una cella e inserisci il valore di una voce a fine trimestre. Dal trimestre dopo, «Copia dal trimestre precedente» riporta i valori che non cambiano.",
        ]
      : [
          `Nessun valore nel ${anno}`,
          "Fai clic su una cella della tabella e inserisci il valore di una voce a fine mese. Dal mese dopo, «Copia dal mese precedente» riporta i valori che non cambiano.",
        ];
  return (
    <div className="rounded-xl border border-dashed px-4 py-6 text-center text-muted-foreground">
      <p className="font-medium text-foreground">{titolo}</p>
      <p className="mx-auto mt-1 max-w-prose">{testo}</p>
    </div>
  );
}

/** «a marzo 2026», ma «al 1° trimestre 2026». */
function aPeriodo(periodo: PeriodoPatrimonio, anno: number) {
  return `${periodo.trimestre === null ? "a" : "al"} ${nomePeriodo(periodo).toLowerCase()} ${anno}`;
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
