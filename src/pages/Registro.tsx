import type { ReactNode } from "react";

import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import { FiltriRegistro } from "@/components/movimenti/FiltriRegistro";
import { NuovoMovimento } from "@/components/movimenti/NuovoMovimento";
import { TabellaMovimenti } from "@/components/movimenti/TabellaMovimenti";
import { IntestazionePagina } from "@/components/pagina/IntestazionePagina";
import { PeriodoETotali } from "@/components/pagina/PeriodoETotali";
import { BarraDalRiepilogo } from "@/components/riepilogo/BarraDalRiepilogo";
import { Button } from "@/components/ui/button";
import { MESI, altriFiltri, etichettaFiltro, filtriAttivi, useFiltroRegistro } from "@/lib/filtro";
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
    <div className="flex flex-col gap-7">
      <div className="flex flex-col gap-7">
        <IntestazionePagina pagina="registro" />
        <BarraDalRiepilogo />
        <RigaTotali filtro={filtro} />
      </div>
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

/**
 * Il periodo del filtro scritto grande, con anno, numero di movimenti e altri
 * filtri sotto, e i totali Entrate · Uscite · Saldo del set filtrato accanto.
 */
function RigaTotali({ filtro }: { filtro: FiltroMovimenti }) {
  const totali = useTotaliMovimenti(filtro);
  const categorie = useCategorie();
  const conti = useConti();
  const periodo = (filtro.mese && MESI[filtro.mese - 1]) || String(filtro.anno);
  const t = totali.data;
  const conteggio = t ? (t.movimenti === 1 ? "1 movimento" : `${t.movimenti} movimenti`) : null;
  const dettaglio = [
    filtro.mese ? String(filtro.anno) : null,
    conteggio,
    ...altriFiltri(filtro, categorie.data ?? [], conti.data ?? []),
  ]
    .filter(Boolean)
    .join(" · ");
  const vuoto = <span className="text-muted-foreground">–</span>;
  return (
    <div role="status" aria-live="polite">
      <PeriodoETotali
        periodo={periodo}
        dettaglio={dettaglio}
        // da 1536px Saldo finisce sul bordo di Importo (la colonna Azioni è larga 13rem);
        // più stretto, i tre importi non ci starebbero
        classeTotali="2xl:pr-56"
        totali={[
          { nome: "Entrate", valore: t ? formattaEuro(t.entrate) : vuoto, className: "text-entrata" },
          { nome: "Uscite", valore: t ? formattaEuro(t.uscite) : vuoto, className: "text-uscita" },
          { nome: "Saldo", valore: t ? formattaSaldo(t.saldo) : vuoto },
        ]}
      />
    </div>
  );
}

function StatoVuoto({ titolo, children }: { titolo: string; children: ReactNode }) {
  return (
    <div className="flex flex-col items-center py-12 text-center text-muted-foreground">
      <p className="font-semibold text-foreground">{titolo}</p>
      {children}
    </div>
  );
}

