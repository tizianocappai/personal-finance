import js from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";

export default tseslint.config(
  { ignores: ["dist", "src/bindings", "src-tauri", "target"] },
  {
    files: ["src/**/*.{ts,tsx}"],
    extends: [js.configs.recommended, ...tseslint.configs.recommended],
    languageOptions: { globals: globals.browser },
    plugins: { "react-hooks": reactHooks },
    rules: {
      "react-hooks/rules-of-hooks": "error",
      "react-hooks/exhaustive-deps": "warn",
      "@typescript-eslint/no-unused-vars": [
        "error",
        { varsIgnorePattern: "^_", argsIgnorePattern: "^_", ignoreRestSiblings: true },
      ],
      // ADR 0002: clsx + tailwind-merge via @/lib/utils, Base UI, tema senza next-themes.
      "no-restricted-imports": [
        "error",
        {
          paths: [
            { name: "cn", message: 'Usa `cn` da "@/lib/utils" (shadcn add reinstalla il pacchetto `cn`: `pnpm remove cn`).' },
            { name: "next-themes", message: "Il tema sta in src/lib/tema.ts (ADR 0002)." },
          ],
          patterns: [{ group: ["@radix-ui/*"], message: "Le primitive sono Base UI (ADR 0002)." }],
        },
      ],
      // Il denaro resta in centesimi interi: la conversione in euro avviene solo in src/lib/formato.ts.
      "no-restricted-syntax": [
        "error",
        {
          selector: "BinaryExpression[operator='/'][right.value=100]",
          message: "Centesimi → euro solo in src/lib/formato.ts.",
        },
      ],
    },
  },
  {
    files: ["src/lib/formato.ts"],
    rules: { "no-restricted-syntax": "off" },
  },
);
