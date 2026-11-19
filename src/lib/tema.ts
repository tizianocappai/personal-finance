// Tema chiaro/scuro con classe `dark` su <html>, senza next-themes.
// "sistema" segue prefers-color-scheme; la scelta manuale vive in localStorage.
// Lo script inline in index.html applica il tema prima del primo paint.
import { useCallback, useEffect, useSyncExternalStore } from "react";

export type Tema = "chiaro" | "scuro" | "sistema";

const CHIAVE = "tema";
const ascoltatori = new Set<() => void>();
const media = window.matchMedia("(prefers-color-scheme: dark)");

function leggi(): Tema {
  try {
    const valore = localStorage.getItem(CHIAVE);
    if (valore === "chiaro" || valore === "scuro") return valore;
  } catch {
    // storage non disponibile: si segue il sistema
  }
  return "sistema";
}

function applica(tema: Tema) {
  const scuro = tema === "scuro" || (tema === "sistema" && media.matches);
  document.documentElement.classList.toggle("dark", scuro);
}

function iscrivi(ascoltatore: () => void) {
  ascoltatori.add(ascoltatore);
  return () => ascoltatori.delete(ascoltatore);
}

export function useTema() {
  const tema = useSyncExternalStore(iscrivi, leggi);

  useEffect(() => {
    applica(tema);
    if (tema !== "sistema") return;
    const segui = () => applica("sistema");
    media.addEventListener("change", segui);
    return () => media.removeEventListener("change", segui);
  }, [tema]);

  const impostaTema = useCallback((nuovo: Tema) => {
    try {
      if (nuovo === "sistema") localStorage.removeItem(CHIAVE);
      else localStorage.setItem(CHIAVE, nuovo);
    } catch {
      // ignora: il tema vale solo per questa sessione
    }
    ascoltatori.forEach((a) => a());
    applica(nuovo);
  }, []);

  return { tema, impostaTema };
}
