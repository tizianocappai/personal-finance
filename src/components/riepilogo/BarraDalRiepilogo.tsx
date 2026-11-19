import { useEffect, useRef } from "react";
import { ArrowLeftIcon } from "lucide-react";
import { Link } from "react-router";

import { buttonVariants } from "@/components/ui/button";
import { percorsoRiepilogo, useProvenienzaRiepilogo } from "@/lib/riepilogo";
import { cn } from "@/lib/utils";

/**
 * Nel Registro aperto da un drill-down: «Dal Riepilogo annuale: <…>» e il
 * ritorno al Riepilogo dello stesso anno. Sparisce appena cambia un filtro
 * (la nuova query string non porta lo stato di navigazione).
 */
export function BarraDalRiepilogo() {
  const provenienza = useProvenienzaRiepilogo();
  const ritorno = useRef<HTMLAnchorElement>(null);

  // Arrivando dal Riepilogo il focus va sul ritorno, in cima alla pagina.
  const etichetta = provenienza?.etichetta;
  useEffect(() => {
    if (etichetta) ritorno.current?.focus();
  }, [etichetta]);

  if (!provenienza) return null;
  return (
    <div
      role="region"
      aria-label="Provenienza"
      className="flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg bg-muted px-3 py-2 text-sm"
    >
      <p>
        Dal Riepilogo annuale: <span className="font-medium">{provenienza.etichetta}</span>
      </p>
      <Link
        ref={ritorno}
        to={percorsoRiepilogo(provenienza.anno)}
        className={cn(buttonVariants({ variant: "outline", size: "sm" }), "ml-auto")}
      >
        <ArrowLeftIcon aria-hidden="true" />
        Torna al Riepilogo
      </Link>
    </div>
  );
}
