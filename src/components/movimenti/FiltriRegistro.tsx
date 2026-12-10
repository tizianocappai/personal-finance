import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Tipo } from "@/bindings/Tipo";
import { Button } from "@/components/ui/button";
import { NativeSelect, NativeSelectOptGroup, NativeSelectOption } from "@/components/ui/native-select";
import { MESI, contoDaSelect, filtriAttivi, valoreSelectConto } from "@/lib/filtro";
import { cn } from "@/lib/utils";

/**
 * Select senza bordo, letta come testo: valore più freccia. Il valore
 * predefinito è grigio, quello scelto in nero semibold.
 */
function comeTesto(scelto: boolean) {
  return cn(
    "[&_select]:[field-sizing:content] [&_select]:border-transparent [&_select]:bg-transparent [&_select]:pl-1.5 dark:[&_select]:bg-transparent [&_select]:hover:text-foreground",
    scelto ? "[&_select]:font-semibold [&_select]:text-foreground" : "[&_select]:text-muted-foreground",
  );
}

const GRUPPI: { tipo: Tipo; etichetta: string }[] = [
  { tipo: "entrata", etichetta: "Entrate" },
  { tipo: "uscita", etichetta: "Uscite" },
];

/**
 * Select Anno · Mese · Tipo · Categoria · Conto del Registro. Le Categorie sono
 * raggruppate per Tipo (solo quello scelto, se c'è); Categorie e Conti
 * archiviati compresi.
 */
export function FiltriRegistro({
  filtro,
  anni,
  categorie,
  conti,
  onCambia,
  onAzzera,
}: {
  filtro: FiltroMovimenti;
  /** Anni tra cui scegliere, dal più recente (da `core`: comprendono il corrente e `filtro.anno`). */
  anni: number[];
  categorie: Categoria[];
  /** Tutti i Conti, archiviati compresi (da `core`: attivi, poi archiviati). */
  conti: Conto[];
  onCambia: (modifica: Partial<FiltroMovimenti>) => void;
  onAzzera: () => void;
}) {
  const gruppi = GRUPPI.filter((g) => filtro.tipo === null || g.tipo === filtro.tipo);

  return (
    <>
      <NativeSelect
        aria-label="Anno"
        className={comeTesto(true)}
        value={filtro.anno}
        onChange={(e) => onCambia({ anno: Number(e.target.value) })}
      >
        {anni.map((anno) => (
          <NativeSelectOption key={anno} value={anno}>
            {anno}
          </NativeSelectOption>
        ))}
      </NativeSelect>

      <NativeSelect
        aria-label="Mese"
        className={comeTesto(filtro.mese !== null)}
        value={filtro.mese ?? ""}
        onChange={(e) => onCambia({ mese: e.target.value ? Number(e.target.value) : null })}
      >
        <NativeSelectOption value="">Tutti i mesi</NativeSelectOption>
        {MESI.map((nome, i) => (
          <NativeSelectOption key={nome} value={i + 1}>
            {nome}
          </NativeSelectOption>
        ))}
      </NativeSelect>

      <NativeSelect
        aria-label="Tipo"
        className={comeTesto(filtro.tipo !== null)}
        value={filtro.tipo ?? ""}
        onChange={(e) => onCambia({ tipo: (e.target.value || null) as Tipo | null })}
      >
        <NativeSelectOption value="">Entrate e uscite</NativeSelectOption>
        <NativeSelectOption value="entrata">Solo entrate</NativeSelectOption>
        <NativeSelectOption value="uscita">Solo uscite</NativeSelectOption>
      </NativeSelect>

      <NativeSelect
        aria-label="Categoria"
        className={comeTesto(filtro.categoriaId !== null)}
        value={filtro.categoriaId ?? ""}
        onChange={(e) => onCambia({ categoriaId: e.target.value ? Number(e.target.value) : null })}
      >
        <NativeSelectOption value="">Tutte le categorie</NativeSelectOption>
        {gruppi.map((g) => (
          <NativeSelectOptGroup key={g.tipo} label={g.etichetta}>
            {categorie
              .filter((c) => c.tipo === g.tipo)
              .map((c) => (
                <NativeSelectOption key={c.id} value={c.id}>
                  {c.archiviata ? `${c.nome} (archiviata)` : c.nome}
                </NativeSelectOption>
              ))}
          </NativeSelectOptGroup>
        ))}
      </NativeSelect>

      <NativeSelect
        aria-label="Conto"
        className={comeTesto(filtro.conto !== null)}
        value={valoreSelectConto(filtro.conto)}
        onChange={(e) => onCambia({ conto: contoDaSelect(e.target.value) })}
      >
        <NativeSelectOption value="">Tutti i conti</NativeSelectOption>
        <NativeSelectOption value={valoreSelectConto({ tipo: "senzaConto" })}>Senza conto</NativeSelectOption>
        {conti.map((c) => (
          <NativeSelectOption key={c.id} value={c.id}>
            {c.archiviato ? `${c.nome} (archiviato)` : c.nome}
          </NativeSelectOption>
        ))}
      </NativeSelect>

      {filtriAttivi(filtro) && (
        <Button variant="ghost" size="sm" onClick={onAzzera}>
          Azzera filtri
        </Button>
      )}
    </>
  );
}
