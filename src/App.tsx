import { QueryClientProvider } from "@tanstack/react-query";
import { HashRouter, Navigate, Route, Routes } from "react-router";

import { BarraLaterale } from "@/components/BarraLaterale";
import { ConfermaImportBackup } from "@/components/ConfermaImportBackup";
import { Toaster } from "@/components/ui/sonner";
import { useGenerazioneDati } from "@/lib/backup";
import { useMenuNativo } from "@/lib/menuNativo";
import { queryClient } from "@/lib/query";
import { PaginaImpostazioni } from "@/pages/Impostazioni";
import { PaginaPatrimonio } from "@/pages/Patrimonio";
import { PaginaRegistro } from "@/pages/Registro";
import { PaginaRiepilogoAnnuale } from "@/pages/RiepilogoAnnuale";

// HashRouter: nessuna dipendenza dal server per il fallback delle route.
export function App() {
  // Dopo un import le pagine si rimontano: niente dialog o form su dati che non esistono più.
  const generazioneDati = useGenerazioneDati();
  useMenuNativo();
  return (
    <QueryClientProvider client={queryClient}>
      <HashRouter>
        <a
          href="#contenuto"
          className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-background focus:px-3 focus:py-2 focus:ring-2 focus:ring-ring"
          onClick={(e) => {
            // con HashRouter l'ancora cambierebbe la route: si sposta solo il focus
            e.preventDefault();
            document.getElementById("contenuto")?.focus();
          }}
        >
          Vai al contenuto
        </a>
        <div className="flex min-h-svh">
          <BarraLaterale />
          <main id="contenuto" tabIndex={-1} className="min-w-0 flex-1 px-8 pt-10 pb-24 outline-none lg:px-12 xl:px-20">
            <div className="max-w-6xl">
          <Routes key={generazioneDati}>
            <Route path="/" element={<Navigate to="/registro" replace />} />
            <Route path="/registro" element={<PaginaRegistro />} />
            <Route path="/riepilogo" element={<PaginaRiepilogoAnnuale />} />
            <Route path="/patrimonio" element={<PaginaPatrimonio />} />
            <Route path="/impostazioni" element={<PaginaImpostazioni />} />
            <Route path="*" element={<Navigate to="/registro" replace />} />
          </Routes>
            </div>
          </main>
        </div>
      </HashRouter>
      <ConfermaImportBackup />
      <Toaster />
    </QueryClientProvider>
  );
}
