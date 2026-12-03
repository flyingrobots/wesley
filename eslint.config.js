import js from '@eslint/js';
import eslintConfigPrettier from 'eslint-config-prettier/flat';
import globals from 'globals';
import promise from 'eslint-plugin-promise';

export default [
  // Global ignores
  {
    ignores: [
      'node_modules/**',
      'out/**',
      'dist/**',
      'target/**',
      'coverage/**',
      '.githooks/**',
      '.obsidian/**',
      'test/fixtures/examples/out/**',
      'test/fixtures/blade/out/**',
      'test/browser/**',
      'test/contracts/**',
      'test/hosts/**',
      'tests/generated/**',
      'site/jim-web.js'
    ]
  },

  // Base config for all JS/MJS files
  js.configs.recommended,
  promise.configs['flat/recommended'],
  {
    languageOptions: {
      ecmaVersion: 2022,
      sourceType: 'module',
      globals: {
        ...globals.node,
        ...globals.es2022
      }
    },
    rules: {
      // Promise plugin rules for proper async handling
      'promise/catch-or-return': 'error',
      'promise/no-return-wrap': 'error',
      'promise/param-names': 'error',
      'promise/always-return': 'error',

      // Async/await rules
      'no-async-promise-executor': 'error',
      'no-await-in-loop': 'off',
      'no-return-await': 'error',
      'prefer-promise-reject-errors': 'error',

      // ESM-specific rules
      'no-undef': 'error',
      'no-unused-vars': [
        'error',
        {
          argsIgnorePattern: '^_',
          varsIgnorePattern: '^_',
          caughtErrorsIgnorePattern: '^_'
        }
      ],

      // General best practices for JavaScript
      'no-console': 'off',
      semi: ['error', 'always'],
      quotes: ['error', 'single', { avoidEscape: true }],
      'comma-dangle': ['error', 'never'],
      indent: ['error', 2],
      'no-trailing-spaces': 'error',
      'eol-last': 'error',

      // Modern JavaScript features
      'prefer-const': 'error',
      'prefer-arrow-callback': 'error',
      'no-var': 'error',
      'object-shorthand': 'error'
    }
  },

  // Browser scripts for the GitHub Pages hero site
  {
    files: ['site/**/*.js'],
    languageOptions: {
      globals: {
        ...globals.browser,
        ...globals.es2022,
        gsap: 'readonly'
      }
    }
  },

  // Test files: relax rules that conflict with test patterns
  {
    files: ['**/test/**', '**/*.test.mjs', '**/*.test.js', '**/*.spec.mjs', '**/*.spec.js'],
    rules: {
      'no-unused-vars': [
        'error',
        {
          argsIgnorePattern: '^_',
          varsIgnorePattern: '^_',
          caughtErrorsIgnorePattern: '^_'
        }
      ],
      // Test stubs often implement interfaces without using await
      'require-await': 'off',
      // Tests may use empty catch blocks for error-path testing
      'no-empty': 'off',
      'promise/catch-or-return': 'off',
      'promise/always-return': 'off'
    }
  },

  // Prettier owns stylistic formatting. Keep this last so ESLint does not
  // re-litigate indentation or other formatter-owned layout choices.
  eslintConfigPrettier
];
