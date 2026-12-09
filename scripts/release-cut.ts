// Cuts a release in one act: tags the current commit as the release and commits the manifests at the
// next version. Doing both together is the point — the manifests always name the version being worked
// towards, so there is never a commit that still says a version after that version has shipped, and
// the next version is a stated decision rather than something inferred later (see edge-version.ts).
//
// Nothing is pushed. The script prints the two pushes in order: the tag first, which starts the
// release, and the commit once the release is green. Until then the commit is local, so a release that
// needs a code fix is undone locally and cut again, and the version number is not lost.
//
// Usage:
//   npm run release:cut                      show the current version, the suggested command and the steps
//   npm run release:cut <release> <next>     e.g. npm run release:cut 0.7.0 0.8.0

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export interface ReleaseCutState {
  release: string;
  next: string;
  packageVersion: string;
  crateVersion: string;
  isTreeClean: boolean;
  hasReleaseTag: boolean;
  // null when the branch has no upstream to compare against.
  isHeadPushed: boolean | null;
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
      `packages are at ${state.packageVersion}, not ${state.release}: a release tags the version the manifests ` +
        'already name. Stamp it with `npm run version:packages` and `scripts/version-crates.sh`, push, and wait for CI.',
    );
  }
  if (state.crateVersion !== state.release) {
    problems.push(`crates are at ${state.crateVersion}, not ${state.release}: run \`scripts/version-crates.sh\`.`);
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
  if (state.isHeadPushed === false) {
    problems.push(
      'HEAD is not pushed. The release runs on the tagged commit and requires CI to have passed on it, ' +
        'so push and wait for green before cutting.',
    );
  }
  return problems;
}

export function getSuggestedNextVersion(version: string): string {
  const [major, minor] = version.split('.').map((n) => Number.parseInt(n, 10));
  return `${major}.${minor + 1}.0`;
}

function main(): void {
  const [release, next] = process.argv.slice(2);
  const packageVersion = readPackageVersion();

  if (release === undefined || next === undefined) {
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
      ].join('\n'),
    );
    return;
  }

  const problems = getReleaseCutProblems({
    release,
    next,
    packageVersion,
    crateVersion: readCrateVersion(),
    isTreeClean: git('status', '--porcelain') === '',
    hasReleaseTag: git('tag', '--list', release) === release,
    isHeadPushed: readIsHeadPushed(),
  });
  if (problems.length > 0) {
    console.error(`[release:cut] cannot cut ${release}:`);
    for (const problem of problems) console.error(`  - ${problem}`);
    process.exit(1);
  }

  run('git', ['tag', '-a', release, '-m', release]);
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
      `[release:cut] tagged ${release} and committed the manifests at ${next}. Nothing is pushed yet.`,
      '',
      `  1. git push origin ${release}      starts the release`,
      '  2. wait for the release to go green',
      `  3. git push                    publishes the ${next} manifests`,
      '',
      `If the release needs a code fix: \`git reset --hard HEAD~1\`, \`git tag -d ${release}\`, ` +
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

function readCrateVersion(): string {
  const manifest = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  return /^version = "([^"]*)"/m.exec(manifest)?.[1] ?? '';
}

function readIsHeadPushed(): boolean | null {
  try {
    return git('rev-parse', '@{upstream}') === git('rev-parse', 'HEAD');
  } catch {
    return null;
  }
}

function readPackageVersion(): string {
  const manifest = JSON.parse(readFileSync(join(root, 'packages', 'sdk', 'package.json'), 'utf8'));
  return manifest.version as string;
}

function run(command: string, args: readonly string[]): void {
  execFileSync(command, args, { cwd: root, stdio: 'inherit' });
}

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

if (resolve(process.argv[1] ?? '') === resolve(fileURLToPath(import.meta.url))) main();
