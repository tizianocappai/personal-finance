import { NavLink, useLocation } from "react-router";

import { MenuAltreAzioni } from "@/components/MenuAltreAzioni";
import { PAGINE } from "@/components/pagina/pagine";
import { SceltaTema } from "@/components/SceltaTema";
import { percorsoRegistro } from "@/lib/filtro";
import { percorsoImpostazioni } from "@/lib/impostazioni";
import { annoDelRiepilogo } from "@/lib/riepilogo";
import { cn } from "@/lib/utils";

const voci = [PAGINE.registro, PAGINE.riepilogo, PAGINE.patrimonio];

/**
 * Barra laterale sempre visibile: nome dell'app, le tre pagine e, in fondo,
 * Impostazioni, tema e altre azioni. Sotto i 1024px resta solo la colonna
 * delle icone; i nomi restano per lo screen reader e nel tooltip.
 */
export function BarraLaterale() {
  // Dal Riepilogo, il tab Registro apre l'anno del Riepilogo con gli altri filtri azzerati.
  const { pathname, search } = useLocation();
  const annoRiepilogo = annoDelRiepilogo(pathname, search);
  const destinazione = (a: string) =>
    a === PAGINE.registro.a && annoRiepilogo !== null ? percorsoRegistro({ anno: annoRiepilogo }) : a;

  return (
    <aside className="sticky top-0 flex h-svh w-14 shrink-0 flex-col bg-sidebar pt-5 pb-3 text-sidebar-foreground lg:w-52 xl:w-60">
      <span className="hidden px-6 pb-8 font-semibold tracking-tight lg:block">Finanze</span>
      <nav aria-label="Pagine principali" className="max-lg:pt-12">
        <ul className="flex flex-col">
          {voci.map((voce) => (
            <li key={voce.a}>
              <VoceLaterale a={destinazione(voce.a)} nome={voce.nome} Icona={voce.Icona} />
            </li>
          ))}
        </ul>
      </nav>
      <div className="mt-auto flex flex-col gap-1">
        <VoceLaterale
          a={percorsoImpostazioni()}
          nome={PAGINE.impostazioni.nome}
          Icona={PAGINE.impostazioni.Icona}
          titolo="Impostazioni (⌘,)"
        />
        <div className="flex flex-col items-center gap-1 px-2 lg:flex-row lg:px-4">
          <SceltaTema />
          <MenuAltreAzioni />
        </div>
      </div>
    </aside>
  );
}

function VoceLaterale({
  a,
  nome,
  Icona,
  titolo,
}: {
  a: string;
  nome: string;
  Icona: (typeof PAGINE)[keyof typeof PAGINE]["Icona"];
  titolo?: string;
}) {
  return (
    <NavLink
      to={a}
      title={titolo ?? nome}
      className={({ isActive }) =>
        cn(
          "relative flex h-9 items-center gap-3 px-5 text-sm outline-none lg:px-6",
          "focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:ring-inset",
          isActive
            ? "font-semibold text-foreground before:absolute before:inset-y-2 before:left-0 before:w-0.5 before:bg-foreground"
            : "text-muted-foreground hover:text-foreground",
        )
      }
    >
      <Icona aria-hidden className="size-4 shrink-0" />
      <span className="max-lg:sr-only">{nome}</span>
    </NavLink>
  );
}
