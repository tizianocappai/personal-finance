// Logica e pezzi comuni ai due form Movimento: la card «Nuovo movimento» e la
// riga in modifica del Registro.
import { useRef, useState, type ReactNode } from "react";
import { toast } from "sonner";

import type { Categoria } from "@/bindings/Categoria";
import type { Movimento } from "@/bindings/Movimento";
import type { NuovoMovimento } from "@/bindings/NuovoMovimento";
import type { Tipo } from "@/bindings/Tipo";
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

/** Ordine dei campi: il focus va al primo con un errore. */
const ORDINE_CAMPI: CampoMovimento[] = ["data", "categoria", "importo", "descrizione"];

type ElementoCampo = HTMLInputElement | HTMLSelectElement | null;

/**
 * Stato del form Movimento: bozza, errori sotto i campi e focus sul primo
 * campo sbagliato. `archiviataAmmessa`: in modifica, la Categoria già assegnata
 * al Movimento, che resta valida anche se archiviata.
 */
export function useFormMovimento(
  iniziale: () => BozzaMovimento,
  categorie: Categoria[],
  archiviataAmmessa: number | null = null,
) {
  const { filtro } = useFiltroRegistro(categorie);
  const [bozza, setBozza] = useState<BozzaMovimento>(iniziale);
  const [errori, setErrori] = useState<ErroriMovimento>({});
  const campi = useRef<Partial<Record<CampoMovimento, ElementoCampo>>>({});

  /** `ref` di un campo, per spostarci il focus. */
  const rif = (campo: CampoMovimento) => (elemento: ElementoCampo) => {
    campi.current[campo] = elemento;
  };

  function aggiorna(campo: CampoMovimento, modifica: Partial<BozzaMovimento>) {
    setBozza((b) => ({ ...b, ...modifica }));
    setErrori(({ [campo]: _, ...altri }) => altri);
  }

  /** La Categoria resta solo se è del nuovo Tipo e attiva, altrimenti va riscelta (ADR 0001). */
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

  /** Il Movimento da inviare a `core`, o `null` (con errori mostrati) se la bozza non è valida. */
  function valida(): NuovoMovimento | null {
    const trovati = validaMovimento(bozza, categorie, archiviataAmmessa);
    if (Object.keys(trovati).length > 0 || bozza.categoriaId === null) {
      mostraErrori(trovati);
      return null;
    }
    const descrizione = bozza.descrizione.trim();
    return {
      data: bozza.data,
      tipo: bozza.tipo,
      categoriaId: bozza.categoriaId,
      importo: bozza.importo,
      descrizione: descrizione || null,
    };
  }

  /** Errore di `core`: sotto il suo campo se ne ha uno, altrimenti in un toast. */
  function mostraErroreSalvataggio(errore: Error) {
    const campo = errore instanceof ErroreComando ? campoDiErrore(errore.codice) : null;
    if (campo) mostraErrori({ [campo]: errore.message });
    else toast.error(`Movimento non salvato: ${errore.message}`);
  }

  /** Toast «Aggiunto: …» / «Modificato: …», con «non visibile» se i filtri lo nascondono. */
  function avvisaSalvato(azione: "Aggiunto" | "Modificato", movimento: Movimento) {
    const testo = `${azione}: ${formattaData(movimento.data)} · ${formattaImportoConSegno(movimento.importo, movimento.tipo)}`;
    if (rispettaFiltro(movimento, filtro)) toast.success(testo);
    else toast.info(`${testo}, non visibile con i filtri attuali.`);
  }

  return {
    bozza,
    setBozza,
    errori,
    setErrori,
    campi,
    rif,
    aggiorna,
    cambiaTipo,
    valida,
    mostraErroreSalvataggio,
    avvisaSalvato,
  };
}

/** `aria-invalid` e `aria-describedby` (errore e aiuto) di un campo con id `id`. */
export function attributiErrore(id: string, errore: string | undefined, conAiuto = false) {
  const descritto = [errore && `${id}-errore`, conAiuto && `${id}-aiuto`].filter(Boolean).join(" ");
  return {
    "aria-invalid": errore ? true : undefined,
    "aria-describedby": descritto || undefined,
  };
}

/**
 * Un campo con errore (e aiuto) sotto. Con `etichetta` mostra una `<label>`;
 * senza (riga in modifica) il controllo porta il suo `aria-label`.
 */
export function Campo({
  id,
  etichetta,
  errore,
  aiuto,
  children,
}: {
  id: string;
  etichetta?: ReactNode;
  errore?: string;
  aiuto?: string;
  children: ReactNode;
}) {
  return (
    <div className={etichetta ? "flex min-w-0 flex-col gap-1.5" : "flex min-w-0 flex-col gap-1"}>
      {etichetta && (
        <label htmlFor={id} className="text-sm leading-none font-medium">
          {etichetta}
        </label>
      )}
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
