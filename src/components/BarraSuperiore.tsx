import { NavLink } from "react-router";

import { SceltaTema } from "@/components/SceltaTema";
import { cn } from "@/lib/utils";

const voci = [
  { a: "/registro", etichetta: "Registro" },
  { a: "/riepilogo", etichetta: "Riepilogo annuale" },
] as const;

/** Barra sempre visibile: nome dell'app e le due pagine. */
export function BarraSuperiore() {
  return (
    <header className="sticky top-0 z-40 border-b bg-background/95 supports-backdrop-filter:backdrop-blur-sm">
      <div className="mx-auto flex h-14 w-full max-w-6xl items-center gap-5 px-6">
        <span className="font-semibold tracking-tight">Finanze</span>
        <nav aria-label="Pagine principali">
          <ul className="flex gap-1">
            {voci.map((voce) => (
              <li key={voce.a}>
                <NavLink
                  to={voce.a}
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
        <div className="ml-auto">
          <SceltaTema />
        </div>
      </div>
    </header>
  );
}
