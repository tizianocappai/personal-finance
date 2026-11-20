import { useId, useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";

type Props = {
  /** Nome attuale, proposto già selezionato. */
  nome: string;
  /**
   * Salva il nuovo nome e non rifiuta mai. Risolve con il messaggio da
   * mostrare sotto il campo (errore sul nome) oppure `null`: il chiamante ha
   * già chiuso il form o segnalato l'errore altrove (toast).
   */
  onSalva: (nome: string) => Promise<string | null>;
  onChiudi: () => void;
};

/**
 * Rinomina inline di una riga delle Impostazioni (Categoria o Conto): campo,
 * Salva, Annulla. Esc annulla solo la rinomina; la modale resta aperta (vedi
 * Impostazioni).
 */
export function FormRinomina({ nome: nomeAttuale, onSalva, onChiudi }: Props) {
  const id = useId();
  const [nome, setNome] = useState(nomeAttuale);
  const [errore, setErrore] = useState<string | null>(null);
  const [inSalvataggio, setInSalvataggio] = useState(false);

  function invia(evento: FormEvent) {
    evento.preventDefault();
    setInSalvataggio(true);
    // Dopo un salvataggio riuscito il form è già smontato: React ignora questi set.
    onSalva(nome).then((messaggio) => {
      setErrore(messaggio);
      setInSalvataggio(false);
    });
  }

  return (
    <form onSubmit={invia} className="flex flex-col gap-1" noValidate>
      <div className="flex gap-1.5">
        <label htmlFor={`${id}-nome`} className="sr-only">
          Nuovo nome per «{nomeAttuale}»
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
            if (e.key === "Escape") onChiudi();
          }}
        />
        <Button type="submit" size="sm" className="h-8" disabled={inSalvataggio}>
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
