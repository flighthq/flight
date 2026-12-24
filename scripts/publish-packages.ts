// Publishes every package under packages/ to npm. The repo keeps internal @flighthq/* deps as "*" in
// source (enforced by packages:check), but a published manifest must pin its graph — otherwise a
// consumer of @flighthq/sdk@0.1.0 would float its deps to "latest" and break the moment 0.2.0 ships.
// So this rewrites each internal "*" to the exact sibling version in a temporary manifest edit,
// publishes, then restores "*" (the working tree stays packages:check-clean). This is the npm-native
// equivalent of pnpm's workspace:* protocol.
//
// All prepack scripts are the standard clean+build and there are no other publish hooks, so we clean
// and build the whole graph once (npm run build:clean) and publish with --ignore-scripts; the `files`
// field already excludes test outputs from the tarball. The clean is part of the publication
// boundary: TypeScript does not delete output for a removed source file, so a plain incremental build
// can otherwise pack an obsolete module from dist. Idempotent: a package whose version is already on
// the registry is skipped, so a re-run after a partial failure completes the set.
//
// A package is also skipped when the target dist-tag already points at a NEWER version, because
// `npm publish --tag` moves that tag and npm offers no publish-without-a-tag. Two builds whose CI
// legs finish out of commit order would otherwise leave `next` pointing at the older snapshot. The
// guard compares against the registry rather than the branch tip on purpose: a tip comparison
// starves under burst commits (every run sees a newer tip and skips, so nothing ever publishes),
// whereas this one always lets the first build to reach the registry win. See
// snapshot-version-order.ts.
//
// The graph is more than 150 packages and every publish is network-bound, so both registry phases run
// CONCURRENTLY rather than one package at a time:
//
//   Existence check. Previously one `npm view` per package, serially. That cost ~0.69s each — but a
//                    registry round trip is only ~0.13s, so ~80% of it was npm CLI cold start paid
//                    for every package. It is now one batched pass of plain registry GETs
//                    against the configured registry: ~3s for the same answer.
//   Publish.         A bounded worker pool instead of a serial loop. Output is captured per package
//                    and printed on completion — interleaving every live `npm publish` stream would
//                    be unreadable — so a failure still shows that package's full stderr.
//
// Concurrency is deliberately bounded (not unbounded Promise.all): the registry rate-limits publishes,
// and a 429 burst would turn a fast publish into a half-published graph. Override the width with
// FLIGHT_PUBLISH_CONCURRENCY when diagnosing.
//
// Running npm concurrently also makes it fail for reasons unrelated to the package being published —
// throttling, and npm racing itself during startup. Those are retried with backoff, and a real
// rejection is not; classifyPublishError draws that line and publish-error-kind.test.ts pins it
// against the stderr actually observed in CI. Retrying is only safe because a publish that already
// landed is recognised as done rather than as a conflict.
//
// Publishing is not confirmed by npm's exit code. A publish has exited 0 with the registry never
// receiving the write — see publish-verification.ts — so after the pool every intended version is
// read back and the run fails if any is absent or the dist-tag still lags it. The read-back is
// cache-busted: registry.npmjs.org sits behind a CDN that serves a HIT for a freshly written
// packument and ignores a `cache-control: no-cache` request header, so only a unique query string
// reaches origin.
//
// Usage:
//   tsx scripts/publish-packages.ts                 publish all to the default `latest` dist-tag
//   tsx scripts/publish-packages.ts --dry-run       pack + report, no upload
//   tsx scripts/publish-packages.ts --no-build      skip the root build (dist must already exist)
//   tsx scripts/publish-packages.ts --tag <tag>     publish under a dist-tag (e.g. edge/next), not
//                                                   `latest` — the snapshot-channel publish path
//   tsx scripts/publish-packages.ts --exclude <sub>  skip packages whose name contains the substring
//   tsx scripts/publish-packages.ts <name-substr>   only packages whose name contains the substring
//
// Authentication is npm trusted publishing (OIDC) unless FLIGHT_NPM_PUBLISH_AUTH=token opts the run into
// the token fallback; see publish-auth.ts. In OIDC mode a package npm has never seen stops the run
// before anything publishes, because only a token can publish a package the first time.

