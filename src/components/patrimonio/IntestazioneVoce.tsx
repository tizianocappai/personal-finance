import { useRef, useState } from "react";
import { ArchiveRestoreIcon, EllipsisIcon, FolderInputIcon, LockIcon, PencilIcon, Trash2Icon } from "lucide-react";
import { toast } from "sonner";

import type { CategoriaPatrimoniale } from "@/bindings/CategoriaPatrimoniale";
import type { CategoriaPatrimonioAnnuale } from "@/bindings/CategoriaPatrimonioAnnuale";
import type { VocePatrimonioAnnuale } from "@/bindings/VocePatrimonioAnnuale";
import { CODICI_NOME_VOCE_PATRIMONIALE, erroreDelNome } from "@/components/impostazioni/errori";
import { FormRinomina } from "@/components/impostazioni/FormRinomina";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import {
  useAnnullaEliminazioneVocePatrimoniale,
  useChiudiVocePatrimoniale,
  useEliminaVocePatrimoniale,
  useRinominaVocePatrimoniale,
  useSpostaVocePatrimoniale,
} from "@/lib/query";
import { cn } from "@/lib/utils";

type Props = {
  voce: VocePatrimonioAnnuale;
  categoria: Pick<CategoriaPatrimonioAnnuale, "id" | "nome" | "archiviata">;
  /** Categorie patrimoniali attive dello stesso lato: le destinazioni di «Sposta in…». */
  attive: CategoriaPatrimoniale[];
};

/**
 * Intestazione di riga di una Voce: nome, segno «Chiusa» e menu «⋯» con
 * Rinomina (inline, come nelle Impostazioni) · Sposta in… (solo Categorie
 * patrimoniali attive dello stesso lato) · Chiudi / Riapri · Elimina (solo
 * senza Valori). Chiudere ed eliminare offrono «Annulla» nel toast.
 */
