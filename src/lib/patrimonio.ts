import type { Lato } from "@/bindings/Lato";

/** I due lati del Patrimonio nell'ordine in cui si mostrano, con il loro nome. */
export const LATI: readonly Lato[] = ["attivita", "passivita"];

export const NOMI_LATO: Record<Lato, string> = { attivita: "Attività", passivita: "Passività" };