import { execFile, execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

import type { PublishArtifactManifest } from './package-publish-artifacts.ts';
import {
  getMissingPackedPackageFiles,
  getUnresolvedDistImports,
  withStagedPublishPackage,
  withTemporaryPublishArtifacts,
} from './package-publish-artifacts.ts';
import {
  describeFirstPublishPackages,
  describePublishAuthRefusal,
  getNpmPublishAuthMode,
  getNpmPublishRegistration,
  isPublishAuthRefusal,
  NPM_PUBLISH_AUTH_ENV,
} from './publish-auth.ts';
import { classifyPublishError } from './publish-error-kind.ts';
import type { PublishExpectation, PublishProblem } from './publish-verification.ts';
import {
  countTrailingRoundsWithoutProgress,
  describePublishProblem,
  findPublishProblems,
  shouldKeepVerifying,
} from './publish-verification.ts';
import { isSnapshotVersionSuperseded } from './snapshot-version-order.ts';

const execFileAsync = promisify(execFile);

// Wide enough to hide per-publish latency, narrow enough to stay under the registry's publish rate
// limit. Raising this trades a faster publish for a higher chance of 429 backoff.
const PUBLISH_CONCURRENCY = Number(process.env.FLIGHT_PUBLISH_CONCURRENCY ?? '8');
const REGISTRY_CHECK_CONCURRENCY = 12;
const RETRY_ATTEMPTS = 4;
// Read-back pacing. A write is acknowledged well before it is universally readable, so the read-back
// is bounded by PROGRESS, not by a fixed number of tries: it keeps going while the outstanding count
// is falling and gives up only once it stops. VERIFY_STALL_ROUNDS is how many consecutive rounds may
// pass with no decrease before the remainder is called real. The deadline is a backstop so a
// pathological registry cannot hang CI; raise it with FLIGHT_PUBLISH_VERIFY_TIMEOUT_MS.
//
// THE WINDOW MUST EXCEED THE REGISTRY'S WORST COMMIT LATENCY, and that tail is much longer than the
// bulk convergence suggests. Measured on one 162-package release, from each version's own registry
// `time` entry: geometry committed first, sdk +83s, math +115s, xml +173s, snapshot +486s, and
// @flighthq/types — the largest package in the graph — +871s. The count sat flat at 2 for the last
// ~12 minutes while those two writes were still pending, which an earlier 120s window read as two
// permanent drops and failed a perfectly good release on.
//
// So the stall window is deliberately generous: 20 minutes of NO progress before anything is called
// missing. A false failure is the expensive error — it fails a good release and teaches everyone to
// distrust the gate — whereas a genuine drop simply takes longer to report, and a drop is rare.
const VERIFY_POLL_MS = 10_000;
const VERIFY_STALL_ROUNDS = 120;
const VERIFY_TIMEOUT_MS = Number(process.env.FLIGHT_PUBLISH_VERIFY_TIMEOUT_MS ?? '2700000');

// npm prunes its log directory (~/.npm/_logs, honouring `logs-max`) on every startup, and concurrent
// npm processes readdir and unlink the same files there. Losing that race makes npm die before it
// finishes resolving config — the "Exit prior to config file resolving" crash, which is not a
// publish failure at all but takes the package down with it. Writing no log files removes the shared
// state being contended. Nothing is lost: each publish's output is already captured per package, so
// the log files were never the diagnostic path here.
//
// This reduces the race rather than proving it gone, so classifyPublishError still retries the crash
// if it appears by another route.
const PUBLISH_ENV = { ...process.env, npm_config_logs_max: '0' };

interface Manifest extends PublishArtifactManifest {
  private?: boolean;
  dependencies?: Record<string, string>;
  peerDependencies?: Record<string, string>;
  optionalDependencies?: Record<string, string>;
  [key: string]: unknown;
}

interface PackageEntry {
  dir: string;
  path: string;
  pkg: Manifest;
}

interface RegistryEntry {
  // This exact version is already on the registry.
  hasVersion: boolean;
  // What the target dist-tag currently points at, or undefined when the tag does not exist yet.
  tagVersion: string | undefined;
}

const DEP_FIELDS = ['dependencies', 'peerDependencies', 'optionalDependencies'] as const;

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const packagesDir = join(root, 'packages');
const rootReadme = readFileSync(join(root, 'README.md'), 'utf8');
const license = readFileSync(join(root, 'LICENSE.md'), 'utf8');
// Read before anything else, so a misconfigured mode fails before a build or a publish.
const authMode = getNpmPublishAuthMode(process.env[NPM_PUBLISH_AUTH_ENV]);
const registration = getNpmPublishRegistration(process.env.GITHUB_WORKFLOW_REF);
const sourceRef = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: root, encoding: 'utf8' }).trim();

