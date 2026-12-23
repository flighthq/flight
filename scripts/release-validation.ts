// Release validation is the third CI tier: it checks what a consumer downloads or builds on — the C SDK
// archive on every platform and the Haxe bindings over the whole C surface — and a tagged release
// requires it to have passed on the tagged commit. The workflow (release-validation.yml) records each
// result as a commit status on the commit it validated, because a manual run validates a commit it was
// not dispatched on, so the run's own head commit cannot identify it. Everything that asks whether a
// commit passed — `npm run release:cut`, the Release workflow and the nightly run's deduplication — reads
// that one status through this module.
//
// Usage (the workflows run it with `node --experimental-strip-types`, so it needs no `npm ci`):
//   release-validation.ts plan                     resolve the commit to validate and whether to run
//                                                  (nightly: the commit `next` was published from)
//   release-validation.ts record <sha> <state>     record pending, success, failure or error on <sha>
//   release-validation.ts require <sha>            exit non-zero unless <sha> has a green run

import { execFileSync } from 'node:child_process';
import { appendFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { parseSnapshotVersion } from './edge-version.ts';

export type ReleaseValidationState = 'error' | 'failure' | 'missing' | 'pending' | 'success';

export interface ReleaseValidationResult {
  state: ReleaseValidationState;
  // The run that recorded the state, when one did.
  url: string | null;
}

// The fields of a GitHub commit status this module reads.
export interface CommitStatusLike {
  context: string;
  creator?: { login: string } | null;
  state: string;
  target_url?: string | null;
}

export interface ReleaseValidationPlan {
  reason: string;
  run: boolean;
  sha: string;
}

export interface ReleaseValidationPlanInput {
  // The release candidate: the commit Promote · next published as `next`, read from the version the
  // `next` dist-tag names rather than from `main`, which may have moved on since. Null when nothing is
  // published as `next`. Read only for a scheduled run.
  candidateSha: string | null;
  // The commit the run was started on (the head of the branch a manual run was started from).
  dispatchedSha: string;
  event: string;
  // The commit a manual run names, already resolved to a full SHA; null when it names none.
  requestedSha: string | null;
  // What the release candidate already has; read only for a scheduled run.
  result: Readonly<ReleaseValidationResult>;
}

// The package whose `next` dist-tag records the commit Promote · next published. The whole graph shares one
// version, and publish-npm-next.yml accepts a publish by that tag, so it names the release candidate.
export const RELEASE_CANDIDATE_PACKAGE = '@flighthq/sdk';

export const RELEASE_VALIDATION_CONTEXT = 'Release validation';
export const RELEASE_VALIDATION_WORKFLOW = 'release-validation.yml';

// Only a status the workflow itself recorded counts; any token with status access could post the context.
export const RELEASE_VALIDATION_RECORDER = 'github-actions[bot]';

// Decides what a run of the workflow does. A scheduled run validates the release candidate once: a commit
// that already passed or failed is skipped, while one whose run was interrupted (pending without a final
// state, or error) is validated again. A manual run always validates the commit it names, or the commit it
// was started on. Nothing else starts the workflow: it never runs per push or per pull request.
export function getReleaseValidationPlan(input: Readonly<ReleaseValidationPlanInput>): ReleaseValidationPlan {
  if (input.event === 'workflow_dispatch') {
    const sha = input.requestedSha ?? input.dispatchedSha;
    return { reason: `manual run for ${sha}`, run: true, sha };
  }
  if (input.event !== 'schedule') {
    throw new Error(`release validation runs nightly or by hand, never on ${input.event}`);
  }
  const sha = input.candidateSha;
  if (sha === null) return { reason: 'nothing is published as next yet', run: false, sha: '' };
  if (input.result.state === 'success' || input.result.state === 'failure') {
    return {
      reason: `the release candidate ${sha} already has a ${input.result.state} result (${input.result.url ?? 'no run link'})`,
      run: false,
      sha,
    };
  }
  return { reason: `the release candidate ${sha} has no final result (${input.result.state})`, run: true, sha };
}

// Why a release may not be cut or published from `sha`, or null when its release validation is green.
export function getReleaseValidationProblem(sha: string, result: Readonly<ReleaseValidationResult>): string | null {
  const start = `Start one with \`${getReleaseValidationStartCommand(sha)}\` (or Actions → Release validation → Run workflow, commit ${sha}), and release once it is green.`;
  const run = result.url === null ? '' : ` (${result.url})`;
  switch (result.state) {
    case 'success':
      return null;
    case 'missing':
      return `commit ${sha} has no release validation run. ${start}`;
    case 'pending':
      return `release validation for ${sha} has not finished${run}: wait for it, or if it was interrupted start a new run. ${start}`;
    case 'failure':
      return `release validation failed for ${sha}${run}: the shipped artifacts do not build or check on this commit. Fix them and release a later commit, or if the failure was not the commit's, run it again. ${start}`;
    case 'error':
      return `release validation for ${sha} did not complete${run}. ${start}`;
  }
}

// The latest release validation state recorded on a commit. `statuses` is newest first, as GitHub lists
// them; only the newest status the workflow recorded counts, so a later failure overrides an earlier pass.
export function getReleaseValidationResult(statuses: readonly Readonly<CommitStatusLike>[]): ReleaseValidationResult {
  const latest = statuses.find(
    (status) => status.context === RELEASE_VALIDATION_CONTEXT && status.creator?.login === RELEASE_VALIDATION_RECORDER,
  );
  if (latest === undefined) return { state: 'missing', url: null };
  const state = latest.state;
  if (state !== 'error' && state !== 'failure' && state !== 'pending' && state !== 'success') {
    return { state: 'error', url: latest.target_url ?? null };
  }
  return { state, url: latest.target_url ?? null };
}

export function getReleaseValidationStartCommand(sha: string): string {
  return `gh workflow run ${RELEASE_VALIDATION_WORKFLOW} --ref develop -f commit=${sha}`;
}

// Reads a commit's release validation from GitHub with the gh CLI. `repository` is owner/name; the gh
// placeholder resolves it from the checkout's remote. Throws when GitHub cannot be read.
export function readReleaseValidationResult(
  sha: string,
  repository = process.env.GITHUB_REPOSITORY ?? '{owner}/{repo}',
): ReleaseValidationResult {
  const output = execFileSync(
    'gh',
    ['api', '--paginate', `repos/${repository}/commits/${sha}/statuses?per_page=100`, '--jq', '.[] | @json'],
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] },
  );
  const statuses = output
    .split('\n')
    .filter((line) => line.trim() !== '')
    .map((line) => JSON.parse(line) as CommitStatusLike);
  return getReleaseValidationResult(statuses);
}