export function IntestazioneVoce({ voce, categoria, attive }: Props) {
  const [inRinomina, setInRinomina] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const rinomina = useRinominaVocePatrimoniale();
  const sposta = useSpostaVocePatrimoniale();
  const chiudi = useChiudiVocePatrimoniale();
  const elimina = useEliminaVocePatrimoniale();
  const annullaEliminazione = useAnnullaEliminazioneVocePatrimoniale();
  const destinazioni = attive.filter((c) => c.id !== categoria.id);
  // Una Categoria archiviata ha solo Voci chiuse: lì non si riapre.
  const riapribile = !categoria.archiviata;

  function chiudiRinomina() {
    setInRinomina(false);
    // Il trigger riappare al render successivo: il focus torna lì.
    requestAnimationFrame(() => trigger.current?.focus());
  }

  function salvaNome(nome: string) {
    return rinomina.mutateAsync({ id: voce.id, nome }).then(
      (rinominata) => {
        if (rinominata.nome !== voce.nome) toast.success(`Voce rinominata in «${rinominata.nome}».`);
        chiudiRinomina();
        return null;
      },
      (e: Error) => {
        const messaggio = erroreDelNome(e, CODICI_NOME_VOCE_PATRIMONIALE);
        if (!messaggio) toast.error(`Impossibile rinominare la voce: ${e.message}`);
        return messaggio;
      },
    );
  }

  function spostaIn(destinazione: CategoriaPatrimoniale) {
    // La riga cambia gruppo dopo il refetch (si smonta): `mutateAsync`.
    sposta.mutateAsync({ id: voce.id, categoriaId: destinazione.id }).then(
      () => toast.success(`Voce «${voce.nome}» spostata in «${destinazione.nome}».`),
      (e: Error) => toast.error(`Impossibile spostare la voce: ${e.message}`),
    );
  }

  function cambiaChiusura() {
    const chiusa = !voce.chiusa;
    // Una Voce chiusa fuori dagli anni dei suoi Valori sparisce: `mutateAsync`.
    chiudi.mutateAsync({ id: voce.id, chiusa }).then(
      () => {
        if (!chiusa) {
          toast.success(`Voce «${voce.nome}» riaperta.`);
          return;
        }
        toast.success(`Voce «${voce.nome}» chiusa.`, {
          description: "Resta negli anni in cui ha valori.",
          action: {
            label: "Annulla",
            onClick: () => {
              chiudi
                .mutateAsync({ id: voce.id, chiusa: false })
                .catch((e: Error) => toast.error(`Impossibile riaprire la voce: ${e.message}`));
            },
          },
        });
      },
      (e: Error) => toast.error(`Impossibile ${chiusa ? "chiudere" : "riaprire"} la voce: ${e.message}`),
    );
  }

  function eliminaVoce() {
    if (voce.haValori) return; // voce di menu disabilitata: nessuna azione
    // La riga sparisce dopo il refetch: `mutateAsync`, non le callback di `mutate`.
    elimina.mutateAsync(voce.id).then(
      (eliminata) =>
        toast.success(`Voce «${eliminata.nome}» eliminata.`, {
          action: {
            label: "Annulla",
            // `core` la ricrea com'era, con lo stesso id (era senza Valori).
            onClick: () => {
              annullaEliminazione
                .mutateAsync(eliminata)
                .catch((e: Error) => toast.error(`Impossibile ripristinare la voce: ${e.message}`));
            },
          },
        }),
      (e: Error) => toast.error(`Impossibile eliminare la voce: ${e.message}`),
    );
  }

  if (inRinomina) {
    return <FormRinomina nome={voce.nome} onSalva={salvaNome} onChiudi={chiudiRinomina} />;
  }

  return (
    <div className="flex items-center gap-2">
      <span className={cn("truncate", voce.chiusa && "text-muted-foreground")}>{voce.nome}</span>
      {voce.chiusa && (
        <Badge variant="secondary" className="shrink-0">
          <LockIcon aria-hidden />
          Chiusa
        </Badge>
      )}
      <DropdownMenu>
        <DropdownMenuTrigger
          ref={trigger}
          render={
            <Button
              variant="ghost"
              size="icon-xs"
              className="ml-auto shrink-0 text-muted-foreground"
              aria-label={`Azioni per «${voce.nome}»`}
            />
          }
        >
          <EllipsisIcon aria-hidden />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="w-auto max-w-72">
          <DropdownMenuItem onClick={() => setInRinomina(true)}>
            <PencilIcon aria-hidden />
            Rinomina
          </DropdownMenuItem>
          {destinazioni.length === 0 ? (
            <DropdownMenuItem disabled>
              <FolderInputIcon aria-hidden />
              <Voce testo="Sposta in…" spiegazione="Nessun'altra categoria patrimoniale attiva di questo lato." />
            </DropdownMenuItem>
          ) : (
            <DropdownMenuSub>
              <DropdownMenuSubTrigger>
                <FolderInputIcon aria-hidden />
                Sposta in…
              </DropdownMenuSubTrigger>
              <DropdownMenuSubContent>
                <DropdownMenuLabel>Categorie dello stesso lato</DropdownMenuLabel>
                {destinazioni.map((destinazione) => (
                  <DropdownMenuItem key={destinazione.id} onClick={() => spostaIn(destinazione)}>
                    {destinazione.nome}
                  </DropdownMenuItem>
                ))}
              </DropdownMenuSubContent>
            </DropdownMenuSub>
          )}
          {voce.chiusa ? (
            <DropdownMenuItem disabled={!riapribile} onClick={cambiaChiusura}>
              <ArchiveRestoreIcon aria-hidden />
              {riapribile ? (
                "Riapri"
              ) : (
                <Voce
                  testo="Riapri"
                  spiegazione={`«${categoria.nome}» è archiviata: riattivala o sposta la voce.`}
                />
              )}
            </DropdownMenuItem>
          ) : (
            <DropdownMenuItem onClick={cambiaChiusura}>
              <LockIcon aria-hidden />
              Chiudi
            </DropdownMenuItem>
          )}
          <DropdownMenuSeparator />
          <DropdownMenuItem variant="destructive" disabled={voce.haValori} onClick={eliminaVoce}>
            <Trash2Icon aria-hidden />
            {voce.haValori ? (
              <Voce testo="Elimina" spiegazione="Ha dei valori: chiudila invece di eliminarla." />
            ) : (
              "Elimina"
            )}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}

/** Voce di menu disabilitata con la spiegazione sotto, letta anche dallo screen reader. */
function Voce({ testo, spiegazione }: { testo: string; spiegazione: string }) {
  return (
    <span className="flex flex-col">
      <span>{testo}</span>
      <span className="text-xs text-muted-foreground">{spiegazione}</span>
    </span>
  );
}
