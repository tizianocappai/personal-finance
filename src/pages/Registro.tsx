import type { ReactNode } from "react";

import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { TotaliMovimenti } from "@/bindings/TotaliMovimenti";
import { PulsanteImpostazioni } from "@/components/impostazioni/Impostazioni";
import { FiltriRegistro } from "@/components/movimenti/FiltriRegistro";
import { NuovoMovimento } from "@/components/movimenti/NuovoMovimento";
import { TabellaMovimenti } from "@/components/movimenti/TabellaMovimenti";
import { BarraDalRiepilogo } from "@/components/riepilogo/BarraDalRiepilogo";
import { Button } from "@/components/ui/button";
import { etichettaFiltro, filtriAttivi, useFiltroRegistro } from "@/lib/filtro";
import { formattaEuro, formattaSaldo } from "@/lib/formato";
import { useOrdinamentoRegistro } from "@/lib/ordinamento";
import { useAnniDisponibili, useCategorie, useConti, useMovimentiFiltrati, useTotaliMovimenti } from "@/lib/query";

export function PaginaRegistro() {
  const categorie = useCategorie();
  const conti = useConti();
  const { filtro, imposta, azzera } = useFiltroRegistro(categorie.data ?? []);
  const anni = useAnniDisponibili(filtro.anno);
  // Primo avvio: nessuna Categoria ha Movimenti (conteggi già calcolati da `core`).
  const nessunMovimento = categorie.data?.every((c) => c.movimenti === 0) ?? false;

  return (
    <div className="flex flex-col gap-6">
      <h1 className="sr-only">Registro</h1>
      <BarraDalRiepilogo />
      <NuovoMovimento categorie={categorie.data ?? []} conti={conti.data ?? []} />
      <div className="flex flex-col gap-2">
        <div role="group" aria-label="Filtri" className="flex flex-wrap items-center gap-2">
          <FiltriRegistro
            filtro={filtro}
            anni={anni.data ?? [filtro.anno]}
            categorie={categorie.data ?? []}
            conti={conti.data ?? []}
            onCambia={imposta}
            onAzzera={azzera}
          />
          <PulsanteImpostazioni />
        </div>
        <ElencoMovimenti filtro={filtro} nessunMovimento={nessunMovimento} onAzzera={azzera} />
      </div>
    </div>
  );
}

function ElencoMovimenti({
  filtro,
  nessunMovimento,
  onAzzera,
}: {
  filtro: FiltroMovimenti;
  /** Nessun Movimento in assoluto (primo avvio). */
  nessunMovimento: boolean;
  onAzzera: () => void;
}) {
  const movimenti = useMovimentiFiltrati(filtro);
  const totali = useTotaliMovimenti(filtro);
  const categorie = useCategorie();
  const conti = useConti();
  const { ordinamento, ordinaPer } = useOrdinamentoRegistro();

  if (movimenti.isPending || totali.isPending || categorie.isPending || conti.isPending) {
    return (
      <p role="status" className="py-12 text-center text-muted-foreground">
        Caricamento dei movimenti…
      </p>
    );
  }
  if (movimenti.isError || totali.isError || categorie.isError || conti.isError) {
    return (
      <div role="alert" className="flex flex-col items-center gap-3 py-12 text-center">
        <p>Impossibile caricare i movimenti: {(movimenti.error ?? totali.error ?? categorie.error ?? conti.error)?.message}</p>
        <Button
          variant="outline"
          size="sm"
          onClick={() => {
            void movimenti.refetch();
            void totali.refetch();
            void categorie.refetch();
            void conti.refetch();
          }}
        >
          Riprova
        </Button>
      </div>
    );
  }

  const etichetta = etichettaFiltro(filtro, categorie.data, conti.data);
  return (
    <>
      <RigaTotali totali={totali.data} etichetta={etichetta} />
      {movimenti.data.length > 0 ? (
        <TabellaMovimenti
          movimenti={movimenti.data}
          categorie={categorie.data}
          conti={conti.data}
          ordinamento={ordinamento}
          onOrdina={ordinaPer}
        />
      ) : nessunMovimento ? (
        <StatoVuoto titolo="Nessun movimento registrato">
          <p className="mt-1">Registra il primo con il form qui sopra.</p>
        </StatoVuoto>
      ) : (
        <StatoVuoto titolo={`Nessun movimento per ${etichetta}`}>
          {filtriAttivi(filtro) ? (
            <Button variant="outline" size="sm" className="mt-3" onClick={onAzzera}>
              Azzera filtri
            </Button>
          ) : (
            <p className="mt-1">Prova un altro anno.</p>
          )}
        </StatoVuoto>
      )}
    </>
  );
}

/** «N movimenti · <filtri>» + Entrate · Uscite · Saldo del set filtrato. */
function RigaTotali({ totali, etichetta }: { totali: TotaliMovimenti; etichetta: string }) {
  return (
    <div
      role="status"
      aria-live="polite"
      className="flex flex-wrap items-baseline gap-x-4 gap-y-1 text-sm text-muted-foreground"
    >
      <span>
        {totali.movimenti === 1 ? "1 movimento" : `${totali.movimenti} movimenti`} · {etichetta}
      </span>
      <dl className="flex flex-wrap gap-x-4 gap-y-1 tabular-nums sm:ml-auto">
        <Totale nome="Entrate" className="text-entrata">
          {formattaEuro(totali.entrate)}
        </Totale>
        <Totale nome="Uscite" className="text-uscita">
          {formattaEuro(totali.uscite)}
        </Totale>
        <Totale nome="Saldo" className="text-foreground">
          {formattaSaldo(totali.saldo)}
        </Totale>
      </dl>
    </div>
  );
}

function Totale({ nome, className, children }: { nome: string; className: string; children: string }) {
  return (
    <div className="flex gap-1.5">
      <dt>{nome}</dt>
      <dd className={`font-medium whitespace-nowrap ${className}`}>{children}</dd>
    </div>
  );
}

function StatoVuoto({ titolo, children }: { titolo: string; children: ReactNode }) {
  return (
    <div className="flex flex-col items-center rounded-xl border px-4 py-12 text-center text-muted-foreground">
      <p className="font-medium text-foreground">{titolo}</p>
      {children}
    </div>
  );
}

