import { useId, type FormEvent, type KeyboardEvent } from "react";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { Tipo } from "@/bindings/Tipo";
import { LinkImpostazioni } from "@/components/impostazioni/LinkImpostazioni";
import { Campo, CampoConto, attributiErrore, useFormMovimento } from "@/components/movimenti/formMovimento";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { oggi } from "@/lib/formato";
import { useCreaMovimento } from "@/lib/query";
import { cn } from "@/lib/utils";

const ETICHETTA_TIPO: Record<Tipo, string> = { uscita: "Uscita", entrata: "Entrata" };

/**
 * Card «Nuovo movimento» in cima al Registro, su una riga. Invio in qualsiasi
 * campo aggiunge; dopo l'aggiunta data, Tipo e Categoria restano, importo e
 * descrizione si svuotano, il Conto torna a «Nessun conto» (nessuna memoria
 * dell'ultimo usato) e il focus torna sull'importo. Il Tipo scelto colora
 * l'interruttore e dà il segno davanti all'importo; la riga aggiunta viene
 * evidenziata nella tabella.
 */
export function NuovoMovimento({ categorie, conti }: { categorie: Categoria[]; conti: Conto[] }) {
  const id = useId();
  const crea = useCreaMovimento();
  const form = useFormMovimento(
    () => ({ data: oggi(), tipo: "uscita", categoriaId: null, contoId: null, importo: "", descrizione: "" }),
    categorie,
    conti,
  );
  const { bozza, errori, rif, aggiorna } = form;

  const attive = categorie.filter((c) => c.tipo === bozza.tipo && !c.archiviata);

  function aggiungi(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (crea.isPending) return;
    const nuovo = form.valida();
    if (!nuovo) return;
    crea.mutate(nuovo, {
      onSuccess: (movimento) => {
        form.avvisaSalvato("Aggiunto", movimento);
        form.setBozza((b) => ({ ...b, contoId: null, importo: "", descrizione: "" }));
        form.setErrori({});
        form.campi.current.importo?.focus();
      },
      onError: form.mostraErroreSalvataggio,
    });
  }

  // Invio in qualsiasi campo aggiunge (anche su select e Tipo, che non lo fanno da soli).
  function invioAggiunge(evento: KeyboardEvent<HTMLFormElement>) {
    const bersaglio = evento.target as HTMLElement;
    if (evento.key !== "Enter" || evento.nativeEvent.isComposing || bersaglio.tagName === "BUTTON") return;
    evento.preventDefault();
    evento.currentTarget.requestSubmit();
  }

  return (
    <section aria-labelledby={`${id}-titolo`} className="rounded-xl border bg-card p-4 text-card-foreground">
      <h2 id={`${id}-titolo`} className="mb-3 text-base font-semibold">
        Nuovo movimento
      </h2>
      <form
        noValidate
        onSubmit={aggiungi}
        onKeyDown={invioAggiunge}
        className="grid grid-cols-1 items-start gap-3 sm:grid-cols-2 lg:grid-cols-[9.5rem_auto_minmax(8rem,1fr)_minmax(8rem,1fr)_8.5rem_minmax(9rem,1.4fr)_auto] lg:gap-2"
      >
        <Campo id={`${id}-data`} etichetta="Data" errore={errori.data}>
          <Input
            ref={rif("data")}
            id={`${id}-data`}
            type="date"
            value={bozza.data}
            onChange={(e) => aggiorna("data", { data: e.target.value })}
            {...attributiErrore(`${id}-data`, errori.data)}
          />
        </Campo>

        <fieldset className="flex min-w-0 flex-col gap-1.5">
          <legend className="mb-1.5 text-sm leading-none font-medium">Tipo</legend>
          <div className="inline-flex h-8 w-fit rounded-lg border bg-muted p-0.5">
            {(["uscita", "entrata"] as const).map((tipo) => (
              <label
                key={tipo}
                className={cn(
                  "relative flex cursor-pointer items-center rounded-md px-3 text-sm text-muted-foreground transition-colors select-none hover:text-foreground has-checked:bg-background has-checked:font-medium has-checked:shadow-xs has-focus-visible:ring-3 has-focus-visible:ring-ring/50",
                  tipo === "entrata" ? "has-checked:text-entrata" : "has-checked:text-uscita",
                )}
              >
                <input
                  type="radio"
                  name={`${id}-tipo`}
                  value={tipo}
                  checked={bozza.tipo === tipo}
                  onChange={() => form.cambiaTipo(tipo)}
                  className="sr-only"
                />
                {ETICHETTA_TIPO[tipo]}
              </label>
            ))}
          </div>
        </fieldset>

        <Campo
          id={`${id}-categoria`}
          etichetta="Categoria"
          errore={errori.categoria}
          aiuto={
            attive.length === 0 ? (
              <>
                Nessuna categoria di {ETICHETTA_TIPO[bozza.tipo]} attiva: creane una dalle{" "}
                <LinkImpostazioni sezione="categorie">Impostazioni</LinkImpostazioni>.
              </>
            ) : undefined
          }
        >
          <NativeSelect
            ref={rif("categoria")}
            id={`${id}-categoria`}
            className="w-full"
            value={bozza.categoriaId ?? ""}
            onChange={(e) => aggiorna("categoria", { categoriaId: e.target.value ? Number(e.target.value) : null })}
            {...attributiErrore(`${id}-categoria`, errori.categoria, attive.length === 0)}
          >
            <NativeSelectOption value="">Scegli…</NativeSelectOption>
            {attive.map((c) => (
              <NativeSelectOption key={c.id} value={c.id}>
                {c.nome}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Campo>

        <CampoConto
          id={`${id}-conto`}
          etichetta={
            <>
              Conto <span className="font-normal text-muted-foreground">(facoltativo)</span>
            </>
          }
          conti={conti}
          valore={bozza.contoId}
          errore={errori.conto}
          onCambia={(contoId) => aggiorna("conto", { contoId })}
          rif={rif("conto")}
        />

        <Campo id={`${id}-importo`} etichetta="Importo (€)" errore={errori.importo}>
          <div className="relative">
            {/* Segno del Tipo, solo visivo: il Tipo è già letto dall'interruttore. */}
            <span
              aria-hidden="true"
              className={cn(
                "pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-sm font-medium",
                bozza.tipo === "entrata" ? "text-entrata" : "text-uscita",
              )}
            >
              {bozza.tipo === "entrata" ? "+" : "−"}
            </span>
            <Input
              ref={rif("importo")}
              id={`${id}-importo`}
              inputMode="decimal"
              autoComplete="off"
              placeholder="0,00"
              className="pl-6 text-right tabular-nums"
              value={bozza.importo}
              onChange={(e) => aggiorna("importo", { importo: e.target.value })}
              {...attributiErrore(`${id}-importo`, errori.importo)}
            />
          </div>
        </Campo>

        <Campo
          id={`${id}-descrizione`}
          etichetta={
            <>
              Descrizione <span className="font-normal text-muted-foreground">(facoltativa)</span>
            </>
          }
          errore={errori.descrizione}
        >
          <Input
            ref={rif("descrizione")}
            id={`${id}-descrizione`}
            autoComplete="off"
            placeholder="es. Esselunga"
            value={bozza.descrizione}
            onChange={(e) => aggiorna("descrizione", { descrizione: e.target.value })}
            {...attributiErrore(`${id}-descrizione`, errori.descrizione)}
          />
        </Campo>

        <Button type="submit" disabled={crea.isPending} className="sm:col-span-2 lg:col-span-1 lg:mt-5">
          Aggiungi
        </Button>
      </form>
      <p className="mt-3 text-xs text-muted-foreground">
        <kbd className="rounded border bg-muted px-1 py-px font-sans text-[0.7rem] font-medium text-foreground">
          Invio
        </kbd>{" "}
        per aggiungere. Data, tipo e categoria restano impostati per il movimento successivo. Doppio clic su una cella
        della tabella per modificarla.
      </p>
    </section>
  );
}
