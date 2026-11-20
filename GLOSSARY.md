# Glossario

## Movimento

Una singola registrazione di denaro che entra o esce: ha una data (un giorno, senza ora), un **Tipo**, una **Categoria**, un importo in euro sempre positivo, una descrizione opzionale e un **Conto** opzionale. Un rimborso è un'**Entrata**, non un'Uscita negativa.

## Tipo

La direzione di un **Movimento**: **Entrata** (denaro che arriva) oppure **Uscita** (denaro che esce). Non esistono altri tipi.

## Categoria

Etichetta che raggruppa i **Movimenti** per natura (es. "Spesa", "Stipendio"). Ogni Categoria appartiene a un solo **Tipo**: una Categoria di Entrata non può essere usata per un'Uscita, e viceversa.

## Categoria archiviata

Una **Categoria** ritirata dall'uso: non si può scegliere per nuovi **Movimenti**, ma resta su quelli esistenti e nel **Riepilogo annuale**.
_Da evitare_: categoria eliminata (l'eliminazione è un'altra cosa, possibile solo per una Categoria senza Movimenti).
**Riattivare** una Categoria archiviata = riportarla in uso. _Da evitare_: ripristinare (è «Annulla» dopo un'eliminazione, che ricrea la Categoria).

## Conto

Etichetta che indica da dove esce o dove arriva il denaro di un **Movimento** (es. "Conto corrente", "Carta di credito", "Contanti"). Un Movimento può non avere un Conto. A differenza della **Categoria**, un Conto vale per entrambi i **Tipi**. Un Conto non ha un saldo: l'app non calcola quanto denaro c'è su un Conto.
_Da evitare_: account (fa pensare a un profilo o a un login); portafoglio.

## Conto archiviato

Un **Conto** ritirato dall'uso: non si può scegliere per nuovi **Movimenti**, ma resta su quelli esistenti e nel **Riepilogo annuale**. Come per la **Categoria archiviata**, **riattivare** = riportarlo in uso; l'eliminazione è possibile solo per un Conto senza Movimenti.

## Nessun conto / Senza conto

Indicano un **Movimento** senza **Conto**, non un Conto. «Nessun conto» è la scelta nei form (nuovo Movimento, modifica, riassegnazione); «Senza conto» è il gruppo dei Movimenti senza Conto nel filtro del **Registro** e nel **Riepilogo annuale**.

## Riassegnare

Spostare tutti i **Movimenti** di una **Categoria** verso un'altra Categoria attiva dello stesso **Tipo**, oppure tutti i Movimenti di un **Conto** verso un altro Conto attivo o verso «Nessun conto». Serve, tra l'altro, a svuotare una Categoria o un Conto per poterli eliminare.

## Duplicare

Creare un nuovo **Movimento** identico a uno esistente (stessa data, **Tipo**, **Categoria**, **Conto**, importo e descrizione), da ritoccare poi se serve. Come per ogni nuovo Movimento, Categoria e Conto devono essere attivi: un Movimento con una **Categoria archiviata** o un **Conto archiviato** non si duplica.
_Da evitare_: copiare, clonare.

## Registro

La pagina in cui si inseriscono e si consultano i singoli **Movimenti**.

## Riepilogo annuale

La pagina che, per un anno scelto, mostra mese per mese i totali di **Entrate** e **Uscite**, suddivisi per **Categoria**, e i totali dell'anno suddivisi per **Conto** (con i Movimenti senza Conto a parte).

## Backup

Un file che contiene tutti i dati dell'app (**Movimenti**, **Categorie** e **Conti**, compresi quelli archiviati), usato per portarli su un altro device o per conservarli al sicuro.
**Esportare** un Backup = salvarne una copia dei dati attuali. **Importare** un Backup = sostituire tutti i dati del device con quelli del Backup: i dati presenti prima non vengono uniti, ma rimpiazzati.
_Da evitare_: archivio (si confonde con la **Categoria archiviata**); sincronizzazione (i dati non restano allineati tra device: si passa da uno all'altro).
