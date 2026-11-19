import { useId, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
import { toast } from "sonner";

import type { Categoria } from "@/bindings/Categoria";
import { erroreDelNome } from "@/components/categorie/errori";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import {
  useArchiviaCategoria,
  useCategorie,
  useEliminaCategoria,
  useRiassegnaMovimenti,
  useRinominaCategoria,
  useAnnullaEliminazioneCategoria,
} from "@/lib/query";

function conteggio(movimenti: number) {
  return `${movimenti} ${movimenti === 1 ? "movimento" : "movimenti"}`;
}

/** Form aperto nella riga al posto delle azioni (uno alla volta nel dialog). */
export type AzioneRiga = "rinomina" | "riassegna";

type Props = {
  categoria: Categoria;
  inModifica: AzioneRiga | null;
  onAzione: (azione: AzioneRiga) => void;
  onFine: () => void;
};

/**
 * Una Categoria nella colonna del suo Tipo: nome, n. Movimenti e azioni
 * Rinomina (inline) · Archivia / Riattiva · Riassegna… (inline, solo se ha
 * Movimenti) · Elimina (solo se vuota). Archiviare ed eliminare offrono
 * «Annulla» nel toast.
 */
export function RigaCategoria({ categoria, inModifica, onAzione, onFine }: Props) {
  const idSpiegazione = useId();
  const bottoneRinomina = useRef<HTMLButtonElement>(null);
  const bottoneRiassegna = useRef<HTMLButtonElement>(null);
  const bottoneElimina = useRef<HTMLButtonElement>(null);
  const archivia = useArchiviaCategoria();
  const elimina = useEliminaCategoria();
  const annullaEliminazione = useAnnullaEliminazioneCategoria();
  const inUso = categoria.movimenti > 0;

  function cambiaArchiviazione() {
    const archiviata = !categoria.archiviata;
    // `mutateAsync`: il toast «Annulla» può scattare a dialog chiuso (riga smontata).
    archivia.mutateAsync({ id: categoria.id, archiviata }).then(
      () => {
        if (!archiviata) {
          toast.success(`Categoria «${categoria.nome}» riattivata.`);
          return;
        }
        toast.success(`Categoria «${categoria.nome}» archiviata.`, {
          action: {
            label: "Annulla",
            onClick: () => {
              archivia
                .mutateAsync({ id: categoria.id, archiviata: false })
                .catch((e: Error) => toast.error(`Impossibile riattivare la categoria: ${e.message}`));
            },
          },
        });
      },
      (e: Error) =>
        toast.error(
          `Impossibile ${archiviata ? "archiviare" : "riattivare"} la categoria: ${e.message}`,
        ),
    );
  }

  function eliminaCategoria() {
    if (inUso) return; // bottone disabilitato ma focalizzabile: nessuna azione
    // La riga sparisce dopo il refetch: `mutateAsync`, non le callback di `mutate`.
    elimina.mutateAsync(categoria.id).then(
      (eliminata) =>
        toast.success(`Categoria «${eliminata.nome}» eliminata.`, {
          action: {
            label: "Annulla",
            // `core` la ricrea com'era (era vuota: nessun Movimento da ricollegare).
            onClick: () => {
              annullaEliminazione
                .mutateAsync(eliminata)
                .catch((e: Error) => toast.error(`Impossibile ripristinare la categoria: ${e.message}`));
            },
          },
        }),
      (e: Error) => toast.error(`Impossibile eliminare la categoria: ${e.message}`),
    );
  }

  function chiudi(azione: AzioneRiga, riassegnati = false) {
    onFine();
    // Il bottone riappare al render successivo: il focus torna lì. Dopo una
    // riassegnazione «Riassegna…» sparisce e «Elimina» diventa attivo.
    requestAnimationFrame(() => {
      const bersaglio =
        azione === "rinomina" ? bottoneRinomina : riassegnati ? bottoneElimina : bottoneRiassegna;
      (bersaglio.current ?? bottoneElimina.current)?.focus();
    });
  }

  if (inModifica === "rinomina") {
    return (
      <li className="py-1.5">
        <FormRinomina categoria={categoria} onChiudi={() => chiudi("rinomina")} />
      </li>
    );
  }
  if (inModifica === "riassegna") {
    return (
      <li className="py-1.5">
        <FormRiassegna categoria={categoria} onChiudi={(riassegnati) => chiudi("riassegna", riassegnati)} />
      </li>
    );
  }

  return (
    <li className="flex min-h-10 flex-wrap items-center gap-x-2 gap-y-1 py-1.5">
      <div className="min-w-32 flex-1">
        <div className="flex items-center gap-2">
          <span className={`truncate ${categoria.archiviata ? "text-muted-foreground" : ""}`}>{categoria.nome}</span>
          {categoria.archiviata && <Badge variant="secondary">Archiviata</Badge>}
        </div>
        <p className="text-xs text-muted-foreground tabular-nums">{conteggio(categoria.movimenti)}</p>
      </div>
      <div className="ml-auto flex flex-wrap justify-end gap-0.5">
        <Button
          ref={bottoneRinomina}
          variant="ghost"
          size="sm"
          onClick={() => onAzione("rinomina")}
          aria-label={`Rinomina «${categoria.nome}»`}
        >
          Rinomina
        </Button>
        <Button
          variant="ghost"
          size="sm"
          onClick={cambiaArchiviazione}
          disabled={archivia.isPending}
          aria-label={`${categoria.archiviata ? "Riattiva" : "Archivia"} «${categoria.nome}»`}
        >
          {categoria.archiviata ? "Riattiva" : "Archivia"}
        </Button>
        {inUso && (
          <Button
            ref={bottoneRiassegna}
            variant="ghost"
            size="sm"
            onClick={() => onAzione("riassegna")}
            aria-label={`Riassegna i movimenti di «${categoria.nome}»`}
          >
            Riassegna…
          </Button>
        )}
        <Button
          ref={bottoneElimina}
          variant="ghost"
          size="sm"
          className="text-destructive hover:text-destructive aria-disabled:cursor-not-allowed aria-disabled:text-muted-foreground aria-disabled:opacity-60 aria-disabled:hover:bg-transparent"
          onClick={eliminaCategoria}
          // Disabilitato ma focalizzabile, così la spiegazione arriva anche da tastiera.
          disabled={inUso || elimina.isPending}
          focusableWhenDisabled
          title={inUso ? spiegazioneInUso(categoria) : undefined}
          aria-describedby={inUso ? idSpiegazione : undefined}
          aria-label={`Elimina «${categoria.nome}»`}
        >
          Elimina
        </Button>
        {inUso && (
          <span id={idSpiegazione} className="sr-only">
            {spiegazioneInUso(categoria)}
          </span>
        )}
      </div>
    </li>
  );
}

function spiegazioneInUso(categoria: Categoria) {
  return `Ha ${conteggio(categoria.movimenti)}: archiviala invece di eliminarla, oppure riassegna prima i movimenti.`;
}

/** Sposta tutti i Movimenti su un'altra Categoria attiva dello stesso Tipo. */
function FormRiassegna({
  categoria,
  onChiudi,
}: {
  categoria: Categoria;
  onChiudi: (riassegnati: boolean) => void;
}) {
  const id = useId();
  const { data: categorie = [] } = useCategorie();
  const destinazioni = categorie.filter((c) => c.tipo === categoria.tipo && !c.archiviata && c.id !== categoria.id);
  const [scelta, setScelta] = useState("");
  const [errore, setErrore] = useState<string | null>(null);
  const riassegna = useRiassegnaMovimenti();

  function invia(evento: FormEvent) {
    evento.preventDefault();
    const destinazione = destinazioni.find((c) => String(c.id) === scelta);
    if (!destinazione) {
      setErrore("Scegli una categoria.");
      return;
    }
    riassegna.mutateAsync({ da: categoria.id, a: destinazione.id }).then(
      (spostati) => {
        toast.success(
          `${spostati === 1 ? "1 movimento spostato" : `${spostati} movimenti spostati`} da «${categoria.nome}» a «${destinazione.nome}».`,
        );
        onChiudi(true);
      },
      (e: Error) => toast.error(`Impossibile riassegnare i movimenti: ${e.message}`),
    );
  }

  function tasto(e: KeyboardEvent) {
    // Esc annulla la riassegnazione; il dialog resta aperto (vedi GestisciCategorie).
    if (e.key === "Escape") onChiudi(false);
  }

  return (
    <form onSubmit={invia} onKeyDown={tasto} className="flex flex-col gap-1" noValidate>
      {destinazioni.length === 0 ? (
        <div className="flex items-center gap-1.5">
          <p role="status" className="flex-1 text-sm text-muted-foreground">
            Nessun’altra categoria attiva di {categoria.tipo === "entrata" ? "Entrata" : "Uscita"} su cui spostare i
            movimenti di «{categoria.nome}».
          </p>
          <Button type="button" variant="ghost" size="sm" className="h-8" autoFocus onClick={() => onChiudi(false)}>
            Annulla
          </Button>
        </div>
      ) : (
        <>
          <label htmlFor={`${id}-destinazione`} className="text-xs text-muted-foreground">
            Sposta {conteggio(categoria.movimenti)} di «{categoria.nome}» su:
          </label>
          <div className="flex gap-1.5">
            <NativeSelect
              id={`${id}-destinazione`}
              className="min-w-0 flex-1"
              value={scelta}
              autoFocus
              aria-invalid={errore ? true : undefined}
              aria-describedby={errore ? `${id}-errore` : undefined}
              onChange={(e) => {
                setScelta(e.target.value);
                setErrore(null);
              }}
            >
              <NativeSelectOption value="">Scegli una categoria</NativeSelectOption>
              {destinazioni.map((c) => (
                <NativeSelectOption key={c.id} value={c.id}>
                  {c.nome}
                </NativeSelectOption>
              ))}
            </NativeSelect>
            <Button type="submit" size="sm" className="h-8" disabled={riassegna.isPending}>
              Sposta
            </Button>
            <Button type="button" variant="ghost" size="sm" className="h-8" onClick={() => onChiudi(false)}>
              Annulla
            </Button>
          </div>
        </>
      )}
      {errore && (
        <p id={`${id}-errore`} role="alert" className="text-xs text-destructive">
          {errore}
        </p>
      )}
    </form>
  );
}

function FormRinomina({ categoria, onChiudi }: { categoria: Categoria; onChiudi: () => void }) {
  const id = useId();
  const [nome, setNome] = useState(categoria.nome);
  const [errore, setErrore] = useState<string | null>(null);
  const rinomina = useRinominaCategoria();

  function invia(evento: FormEvent) {
    evento.preventDefault();
    rinomina.mutate(
      { id: categoria.id, nome },
      {
        onSuccess: (rinominata) => {
          if (rinominata.nome !== categoria.nome) toast.success(`Categoria rinominata in «${rinominata.nome}».`);
          onChiudi();
        },
        onError: (e) => {
          const messaggio = erroreDelNome(e);
          if (messaggio) setErrore(messaggio);
          else toast.error(`Impossibile rinominare la categoria: ${e.message}`);
        },
      },
    );
  }

  return (
    <form onSubmit={invia} className="flex flex-col gap-1" noValidate>
      <div className="flex gap-1.5">
        <label htmlFor={`${id}-nome`} className="sr-only">
          Nuovo nome per «{categoria.nome}»
        </label>
        <Input
          id={`${id}-nome`}
          value={nome}
          autoFocus
          autoComplete="off"
          onFocus={(e) => e.currentTarget.select()}
          aria-invalid={errore ? true : undefined}
          aria-describedby={errore ? `${id}-errore` : undefined}
          onChange={(e) => {
            setNome(e.target.value);
            setErrore(null);
          }}
          onKeyDown={(e) => {
            // Esc annulla la rinomina; il dialog resta aperto (vedi GestisciCategorie).
            if (e.key === "Escape") onChiudi();
          }}
        />
        <Button type="submit" size="sm" className="h-8" disabled={rinomina.isPending}>
          Salva
        </Button>
        <Button type="button" variant="ghost" size="sm" className="h-8" onClick={onChiudi}>
          Annulla
        </Button>
      </div>
      {errore && (
        <p id={`${id}-errore`} role="alert" className="text-xs text-destructive">
          {errore}
        </p>
      )}
    </form>
  );
}
