import { useId, useRef, useState, type FormEvent } from "react";
import { toast } from "sonner";

import type { Tipo } from "@/bindings/Tipo";
import { CODICI_NOME_CATEGORIA, erroreDelNome } from "@/components/impostazioni/errori";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useCreaCategoria } from "@/lib/query";

const plurale: Record<Tipo, string> = { entrata: "Entrate", uscita: "Uscite" };

/** Form in cima al dialog: nome + Tipo (default Uscita) + Aggiungi. */
export function AggiungiCategoria() {
  const id = useId();
  const campoNome = useRef<HTMLInputElement>(null);
  const [nome, setNome] = useState("");
  const [tipo, setTipo] = useState<Tipo>("uscita");
  const [errore, setErrore] = useState<string | null>(null);
  const crea = useCreaCategoria();

  function invia(evento: FormEvent) {
    evento.preventDefault();
    crea.mutate(
      { nome, tipo },
      {
        onSuccess: (creata) => {
          toast.success(`Categoria «${creata.nome}» aggiunta alle ${plurale[creata.tipo]}.`);
          setNome("");
          setErrore(null);
        },
        onError: (e) => {
          const messaggio = erroreDelNome(e, CODICI_NOME_CATEGORIA);
          if (messaggio) setErrore(messaggio);
          else toast.error(`Impossibile aggiungere la categoria: ${e.message}`);
        },
        onSettled: () => campoNome.current?.focus(),
      },
    );
  }

  return (
    <form onSubmit={invia} className="flex flex-col gap-2 sm:flex-row sm:items-start" noValidate>
      <div className="flex flex-1 flex-col gap-1">
        <label htmlFor={`${id}-nome`} className="sr-only">
          Nome della nuova categoria
        </label>
        <Input
          ref={campoNome}
          id={`${id}-nome`}
          value={nome}
          placeholder="Nuova categoria"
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
      <label htmlFor={`${id}-tipo`} className="sr-only">
        Tipo della nuova categoria
      </label>
      <NativeSelect
        id={`${id}-tipo`}
        value={tipo}
        onChange={(e) => {
          setTipo(e.target.value as Tipo);
          setErrore(null);
        }}
      >
        <NativeSelectOption value="uscita">Uscita</NativeSelectOption>
        <NativeSelectOption value="entrata">Entrata</NativeSelectOption>
      </NativeSelect>
      <Button type="submit" disabled={crea.isPending}>
        Aggiungi
      </Button>
    </form>
  );
}
