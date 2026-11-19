import { useId, useRef, useState, type FormEvent, type KeyboardEvent, type ReactNode } from "react";
import { toast } from "sonner";

import type { Categoria } from "@/bindings/Categoria";
import type { Tipo } from "@/bindings/Tipo";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { ErroreComando } from "@/lib/api";
import { rispettaFiltro, useFiltroRegistro } from "@/lib/filtro";
import { formattaData, formattaImportoConSegno, oggi } from "@/lib/formato";
import {
  campoDiErrore,
  validaMovimento,
  type BozzaMovimento,
  type CampoMovimento,
  type ErroriMovimento,
} from "@/lib/movimento";
import { useCreaMovimento } from "@/lib/query";

const ORDINE_CAMPI: CampoMovimento[] = ["data", "categoria", "importo", "descrizione"];
const ETICHETTA_TIPO: Record<Tipo, string> = { uscita: "Uscita", entrata: "Entrata" };

/**
 * Card «Nuovo movimento» in cima al Registro, su una riga. Invio in qualsiasi
 * campo aggiunge; dopo l'aggiunta data, Tipo e Categoria restano, importo e
 * descrizione si svuotano e il focus torna sull'importo.
 */
export function NuovoMovimento({ categorie }: { categorie: Categoria[] }) {
  const id = useId();
  const crea = useCreaMovimento();
  const { filtro } = useFiltroRegistro(categorie);
  const [bozza, setBozza] = useState<BozzaMovimento>(() => ({
    data: oggi(),
    tipo: "uscita",
    categoriaId: null,
    importo: "",
    descrizione: "",
  }));
  const [errori, setErrori] = useState<ErroriMovimento>({});
  const campi = useRef<Partial<Record<CampoMovimento, HTMLInputElement | HTMLSelectElement | null>>>({});

  const attive = categorie.filter((c) => c.tipo === bozza.tipo && !c.archiviata);

  function aggiorna(campo: CampoMovimento, modifica: Partial<BozzaMovimento>) {
    setBozza((b) => ({ ...b, ...modifica }));
    setErrori(({ [campo]: _, ...altri }) => altri);
  }

  function cambiaTipo(tipo: Tipo) {
    setBozza((b) => {
      const scelta = categorie.find((c) => c.id === b.categoriaId);
      const compatibile = scelta && scelta.tipo === tipo && !scelta.archiviata;
      return { ...b, tipo, categoriaId: compatibile ? b.categoriaId : null };
    });
    setErrori(({ categoria: _, ...altri }) => altri);
  }

  function mostraErrori(nuovi: ErroriMovimento) {
    setErrori(nuovi);
    const primo = ORDINE_CAMPI.find((campo) => nuovi[campo]);
    if (primo) campi.current[primo]?.focus();
  }

  function aggiungi(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (crea.isPending) return;
    const trovati = validaMovimento(bozza, categorie);
    if (Object.keys(trovati).length > 0 || bozza.categoriaId === null) {
      mostraErrori(trovati);
      return;
    }
    const descrizione = bozza.descrizione.trim();
    crea.mutate(
      {
        data: bozza.data,
        tipo: bozza.tipo,
        categoriaId: bozza.categoriaId,
        importo: bozza.importo,
        descrizione: descrizione || null,
      },
      {
        onSuccess: (movimento) => {
          const aggiunto = `Aggiunto: ${formattaData(movimento.data)} · ${formattaImportoConSegno(movimento.importo, movimento.tipo)}`;
          if (rispettaFiltro(movimento, filtro)) toast.success(aggiunto);
          else toast.info(`${aggiunto}, non visibile con i filtri attuali.`);
          setBozza((b) => ({ ...b, importo: "", descrizione: "" }));
          setErrori({});
          campi.current.importo?.focus();
        },
        onError: (errore) => {
          const campo = errore instanceof ErroreComando ? campoDiErrore(errore.codice) : null;
          if (campo) mostraErrori({ [campo]: errore.message });
          else toast.error(`Movimento non salvato: ${errore.message}`);
        },
      },
    );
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
        className="grid grid-cols-1 items-start gap-3 sm:grid-cols-2 lg:grid-cols-[9.5rem_auto_minmax(9rem,1fr)_8.5rem_minmax(10rem,1.4fr)_auto] lg:gap-2"
      >
        <Campo id={`${id}-data`} etichetta="Data" errore={errori.data}>
          <Input
            ref={(el) => {
              campi.current.data = el;
            }}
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
                className="relative flex cursor-pointer items-center rounded-md px-3 text-sm text-muted-foreground transition-colors select-none has-checked:bg-background has-checked:font-medium has-checked:text-foreground has-checked:shadow-xs has-focus-visible:ring-3 has-focus-visible:ring-ring/50"
              >
                <input
                  type="radio"
                  name={`${id}-tipo`}
                  value={tipo}
                  checked={bozza.tipo === tipo}
                  onChange={() => cambiaTipo(tipo)}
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
            attive.length === 0
              ? `Nessuna categoria di ${ETICHETTA_TIPO[bozza.tipo]} attiva: creane una con «Gestisci categorie…».`
              : undefined
          }
        >
          <NativeSelect
            ref={(el) => {
              campi.current.categoria = el;
            }}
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

        <Campo id={`${id}-importo`} etichetta="Importo (€)" errore={errori.importo}>
          <Input
            ref={(el) => {
              campi.current.importo = el;
            }}
            id={`${id}-importo`}
            inputMode="decimal"
            autoComplete="off"
            placeholder="0,00"
            className="text-right tabular-nums"
            value={bozza.importo}
            onChange={(e) => aggiorna("importo", { importo: e.target.value })}
            {...attributiErrore(`${id}-importo`, errori.importo)}
          />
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
            ref={(el) => {
              campi.current.descrizione = el;
            }}
            id={`${id}-descrizione`}
            autoComplete="off"
            placeholder="es. Esselunga"
            value={bozza.descrizione}
            onChange={(e) => aggiorna("descrizione", { descrizione: e.target.value })}
            {...attributiErrore(`${id}-descrizione`, errori.descrizione)}
          />
        </Campo>

        <Button type="submit" className="sm:col-span-2 lg:col-span-1 lg:mt-5">
          Aggiungi
        </Button>
      </form>
      <p className="mt-3 text-xs text-muted-foreground">
        Invio per aggiungere. Data, tipo e categoria restano impostati per il movimento successivo.
      </p>
    </section>
  );
}

function attributiErrore(id: string, errore: string | undefined, conAiuto = false) {
  const descritto = [errore && `${id}-errore`, conAiuto && `${id}-aiuto`].filter(Boolean).join(" ");
  return {
    "aria-invalid": errore ? true : undefined,
    "aria-describedby": descritto || undefined,
  };
}

function Campo({
  id,
  etichetta,
  errore,
  aiuto,
  children,
}: {
  id: string;
  etichetta: ReactNode;
  errore?: string;
  aiuto?: string;
  children: ReactNode;
}) {
  return (
    <div className="flex min-w-0 flex-col gap-1.5">
      <label htmlFor={id} className="text-sm leading-none font-medium">
        {etichetta}
      </label>
      {children}
      {aiuto && (
        <p id={`${id}-aiuto`} className="text-xs text-muted-foreground">
          {aiuto}
        </p>
      )}
      {errore && (
        <p id={`${id}-errore`} className="text-xs text-destructive">
          {errore}
        </p>
      )}
    </div>
  );
}
