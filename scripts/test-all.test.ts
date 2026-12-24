import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

import { describe, expect, it } from 'vitest';

import { REGISTRY_ISOLATED_TEST_FILES } from './registryIsolatedTests.ts';
import { TEST_SUITES, selectTestSuites } from './test-all.ts';

const root = resolve(import.meta.dirname, '..');

describe('selectTestSuites', () => {
  it('runs every suite by default and only the named ones on request', () => {
    expect(selectTestSuites(null)).toBe(TEST_SUITES);
    expect(selectTestSuites('wasm,host')?.map((suite) => suite.name)).toEqual(['host', 'wasm']);
  });

  it('refuses a name that is not a suite, so a typo cannot pass by running nothing', () => {
    expect(selectTestSuites('hots')).toBeNull();
    expect(selectTestSuites('host,hots')).toBeNull();
    expect(selectTestSuites('')).toBeNull();
  });
});

describe('TEST_SUITES', () => {
  // The conformance tests once went unrun for months: no command selected them and nothing said so.
  it('leaves no tracked test file outside exactly one suite', () => {
    const files = execFileSync('git', ['ls-files', '*.test.ts', '*.test.tsx'], { cwd: root, encoding: 'utf8' })
      .split('\n')
      .filter((path) => path !== '');
    expect(files.length).toBeGreaterThan(0);
    const misplaced = files.filter((path) => TEST_SUITES.filter((suite) => suite.covers?.test(path)).length !== 1);
    expect(misplaced).toEqual([]);
  });

  it('runs each test file the shared unit run leaves out for isolation', () => {
    const isolated = TEST_SUITES.find((suite) => suite.name === 'isolated')!;
    expect(isolated.commands).toHaveLength(REGISTRY_ISOLATED_TEST_FILES.length);
    for (const [index, path] of REGISTRY_ISOLATED_TEST_FILES.entries()) {
      expect(path.endsWith(`/${isolated.commands[index]!.at(-1)}`)).toBe(true);
    }
  });

  it('names only commands the root manifest defines, and is what test:all runs', () => {
    const { scripts } = JSON.parse(readFileSync(resolve(root, 'package.json'), 'utf8')) as {
      scripts: Record<string, string>;
    };
    for (const suite of TEST_SUITES) {
      for (const [run, script] of suite.commands) {
        expect(run).toBe('run');
        expect(Object.keys(scripts), suite.name).toContain(script);
      }
    }
    expect(scripts['test:all']).toBe('tsx ./scripts/test-all.ts');
  });
});
