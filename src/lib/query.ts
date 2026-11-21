// Chiavi di TanStack Query: dopo una scrittura si invalida la chiave toccata.
import { QueryClient, keepPreviousData, useMutation, useQuery } from "@tanstack/react-query";

import type { NuovoMovimento } from "@/bindings/NuovoMovimento";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Lato } from "@/bindings/Lato";
import type { Tipo } from "@/bindings/Tipo";
import type { Vista } from "@/bindings/Vista";

import { api } from "@/lib/api";

export const queryClient = new QueryClient({
  defaultOptions: {
    // Dati locali: nessun refetch "di cortesia", solo dopo invalidazione.
    queries: { staleTime: Infinity, refetchOnWindowFocus: false, retry: false },
  },
});

export const chiavi = {
  categorie: ["categorie"] as const,
  movimenti: ["movimenti"] as const,
  conti: ["conti"] as const,
  // Ogni scrittura del Patrimonio invalida tutto il prefisso; non tocca i Movimenti, e viceversa.
  patrimonio: ["patrimonio"] as const,
};

const chiaviPatrimonio = {
  categorie: [...chiavi.patrimonio, "categorie"] as const,
  annuale: (anno: number, annoCorrente: number, meseCorrente: number, vista: Vista) =>
    [...chiavi.patrimonio, "annuale", anno, annoCorrente, meseCorrente, vista] as const,
  anni: (annoCorrente: number, annoMostrato: number) =>
    [...chiavi.patrimonio, "anni", annoCorrente, annoMostrato] as const,
  andamento: (annoCorrente: number, meseCorrente: number) =>
    [...chiavi.patrimonio, "andamento", annoCorrente, meseCorrente] as const,
};

/** Tutte le Categorie, archiviate comprese (servono i loro nomi su Movimenti e Riepilogo). */
export function useCategorie() {
  return useQuery({
    queryKey: chiavi.categorie,
    queryFn: () => api.elencaCategorie({ tipo: null, soloAttive: false }),
  });
}

export function useCreaCategoria() {
  return useMutation({
    mutationFn: ({ nome, tipo }: { nome: string; tipo: Tipo }) => api.creaCategoria(nome, tipo),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  });
}

export function useRinominaCategoria() {
  return useMutation({
    mutationFn: ({ id, nome }: { id: number; nome: string }) => api.rinominaCategoria(id, nome),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  });
}

/** Archivia (`archiviata: true`) o riattiva una Categoria. */
export function useArchiviaCategoria() {
  return useMutation({
    mutationFn: ({ id, archiviata }: { id: number; archiviata: boolean }) =>
      archiviata ? api.archiviaCategoria(id) : api.riattivaCategoria(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  });
}

// Conti

/** Tutti i Conti, archiviati compresi (servono i loro nomi sui Movimenti). */
export function useConti() {
  return useQuery({ queryKey: chiavi.conti, queryFn: api.elencaConti });
}

export function useCreaConto() {
  return useMutation({
    mutationFn: api.creaConto,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.conti }),
  });
}

export function useRinominaConto() {
  return useMutation({
    mutationFn: ({ id, nome }: { id: number; nome: string }) => api.rinominaConto(id, nome),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.conti }),
  });
}

/** Archivia (`archiviato: true`) o riattiva un Conto. */
export function useArchiviaConto() {
  return useMutation({
    mutationFn: ({ id, archiviato }: { id: number; archiviato: boolean }) =>
      archiviato ? api.archiviaConto(id) : api.riattivaConto(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.conti }),
  });
}

/** Elimina un Conto senza Movimenti; restituisce il Conto com'era (per «Annulla»). */
export function useEliminaConto() {
  return useMutation({
    mutationFn: api.eliminaConto,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.conti }),
  });
}

/** «Annulla» dopo l'eliminazione: `core` ricrea il Conto com'era (nome, archiviazione, id). */
export function useAnnullaEliminazioneConto() {
  return useMutation({
    mutationFn: api.annullaEliminazioneConto,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.conti }),
  });
}

