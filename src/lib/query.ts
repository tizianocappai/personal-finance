// Chiavi di TanStack Query: dopo una scrittura si invalida la chiave toccata.
import { QueryClient, useMutation, useQuery } from "@tanstack/react-query";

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

// Movimenti

export function useMovimenti() {
  return useQuery({ queryKey: chiavi.movimenti, queryFn: api.elencaMovimenti });
}

export function useCreaMovimento() {
  return useMutation({
    mutationFn: api.creaMovimento,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: chiavi.movimenti }),
  });
}
