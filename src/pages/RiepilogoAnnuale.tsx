import { useMemo, useState } from "react";
import { Link } from "react-router";

import type { RiepilogoAnnuale } from "@/bindings/RiepilogoAnnuale";
import { GraficoMesi } from "@/components/riepilogo/GraficoMesi";
import { SceltaAnno } from "@/components/riepilogo/SceltaAnno";
import { TabellaConti } from "@/components/riepilogo/TabellaConti";
import { TabellaRiepilogo, chiaveMese } from "@/components/riepilogo/TabellaRiepilogo";
import { Button, buttonVariants } from "@/components/ui/button";
import { percorsoRegistro } from "@/lib/filtro";
import { formattaEuro, formattaSaldo } from "@/lib/formato";
import { useAnniDisponibili, useCategorie, useConti, useRiepilogoAnnuale } from "@/lib/query";
import { type NomiRiepilogo, useAnnoRiepilogo } from "@/lib/riepilogo";
import { cn } from "@/lib/utils";

/** La tabella è l'alternativa testuale del grafico (`aria-describedby`). */
const ID_TABELLA = "tabella-riepilogo";

export function PaginaRiepilogoAnnuale() {
  const [anno, impostaAnno] = useAnnoRiepilogo();
  const anniDisponibili = useAnniDisponibili(anno);
  const riepilogo = useRiepilogoAnnuale(anno);
  const categorie = useCategorie();
  const conti = useConti();
  // Mesi aperti (e `anno` per il totale); cambiare anno chiude tutto.
  const [aperti, setAperti] = useState<{ anno: number; chiavi: ReadonlySet<string> }>({
    anno,
    chiavi: new Set(),
  });
  const chiaviAperte = aperti.anno === anno ? aperti.chiavi : new Set<string>();

  // `core` li dà dal più recente (con il corrente e `anno`); la scelta li vuole crescenti.
  const anni = useMemo(() => [...(anniDisponibili.data ?? [anno])].reverse(), [anniDisponibili.data, anno]);
  const nomi = useMemo<NomiRiepilogo>(
    () => ({
      categorie: new Map((categorie.data ?? []).map((c) => [c.id, c])),
      conti: new Map((conti.data ?? []).map((c) => [c.id, c])),
    }),
    [categorie.data, conti.data],
  );

  // Il dato mostrato può essere quello dell'anno precedente mentre arriva il nuovo.
  const dati = riepilogo.data?.anno === anno ? riepilogo.data : undefined;
  const conMovimenti = (dati?.totale.movimenti ?? 0) > 0;

  function cambiaAperto(chiave: string) {
    const nuove = new Set(chiaviAperte);
    if (!nuove.delete(chiave)) nuove.add(chiave);
    setAperti({ anno, chiavi: nuove });
  }

  function espandiOComprimi(r: RiepilogoAnnuale) {
    const chiavi =
      chiaviAperte.size > 0
        ? new Set<string>()
        : new Set(r.mesi.filter((m) => m.movimenti > 0).map((m) => chiaveMese(m.mese)));
    setAperti({ anno, chiavi });
  }

  return (
    <div className="mx-auto flex max-w-4xl flex-col gap-6">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <h1 className="text-2xl font-semibold tracking-tight">Riepilogo {anno}</h1>
        <SceltaAnno anno={anno} anni={anni} onCambia={impostaAnno} />
        {dati && conMovimenti && (
          <Button variant="outline" size="sm" className="ml-auto" onClick={() => espandiOComprimi(dati)}>
            {chiaviAperte.size > 0 ? "Comprimi tutto" : "Espandi tutto"}
          </Button>
        )}
      </div>

      {riepilogo.isError || categorie.isError || conti.isError ? (
        <div role="alert" className="flex flex-col items-center gap-3 py-12 text-center">
          <p>Impossibile caricare il riepilogo: {(riepilogo.error ?? categorie.error ?? conti.error)?.message}</p>
          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              void riepilogo.refetch();
              void categorie.refetch();
              void conti.refetch();
            }}
          >
            Riprova
          </Button>
        </div>
      ) : !dati || categorie.isPending || conti.isPending ? (
        <p role="status" className="py-12 text-center text-muted-foreground">
          Caricamento del riepilogo…
        </p>
      ) : !conMovimenti ? (
        <div className="flex flex-col items-center rounded-xl border px-4 py-12 text-center text-muted-foreground">
          <p className="font-medium text-foreground">Nessun movimento nel {anno}</p>
          <p className="mt-1">Il riepilogo si riempie man mano che registri movimenti.</p>
          <Link to={percorsoRegistro({ anno })} className={cn(buttonVariants({ variant: "outline", size: "sm" }), "mt-3")}>
            Vai al Registro
          </Link>
        </div>
      ) : (
        <>
          <TotaliAnno riepilogo={dati} />
          <GraficoMesi anno={anno} mesi={dati.mesi} idTabella={ID_TABELLA} />
          <div className="flex flex-col gap-2">
            <TabellaRiepilogo id={ID_TABELLA} riepilogo={dati} nomi={nomi} aperti={chiaviAperte} onCambiaAperto={cambiaAperto} />
            <p className="text-xs text-muted-foreground">
              Importi in €. Espandi un mese per la ripartizione per categoria; clic su un importo per aprirlo nel
              Registro.
            </p>
          </div>
          <TabellaConti anno={anno} voci={dati.conti} nomi={nomi} />
        </>
      )}
    </div>
  );
}

/** Le tre card Entrate · Uscite · Saldo dell'anno. */
function TotaliAnno({ riepilogo }: { riepilogo: RiepilogoAnnuale }) {
  const { anno, totale } = riepilogo;
  const coloreSaldo = totale.saldo > 0 ? "text-entrata" : totale.saldo < 0 ? "text-uscita" : "";
  const voci = [
    { nome: `Entrate ${anno}`, valore: formattaEuro(totale.entrate), colore: "text-entrata" },
    { nome: `Uscite ${anno}`, valore: formattaEuro(totale.uscite), colore: "text-uscita" },
    { nome: `Saldo ${anno}`, valore: formattaSaldo(totale.saldo), colore: coloreSaldo },
  ];
  return (
    <dl className="grid grid-cols-1 gap-3 sm:grid-cols-3">
      {voci.map((v) => (
        <div key={v.nome} className="rounded-xl border px-4 py-3">
          <dt className="text-sm text-muted-foreground">{v.nome}</dt>
          <dd className={cn("mt-1 text-xl font-semibold tabular-nums", v.colore)}>{v.valore}</dd>
        </div>
      ))}
    </dl>
  );
}
