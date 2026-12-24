import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { describe, expect, it } from 'vitest';

import {
  createPublishedPackageReadme,
  getMissingPackedPackageFiles,
  getPublishedPackageArtifacts,
  getUnresolvedDistImports,
  SDK_PUBLISHED_DOCS,
  withStagedPublishPackage,
  withTemporaryPublishArtifacts,
} from './package-publish-artifacts.ts';

const sourceRef = '0123456789abcdef0123456789abcdef01234567';
const manifest = {
  name: '@flighthq/example',
  version: '0.4.0-next.42.0123456',
  description: 'A focused example package.',
  repository: { directory: 'packages/example' },
};

describe('package publish artifacts', () => {
  it('generates a minimal leaf README tied to the exact artifact source', () => {
    const readme = createPublishedPackageReadme(manifest, sourceRef);

    expect(readme).toContain('# @flighthq/example');
    expect(readme).toContain('npm install @flighthq/example');
    expect(readme).toContain('@flighthq/example/contract');
    expect(readme).toContain(`https://github.com/flighthq/flight/tree/${sourceRef}/packages/example`);
    expect(readme).toContain(`https://github.com/flighthq/flight/blob/${sourceRef}/LICENSE.md`);
  });

  it('leaves the contract lane out of the README of a package that has none', () => {
    const readme = createPublishedPackageReadme({ ...manifest, exports: { '.': './dist/index.js' } }, sourceRef);

    expect(readme).toContain('application-facing API from `@flighthq/example`.');
    expect(readme).not.toContain('/contract');
  });

  it('names each dist import that a consumer could not resolve', () => {
    const packageDir = mkdtempSync(join(tmpdir(), 'flight-dist-imports-'));
    const lanes = new Map([['@flighthq/other', { '.': './dist/index.js', './contract': './dist/contract.js' }]]);
    try {
      expect(getUnresolvedDistImports(packageDir, lanes)).toEqual(['dist (not built)']);
      mkdirSync(join(packageDir, 'dist', 'wasm'), { recursive: true });
      const write = (path: string, text: string) => writeFileSync(join(packageDir, 'dist', path), text);
      write('wasm/bytes.js', 'export const bytes = 1;\n');
      write(
        'index.js',
        "// import './comment.js';\nimport { x } from 'external';\nimport {\n  a,\n} from './wasm/glue.js';\nexport * from './wasm/bytes.js';\n",
      );
      write('index.test.js', "import './testOnly.js';\n");
      expect(getUnresolvedDistImports(packageDir, lanes)).toEqual(['dist/index.js -> ./wasm/glue.js']);
      write('wasm/glue.js', "import '../index.js';\n");
      write('index.d.ts', 'export declare const a: import("@flighthq/other/contract").A;\n');
      expect(getUnresolvedDistImports(packageDir, lanes)).toEqual([]);
      write('index.d.ts', 'export declare const a: import("@flighthq/other/types.ts").A;\n');
      expect(getUnresolvedDistImports(packageDir, lanes)).toEqual(['dist/index.d.ts -> @flighthq/other/types.ts']);
    } finally {
      rmSync(packageDir, { recursive: true, force: true });
    }
  });

  it('uses the root README for the aggregate SDK package', () => {
    const artifacts = getPublishedPackageArtifacts({
      packageDir: '/tmp/sdk',
      manifest: { ...manifest, name: '@flighthq/sdk', repository: { directory: 'packages/sdk' } },
      rootReadme: '# Flight\n',
      license: 'license text\n',
      sourceRef,
    });

    expect(artifacts.get('/tmp/sdk/README.md')).toBe('# Flight\n');
    expect(artifacts.get('/tmp/sdk/LICENSE.md')).toBe('license text\n');
  });

  it('reads npm pack reports in both array and package-keyed formats', () => {
    const packManifest = { ...manifest, main: './index.js', types: 'index.d.ts' };
    const packed = { files: ['LICENSE.md', 'README.md', 'index.js'].map((path) => ({ path })) };
    const otherPackage = { files: [...packed.files, { path: 'index.d.ts' }] };
    for (const report of [[packed], { '@flighthq/other': otherPackage, [manifest.name]: packed }]) {
      expect(getMissingPackedPackageFiles(packManifest, JSON.stringify(report))).toEqual(['index.d.ts']);
    }
  });

  it('requires the SDK to carry its API map and cookbook', () => {
    const sdkManifest = { ...manifest, name: '@flighthq/sdk', main: './index.js' };
    const base = ['LICENSE.md', 'README.md', 'index.js'];
    const packed = (paths: readonly string[]) => JSON.stringify([{ files: paths.map((path) => ({ path })) }]);

    expect(getMissingPackedPackageFiles(sdkManifest, packed(base))).toEqual([...SDK_PUBLISHED_DOCS]);
    expect(getMissingPackedPackageFiles(sdkManifest, packed([...base, ...SDK_PUBLISHED_DOCS]))).toEqual([]);
    expect(getMissingPackedPackageFiles({ ...manifest, main: './index.js' }, packed(base))).toEqual([]);
  });

  it('restores an existing README and removes publish-only files after failure', async () => {
    const directory = mkdtempSync(join(tmpdir(), 'flight-publish-artifacts-'));
    const readmePath = join(directory, 'README.md');
    const licensePath = join(directory, 'LICENSE.md');
    writeFileSync(readmePath, 'developer notes\n');

    try {
      await expect(
        withTemporaryPublishArtifacts(
          {
            packageDir: directory,
            manifest,
            rootReadme: '# Flight\n',
            license: 'license text\n',
            sourceRef,
          },
          async () => {
            expect(readFileSync(readmePath, 'utf8')).toContain('npm install @flighthq/example');
            expect(readFileSync(licensePath, 'utf8')).toBe('license text\n');
            throw new Error('publish failed');
          },
        ),
      ).rejects.toThrow('publish failed');

      expect(readFileSync(readmePath, 'utf8')).toBe('developer notes\n');
      expect(() => readFileSync(licensePath, 'utf8')).toThrow();
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  });

  it('checks the staged npm tarball while keeping the source package untouched', { timeout: 30_000 }, async () => {
    const directory = mkdtempSync(join(tmpdir(), 'flight-pack-artifacts-'));
    const packManifest = {
      ...manifest,
      exports: { '.': { default: './index.js' }, './contract': { default: './contract.js' } },
      files: ['index.js'],
      main: 'index.js',
    };
    const manifestPath = join(directory, 'package.json');
    const original = `${JSON.stringify({ ...packManifest, dependencies: { '@flighthq/host': '*' } }, null, 2)}\n`;
    const stagedManifest = { ...packManifest, dependencies: { '@flighthq/host': packManifest.version } };
    writeFileSync(manifestPath, original);
    writeFileSync(join(directory, 'index.js'), 'export {};\n');

    try {
      const stagingDirectory = await withStagedPublishPackage(
        {
          packageDir: directory,
          manifest: stagedManifest,
          rootReadme: '# Flight\n',
          license: 'license text\n',
          sourceRef,
        },
        async (stage) => {
          expect(readFileSync(manifestPath, 'utf8')).toBe(original);
          expect(existsSync(join(directory, 'README.md'))).toBe(false);
          expect(existsSync(join(directory, 'LICENSE.md'))).toBe(false);
          expect(JSON.parse(readFileSync(join(stage, 'package.json'), 'utf8')).dependencies).toEqual(
            stagedManifest.dependencies,
          );
          const output = execFileSync('npm', ['pack', '--dry-run', '--json', '--ignore-scripts', '--offline'], {
            cwd: stage,
            encoding: 'utf8',
          });
          type PackedPackage = { files: { path: string }[] };
          const report = JSON.parse(output) as PackedPackage[] | Record<string, PackedPackage>;
          const packed = Array.isArray(report) ? report[0] : report[packManifest.name];
          expect(packed?.files.map((file) => file.path).sort()).toEqual([
            'LICENSE.md',
            'README.md',
            'index.js',
            'package.json',
          ]);
          expect(getMissingPackedPackageFiles(packManifest, output)).toEqual(['contract.js']);
          return stage;
        },
      );
      expect(existsSync(stagingDirectory)).toBe(false);
      expect(readFileSync(manifestPath, 'utf8')).toBe(original);
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  });
});
