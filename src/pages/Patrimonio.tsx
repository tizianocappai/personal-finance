import { useMemo, useState } from "react";

import { IntestazionePagina } from "@/components/pagina/IntestazionePagina";
import { GraficoAndamentoNetto } from "@/components/patrimonio/GraficoAndamentoNetto";
import { RiquadriPatrimonio } from "@/components/patrimonio/RiquadriPatrimonio";
import { SceltaVista } from "@/components/patrimonio/SceltaVista";
import { StatistichePerCategoria } from "@/components/patrimonio/StatistichePerCategoria";
import { type AggiuntaAperta, TabellaPatrimonio } from "@/components/patrimonio/TabellaPatrimonio";
import { SceltaAnno } from "@/components/riepilogo/SceltaAnno";
import { Button } from "@/components/ui/button";
import { useAnnoPatrimonio, useVistaPatrimonio } from "@/lib/patrimonio";
import {
  useAndamentoPatrimonio,
  useAnniDisponibiliPatrimonio,
  useCategoriePatrimoniali,
  usePatrimonioAnnuale,
} from "@/lib/query";

/** Pagina «Patrimonio personale»: Voci patrimoniali dell'anno per lato e Categoria. */
export function PaginaPatrimonio() {
  const [anno, impostaAnno] = useAnnoPatrimonio();
  const anniDisponibili = useAnniDisponibiliPatrimonio(anno);
  const [vista, impostaVista] = useVistaPatrimonio();
  const patrimonio = usePatrimonioAnnuale(anno, vista);
  const categorie = useCategoriePatrimoniali();
  // Tutti gli anni, sempre mensile: cambiare anno o vista sposta solo la banda evidenziata.
  const andamento = useAndamentoPatrimonio();
  // Un solo «+ Aggiungi voce» aperto alla volta.
  const [aggiunta, setAggiunta] = useState<AggiuntaAperta>(null);

  // `core` li dà dal più recente (con il corrente e `anno`); la scelta li vuole crescenti.
  const anni = useMemo(() => [...(anniDisponibili.data ?? [anno])].reverse(), [anniDisponibili.data, anno]);
  // Il dato mostrato può essere quello dell'anno (o della vista) precedente mentre arriva il nuovo.
  const dati = patrimonio.data?.anno === anno && patrimonio.data.vista === vista ? patrimonio.data : undefined;
  const senzaVoci = dati?.lati.every((l) => l.categorie.length === 0) ?? false;
  const mesiAndamento = andamento.data?.mesi ?? [];
  // Un mese con netto implica almeno una Voce con Valori.
  const conAndamento = mesiAndamento.some((m) => m.netto !== null);

  return (
    <div className="flex flex-col gap-10">
      <IntestazionePagina pagina="patrimonio" titolo="Patrimonio personale">
        <SceltaAnno anno={anno} anni={anni} onCambia={impostaAnno} />
        <SceltaVista vista={vista} onCambia={impostaVista} />
      </IntestazionePagina>

      {patrimonio.isError || categorie.isError ? (
        <div role="alert" className="flex flex-col items-center gap-3 py-12 text-center">
          <p>Impossibile caricare il patrimonio: {(patrimonio.error ?? categorie.error)?.message}</p>
          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              void patrimonio.refetch();
              void categorie.refetch();
            }}
          >
            Riprova
          </Button>
        </div>
      ) : (
        <>
          {dati && !senzaVoci && <RiquadriPatrimonio patrimonio={dati} />}
          {/* Fuori dall'attesa del dato annuale: cambiando anno o vista resta montato e si sposta solo la banda. */}
          {conAndamento && <GraficoAndamentoNetto mesi={mesiAndamento} anno={anno} />}
          {dati && !senzaVoci && <StatistichePerCategoria patrimonio={dati} />}
          {!dati || !categorie.data ? (
            <p role="status" className="py-12 text-center text-muted-foreground">
              Caricamento del patrimonio…
            </p>
          ) : (
            <>
              {senzaVoci && (
            <div className="py-6 text-center text-muted-foreground">
              <p className="font-semibold text-foreground">Nessuna voce patrimoniale</p>
              <p className="mx-auto mt-1 max-w-prose">
                Inizia con «Aggiungi voce»: tra le Attività ciò che possiedi (conti, investimenti, casa), tra le
                Passività ciò che devi (mutui, prestiti). Poi ne inserirai il valore a fine mese.
              </p>
            </div>
          )}
              <TabellaPatrimonio
                patrimonio={dati}
                categorie={categorie.data}
                aggiunta={aggiunta}
                onAggiunta={setAggiunta}
              />
            </>
          )}
        </>
      )}
    </div>
  );
}
