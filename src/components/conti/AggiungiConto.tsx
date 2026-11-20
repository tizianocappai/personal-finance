import { useId, useRef, useState, type FormEvent } from "react";
import { toast } from "sonner";

import { CODICI_NOME_CONTO, erroreDelNome } from "@/components/impostazioni/errori";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { useCreaConto } from "@/lib/query";

/** Form in cima al tab «Conti»: nome + Aggiungi. Errori sul nome sotto il campo. */
export function AggiungiConto() {
  const id = useId();
  const campoNome = useRef<HTMLInputElement>(null);
  const [nome, setNome] = useState("");
  const [errore, setErrore] = useState<string | null>(null);
  const crea = useCreaConto();

  function invia(evento: FormEvent) {
    evento.preventDefault();
    crea.mutate(nome, {
      onSuccess: (creato) => {
        toast.success(`Conto «${creato.nome}» aggiunto.`);
        setNome("");
        setErrore(null);
      },
      onError: (e) => {
        const messaggio = erroreDelNome(e, CODICI_NOME_CONTO);
        if (messaggio) setErrore(messaggio);
        else toast.error(`Impossibile aggiungere il conto: ${e.message}`);
      },
      onSettled: () => campoNome.current?.focus(),
    });
  }

  return (
    <form onSubmit={invia} className="flex flex-col gap-2 sm:flex-row sm:items-start" noValidate>
      <div className="flex flex-1 flex-col gap-1">
        <label htmlFor={`${id}-nome`} className="sr-only">
          Nome del nuovo conto
        </label>
        <Input
          ref={campoNome}
          id={`${id}-nome`}
          value={nome}
          placeholder="es. Conto corrente"
          autoComplete="off"
          aria-invalid={errore ? true : undefined}
          aria-describedby={errore ? `${id}-errore` : undefined}
          onChange={(e) => {
            setNome(e.target.value);
            setErrore(null);
          }}
        />
        {errore && (
          <p id={`${id}-errore`} role="alert" className="text-xs text-destructive">
            {errore}
          </p>
        )}
      </div>
      <Button type="submit" disabled={crea.isPending}>
        Aggiungi
      </Button>
    </form>
  );
}
