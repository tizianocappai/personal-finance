// Chiavi di TanStack Query: dopo una scrittura si invalida la chiave toccata.
import { QueryClient, useMutation, useQuery } from "@tanstack/react-query";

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
