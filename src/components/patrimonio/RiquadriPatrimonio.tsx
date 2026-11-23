import type { ReactNode } from "react";

import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { SparklineNetto } from "@/components/patrimonio/SparklineNetto";
import { coloreSaldo, formattaEuro, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { nomePeriodo } from "@/lib/patrimonio";
import { cn } from "@/lib/utils";

/**
 * I quattro riquadri sopra la tabella: Attività, Passività, Patrimonio netto e
 * Variazione da inizio anno dell'ultimo periodo dell'anno con un netto
 * (`sintesi` di `core`). Il netto porta anche la variazione, l'avviso se il
 * periodo è parziale e la sparkline dei periodi della vista. La variazione
 * parte da dicembre dell'anno prima o, se non ha Valori, dal primo periodo
 * dell'anno con un netto.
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
  // La parzialità di dicembre dell'anno prima non arriva da `core`: conta solo quella del primo periodo.
  const parziale = sintesi.parziale || (primo?.parziale ?? false);

  return (
    <dl className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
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
            rispetto {partenza}
          </p>
        )}
        <div className="mt-2">
          <SparklineNetto serie={sintesi.serie} nomi={periodi.map(nomePeriodo)} />
        </div>
      </Riquadro>
      <Riquadro titolo="Variazione da inizio anno" riferimento={riferimento}>
        {sintesi.variazione === null ? (
          <>
            <Cifra>
              <SenzaValori />
            </Cifra>
            <p className="text-sm text-muted-foreground">
              Serve un netto a dicembre {anno - 1} o in un {periodo.trimestre === null ? "mese" : "trimestre"}{" "}
              precedente del {anno}.
            </p>
          </>
        ) : (
          <>
            <div className="flex items-center justify-between gap-2">
              <Cifra className={coloreSaldo(sintesi.variazione)}>{formattaSaldo(sintesi.variazione)}</Cifra>
              {parziale && (
                <AvvisoParziale
                  nomePeriodo={`${nome} ${anno}`}
                  voci={periodo.vociMancanti}
                  oggetto="Variazione"
                  nota="Il netto di questo periodo o di quello di partenza è parziale: la variazione può cambiare quando completi i valori."
                />
              )}
            </div>
            <p className="text-sm text-muted-foreground">
              {sintesi.variazionePerMille !== null && (
                <>
                  <span className={cn("font-medium tabular-nums", coloreSaldo(sintesi.variazione))}>
                    {formattaPerMilleConSegno(sintesi.variazionePerMille)}
                  </span>{" "}
                </>
              )}
              rispetto {partenza}
            </p>
          </>
        )}
      </Riquadro>
    </dl>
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
