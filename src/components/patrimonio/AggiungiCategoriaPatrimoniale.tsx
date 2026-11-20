import { useId, useRef, useState, type FormEvent } from "react";
import { toast } from "sonner";

import type { Lato } from "@/bindings/Lato";
import { CODICI_NOME_CATEGORIA_PATRIMONIALE, erroreDelNome } from "@/components/impostazioni/errori";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { NOMI_LATO } from "@/lib/patrimonio";
import { useCreaCategoriaPatrimoniale } from "@/lib/query";

/** Form in cima al tab «Patrimonio»: nome + lato (default Attività) + Aggiungi. */
export function AggiungiCategoriaPatrimoniale() {
  const id = useId();
  const campoNome = useRef<HTMLInputElement>(null);
  const [nome, setNome] = useState("");
  const [lato, setLato] = useState<Lato>("attivita");
  const [errore, setErrore] = useState<string | null>(null);
  const crea = useCreaCategoriaPatrimoniale();

  function invia(evento: FormEvent) {
    evento.preventDefault();
    crea.mutate(
      { nome, lato },
      {
        onSuccess: (creata) => {
          toast.success(`Categoria patrimoniale «${creata.nome}» aggiunta alle ${NOMI_LATO[creata.lato]}.`);
          setNome("");
          setErrore(null);
        },
        onError: (e) => {
          const messaggio = erroreDelNome(e, CODICI_NOME_CATEGORIA_PATRIMONIALE);
          if (messaggio) setErrore(messaggio);
          else toast.error(`Impossibile aggiungere la categoria patrimoniale: ${e.message}`);
        },
        onSettled: () => campoNome.current?.focus(),
      },
    );
  }

  return (
    <form onSubmit={invia} className="flex flex-col gap-2 sm:flex-row sm:items-start" noValidate>
      <div className="flex flex-1 flex-col gap-1">
        <label htmlFor={`${id}-nome`} className="sr-only">
          Nome della nuova categoria patrimoniale
        </label>
        <Input
          ref={campoNome}
          id={`${id}-nome`}
          value={nome}
          placeholder="es. Arte e collezioni"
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
      <label htmlFor={`${id}-lato`} className="sr-only">
        Lato della nuova categoria patrimoniale
      </label>
      <NativeSelect
        id={`${id}-lato`}
        value={lato}
        onChange={(e) => {
          setLato(e.target.value as Lato);
          setErrore(null);
        }}
      >
        <NativeSelectOption value="attivita">Attività</NativeSelectOption>
        <NativeSelectOption value="passivita">Passività</NativeSelectOption>
      </NativeSelect>
      <Button type="submit" disabled={crea.isPending}>
        Aggiungi
      </Button>
    </form>
  );
}
