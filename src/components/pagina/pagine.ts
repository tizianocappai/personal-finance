import { ChartColumnIcon, LandmarkIcon, NotebookTextIcon, SettingsIcon } from "lucide-react";

/** Le pagine dell'app: percorso, nome e icona, condivisi da barra laterale e titoli. */
export const PAGINE = {
  registro: { a: "/registro", nome: "Registro", Icona: NotebookTextIcon },
  riepilogo: { a: "/riepilogo", nome: "Riepilogo annuale", Icona: ChartColumnIcon },
  patrimonio: { a: "/patrimonio", nome: "Patrimonio", Icona: LandmarkIcon },
  impostazioni: { a: "/impostazioni", nome: "Impostazioni", Icona: SettingsIcon },
} as const;

export type Pagina = keyof typeof PAGINE;