function main(argv: readonly string[]): void {
  const [command, ...args] = argv;
  switch (command) {
    case 'plan':
      return plan();
    case 'record':
      return record(args[0], args[1]);
    case 'require':
      return requireGreen(args[0]);
    default:
      fail('usage: release-validation.ts plan | record <sha> <state> | require <sha>');
  }
}

function fail(message: string): never {
  console.error(`::error::${message}`);
  process.exit(1);
}

function git(...args: readonly string[]): string {
  return execFileSync('git', args, { encoding: 'utf8' }).trim();
}

function plan(): void {
  const event = process.env.GITHUB_EVENT_NAME ?? '';
  const dispatchedSha = process.env.GITHUB_SHA ?? '';
  const requested = (process.env.RELEASE_VALIDATION_COMMIT ?? '').trim();
  if (!/^[0-9a-f]{40}$/.test(dispatchedSha)) fail(`GITHUB_SHA "${dispatchedSha}" is not a commit`);
  let requestedSha: string | null = null;
  if (requested !== '') {
    if (!/^[0-9a-fA-F]{4,40}$/.test(requested)) fail(`commit "${requested}" is not a commit SHA`);
    try {
      requestedSha = git('rev-parse', '--verify', '--quiet', `${requested}^{commit}`);
    } catch {
      fail(`commit ${requested} is not in this repository's branches or tags as fetched`);
    }
  }
  // Only a scheduled run reads the release candidate and its earlier result.
  const candidateSha = event === 'schedule' ? readReleaseCandidate() : null;
  const result: ReleaseValidationResult =
    candidateSha === null ? { state: 'missing', url: null } : readReleaseValidationResult(candidateSha);
  const decision = getReleaseValidationPlan({ candidateSha, dispatchedSha, event, requestedSha, result });
  console.log(`${decision.run ? 'Validating' : 'Skipping'}: ${decision.reason}`);
  const output = process.env.GITHUB_OUTPUT;
  if (output !== undefined) appendFileSync(output, `sha=${decision.sha}\nrun=${decision.run}\n`);
}

