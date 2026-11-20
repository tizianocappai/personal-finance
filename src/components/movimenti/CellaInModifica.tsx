import { useEffect, useId, useRef, type KeyboardEvent } from "react";

import type { Categoria } from "@/bindings/Categoria";
import type { Conto } from "@/bindings/Conto";
import type { Movimento } from "@/bindings/Movimento";
import {
  Campo,
  CampoConto,
  attributiErrore,
  bozzaDaMovimento,
  useFormMovimento,
} from "@/components/movimenti/formMovimento";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { interpretaImporto } from "@/lib/formato";
import type { BozzaMovimento, CampoMovimento } from "@/lib/movimento";
import { useModificaMovimento } from "@/lib/query";
import { cn } from "@/lib/utils";

/** Il campo `campo` di `bozza` è diverso da quello salvato nel Movimento? */
function cambiato(campo: CampoMovimento, bozza: BozzaMovimento, movimento: Movimento): boolean {
  switch (campo) {
    case "data":
      return bozza.data !== movimento.data;
    case "categoria":
      return bozza.categoriaId !== movimento.categoriaId;
    case "conto":
      return bozza.contoId !== movimento.contoId;
    case "importo": {
      const letto = interpretaImporto(bozza.importo);
      // Non valido: «cambiato», così la validazione mostra l'errore.
      return !("centesimi" in letto) || letto.centesimi !== movimento.importo;
    }
    case "descrizione":
      return bozza.descrizione.trim() !== (movimento.descrizione ?? "");
  }
}

/**
 * Un solo campo di una riga del Registro in modifica, aperto col doppio clic
 * sulla cella. Invio o uscire dal campo salva (le select salvano appena si
 * sceglie), Esc annulla; senza cambiamenti si chiude e basta. Il testo resta
 * allineato a quello della cella. Il Tipo qui non si cambia: cambiarlo azzera
 * la Categoria (ADR 0001), serve «Modifica».
 */
export function CellaInModifica({
  movimento,
  campo,
  categorie,
  conti,
  onChiudi,
}: {
  movimento: Movimento;
  campo: CampoMovimento;
  categorie: Categoria[];
  conti: Conto[];
  onChiudi: () => void;
}) {
  const id = useId();
  const modifica = useModificaMovimento();
  const form = useFormMovimento(() => bozzaDaMovimento(movimento), categorie, conti, {
    categoriaId: movimento.categoriaId,
    contoId: movimento.contoId,
  });
  const { bozza, errori, rif, aggiorna, campi } = form;
  // Ref, non stato: Invio e l'uscita dal campo arrivano nello stesso istante.
  const inCorso = useRef(false);
  const chiusa = useRef(false);

  useEffect(() => {
    const controllo = campi.current[campo];
    controllo?.focus();
    if (controllo instanceof HTMLInputElement && controllo.type !== "date") controllo.select();
  }, [campi, campo]);

  function chiudi() {
    chiusa.current = true;
    onChiudi();
  }

  function salva(prossima: BozzaMovimento = bozza) {
    if (chiusa.current || inCorso.current) return;
    if (!cambiato(campo, prossima, movimento)) {
      chiudi();
      return;
    }
    const modificato = form.valida(prossima);
    if (!modificato) return;
    inCorso.current = true;
    // `mutateAsync`: col refetch la riga può sparire (filtri) e smontare la cella.
    modifica
      .mutateAsync({ id: movimento.id, modificato })
      .then((salvato) => {
        form.avvisaSalvato("Modificato", salvato, true);
        chiudi();
      }, form.mostraErroreSalvataggio)
      .finally(() => {
        inCorso.current = false;
      });
  }

  function tastiera(evento: KeyboardEvent<HTMLDivElement>) {
    if (evento.nativeEvent.isComposing) return;
    if (evento.key === "Escape") {
      evento.preventDefault();
      chiudi();
    } else if (evento.key === "Enter") {
      evento.preventDefault();
      salva();
    }
  }

  const idCampo = `${id}-${campo}`;
  const errore = errori[campo] ?? Object.values(errori)[0];
  const comuni = {
    id: idCampo,
    disabled: modifica.isPending,
    onBlur: () => salva(),
    ...attributiErrore(idCampo, errore),
  };

  let controllo;
  switch (campo) {
    case "data":
      controllo = (
        <Input
          {...comuni}
          ref={rif("data")}
          type="date"
          aria-label="Data"
          className="h-7"
          value={bozza.data}
          onChange={(e) => aggiorna("data", { data: e.target.value })}
        />
      );
      break;
    case "categoria": {
      // Del Tipo del Movimento: attive, più quella già assegnata anche se archiviata.
      const scelte = categorie.filter(
        (c) => c.tipo === movimento.tipo && (!c.archiviata || c.id === movimento.categoriaId),
      );
      controllo = (
        <NativeSelect
          {...comuni}
          ref={rif("categoria")}
          aria-label="Categoria"
          size="sm"
          className="w-full"
          value={bozza.categoriaId ?? ""}
          onChange={(e) => {
            const categoriaId = e.target.value ? Number(e.target.value) : null;
            aggiorna("categoria", { categoriaId });
            salva({ ...bozza, categoriaId });
          }}
        >
          {scelte.map((c) => (
            <NativeSelectOption key={c.id} value={c.id}>
              {c.archiviata ? `${c.nome} (archiviata)` : c.nome}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      );
      break;
    }
    case "conto":
      // `CampoConto` ha già il suo `Campo` con l'errore: si restituisce da solo.
      return (
        <div onKeyDown={tastiera} className="-ml-2.5">
          <CampoConto
            id={idCampo}
            conti={conti}
            assegnato={movimento.contoId}
            valore={bozza.contoId}
            errore={errore}
            onCambia={(contoId) => {
              aggiorna("conto", { contoId });
              salva({ ...bozza, contoId });
            }}
            onBlur={() => salva()}
            disabled={modifica.isPending}
            size="sm"
            rif={rif("conto")}
          />
        </div>
      );
    case "importo":
      controllo = (
        <Input
          {...comuni}
          ref={rif("importo")}
          aria-label="Importo (€)"
          inputMode="decimal"
          autoComplete="off"
          className="h-7 text-right tabular-nums"
          value={bozza.importo}
          onChange={(e) => aggiorna("importo", { importo: e.target.value })}
        />
      );
      break;
    case "descrizione":
      controllo = (
        <Input
          {...comuni}
          ref={rif("descrizione")}
          aria-label="Descrizione (facoltativa)"
          autoComplete="off"
          placeholder="Descrizione"
          className="h-7"
          value={bozza.descrizione}
          onChange={(e) => aggiorna("descrizione", { descrizione: e.target.value })}
        />
      );
      break;
  }

  return (
    // Margine negativo pari al padding del controllo: il testo non salta.
    <div onKeyDown={tastiera} className={cn(campo === "importo" ? "-mr-2.5" : "-ml-2.5")}>
      <Campo id={idCampo} errore={errore}>
        {controllo}
      </Campo>
    </div>
  );
}