/** Sposta tutti i Movimenti del Conto `da` sul Conto `a` (`null`: «Nessun conto»). */
export function useRiassegnaMovimentiConto() {
  return useMutation({
    mutationFn: api.riassegnaMovimentiConto,
    onSuccess: invalidaDopoScritturaMovimenti,
  });
}

// Movimenti

// Le chiavi filtrate iniziano con `chiavi.movimenti`: invalidare quella le aggiorna tutte.
const chiaviFiltro = {
  elenco: (filtro: FiltroMovimenti) => [...chiavi.movimenti, "filtrati", filtro] as const,
  totali: (filtro: FiltroMovimenti) => [...chiavi.movimenti, "totali", filtro] as const,
  anni: (annoCorrente: number, annoMostrato: number) =>
    [...chiavi.movimenti, "anni", annoCorrente, annoMostrato] as const,
};

export function useMovimentiFiltrati(filtro: FiltroMovimenti) {
  return useQuery({
    queryKey: chiaviFiltro.elenco(filtro),
    queryFn: () => api.elencaMovimentiFiltrati(filtro),
    placeholderData: keepPreviousData,
  });
}

export function useTotaliMovimenti(filtro: FiltroMovimenti) {
  return useQuery({
    queryKey: chiaviFiltro.totali(filtro),
    queryFn: () => api.totaliMovimenti(filtro),
    placeholderData: keepPreviousData,
  });
}

/** Anni tra cui scegliere (da `core`): con Movimenti, l'anno corrente e `annoMostrato`; dal più recente. */
export function useAnniDisponibili(annoMostrato: number) {
  const annoCorrente = new Date().getFullYear();
  return useQuery({
    queryKey: chiaviFiltro.anni(annoCorrente, annoMostrato),
    queryFn: () => api.anniDisponibili(annoCorrente, annoMostrato),
    placeholderData: keepPreviousData,
  });
}

/** Anno e mese (1–12) della data locale: decidono mesi chiusi e periodi futuri, e stanno nella query key. */
function meseCorrenteLocale() {
  const oggi = new Date();
  return { annoCorrente: oggi.getFullYear(), meseCorrente: oggi.getMonth() + 1 };
}

// Riepilogo annuale: sotto `chiavi.movimenti`, così ogni scrittura su un
// Movimento lo aggiorna. Nomi e stato archiviata delle Categorie arrivano da
// `useCategorie()` (il riepilogo porta solo `categoriaId`). Il mese corrente
// della data locale decide i mesi chiusi delle Statistiche mensili.
export function useRiepilogoAnnuale(anno: number) {
  const { annoCorrente, meseCorrente } = meseCorrenteLocale();
  return useQuery({
    queryKey: [...chiavi.movimenti, "riepilogo", anno, annoCorrente, meseCorrente] as const,
    queryFn: () => api.riepilogoAnnuale(anno, annoCorrente, meseCorrente),
    placeholderData: keepPreviousData,
  });
}

export function useCreaMovimento() {
  return useMutation({
    mutationFn: api.creaMovimento,
    onSuccess: invalidaDopoScritturaMovimenti,
  });
}

/**
 * Dopo ogni scrittura su un Movimento: elenco, totali e anni (tutti sotto
 * `chiavi.movimenti`) e conteggi per Categoria e per Conto.
 */
function invalidaDopoScritturaMovimenti() {
  return Promise.all([
    queryClient.invalidateQueries({ queryKey: chiavi.movimenti }),
    queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
    queryClient.invalidateQueries({ queryKey: chiavi.conti }),
  ]);
}

export function useModificaMovimento() {
  return useMutation({
    mutationFn: ({ id, modificato }: { id: number; modificato: NuovoMovimento }) =>
      api.modificaMovimento(id, modificato),
    onSuccess: invalidaDopoScritturaMovimenti,
  });
}

export function useDuplicaMovimento() {
  return useMutation({
    mutationFn: api.duplicaMovimento,
    onSuccess: invalidaDopoScritturaMovimenti,
  });
}

export function useEliminaMovimento() {
  return useMutation({
    mutationFn: api.eliminaMovimento,
    onSuccess: invalidaDopoScritturaMovimenti,
  });
}