const args = process.argv.slice(2);
const dryRun = args.includes('--dry-run');
const noBuild = args.includes('--no-build');
// --tag <dist-tag> routes the publish to a channel other than `latest` (edge/next snapshots). The tag
// value is a positional-looking token, so exclude it before resolving the name-substring filter.
const tagIndex = args.indexOf('--tag');
const distTag = tagIndex === -1 ? undefined : args[tagIndex + 1];
// --exclude <substr> drops packages whose name contains the substring (opposite of the positional
// include filter). Used by the TS publish lane to skip wasm packages that have their own lane.
const excludeIndex = args.indexOf('--exclude');
const exclude = excludeIndex === -1 ? undefined : args[excludeIndex + 1];
// The dist-tag this run will actually move. npm defaults to `latest` when --tag is absent, so the
// backwards-move guard covers the stable release path (release.yml) on the same terms as edge/next.
const targetTag = distTag ?? 'latest';
const filter = args.find(
  (arg, index) =>
    !arg.startsWith('--') &&
    (tagIndex === -1 || index !== tagIndex + 1) &&
    (excludeIndex === -1 || index !== excludeIndex + 1),
);

const workspaceManifests = readdirSync(packagesDir, { withFileTypes: true })
  .filter((entry) => entry.isDirectory() && existsSync(join(packagesDir, entry.name, 'package.json')))
  .map((entry) => {
    const dir = join(packagesDir, entry.name);
    const path = join(dir, 'package.json');
    return { dir, path, pkg: JSON.parse(readFileSync(path, 'utf8')) as Manifest };
  });
const manifests = workspaceManifests
  .filter((m) => filter === undefined || m.pkg.name.includes(filter))
  .filter((m) => exclude === undefined || !m.pkg.name.includes(exclude))
  .sort((a, b) => a.pkg.name.localeCompare(b.pkg.name));

// Version map for pinning internal deps, plus a locked-versioning sanity check: the whole graph must
// share one version, so a stray mismatch (a forgotten version:packages run) fails loudly.
const versions = new Map(workspaceManifests.map((m) => [m.pkg.name, m.pkg.version]));
const distinctVersions = [...new Set(manifests.map((m) => m.pkg.version))];
if (filter === undefined && distinctVersions.length > 1) {
  console.error(`[publish] packages are not on a single locked version: ${distinctVersions.join(', ')}`);
  console.error('[publish] run `npm run version:packages <version>` first.');
  process.exit(1);
}

if (!noBuild && !dryRun) {
  console.log('[publish] cleaning and building all packages (npm run build:clean)…');
  execFileSync('npm', ['run', 'build:clean'], { cwd: root, stdio: 'inherit' });
}

const published: string[] = [];
const skipped: string[] = [];
const failed: string[] = [];

