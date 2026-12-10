import type { ReactNode } from "react";

import { PAGINE, type Pagina } from "@/components/pagina/pagine";

/**
 * Riga del titolo: icona della pagina, titolo (`h1`) e, a seguire, i controlli
 * della pagina (anno, vista, azioni). L'icona è decorativa (il nome è nel titolo)
 * e da 1024px sporge nel margine, così il titolo si allinea al contenuto.
 */
export function IntestazionePagina({
  pagina,
  titolo = PAGINE[pagina].nome,
  children,
}: {
  pagina: Pagina;
  titolo?: string;
  children?: ReactNode;
}) {
  const { Icona } = PAGINE[pagina];
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
      <div className="flex items-center gap-3">
        <Icona aria-hidden className="size-7 shrink-0 lg:-ml-10" strokeWidth={1.5} />
        <h1 className="text-[1.75rem] leading-[2.125rem] font-semibold tracking-tight">{titolo}</h1>
      </div>
      {children}
    </div>
  );
}
