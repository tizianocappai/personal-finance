# Frontend

Struttura comune del frontend React: navigazione, menu nativo, dati, formati, tema, shadcn/ui.

- Tre pagine, **Registro | Riepilogo annuale | Patrimonio** (`src/App.tsx`, HashRouter), nella barra laterale (`src/components/BarraLaterale.tsx`; nomi e icone in `src/components/pagina/pagine.ts`, usati anche dal titolo `IntestazionePagina`), più la pagina **Impostazioni** (`#/impostazioni`, `src/pages/Impostazioni.tsx`), raggiunta dalla voce in fondo alla barra laterale (sopra tema e menu «⋯») e dalla voce del menu nativo «Impostazioni…» (⌘,, evento `menu-impostazioni`, `apriImpostazioni()` in `src/lib/impostazioni.ts`: cambia l'hash, non fa nulla se la pagina è già aperta). Categorie, Conti e Categorie patrimoniali si gestiscono lì, un tab per sezione: «Categorie» (`src/components/categorie/TabCategorie.tsx`), «Conti» (`src/components/conti/TabConti.tsx`) e «Categorie patrimoniali» (`src/components/patrimonio/TabPatrimonio.tsx`, divise per lato). La sezione è nell'URL (`?sezione=conti`, solo se diversa da «Categorie»; `useSezioneImpostazioni`, `replace`): per aprirla già su una sezione usa `percorsoImpostazioni(sezione)` o `LinkImpostazioni` (`src/components/impostazioni/LinkImpostazioni.tsx`), usato dagli avvisi «nessuna categoria / nessun conto» di Nuovo movimento e «nessuna categoria patrimoniale attiva» del Patrimonio. Cambiare tab o pagina smonta il pannello e chiude i form di riga. La rinomina inline di Categoria, Conto e Categoria patrimoniale usa lo stesso `FormRinomina` (`src/components/impostazioni/FormRinomina.tsx`).
- Menu nativo: costruito in `src-tauri/src/lib.rs` dal menu di default di Tauri; ogni voce aggiunta ha una costante `MENU_*` in `VOCI_MENU` ed emette l'evento con lo stesso nome, tipizzato in `EventoMenu` (`src/lib/menuNativo.ts`), che lo inoltra alla stessa funzione dei pulsanti dell'app.
- Dati con TanStack Query. Le chiavi dei Movimenti hanno prefisso `chiavi.movimenti`: ogni scrittura di Movimento invalida `chiavi.movimenti`, `chiavi.categorie` **e** `chiavi.conti` (Categoria e Conto portano il conteggio dei Movimenti). Le chiavi del Patrimonio hanno prefisso `chiavi.patrimonio`: ogni scrittura del Patrimonio invalida tutto il prefisso e nient'altro; le scritture dei Movimenti non lo toccano.
- Se il successo di una mutation può smontare il componente (la riga sparisce dopo il refetch), usa `mutateAsync().then(...)`: TanStack salta le callback di `mutate` dopo l'unmount.
- Formattazione e parsing degli importi solo in `src/lib/formato.ts` (`Intl.NumberFormat('it-IT', …, useGrouping: 'always')`: senza, `it-IT` non raggruppa i numeri a 4 cifre).
- Colori degli importi: token `text-entrata` / `text-uscita` in `src/index.css`, sempre accompagnati da segno o etichetta.
- Tema: `src/lib/tema.ts`, classe `dark` su `<html>`.

## shadcn/ui

Stile `base-nova` su Base UI: si usa `render={<Button …/>}` al posto di `asChild`. Dopo ogni `pnpm dlx shadcn@4.23.0 add <nome> -y`:

1. `pnpm remove cn` (shadcn lo reinstalla);
2. negli import dei nuovi file sostituisci `from "cn"` con `from "@/lib/utils"`;
3. traduci in italiano le stringhe inglesi.

`pnpm lint` fallisce finché i passi 1–2 non sono fatti.