const candidates = manifests.filter(({ pkg }) => {
  if (pkg.private === true) {
    skipped.push(`${pkg.name} (private)`);
    return false;
  }
  return true;
});

// Checked across the whole graph before anything uploads: a consumer cannot resolve these imports, and
// stopping midway would leave the locked graph half published.
const exportsByPackage = new Map(workspaceManifests.map((m) => [m.pkg.name, m.pkg.exports]));
const unresolvedImports = candidates.flatMap(({ dir, pkg }) =>
  getUnresolvedDistImports(dir, exportsByPackage).map((entry) => `${pkg.name}: ${entry}`),
);
if (unresolvedImports.length > 0) {
  console.error(
    `[publish] ${unresolvedImports.length} import(s) in dist cannot be resolved by a consumer; nothing was published:`,
  );
  for (const entry of unresolvedImports) console.error(`[publish]   ${entry}`);
  console.error('[publish] a missing file needs `npm run build:wasm && npm run build`, then a retry with --no-build;');
  console.error('[publish] a path no package exports needs an explicit type annotation where it is declared.');
  process.exit(1);
}

// One batched pass instead of a serial `npm view` per package. Skipped entirely on --dry-run, which
// uploads nothing and so has no reason to ask the registry what already exists.
// A 404 there is recorded in unpublishedNames: the package has never been published.
const unpublishedNames = new Set<string>();
const registryState = dryRun
  ? new Map<string, RegistryEntry>()
  : await readRegistryState(
      candidates.map((c) => c.pkg),
      false,
      unpublishedNames,
    );
if (!dryRun) {
  const as = registration === null ? 'outside GitHub Actions' : `${registration.repository} ${registration.workflow}`;
  console.log(`[publish] auth: ${authMode} (${as})`);
}

// In a locked-version monorepo, superseding any package supersedes the whole graph. A new package
// (no dist-tag yet) would otherwise slip through and publish at a lower version than its siblings,
// creating an inconsistent dependency graph: its pinned deps reference the lower version, but a
// consumer resolving those deps via the dist-tag gets the higher one. The publish is all-or-nothing
// at the graph level, not per-package.
let graphSuperseded = false;
let graphSupersededBy: string | undefined;
for (const { pkg } of candidates) {
  const state = registryState.get(pkg.name);
  if (state?.tagVersion !== undefined && isSnapshotVersionSuperseded(pkg.version, state.tagVersion)) {
    graphSuperseded = true;
    graphSupersededBy = state.tagVersion;
    break;
  }
}

// A package npm has never seen cannot have a trusted publisher yet, so only a token can publish it.
// A superseded graph publishes nothing, so it needs no first publish either.
const firstPublishNames = graphSuperseded
  ? []
  : candidates.map((c) => c.pkg.name).filter((name) => unpublishedNames.has(name));
const firstPublishNote = describeFirstPublishPackages(firstPublishNames, authMode, registration);
if (firstPublishNote !== null && authMode === 'oidc') {
  console.error(`[publish] ${firstPublishNote}`);
  process.exit(1);
}
if (firstPublishNote !== null) console.warn(`[publish] ${firstPublishNote}`);

const queue = candidates.filter(({ pkg }) => {
  const id = `${pkg.name}@${pkg.version}`;
  const state = registryState.get(pkg.name);
  if (state?.hasVersion === true) {
    skipped.push(`${id} (already published)`);
    return false;
  }
  if (graphSuperseded) {
    skipped.push(`${id} (superseded — \`${targetTag}\` is already at ${graphSupersededBy})`);
    return false;
  }
  return true;
});

console.log(
  `[publish] ${queue.length} to ${dryRun ? 'pack' : 'publish'}, ${skipped.length} skipped; ` +
    `concurrency ${PUBLISH_CONCURRENCY}`,
);
await runPool(queue, PUBLISH_CONCURRENCY, publishOne);

