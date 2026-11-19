import { useId, useRef, useState, type FormEvent } from "react";
import { toast } from "sonner";

import type { Categoria } from "@/bindings/Categoria";
import { erroreDelNome } from "@/components/categorie/errori";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useArchiviaCategoria, useRinominaCategoria } from "@/lib/query";

function conteggio(movimenti: number) {
  return `${movimenti} ${movimenti === 1 ? "movimento" : "movimenti"}`;
}

type Props = {
  categoria: Categoria;
  inRinomina: boolean;
  onRinomina: () => void;
  onFineRinomina: () => void;
};

/**
 * Una Categoria nella colonna del suo Tipo: nome, n. Movimenti, Rinomina inline,
 * Archivia / Riattiva (archiviare offre «Annulla» nel toast).
 */
export function RigaCategoria({ categoria, inRinomina, onRinomina, onFineRinomina }: Props) {
  const bottoneRinomina = useRef<HTMLButtonElement>(null);
  const archivia = useArchiviaCategoria();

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

  function chiudi() {
    onFineRinomina();
    // Il bottone riappare al render successivo: il focus torna lì.
    requestAnimationFrame(() => bottoneRinomina.current?.focus());
  }

  if (inRinomina) {
    return (
      <li className="py-1.5">
        <FormRinomina categoria={categoria} onChiudi={chiudi} />
      </li>
    );
  }

  return (
    <li className="flex min-h-10 items-center gap-2 py-1.5">
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span className={`truncate ${categoria.archiviata ? "text-muted-foreground" : ""}`}>{categoria.nome}</span>
          {categoria.archiviata && <Badge variant="secondary">Archiviata</Badge>}
        </div>
        <p className="text-xs text-muted-foreground tabular-nums">{conteggio(categoria.movimenti)}</p>
      </div>
      <Button
        ref={bottoneRinomina}
        variant="ghost"
        size="sm"
        onClick={onRinomina}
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
    </li>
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
