// ESLint checks the site's JavaScript for mistakes; Prettier owns formatting, and
// TypeScript checks types through the JSDoc comments.
import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import globals from "globals";

export default defineConfig(
  js.configs.recommended,
  { files: ["site/**/*.js"], languageOptions: { globals: globals.browser } },
  { files: ["eslint.config.js"], languageOptions: { globals: globals.node } },
);