// Eliminazione e riassegnazione di Categoria

/** Elimina una Categoria senza Movimenti; restituisce la Categoria com'era (per «Annulla»). */
export function useEliminaCategoria() {
  return useMutation({
    mutationFn: api.eliminaCategoria,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  });
}

/** «Annulla» dopo l'eliminazione: `core` ricrea la Categoria com'era (nome, Tipo, archiviazione). */
export function useAnnullaEliminazioneCategoria() {
  return useMutation({
    mutationFn: api.annullaEliminazioneCategoria,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  });
}

/** Sposta tutti i Movimenti della Categoria `da` sulla Categoria `a`. */
export function useRiassegnaMovimenti() {
  return useMutation({
    mutationFn: api.riassegnaMovimenti,
    onSuccess: invalidaDopoScritturaMovimenti,
  });
}

// Categorie patrimoniali

function invalidaPatrimonio() {
  return queryClient.invalidateQueries({ queryKey: chiavi.patrimonio });
}

/** Tutte le Categorie patrimoniali, archiviate comprese, con il numero di Voci. */
export function useCategoriePatrimoniali() {
  return useQuery({ queryKey: chiaviPatrimonio.categorie, queryFn: api.elencaCategoriePatrimoniali });
}

export function useCreaCategoriaPatrimoniale() {
  return useMutation({
    mutationFn: ({ nome, lato }: { nome: string; lato: Lato }) => api.creaCategoriaPatrimoniale(nome, lato),
    onSuccess: invalidaPatrimonio,
  });
}

export function useRinominaCategoriaPatrimoniale() {
  return useMutation({
    mutationFn: ({ id, nome }: { id: number; nome: string }) => api.rinominaCategoriaPatrimoniale(id, nome),
    onSuccess: invalidaPatrimonio,
  });
}

/** Archivia (`archiviata: true`) o riattiva una Categoria patrimoniale. */
export function useArchiviaCategoriaPatrimoniale() {
  return useMutation({
    mutationFn: ({ id, archiviata }: { id: number; archiviata: boolean }) =>
      archiviata ? api.archiviaCategoriaPatrimoniale(id) : api.riattivaCategoriaPatrimoniale(id),
    onSuccess: invalidaPatrimonio,
  });
}

/** Elimina una Categoria patrimoniale; la restituisce com'era (per «Annulla»). */
export function useEliminaCategoriaPatrimoniale() {
  return useMutation({
    mutationFn: api.eliminaCategoriaPatrimoniale,
    onSuccess: invalidaPatrimonio,
  });
}

/** «Annulla» dopo l'eliminazione: `core` la ricrea com'era (nome, lato, archiviazione, id). */
export function useAnnullaEliminazioneCategoriaPatrimoniale() {
  return useMutation({
    mutationFn: api.annullaEliminazioneCategoriaPatrimoniale,
    onSuccess: invalidaPatrimonio,
  });
}

// Patrimonio

/**
 * Il modello della pagina Patrimonio per l'anno nella `vista` (unica fonte della tabella).
 * Il mese corrente della data locale separa i periodi futuri (senza netto né «parziale»).
 */
export function usePatrimonioAnnuale(anno: number, vista: Vista) {
  const { annoCorrente, meseCorrente } = meseCorrenteLocale();
  return useQuery({
    queryKey: chiaviPatrimonio.annuale(anno, annoCorrente, meseCorrente, vista),
    queryFn: () => api.patrimonioAnnuale(anno, annoCorrente, meseCorrente, vista),
    placeholderData: keepPreviousData,
  });
}

/**
 * L'Andamento del Patrimonio netto: un mese per voce su tutti gli anni, indipendente da anno e vista
 * della pagina (unica lettura separata dal modello annuale). Il mese corrente esclude i mesi futuri.
 */
export function useAndamentoPatrimonio() {
  const { annoCorrente, meseCorrente } = meseCorrenteLocale();
  return useQuery({
    queryKey: chiaviPatrimonio.andamento(annoCorrente, meseCorrente),
    queryFn: () => api.andamentoPatrimonio(annoCorrente, meseCorrente),
  });
}

