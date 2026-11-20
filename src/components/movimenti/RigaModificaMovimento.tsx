import { useEffect, useId, type FormEvent, type KeyboardEvent } from "react";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { Movimento } from "@/bindings/Movimento";
import type { Tipo } from "@/bindings/Tipo";
import { Campo, CampoConto, attributiErrore, useFormMovimento } from "@/components/movimenti/formMovimento";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { formattaData, importoDaDigitare } from "@/lib/formato";
import { useModificaMovimento } from "@/lib/query";

/**
 * Riga del Registro trasformata in form: stessi campi del «Nuovo movimento»,
 * Tipo come select. Focus sull'importo, Esc annulla, errori sotto i campi.
 * Cambiare il Tipo azzera la Categoria (ADR 0001: va riscelta). Una Categoria
 * o un Conto archiviati già assegnati restano scelti e si possono tenere.
 */
export function RigaModificaMovimento({
  movimento,
  categorie,
  conti,
  colonne,
  onChiudi,
}: {
  movimento: Movimento;
  categorie: Categoria[];
  conti: Conto[];
  colonne: number;
  onChiudi: () => void;
}) {
  const id = useId();
  const modifica = useModificaMovimento();
  const form = useFormMovimento(
    () => ({
      data: movimento.data,
      tipo: movimento.tipo,
      categoriaId: movimento.categoriaId,
      contoId: movimento.contoId,
      importo: importoDaDigitare(movimento.importo),
      descrizione: movimento.descrizione ?? "",
    }),
    categorie,
    conti,
    { categoriaId: movimento.categoriaId, contoId: movimento.contoId },
  );
  const { bozza, errori, rif, aggiorna, campi } = form;

  useEffect(() => {
    const importo = campi.current.importo;
    importo?.focus();
    if (importo instanceof HTMLInputElement) importo.select();
  }, [campi]);

  // Attive del Tipo, più quella già assegnata anche se archiviata (solo per questo Movimento).
  const scelte = categorie.filter(
    (c) => c.tipo === bozza.tipo && (!c.archiviata || c.id === movimento.categoriaId),
  );

  function salva(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (modifica.isPending) return;
    const modificato = form.valida();
    if (!modificato) return;
    // `mutateAsync`, non le callback di `mutate`: col refetch la riga può sparire
    // (es. filtri) e le callback di un componente smontato non vengono chiamate.
    modifica.mutateAsync({ id: movimento.id, modificato }).then((salvato) => {
      form.avvisaSalvato("Modificato", salvato);
      onChiudi();
    }, form.mostraErroreSalvataggio);
  }

  function tastiera(evento: KeyboardEvent<HTMLFormElement>) {
    if (evento.nativeEvent.isComposing) return;
    if (evento.key === "Escape") {
      evento.preventDefault();
      onChiudi();
      return;
    }
    // Invio salva anche dalle select (che da sole non inviano il form).
    const bersaglio = evento.target as HTMLElement;
    if (evento.key === "Enter" && bersaglio.tagName === "SELECT") {
      evento.preventDefault();
      evento.currentTarget.requestSubmit();
    }
  }

  return (
    <tr className="border-b bg-muted/40 last:border-b-0">
      <td colSpan={colonne} className="px-2 py-2">
        <form
          noValidate
          aria-label={`Modifica movimento del ${formattaData(movimento.data)}`}
          onSubmit={salva}
          onKeyDown={tastiera}
          className="grid grid-cols-1 items-start gap-2 sm:grid-cols-2 lg:grid-cols-[9.5rem_7rem_minmax(7rem,1fr)_minmax(7rem,1fr)_8rem_minmax(8rem,1.4fr)_auto]"
        >
          <Campo id={`${id}-data`} errore={errori.data}>
            <Input
              ref={rif("data")}
              id={`${id}-data`}
              type="date"
              aria-label="Data"
              value={bozza.data}
              onChange={(e) => aggiorna("data", { data: e.target.value })}
              {...attributiErrore(`${id}-data`, errori.data)}
            />
          </Campo>

          <Campo id={`${id}-tipo`}>
            <NativeSelect
              id={`${id}-tipo`}
              aria-label="Tipo"
              className="w-full"
              value={bozza.tipo}
              onChange={(e) => form.cambiaTipo(e.target.value as Tipo)}
            >
              <NativeSelectOption value="uscita">Uscita</NativeSelectOption>
              <NativeSelectOption value="entrata">Entrata</NativeSelectOption>
            </NativeSelect>
          </Campo>

          <Campo id={`${id}-categoria`} errore={errori.categoria}>
            <NativeSelect
              ref={rif("categoria")}
              id={`${id}-categoria`}
              aria-label="Categoria"
              className="w-full"
              value={bozza.categoriaId ?? ""}
              onChange={(e) =>
                aggiorna("categoria", { categoriaId: e.target.value ? Number(e.target.value) : null })
              }
              {...attributiErrore(`${id}-categoria`, errori.categoria)}
            >
              <NativeSelectOption value="">Scegli…</NativeSelectOption>
              {scelte.map((c) => (
                <NativeSelectOption key={c.id} value={c.id}>
                  {c.archiviata ? `${c.nome} (archiviata)` : c.nome}
                </NativeSelectOption>
              ))}
            </NativeSelect>
          </Campo>

          <CampoConto
            id={`${id}-conto`}
            conti={conti}
            assegnato={movimento.contoId}
            valore={bozza.contoId}
            errore={errori.conto}
            onCambia={(contoId) => aggiorna("conto", { contoId })}
            rif={rif("conto")}
          />

          <Campo id={`${id}-importo`} errore={errori.importo}>
            <Input
              ref={rif("importo")}
              id={`${id}-importo`}
              aria-label="Importo (€)"
              inputMode="decimal"
              autoComplete="off"
              className="text-right tabular-nums"
              value={bozza.importo}
              onChange={(e) => aggiorna("importo", { importo: e.target.value })}
              {...attributiErrore(`${id}-importo`, errori.importo)}
            />
          </Campo>

          <Campo id={`${id}-descrizione`} errore={errori.descrizione}>
            <Input
              ref={rif("descrizione")}
              id={`${id}-descrizione`}
              aria-label="Descrizione (facoltativa)"
              autoComplete="off"
              placeholder="Descrizione"
              value={bozza.descrizione}
              onChange={(e) => aggiorna("descrizione", { descrizione: e.target.value })}
              {...attributiErrore(`${id}-descrizione`, errori.descrizione)}
            />
          </Campo>

          <div className="flex gap-1 sm:col-span-2 lg:col-span-1">
            <Button type="submit" disabled={modifica.isPending}>
              Salva
            </Button>
            <Button type="button" variant="ghost" onClick={onChiudi}>
              Annulla
            </Button>
          </div>
        </form>
      </td>
    </tr>
  );
}
