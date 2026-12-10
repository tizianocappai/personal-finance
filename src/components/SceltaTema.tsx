import { MonitorIcon, MoonIcon, SunIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { type Tema, useTema } from "@/lib/tema";

const opzioni: { valore: Tema; etichetta: string; Icona: typeof SunIcon }[] = [
  { valore: "chiaro", etichetta: "Chiaro", Icona: SunIcon },
  { valore: "scuro", etichetta: "Scuro", Icona: MoonIcon },
  { valore: "sistema", etichetta: "Come il sistema", Icona: MonitorIcon },
];

export function SceltaTema() {
  const { tema, impostaTema } = useTema();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger render={<Button variant="ghost" size="icon" aria-label="Cambia tema" />}>
        <SunIcon className="dark:hidden" aria-hidden />
        <MoonIcon className="hidden dark:block" aria-hidden />
      </DropdownMenuTrigger>
      <DropdownMenuContent side="top" align="start" className="w-auto">
        <DropdownMenuRadioGroup value={tema} onValueChange={(valore) => impostaTema(valore as Tema)}>
          {opzioni.map(({ valore, etichetta, Icona }) => (
            <DropdownMenuRadioItem key={valore} value={valore}>
              <Icona aria-hidden />
              {etichetta}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
