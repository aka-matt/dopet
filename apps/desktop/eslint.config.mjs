import tsParser from '@typescript-eslint/parser';

/**
 * ESLint v9 flat config for the desktop app.
 *
 * Kept intentionally minimal in v0.0.1 — adding more plugins would mean
 * dragging in additional dev deps without a real consumer need. The
 * @typescript-eslint/parser gives us proper TS syntax support; deeper
 * semantic rules are covered by `tsc --noEmit`.
 */

export default [
  {
    ignores: ['dist/**', 'node_modules/**', 'src-tauri/**', 'coverage/**'],
  },
  {
    files: ['**/*.{ts,tsx,mts,cts}'],
    languageOptions: {
      parser: tsParser,
      parserOptions: {
        ecmaVersion: 2022,
        sourceType: 'module',
        ecmaFeatures: { jsx: true },
      },
      globals: {
        window: 'readonly',
        document: 'readonly',
        console: 'readonly',
        navigator: 'readonly',
        HTMLElement: 'readonly',
        HTMLDivElement: 'readonly',
        HTMLSpanElement: 'readonly',
        Event: 'readonly',
        MouseEvent: 'readonly',
        URL: 'readonly',
        process: 'readonly',
      },
    },
    rules: {
      'no-undef': 'off', // TypeScript already enforces this strictly.
      'no-unused-vars': 'off',
      'no-console': ['warn', { allow: ['warn', 'error'] }],
      'no-empty': ['error', { allowEmptyCatch: true }],
    },
  },
  {
    files: ['vite.config.ts', 'vitest.setup.ts'],
    languageOptions: {
      globals: {
        process: 'readonly',
        __dirname: 'readonly',
        __filename: 'readonly',
      },
    },
  },
];
