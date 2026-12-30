import type { ReactNode } from "react";

import type { CategoriaPatrimonioAnnuale } from "@/bindings/CategoriaPatrimonioAnnuale";
import type { EstremoCategoria } from "@/bindings/EstremoCategoria";
import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import { PeriodoAbbreviato } from "@/components/pagina/PeriodoAbbreviato";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { ImportoVariazione } from "@/components/patrimonio/ImportoVariazione";
import { SenzaValori } from "@/components/patrimonio/SenzaValori";
import { formattaNumero, formattaPerMille } from "@/lib/formato";
import { NOMI_LATO, nomePeriodo, partenzaSintesi } from "@/lib/patrimonio";

const ID_TITOLO = "titolo-statistiche-per-categoria";

/**
 * Le colonne dopo quella della Categoria, nell'ordine delle celle di
 * `RigaCategoria`, in due gruppi: nel periodo della Sintesi e nell'anno.
 */
const COLONNE_PERIODO = ["Valore", "Variazione", "Peso"] as const;
const COLONNE_ANNO = ["Media", "Mediana", "Massimo", "Minimo"] as const;
const COLONNE = [...COLONNE_PERIODO, ...COLONNE_ANNO];

/**
 * Statistiche per categoria: una riga per Categoria patrimoniale dell'anno,
 * divise tra Attività e Passività, con Valore, Variazione (dalla stessa
 * partenza della Sintesi) e Peso nel periodo della Sintesi del Patrimonio e
 * media, mediana, massimo e minimo sull'anno. Un'intestazione di gruppo dice
 * a schermo il periodo e la partenza della Variazione; gli importi sono senza
 * «€», con la nota «Importi in €». Tutto arriva già calcolato da
 * `core`; senza Sintesi non c'è nulla da mostrare: nessun periodo non futuro
 * ha Valori, quindi nemmeno le statistiche annuali.
 */
export function StatistichePerCategoria({ patrimonio }: { patrimonio: PatrimonioAnnuale }) {
  const { sintesi, anno, periodi, lati } = patrimonio;
  const periodo = sintesi ? periodi[sintesi.periodo] : undefined;
  if (!sintesi || !periodo) return null;
  const nome = `${nomePeriodo(periodo)} ${anno}`;
  const partenza = partenzaSintesi(sintesi, periodi, anno);
  return (
    <section aria-labelledby={ID_TITOLO} className="flex flex-col gap-2">
      <div className="flex items-baseline justify-between gap-4">
        <h2 id={ID_TITOLO} className="text-lg font-semibold tracking-tight">
          Statistiche per categoria
        </h2>
        <p className="text-xs text-muted-foreground">Importi in €</p>
      </div>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-3xl border-collapse text-sm tabular-nums">
          <caption className="sr-only">
            Valore, variazione e peso sul lato di ogni categoria patrimoniale nel periodo della sintesi; media, mediana,
            massimo e minimo nell'anno. Importi in euro.
          </caption>
          <thead>
            <tr className="text-xs">
              <td aria-hidden="true" className="sticky left-0 bg-background" />
              <IntestazioneGruppo colonne={COLONNE_PERIODO.length}>
                {nome} · variazione rispetto {partenza}
              </IntestazioneGruppo>
              <IntestazioneGruppo colonne={COLONNE_ANNO.length}>Nel {anno}</IntestazioneGruppo>
            </tr>
            <tr className="border-b border-foreground text-xs text-muted-foreground">
              <th scope="col" className="sticky left-0 bg-background px-3 py-2 text-left font-medium">
                Categoria
              </th>
              {COLONNE.map((colonna) => (
                <th key={colonna} scope="col" className="px-3 py-2 text-right font-medium">
                  {colonna}
                </th>
              ))}
            </tr>
          </thead>
          {lati
            .filter((l) => l.categorie.length > 0)
            .map((lato) => (
              <tbody key={lato.lato}>
                <tr>
                  <th
                    scope="rowgroup"
                    colSpan={COLONNE.length + 1}
                    className="sticky left-0 bg-background px-3 pt-4 pb-1 text-left text-xs font-semibold tracking-wide text-muted-foreground uppercase"
                  >
                    {NOMI_LATO[lato.lato]}
                  </th>
                </tr>
                {lato.categorie.map((categoria) => (
                  <RigaCategoria
                    key={categoria.id}
                    categoria={categoria}
                    periodi={periodi}
                    periodo={periodo}
                    partenza={partenza}
                    passivita={lato.lato === "passivita"}
                  />
                ))}
              </tbody>
            ))}
        </table>
      </div>
    </section>
  );
}

/**
 * Il nome di un gruppo di colonne, sopra le loro intestazioni; il filetto sotto
 * il nome, rientrato come le celle, mostra quali colonne copre.
 */
