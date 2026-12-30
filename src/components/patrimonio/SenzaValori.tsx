/**
 * Al posto di un importo del Patrimonio che manca perché non ci sono Valori
 * (il totale di un lato, il Valore di una Categoria o una sua statistica):
 * trattino tenue a schermo, «nessun valore» per lo screen reader.
 */
export function SenzaValori() {
  return (
    <>
      <span aria-hidden="true" className="text-muted-foreground/50">
        –
      </span>
      <span className="sr-only">nessun valore</span>
    </>
  );
}
