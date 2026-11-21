// Logica e pezzi comuni ai form Movimento: la card «Nuovo movimento», la riga
// in modifica del Registro e la cella in modifica (doppio clic).
import { useRef, useState, type ReactNode, type Ref } from "react";
import { toast } from "sonner";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { Movimento } from "@/bindings/Movimento";
import type { NuovoMovimento } from "@/bindings/NuovoMovimento";
import type { Tipo } from "@/bindings/Tipo";
import { LinkImpostazioni } from "@/components/impostazioni/LinkImpostazioni";
import { SceltaConSuggerimenti, type Suggerimento } from "@/components/movimenti/SceltaConSuggerimenti";
import { ErroreComando } from "@/lib/api";
import { evidenziaMovimento } from "@/lib/evidenza";
import { rispettaFiltro, useFiltroRegistro } from "@/lib/filtro";
import { formattaData, formattaImportoConSegno, importoDaDigitare } from "@/lib/formato";
import {
  campoDiErrore,
  validaMovimento,
  type BozzaMovimento,
  type CampoMovimento,
  type ErroriMovimento,
  type GiaAssegnati,
} from "@/lib/movimento";

/** Ordine dei campi: il focus va al primo con un errore. */
const ORDINE_CAMPI: CampoMovimento[] = ["data", "categoria", "conto", "importo", "descrizione"];

type ElementoCampo = HTMLInputElement | HTMLSelectElement | null;

/** Bozza precompilata con un Movimento esistente, per modificarlo. */
export function bozzaDaMovimento(movimento: Movimento): BozzaMovimento {
  return {
    data: movimento.data,
    tipo: movimento.tipo,
    categoriaId: movimento.categoriaId,
    contoId: movimento.contoId,
    importo: importoDaDigitare(movimento.importo),
    descrizione: movimento.descrizione ?? "",
  };
}

/**
 * Stato del form Movimento: bozza, errori sotto i campi e focus sul primo
 * campo sbagliato. `giaAssegnati`: in modifica, Categoria e Conto del
 * Movimento, che restano validi anche se archiviati.
 */
export function useFormMovimento(
  iniziale: () => BozzaMovimento,
  categorie: Categoria[],
  conti: Conto[],
  giaAssegnati: GiaAssegnati | null = null,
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

  /**
   * Il Movimento da inviare a `core`, o `null` (con errori mostrati) se la bozza
   * non è valida. `b`: una bozza appena cambiata, non ancora nello stato.
   */
  function valida(b: BozzaMovimento = bozza): NuovoMovimento | null {
    const trovati = validaMovimento(b, categorie, conti, giaAssegnati);
    if (Object.keys(trovati).length > 0 || b.categoriaId === null) {
      mostraErrori(trovati);
      return null;
    }
    const descrizione = b.descrizione.trim();
    return {
      data: b.data,
      tipo: b.tipo,
      categoriaId: b.categoriaId,
      contoId: b.contoId,
      importo: b.importo,
      descrizione: descrizione || null,
    };
  }

  /** Errore di `core`: sotto il suo campo se ne ha uno, altrimenti in un toast. */
  function mostraErroreSalvataggio(errore: Error) {
    const campo = errore instanceof ErroreComando ? campoDiErrore(errore.codice) : null;
    if (campo) mostraErrori({ [campo]: errore.message });
    else toast.error(`Movimento non salvato: ${errore.message}`);
  }

  /**
   * Toast «Aggiunto: …» / «Modificato: …», con «non visibile» se i filtri lo
   * nascondono; se è visibile evidenzia anche la sua riga. `soloSeNascosto`
   * (cella in modifica): niente toast se la riga resta sotto gli occhi.
   */
  function avvisaSalvato(azione: "Aggiunto" | "Modificato", movimento: Movimento, soloSeNascosto = false) {
    const testo = `${azione}: ${formattaData(movimento.data)} · ${formattaImportoConSegno(movimento.importo, movimento.tipo)}`;
    if (rispettaFiltro(movimento, filtro)) {
      evidenziaMovimento(movimento.id);
      if (!soloSeNascosto) toast.success(testo);
    } else toast.info(`${testo}, non visibile con i filtri attuali.`);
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
  aiuto?: ReactNode;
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

/** Ordine dei nomi di `core` (`nome_chiave`): senza spazi ai bordi e senza distinguere le maiuscole. */
function confrontaNomi(a: string, b: string): number {
  const [x, y] = [a.trim().toLowerCase(), b.trim().toLowerCase()];
  return x < y ? -1 : x > y ? 1 : 0;
}

/** Suggerimenti di un campo Categoria, nell'ordine dato, con «(archiviata)» se serve. */
export function suggerimentiCategorie(categorie: Categoria[]): Suggerimento[] {
  return categorie.map((c) => ({ value: c.id, label: c.archiviata ? `${c.nome} (archiviata)` : c.nome }));
}

/**
 * Campo «Conto» con autocompletamento, dopo la Categoria: prima «Nessun conto»
 * (il default, senza memoria dell'ultimo usato), poi in ordine alfabetico i
 * Conti attivi e, in modifica, quello archiviato già `assegnato` al Movimento.
 * Senza Conti da scegliere è disabilitato, con il suggerimento di aggiungerne
 * uno (o di riattivarne uno, se sono tutti archiviati).
 */
export function CampoConto({
  id,
  etichetta,
  conti,
  assegnato = null,
  valore,
  errore,
  onCambia,
  rif,
  onBlur,
  sceglieAllUscita,
  disabled = false,
  size,
}: {
  id: string;
  /** Senza (riga in modifica) il campo porta `aria-label="Conto"`. */
  etichetta?: ReactNode;
  conti: Conto[];
  assegnato?: number | null;
  valore: number | null;
  errore?: string;
  onCambia: (contoId: number | null) => void;
  rif: Ref<HTMLInputElement>;
  onBlur?: () => void;
  /** Cella in modifica: uscire dal campo sceglie il suggerimento evidenziato. */
  sceglieAllUscita?: boolean;
  disabled?: boolean;
  size?: "sm" | "default";
}) {
  // Attivi e, in modifica, l'archiviato già assegnato, al suo posto per nome.
  const scelte = conti
    .filter((c) => !c.archiviato || c.id === assegnato)
    .sort((x, y) => confrontaNomi(x.nome, y.nome));
  const nessunaScelta = scelte.length === 0;
  const aiuto = nessunaScelta && (
    <>
      {conti.length === 0 ? "Aggiungi" : "Riattiva o aggiungi"} un conto dalle{" "}
      <LinkImpostazioni sezione="conti">Impostazioni</LinkImpostazioni>.
    </>
  );
  return (
    <Campo id={id} etichetta={etichetta} errore={errore} aiuto={aiuto}>
      <SceltaConSuggerimenti
        rif={rif}
        id={id}
        aria-label={etichetta ? undefined : "Conto"}
        size={size}
        suggerimenti={[
          { value: null, label: "Nessun conto" },
          ...scelte.map((c) => ({ value: c.id, label: c.archiviato ? `${c.nome} (archiviato)` : c.nome })),
        ]}
        vuoto="Nessun conto trovato"
        disabled={disabled || nessunaScelta}
        valore={valore}
        onCambia={onCambia}
        onBlur={onBlur}
        sceglieAllUscita={sceglieAllUscita}
        {...attributiErrore(id, errore, nessunaScelta)}
      />
    </Campo>
  );
}
