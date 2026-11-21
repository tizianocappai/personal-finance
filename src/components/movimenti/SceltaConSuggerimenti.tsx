import { Combobox as ComboboxPrimitive } from "@base-ui/react";
import { useRef, useState, type KeyboardEvent, type Ref } from "react";

import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList } from "@/components/ui/combobox";
import { cn } from "@/lib/utils";

/** Una scelta: `value` è l'id (`null` = nessuno, es. «Nessun conto»), `label` il testo mostrato e cercato. */
export type Suggerimento = { value: number | null; label: string };

/** «Nessuno» come valore del Combobox: per Base UI `null` vuol dire «nessuna scelta». */
const NESSUNO = "nessuno";
type Chiave = number | typeof NESSUNO;

function chiave(valore: number | null): Chiave {
  return valore ?? NESSUNO;
}

/**
 * Campo con autocompletamento per Categoria e Conto (Combobox di Base UI, modello
 * ARIA combobox): si scrive per filtrare (contiene, senza badare a maiuscole e
 * accenti), frecce per scorrere. Con il popup aperto Invio sceglie il
 * suggerimento evidenziato (il primo che corrisponde), o chiude e basta se
 * nessuno corrisponde, e non invia mai il form; un secondo Invio, a popup
 * chiuso, arriva al form. Esc a
 * popup aperto lo chiude e basta; a popup chiuso arriva al form (annulla la
 * modifica) senza svuotare la scelta. Con `sceglieAllUscita` (cella in
 * modifica) uscire dal campo dopo aver scritto sceglie il suggerimento evidenziato.
 */
export function SceltaConSuggerimenti({
  id,
  suggerimenti,
  valore,
  onCambia,
  rif,
  vuoto,
  placeholder,
  disabled = false,
  size = "default",
  onBlur,
  sceglieAllUscita = false,
  ...aria
}: {
  id: string;
  suggerimenti: Suggerimento[];
  valore: number | null;
  onCambia: (valore: number | null) => void;
  rif: Ref<HTMLInputElement>;
  /** Testo quando nessun suggerimento corrisponde a quanto scritto. */
  vuoto: string;
  placeholder?: string;
  disabled?: boolean;
  size?: "sm" | "default";
  /** Uscendo dal campo con un suggerimento evidenziato: `onCambia` con quello, al posto di `onBlur`. */
  onBlur?: () => void;
  sceglieAllUscita?: boolean;
  "aria-label"?: string;
  "aria-invalid"?: boolean;
  "aria-describedby"?: string;
}) {
  const [aperto, setAperto] = useState(false);
  // Valori primitivi, non oggetti: un oggetto nuovo a ogni render farebbe
  // riscrivere a Base UI il testo digitato con l'etichetta della scelta.
  const chiavi = suggerimenti.map((s) => chiave(s.value));
  const etichette = new Map(suggerimenti.map((s) => [chiave(s.value), s.label]));
  const filtro = ComboboxPrimitive.useFilter({ value: chiave(valore) });
  const etichetta = (scelta: Chiave) => etichette.get(scelta) ?? "";
  // Ref, non stato: servono solo all'uscita dal campo, non al render.
  const evidenziato = useRef<Chiave | undefined>(undefined);
  // Testo scritto e non ancora confermato da una scelta. Non basta `aperto`:
  // Tab e il clic fuori chiudono il popup prima che arrivi il blur.
  const scritto = useRef(false);

  function uscita() {
    const scelta = evidenziato.current;
    if (sceglieAllUscita && scritto.current && scelta !== undefined && scelta !== chiave(valore)) {
      onCambia(scelta === NESSUNO ? null : scelta);
    } else onBlur?.();
  }

  function tastiPopup(evento: KeyboardEvent<HTMLInputElement> & { preventBaseUIHandler: () => void }) {
    if (evento.key === "Enter" && aperto) {
      // Senza suggerimento evidenziato Base UI lascerebbe passare Invio, e il
      // form salverebbe la scelta precedente con il testo sbagliato nel campo.
      evento.preventDefault();
      evento.stopPropagation();
    } else if (evento.key === "Escape") {
      // Aperto: chiude solo il popup, non la riga o la cella in modifica.
      if (aperto) evento.stopPropagation();
      // Chiuso: Base UI svuoterebbe la scelta; qui Esc annulla la modifica.
      else evento.preventBaseUIHandler();
    }
  }

  return (
    <Combobox<Chiave>
      items={chiavi}
      value={chiave(valore)}
      onValueChange={(scelta) => {
        scritto.current = false;
        onCambia(scelta === null || scelta === NESSUNO ? null : scelta);
      }}
      onInputValueChange={(testo, dettagli) => {
        if (dettagli.reason === "input-change") scritto.current = testo.trim() !== "";
      }}
      itemToStringLabel={etichetta}
      // «Nessun conto» solo se si scrive il suo inizio: altrimenti «cont…»
      // evidenzierebbe lui, primo in lista, al posto di «Contanti».
      filter={(scelta, testo) =>
        scelta === NESSUNO ? filtro.startsWith(scelta, testo, etichetta) : filtro.contains(scelta, testo, etichetta)
      }
      open={aperto}
      onOpenChange={setAperto}
      onItemHighlighted={(scelta) => {
        evidenziato.current = scelta;
      }}
      autoHighlight
      disabled={disabled}
    >
      <ComboboxInput
        ref={rif}
        id={id}
        placeholder={placeholder}
        autoComplete="off"
        onKeyDown={tastiPopup}
        onBlur={uscita}
        className={cn("w-full", size === "sm" && "h-7")}
        {...aria}
      />
      <ComboboxContent>
        <ComboboxEmpty>{vuoto}</ComboboxEmpty>
        <ComboboxList>
          {(scelta: Chiave) => (
            <ComboboxItem key={scelta} value={scelta}>
              {etichetta(scelta)}
            </ComboboxItem>
          )}
        </ComboboxList>
      </ComboboxContent>
    </Combobox>
  );
}
