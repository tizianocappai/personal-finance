import { ChevronLeftIcon, ChevronRightIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";

/** ‹ select › sugli anni disponibili (crescenti): ‹ va all'anno precedente. */
export function SceltaAnno({
  anno,
  anni,
  onCambia,
}: {
  anno: number;
  /** Anni tra cui scegliere, in ordine crescente; contiene `anno`. */
  anni: number[];
  onCambia: (anno: number) => void;
}) {
  const i = anni.indexOf(anno);
  const precedente = i > 0 ? anni[i - 1] : undefined;
  const successivo = i >= 0 && i < anni.length - 1 ? anni[i + 1] : undefined;
  return (
    <div className="flex items-center gap-1">
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label="Anno precedente"
        disabled={precedente === undefined}
        onClick={() => precedente !== undefined && onCambia(precedente)}
      >
        <ChevronLeftIcon aria-hidden="true" />
      </Button>
      <NativeSelect aria-label="Anno" value={anno} onChange={(e) => onCambia(Number(e.target.value))}>
        {anni.map((a) => (
          <NativeSelectOption key={a} value={a}>
            {a}
          </NativeSelectOption>
        ))}
      </NativeSelect>
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label="Anno successivo"
        disabled={successivo === undefined}
        onClick={() => successivo !== undefined && onCambia(successivo)}
      >
        <ChevronRightIcon aria-hidden="true" />
      </Button>
    </div>
  );
}
