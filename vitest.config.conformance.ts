import { defineConfig, mergeConfig } from 'vitest/config';

import baseConfig from './vitest.config.base.ts';

export default mergeConfig(
  baseConfig,
  defineConfig({
    test: {
      environment: 'jsdom',
      hookTimeout: 60_000,
      testTimeout: 30_000,
      passWithNoTests: false,
      include: ['conformance/**/*.test.ts'],
      exclude: ['**/.claude/**', '**/node_modules/**'],
    },
  }),
);
