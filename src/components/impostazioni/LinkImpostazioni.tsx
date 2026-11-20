import type { ReactNode } from "react";
import { Link } from "react-router";

import { percorsoImpostazioni, type SezioneImpostazioni } from "@/lib/impostazioni";

/** Link testuale a una sezione delle Impostazioni, per i messaggi d'aiuto (eredita colore e corpo del testo). */
export function LinkImpostazioni({ sezione, children }: { sezione: SezioneImpostazioni; children: ReactNode }) {
  return (
    <Link
      to={percorsoImpostazioni(sezione)}
      className="underline underline-offset-2 hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
    >
      {children}
    </Link>
  );
}