function IntestazioneGruppo({ colonne, children }: { colonne: number; children: ReactNode }) {
  return (
    <th scope="colgroup" colSpan={colonne} className="px-3 pt-2 text-left font-medium">
      <span className="block border-b pb-1">{children}</span>
    </th>
  );
}

/**
 * Una Categoria: nome (con un solo avviso «parziale» per tutta la riga),
 * Valore, Variazione (colore del segno invertito per le Passività), Peso e
 * statistiche annuali; trattino dove manca.
 */
function RigaCategoria({
  categoria,
  periodi,
  periodo,
  partenza,
  passivita,
}: {
  categoria: CategoriaPatrimonioAnnuale;
  periodi: PeriodoPatrimonio[];
  periodo: PeriodoPatrimonio;
  partenza: string;
  passivita: boolean;
}) {
  const { nelPeriodo, statistiche } = categoria;
  const variazione = nelPeriodo?.variazione ?? null;
  return (
    <tr className="border-b">
      <th scope="row" className="sticky left-0 bg-background px-3 py-2 text-left font-medium">
        <span className="inline-flex items-center gap-2">
          {categoria.nome}
          {categoria.archiviata && <span className="text-xs font-normal text-muted-foreground">(archiviata)</span>}
          <AvvisoCategoria categoria={categoria} periodo={periodo} nomePeriodo={nomePeriodo(periodo)} partenza={partenza} />
        </span>
      </th>
      <td className="px-3 py-2 text-right font-medium">
        {nelPeriodo?.valore == null ? <SenzaValori /> : formattaNumero(nelPeriodo.valore)}
      </td>
      <td className="px-3 py-2 text-right font-medium whitespace-nowrap">
        {variazione === null ? (
          <SenzaValori />
        ) : (
          <ImportoVariazione variazione={variazione} invertiColore={passivita} valuta={false} />
        )}
      </td>
      <td className="px-3 py-2 text-right whitespace-nowrap">
        {nelPeriodo?.pesoPerMille == null ? <SenzaValori /> : formattaPerMille(nelPeriodo.pesoPerMille)}
      </td>
      <td className="px-3 py-2 text-right font-medium">
        {statistiche ? formattaNumero(statistiche.media) : <SenzaValori />}
      </td>
      <td className="px-3 py-2 text-right font-medium">
        {statistiche ? formattaNumero(statistiche.mediana) : <SenzaValori />}
      </td>
      <CellaEstremo estremo={statistiche?.massimo} periodi={periodi} />
      <CellaEstremo estremo={statistiche?.minimo} periodi={periodi} />
    </tr>
  );
}

/** Massimo o minimo col periodo in cui cade («T1» in vista Trimestre); trattino senza valore. */
function CellaEstremo({ estremo, periodi }: { estremo: EstremoCategoria | undefined; periodi: PeriodoPatrimonio[] }) {
  const periodo = estremo ? periodi[estremo.periodo] : undefined;
  return (
    <td className="px-3 py-2 text-right font-medium whitespace-nowrap">
      {!estremo || !periodo ? (
        <SenzaValori />
      ) : (
        <>
          {formattaNumero(estremo.importo)}
          <PeriodoAbbreviato
            nome={nomePeriodo(periodo)}
            abbreviato={periodo.trimestre === null ? undefined : `T${periodo.trimestre}`}
          />
        </>
      )}
    </td>
  );
}

/**
 * L'unico avviso «parziale» di una Categoria, accanto al nome. Parziale nel
 * periodo: Valore, Variazione e Peso lo sono, con l'elenco delle sue Voci
 * mancanti. Parziale solo alla partenza: lo è soltanto la Variazione. Niente
 * se la Categoria è completa.
 */
function AvvisoCategoria({
  categoria,
  periodo,
  nomePeriodo,
  partenza,
}: {
  categoria: CategoriaPatrimonioAnnuale;
  periodo: PeriodoPatrimonio;
  nomePeriodo: string;
  partenza: string;
}) {
  const { nelPeriodo } = categoria;
  const titolo = `${categoria.nome} parziale`;
  if (nelPeriodo?.parziale) {
    const idVoci = new Set(categoria.voci.map((v) => v.id));
    return (
      <AvvisoParziale
        nomePeriodo={nomePeriodo}
        titolo={titolo}
        nota="Valore, variazione e peso sono parziali."
        voci={periodo.vociMancanti.filter((v) => idVoci.has(v.id))}
      />
    );
  }
  if (nelPeriodo?.variazione?.parziale) {
    return (
      <AvvisoParziale
        nomePeriodo={nomePeriodo}
        titolo={titolo}
        nota={`La variazione è parziale: ${partenza} manca il valore di almeno una voce.`}
        voci={[]}
      />
    );
  }
  return null;
}
