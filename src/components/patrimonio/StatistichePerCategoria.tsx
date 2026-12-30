import type { CategoriaPatrimonioAnnuale } from "@/bindings/CategoriaPatrimonioAnnuale";
import type { EstremoCategoria } from "@/bindings/EstremoCategoria";
import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { SenzaValori } from "@/components/patrimonio/RiquadriPatrimonio";
import { coloreSaldo, formattaEuro, formattaPerMille, formattaPerMilleConSegno, formattaSaldo } from "@/lib/formato";
import { NOMI_LATO, nomePeriodo } from "@/lib/patrimonio";

const ID_TITOLO = "titolo-statistiche-per-categoria";

/**
 * Statistiche per categoria: una riga per Categoria patrimoniale dell'anno,
 * divise tra Attività e Passività, con Valore, Variazione (dalla stessa
 * partenza della Sintesi) e Peso nel periodo della Sintesi del Patrimonio e
 * media, mediana, massimo e minimo sull'anno. Tutto arriva già calcolato da
 * `core`; senza Sintesi non c'è nulla da mostrare: nessun periodo non futuro
 * ha Valori, quindi nemmeno le statistiche annuali.
 */
export function StatistichePerCategoria({ patrimonio }: { patrimonio: PatrimonioAnnuale }) {
  const { sintesi, anno, periodi, lati } = patrimonio;
  const periodo = sintesi ? periodi[sintesi.periodo] : undefined;
  if (!periodo) return null;
  const nome = `${nomePeriodo(periodo)} ${anno}`;
  return (
    <section aria-labelledby={ID_TITOLO} className="flex flex-col gap-2">
      <h2 id={ID_TITOLO} className="text-lg font-semibold tracking-tight">
        Statistiche per categoria
      </h2>
      <div className="relative overflow-x-auto">
        <table className="w-full min-w-3xl border-collapse text-sm tabular-nums">
          <caption className="sr-only">
            Valore, variazione da inizio anno e peso sul lato di ogni categoria patrimoniale, {nome}; media, mediana,
            massimo e minimo nell'anno.
          </caption>
          <thead>
            <tr className="border-b border-foreground text-xs text-muted-foreground">
              <th scope="col" className="sticky left-0 bg-background px-3 py-2 text-left font-medium">
                Categoria
              </th>
              <th scope="col" className="px-3 py-2 text-right font-medium">
                Valore
              </th>
              <th scope="col" className="px-3 py-2 text-right font-medium">
                Variazione
              </th>
              <th scope="col" className="px-3 py-2 text-right font-medium">
                Peso
              </th>
              {["Media", "Mediana", "Massimo", "Minimo"].map((nome) => (
                <th key={nome} scope="col" className="px-3 py-2 text-right font-medium">
                  {nome}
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
                    colSpan={8}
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
                    nome={nome}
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
 * Una Categoria: nome, Valore (con l'avviso se parziale), Variazione (colore
 * del segno invertito per le Passività), Peso e statistiche annuali; trattino
 * dove manca.
 */
function RigaCategoria({
  categoria,
  periodi,
  periodo,
  nome,
  passivita,
}: {
  categoria: CategoriaPatrimonioAnnuale;
  periodi: PeriodoPatrimonio[];
  periodo: PeriodoPatrimonio;
  nome: string;
  passivita: boolean;
}) {
  const { nelPeriodo, statistiche } = categoria;
  const variazione = nelPeriodo?.variazione ?? null;
  const idVoci = new Set(categoria.voci.map((v) => v.id));
  return (
    <tr className="border-b">
      <th scope="row" className="sticky left-0 bg-background px-3 py-2.5 text-left font-medium">
        {categoria.nome}
        {categoria.archiviata && <span className="ml-2 text-xs font-normal text-muted-foreground">(archiviata)</span>}
      </th>
      <td className="px-3 py-2.5 text-right">
        <span className="inline-flex items-center gap-2">
          {nelPeriodo?.parziale && (
            <AvvisoParziale
              nomePeriodo={`${categoria.nome}, ${nome}`}
              oggetto="Valore"
              nota="Anche variazione e peso sono parziali."
              voci={periodo.vociMancanti.filter((v) => idVoci.has(v.id))}
            />
          )}
          {nelPeriodo?.valore == null ? <SenzaValori /> : formattaEuro(nelPeriodo.valore)}
        </span>
      </td>
      <td className="px-3 py-2.5 text-right whitespace-nowrap">
        {variazione === null ? (
          <SenzaValori />
        ) : (
          <>
            <span className={coloreSaldo(passivita ? -variazione.delta : variazione.delta)}>
              {formattaSaldo(variazione.delta)}
              {variazione.perMille !== null && ` (${formattaPerMilleConSegno(variazione.perMille)})`}
            </span>
            {variazione.parziale && <span className="text-muted-foreground"> (parziale)</span>}
          </>
        )}
      </td>
      <td className="px-3 py-2.5 text-right">
        {nelPeriodo?.pesoPerMille == null ? <SenzaValori /> : formattaPerMille(nelPeriodo.pesoPerMille)}
      </td>
      <td className="px-3 py-2.5 text-right">
        {statistiche ? formattaEuro(statistiche.media) : <SenzaValori />}
      </td>
      <td className="px-3 py-2.5 text-right">
        {statistiche ? formattaEuro(statistiche.mediana) : <SenzaValori />}
      </td>
      <CellaEstremo estremo={statistiche?.massimo} periodi={periodi} />
      <CellaEstremo estremo={statistiche?.minimo} periodi={periodi} />
    </tr>
  );
}

/** Massimo o minimo e, abbreviato, il periodo in cui cade (per esteso allo screen reader); trattino senza valore. */
function CellaEstremo({ estremo, periodi }: { estremo: EstremoCategoria | undefined; periodi: PeriodoPatrimonio[] }) {
  const periodo = estremo ? periodi[estremo.periodo] : undefined;
  return (
    <td className="px-3 py-2.5 text-right whitespace-nowrap">
      {!estremo || !periodo ? (
        <SenzaValori />
      ) : (
        <>
          {formattaEuro(estremo.importo)}
          <span aria-hidden="true" className="ml-1.5 text-xs text-muted-foreground">
            · {periodo.trimestre === null ? nomePeriodo(periodo).slice(0, 3).toLowerCase() : `T${periodo.trimestre}`}
          </span>
          <span className="sr-only">, {nomePeriodo(periodo).toLowerCase()}</span>
        </>
      )}
    </td>
  );
}
