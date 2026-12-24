import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import pc from 'picocolors';

import { REGISTRY_ISOLATED_TEST_FILES } from './registryIsolatedTests.ts';

// `npm run test:all`: every test suite, for a release candidate. No single Vitest run can hold them, since
// they need different environments, isolation and built harnesses, so each suite keeps its own command and
// this runs them in turn. A red suite does not stop the rest, because a candidate needs the whole verdict.
//
//   npm run test:all                       every suite
//   npm run test:all -- --only host,wasm   the named suites
//   npm run test:all -- --list             print the suites without running them
export interface TestSuite {
  name: string;
  // npm arguments, run in order; the first failure ends this suite.
  commands: readonly (readonly string[])[];
  // Matches the repository-relative test files this suite runs. A browser suite runs scenes, not test files.
  covers: RegExp | null;
}

const WORKSPACE_TEST_PATH = /^packages\/([^/]+)\/(.+)$/u;

export const TEST_SUITES: readonly TestSuite[] = [
  {
    name: 'unit',
    commands: [['run', 'test']],
    covers: /^packages\/(?!host-|tool-|[^/]+-wasm\/)[^/]+\/(?:src|docs\/cookbook)\//u,
  },
  {
    name: 'isolated',
    commands: REGISTRY_ISOLATED_TEST_FILES.map((path) => {
      const [, name, file] = WORKSPACE_TEST_PATH.exec(path)!;
      return ['run', 'test', `--workspace=packages/${name}`, '--', file!];
    }),
    covers: null,
  },
  { name: 'host', commands: [['run', 'test:host']], covers: /^packages\/host-/u },
  { name: 'host-probe', commands: [['run', 'test:host-probe']], covers: /^tools\/host-probe\/src\//u },
  { name: 'tools', commands: [['run', 'test:tools']], covers: /^packages\/tool-/u },
  // Needs the crates built first: `npm run build:wasm`.
  { name: 'wasm', commands: [['run', 'test:wasm']], covers: /^packages\/[^/]+-wasm\//u },
  { name: 'conformance', commands: [['run', 'test:conformance']], covers: /^conformance\//u },
  { name: 'scripts', commands: [['run', 'test:scripts']], covers: /^scripts\//u },
  {
    name: 'functional',
    commands: [
      ['run', 'build:functional'],
      ['run', 'test:functional:smoke'],
      ['run', 'test:functional:parity'],
    ],
    covers: null,
  },
  {
    name: 'examples',
    commands: [
      ['run', 'build:examples'],
      ['run', 'test:examples:smoke'],
      // As the nightly runs it: an example's first draw waits for a browser frame, which a loaded machine
      // can deliver after the page is read.
      ['run', 'test:examples:parity', '--', '--parallel', '1', '--retries', '2'],
    ],
    covers: null,
  },
];

// Returns null when a requested name is not a suite, so a typo cannot select nothing and pass.
export function selectTestSuites(only: string | null): readonly TestSuite[] | null {
  if (only === null) return TEST_SUITES;
  const names = only.split(',').filter((name) => name !== '');
  const selected = TEST_SUITES.filter((suite) => names.includes(suite.name));
  return names.length > 0 && selected.length === new Set(names).size ? selected : null;
}

function main(): void {
  const args = process.argv.slice(2);
  const onlyIndex = args.indexOf('--only');
  const list = args.includes('--list');
  const only = onlyIndex === -1 ? null : (args[onlyIndex + 1] ?? '');
  const unknown = args.find((arg, index) => arg !== '--list' && arg !== '--only' && index !== onlyIndex + 1);
  const suites = selectTestSuites(only);
  if (suites === null || unknown !== undefined || (onlyIndex === -1 && args.some((arg) => arg !== '--list'))) {
    console.error(`usage: npm run test:all [-- --list | --only <suite>[,<suite>]]`);
    console.error(`suites: ${TEST_SUITES.map((suite) => suite.name).join(', ')}`);
    process.exit(2);
  }
  if (list) {
    for (const suite of suites) console.log(`${suite.name}: ${suite.commands.map(formatCommand).join(' && ')}`);
    return;
  }

  const verdicts = suites.map((suite) => ({ name: suite.name, failed: runSuite(suite) }));
  console.log('');
  for (const { name, failed } of verdicts) {
    console.log(failed === null ? `${pc.green('✓')} ${name}` : `${pc.red('✗')} ${name}: ${failed}`);
  }
  if (verdicts.some(({ failed }) => failed !== null)) process.exitCode = 1;
}

function runSuite(suite: Readonly<TestSuite>): string | null {
  for (const command of suite.commands) {
    console.log(`\n${pc.bold(`▶ ${suite.name}`)}: ${formatCommand(command)}`);
    const { status } = spawnSync('npm', command, { cwd: root, stdio: 'inherit' });
    if (status !== 0) return `${formatCommand(command)} exited ${status ?? 'on a signal'}`;
  }
  return null;
}

function formatCommand(command: readonly string[]): string {
  return `npm ${command.join(' ')}`;
}

const root = resolve(import.meta.dirname, '..');

if (resolve(process.argv[1] ?? '') === resolve(fileURLToPath(import.meta.url))) main();
