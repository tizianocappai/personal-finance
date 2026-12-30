import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import type { Variazione } from "@/bindings/Variazione";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { PeriodoETotali } from "@/components/pagina/PeriodoETotali";
import { coloreSaldo, formattaEuro, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { nomePeriodo } from "@/lib/patrimonio";
import { cn } from "@/lib/utils";

/**
 * I tre totali sopra la tabella, sotto il nome del periodo: Attività, Passività e Patrimonio netto
 * dell'ultimo periodo dell'anno con un netto (`sintesi` di `core`). Ognuno
 * porta la variazione da inizio anno: da dicembre dell'anno prima o, se non ha
 * Valori, dal primo periodo dell'anno con un netto. Il netto porta anche
 * l'avviso se il periodo è parziale.
 */
export function RiquadriPatrimonio({ patrimonio }: { patrimonio: PatrimonioAnnuale }) {
  const { sintesi, anno, periodi } = patrimonio;
  if (!sintesi) return <SenzaSintesi patrimonio={patrimonio} />;

  const periodo = periodi[sintesi.periodo];
  // `core` dà sempre la posizione di un periodo esistente.
  if (!periodo) return null;
  const nome = nomePeriodo(periodo);
  const primo = sintesi.periodoDiPartenza === null ? undefined : periodi[sintesi.periodoDiPartenza];
  // Senza un primo periodo, la partenza è dicembre dell'anno prima.
  const partenza = primo ? aPeriodo(primo, anno) : `a dicembre ${anno - 1}`;

  return (
    <PeriodoETotali
      periodo={nome}
      dettaglio={`${anno} · ultimo periodo con valori`}
      totali={[
        {
          nome: "Attività",
          valore: sintesi.attivita === null ? <SenzaValori /> : formattaEuro(sintesi.attivita),
          className: "text-entrata",
          nota: <RigaVariazione variazione={sintesi.variazioneAttivita} partenza={partenza} />,
        },
        {
          nome: "Passività",
          valore: sintesi.passivita === null ? <SenzaValori /> : formattaEuro(sintesi.passivita),
          className: "text-uscita",
          // Debito che cresce: in rosso.
          nota: <RigaVariazione variazione={sintesi.variazionePassivita} partenza={partenza} invertiColore />,
        },
        {
          nome: "Patrimonio netto",
          valore: (
            <span className="inline-flex items-center gap-2">
              {sintesi.parziale && <AvvisoParziale nomePeriodo={`${nome} ${anno}`} voci={periodo.vociMancanti} />}
              {formattaSaldo(sintesi.netto)}
            </span>
          ),
          nota: <RigaVariazione variazione={sintesi.variazione} partenza={partenza} />,
        },
      ]}
    />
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
    <>
      <span className={cn("font-semibold tabular-nums", coloreSaldo(invertiColore ? -delta : delta))}>
        {formattaSaldo(delta)}
        {perMille !== null && ` (${formattaPerMilleConSegno(perMille)})`}
      </span>
      <span className="block">
        rispetto {partenza}
        {parziale && " (parziale)"}
      </span>
    </>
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
    <div className="py-6 text-center text-muted-foreground">
      <p className="font-semibold text-foreground">{titolo}</p>
      <p className="mx-auto mt-1 max-w-prose">{testo}</p>
    </div>
  );
}

/** «a marzo 2026», ma «al 1° trimestre 2026». */
function aPeriodo(periodo: PeriodoPatrimonio, anno: number) {
  return `${periodo.trimestre === null ? "a" : "al"} ${nomePeriodo(periodo).toLowerCase()} ${anno}`;
}

/** Il lato non ha Valori nel periodo: trattino a schermo, testo per lo screen reader. */
export function SenzaValori() {
  return (
    <>
      <span aria-hidden="true" className="text-muted-foreground/50">
        –
      </span>
      <span className="sr-only">nessun valore</span>
    </>
  );
}
