import { useId, useRef } from "react";
import { toast } from "sonner";

import type { Conto } from "@/bindings/Conto";
import { RiassegnaConto } from "@/components/conti/RiassegnaConto";
import { CODICI_NOME_CONTO, erroreDelNome } from "@/components/impostazioni/errori";
import { FormRinomina } from "@/components/impostazioni/FormRinomina";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { conteggioMovimenti } from "@/lib/formato";
import { useAnnullaEliminazioneConto, useArchiviaConto, useEliminaConto, useRinominaConto } from "@/lib/query";

/** Form aperto nella riga al posto delle azioni (uno alla volta nel tab). */
export type AzioneRigaConto = "rinomina" | "riassegna";

type Props = {
  conto: Conto;
  inModifica: AzioneRigaConto | null;
  onAzione: (azione: AzioneRigaConto) => void;
  onFine: () => void;
};

/**
 * Un Conto nell'elenco del tab «Conti»: nome, stato archiviato, n. Movimenti e
 * azioni Rinomina (inline) · Archivia / Riattiva · Riassegna… (inline, solo se
 * ha Movimenti) · Elimina (solo se senza Movimenti). Archiviare ed eliminare
 * offrono «Annulla» nel toast.
 */
export function RigaConto({ conto, inModifica, onAzione, onFine }: Props) {
  const idSpiegazione = useId();
  const bottoneRinomina = useRef<HTMLButtonElement>(null);
  const bottoneArchivia = useRef<HTMLButtonElement>(null);
  const bottoneRiassegna = useRef<HTMLButtonElement>(null);
  const bottoneElimina = useRef<HTMLButtonElement>(null);
  const rinomina = useRinominaConto();
  const archivia = useArchiviaConto();
  const elimina = useEliminaConto();
  const annullaEliminazione = useAnnullaEliminazioneConto();
  const inUso = conto.movimenti > 0;

  function cambiaArchiviazione() {
    const archiviato = !conto.archiviato;
    const avevaIlFocus = document.activeElement === bottoneArchivia.current;
    // `mutateAsync`: il toast «Annulla» può scattare a pagina lasciata (riga smontata).
    archivia.mutateAsync({ id: conto.id, archiviato }).then(
      () => {
        // La riga cambia posto (archiviati in fondo): il focus resta sul bottone.
        if (avevaIlFocus) requestAnimationFrame(() => bottoneArchivia.current?.focus());
        if (!archiviato) {
          toast.success(`Conto «${conto.nome}» riattivato.`);
          return;
        }
        toast.success(`Conto «${conto.nome}» archiviato.`, {
          action: {
            label: "Annulla",
            onClick: () => {
              archivia
                .mutateAsync({ id: conto.id, archiviato: false })
                .catch((e: Error) => toast.error(`Impossibile riattivare il conto: ${e.message}`));
            },
          },
        });
      },
      (e: Error) => toast.error(`Impossibile ${archiviato ? "archiviare" : "riattivare"} il conto: ${e.message}`),
    );
  }

  function eliminaConto() {
    if (inUso) return; // bottone disabilitato ma focalizzabile: nessuna azione
    // La riga sparisce dopo il refetch: `mutateAsync`, non le callback di `mutate`.
    elimina.mutateAsync(conto.id).then(
      (eliminato) =>
        toast.success(`Conto «${eliminato.nome}» eliminato.`, {
          action: {
            label: "Annulla",
            // `core` lo ricrea com'era, con lo stesso id (era senza Movimenti).
            onClick: () => {
              annullaEliminazione
                .mutateAsync(eliminato)
                .catch((e: Error) => toast.error(`Impossibile ripristinare il conto: ${e.message}`));
            },
          },
        }),
      (e: Error) => toast.error(`Impossibile eliminare il conto: ${e.message}`),
    );
  }

  function chiudiRinomina() {
    onFine();
    // Il bottone riappare al render successivo: il focus torna lì.
    requestAnimationFrame(() => bottoneRinomina.current?.focus());
  }

  function salvaNome(nome: string) {
    return rinomina.mutateAsync({ id: conto.id, nome }).then(
      (rinominato) => {
        if (rinominato.nome !== conto.nome) toast.success(`Conto rinominato in «${rinominato.nome}».`);
        chiudiRinomina();
        return null;
      },
      (e: Error) => {
        const messaggio = erroreDelNome(e, CODICI_NOME_CONTO);
        if (!messaggio) toast.error(`Impossibile rinominare il conto: ${e.message}`);
        return messaggio;
      },
    );
  }

  function chiudiRiassegna(riassegnati: boolean) {
    onFine();
    // Dopo la riassegnazione il Conto è vuoto: «Riassegna…» sparisce e il
    // focus va su «Elimina», ora attivo (il refetch è già avvenuto).
    requestAnimationFrame(() =>
      ((riassegnati ? null : bottoneRiassegna.current) ?? bottoneElimina.current)?.focus(),
    );
  }

  if (inModifica === "rinomina") {
    return (
      <li className="py-1.5">
        <FormRinomina nome={conto.nome} onSalva={salvaNome} onChiudi={chiudiRinomina} />
      </li>
    );
  }
  if (inModifica === "riassegna") {
    return (
      <li className="py-1.5">
        <RiassegnaConto conto={conto} onChiudi={chiudiRiassegna} />
      </li>
    );
  }

  return (
    <li className="group/riga flex min-h-10 flex-wrap items-center gap-x-2 gap-y-1 py-1.5">
      <div className="min-w-32 flex-1">
        <div className="flex items-center gap-2">
          <span className={`truncate ${conto.archiviato ? "text-muted-foreground" : ""}`}>{conto.nome}</span>
          {conto.archiviato && <Badge variant="secondary">Archiviato</Badge>}
        </div>
        <p className="text-xs text-muted-foreground tabular-nums">{conteggioMovimenti(conto.movimenti)}</p>
      </div>
      <div className="ml-auto flex flex-wrap justify-end gap-0.5 text-muted-foreground group-hover/riga:text-foreground group-focus-within/riga:text-foreground">
        <Button
          ref={bottoneRinomina}
          variant="ghost"
          size="sm"
          onClick={() => onAzione("rinomina")}
          aria-label={`Rinomina «${conto.nome}»`}
        >
          Rinomina
        </Button>
        <Button
          ref={bottoneArchivia}
          variant="ghost"
          size="sm"
          onClick={cambiaArchiviazione}
          disabled={archivia.isPending}
          aria-label={`${conto.archiviato ? "Riattiva" : "Archivia"} «${conto.nome}»`}
        >
          {conto.archiviato ? "Riattiva" : "Archivia"}
        </Button>
        {inUso && (
          <Button
            ref={bottoneRiassegna}
            variant="ghost"
            size="sm"
            onClick={() => onAzione("riassegna")}
            aria-label={`Riassegna i movimenti di «${conto.nome}»`}
          >
            Riassegna…
          </Button>
        )}
        <Button
          ref={bottoneElimina}
          variant="ghost"
          size="sm"
          className="text-destructive hover:text-destructive aria-disabled:cursor-not-allowed aria-disabled:text-muted-foreground aria-disabled:opacity-60 aria-disabled:hover:bg-transparent"
          onClick={eliminaConto}
          // Disabilitato ma focalizzabile, così la spiegazione arriva anche da tastiera.
          disabled={inUso || elimina.isPending}
          focusableWhenDisabled
          title={inUso ? spiegazioneInUso(conto) : undefined}
          aria-describedby={inUso ? idSpiegazione : undefined}
          aria-label={`Elimina «${conto.nome}»`}
        >
          Elimina
        </Button>
        {inUso && (
          <span id={idSpiegazione} className="sr-only">
            {spiegazioneInUso(conto)}
          </span>
        )}
      </div>
    </li>
  );
}

function spiegazioneInUso(conto: Conto) {
  return `Ha ${conteggioMovimenti(conto.movimenti)}: archivialo invece di eliminarlo, oppure riassegna prima i movimenti.`;
}

