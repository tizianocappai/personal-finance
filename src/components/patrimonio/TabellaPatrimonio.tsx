import { useEffect, useRef, type ReactNode } from "react";
import { PlusIcon } from "lucide-react";

import type { CategoriaPatrimoniale } from "@/bindings/CategoriaPatrimoniale";
import type { CategoriaPatrimonioAnnuale } from "@/bindings/CategoriaPatrimonioAnnuale";
import type { Importo } from "@/bindings/Importo";
import type { LatoPatrimonio } from "@/bindings/LatoPatrimonio";
import type { PatrimonioAnnuale } from "@/bindings/PatrimonioAnnuale";
import type { PeriodoPatrimonio } from "@/bindings/PeriodoPatrimonio";
import type { Variazione } from "@/bindings/Variazione";
import type { Vista } from "@/bindings/Vista";
import { LinkImpostazioni } from "@/components/impostazioni/LinkImpostazioni";
import { AvvisoParziale } from "@/components/patrimonio/AvvisoParziale";
import { CellaValore } from "@/components/patrimonio/CellaValore";
import { CopiaDalPeriodoPrecedente } from "@/components/patrimonio/CopiaDalPeriodoPrecedente";
import { FormAggiungiVoce } from "@/components/patrimonio/FormAggiungiVoce";
import { IntestazioneVoce } from "@/components/patrimonio/IntestazioneVoce";
import { Button } from "@/components/ui/button";
import { coloreSaldo, formattaNumero, formattaNumeroConSegno, formattaPerMilleConSegno } from "@/lib/formato";
import { ContestoGriglia, useStatoGriglia } from "@/lib/griglia";
import { NOMI_LATO, nomeMese, nomePeriodo } from "@/lib/patrimonio";
import { cn } from "@/lib/utils";

/** Quale «+ Aggiungi voce» è aperto: quello di un lato o quello in fondo a una Categoria. */
export type AggiuntaAperta = { lato: LatoPatrimonio["lato"] } | { categoriaId: number } | null;

type Props = {
  patrimonio: PatrimonioAnnuale;
  /** Tutte le Categorie patrimoniali: le attive di un lato sono la scelta dell'intestazione. */
  categorie: CategoriaPatrimoniale[];
  aggiunta: AggiuntaAperta;
  onAggiunta: (aggiunta: AggiuntaAperta) => void;
};

/**
 * Tabella del Patrimonio di un anno: righe = Voci, raggruppate per Categoria
 * patrimoniale e per lato (prima le Attività); colonne = i periodi. La prima
 * colonna resta fissa mentre i mesi scorrono in orizzontale. Sotto ogni
 * Categoria il subtotale, in fondo a ogni lato il totale (Passività positive),
 * in fondo alla tabella il Patrimonio netto: l'unico con il segno. È una
 * griglia accessibile (`role="grid"`): le celle di Valore sono un solo punto
 * di Tab e si navigano con le frecce (`src/lib/griglia.ts`, `CellaValore`).
 */
export function TabellaPatrimonio(props: Props) {
  return (
    <ContestoGriglia value={useStatoGriglia(props.patrimonio)}>
      <Tabella {...props} />
    </ContestoGriglia>
  );
}

