// Cuts a release in one act: tags a commit as the release and commits the manifests at the next
// version. The tagged commit is HEAD unless one is named, so a release can be cut from the last green
// commit while newer work keeps landing; the bump commit always goes on top of HEAD. The tagged commit
// must have passed release validation (scripts/release-validation.ts): the cut refuses without a green run
// and says how to start one. Doing both together is the point — the manifests always name the version being worked
// towards, so there is never a commit that still says a version after that version has shipped, and
// the next version is a stated decision rather than something inferred later (see edge-version.ts).
//
// Nothing is pushed. The script prints the two pushes in order: the tag first, which starts the
// release, and the commit once the release is green. Until then the commit is local, so a release that
// needs a code fix is undone locally and cut again, and the version number is not lost.
//
// Usage:
//   npm run release:cut                      show the current version, the suggested command and the steps
//   npm run release:cut <release> <next>            e.g. npm run release:cut 0.7.0 0.8.0
//   npm run release:cut <release> <next> <commit>   tag an earlier commit instead of HEAD

import { execFileSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  getReleaseValidationProblem,
  getReleaseValidationStartCommand,
  readReleaseValidationResult,
} from './release-validation.ts';
import type { ReleaseValidationResult } from './release-validation.ts';

export interface ReleaseCutState {
  release: string;
  next: string;
  // The versions the manifests carry at the commit being tagged.
  packageVersion: string;
  crateVersion: string;
  // The package version at HEAD, where the bump commit is made.
  headPackageVersion: string;
  isTreeClean: boolean;
  hasReleaseTag: boolean;
  // Whether the commit being tagged is on a remote branch; null when the repository has no remote.
  isCommitPushed: boolean | null;
  // The full SHA of the commit being tagged.
  commitSha: string;
  // Its release validation as recorded on GitHub; null when GitHub could not be read.
  releaseValidation: ReleaseValidationResult | null;
  // The owner's stated decision to release without a green release validation run, for when the hosted
  // runners it needs are unavailable. Never inferred: only `--waive-release-validation` sets it.
  isReleaseValidationWaived: boolean;
}

// Every reason the cut must not proceed, in the order a person would fix them. Empty means go.
export function getReleaseCutProblems(state: Readonly<ReleaseCutState>): string[] {
  const problems: string[] = [];
  for (const [label, value] of [
    ['release', state.release],
    ['next', state.next],
  ] as const) {
    if (!isStableVersion(value)) problems.push(`${label} version "${value}" is not <major>.<minor>.<patch>`);
  }
  if (problems.length > 0) return problems;

  if (state.packageVersion !== state.release) {
    problems.push(
      `packages are at ${state.packageVersion} in the commit to tag, not ${state.release}: a release tags the version the manifests ` +
        'already name. Stamp it with `npm run version:packages` and `scripts/version-crates.sh`, push, and wait for CI.',
    );
  }
  if (state.crateVersion !== state.release) {
    problems.push(`crates are at ${state.crateVersion}, not ${state.release}: run \`scripts/version-crates.sh\`.`);
  }
  if (state.headPackageVersion !== state.release) {
    problems.push(`HEAD is already at ${state.headPackageVersion}, so there is nothing to bump from ${state.release}`);
  }
  if (compareStableVersions(state.next, state.release) <= 0) {
    problems.push(`next version ${state.next} must be greater than the release ${state.release}`);
  }
  if (!state.isTreeClean) problems.push('the working tree has uncommitted changes');
  if (state.hasReleaseTag) {
    problems.push(
      `tag ${state.release} already exists. If that release published nothing, remove it first: ` +
        `\`git tag -d ${state.release}\` and \`git push origin :refs/tags/${state.release}\`.`,
    );
  }
  if (state.isCommitPushed === false) {
    problems.push(
      'the commit to tag is on no remote branch as last fetched. The release runs on the tagged commit and ' +
        'requires CI to have passed on it: push it, or run `git fetch` if it is already there, then cut again.',
    );
  } else if (state.isReleaseValidationWaived) {
    // Nothing to check: the waiver replaces the run. The release workflow needs the same waiver.
  } else if (state.releaseValidation === null) {
    problems.push(
      `could not read release validation for ${state.commitSha} from GitHub: a release requires a green run on ` +
        'the tagged commit, and the cut reads it with the gh CLI. Install gh, sign in with `gh auth login`, and cut ' +
        `again; if the commit has no run, start one with \`${getReleaseValidationStartCommand(state.commitSha)}\`.`,
    );
  } else {
    const problem = getReleaseValidationProblem(state.commitSha, state.releaseValidation);
    if (problem !== null) problems.push(problem);
  }
  return problems;
}

export function getSuggestedNextVersion(version: string): string {
  const [major, minor] = version.split('.').map((n) => Number.parseInt(n, 10));
  return `${major}.${minor + 1}.0`;
}

