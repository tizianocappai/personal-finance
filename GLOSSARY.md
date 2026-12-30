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

## Statistiche mensili

Media, mediana, massimo e minimo dei totali mensili di **Entrate**, **Uscite** e saldo nel **Riepilogo annuale**, calcolati sui soli **mesi chiusi** dell'anno. Un mese chiuso senza Movimenti conta come zero. Massimo e minimo indicano anche il mese in cui cadono (a parità, il primo).
Un **mese chiuso** è un mese già terminato: il mese in corso e i mesi futuri non lo sono. Un anno passato ha 12 mesi chiusi.
_Da evitare_: KPI, analisi.

## Patrimonio

La pagina (titolo «Patrimonio personale») in cui si registra, periodo per periodo, quanto vale ciò che si possiede e quanto si deve. È separata dai **Movimenti**: il Patrimonio fotografa uno stato, i Movimenti registrano denaro che passa.

## Voce patrimoniale

Una singola cosa posseduta o dovuta (es. "Conto Fineco", "ETF World", "Casa", "Mutuo casa"), che appartiene a una **Categoria patrimoniale**. Non è un **Conto**: una Voce patrimoniale non è collegata ai Movimenti e il suo **Valore** non si calcola da essi.
_Da evitare_: asset (in finanza vuol dire attivo, non vale per i debiti); conto.

## Voce chiusa

Una **Voce patrimoniale** che non esiste più (es. un mutuo estinto, un'auto venduta). Esiste dal primo all'ultimo **Valore**: compare in ogni anno da quello del primo a quello dell'ultimo Valore, anche in un anno intermedio senza Valori (che rende parziale il netto), e sparisce dagli anni prima e dopo. **Riaprire** una Voce chiusa = riportarla in uso. L'eliminazione è possibile solo per una Voce senza Valori.
_Da evitare_: Voce archiviata (si archiviano Categorie e Conti, una Voce si chiude).

## Categoria patrimoniale

Etichetta che raggruppa le **Voci patrimoniali** per natura (es. "Liquidità", "Immobili", "Mutui"). Ogni Categoria patrimoniale appartiene alle **Attività** oppure alle **Passività**, e non cambia lato. Una Voce si sposta solo tra Categorie patrimoniali dello stesso lato. È un insieme distinto dalle **Categorie** dei Movimenti.
Si archivia solo quando tutte le sue Voci sono **chiuse**.

## Attività / Passività

Le due parti del **Patrimonio**: le Attività sono ciò che si possiede, le Passività ciò che si deve. Una **Voce patrimoniale** è un'Attività o una Passività in base alla sua **Categoria patrimoniale**, mai in base al segno del Valore.
_Da evitare_: attivi/passivi come sostantivi, asset/liability.

## Valore

Quanto vale una **Voce patrimoniale** alla fine di un mese, in euro e sempre positivo, anche per una Passività. Un mese senza Valore resta vuoto: non vale zero e non eredita il Valore del mese prima. Zero è invece un Valore a tutti gli effetti (es. un conto svuotato ma ancora aperto).
**Copia dal mese precedente** = riempire le celle vuote di un mese con i Valori del mese prima (dicembre dell'anno prima per gennaio), senza sovrascrivere e mai nelle Voci chiuse: è un'azione esplicita, non un riporto, e i Valori copiati sono Valori a tutti gli effetti.
**Copia dal trimestre precedente** = la stessa azione nella **Vista** Trimestre: dall'ultimo mese del trimestre prima (dicembre dell'anno prima per il primo trimestre) all'ultimo mese di questo.
_Da evitare_: saldo (fa pensare al **Conto**, che non ha saldo); importo (è del **Movimento**).

## Patrimonio netto

Per un periodo, la somma dei **Valori** delle **Attività** meno la somma dei Valori delle **Passività**. Il periodo è un mese o un trimestre; il Valore di un trimestre è quello del suo ultimo mese.
Il Patrimonio netto è **parziale** quando manca il Valore di una Voce che in quel periodo esiste: cioè dal suo primo Valore in poi e, se è una **Voce chiusa**, fino al suo ultimo Valore.

## Variazione

Di quanto cambia il **Patrimonio netto** da un periodo al precedente, in euro (delta) e in percentuale sul valore assoluto del netto precedente. Nella **Sintesi del Patrimonio** c'è anche la Variazione del totale delle Attività e delle Passività, con la stessa partenza del netto; un lato senza Valori alla partenza o nel periodo non ha Variazione. Nella tabella il periodo precedente è quello prima nella **Vista** (per il primo periodo, dicembre dell'anno prima); nella **Sintesi del Patrimonio** è dicembre dell'anno prima o, se non ha Valori, il primo periodo dell'anno con un netto (variazione da inizio anno). Senza un netto nel periodo precedente non c'è Variazione; con un netto precedente pari a zero c'è il delta ma non la percentuale. Se uno dei due periodi è **parziale**, lo è anche la Variazione.

