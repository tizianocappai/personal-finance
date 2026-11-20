# Glossario

## Movimento

Una singola registrazione di denaro che entra o esce: ha una data (un giorno, senza ora), un **Tipo**, una **Categoria**, un importo in euro sempre positivo e una descrizione opzionale. Un rimborso è un'**Entrata**, non un'Uscita negativa.

## Tipo

La direzione di un **Movimento**: **Entrata** (denaro che arriva) oppure **Uscita** (denaro che esce). Non esistono altri tipi.

## Categoria

Etichetta che raggruppa i **Movimenti** per natura (es. "Spesa", "Stipendio"). Ogni Categoria appartiene a un solo **Tipo**: una Categoria di Entrata non può essere usata per un'Uscita, e viceversa.

## Categoria archiviata

Una **Categoria** ritirata dall'uso: non si può scegliere per nuovi **Movimenti**, ma resta su quelli esistenti e nel **Riepilogo annuale**.
_Da evitare_: categoria eliminata (l'eliminazione è un'altra cosa, possibile solo per una Categoria senza Movimenti).
**Riattivare** una Categoria archiviata = riportarla in uso. _Da evitare_: ripristinare (è «Annulla» dopo un'eliminazione, che ricrea la Categoria).

## Registro

La pagina in cui si inseriscono e si consultano i singoli **Movimenti**.

## Riepilogo annuale

La pagina che, per un anno scelto, mostra mese per mese i totali di **Entrate** e **Uscite**, suddivisi per **Categoria**.

## Backup

Un file `.sqlite` con tutti i dati dell'app (**Movimenti** e **Categorie**, comprese le archiviate), per passare a un altro device o conservarne una copia.
**Esportare** un Backup = salvarlo dove sceglie l'utente. **Importare** un Backup = sostituire tutti i dati del device con quelli del Backup (mai unirli). Le preferenze locali (tema) non fanno parte del Backup.
_Da evitare_: archivio (si confonde con **Categoria archiviata**), sincronizzazione (un device alla volta).
