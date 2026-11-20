import { useEffect, useState } from "react";

import { AggiungiConto } from "@/components/conti/AggiungiConto";
import { RigaConto, type AzioneRigaConto } from "@/components/conti/RigaConto";
import { Button } from "@/components/ui/button";
import { useConti } from "@/lib/query";

/** Riga con un form aperto al posto delle azioni (uno alla volta nel tab). */
type InModifica = { id: number; azione: AzioneRigaConto } | null;

/**
 * Tab «Conti» delle Impostazioni: aggiunta e una sola lista, prima i Conti
 * attivi e poi gli archiviati (ordine di `core`). `onFormRiga` segnala alla
 * modale se una riga ha un form aperto, così Esc chiude solo quello.
 */
export function TabConti({ onFormRiga }: { onFormRiga: (aperto: boolean) => void }) {
  // Come nel tab «Categorie», lo stato vive qui: chiudere la modale o cambiare
  // tab smonta il pannello e chiude il form.
  const [inModifica, setInModifica] = useState<InModifica>(null);
  useEffect(() => {
    onFormRiga(inModifica !== null);
    return () => onFormRiga(false);
  }, [inModifica, onFormRiga]);

  return (
    <div className="flex flex-col gap-4">
      <p className="text-muted-foreground">
        Il Conto indica da dove esce o dove arriva il denaro di un movimento. Vale per entrate e uscite ed è
        facoltativo. Un Conto con movimenti non si elimina: archivialo, oppure riassegna prima i suoi movimenti.
      </p>
      <AggiungiConto />
      <ElencoConti inModifica={inModifica} onModifica={setInModifica} />
    </div>
  );
}

function ElencoConti({
  inModifica,
  onModifica,
}: {
  inModifica: InModifica;
  onModifica: (inModifica: InModifica) => void;
}) {
  const { data: conti, isPending, error, refetch } = useConti();

  if (isPending) {
    return (
      <p role="status" className="py-8 text-center text-muted-foreground">
        Caricamento dei conti…
      </p>
    );
  }
  if (error) {
    return (
      <div role="alert" className="flex flex-col items-center gap-3 py-8 text-center">
        <p>Impossibile caricare i conti: {error.message}</p>
        <Button variant="outline" size="sm" onClick={() => refetch()}>
          Riprova
        </Button>
      </div>
    );
  }
  if (conti.length === 0) {
    return (
      <p className="py-8 text-center text-muted-foreground">
        Ancora nessun conto: aggiungine uno, ad esempio «Conto corrente» o «Contanti».
      </p>
    );
  }

  return (
    <ul aria-label="Conti" className="divide-y border-y">
      {conti.map((conto) => (
        <RigaConto
          key={conto.id}
          conto={conto}
          inModifica={inModifica?.id === conto.id ? inModifica.azione : null}
          onAzione={(azione) => onModifica({ id: conto.id, azione })}
          onFine={() => onModifica(null)}
        />
      ))}
    </ul>
  );
}