function Tabella({ patrimonio, categorie, aggiunta, onAggiunta }: Props) {
  const colonne = patrimonio.periodi.length + 1;
  return (
    // `relative`: i figli `sr-only` (absolute) restano nello scroll invece di allargare la pagina.
    <div className="relative overflow-x-auto rounded-xl border">
      <table role="grid" className="w-full border-collapse text-sm tabular-nums">
        <caption className="sr-only">
          Patrimonio {patrimonio.anno}:{" "}
          {patrimonio.vista === "trimestre"
            ? "Valori di fine trimestre (marzo, giugno, settembre, dicembre)"
            : "Valori di fine mese"}{" "}
          di ogni voce, in euro.
        </caption>
        <thead>
          <tr className="border-b text-xs text-muted-foreground">
            <th scope="col" className="sticky left-0 z-10 min-w-56 bg-background px-3 py-2 text-left font-medium">
              Voce
            </th>
            {patrimonio.periodi.map((periodo) => (
              <IntestazionePeriodo key={periodo.mese} periodo={periodo} anno={patrimonio.anno} vista={patrimonio.vista} />
            ))}
          </tr>
        </thead>
        {patrimonio.lati.map((lato) => (
          <GruppoLato
            key={lato.lato}
            lato={lato}
            anno={patrimonio.anno}
            colonne={colonne}
            periodi={patrimonio.periodi}
            attive={categorie.filter((c) => c.lato === lato.lato && !c.archiviata)}
            aggiunta={aggiunta}
            onAggiunta={onAggiunta}
          />
        ))}
        <tfoot className="border-t-2">
          <tr className="font-semibold">
            <th scope="row" className="sticky left-0 z-10 bg-background px-3 py-2 text-left">
              Patrimonio netto
            </th>
            {patrimonio.periodi.map((periodo) => (
              <td
                key={periodo.mese}
                className={cn("px-3 py-2 text-right align-top", coloreSaldo(periodo.netto ?? 0))}
              >
                {periodo.netto === null ? <Vuoto testo="nessun valore" /> : formattaNumeroConSegno(periodo.netto)}
                {periodo.parziale && (
                  <div className="mt-0.5">
                    <AvvisoParziale nomePeriodo={nomePeriodo(periodo)} voci={periodo.vociMancanti} />
                  </div>
                )}
              </td>
            ))}
          </tr>
          <RigheVariazione periodi={patrimonio.periodi} />
        </tfoot>
      </table>
    </div>
  );
}

/**
 * Le due righe della Variazione del netto rispetto al periodo precedente della
 * Vista (per il primo, dicembre dell'anno prima): in euro e in percentuale,
 * col colore del segno. L'avviso «parziale» sta sotto l'importo in euro.
 */
function RigheVariazione({ periodi }: { periodi: PeriodoPatrimonio[] }) {
  const righe = [
    { etichetta: "Variazione €", testo: (v: Variazione) => formattaNumeroConSegno(v.delta), avviso: true },
    {
      etichetta: "Variazione %",
      testo: (v: Variazione) => (v.perMille === null ? null : formattaPerMilleConSegno(v.perMille)),
      avviso: false,
    },
  ];
  return righe.map(({ etichetta, testo, avviso }) => (
    <tr key={etichetta} className="text-muted-foreground">
      <th scope="row" className="sticky left-0 z-10 bg-background px-3 py-1.5 text-left font-normal">
        {etichetta}
      </th>
      {periodi.map((periodo) => {
        const variazione = periodo.variazione;
        const valore = variazione && testo(variazione);
        return (
          <td
            key={periodo.mese}
            className={cn("px-3 py-1.5 text-right align-top", variazione && valore && coloreSaldo(variazione.delta))}
          >
            {valore ?? <Vuoto testo="nessuna variazione" />}
            {avviso && variazione?.parziale && (
              <div className="mt-0.5">
                <AvvisoParziale
                  oggetto="Variazione"
                  nomePeriodo={nomePeriodo(periodo)}
                  voci={periodo.vociMancanti}
                  nota="Il netto di questo periodo o di quello precedente è parziale: la variazione può cambiare quando completi i valori."
                />
              </div>
            )}
          </td>
        );
      })}
    </tr>
  ));
}

/** Cella senza importo: trattino tenue a schermo, `testo` per lo screen reader. */
function Vuoto({ testo = "vuoto" }: { testo?: string }) {
  return (
    <>
      <span aria-hidden="true" className="text-muted-foreground/50">
        –
      </span>
      <span className="sr-only">{testo}</span>
    </>
  );
}

/**
 * Riga di somme per periodo (subtotale di Categoria o totale di lato): sempre
 * positive, con l'etichetta che dice di cosa sono la somma.
 */
