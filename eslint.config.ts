import js from "@eslint/js";
import type { Linter } from "eslint";
import prettier from "eslint-config-prettier";
import solid from "eslint-plugin-solid/configs/typescript";
import tseslint from "typescript-eslint";

export default tseslint.config(
  js.configs.recommended,
  ...tseslint.configs.recommended,
  solid,
  prettier,
  {
    ignores: ["**/dist/**", "**/target/**", "**/node_modules/**"],
  }
) satisfies Linter.Config[];
