import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";

import { Input } from "@/components/ui/input";
import { attributiErrore } from "@/components/movimenti/formMovimento";
import { chiaveCella, evidenziaValore, fineEvidenzaValore, useCellaEvidenziata } from "@/lib/evidenza";
import { formattaNumero, importoDaDigitare, interpretaValore } from "@/lib/formato";
import { attributoCella, type Direzione, direzioneDaTasto, useGriglia } from "@/lib/griglia";
import { useSalvaValore } from "@/lib/query";

/**
 * Dove va il focus quando il campo si chiude: `resta` sulla cella (Esc), una
 * `Direzione` verso la cella vicina (Invio, Tab; ai bordi resta sulla cella),
 * `null` dove l'utente l'ha portato (clic altrove).
 */
type Spostamento = "resta" | Direzione | null;

type Props = {
  voceId: number;
  nomeVoce: string;
  anno: number;
  /** Mese di riferimento del periodo (1–12): quello che la cella mostra e scrive. */
  mese: number;
  nomePeriodo: string;
  /** Centesimi, o `null` se il mese è vuoto (diverso da zero). */
  valore: number | null;
};

/**
 * Cella del Valore di una Voce in un periodo, nella griglia della tabella: solo
 * la cella attiva è raggiungibile con Tab, le frecce (Home/Fine, con Ctrl/⌘
 * tutta la griglia) spostano la cella attiva senza aprirla. Un clic, Invio o
 * Spazio apre il campo; Invio salva e scende alla Voce sotto (Maiusc+Invio
 * sale), Tab salva e va al periodo a destra (Maiusc+Tab a sinistra), uscire dal
 * campo salva, Esc annulla e torna alla cella. Campo vuoto + salva cancella il
 * Valore; zero è un Valore. Salvata, la cella si evidenzia come la riga salvata
 * del Registro.
 */
export function CellaValore({ voceId, nomeVoce, anno, mese, nomePeriodo, valore }: Props) {
  const [aperta, setAperta] = useState(false);
  const chiave = chiaveCella(voceId, anno, mese);
  const evidenziata = useCellaEvidenziata(chiave);
  const griglia = useGriglia();
  const attiva = griglia.attiva?.voceId === voceId && griglia.attiva.mese === mese;
  const bottone = useRef<HTMLButtonElement>(null);
  // Esc, Invio e Tab chiudono con il focus nel campo: a bottone di nuovo
  // montato va sulla cella o su quella vicina. Uscire dal campo (clic altrove)
  // lo lascia dove l'utente l'ha portato.
  const dopoChiusura = useRef<Spostamento>(null);

  useEffect(() => {
    const spostamento = dopoChiusura.current;
    if (aperta || spostamento === null) return;
    dopoChiusura.current = null;
    if (spostamento === "resta") bottone.current?.focus();
    else griglia.onSposta({ voceId, mese }, spostamento);
  }, [aperta, griglia, voceId, mese]);

  const descrizione = `${nomeVoce}, ${nomePeriodo}`;
  return (
    <td
      data-evidenziato={evidenziata || undefined}
      onAnimationEnd={evidenziata ? fineEvidenzaValore : undefined}
      className="relative p-0 text-right data-evidenziato:animate-[evidenzia-riga_1.6s_ease-out]"
    >
      {aperta ? (
        <CampoValore
          voceId={voceId}
          anno={anno}
          mese={mese}
          descrizione={descrizione}
          valore={valore}
          onSalvato={() => evidenziaValore(chiave)}
          onChiudi={(spostamento) => {
            dopoChiusura.current = spostamento;
            setAperta(false);
          }}
        />
      ) : (
        <button
          ref={bottone}
          type="button"
          tabIndex={attiva ? 0 : -1}
          data-cella={attributoCella({ voceId, mese })}
          aria-label={`${descrizione}: ${valore === null ? "vuoto" : `${formattaNumero(valore)} €`}`}
          className="block w-full cursor-text px-3 py-1.5 text-right outline-none hover:bg-muted/60 focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-inset"
          onClick={() => setAperta(true)}
          onFocus={() => griglia.onAttiva({ voceId, mese })}
          onKeyDown={(evento) => {
            const direzione = direzioneDaTasto(evento);
            if (direzione === null || evento.altKey || evento.shiftKey) return;
            evento.preventDefault();
            griglia.onSposta({ voceId, mese }, direzione);
          }}
        >
          {valore === null ? (
            // Vuoto ≠ zero: un trattino tenue, mai «0,00».
            <span aria-hidden="true" className="text-muted-foreground/50">
              –
            </span>
          ) : (
            formattaNumero(valore)
          )}
        </button>
      )}
    </td>
  );
}