const completed = dryRun ? `packed ${published.length}` : `published ${published.length} to dist-tag \`${targetTag}\``;
console.log(`\n[publish] ${completed}, skipped ${skipped.length}, failed ${failed.length}`);
console.log(`[publish] skipped by reason: ${skipped.length === 0 ? '0 skipped' : summarizeSkipReasons(skipped)}`);
// Every version this run intended to leave live on the tag — whether it published now or was already
// there. A package that failed is excluded: it is reported below on its own terms, and re-reporting it
// as unverified would bury the actual error. Nothing is expected when the graph was superseded, since
// that path deliberately publishes nothing.
const failedNames = new Set(failed);
const expectations: PublishExpectation[] =
  dryRun || graphSuperseded ? [] : candidates.map((c) => c.pkg).filter((pkg) => !failedNames.has(pkg.name));

const problems = expectations.length === 0 ? [] : await verifyPublishedGraph(expectations);
if (problems.length > 0) {
  console.error(`\n[publish] VERIFICATION FAILED: ${problems.length} package(s) are not live on \`${targetTag}\``);
  for (const problem of problems) console.error(`[publish]   ${describePublishProblem(problem, targetTag)}`);
  // Why this is fatal rather than a warning: a locked-version publish pins every internal dep to an
  // exact sibling version, so a package missing here makes every package that DID publish unresolvable.
  console.error('[publish] the packages that did publish pin these versions exactly and cannot resolve');
  console.error('[publish] without them. Re-run to repair: already-published packages are skipped.');
} else if (expectations.length > 0) {
  console.log(`[publish] verified ${expectations.length} package(s) live on \`${targetTag}\``);
}

if (failed.length > 0) {
  console.error(`[publish] failed: ${failed.join(', ')}`);
}
if (failed.length > 0 || problems.length > 0) {
  process.exit(1);
}
if (!dryRun && targetTag === 'latest' && published.length === 0) {
  if (expectations.length > 0 && problems.length === 0) {
    console.log(
      '[publish] stable release published zero packages, but all packages are verified live — rerun of a complete release.',
    );
  } else {
    console.error(
      '[publish] stable release published zero packages: nothing was published. ' +
        'This is expected for a rerun of an already-complete release; otherwise the package version bump was missed.',
    );
    process.exit(1);
  }
}

// Returns a manifest clone with every internal @flighthq/* "*" range replaced by the sibling's exact
// locked version. Non-"*" ranges and third-party deps are left untouched.
function pinInternalDependencies(pkg: Manifest): Manifest {
  const clone = JSON.parse(JSON.stringify(pkg)) as Manifest;
  for (const field of DEP_FIELDS) {
    const deps = clone[field];
    if (deps === undefined) continue;
    for (const [name, range] of Object.entries(deps)) {
      if (name.startsWith('@flighthq/') && range === '*') {
        const version = versions.get(name);
        if (version !== undefined) deps[name] = version;
      }
    }
  }
  return clone;
}

