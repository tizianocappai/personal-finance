/**
 * Dopo l'importo di un massimo o di un minimo, il periodo in cui cade:
 * abbreviato a schermo («· mar», «· T1»), per esteso allo screen reader.
 * `abbreviato` di default sono le prime tre lettere di `nome`.
 */
export function PeriodoAbbreviato({ nome, abbreviato = nome.slice(0, 3) }: { nome: string; abbreviato?: string }) {
  return (
    <>
      <span aria-hidden="true" className="ml-1.5 text-xs font-normal text-muted-foreground">
        · {abbreviato.toLowerCase()}
      </span>
      <span className="sr-only">, {nome.toLowerCase()}</span>
    </>
  );
}
