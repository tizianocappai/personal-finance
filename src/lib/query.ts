// Chiavi di TanStack Query: dopo una scrittura si invalida la chiave toccata.
import { QueryClient, keepPreviousData, useMutation, useQuery } from "@tanstack/react-query";

import type { Categoria } from "@/bindings/Categoria";
import type { NuovoMovimento } from "@/bindings/NuovoMovimento";
import type { FiltroMovimenti } from "@/bindings/FiltroMovimenti";
import type { Tipo } from "@/bindings/Tipo";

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
};

export function useCategorie() {
  return useQuery({ queryKey: chiavi.categorie, queryFn: api.elencaCategorie });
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
      archiviata ? api.archiviaCategoria(id) : api.ripristinaCategoria(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  });
}

// Movimenti

// Le chiavi filtrate iniziano con `chiavi.movimenti`: invalidare quella le aggiorna tutte.
const chiaviFiltro = {
  elenco: (filtro: FiltroMovimenti) => [...chiavi.movimenti, "filtrati", filtro] as const,
  totali: (filtro: FiltroMovimenti) => [...chiavi.movimenti, "totali", filtro] as const,
  anni: [...chiavi.movimenti, "anni"] as const,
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

export function useAnniConMovimenti() {
  return useQuery({ queryKey: chiaviFiltro.anni, queryFn: api.anniConMovimenti });
}

// Riepilogo annuale: sotto `chiavi.movimenti`, così ogni scrittura su un
// Movimento lo aggiorna. Nomi e stato archiviata delle Categorie arrivano da
// `useCategorie()` (il riepilogo porta solo `categoriaId`).
export function useRiepilogoAnnuale(anno: number) {
  return useQuery({
    queryKey: [...chiavi.movimenti, "riepilogo", anno] as const,
    queryFn: () => api.riepilogoAnnuale(anno),
    placeholderData: keepPreviousData,
  });
}

export function useCreaMovimento() {
  return useMutation({
    mutationFn: api.creaMovimento,
    onSuccess: invalidaMovimentiECategorie,
  });
}

/**
 * Dopo ogni scrittura su un Movimento: elenco, totali e anni (tutti sotto
 * `chiavi.movimenti`) e conteggi per Categoria.
 */
function invalidaMovimentiECategorie() {
  return Promise.all([
    queryClient.invalidateQueries({ queryKey: chiavi.movimenti }),
    queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  ]);
}

export function useModificaMovimento() {
  return useMutation({
    mutationFn: ({ id, modificato }: { id: number; modificato: NuovoMovimento }) =>
      api.modificaMovimento(id, modificato),
    onSuccess: invalidaMovimentiECategorie,
  });
}

export function useEliminaMovimento() {
  return useMutation({
    mutationFn: api.eliminaMovimento,
    onSuccess: invalidaMovimentiECategorie,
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

/**
 * «Annulla» dopo l'eliminazione: ricrea una Categoria con stesso nome, Tipo e
 * stato di archiviazione. Era vuota, quindi nessun Movimento puntava al vecchio id.
 */
export function useRipristinaCategoriaEliminata() {
  return useMutation({
    mutationFn: async (eliminata: Categoria) => {
      const ricreata = await api.creaCategoria(eliminata.nome, eliminata.tipo);
      return eliminata.archiviata ? api.archiviaCategoria(ricreata.id) : ricreata;
    },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.categorie }),
  });
}

/** Sposta tutti i Movimenti della Categoria `da` sulla Categoria `a`. */
export function useRiassegnaMovimenti() {
  return useMutation({
    mutationFn: ({ da, a }: { da: number; a: number }) => api.riassegnaMovimenti(da, a),
    onSuccess: invalidaMovimentiECategorie,
  });
}
