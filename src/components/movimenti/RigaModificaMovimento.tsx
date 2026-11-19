import { useEffect, useId, useRef, useState, type FormEvent, type KeyboardEvent, type ReactNode } from "react";
import { toast } from "sonner";

import type { Categoria } from "@/bindings/Categoria";
import type { Movimento } from "@/bindings/Movimento";
import type { Tipo } from "@/bindings/Tipo";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { ErroreComando } from "@/lib/api";
import { rispettaFiltro, useFiltroRegistro } from "@/lib/filtro";
import { formattaData, formattaImportoConSegno } from "@/lib/formato";
import {
  campoDiErrore,
  validaMovimento,
  type BozzaMovimento,
  type CampoMovimento,
  type ErroriMovimento,
} from "@/lib/movimento";
import { useModificaMovimento } from "@/lib/query";

const ORDINE_CAMPI: CampoMovimento[] = ["data", "categoria", "importo", "descrizione"];

/** Centesimi nel formato che l'utente digita: `123450` → `1234,50`. */
function importoDaModificare(centesimi: number): string {
  return `${Math.floor(centesimi / 100)},${String(centesimi % 100).padStart(2, "0")}`;
}

/**
 * Riga del Registro trasformata in form: stessi campi del «Nuovo movimento»,
 * Tipo come select. Focus sull'importo, Esc annulla, errori sotto i campi.
 * Cambiare il Tipo azzera la Categoria (ADR 0001: va riscelta). Una Categoria
 * archiviata già assegnata resta scelta e si può tenere.
 */
