import type { CategoriaPatrimonioAnnuale } from "@/bindings/CategoriaPatrimonioAnnuale";
import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { SenzaValori } from "@/components/patrimonio/RiquadriPatrimonio";
import { formattaEuro, formattaPerMille } from "@/lib/formato";
import { NOMI_LATO, nomePeriodo } from "@/lib/patrimonio";

const ID_TITOLO = "titolo-statistiche-per-categoria";

/**
 * Statistiche per categoria: una riga per Categoria patrimoniale dell'anno,
 * divise tra Attività e Passività, con Valore e Peso nel periodo della
 * Sintesi del Patrimonio. Tutto arriva già calcolato da `core`; senza Sintesi
 * non c'è nulla da mostrare.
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
        <table className="w-full min-w-sm border-collapse text-sm tabular-nums">
          <caption className="sr-only">Valore e peso sul lato di ogni categoria patrimoniale, {nome}.</caption>
          <thead>
            <tr className="border-b border-foreground text-xs text-muted-foreground">
              <th scope="col" className="sticky left-0 bg-background px-3 py-2 text-left font-medium">
                Categoria
              </th>
              <th scope="col" className="px-3 py-2 text-right font-medium">
                Valore
              </th>
              <th scope="col" className="px-3 py-2 text-right font-medium">
                Peso
              </th>
            </tr>
          </thead>
          {lati
            .filter((l) => l.categorie.length > 0)
            .map((lato) => (
              <tbody key={lato.lato}>
                <tr>
                  <th
                    scope="rowgroup"
                    colSpan={3}
                    className="sticky left-0 bg-background px-3 pt-4 pb-1 text-left text-xs font-semibold tracking-wide text-muted-foreground uppercase"
                  >
                    {NOMI_LATO[lato.lato]}
                  </th>
                </tr>
                {lato.categorie.map((categoria) => (
                  <RigaCategoria key={categoria.id} categoria={categoria} periodo={periodo} nome={nome} />
                ))}
              </tbody>
            ))}
        </table>
      </div>
    </section>
  );
}

/** Una Categoria: nome, Valore (con l'avviso se parziale) e Peso; trattino dove manca. */
function RigaCategoria({
  categoria,
  periodo,
  nome,
}: {
  categoria: CategoriaPatrimonioAnnuale;
  periodo: PeriodoPatrimonio;
  nome: string;
}) {
  const sintesi = categoria.sintesi;
  const idVoci = new Set(categoria.voci.map((v) => v.id));
  return (
    <tr className="border-b">
      <th scope="row" className="sticky left-0 bg-background px-3 py-2.5 text-left font-medium">
        {categoria.nome}
        {categoria.archiviata && <span className="ml-2 text-xs font-normal text-muted-foreground">(archiviata)</span>}
      </th>
      <td className="px-3 py-2.5 text-right">
        <span className="inline-flex items-center gap-2">
          {sintesi?.parziale && (
            <AvvisoParziale
              nomePeriodo={`${categoria.nome}, ${nome}`}
              oggetto="Valore"
              nota="Anche il peso è parziale."
              voci={periodo.vociMancanti.filter((v) => idVoci.has(v.id))}
            />
          )}
          {sintesi?.valore == null ? <SenzaValori /> : formattaEuro(sintesi.valore)}
        </span>
      </td>
      <td className="px-3 py-2.5 text-right">
        {sintesi?.pesoPerMille == null ? <SenzaValori /> : formattaPerMille(sintesi.pesoPerMille)}
      </td>
    </tr>
  );
}
