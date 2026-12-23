import { execFileSync, spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { afterEach, beforeEach, describe, expect, it } from 'vitest';

import {
  getReleaseValidationPlan,
  getReleaseValidationProblem,
  getReleaseValidationResult,
  getReleaseValidationStartCommand,
  RELEASE_VALIDATION_CONTEXT,
  RELEASE_VALIDATION_RECORDER,
} from './release-validation.ts';
import type { CommitStatusLike, ReleaseValidationResult } from './release-validation.ts';

const sha = 'a'.repeat(40);
const run = 'https://github.com/o/r/actions/runs/1';

function status(state: string, overrides: Partial<CommitStatusLike> = {}): CommitStatusLike {
  return {
    context: RELEASE_VALIDATION_CONTEXT,
    creator: { login: RELEASE_VALIDATION_RECORDER },
    state,
    target_url: run,
    ...overrides,
  };
}

describe('getReleaseValidationPlan', () => {
  const missing: ReleaseValidationResult = { state: 'missing', url: null };
  // The head the nightly run started on: `main`, which has moved on since the candidate was published.
  const other = 'd'.repeat(40);

  it('validates the release candidate nightly when it has no result', () => {
    expect(
      getReleaseValidationPlan({
        candidateSha: sha,
        dispatchedSha: other,
        event: 'schedule',
        requestedSha: null,
        result: missing,
      }),
    ).toEqual(expect.objectContaining({ run: true, sha }));
  });

  it('skips the nightly run when the release candidate already passed or failed', () => {
    for (const state of ['success', 'failure'] as const) {
      const plan = getReleaseValidationPlan({
        candidateSha: sha,
        dispatchedSha: other,
        event: 'schedule',
        requestedSha: null,
        result: { state, url: run },
      });
      expect(plan.run).toBe(false);
      expect(plan.reason).toContain(state);
    }
  });

  it('validates the published candidate, not the head the nightly run started on', () => {
    const plan = getReleaseValidationPlan({
      candidateSha: sha,
      dispatchedSha: other,
      event: 'schedule',
      requestedSha: null,
      result: missing,
    });
    expect(plan.sha).toBe(sha);
  });

  it('skips the nightly run when nothing is published as next', () => {
    expect(
      getReleaseValidationPlan({
        candidateSha: null,
        dispatchedSha: other,
        event: 'schedule',
        requestedSha: null,
        result: missing,
      }),
    ).toEqual({ reason: 'nothing is published as next yet', run: false, sha: '' });
  });

  it('validates the release candidate again when its run was interrupted', () => {
    for (const state of ['pending', 'error'] as const) {
      expect(
        getReleaseValidationPlan({
          candidateSha: sha,
          dispatchedSha: other,
          event: 'schedule',
          requestedSha: null,
          result: { state, url: run },
        }).run,
      ).toBe(true);
    }
  });

  it('validates the commit a manual run names, even one that already has a result', () => {
    const named = 'b'.repeat(40);
    expect(
      getReleaseValidationPlan({
        candidateSha: null,
        dispatchedSha: sha,
        event: 'workflow_dispatch',
        requestedSha: named,
        result: { state: 'success', url: run },
      }),
    ).toEqual(expect.objectContaining({ run: true, sha: named }));
  });

  it('validates the commit a manual run started on when it names none', () => {
    expect(
      getReleaseValidationPlan({
        candidateSha: null,
        dispatchedSha: sha,
        event: 'workflow_dispatch',
        requestedSha: null,
        result: missing,
      }).sha,
    ).toBe(sha);
  });

  it('refuses every other event, so it never runs per push or pull request', () => {
    for (const event of ['push', 'pull_request']) {
      expect(() =>
        getReleaseValidationPlan({ candidateSha: sha, dispatchedSha: sha, event, requestedSha: null, result: missing }),
      ).toThrow(/never on/);
    }
  });
});

describe('getReleaseValidationProblem', () => {
  it('accepts a green run', () => {
    expect(getReleaseValidationProblem(sha, { state: 'success', url: run })).toBeNull();
  });

  it('refuses a missing, pending, failed or errored run and says how to start one for the exact commit', () => {
    for (const state of ['missing', 'pending', 'failure', 'error'] as const) {
      const problem = getReleaseValidationProblem(sha, { state, url: state === 'missing' ? null : run });
      expect(problem).toContain(sha);
      expect(problem).toContain(getReleaseValidationStartCommand(sha));
    }
    expect(getReleaseValidationProblem(sha, { state: 'missing', url: null })).toContain(
      'has no release validation run',
    );
    expect(getReleaseValidationProblem(sha, { state: 'failure', url: run })).toContain(`failed for ${sha} (${run})`);
  });
});

describe('getReleaseValidationResult', () => {
  it('reports missing when the commit has no release validation status', () => {
    expect(getReleaseValidationResult([])).toEqual({ state: 'missing', url: null });
    expect(getReleaseValidationResult([status('success', { context: 'CI' })]).state).toBe('missing');
  });

  it('reads the newest status the workflow recorded', () => {
    expect(getReleaseValidationResult([status('failure'), status('success')])).toEqual({ state: 'failure', url: run });
    expect(getReleaseValidationResult([status('success'), status('pending')]).state).toBe('success');
  });

  it('ignores a status any other account posted under the same context', () => {
    expect(getReleaseValidationResult([status('success', { creator: { login: 'someone' } })]).state).toBe('missing');
    expect(getReleaseValidationResult([status('success', { creator: null }), status('failure')]).state).toBe('failure');
  });
});

describe('getReleaseValidationStartCommand', () => {
  it('dispatches the workflow for the named commit', () => {
    expect(getReleaseValidationStartCommand(sha)).toBe(
      `gh workflow run release-validation.yml --ref develop -f commit=${sha}`,
    );
  });
});

// The CLI the workflows run, end to end against a stub gh that answers for exactly one commit and logs
// every request, inside a scratch repository so a manual run's commit resolves through real git.
describe('release-validation.ts', () => {
  const script = join(import.meta.dirname, 'release-validation.ts');
  let dir: string;
  let head: string;
  let parent: string;
  let main: string;

  beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), 'release-validation-'));
    const git = (...args: string[]): string =>
      execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...args], {
        cwd: dir,
        encoding: 'utf8',
      }).trim();
    git('init', '-q');
    git('commit', '-q', '--allow-empty', '-m', 'one');
    git('commit', '-q', '--allow-empty', '-m', 'two');
    head = git('rev-parse', 'HEAD');
    parent = git('rev-parse', 'HEAD~1');
    // `main` moves on after the promotion that published `head` as next.
    git('commit', '-q', '--allow-empty', '-m', 'three');
    main = git('rev-parse', 'HEAD');
    writeFileSync(
      join(dir, 'npm'),
      ['#!/usr/bin/env bash', 'echo "npm $*" >> "$STUB_LOG"', 'printf "%s\\n" "$STUB_NEXT"'].join('\n'),
    );
    chmodSync(join(dir, 'npm'), 0o755);
    writeFileSync(
      join(dir, 'gh'),
      [
        '#!/usr/bin/env bash',
        'echo "$*" >> "$STUB_LOG"',
        'if [ "$2" = --method ]; then exit 0; fi',
        'if [[ "$3" == "repos/o/r/commits/${STUB_SHA}/statuses?per_page=100" ]]; then printf "%s\\n" "$STUB_STATUSES"; fi',
      ].join('\n'),
    );
    chmodSync(join(dir, 'gh'), 0o755);
  });

  afterEach(() => {
    rmSync(dir, { force: true, recursive: true });
  });

  function cli(args: string[], env: Record<string, string>): { output: string; requests: string[]; status: number } {
    const log = join(dir, 'requests.log');
    writeFileSync(log, '');
    const result = spawnSync(process.execPath, ['--experimental-strip-types', '--no-warnings', script, ...args], {
      cwd: dir,
      encoding: 'utf8',
      env: {
        GITHUB_OUTPUT: join(dir, 'output'),
        GITHUB_REPOSITORY: 'o/r',
        GITHUB_RUN_ID: '7',
        GITHUB_SERVER_URL: 'https://github.com',
        PATH: `${dir}:${process.env.PATH}`,
        STUB_LOG: log,
        STUB_NEXT: `0.8.0-next.2.${head.slice(0, 7)}`,
        STUB_SHA: head,
        STUB_STATUSES: '',
        ...env,
      },
    });
    return {
      output: `${result.stdout}${result.stderr}`,
      requests: readFileSync(log, 'utf8').split('\n').filter(Boolean),
      status: result.status ?? -1,
    };
  }

  const green = JSON.stringify(status('success'));
  const red = JSON.stringify(status('failure'));

  it('require passes only for the exact commit with a green run', () => {
    expect(cli(['require', head], { STUB_STATUSES: green }).status).toBe(0);
    const other = cli(['require', parent], { STUB_STATUSES: green });
    expect(other.status).toBe(1);
    expect(other.output).toContain(`commit ${parent} has no release validation run`);
    expect(other.requests[0]).toContain(`repos/o/r/commits/${parent}/statuses`);
  });

  it('require refuses a failed run and an abbreviated commit', () => {
    const failed = cli(['require', head], { STUB_STATUSES: red });
    expect(failed.status).toBe(1);
    expect(failed.output).toContain(`release validation failed for ${head}`);
    expect(cli(['require', head.slice(0, 12)], { STUB_STATUSES: green }).status).toBe(1);
  });

  it('plan validates the commit next was published from after main moved on', () => {
    const nightly = cli(['plan'], { GITHUB_EVENT_NAME: 'schedule', GITHUB_SHA: main });
    expect(nightly.status).toBe(0);
    expect(nightly.requests[0]).toBe('npm view @flighthq/sdk dist-tags.next');
    expect(nightly.requests[1]).toContain(`repos/o/r/commits/${head}/statuses`);
    expect(readFileSync(join(dir, 'output'), 'utf8')).toBe(`sha=${head}\nrun=true\n`);
  });

  it('plan refuses a next version whose sha and commit count do not name one commit', () => {
    for (const next of [
      `0.8.0-next.3.${head.slice(0, 7)}`,
      '0.8.0-next.2.fffffff',
      '0.8.0',
      `0.8.0-edge.2.${head.slice(0, 7)}`,
    ]) {
      const refused = cli(['plan'], { GITHUB_EVENT_NAME: 'schedule', GITHUB_SHA: main, STUB_NEXT: next });
      expect(refused.status, next).toBe(1);
      expect(refused.output, next).toContain('@flighthq/sdk@next');
    }
  });

  it('plan skips the nightly run when nothing is published as next', () => {
    const none = cli(['plan'], { GITHUB_EVENT_NAME: 'schedule', GITHUB_SHA: main, STUB_NEXT: '' });
    expect(none.status).toBe(0);
    expect(readFileSync(join(dir, 'output'), 'utf8')).toBe('sha=\nrun=false\n');
  });

  it('plan skips a nightly run on a commit that already has a result and runs one that has none', () => {
    const skipped = cli(['plan'], { GITHUB_EVENT_NAME: 'schedule', GITHUB_SHA: main, STUB_STATUSES: red });
    expect(skipped.status).toBe(0);
    expect(readFileSync(join(dir, 'output'), 'utf8')).toBe(`sha=${head}\nrun=false\n`);
    rmSync(join(dir, 'output'));
    cli(['plan'], { GITHUB_EVENT_NAME: 'schedule', GITHUB_SHA: main, STUB_STATUSES: '' });
    expect(readFileSync(join(dir, 'output'), 'utf8')).toBe(`sha=${head}\nrun=true\n`);
  });

  it('plan resolves the commit a manual run names to its full SHA without reading its result', () => {
    const named = cli(['plan'], {
      GITHUB_EVENT_NAME: 'workflow_dispatch',
      GITHUB_SHA: head,
      RELEASE_VALIDATION_COMMIT: parent.slice(0, 10),
    });
    expect(named.status).toBe(0);
    expect(named.requests).toEqual([]);
    expect(readFileSync(join(dir, 'output'), 'utf8')).toBe(`sha=${parent}\nrun=true\n`);
  });

  it('plan refuses a manual run naming a commit the repository does not have, or not a SHA', () => {
    for (const commit of ['f'.repeat(40), 'develop; rm -rf /']) {
      const refused = cli(['plan'], {
        GITHUB_EVENT_NAME: 'workflow_dispatch',
        GITHUB_SHA: head,
        RELEASE_VALIDATION_COMMIT: commit,
      });
      expect(refused.status).toBe(1);
    }
  });

  it('plan refuses a push or pull request event', () => {
    expect(cli(['plan'], { GITHUB_EVENT_NAME: 'push', GITHUB_SHA: head }).status).not.toBe(0);
  });

  it('record posts the state on the exact commit with a link to the run', () => {
    const recorded = cli(['record', head, 'success'], {});
    expect(recorded.status).toBe(0);
    expect(recorded.requests).toHaveLength(1);
    expect(recorded.requests[0]).toContain(`--method POST repos/o/r/statuses/${head}`);
    expect(recorded.requests[0]).toContain(`context=${RELEASE_VALIDATION_CONTEXT}`);
    expect(recorded.requests[0]).toContain('state=success');
    expect(recorded.requests[0]).toContain('target_url=https://github.com/o/r/actions/runs/7');
    expect(cli(['record', head, 'skipped'], {}).status).toBe(1);
  });
});
