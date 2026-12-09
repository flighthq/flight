import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

// The script is plain bash so every Rust CI job can run it without Node; these cases drive it the way
// a job does, over a captured `cargo test --no-fail-fast` log.

describe('cargo-test-summary.sh', () => {
  it('ends on the failures when they ran early in a long no-fail-fast log', () => {
    const log = [
      'running 3 tests',
      'test alpha::passes ... ok',
      'test alpha::breaks ... FAILED',
      'test alpha::also_passes ... ok',
      '',
      'failures:',
      '',
      '---- alpha::breaks stdout ----',
      '',
      "thread 'alpha::breaks' panicked at crates/a/tests/a.rs:10:5:",
      'assertion `left == right` failed',
      '  left: 1',
      ' right: 2',
      '',
      'failures:',
      '    alpha::breaks',
      '',
      'test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out',
      '',
      'error: test failed, to rerun pass `-p flight-a --test tests`',
      ...passingTarget(400),
      'error: 1 target failed:',
      '    `-p flight-a --test tests`',
    ].join('\n');
    const summary = summarize(log);
    expect(summary).not.toContain('beta::case');
    expect(summary).toContain("thread 'alpha::breaks' panicked at crates/a/tests/a.rs:10:5:");
    expect(summary).toContain('  left: 1');
    expect(summary).toContain('  test alpha::breaks ... FAILED');
    expect(summary).toContain('error: test failed, to rerun pass `-p flight-a --test tests`');
    expect(summary.trimEnd().split('\n').slice(-2)).toEqual([
      'error: 1 target failed:',
      '    `-p flight-a --test tests`',
    ]);
  });

  it('reports a compile error with the lines that locate it', () => {
    const log = [
      ...passingTarget(50),
      '   Compiling flight-b v0.6.0',
      "error[E0463]: can't find crate for `flight_sdk`",
      ' --> crates/flight-b/src/lib.rs:1:5',
      '  |',
      '1 | use flight_sdk;',
      "  |     ^^^^^^^^^^ can't find crate",
      'error: could not compile `flight-b` (lib) due to 1 previous error',
    ].join('\n');
    const summary = summarize(log);
    expect(summary).toContain('Compile errors:');
    expect(summary).toContain("error[E0463]: can't find crate for `flight_sdk`");
    expect(summary).toContain(' --> crates/flight-b/src/lib.rs:1:5');
    expect(summary).not.toContain('beta::case');
  });

  it('caps one test output and says how much it left out', () => {
    const log = [
      '---- gamma::floods stdout ----',
      ...Array.from({ length: 30 }, (_, i) => `noise ${i}`),
      '',
      'failures:',
      'test gamma::floods ... FAILED',
    ].join('\n');
    const summary = summarize(log, { CARGO_TEST_SUMMARY_BLOCK_LINES: '5' });
    expect(summary).toContain('noise 4');
    expect(summary).not.toContain('noise 5');
    expect(summary).toContain('... 26 more line(s) of output from this test above');
  });

  it('matches failure lines through colour codes', () => {
    const summary = summarize('test delta::colour ... \u001b[31mFAILED\u001b[0m\n');
    expect(summary).toContain('  test delta::colour ... FAILED');
  });

  it('says so when the log holds no failure', () => {
    expect(summarize(passingTarget(20).join('\n'))).toBe(
      '==== cargo test summary: no failed test, compile error or failed target found in the log ====\n',
    );
  });
});

afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { force: true, recursive: true });
});

function passingTarget(count: number): string[] {
  return [
    `running ${count} tests`,
    ...Array.from({ length: count }, (_, i) => `test beta::case_${i} ... ok`),
    '',
    `test result: ok. ${count} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`,
  ];
}

function summarize(log: string, env: Record<string, string> = {}): string {
  const dir = mkdtempSync(join(tmpdir(), 'cargo-test-summary-'));
  dirs.push(dir);
  const path = join(dir, 'cargo-test.log');
  writeFileSync(path, log);
  return execFileSync('bash', [SCRIPT, path], { encoding: 'utf8', env: { ...process.env, ...env } });
}

const SCRIPT = join(import.meta.dirname, 'cargo-test-summary.sh');
const dirs: string[] = [];
