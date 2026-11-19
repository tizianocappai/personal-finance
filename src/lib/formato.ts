// Formato italiano di importi e date.
import type { Tipo } from "@/bindings/Tipo";

// `useGrouping: "always"`: senza, it-IT non raggruppa i numeri a 4 cifre (1234,56 €).
const euro = new Intl.NumberFormat("it-IT", {
  style: "currency",
  currency: "EUR",
  useGrouping: "always",
});

/** `123456` → `1.234,56 €` */
export function formattaEuro(centesimi: number): string {
  return euro.format(centesimi / 100);
}

/** Importo con il segno del Tipo: `+1.234,56 €` (Entrata) / `−45,00 €` (Uscita). */
export function formattaImportoConSegno(centesimi: number, tipo: Tipo): string {
  return `${tipo === "entrata" ? "+" : "−"}${formattaEuro(centesimi)}`;
}

/** Saldo con segno: `+1.234,56 €`, `−45,00 €`, `0,00 €`. */
export function formattaSaldo(centesimi: number): string {
  if (centesimi === 0) return formattaEuro(0);
  return `${centesimi > 0 ? "+" : "−"}${formattaEuro(Math.abs(centesimi))}`;
}

/** `2026-03-02` → `02/03/2026` */
export function formattaData(data: string): string {
  const [anno, mese, giorno] = data.split("-");
  return `${giorno}/${mese}/${anno}`;
}

/** Oggi nel fuso locale, come `AAAA-MM-GG`. */
export function oggi(): string {
  const d = new Date();
  const due = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${due(d.getMonth() + 1)}-${due(d.getDate())}`;
}
