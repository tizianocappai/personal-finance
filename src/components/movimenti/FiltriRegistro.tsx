import type { Categoria } from "@/bindings/Categoria";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Tipo } from "@/bindings/Tipo";
import { Button } from "@/components/ui/button";
import { NativeSelect, NativeSelectOptGroup, NativeSelectOption } from "@/components/ui/native-select";
import { MESI, filtriAttivi } from "@/lib/filtro";

const GRUPPI: { tipo: Tipo; etichetta: string }[] = [
  { tipo: "entrata", etichetta: "Entrate" },
  { tipo: "uscita", etichetta: "Uscite" },
];

/**
 * Select Anno · Mese · Tipo · Categoria del Registro. Le Categorie sono
 * raggruppate per Tipo (solo quello scelto, se c'è), archiviate comprese.
 */
export function FiltriRegistro({
  filtro,
  anni,
  categorie,
  onCambia,
  onAzzera,
}: {
  filtro: FiltroMovimenti;
  /** Anni con Movimenti; l'anno corrente e quello del filtro si aggiungono qui. */
  anni: number[];
  categorie: Categoria[];
  onCambia: (modifica: Partial<FiltroMovimenti>) => void;
  onAzzera: () => void;
}) {
  const opzioniAnno = [...new Set([...anni, new Date().getFullYear(), filtro.anno])].sort((a, b) => b - a);
  const gruppi = GRUPPI.filter((g) => filtro.tipo === null || g.tipo === filtro.tipo);

  return (
    <>
      <NativeSelect
        aria-label="Anno"
        value={filtro.anno}
        onChange={(e) => onCambia({ anno: Number(e.target.value) })}
      >
        {opzioniAnno.map((anno) => (
          <NativeSelectOption key={anno} value={anno}>
            {anno}
          </NativeSelectOption>
        ))}
      </NativeSelect>

      <NativeSelect
        aria-label="Mese"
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
        value={filtro.tipo ?? ""}
        onChange={(e) => onCambia({ tipo: (e.target.value || null) as Tipo | null })}
      >
        <NativeSelectOption value="">Entrate e uscite</NativeSelectOption>
        <NativeSelectOption value="entrata">Solo entrate</NativeSelectOption>
        <NativeSelectOption value="uscita">Solo uscite</NativeSelectOption>
      </NativeSelect>

      <NativeSelect
        aria-label="Categoria"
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

      {filtriAttivi(filtro) && (
        <Button variant="ghost" size="sm" onClick={onAzzera}>
          Azzera filtri
        </Button>
      )}
    </>
  );
}