// Reads, concurrently, the two facts the publish decision needs per package: whether this exact
// version is already on the registry, and what the target dist-tag currently points at.
//
// This replaces a per-package `npm view`, whose cost was dominated by npm CLI startup rather than the
// request. It asks the registry directly for each package document. Both facts come from the SAME
// abbreviated packument, so the dist-tag guard costs no additional requests. The registry URL comes
// from npm config rather than being hardcoded, so a private or mirrored registry still resolves; the
// packages publish with --access public, so an unauthenticated read is sufficient.
//
// A packument fetch that fails for any reason (404 for a never-published name, or a transient error)
// leaves the package absent from the map, which reads as neither published nor superseded — the
// publish attempt itself is then the authority, and it fails loudly rather than silently skipping a
// package that should have shipped.
//
// A 404 is also recorded in `unpublished` when given: it is the one answer that proves the package has
// never been published, which decides whether OIDC can publish it at all.
async function readRegistryState(
  entries: readonly Readonly<PublishExpectation>[],
  cacheBust = false,
  unpublished?: Set<string>,
): Promise<Map<string, RegistryEntry>> {
  const registry = getRegistry();
  const state = new Map<string, RegistryEntry>();
  await runPool(entries, REGISTRY_CHECK_CONCURRENCY, async (pkg) => {
    // Scoped names carry a literal "/" that must not be read as a path separator.
    const url = `${registry}/${pkg.name.replace('/', '%2f')}${cacheBust ? `?publishCheck=${randomUUID()}` : ''}`;
    try {
      // The abbreviated packument is a fraction of the full document and still carries both the full
      // version list and the dist-tags.
      const response = await fetch(url, {
        headers: { accept: 'application/vnd.npm.install-v1+json' },
      });
      if (response.status === 404) unpublished?.add(pkg.name);
      if (!response.ok) return;
      const doc = (await response.json()) as {
        versions?: Record<string, unknown>;
        'dist-tags'?: Record<string, string>;
      };
      state.set(pkg.name, {
        hasVersion: doc.versions?.[pkg.version] !== undefined,
        tagVersion: doc['dist-tags']?.[targetTag],
      });
    } catch {
      // Left absent from the map; see the note above.
    }
  });
  return state;
}

// Reads every intended version back and returns what is still not live once the registry stops
// catching up. Only the still-outstanding set is re-read, so the sweep shrinks as propagation lands.
//
// A release converges: the count falls to zero. A real drop does not — it sits at a fixed number,
// which is what ends the loop and gets reported. Deliberately NOT a fixed retry budget: a budget
// large enough never to fail a good release would be larger than any failure is worth waiting for.
async function verifyPublishedGraph(expectations: readonly Readonly<PublishExpectation>[]): Promise<PublishProblem[]> {
  console.log(`[publish] verifying ${expectations.length} package(s) against the registry…`);
  const deadline = Date.now() + VERIFY_TIMEOUT_MS;
  let outstanding: readonly Readonly<PublishExpectation>[] = expectations;
  let problems: PublishProblem[] = [];
  const counts: number[] = [];

  for (;;) {
    const state = await readRegistryState(outstanding, true);
    problems = findPublishProblems(outstanding, state);
    counts.push(problems.length);
    if (!shouldKeepVerifying(counts, VERIFY_STALL_ROUNDS)) break;
    if (Date.now() >= deadline) {
      console.warn(`[publish] verify: deadline reached with ${problems.length} still not visible`);
      break;
    }
    const flatRounds = countTrailingRoundsWithoutProgress(counts);
    console.warn(
      `[publish] verify: ${problems.length} not visible yet, re-reading in ${VERIFY_POLL_MS}ms` +
        ` (round ${counts.length}` +
        `${flatRounds > 0 ? `, flat for ${flatRounds} of ${VERIFY_STALL_ROUNDS}` : ', still falling'})`,
    );
    await new Promise((resolve) => setTimeout(resolve, VERIFY_POLL_MS));
    outstanding = problems.map(({ name, version }) => ({ name, version }));
  }
  if (problems.length > 0) {
    console.warn(`[publish] verify: count stopped falling at ${problems.length} after ${counts.length} round(s)`);
  }
  return problems;
}

// The effective registry, trailing slash trimmed so callers can join with "/" unconditionally.
function getRegistry(): string {
  const configured = execFileSync('npm', ['config', 'get', 'registry'], {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'ignore'],
  }).trim();
  return configured.replace(/\/+$/, '');
}