function main(): void {
  const isReleaseValidationWaived = process.argv.includes(WAIVE_RELEASE_VALIDATION_FLAG);
  const [release, next, commit = 'HEAD'] = process.argv.slice(2).filter((arg) => !arg.startsWith('--'));
  const headPackageVersion = readPackageVersion('HEAD');

  if (release === undefined || next === undefined) {
    const packageVersion = headPackageVersion;
    const suggested = getSuggestedNextVersion(packageVersion);
    console.log(
      [
        `The manifests are at ${packageVersion}.`,
        '',
        `To release ${packageVersion} and begin ${suggested}:`,
        '',
        `  npm run release:cut ${packageVersion} ${suggested}`,
        '',
        `That tags this commit ${packageVersion} and commits the manifests at the next version, locally.`,
        'It then prints the two pushes: the tag (starts the release), then the commit (once the release is green).',
        '',
        'If newer commits have landed since the last green one, name the commit to tag:',
        '',
        `  npm run release:cut ${packageVersion} ${suggested} <green-commit-sha>`,
        '',
        'The tagged commit needs a green release validation run. Start one for a commit with:',
        '',
        `  ${getReleaseValidationStartCommand('<commit-sha>')}`,
        '',
        `If its hosted runners are unavailable, add ${WAIVE_RELEASE_VALIDATION_FLAG} after \`--\` to cut without it.`,
      ].join('\n'),
    );
    return;
  }

  const commitSha = git('rev-parse', '--verify', `${commit}^{commit}`);
  const isCommitPushed = readIsCommitPushed(commit);
  const problems = getReleaseCutProblems({
    release,
    next,
    packageVersion: readPackageVersion(commit),
    crateVersion: readCrateVersion(commit),
    headPackageVersion,
    isTreeClean: git('status', '--porcelain') === '',
    hasReleaseTag: git('tag', '--list', release) === release,
    isCommitPushed,
    commitSha,
    releaseValidation: isCommitPushed === false || isReleaseValidationWaived ? null : readReleaseValidation(commitSha),
    isReleaseValidationWaived,
  });
  if (problems.length > 0) {
    console.error(`[release:cut] cannot cut ${release}:`);
    for (const problem of problems) console.error(`  - ${problem}`);
    process.exit(1);
  }

  const taggedSha = git('rev-parse', '--short', `${commit}^{commit}`);
  run('git', ['tag', '-a', release, '-m', release, taggedSha]);
  try {
    run(process.platform === 'win32' ? 'npm.cmd' : 'npm', ['run', 'version:packages', next]);
    run('bash', [join(root, 'scripts', 'version-crates.sh'), next]);
    run('git', ['commit', '--all', '--message', `chore: begin ${next}`]);
  } catch (error) {
    console.error(
      `\n[release:cut] the bump to ${next} failed after tagging. To undo: ` +
        `\`git tag -d ${release}\` and \`git checkout -- .\`, then fix the cause and cut again.`,
    );
    throw error;
  }

  console.log(
    [
      '',
      `[release:cut] tagged ${taggedSha} as ${release} and committed the manifests at ${next}. Nothing is pushed yet.`,
      '',
      ...(isReleaseValidationWaived
        ? [
            `  1. git push origin ${release}      the release this starts stops at its release validation check`,
            `     then run Release by hand on tag ${release} with release_validation = waived:`,
            `     gh workflow run release.yml --ref ${release} -f release_validation=waived`,
          ]
        : [`  1. git push origin ${release}      starts the release`]),
      '  2. wait for the release to go green',
      `  3. git pull --rebase && git push   publishes the ${next} manifests`,
      '',
      `If the release needs a code fix, while the bump is still your top, unpushed commit: ` +
        `\`git reset --hard HEAD~1\`, \`git tag -d ${release}\`, ` +
        `\`git push origin :refs/tags/${release}\`, fix, push, and cut again.`,
    ].join('\n'),
  );
}

function compareStableVersions(a: string, b: string): number {
  const left = a.split('.').map(Number);
  const right = b.split('.').map(Number);
  for (let index = 0; index < 3; index++) {
    if (left[index] !== right[index]) return left[index] - right[index];
  }
  return 0;
}

function git(...args: readonly string[]): string {
  return execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
}

function isStableVersion(version: string): boolean {
  return /^\d+\.\d+\.\d+$/.test(version);
}

function readCrateVersion(commit: string): string {
  return /^version = "([^"]*)"/m.exec(git('show', `${commit}:Cargo.toml`))?.[1] ?? '';
}

// Whether any remote-tracking branch contains the commit. Asking the current branch's upstream instead
// gives a wrong "no" whenever the release is cut from a checkout that tracks another branch, or none.
function readIsCommitPushed(commit: string): boolean | null {
  if (git('remote') === '') return null;
  // The answer comes from this clone's record of the remote, which is stale whenever the push was made
  // from another clone. Refresh it first; a failed fetch (offline) leaves the record as it was, and the
  // refusal below then says how to proceed.
  try {
    execFileSync('git', ['fetch', '--all', '--quiet'], { cwd: root, stdio: 'ignore' });
  } catch {
    console.warn('[release:cut] could not fetch; checking against the remote branches as last fetched');
  }
  return git('branch', '--remotes', '--contains', commit) !== '';
}

// Null when GitHub cannot be read (no gh, not signed in, offline, no GitHub remote): the cut then refuses.
function readReleaseValidation(sha: string): ReleaseValidationResult | null {
  try {
    return readReleaseValidationResult(sha);
  } catch {
    return null;
  }
}

function readPackageVersion(commit: string): string {
  const manifest = JSON.parse(git('show', `${commit}:packages/sdk/package.json`));
  return manifest.version as string;
}

function run(command: string, args: readonly string[]): void {
  execFileSync(command, args, { cwd: root, stdio: 'inherit' });
}

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const WAIVE_RELEASE_VALIDATION_FLAG = '--waive-release-validation';

if (resolve(process.argv[1] ?? '') === resolve(fileURLToPath(import.meta.url))) main();
