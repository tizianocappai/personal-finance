// Formato italiano di importi, date e conteggi di Movimenti, e lettura degli importi digitati.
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

/** `+` / `−` davanti al valore assoluto formattato; lo zero resta senza segno. */
function conSegno(centesimi: number, formatta: (centesimi: number) => string): string {
  if (centesimi === 0) return formatta(0);
  return `${centesimi > 0 ? "+" : "−"}${formatta(Math.abs(centesimi))}`;
}

/** Saldo con segno: `+1.234,56 €`, `−45,00 €`, `0,00 €`. */
export function formattaSaldo(centesimi: number): string {
  return conSegno(centesimi, formattaEuro);
}

/** Colore di un saldo: verde se positivo, rosso se negativo, neutro se zero. Il segno resta nel testo. */
export function coloreSaldo(centesimi: number): string {
  return centesimi > 0 ? "text-entrata" : centesimi < 0 ? "text-uscita" : "";
}

// Variazioni percentuali: un decimale, come le dà `core` (millesimi).
const percento = new Intl.NumberFormat("it-IT", {
  style: "percent",
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});

/** Millesimi senza segno, per una quota: `500` → `50,0%`. */
export function formattaPerMille(perMille: number): string {
  return percento.format(perMille / 1000);
}

/** Millesimi con segno: `200` → `+20,0%`, `-5` → `−0,5%`, `0` → `0,0%`. */
export function formattaPerMilleConSegno(perMille: number): string {
  return conSegno(perMille, (v) => percento.format(v / 1000));
}

// Riepilogo annuale: importi senza simbolo (nota «Importi in €» sotto la tabella).
const numero = new Intl.NumberFormat("it-IT", {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
  useGrouping: "always",
});

/** `123456` → `1.234,56` */
export function formattaNumero(centesimi: number): string {
  return numero.format(centesimi / 100);
}

/** Numero con segno: `+1.234,56`, `−45,00`, `0,00`. */
export function formattaNumeroConSegno(centesimi: number): string {
  return conSegno(centesimi, formattaNumero);
}

// Assi dei grafici: euro interi, senza simbolo.
const euroInteri = new Intl.NumberFormat("it-IT", { maximumFractionDigits: 0, useGrouping: "always" });

/** `150000` → `1.500` (arrotondato all'euro). */
export function formattaEuroInteri(centesimi: number): string {
  return euroInteri.format(centesimi / 100);
}

/**
 * Centesimi nel formato che l'utente digita (per precompilare un campo
 * Importo): `123450` → `1234,50`. Inverso di {@link interpretaImporto}.
 */
export function importoDaDigitare(centesimi: number): string {
  return `${Math.floor(centesimi / 100)},${String(centesimi % 100).padStart(2, "0")}`;
}

const MAX_CENTESIMI = 99_999_999_999;
const NON_VALIDO = "Importo non valido: usa il formato 1.234,56";

type Interpretato = { centesimi: number } | { errore: string };

/**
 * Testo digitato → centesimi, con le stesse regole (e gli stessi messaggi) di
 * `Importo::da_testo` in `core`. Inverso di {@link importoDaDigitare}.
 */
export function interpretaImporto(testo: string): Interpretato {
  const letto = interpretaAncheZero(testo, "L'importo è sempre positivo: il segno lo decide il Tipo.");
  if ("centesimi" in letto && letto.centesimi === 0) return { errore: "L'importo deve essere maggiore di zero." };
  return letto;
}

/**
 * Testo digitato nella cella di un Valore patrimoniale → centesimi, con le
 * regole di `Finanze::imposta_valore` in `core`: come {@link interpretaImporto},
 * ma zero è un Valore valido. Il testo vuoto qui è un errore: la cella lo
 * tratta prima come «cancella il Valore».
 */
export function interpretaValore(testo: string): Interpretato {
  return interpretaAncheZero(
    testo,
    "Il valore è sempre positivo, anche per le passività: il lato lo decide la categoria patrimoniale.",
  );
}

function interpretaAncheZero(testo: string, erroreNegativo: string): Interpretato {
  let s = testo.replace(/[\s€]/g, "");
  if (!s) return { errore: "Inserisci un importo." };
  if (s.startsWith("-")) return { errore: erroreNegativo };
  if (s.includes(",")) {
    if (!/^(\d{1,3}(\.\d{3})+|\d+),\d*$/.test(s)) return { errore: NON_VALIDO };
    s = s.replace(/\./g, "").replace(",", ".");
  } else if (/^\d{1,3}(\.\d{3})+$/.test(s)) {
    s = s.replace(/\./g, "");
  } else if (!/^\d+(\.\d*)?$/.test(s)) {
    return { errore: NON_VALIDO };
  }
  const [interi = "", decimali = ""] = s.split(".");
  if (decimali.length > 2) return { errore: "Al massimo due decimali." };
  const cifre = interi.replace(/^0+/, "");
  if (cifre.length > 12) return { errore: "Massimo 999.999.999,99 €." };
  const centesimi = Number(cifre || "0") * 100 + Number(decimali.padEnd(2, "0"));
  if (centesimi > MAX_CENTESIMI) return { errore: "Massimo 999.999.999,99 €." };
  return { centesimi };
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

/** "1 movimento", "3 movimenti". */
export function conteggioMovimenti(movimenti: number): string {
  return `${movimenti} ${movimenti === 1 ? "movimento" : "movimenti"}`;
}

/** "1 voce", "3 voci" (Voci patrimoniali di una Categoria patrimoniale). */
export function conteggioVoci(voci: number): string {
  return `${voci} ${voci === 1 ? "voce" : "voci"}`;
}

/** "1 movimento spostato", "3 movimenti spostati" (esito di una riassegnazione). */
export function movimentiSpostati(spostati: number): string {
  return spostati === 1 ? "1 movimento spostato" : `${spostati} movimenti spostati`;
}
