import { useId, useRef } from "react";
import { toast } from "sonner";

import type { CategoriaPatrimoniale } from "@/bindings/CategoriaPatrimoniale";
import { CODICI_NOME_CATEGORIA_PATRIMONIALE, erroreDelNome } from "@/components/impostazioni/errori";
import { FormRinomina } from "@/components/impostazioni/FormRinomina";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { conteggioVoci } from "@/lib/formato";
import {
  useAnnullaEliminazioneCategoriaPatrimoniale,
  useArchiviaCategoriaPatrimoniale,
  useEliminaCategoriaPatrimoniale,
  useRinominaCategoriaPatrimoniale,
} from "@/lib/query";

type Props = {
  categoria: CategoriaPatrimoniale;
  inRinomina: boolean;
  onRinomina: () => void;
  onFine: () => void;
};

/**
 * Una Categoria patrimoniale nella colonna del suo lato: nome, n. Voci e
 * azioni Rinomina (inline) · Archivia / Riattiva · Elimina (solo se senza
 * Voci). Archiviare ed eliminare offrono «Annulla» nel toast. Il lato non si
 * cambia: nessuna azione lo tocca.
 */
export function RigaCategoriaPatrimoniale({ categoria, inRinomina, onRinomina, onFine }: Props) {
  const idSpiegazione = useId();
  const bottoneRinomina = useRef<HTMLButtonElement>(null);
  const rinomina = useRinominaCategoriaPatrimoniale();
  const archivia = useArchiviaCategoriaPatrimoniale();
  const elimina = useEliminaCategoriaPatrimoniale();
  const annullaEliminazione = useAnnullaEliminazioneCategoriaPatrimoniale();
  const inUso = categoria.voci > 0;

  function cambiaArchiviazione() {
    const archiviata = !categoria.archiviata;
    // `mutateAsync`: il toast «Annulla» può scattare a pagina lasciata (riga smontata).
    archivia.mutateAsync({ id: categoria.id, archiviata }).then(
      () => {
        if (!archiviata) {
          toast.success(`Categoria patrimoniale «${categoria.nome}» riattivata.`);
          return;
        }
        toast.success(`Categoria patrimoniale «${categoria.nome}» archiviata.`, {
          action: {
            label: "Annulla",
            onClick: () => {
              archivia
                .mutateAsync({ id: categoria.id, archiviata: false })
                .catch((e: Error) => toast.error(`Impossibile riattivare la categoria patrimoniale: ${e.message}`));
            },
          },
        });
      },
      (e: Error) =>
        toast.error(`Impossibile ${archiviata ? "archiviare" : "riattivare"} la categoria patrimoniale: ${e.message}`),
    );
  }

  function eliminaCategoria() {
    if (inUso) return; // bottone disabilitato ma focalizzabile: nessuna azione
    // La riga sparisce dopo il refetch: `mutateAsync`, non le callback di `mutate`.
    elimina.mutateAsync(categoria.id).then(
      (eliminata) =>
        toast.success(`Categoria patrimoniale «${eliminata.nome}» eliminata.`, {
          action: {
            label: "Annulla",
            // `core` la ricrea com'era, con lo stesso id (era senza Voci).
            onClick: () => {
              annullaEliminazione
                .mutateAsync(eliminata)
                .catch((e: Error) => toast.error(`Impossibile ripristinare la categoria patrimoniale: ${e.message}`));
            },
          },
        }),
      (e: Error) => toast.error(`Impossibile eliminare la categoria patrimoniale: ${e.message}`),
    );
  }

  function chiudiRinomina() {
    onFine();
    // Il bottone riappare al render successivo: il focus torna lì.
    requestAnimationFrame(() => bottoneRinomina.current?.focus());
  }

  function salvaNome(nome: string) {
    return rinomina.mutateAsync({ id: categoria.id, nome }).then(
      (rinominata) => {
        if (rinominata.nome !== categoria.nome) {
          toast.success(`Categoria patrimoniale rinominata in «${rinominata.nome}».`);
        }
        chiudiRinomina();
        return null;
      },
      (e: Error) => {
        const messaggio = erroreDelNome(e, CODICI_NOME_CATEGORIA_PATRIMONIALE);
        if (!messaggio) toast.error(`Impossibile rinominare la categoria patrimoniale: ${e.message}`);
        return messaggio;
      },
    );
  }

  if (inRinomina) {
    return (
      <li className="py-1.5">
        <FormRinomina nome={categoria.nome} onSalva={salvaNome} onChiudi={chiudiRinomina} />
      </li>
    );
  }

  return (
    <li className="group/riga flex min-h-10 flex-wrap items-center gap-x-2 gap-y-1 py-1.5">
      <div className="min-w-32 flex-1">
        <div className="flex items-center gap-2">
          <span className={`truncate ${categoria.archiviata ? "text-muted-foreground" : ""}`}>{categoria.nome}</span>
          {categoria.archiviata && <Badge variant="secondary">Archiviata</Badge>}
        </div>
        <p className="text-xs text-muted-foreground tabular-nums">{conteggioVoci(categoria.voci)}</p>
      </div>
      <div className="ml-auto flex flex-wrap justify-end gap-0.5 text-muted-foreground group-hover/riga:text-foreground group-focus-within/riga:text-foreground">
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
        <Button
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

function spiegazioneInUso(categoria: CategoriaPatrimoniale) {
  return `Ha ${conteggioVoci(categoria.voci)}: archiviala invece di eliminarla, quando tutte le sue voci sono chiuse.`;
}