// Publishes one package: pin its internal deps, upload, restore. The pin/restore window is per-file,
// so concurrent workers never contend — each touches only its own package.json.
async function publishOne({ dir, path, pkg }: PackageEntry): Promise<void> {
  const id = `${pkg.name}@${pkg.version}`;
  const publishArgs = ['publish', '--access', 'public', '--ignore-scripts'];
  if (distTag !== undefined) publishArgs.push('--tag', distTag);
  const commandArgs = dryRun ? ['pack', '--dry-run', '--json', '--ignore-scripts', '--offline'] : publishArgs;

  const manifest = pinInternalDependencies(pkg);
  const original = dryRun ? undefined : readFileSync(path, 'utf8');
  if (original !== undefined) writeFileSync(path, `${JSON.stringify(manifest, null, 2)}\n`);
  const options = { packageDir: dir, manifest, rootReadme, license, sourceRef };
  const run = (cwd: string) => execFileAsync('npm', commandArgs, { cwd, env: PUBLISH_ENV });
  try {
    for (let attempt = 1; ; attempt++) {
      try {
        // Output is captured rather than inherited: more than 150 concurrent npm streams would interleave into
        // noise. Success prints one line; a failure prints that package's full stderr below.
        const { stdout } = dryRun
          ? await withStagedPublishPackage(options, run)
          : await withTemporaryPublishArtifacts(options, async () => run(dir));
        if (dryRun) {
          const missing = getMissingPackedPackageFiles(pkg, stdout);
          if (missing.length > 0) throw new Error(`Missing from the package archive: ${missing.join(', ')}`);
        }
        published.push(id);
        console.log(`[publish] ok ${id}`);
        return;
      } catch (error) {
        const detail = describeExecError(error);
        const kind = classifyPublishError(detail);
        // A retry can follow an attempt that actually landed before its error surfaced, so the
        // version being present is success, not conflict. Without this, retrying would convert a
        // completed publish into a hard failure.
        if (kind === 'already-published') {
          skipped.push(`${id} (already published)`);
          console.log(`[publish] ok ${id} (already on the registry)`);
          return;
        }
        // 'fatal' covers a rejected version, a bad tarball, missing auth — retrying only delays the
        // report. Everything retryable is a property of the environment, not of this package.
        if (kind === 'fatal' || attempt === RETRY_ATTEMPTS) throw error;
        const backoffMs = 1000 * 2 ** (attempt - 1);
        console.warn(`[publish] ${kind} ${id}, retrying in ${backoffMs}ms (${attempt}/${RETRY_ATTEMPTS})`);
        await new Promise((resolve) => setTimeout(resolve, backoffMs));
      }
    }
  } catch (error) {
    failed.push(pkg.name);
    const detail = describeExecError(error);
    console.error(`[publish] FAILED ${id}\n${detail}`);
    if (!dryRun && isPublishAuthRefusal(detail)) {
      console.error(`[publish] ${describePublishAuthRefusal(id, authMode, registration)}`);
    }
  } finally {
    // Restore "*" so the working tree stays packages:check-clean regardless of publish outcome.
    if (original !== undefined) writeFileSync(path, original);
  }
}

// execFile rejects with stdout/stderr attached; surface them, since the message alone is just the
// command line and exit code.
function describeExecError(error: unknown): string {
  const e = error as { stderr?: string; stdout?: string; message?: string };
  return [e.stderr, e.stdout, e.message].filter((s) => s !== undefined && s !== '').join('\n');
}

// Bounded-concurrency map. Workers pull from a shared cursor, so a slow item never leaves the pool
// idle the way a fixed chunking scheme would.
async function runPool<T>(items: readonly T[], limit: number, worker: (item: T) => Promise<void>): Promise<void> {
  let cursor = 0;
  const width = Math.max(1, Math.min(limit, items.length));
  await Promise.all(
    Array.from({ length: width }, async () => {
      while (cursor < items.length) {
        const item = items[cursor++];
        if (item !== undefined) await worker(item);
      }
    }),
  );
}

function summarizeSkipReasons(entries: readonly string[]): string {
  const counts = new Map<string, number>();
  for (const entry of entries) {
    const match = / \((.+)\)$/.exec(entry);
    const reason = match?.[1] ?? entry;
    counts.set(reason, (counts.get(reason) ?? 0) + 1);
  }
  return [...counts.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([reason, count]) => `${count} ${reason}`)
    .join(', ');
}
