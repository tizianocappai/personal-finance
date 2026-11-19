import type { ReactNode } from "react";
import { ChevronRightIcon } from "lucide-react";

import type { Categoria } from "@/bindings/Categoria";
import type { MeseRiepilogo } from "@/bindings/MeseRiepilogo";
import type { RiepilogoAnnuale } from "@/bindings/RiepilogoAnnuale";
import { ImportoCliccabile, Trattino } from "@/components/riepilogo/ImportoCliccabile";
import { RigheCategorie } from "@/components/riepilogo/RigheCategorie";
import { MESI } from "@/lib/filtro";
import { formattaNumeroConSegno } from "@/lib/formato";
import { statoMese } from "@/lib/riepilogo";
import { cn } from "@/lib/utils";

/** Chiave di espansione: `m1`…`m12` per i mesi, `anno` per la riga del totale. */
export const chiaveMese = (mese: number) => `m${mese}`;
export const CHIAVE_ANNO = "anno";

/**
 * Estratto dell'anno: una riga per mese (Mese · Entrate · Uscite · Saldo ·
 * Progressivo) e la riga «Totale <anno> per categoria». I mesi con Movimenti e
 * il totale si espandono nella ripartizione per Categoria.
 */
export function TabellaRiepilogo({
  id,
  riepilogo,
  categorie,
  aperti,
  onCambiaAperto,
}: {
  id?: string;
  riepilogo: RiepilogoAnnuale;
  categorie: Map<number, Categoria>;
  aperti: ReadonlySet<string>;
  onCambiaAperto: (chiave: string) => void;
}) {
  const { anno, totale } = riepilogo;
  const totaleAperto = aperti.has(CHIAVE_ANNO);
  return (
    <div className="overflow-x-auto">
      <table id={id} className="w-full min-w-xl border-collapse text-sm tabular-nums">
        <caption className="sr-only">
          Riepilogo {anno} per mese, importi in euro. Espandi un mese per la ripartizione per categoria.
        </caption>
        <thead>
          <tr className="border-b text-xs text-muted-foreground">
            <th scope="col" className="sticky left-0 bg-background px-3 py-2 text-left font-medium">
              Mese
            </th>
            {["Entrate", "Uscite", "Saldo", "Progressivo"].map((nome) => (
              <th key={nome} scope="col" className="px-3 py-2 text-right font-medium">
                {nome}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {riepilogo.mesi.map((mese) => (
            <RigaMese
              key={mese.mese}
              anno={anno}
              mese={mese}
              categorie={categorie}
              aperto={aperti.has(chiaveMese(mese.mese))}
              onCambiaAperto={() => onCambiaAperto(chiaveMese(mese.mese))}
            />
          ))}
        </tbody>
        <tfoot>
          <tr className="border-t-2 border-t-foreground border-b font-semibold">
            <th scope="row" className="sticky left-0 bg-background px-3 py-2.5 text-left font-semibold">
              <Disclosure aperto={totaleAperto} onClick={() => onCambiaAperto(CHIAVE_ANNO)}>
                Totale {anno} per categoria
              </Disclosure>
            </th>
            <td className="px-3 py-2.5 text-right">
              <ImportoCliccabile
                centesimi={totale.entrate}
                destinazione={{ anno, tipo: "entrata" }}
                categorie={categorie}
                className="text-entrata"
              />
            </td>
            <td className="px-3 py-2.5 text-right">
              <ImportoCliccabile
                centesimi={totale.uscite}
                destinazione={{ anno, tipo: "uscita" }}
                categorie={categorie}
                className="text-uscita"
              />
            </td>
            <td className={cn("px-3 py-2.5 text-right", coloreSaldo(totale.saldo))}>
              {formattaNumeroConSegno(totale.saldo)}
            </td>
            <td />
          </tr>
          {totaleAperto && (
            <RigheCategorie
              voci={totale.categorie}
              anno={anno}
              mese={null}
              categorie={categorie}
            />
          )}
        </tfoot>
      </table>
    </div>
  );
}

function RigaMese({
  anno,
  mese,
  categorie,
  aperto,
  onCambiaAperto,
}: {
  anno: number;
  mese: MeseRiepilogo;
  categorie: Map<number, Categoria>;
  aperto: boolean;
  onCambiaAperto: () => void;
}) {
  const stato = statoMese(anno, mese.mese);
  const nome = MESI[mese.mese - 1];
  const conMovimenti = mese.movimenti > 0;
  const etichettaStato =
    stato === "corrente" ? "in corso" : stato === "futuro" ? "futuro" : null;

  return (
    <>
      <tr className={cn("border-b", !conMovimenti && "text-muted-foreground")}>
        <th
          scope="row"
          className={cn(
            "sticky left-0 bg-background px-3 py-2.5 text-left whitespace-nowrap",
            conMovimenti ? "font-medium" : "font-normal",
          )}
        >
          {conMovimenti ? (
            <Disclosure aperto={aperto} onClick={onCambiaAperto}>
              {nome}
            </Disclosure>
          ) : (
            <span className="pl-6">{nome}</span>
          )}
          {etichettaStato && (
            <span className="ml-2 text-xs font-normal text-muted-foreground">{etichettaStato}</span>
          )}
        </th>
        {conMovimenti ? (
          <>
            <td className="px-3 py-2.5 text-right font-medium">
              <ImportoCliccabile
                centesimi={mese.entrate}
                destinazione={{ anno, mese: mese.mese, tipo: "entrata" }}
                categorie={categorie}
                className="text-entrata"
              />
            </td>
            <td className="px-3 py-2.5 text-right font-medium">
              <ImportoCliccabile
                centesimi={mese.uscite}
                destinazione={{ anno, mese: mese.mese, tipo: "uscita" }}
                categorie={categorie}
                className="text-uscita"
              />
            </td>
            <td className={cn("px-3 py-2.5 text-right font-medium", coloreSaldo(mese.saldo))}>
              {formattaNumeroConSegno(mese.saldo)}
            </td>
            <td className="px-3 py-2.5 text-right text-muted-foreground">
              {formattaNumeroConSegno(mese.progressivo)}
            </td>
          </>
        ) : stato === "futuro" ? (
          // Mese futuro vuoto: nessun dato, il progressivo non avanza.
          <>
            <td colSpan={2} className="px-3 py-2.5 text-center">
              <Trattino />
            </td>
            <td className="px-3 py-2.5 text-right">
              <Trattino />
            </td>
            <td className="px-3 py-2.5 text-right">
              <Trattino />
            </td>
          </>
        ) : (
          <>
            <td colSpan={2} className="px-3 py-2.5 text-center">
              Nessun movimento
            </td>
            <td className="px-3 py-2.5 text-right">{formattaNumeroConSegno(0)}</td>
            <td className="px-3 py-2.5 text-right">{formattaNumeroConSegno(mese.progressivo)}</td>
          </>
        )}
      </tr>
      {conMovimenti && aperto && (
        <RigheCategorie
          voci={mese.categorie}
          anno={anno}
          mese={mese.mese}
          categorie={categorie}
        />
      )}
    </>
  );
}

function Disclosure({
  aperto,
  onClick,
  children,
}: {
  aperto: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-expanded={aperto}
      onClick={onClick}
      className="-mx-1 inline-flex cursor-pointer items-center gap-2 rounded-sm px-1 outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
    >
      <ChevronRightIcon
        aria-hidden="true"
        className={cn(
          "size-4 text-muted-foreground motion-safe:transition-transform motion-safe:duration-150 motion-safe:ease-out",
          aperto && "rotate-90",
        )}
      />
      {children}
    </button>
  );
}

function coloreSaldo(centesimi: number): string {
  return centesimi > 0 ? "text-entrata" : centesimi < 0 ? "text-uscita" : "";
}