function RigaTotale({
  etichetta,
  importi,
  className,
}: {
  etichetta: string;
  importi: (Importo | null)[];
  className?: string;
}) {
  return (
    <tr className={className}>
      <th scope="row" className="sticky left-0 z-10 bg-background px-3 py-1.5 text-left [font-weight:inherit]">
        {etichetta}
      </th>
      {importi.map((importo, i) => (
        <td key={i} className="px-3 py-1.5 text-right">
          {importo === null ? <Vuoto /> : formattaNumero(importo)}
        </td>
      ))}
    </tr>
  );
}

function IntestazionePeriodo({ periodo, anno, vista }: { periodo: PeriodoPatrimonio; anno: number; vista: Vista }) {
  const nome = nomePeriodo(periodo);
  return (
    // `tabIndex={-1}`: riceve il focus quando «Copia dal mese precedente» sparisce dopo la copia.
    <th scope="col" tabIndex={-1} className="min-w-24 px-3 py-2 text-right font-medium outline-none">
      <div className="flex items-center justify-end gap-1">
        {periodo.copiaDisponibile && (
          <CopiaDalPeriodoPrecedente anno={anno} mese={periodo.mese} vista={vista} nomePeriodo={nome} />
        )}
        {periodo.trimestre === null ? (
          <span aria-hidden="true">{nome.slice(0, 3)}</span>
        ) : (
          // «T1» e, più tenue, il mese di fine trimestre di cui la colonna mostra i Valori.
          <span aria-hidden="true">
            T{periodo.trimestre}{" "}
            <span className="font-normal text-muted-foreground/70">{nomeMese(periodo.mese).slice(0, 3).toLowerCase()}</span>
          </span>
        )}
        <span className="sr-only">
          {nome}
          {periodo.trimestre !== null && `, fine ${nomeMese(periodo.mese).toLowerCase()}`}
        </span>
      </div>
    </th>
  );
}

function GruppoLato({
  lato,
  anno,
  colonne,
  periodi,
  attive,
  aggiunta,
  onAggiunta,
}: {
  lato: LatoPatrimonio;
  anno: number;
  colonne: number;
  periodi: PeriodoPatrimonio[];
  attive: CategoriaPatrimoniale[];
  aggiunta: AggiuntaAperta;
  onAggiunta: (aggiunta: AggiuntaAperta) => void;
}) {
  const nome = NOMI_LATO[lato.lato];
  const aperta = aggiunta !== null && "lato" in aggiunta && aggiunta.lato === lato.lato;
  return (
    <tbody className="border-b last:border-b-0">
      <tr className="bg-muted/50">
        <th scope="colgroup" colSpan={colonne} className="p-0 text-left">
          <CellaFissa className="flex-wrap gap-x-3 gap-y-2 py-2">
            <span className="text-xs font-semibold tracking-wide uppercase">{nome}</span>
            {attive.length === 0 ? (
              <span className="text-xs font-normal text-muted-foreground">
                Nessuna categoria patrimoniale attiva tra le {nome}.{" "}
                <LinkImpostazioni sezione="categorie-patrimoniali">Aggiungine una nelle Impostazioni</LinkImpostazioni>
                .
              </span>
            ) : (
              <AggiungiVoce
                etichetta={`Aggiungi voce alle ${nome}`}
                aperta={aperta}
                onApri={() => onAggiunta({ lato: lato.lato })}
              >
                <FormAggiungiVoce categoria={{ scelta: attive }} onChiudi={() => onAggiunta(null)} />
              </AggiungiVoce>
            )}
          </CellaFissa>
        </th>
      </tr>
      {lato.categorie.length === 0 ? (
        <tr>
          <td colSpan={colonne} className="p-0">
            <CellaFissa className="py-2 text-muted-foreground">Nessuna voce tra le {nome}.</CellaFissa>
          </td>
        </tr>
      ) : (
        lato.categorie.map((categoria) => (
          <GruppoCategoria
            key={categoria.id}
            categoria={categoria}
            anno={anno}
            colonne={colonne}
            periodi={periodi}
            attive={attive}
            aperta={aggiunta !== null && "categoriaId" in aggiunta && aggiunta.categoriaId === categoria.id}
            onAggiunta={onAggiunta}
          />
        ))
      )}
      <RigaTotale
        etichetta={`Totale ${nome}`}
        importi={lato.totali}
        className={cn(
          "border-t font-semibold",
          lato.lato === "attivita" ? "text-entrata" : "text-uscita",
        )}
      />
    </tbody>
  );
}

