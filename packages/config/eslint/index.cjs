/**
 * Shared ESLint flat config preset for dopet packages.
 *
 * Kept minimal in v0.0.1 to avoid pulling in heavy plugin stacks.
 * Apps that want stricter rules can extend this further.
 *
 * Note: ESLint v9 only supports flat config files. We export a plain
 * JS array so consumers can spread it into their own `eslint.config.*`.
 */
module.exports = [
  {
    ignores: ['dist/**', 'build/**', 'node_modules/**', '**/gen/**'],
  },
  {
    files: ['**/*.{ts,tsx}'],
    rules: {
      'no-console': ['warn', { allow: ['warn', 'error'] }],
    },
  },
];