function CampoValore({
  voceId,
  anno,
  mese,
  descrizione,
  valore,
  onSalvato,
  onChiudi,
}: {
  voceId: number;
  anno: number;
  mese: number;
  descrizione: string;
  valore: number | null;
  onSalvato: () => void;
  /** Dove portare il focus dopo la chiusura. */
  onChiudi: (spostamento: Spostamento) => void;
}) {
  const id = useId();
  const salvaValore = useSalvaValore();
  const [testo, setTesto] = useState(valore === null ? "" : importoDaDigitare(valore));
  const [errore, setErrore] = useState<string>();
  const campo = useRef<HTMLInputElement>(null);
  // Ref, non stato: Invio e l'uscita dal campo arrivano nello stesso istante.
  const inCorso = useRef(false);
  const chiusa = useRef(false);

  useEffect(() => {
    campo.current?.focus();
    campo.current?.select();
  }, []);

  function chiudi(spostamento: Spostamento) {
    chiusa.current = true;
    onChiudi(spostamento);
  }

  function salva(spostamento: Spostamento) {
    if (chiusa.current || inCorso.current) return;
    const vuoto = !testo.trim();
    if (!vuoto) {
      const letto = interpretaValore(testo);
      if ("errore" in letto) {
        setErrore(letto.errore);
        return;
      }
      if (letto.centesimi === valore) return chiudi(spostamento);
    } else if (valore === null) return chiudi(spostamento);

    inCorso.current = true;
    // `mutateAsync`: con il refetch la Voce può sparire (anno di una Voce chiusa) e smontare la cella.
    salvaValore
      .mutateAsync({ voceId, anno, mese, importo: testo })
      .then(
        () => {
          onSalvato();
          chiudi(spostamento);
        },
        (e: Error) => setErrore(e.message),
      )
      .finally(() => {
        inCorso.current = false;
      });
  }

  function tastiera(evento: KeyboardEvent<HTMLInputElement>) {
    if (evento.nativeEvent.isComposing) return;
    if (evento.key === "Escape") {
      evento.preventDefault();
      chiudi("resta");
    } else if (evento.key === "Enter") {
      evento.preventDefault();
      salva(evento.shiftKey ? "su" : "giu");
    } else if (evento.key === "Tab") {
      // Come in un foglio di calcolo: Tab resta nella griglia.
      evento.preventDefault();
      salva(evento.shiftKey ? "sinistra" : "destra");
    }
  }

  const idCampo = `${id}-valore`;
  return (
    <>
      <Input
        ref={campo}
        id={idCampo}
        aria-label={`Valore di ${descrizione} (€)`}
        inputMode="decimal"
        autoComplete="off"
        disabled={salvaValore.isPending}
        className="h-8 rounded-none border-0 px-3 text-right tabular-nums ring-inset focus-visible:ring-3"
        value={testo}
        onChange={(e) => {
          setTesto(e.target.value);
          setErrore(undefined);
        }}
        onKeyDown={tastiera}
        onBlur={() => salva(null)}
        {...attributiErrore(idCampo, errore)}
      />
      {errore && (
        <p
          id={`${idCampo}-errore`}
          role="alert"
          className="absolute top-full right-0 z-20 mt-1 w-max max-w-56 rounded-md border bg-popover px-2 py-1 text-left text-xs text-destructive shadow-sm"
        >
          {errore}
        </p>
      )}
    </>
  );
}
