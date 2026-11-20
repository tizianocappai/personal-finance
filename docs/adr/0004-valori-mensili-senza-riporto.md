# Valori patrimoniali mensili, senza riporto; il trimestre è una vista

Il Valore di una Voce patrimoniale si registra sempre per mese (fine mese). «Trimestre» è solo una vista: mostra il Valore dell'ultimo mese del trimestre, e modificarlo scrive quel mese. Un mese senza Valore resta vuoto: non vale zero e non eredita il Valore precedente. Il Patrimonio netto di quel periodo si segnala come parziale. Abbiamo scelto così perché cambiare vista non perde né inventa dati, e perché il netto mostrato si basa solo su Valori inseriti dall'utente. Per ridurre il ri-inserimento c'è l'azione esplicita «Copia dal mese precedente».

## Considered Options

- Cadenza scelta per anno o per Voce: con cadenze diverse il netto di un mese intermedio non è definito.
- Riporto automatico dell'ultimo Valore noto: meno inserimenti, ma un Valore dimenticato resta silenziosamente vecchio per mesi.

## Consequences

- Il Patrimonio netto mensile di chi aggiorna solo a fine trimestre è parziale negli altri mesi: per lui la vista giusta è Trimestre.
- «Parziale» richiede di sapere quando una Voce esiste: dal primo Valore fino all'ultimo, se la Voce è chiusa.
