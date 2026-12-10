import { DownloadIcon, EllipsisIcon, UploadIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { chiediImportBackup, esportaBackup } from "@/lib/backup";

/** Menu «⋯» della barra laterale: azioni sull'intera app (Backup). */
export function MenuAltreAzioni() {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger render={<Button variant="ghost" size="icon" aria-label="Altre azioni" />}>
        <EllipsisIcon aria-hidden />
      </DropdownMenuTrigger>
      <DropdownMenuContent side="top" align="start" className="w-auto">
        <DropdownMenuItem onClick={() => void esportaBackup()}>
          <DownloadIcon aria-hidden />
          Esporta backup…
        </DropdownMenuItem>
        <DropdownMenuItem onClick={chiediImportBackup}>
          <UploadIcon aria-hidden />
          Importa backup…
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
