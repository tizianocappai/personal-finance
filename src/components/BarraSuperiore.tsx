import { SettingsIcon } from "lucide-react";
import { NavLink, useLocation } from "react-router";

import { MenuAltreAzioni } from "@/components/MenuAltreAzioni";
import { SceltaTema } from "@/components/SceltaTema";
import { buttonVariants } from "@/components/ui/button";
import { percorsoRegistro } from "@/lib/filtro";
import { percorsoImpostazioni } from "@/lib/impostazioni";
import { annoDelRiepilogo } from "@/lib/riepilogo";
import { cn } from "@/lib/utils";

const voci = [
  { a: "/registro", etichetta: "Registro" },
  { a: "/riepilogo", etichetta: "Riepilogo annuale" },
  { a: "/patrimonio", etichetta: "Patrimonio" },
] as const;

/** Barra sempre visibile: nome dell'app, le tre pagine e, a destra, tema, Impostazioni e altre azioni. */
export function BarraSuperiore() {
  // Dal Riepilogo, il tab Registro apre l'anno del Riepilogo con gli altri filtri azzerati.
  const { pathname, search } = useLocation();
  const annoRiepilogo = annoDelRiepilogo(pathname, search);
  const destinazione = (a: string) =>
    a === "/registro" && annoRiepilogo !== null ? percorsoRegistro({ anno: annoRiepilogo }) : a;
  return (
    <header className="sticky top-0 z-40 border-b bg-background/95 supports-backdrop-filter:backdrop-blur-sm">
      <div className="mx-auto flex h-14 w-full max-w-6xl items-center gap-5 px-6">
        <span className="font-semibold tracking-tight">Finanze</span>
        <nav aria-label="Pagine principali">
          <ul className="flex gap-1">
            {voci.map((voce) => (
              <li key={voce.a}>
                <NavLink
                  to={destinazione(voce.a)}
                  className={({ isActive }) =>
                    cn(
                      "inline-flex h-8 items-center rounded-md px-3 text-sm font-medium transition-colors outline-none",
                      "focus-visible:ring-3 focus-visible:ring-ring/50",
                      isActive
                        ? "bg-muted text-foreground"
                        : "text-muted-foreground hover:bg-muted/60 hover:text-foreground",
                    )
                  }
                >
                  {voce.etichetta}
                </NavLink>
              </li>
            ))}
          </ul>
        </nav>
        <div className="ml-auto flex items-center gap-1">
          <SceltaTema />
          <NavLink
            to={percorsoImpostazioni()}
            aria-label="Impostazioni"
            title="Impostazioni (⌘,)"
            className={({ isActive }) =>
              cn(buttonVariants({ variant: "ghost", size: "icon" }), isActive && "bg-muted text-foreground")
            }
          >
            <SettingsIcon aria-hidden />
          </NavLink>
          <MenuAltreAzioni />
        </div>
      </div>
    </header>
  );
}