## Vista (Mese / Trimestre)

Come si leggono i **Valori** nelle colonne del **Patrimonio**: per mese (12 periodi) o per trimestre (4 periodi). Nella vista Trimestre ogni periodo mostra il Valore dell'ultimo mese del trimestre (marzo, giugno, settembre, dicembre). La vista non cambia né perde alcun Valore: i Valori sono sempre mensili.
_Da evitare_: modalità, granularità.

## Sintesi del Patrimonio

I tre totali sopra la tabella del **Patrimonio** (Attività, Passività, **Patrimonio netto**): riassumono l'ultimo periodo non futuro dell'anno con almeno un Valore, ognuno con la sua variazione da inizio anno (rispetto a dicembre dell'anno prima o, se non ha Valori, al primo periodo dell'anno con un netto).
_Da evitare_: recap; riepilogo (è il **Riepilogo annuale** dei Movimenti).

## Statistiche per categoria

Nel **Patrimonio**, una riga per ogni **Categoria patrimoniale** dell'anno (le stesse della tabella, archiviate comprese), divise tra **Attività** e **Passività**. Ogni riga ha due parti:
- la sintesi della Categoria: il suo **Valore** (somma dei Valori delle sue Voci), la sua **Variazione** e il suo **Peso**, nello stesso periodo e con la stessa partenza della **Sintesi del Patrimonio**. Una Categoria senza Valori alla partenza non ha Variazione;
- media, mediana, massimo e minimo del Valore della Categoria sui periodi non futuri dell'anno nella **Vista** scelta, contando solo i periodi in cui la Categoria ha Valori e non è **parziale**. Massimo e minimo indicano anche il periodo in cui cadono (a parità, il primo).

Una Categoria patrimoniale è **parziale** in un periodo quando manca il Valore di una sua Voce che in quel periodo esiste; con lei sono parziali anche la sua Variazione e il suo Peso.
_Da evitare_: KPI, analisi; riepilogo per categoria; sintesi per categoria (la **Sintesi del Patrimonio** è un'altra cosa).

## Peso

La quota del **Valore** di una **Categoria patrimoniale** sul totale del suo lato (**Attività** o **Passività**) nello stesso periodo, in percentuale. Se il totale del lato è zero, il Peso non c'è.

## Andamento del Patrimonio netto

Il **Patrimonio netto** di ogni mese, dal primo mese con un **Valore** al mese corrente, su tutti gli anni. È sempre mensile, indipendente dalla **Vista**; un mese senza Valori non ha netto (non vale zero e non eredita il mese prima), i mesi futuri non ne fanno parte. Ogni mese porta la sua parzialità e la **Variazione** rispetto al mese prima.
_Da evitare_: storico, trend.

## Backup

Un file che contiene tutti i dati dell'app (**Movimenti**, **Categorie** e **Conti**, compresi quelli archiviati, e il **Patrimonio**: **Voci patrimoniali**, anche chiuse, **Categorie patrimoniali** e **Valori**), usato per portarli su un altro device o per conservarli al sicuro.
**Esportare** un Backup = salvarne una copia dei dati attuali. **Importare** un Backup = sostituire tutti i dati del device con quelli del Backup: i dati presenti prima non vengono uniti, ma rimpiazzati.
_Da evitare_: archivio (si confonde con la **Categoria archiviata**); sincronizzazione (i dati non restano allineati tra device: si passa da uno all'altro).
