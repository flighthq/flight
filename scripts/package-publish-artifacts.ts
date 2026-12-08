import { cpSync, existsSync, mkdtempSync, readFileSync, rmSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';

type PackageExport = string | null | { [condition: string]: PackageExport } | PackageExport[];
type PackedPackage = { files: { path: string }[] };

export interface PublishArtifactManifest {
  name: string;
  version: string;
  description?: string;
  repository?: { directory?: string };
  main?: string;
  types?: string;
  exports?: PackageExport;
}

export interface PublishArtifactOptions {
  packageDir: string;
  manifest: Readonly<PublishArtifactManifest>;
  rootReadme: string;
  license: string;
  sourceRef: string;
}

interface OriginalFile {
  existed: boolean;
  contents: string;
}

const REPOSITORY_URL = 'https://github.com/flighthq/flight';

export function createPublishedPackageReadme(manifest: Readonly<PublishArtifactManifest>, sourceRef: string): string {
  const directory = manifest.repository?.directory;
  if (directory === undefined) {
    throw new Error(`[publish] ${manifest.name} has no repository.directory for its source link`);
  }

  const description = manifest.description?.trim();
  if (description === undefined || description === '') {
    throw new Error(`[publish] ${manifest.name} has no description for its generated README`);
  }

  return `# ${manifest.name}

${description}

## Install

\`\`\`sh
npm install ${manifest.name}
\`\`\`

Import the supported application-facing API from \`${manifest.name}\`. The \`${manifest.name}/contract\` export is the wider package-to-package contract used to compose Flight itself.

This package is part of the locked-version Flight SDK graph. Applications may instead install and import \`@flighthq/sdk\` when package-level tree shaking is sufficient.

- [Flight project](${REPOSITORY_URL})
- [Source for ${manifest.name}@${manifest.version}](${REPOSITORY_URL}/tree/${sourceRef}/${directory})
- [License](${REPOSITORY_URL}/blob/${sourceRef}/LICENSE.md)
`;
}

/** Checks the archive file list emitted by npm pack --dry-run --json. */
export function getMissingPackedPackageFiles(manifest: Readonly<PublishArtifactManifest>, output: string): string[] {
  const report = JSON.parse(output) as PackedPackage[] | Record<string, PackedPackage>;
  const packed = Array.isArray(report) ? report[0] : report[manifest.name];
  const files = new Set(packed?.files.map(({ path }) => path));
  const requested = ['README.md', 'LICENSE.md', manifest.main, manifest.types, ...exportTargets(manifest.exports)];
  const targets = new Set(requested.flatMap((path) => (path === undefined ? [] : [path.replace(/^\.\//u, '')])));
  return [...targets].filter((path) => !files.has(path));
}

export function getPublishedPackageArtifacts(options: Readonly<PublishArtifactOptions>): ReadonlyMap<string, string> {
  const readme =
    options.manifest.name === '@flighthq/sdk'
      ? options.rootReadme
      : createPublishedPackageReadme(options.manifest, options.sourceRef);
  return new Map([
    [join(options.packageDir, 'README.md'), readme],
    [join(options.packageDir, 'LICENSE.md'), options.license],
  ]);
}

function exportTargets(value: PackageExport | undefined): string[] {
  if (typeof value === 'string') return [value];
  return value == null ? [] : Object.values(value).flatMap(exportTargets);
}

/** Packs in a separate directory so dry-run workers never rewrite the source workspace. */
export async function withStagedPublishPackage<T>(
  options: Readonly<PublishArtifactOptions>,
  action: (directory: string) => Promise<T>,
): Promise<T> {
  const directory = mkdtempSync(join(tmpdir(), 'flight-pack-'));
  try {
    cpSync(options.packageDir, directory, {
      recursive: true,
      filter: (path) => basename(path) !== 'node_modules',
    });
    writeFileSync(join(directory, 'package.json'), `${JSON.stringify(options.manifest, null, 2)}\n`);
    for (const [path, contents] of getPublishedPackageArtifacts({ ...options, packageDir: directory })) {
      writeFileSync(path, contents);
    }
    return await action(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

// npm includes conventional README/LICENSE files even when a manifest's `files` list omits them. Keep
// those files publish-only: rich package notes in the working tree may evolve independently, while the
// tarball always receives current, version-addressed collateral and the exact root license.
export async function withTemporaryPublishArtifacts<T>(
  options: Readonly<PublishArtifactOptions>,
  action: () => Promise<T>,
): Promise<T> {
  const artifacts = getPublishedPackageArtifacts(options);
  const originals = new Map<string, OriginalFile>();

  try {
    for (const [path, contents] of artifacts) {
      originals.set(path, {
        existed: existsSync(path),
        contents: existsSync(path) ? readFileSync(path, 'utf8') : '',
      });
      writeFileSync(path, contents);
    }
    return await action();
  } finally {
    for (const [path, original] of originals) {
      if (original.existed) writeFileSync(path, original.contents);
      else if (existsSync(path)) unlinkSync(path);
    }
  }
}
