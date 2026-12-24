import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

import { describe, expect, it } from 'vitest';

const root = join(import.meta.dirname, '..');
const readme = readFileSync(join(root, 'README.md'), 'utf8');
const hostProbeReadme = readFileSync(join(root, 'tools/host-probe/README.md'), 'utf8');
const hostTauriManifest = JSON.parse(readFileSync(join(root, 'packages/host-tauri/package.json'), 'utf8')) as {
  description?: string;
};

describe('root README contracts', () => {
  it('uses a package-count statement that remains true for the current graph', () => {
    const packageCount = readdirSync(join(root, 'packages'), { withFileTypes: true }).filter(
      (entry) => entry.isDirectory() && existsSync(join(root, 'packages', entry.name, 'package.json')),
    ).length;

    expect(packageCount).toBeGreaterThan(150);
    expect(readme).toContain('more than 150 packages');
    expect(readme).toContain('more than 150 independently importable, publishable packages');
    expect(readme).not.toMatch(/\b149\b/);
  });

  it('keeps the application-loop example wired to the explicit web host', () => {
    const animationSection = readme.slice(readme.indexOf('### Animation'), readme.indexOf('### Interaction'));
    const startIndex = animationSection.indexOf('startAppLoop(webHostLoop, webHostLifecycle, loop);');

    expect(readme).toContain('npm install @flighthq/sdk @flighthq/host-web');
    expect(animationSection).toContain("import { webHostLoop, webHostLifecycle } from '@flighthq/host-web';");
    expect(startIndex).toBeGreaterThan(-1);
  });

  it('documents native integrations as explicit Host values', () => {
    expect(readme).toContain('Platform `Host` values are explicit.');
    expect(readme).toContain('construct `tauriHost` or `capacitorHost`');
    expect(readme).not.toContain('Web implementations are available by default');
    expect(readme).not.toContain('Platform implementations are registered explicitly.');

    expect(hostProbeReadme).toContain('constructs `tauriHost`');
    expect(hostProbeReadme).toContain('constructs `capacitorHost`');
    for (const platform of ['Tauri', 'Capacitor']) {
      const removedRegistrar = `register${platform}Backends`;
      expect(readme).not.toContain(removedRegistrar);
      expect(hostProbeReadme).not.toContain(removedRegistrar);
    }
    expect(hostProbeReadme).not.toMatch(/\b(?:before and after registration|during registration)\b/u);
    expect(hostTauriManifest.description).toBe('Dependency-injected Tauri Host providers over a minimal TauriApi');
  });

  it('states the packed colour format and its packing helpers beside the first colour literal', () => {
    // The first colour literal in code, not in a comment.
    const firstLiteral = readme.search(/^(?![ \t]*\/\/).*0x[0-9a-f]{8}\b/mu);
    const before = readme.slice(readme.lastIndexOf('```ts', firstLiteral), firstLiteral);

    expect(firstLiteral).toBeGreaterThan(-1);
    expect(before).toContain('0xRRGGBBAA');
    expect(before).toContain('packColor(r, g, b, a)');
    expect(before).toContain('packOpaqueColor(0xRRGGBB)');
  });

  it('registers shape bounds wherever the interaction sample hit-tests a shape', () => {
    const interaction = readme.slice(readme.indexOf('### Interaction'), readme.indexOf('### Sound'));

    expect(interaction).toContain('registerDefaultHitTests();');
    expect(interaction).toContain('registerDefaultShapeBoundsCommands();');
  });

  it('documents the plain-text API map at the path the SDK publishes it', () => {
    const sdkManifest = JSON.parse(readFileSync(join(root, 'packages/sdk/package.json'), 'utf8')) as {
      files: string[];
    };

    expect(readme).toContain('`node_modules/@flighthq/sdk/docs/`');
    expect(sdkManifest.files).toContain('docs');
    for (const file of ['api.txt', 'needs.txt', 'features.txt', 'cookbook/']) {
      expect(readme).toContain(`| \`${file}\` |`);
      expect(existsSync(join(root, 'packages/sdk/docs', file))).toBe(true);
    }
  });

  it('carries a pre-1.0 stability statement naming where changes are recorded', () => {
    const stability = readme.slice(readme.indexOf('## Stability'), readme.indexOf('## Engineering Confidence'));

    expect(stability).toContain('Flight is pre-1.0.');
    expect(stability).toContain('any minor release');
    expect(stability).toContain('https://github.com/flighthq/flight/releases');
  });
});
