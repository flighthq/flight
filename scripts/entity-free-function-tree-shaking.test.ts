import { Buffer } from 'node:buffer';

import { build } from 'esbuild';
import { describe, expect, it } from 'vitest';

describe('Entity free-function tree shaking', () => {
  it('keeps allocateEntity within its runtime-only bundle budget', async () => {
    const result = await build({
      bundle: true,
      format: 'esm',
      minify: true,
      platform: 'browser',
      stdin: {
        contents: 'export { allocateEntity } from "@flighthq/entity";',
        loader: 'ts',
        resolveDir: process.cwd(),
        sourcefile: 'entity-free-function-entry.ts',
      },
      treeShaking: true,
      tsconfig: 'tsconfig.json',
      write: false,
    });
    const output = result.outputFiles[0]?.text;
    expect(output).toBeDefined();

    const bundled = output!;
    // The runtime is one directly assigned symbol property: no private store and no hidden slot.
    expect(Buffer.byteLength(bundled)).toBeLessThanOrEqual(110);
    expect(bundled).not.toContain('WeakMap');
    expect(bundled.match(/Symbol\.for/g)).toHaveLength(1);
    expect(bundled).not.toContain('defineProperty');
    expect(bundled).not.toMatch(/\bclass\b/);
    expect(bundled).not.toContain('EntityRuntimePrivate');
    expect(bundled).not.toContain('binding');
    expect(bundled).not.toContain('more than one OOP wrapper');
    expect(bundled).not.toContain('uid');
  });
});