/** Anni tra cui scegliere nel Patrimonio: con Valori, l'anno corrente e `annoMostrato`; dal più recente. */
export function useAnniDisponibiliPatrimonio(annoMostrato: number) {
  const annoCorrente = new Date().getFullYear();
  return useQuery({
    queryKey: chiaviPatrimonio.anni(annoCorrente, annoMostrato),
    queryFn: () => api.anniDisponibiliPatrimonio(annoCorrente, annoMostrato),
    placeholderData: keepPreviousData,
  });
}

/** Una cella del Patrimonio: Voce e mese (1–12) dell'anno. */
export interface CellaValore {
  voceId: number;
  anno: number;
  mese: number;
}

/**
 * Salva la cella: testo vuoto (o di soli spazi) cancella il Valore, altrimenti
 * lo crea o sovrascrive. Invalida solo il Patrimonio.
 */
export function useSalvaValore() {
  return useMutation({
    mutationFn: async ({ voceId, anno, mese, importo }: CellaValore & { importo: string }) => {
      if (!importo.trim()) {
        await api.cancellaValore(voceId, anno, mese);
        return null;
      }
      return api.impostaValore(voceId, anno, mese, importo);
    },
    onSuccess: invalidaPatrimonio,
  });
}

/** «Copia dal mese precedente»: restituisce gli id delle Voci copiate. Invalida solo il Patrimonio. */
export function useCopiaDalMesePrecedente() {
  return useMutation({
    mutationFn: ({ anno, mese }: { anno: number; mese: number }) => api.copiaDalMesePrecedente(anno, mese),
    onSuccess: invalidaPatrimonio,
  });
}

/**
 * «Copia dal trimestre precedente» (vista Trimestre; `mese` = ultimo mese del trimestre):
 * restituisce gli id delle Voci copiate. Invalida solo il Patrimonio.
 */
export function useCopiaDalTrimestrePrecedente() {
  return useMutation({
    mutationFn: ({ anno, mese }: { anno: number; mese: number }) => api.copiaDalTrimestrePrecedente(anno, mese),
    onSuccess: invalidaPatrimonio,
  });
}

export function useCreaVocePatrimoniale() {
  return useMutation({
    mutationFn: ({ nome, categoriaId }: { nome: string; categoriaId: number }) =>
      api.creaVocePatrimoniale(nome, categoriaId),
    onSuccess: invalidaPatrimonio,
  });
}

export function useRinominaVocePatrimoniale() {
  return useMutation({
    mutationFn: ({ id, nome }: { id: number; nome: string }) => api.rinominaVocePatrimoniale(id, nome),
    onSuccess: invalidaPatrimonio,
  });
}

export function useSpostaVocePatrimoniale() {
  return useMutation({
    mutationFn: ({ id, categoriaId }: { id: number; categoriaId: number }) =>
      api.spostaVocePatrimoniale(id, categoriaId),
    onSuccess: invalidaPatrimonio,
  });
}

/** Chiude (`chiusa: true`) o riapre una Voce patrimoniale. */
export function useChiudiVocePatrimoniale() {
  return useMutation({
    mutationFn: ({ id, chiusa }: { id: number; chiusa: boolean }) =>
      chiusa ? api.chiudiVocePatrimoniale(id) : api.riapriVocePatrimoniale(id),
    onSuccess: invalidaPatrimonio,
  });
}

/** Elimina una Voce patrimoniale senza Valori; la restituisce com'era (per «Annulla»). */
export function useEliminaVocePatrimoniale() {
  return useMutation({
    mutationFn: api.eliminaVocePatrimoniale,
    onSuccess: invalidaPatrimonio,
  });
}

/** «Annulla» dopo l'eliminazione: `core` la ricrea com'era (nome, Categoria, chiusura, id). */
export function useAnnullaEliminazioneVocePatrimoniale() {
  return useMutation({
    mutationFn: api.annullaEliminazioneVocePatrimoniale,
    onSuccess: invalidaPatrimonio,
  });
}
