import { formattaSaldo } from "@/lib/formato";

const LARGHEZZA = 160;
const ALTEZZA = 36;
/** Margine perché il tratto e il punto finale non vengano tagliati ai bordi. */
const MARGINE = 4;

type Punto = { x: number; y: number };

/**
 * Andamento del Patrimonio netto nei periodi dell'anno: una linea sottile in
 * tinta tenue, interrotta dove un periodo non ha netto (un Valore non si
 * eredita, ADR 0004), con il periodo più recente evidenziato. Lo zero è una
 * linea tratteggiata solo se la serie lo attraversa.
 */
export function SparklineNetto({ serie, nomi }: { serie: (number | null)[]; nomi: string[] }) {
  const presenti = serie.flatMap((netto, i) => (netto === null ? [] : [{ i, netto }]));
  const [iniziale] = presenti;
  if (!iniziale) return null;
  const finale = presenti.at(-1) ?? iniziale;

  const valori = presenti.map((p) => p.netto);
  const minimo = Math.min(...valori);
  const massimo = Math.max(...valori);
  const passoX = (LARGHEZZA - 2 * MARGINE) / Math.max(serie.length - 1, 1);
  const y = (netto: number) =>
    massimo === minimo
      ? ALTEZZA / 2
      : MARGINE + ((massimo - netto) / (massimo - minimo)) * (ALTEZZA - 2 * MARGINE);
  const punto = (i: number, netto: number): Punto => ({ x: MARGINE + i * passoX, y: y(netto) });

  // Un tratto per ogni sequenza di periodi consecutivi con netto.
  const tratti: Punto[][] = [];
  serie.forEach((netto, i) => {
    if (netto === null) return;
    const ultimo = tratti.at(-1);
    if (i > 0 && serie[i - 1] !== null && ultimo) ultimo.push(punto(i, netto));
    else tratti.push([punto(i, netto)]);
  });
  const isolati = tratti.flatMap((t) => (t.length === 1 ? t : []));
  const fine = punto(finale.i, finale.netto);

  const descrizione =
    presenti.length === 1
      ? `Andamento del netto: un solo periodo, ${nomi[finale.i]} ${formattaSaldo(finale.netto)}`
      : `Andamento del netto: da ${formattaSaldo(iniziale.netto)} a ${nomi[iniziale.i]} ` +
        `a ${formattaSaldo(finale.netto)} a ${nomi[finale.i]}`;

  return (
    <svg
      role="img"
      aria-label={descrizione}
      viewBox={`0 0 ${LARGHEZZA} ${ALTEZZA}`}
      preserveAspectRatio="xMinYMid meet"
      className="h-9 w-full overflow-visible"
    >
      {minimo < 0 && massimo > 0 && (
        <line
          x1={MARGINE}
          x2={LARGHEZZA - MARGINE}
          y1={y(0)}
          y2={y(0)}
          className="stroke-border"
          strokeWidth={1}
          strokeDasharray="2 3"
        />
      )}
      {tratti
        .filter((t) => t.length > 1)
        .map((t, i) => (
          <polyline
            key={i}
            points={t.map((p) => `${p.x},${p.y}`).join(" ")}
            fill="none"
            className="stroke-muted-foreground"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        ))}
      {isolati.map((p) => (
        <circle key={p.x} cx={p.x} cy={p.y} r={2} className="fill-muted-foreground" />
      ))}
      <circle cx={fine.x} cy={fine.y} r={3.5} className="fill-foreground stroke-background" strokeWidth={2} />
    </svg>
  );
}
