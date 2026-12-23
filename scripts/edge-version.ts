// Computes the snapshot ("edge"/"next") version CI publishes on every push to a release channel,
// separate from the tag-triggered stable release (release.yml). The whole @flighthq/* graph shares
// one version (locked versioning), so this prints a single computed version plus the npm dist-tag to
// publish it under; the CI job stamps it with `version:packages` and publishes with
// `release -- --tag <tag>` so it lands on that channel and never touches `latest`.
//
// Scheme:
//   base    = @flighthq/sdk's source version, taken as written. The manifests name the version being
//             worked towards, and a person chooses it (`npm run release:cut`); nothing here infers a
//             bump from commit subjects or from an earlier tag. A snapshot is therefore a prerelease
//             of the upcoming version and sorts below that release and above the previous one.
//   version = <base>-<channel>.<count>.<sha>
//             channel  develop -> edge, main -> next   (this is also the dist-tag).
//             count    total commits reachable from HEAD (`git rev-list --count HEAD`). It never
//                      resets and does not depend on any tag, so snapshots sort in commit order across
//                      releases. It is the real sort key, so the sha needs no ordering of its own.
//             <sha>    short commit sha, disambiguating the rare builds that share a <count>.
//
// The one exception is a base that is already released: a tag named exactly the base version exists,
// so the manifests were not moved on after the release. Publishing `<base>-edge` then would put a
// prerelease of a shipped version on the channel, so the snapshot uses the next patch as a placeholder
// and a warning says so. `npm run release:cut` moves the manifests in the same act as the tag, so
// this path is only reached when a release is tagged by hand.
//
// Prints `version=<v>` and `tag=<channel>` on stdout in GitHub Actions `$GITHUB_OUTPUT` key=value
// form, so the workflow captures them with `>> "$GITHUB_OUTPUT"`.
//
// Usage:
//   tsx scripts/edge-version.ts            branch from GITHUB_REF_NAME, else the current git branch
//   tsx scripts/edge-version.ts <branch>   compute for an explicit branch (main or develop)

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export type SnapshotChannel = 'edge' | 'next';

export interface SnapshotVersionInput {
  base: string;
  // True when a tag named exactly `base` exists, meaning `base` has already been released.
  baseIsReleased: boolean;
  channel: SnapshotChannel;
  count: string;
  sha: string;
}

// develop -> the "edge" channel (every green push, the least mature), main -> the "next" channel (fully
// checked, nightly); any other branch is not a publish target. Alphabetical prerelease order then
// matches maturity: for one base version every `next` build sorts above every `edge` build.
export function getSnapshotChannelForBranch(name: string): SnapshotChannel | undefined {
  if (name === 'develop') return 'edge';
  if (name === 'main') return 'next';
  return undefined;
}

export function getSnapshotVersion(input: Readonly<SnapshotVersionInput>): string {
  const base = input.baseIsReleased ? getNextPatchVersion(input.base) : input.base;
  return `${base}-${input.channel}.${input.count}.${input.sha}`;
}

// The inverse of getSnapshotVersion: the channel, commit count and short commit sha a snapshot version
// names, or null when `version` is not a snapshot. A published `next` version is therefore the record of
// which commit Promote · next published, whatever `main` has done since.
export function parseSnapshotVersion(version: string): Omit<SnapshotVersionInput, 'baseIsReleased'> | null {
  const match = /^(\d+\.\d+\.\d+)-(edge|next)\.(\d+)\.([0-9a-f]{7,40})$/.exec(version);
  if (match === null) return null;
  return { base: match[1], channel: match[2] as SnapshotChannel, count: match[3], sha: match[4] };
}

function main(): void {
  const branch = process.argv[2] ?? process.env.GITHUB_REF_NAME ?? git('rev-parse', '--abbrev-ref', 'HEAD');
  const channel = getSnapshotChannelForBranch(branch);
  if (channel === undefined) {
    console.error(`[edge-version] branch "${branch}" is not a release channel (expected main or develop)`);
    process.exit(1);
  }

  const base = readSdkVersion();
  const baseIsReleased = hasTag(base);
  if (baseIsReleased) {
    const message =
      `${base} is already released (tag ${base} exists) but the manifests still say ${base}. ` +
      `Snapshots use ${getNextPatchVersion(base)} as a placeholder until the manifests move on: ` +
      'run `npm run release:cut` for the steps.';
    console.error(process.env.GITHUB_ACTIONS === 'true' ? `::warning::${message}` : `[edge-version] ${message}`);
  }

  const version = getSnapshotVersion({
    base,
    baseIsReleased,
    channel,
    count: git('rev-list', '--count', 'HEAD'),
    sha: git('rev-parse', '--short=7', 'HEAD'),
  });
  process.stdout.write(`version=${version}\ntag=${channel}\n`);
}

function getNextPatchVersion(version: string): string {
  const [major, minor, patch] = version.split('.').map((n) => Number.parseInt(n, 10));
  return `${major}.${minor}.${patch + 1}`;
}

function git(...args: readonly string[]): string {
  return execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
}

function hasTag(name: string): boolean {
  return git('tag', '--list', name) === name;
}

function readSdkVersion(): string {
  const manifest = JSON.parse(readFileSync(join(root, 'packages', 'sdk', 'package.json'), 'utf8'));
  return manifest.version as string;
}

const root = join(dirname(fileURLToPath(import.meta.url)), '..');

if (resolve(process.argv[1] ?? '') === resolve(fileURLToPath(import.meta.url))) main();
