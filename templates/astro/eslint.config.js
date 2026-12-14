// ESLint checks for mistakes the type checker allows, such as an unhandled
// promise; Prettier owns formatting. The type-checked rules apply to .ts files;
// .astro files get eslint-plugin-astro's rules. They need TypeScript below 6.1,
// which is one reason this kind uses TypeScript 6.
import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import astro from "eslint-plugin-astro";
import globals from "globals";
import tseslint from "typescript-eslint";

export default defineConfig(
  { ignores: ["dist/", ".astro/"] },
  js.configs.recommended,
  {
    files: ["**/*.ts"],
    extends: [tseslint.configs.strictTypeChecked],
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },
  astro.configs.recommended,
  { languageOptions: { globals: { ...globals.browser, ...globals.node } } },
);