export function RigaModificaMovimento({
  movimento,
  categorie,
  colonne,
  onChiudi,
}: {
  movimento: Movimento;
  categorie: Categoria[];
  colonne: number;
  onChiudi: () => void;
}) {
  const id = useId();
  const modifica = useModificaMovimento();
  const { filtro } = useFiltroRegistro(categorie);
  const [bozza, setBozza] = useState<BozzaMovimento>(() => ({
    data: movimento.data,
    tipo: movimento.tipo,
    categoriaId: movimento.categoriaId,
    importo: importoDaModificare(movimento.importo),
    descrizione: movimento.descrizione ?? "",
  }));
  const [errori, setErrori] = useState<ErroriMovimento>({});
  const campi = useRef<Partial<Record<CampoMovimento, HTMLInputElement | HTMLSelectElement | null>>>({});

  useEffect(() => {
    const importo = campi.current.importo;
    importo?.focus();
    if (importo instanceof HTMLInputElement) importo.select();
  }, []);

  // Attive del Tipo, più quella già assegnata anche se archiviata (solo per questo Movimento).
  const scelte = categorie.filter(
    (c) => c.tipo === bozza.tipo && (!c.archiviata || c.id === movimento.categoriaId),
  );

  function aggiorna(campo: CampoMovimento, cambi: Partial<BozzaMovimento>) {
    setBozza((b) => ({ ...b, ...cambi }));
    setErrori(({ [campo]: _, ...altri }) => altri);
  }

  function cambiaTipo(tipo: Tipo) {
    setBozza((b) => ({ ...b, tipo, categoriaId: null }));
    setErrori(({ categoria: _, ...altri }) => altri);
  }

  function mostraErrori(nuovi: ErroriMovimento) {
    setErrori(nuovi);
    const primo = ORDINE_CAMPI.find((campo) => nuovi[campo]);
    if (primo) campi.current[primo]?.focus();
  }

  function salva(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (modifica.isPending) return;
    const trovati = validaMovimento(bozza, categorie, movimento.categoriaId);
    if (Object.keys(trovati).length > 0 || bozza.categoriaId === null) {
      mostraErrori(trovati);
      return;
    }
    const descrizione = bozza.descrizione.trim();
    // `mutateAsync`, non le callback di `mutate`: col refetch la riga può sparire
    // (es. filtri) e le callback di un componente smontato non vengono chiamate.
    modifica
      .mutateAsync({
        id: movimento.id,
        modificato: {
          data: bozza.data,
          tipo: bozza.tipo,
          categoriaId: bozza.categoriaId,
          importo: bozza.importo,
          descrizione: descrizione || null,
        },
      })
      .then(
        (salvato) => {
          const modificato = `Modificato: ${formattaData(salvato.data)} · ${formattaImportoConSegno(salvato.importo, salvato.tipo)}`;
          if (rispettaFiltro(salvato, filtro)) toast.success(modificato);
          else toast.info(`${modificato}, non visibile con i filtri attuali.`);
          onChiudi();
        },
        (errore: Error) => {
          const campo = errore instanceof ErroreComando ? campoDiErrore(errore.codice) : null;
          if (campo) mostraErrori({ [campo]: errore.message });
          else toast.error(`Movimento non salvato: ${errore.message}`);
        },
      );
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
          className="grid grid-cols-1 items-start gap-2 sm:grid-cols-2 lg:grid-cols-[9.5rem_7rem_minmax(8rem,1fr)_8rem_minmax(8rem,1.4fr)_auto]"
        >
          <CampoRiga id={`${id}-data`} errore={errori.data}>
            <Input
              ref={(el) => {
                campi.current.data = el;
              }}
              id={`${id}-data`}
              type="date"
              aria-label="Data"
              value={bozza.data}
              onChange={(e) => aggiorna("data", { data: e.target.value })}
              {...attributiErrore(`${id}-data`, errori.data)}
            />
          </CampoRiga>

          <CampoRiga id={`${id}-tipo`}>
            <NativeSelect
              id={`${id}-tipo`}
              aria-label="Tipo"
              className="w-full"
              value={bozza.tipo}
              onChange={(e) => cambiaTipo(e.target.value as Tipo)}
            >
              <NativeSelectOption value="uscita">Uscita</NativeSelectOption>
              <NativeSelectOption value="entrata">Entrata</NativeSelectOption>
            </NativeSelect>
          </CampoRiga>

          <CampoRiga id={`${id}-categoria`} errore={errori.categoria}>
            <NativeSelect
              ref={(el) => {
                campi.current.categoria = el;
              }}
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
          </CampoRiga>

          <CampoRiga id={`${id}-importo`} errore={errori.importo}>
            <Input
              ref={(el) => {
                campi.current.importo = el;
              }}
              id={`${id}-importo`}
              aria-label="Importo (€)"
              inputMode="decimal"
              autoComplete="off"
              className="text-right tabular-nums"
              value={bozza.importo}
              onChange={(e) => aggiorna("importo", { importo: e.target.value })}
              {...attributiErrore(`${id}-importo`, errori.importo)}
            />
          </CampoRiga>

          <CampoRiga id={`${id}-descrizione`} errore={errori.descrizione}>
            <Input
              ref={(el) => {
                campi.current.descrizione = el;
              }}
              id={`${id}-descrizione`}
              aria-label="Descrizione (facoltativa)"
              autoComplete="off"
              placeholder="Descrizione"
              value={bozza.descrizione}
              onChange={(e) => aggiorna("descrizione", { descrizione: e.target.value })}
              {...attributiErrore(`${id}-descrizione`, errori.descrizione)}
            />
          </CampoRiga>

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

function attributiErrore(id: string, errore: string | undefined) {
  return {
    "aria-invalid": errore ? true : undefined,
    "aria-describedby": errore ? `${id}-errore` : undefined,
  };
}

function CampoRiga({ id, errore, children }: { id: string; errore?: string; children: ReactNode }) {
  return (
    <div className="flex min-w-0 flex-col gap-1">
      {children}
      {errore && (
        <p id={`${id}-errore`} className="text-xs text-destructive">
          {errore}
        </p>
      )}
    </div>
  );
}
