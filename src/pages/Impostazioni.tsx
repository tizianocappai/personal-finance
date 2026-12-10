import { IntestazionePagina } from "@/components/pagina/IntestazionePagina";
import { TabCategorie } from "@/components/categorie/TabCategorie";
import { TabConti } from "@/components/conti/TabConti";
import { TabPatrimonio } from "@/components/patrimonio/TabPatrimonio";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import {
  NOMI_SEZIONE,
  SEZIONI_IMPOSTAZIONI,
  type SezioneImpostazioni,
  useSezioneImpostazioni,
} from "@/lib/impostazioni";

/**
 * Pagina Impostazioni: Categorie, Conti e Categorie patrimoniali, un tab per
 * sezione. La sezione sta nell'URL; cambiare tab smonta il pannello e chiude
 * gli eventuali form di riga.
 */
export function PaginaImpostazioni() {
  const [sezione, impostaSezione] = useSezioneImpostazioni();

  return (
    <div className="flex max-w-3xl flex-col gap-8">
      <IntestazionePagina pagina="impostazioni" />
      <Tabs value={sezione} onValueChange={(valore) => impostaSezione(valore as SezioneImpostazioni)}>
        <TabsList variant="line" className="w-full justify-start border-b">
          {SEZIONI_IMPOSTAZIONI.map((s) => (
            <TabsTrigger key={s} value={s} className="flex-none px-3">
              {NOMI_SEZIONE[s]}
            </TabsTrigger>
          ))}
        </TabsList>
        <TabsContent value="categorie" className="pt-4">
          <TabCategorie />
        </TabsContent>
        <TabsContent value="conti" className="pt-4">
          <TabConti />
        </TabsContent>
        <TabsContent value="categorie-patrimoniali" className="pt-4">
          <TabPatrimonio />
        </TabsContent>
      </Tabs>
    </div>
  );
}