// The full SHA of the commit the `next` dist-tag was published from, or null when nothing is. The version
// names a short sha and the commit count (scripts/edge-version.ts); the count must match too, so a short
// sha that resolves to some other commit is refused rather than validated.
function readReleaseCandidate(): string | null {
  const version = execFileSync('npm', ['view', RELEASE_CANDIDATE_PACKAGE, 'dist-tags.next'], {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
  }).trim();
  if (version === '') return null;
  const snapshot = parseSnapshotVersion(version);
  if (snapshot === null || snapshot.channel !== 'next') {
    fail(`${RELEASE_CANDIDATE_PACKAGE}@next is ${version}, which is not a next snapshot version`);
  }
  let sha = '';
  try {
    sha = git('rev-parse', '--verify', '--quiet', `${snapshot.sha}^{commit}`);
  } catch {
    fail(
      `${RELEASE_CANDIDATE_PACKAGE}@next ${version} names commit ${snapshot.sha}, which is not in this repository as fetched`,
    );
  }
  const count = git('rev-list', '--count', sha);
  if (count !== snapshot.count) {
    fail(
      `${RELEASE_CANDIDATE_PACKAGE}@next ${version} names commit ${snapshot.sha} at count ${snapshot.count}, but ${sha} is at ${count}`,
    );
  }
  console.log(`The release candidate is ${sha}, published as ${RELEASE_CANDIDATE_PACKAGE}@next ${version}.`);
  return sha;
}

function record(sha: string | undefined, state: string | undefined): void {
  if (sha === undefined || !/^[0-9a-f]{40}$/.test(sha)) fail(`record needs a full commit SHA, got "${sha}"`);
  if (state !== 'pending' && state !== 'success' && state !== 'failure' && state !== 'error') {
    fail(`record needs pending, success, failure or error, got "${state}"`);
  }
  const repository = process.env.GITHUB_REPOSITORY;
  if (repository === undefined) fail('record runs in the workflow, which sets GITHUB_REPOSITORY');
  const url = `${process.env.GITHUB_SERVER_URL}/${repository}/actions/runs/${process.env.GITHUB_RUN_ID}`;
  const description = {
    error: 'The run did not complete',
    failure: 'A shipped artifact failed to build or check',
    pending: 'Running',
    success: 'The C SDK archives and Haxe bindings build and check',
  }[state];
  execFileSync(
    'gh',
    [
      'api',
      '--method',
      'POST',
      `repos/${repository}/statuses/${sha}`,
      '-f',
      `state=${state}`,
      '-f',
      `context=${RELEASE_VALIDATION_CONTEXT}`,
      '-f',
      `target_url=${url}`,
      '-f',
      `description=${description}`,
    ],
    { stdio: ['ignore', 'ignore', 'inherit'] },
  );
  console.log(`Recorded release validation ${state} on ${sha}.`);
}

function requireGreen(sha: string | undefined): void {
  if (sha === undefined || !/^[0-9a-f]{40}$/.test(sha)) fail(`require needs a full commit SHA, got "${sha}"`);
  const problem = getReleaseValidationProblem(sha, readReleaseValidationResult(sha));
  if (problem !== null) fail(problem);
  console.log(`Release validation passed for ${sha}.`);
}

if (resolve(process.argv[1] ?? '') === resolve(fileURLToPath(import.meta.url))) main(process.argv.slice(2));
