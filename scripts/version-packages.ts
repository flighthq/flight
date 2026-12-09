// Sets every package under packages/ to a single version — the locked-versioning bump run before
// tagging a release. The whole @flighthq/* graph moves together, so one version applies to all and a
// published @flighthq/sdk@X implies every dependency at X. Internal deps stay "*" in source (enforced
// by packages:check); publish-packages.ts pins them at publish time.
//
// Usage: tsx scripts/version-packages.ts <version>   (e.g. 0.1.0)

import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const packagesDir = join(root, 'packages');
const packageLockPath = join(root, 'package-lock.json');
const workspaceLockKeyPattern = /^packages\/[^/]+$/;

interface PackageLockJson {
  packages?: Record<string, { version?: string }>;
}

export function getWorkspaceLockVersionMismatches(
  manifestLockKeys: readonly string[],
  lock: Readonly<PackageLockJson>,
  version: string,
): string[] {
  const lockPackages = lock.packages ?? {};
  const lockKeys = Object.keys(lockPackages).filter((key) => workspaceLockKeyPattern.test(key));
  const workspaceKeys = new Set([...manifestLockKeys, ...lockKeys]);

  const mismatches: string[] = [];
  for (const key of [...workspaceKeys].sort()) {
    const entry = lockPackages[key];
    if (entry?.version === version) continue;
    const actual = entry === undefined ? 'missing entry' : JSON.stringify(entry.version);
    mismatches.push(`${key}: expected ${JSON.stringify(version)}, got ${actual}`);
  }
  return mismatches;
}

export function hasOnlyWorkspaceVersionChanges(before: string, after: string): boolean {
  return maskWorkspaceLockVersions(before) === maskWorkspaceLockVersions(after);
}

function main(): void {
  const version = process.argv[2];
  if (version === undefined || !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version)) {
    console.error('Usage: tsx scripts/version-packages.ts <version>   (e.g. 0.1.0)');
    process.exit(1);
  }

  const manifestPaths = readdirSync(packagesDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && existsSync(join(packagesDir, entry.name, 'package.json')))
    .map((entry) => join(packagesDir, entry.name, 'package.json'))
    .sort();

  let changed = 0;
  for (const path of manifestPaths) {
    const text = readFileSync(path, 'utf8');
    // Replace only the top-level "version" line so the diff is one line per manifest, not a reserialize.
    const updated = text.replace(/^(\s*"version":\s*")[^"]*(")/m, `$1${version}$2`);
    if (updated !== text) {
      writeFileSync(path, updated);
      changed += 1;
    }
  }
  console.log(`[version:packages] set ${changed}/${manifestPaths.length} packages to ${version}`);

  // Stamp the lock's workspace version lines directly. Re-resolving the lock here (`npm install
  // --package-lock-only`) lets whichever npm runs the bump rewrite unrelated entries, and a different
  // npm major then rejects the result in `npm ci`. A version bump changes versions and nothing else.
  const lockBefore = readFileSync(packageLockPath, 'utf8');
  const lockAfter = setWorkspaceLockVersions(lockBefore, version);
  if (lockAfter !== lockBefore) writeFileSync(packageLockPath, lockAfter);

  // The manifest-set assertion in publish-packages.ts catches a partial bump across manifests; this
  // catches a partial bump between those manifests and package-lock.json. It is one locked-version
  // rule checked on both surfaces, one file apart, so the publish guard and bump procedure agree.
  const manifestLockKeys = manifestPaths.map((path) => relative(root, dirname(path)).replaceAll('\\', '/'));
  const mismatches = getWorkspaceLockVersionMismatches(
    manifestLockKeys,
    JSON.parse(lockAfter) as PackageLockJson,
    version,
  );
  if (mismatches.length > 0) {
    console.error(`[version:packages] package-lock verification failed for ${mismatches.length} workspace entries:`);
    for (const mismatch of mismatches) console.error(`  - ${mismatch}`);
    console.error(
      '[version:packages] a missing entry means a package was added without `npm install`; run it, then bump again.',
    );
    process.exit(1);
  }
  console.log(`[version:packages] verified ${manifestLockKeys.length} package-lock workspace versions at ${version}`);
}

// Rewrites the `version` line of every `packages/*` entry in package-lock.json text, leaving every
// other byte as it was.
export function setWorkspaceLockVersions(text: string, version: string): string {
  return mapWorkspaceLockVersionLines(text, (line) => line.replace(/("version": ")[^"]*(")/, `$1${version}$2`));
}

function maskWorkspaceLockVersions(text: string): string {
  return mapWorkspaceLockVersionLines(text, (line) =>
    line.replace(/("version": ")[^"]*(")/, '$1<workspace-version>$2'),
  );
}

function mapWorkspaceLockVersionLines(text: string, mapLine: (line: string) => string): string {
  let inPackages = false;
  let inWorkspaceEntry = false;

  return text
    .split('\n')
    .map((line) => {
      const comparableLine = line.endsWith('\r') ? line.slice(0, -1) : line;
      if (comparableLine === '  "packages": {') {
        inPackages = true;
        return line;
      }
      if (inPackages && /^  }[,]?$/.test(comparableLine)) {
        inPackages = false;
        inWorkspaceEntry = false;
        return line;
      }

      const packageEntryMatch = inPackages ? /^    "([^"]+)": \{$/.exec(comparableLine) : null;
      if (packageEntryMatch !== null) {
        inWorkspaceEntry = workspaceLockKeyPattern.test(packageEntryMatch[1]);
        return line;
      }
      if (!inWorkspaceEntry || !/^      "version": "[^"]*",?$/.test(comparableLine)) return line;
      return mapLine(line);
    })
    .join('\n');
}

if (resolve(process.argv[1] ?? '') === resolve(fileURLToPath(import.meta.url))) main();
