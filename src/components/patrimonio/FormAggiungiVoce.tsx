import { useId, useState, type FormEvent } from "react";
import { toast } from "sonner";

import type { CategoriaPatrimoniale } from "@/bindings/CategoriaPatrimoniale";
import { CODICI_NOME_VOCE_PATRIMONIALE, erroreDelNome } from "@/components/impostazioni/errori";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useCreaVocePatrimoniale } from "@/lib/query";

type Props = {
  /**
   * Categoria della nuova Voce: fissa (in fondo a una Categoria) oppure da
   * scegliere tra queste (nell'intestazione di un lato: le attive del lato).
   */
  categoria: { fissa: { id: number; nome: string } } | { scelta: CategoriaPatrimoniale[] };
  onChiudi: () => void;
};

/**
 * Form inline «+ Aggiungi voce» della tabella del Patrimonio: nome (e
 * Categoria patrimoniale, se da scegliere), Aggiungi, Annulla. Esc annulla.
 * Dopo l'aggiunta il form si chiude e la Voce compare nella sua Categoria.
 */
export function FormAggiungiVoce({ categoria, onChiudi }: Props) {
  const id = useId();
  const [nome, setNome] = useState("");
  const [sceltaId, setSceltaId] = useState<number | null>(
    "scelta" in categoria ? (categoria.scelta[0]?.id ?? null) : null,
  );
  const [errore, setErrore] = useState<string | null>(null);
  const crea = useCreaVocePatrimoniale();
  const categoriaId = "fissa" in categoria ? categoria.fissa.id : sceltaId;

  function invia(evento: FormEvent) {
    evento.preventDefault();
    if (categoriaId === null) return;
    // Il form si smonta con la chiusura: `mutateAsync`, non le callback di `mutate`.
    crea.mutateAsync({ nome, categoriaId }).then(
      (creata) => {
        toast.success(`Voce «${creata.nome}» aggiunta.`);
        onChiudi();
      },
      (e: Error) => {
        const messaggio = erroreDelNome(e, CODICI_NOME_VOCE_PATRIMONIALE);
        if (messaggio) setErrore(messaggio);
        else toast.error(`Impossibile aggiungere la voce: ${e.message}`);
      },
    );
  }

  return (
    <form
      onSubmit={invia}
      noValidate
      className="flex flex-col gap-1"
      onKeyDown={(e) => {
        if (e.key === "Escape") onChiudi();
      }}
    >
      <div className="flex flex-wrap items-center gap-1.5">
        <label htmlFor={`${id}-nome`} className="sr-only">
          {"fissa" in categoria
            ? `Nome della nuova voce in «${categoria.fissa.nome}»`
            : "Nome della nuova voce"}
        </label>
        <Input
          id={`${id}-nome`}
          value={nome}
          autoFocus
          autoComplete="off"
          placeholder="es. Conto Fineco"
          className="w-48"
          aria-invalid={errore ? true : undefined}
          aria-describedby={errore ? `${id}-errore` : undefined}
          onChange={(e) => {
            setNome(e.target.value);
            setErrore(null);
          }}
        />
        {"scelta" in categoria && (
          <>
            <label htmlFor={`${id}-categoria`} className="sr-only">
              Categoria patrimoniale della nuova voce
            </label>
            <NativeSelect
              id={`${id}-categoria`}
              value={sceltaId ?? ""}
              onChange={(e) => {
                setSceltaId(Number(e.target.value));
                setErrore(null);
              }}
            >
              {categoria.scelta.map((c) => (
                <NativeSelectOption key={c.id} value={c.id}>
                  {c.nome}
                </NativeSelectOption>
              ))}
            </NativeSelect>
          </>
        )}
        <Button type="submit" size="sm" className="h-8" disabled={crea.isPending || categoriaId === null}>
          Aggiungi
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
