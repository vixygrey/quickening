// ESLint checks for mistakes the type checker allows, such as an unhandled
// promise; Prettier owns formatting. The type-checked rules need TypeScript
// below 6.1, which is one reason this kind uses TypeScript 6.
// This file runs in Node, so it alone sees Node's types.
/// <reference types="node" />
import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import svelte from "eslint-plugin-svelte";
import globals from "globals";
import tseslint from "typescript-eslint";

export default defineConfig(
  { ignores: ["build/", ".svelte-kit/"] },
  js.configs.recommended,
  tseslint.configs.strictTypeChecked,
  svelte.configs.recommended,
  {
    languageOptions: {
      globals: { ...globals.browser, ...globals.node },
      parserOptions: {
        projectService: { allowDefaultProject: ["eslint.config.js"] },
        tsconfigRootDir: import.meta.dirname,
        extraFileExtensions: [".svelte"],
      },
    },
  },
  {
    files: ["**/*.svelte", "**/*.svelte.ts"],
    languageOptions: { parserOptions: { parser: tseslint.parser } },
  },
  { files: ["**/*.js"], extends: [tseslint.configs.disableTypeChecked] },
);
