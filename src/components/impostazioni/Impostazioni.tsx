import { SettingsIcon } from "lucide-react";
import { useCallback, useEffect, useRef } from "react";

import { TabCategorie } from "@/components/categorie/TabCategorie";
import { TabConti } from "@/components/conti/TabConti";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useGenerazioneDati } from "@/lib/backup";
import { apriImpostazioni, chiudiImpostazioni, useImpostazioniAperte } from "@/lib/impostazioni";

/** Pulsante «Impostazioni» (ingranaggio + testo) che apre la modale. */
export function PulsanteImpostazioni() {
  return (
    <Button variant="outline" size="sm" onClick={apriImpostazioni}>
      <SettingsIcon aria-hidden="true" />
      Impostazioni
    </Button>
  );
}

/**
 * Modale Impostazioni con i tab «Categorie» e «Conti». Montata una volta in
 * `App`: si apre dal pulsante del Registro o da ⌘, (menu nativo) su qualunque
 * pagina, sempre sul tab «Categorie» (il contenuto si smonta alla chiusura).
 */
export function Impostazioni() {
  const aperte = useImpostazioniAperte();

  // Dopo una sostituzione dei dati (import del Backup) la modale si chiude,
  // come i dialog delle pagine.
  const generazioneDati = useGenerazioneDati();
  useEffect(() => {
    chiudiImpostazioni();
  }, [generazioneDati]);

  // Un tab segnala se una sua riga ha un form aperto. Il ref è letto da
  // `onOpenChange` durante lo stesso evento Esc che chiude il form, prima del
  // re-render: così Esc annulla solo il form e la modale resta aperta.
  const formRigaAperto = useRef(false);
  const segnalaFormRiga = useCallback((aperto: boolean) => {
    formRigaAperto.current = aperto;
  }, []);

  return (
    <Dialog
      open={aperte}
      onOpenChange={(open, dettagli) => {
        if (!open && dettagli.reason === "escape-key" && formRigaAperto.current) {
          dettagli.cancel();
          return;
        }
        if (open) apriImpostazioni();
        else chiudiImpostazioni();
      }}
    >
      <DialogContent className="max-h-[calc(100dvh-2rem)] grid-rows-[auto_minmax(0,1fr)] sm:max-w-2xl">
        <DialogHeader>
          <DialogTitle>Impostazioni</DialogTitle>
          <DialogDescription className="sr-only">Gestione delle Categorie e dei Conti.</DialogDescription>
        </DialogHeader>
        <Tabs defaultValue="categorie" className="min-h-0">
          <TabsList>
            <TabsTrigger value="categorie" className="px-3">
              Categorie
            </TabsTrigger>
            <TabsTrigger value="conti" className="px-3">
              Conti
            </TabsTrigger>
          </TabsList>
          {/* Solo il pannello scorre: titolo e tab restano visibili. */}
          <TabsContent value="categorie" className="-mx-4 min-h-0 overflow-y-auto px-4 pt-2">
            <TabCategorie onFormRiga={segnalaFormRiga} />
          </TabsContent>
          <TabsContent value="conti" className="-mx-4 min-h-0 overflow-y-auto px-4 pt-2">
            <TabConti onFormRiga={segnalaFormRiga} />
          </TabsContent>
        </Tabs>
      </DialogContent>
    </Dialog>
  );
}