function GruppoCategoria({
  categoria,
  anno,
  colonne,
  periodi,
  attive,
  aperta,
  onAggiunta,
}: {
  categoria: CategoriaPatrimonioAnnuale;
  anno: number;
  colonne: number;
  periodi: PeriodoPatrimonio[];
  /** Categorie patrimoniali attive del lato: le destinazioni di «Sposta in…». */
  attive: CategoriaPatrimoniale[];
  aperta: boolean;
  onAggiunta: (aggiunta: AggiuntaAperta) => void;
}) {
  return (
    <>
      <tr className="border-t">
        <th scope="rowgroup" colSpan={colonne} className="p-0 text-left">
          <CellaFissa className="pt-2.5 pb-1 text-xs font-medium text-muted-foreground">{categoria.nome}</CellaFissa>
        </th>
      </tr>
      {categoria.voci.map((voce) => (
        <tr key={voce.id} className="hover:bg-muted/30">
          <th scope="row" className="sticky left-0 z-10 bg-background px-3 py-1.5 pl-6 text-left font-normal">
            <IntestazioneVoce voce={voce} categoria={categoria} attive={attive} />
          </th>
          {periodi.map((periodo, i) => (
            <CellaValore
              key={periodo.mese}
              voceId={voce.id}
              nomeVoce={voce.nome}
              anno={anno}
              mese={periodo.mese}
              nomePeriodo={nomePeriodo(periodo)}
              valore={voce.valori[i] ?? null}
            />
          ))}
        </tr>
      ))}
      <RigaTotale
        etichetta={`Totale ${categoria.nome}`}
        importi={categoria.subtotali}
        className="font-medium text-muted-foreground"
      />
      {!categoria.archiviata && (
        <tr>
          <td colSpan={colonne} className="p-0">
            <CellaFissa className="py-1 pl-4">
              <AggiungiVoce
                etichetta={`Aggiungi voce a «${categoria.nome}»`}
                aperta={aperta}
                onApri={() => onAggiunta({ categoriaId: categoria.id })}
              >
                <FormAggiungiVoce
                  categoria={{ fissa: { id: categoria.id, nome: categoria.nome } }}
                  onChiudi={() => onAggiunta(null)}
                />
              </AggiungiVoce>
            </CellaFissa>
          </td>
        </tr>
      )}
    </>
  );
}

/**
 * Contenuto di una cella che occupa tutta la riga: resta attaccato al bordo
 * sinistro mentre i mesi scorrono.
 */
function CellaFissa({ className, children }: { className?: string; children: ReactNode }) {
  return <div className={cn("sticky left-0 flex w-max items-center px-3", className)}>{children}</div>;
}

/** Bottone «+ Aggiungi voce» che lascia il posto al form; chiuso il form, il focus torna al bottone. */
function AggiungiVoce({
  etichetta,
  aperta,
  onApri,
  children,
}: {
  etichetta: string;
  aperta: boolean;
  onApri: () => void;
  children: ReactNode;
}) {
  const bottone = useRef<HTMLButtonElement>(null);
  const eraAperta = useRef(aperta);
  useEffect(() => {
    // Il bottone riappare quando il form si chiude: il focus torna lì.
    if (eraAperta.current && !aperta) bottone.current?.focus();
    eraAperta.current = aperta;
  }, [aperta]);
  if (aperta) return children;
  return (
    <Button
      ref={bottone}
      variant="ghost"
      size="sm"
      className="text-muted-foreground"
      aria-label={etichetta}
      onClick={onApri}
    >
      <PlusIcon aria-hidden="true" />
      Aggiungi voce
    </Button>
  );
}
