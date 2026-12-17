# Uso di Finanze

Guida alle pagine dell'app. I termini sono definiti in [`GLOSSARY.md`](../GLOSSARY.md).

La barra laterale porta alle tre pagine (**Registro**, **Riepilogo annuale**, **Patrimonio**). In fondo ci sono le **Impostazioni**, il tema chiaro/scuro e il menu «⋯» con le altre azioni. Con la finestra stretta restano solo le icone.

## Registro

Qui si inseriscono e si consultano i Movimenti.

- **Nuovo Movimento**: data, Tipo (Entrata o Uscita), Categoria del Tipo scelto, importo in euro sempre positivo, descrizione e Conto facoltativi. Un rimborso è un'Entrata, non un'Uscita negativa.
- **Filtri**: anno, mese, Tipo, Categoria e Conto. Il filtro sta nell'URL.
- **Modifica**: «Modifica» sulla riga apre la riga intera; il doppio clic su una cella modifica solo quel campo (Invio o uscita dal campo salva, Esc annulla).
- **Duplica**: crea una copia identica da ritoccare.
- **Elimina**: chiede conferma sulla riga. Non si può annullare.

## Riepilogo annuale

Per l'anno scelto mostra mese per mese i totali di Entrate e Uscite, divisi per Categoria, e i totali dell'anno divisi per Conto (i Movimenti senza Conto a parte). Il tab Registro aperto da qui mostra lo stesso anno.

## Patrimonio

Registra quanto vale, alla fine di ogni mese, ciò che possiedi (Attività) e ciò che devi (Passività). È separato dai Movimenti.

1. Aggiungi le Voci patrimoniali (es. «Conto Fineco», «ETF World», «Mutuo casa»), ognuna in una Categoria patrimoniale.
2. Inserisci i Valori nelle celle della tabella, sempre positivi anche per le Passività. Una cella vuota non vale zero: zero è un Valore vero.
3. A inizio mese usa «Copia dal mese precedente» per riempire le celle vuote con i Valori del mese prima (nella Vista Trimestre: «Copia dal trimestre precedente»). Non sovrascrive e salta le Voci chiuse.

La **Vista** Mese / Trimestre cambia solo la lettura: nel Trimestre ogni colonna mostra il Valore dell'ultimo mese del trimestre. I totali in alto (Attività, Passività, Patrimonio netto) riassumono l'ultimo periodo con almeno un Valore. Il netto è *parziale* se manca il Valore di una Voce che in quel periodo esiste.

Una Voce che non esiste più (mutuo estinto, auto venduta) si **chiude**: resta negli anni in cui ha Valori e sparisce dagli altri. Si elimina solo una Voce senza Valori.

## Impostazioni

Si aprono dalla barra laterale o con ⌘, / Ctrl+,. Tre tab: **Categorie**, **Conti** e **Categorie patrimoniali**.

- **Aggiungere e rinominare** Categorie, Conti e Categorie patrimoniali.
- **Archiviare**: ritira dall'uso per i nuovi inserimenti, ma lascia intatti i dati esistenti. **Riattivare** la riporta in uso.
- **Riassegnare**: sposta tutti i Movimenti di una Categoria o di un Conto verso un altro, ad esempio per svuotarli ed eliminarli.
- **Eliminare**: possibile solo senza Movimenti (Categorie e Conti) o senza Voci (Categorie patrimoniali).

## Backup

Dal menu «⋯» o dal menu nativo **File**:

- **Esporta backup…** salva una copia di tutti i dati (Movimenti, Categorie, Conti, Patrimonio) in un file a tua scelta.
- **Importa backup…** **sostituisce** tutti i dati attuali con quelli del file, senza unirli. Subito dopo, «Annulla» sul toast ripristina i dati di prima.

Un Backup di una versione precedente dell'app si importa e si aggiorna da solo.
