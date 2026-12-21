import type { SdkDocsPackage } from './sdk-docs.ts';
import {
  createSdkDocsFiles,
  findSdkNeedsProblems,
  formatSdkApiIndex,
  formatSdkFeatureLookup,
  formatSdkNeeds,
  SDK_NEEDS,
} from './sdk-docs.ts';

const packages: readonly SdkDocsPackage[] = [
  {
    name: '@flighthq/haptics',
    description: 'Haptic feedback (vibrate, impact)',
    functions: [
      {
        name: 'vibrateDevice',
        signatures: ['vibrateDevice(hostHaptics: Readonly<HostHapticsCapability>, durationMs: number): boolean'],
      },
    ],
  },
  {
    name: '@flighthq/host-web',
    description: 'Explicit Web Host providers',
    functions: [
      {
        name: 'createWebInputIngressSource',
        signatures: ['createWebInputIngressSource(target: EventTarget,\n  pixelRatio: number = 1): Source'],
      },
    ],
  },
  { name: '@flighthq/zzz-new', description: 'A package no area lists yet', functions: [] },
];
const sdkPackageNames = new Set(['@flighthq/haptics', '@flighthq/zzz-new']);

describe('createSdkDocsFiles', () => {
  it('produces the three generated files', () => {
    const files = createSdkDocsFiles({ packages, sdkPackageNames, featureLookupMarkdown: '' });

    expect([...files.keys()].sort()).toEqual(['api.txt', 'features.txt', 'needs.txt']);
  });
});

describe('findSdkNeedsProblems', () => {
  it('names a needs entry whose function no package exports', () => {
    expect(findSdkNeedsProblems(packages, [{ need: 'Vibrate', functions: ['vibrateDevice', 'shakeDevice'] }])).toEqual([
      'needs.txt "Vibrate" names shakeDevice, which no package exports publicly',
    ]);
  });

  it('accepts the shipped needs table against its own function names', () => {
    const named = SDK_NEEDS.flatMap((need) => need.functions);
    const everyFunction: SdkDocsPackage = {
      name: '@flighthq/all',
      description: '',
      functions: named.map((name) => ({ name, signatures: [`${name}(): void`] })),
    };
    expect(findSdkNeedsProblems([everyFunction])).toEqual([]);
  });
});

describe('formatSdkApiIndex', () => {
  const index = formatSdkApiIndex(packages, sdkPackageNames);

  it('groups packages by area, with unlisted ones under Other and non-barrel ones marked', () => {
    expect(index).toMatch(/Platform and device\n {2}haptics +Haptic feedback \(vibrate, impact\)\n/u);
    expect(index).toMatch(/host-web +Explicit Web Host providers \[own install\]/u);
    expect(index).toMatch(/Other\n {2}zzz-new +A package no area lists yet\n/u);
  });

  it('lists each function on one line prefixed by its package, with where to import it from', () => {
    expect(index).toContain('@flighthq/haptics (import from @flighthq/sdk or @flighthq/haptics)\n');
    expect(index).toContain(
      'haptics: vibrateDevice(hostHaptics: Readonly<HostHapticsCapability>, durationMs: number): boolean\n',
    );
    expect(index).toContain('@flighthq/host-web (import from @flighthq/host-web)\n');
    expect(index).toContain(
      'host-web: createWebInputIngressSource(target: EventTarget, pixelRatio: number = 1): Source\n',
    );
    expect(index).not.toContain('@flighthq/zzz-new (');
  });

  it('states the packed colour format and names the packing helpers', () => {
    expect(index).toContain('0xRRGGBBAA');
    expect(index).toContain('packColor(r, g, b, a)');
    expect(index).toContain('packOpaqueColor(0xRRGGBB)');
  });
});

describe('formatSdkFeatureLookup', () => {
  it('renders the table rows as plain text without links, code marks or escaped pipes', () => {
    const text = formatSdkFeatureLookup(
      [
        '# Feature Lookup',
        '',
        '| Feature | Package(s) | Backend | Notes |',
        '| --- | --- | --- | --- |',
        '| Bloom | `effects` (BloomEffect) | canvas, gl | See [spec](spec.md) and `a \\| b` |',
        '| Tween | `tween` | headless |  |',
      ].join('\n'),
    );

    expect(text).toContain(
      'Bloom\n  Package(s): effects (BloomEffect)\n  Backend: canvas, gl\n  Notes: See spec and a | b\n',
    );
    expect(text.endsWith('Tween\n  Package(s): tween\n  Backend: headless\n')).toBe(true);
    expect(text).not.toContain('`');
    expect(text).not.toContain('](');
  });
});

describe('formatSdkNeeds', () => {
  it('lists each need with its wrapped note and the signatures of its functions', () => {
    const text = formatSdkNeeds(packages, sdkPackageNames, [
      { need: 'Vibrate', note: 'Pass webHostHaptics. '.repeat(8), functions: ['vibrateDevice', 'missing'] },
      { need: 'Read pointers', functions: ['createWebInputIngressSource'] },
    ]);

    expect(text).toContain('Vibrate\n  Pass webHostHaptics.');
    expect(text.split('\n').every((line) => line.length <= 104 || line.includes('('))).toBe(true);
    expect(text).toContain(
      '  haptics: vibrateDevice(hostHaptics: Readonly<HostHapticsCapability>, durationMs: number): boolean\n',
    );
    expect(text).toContain('  missing (missing from the public API)\n');
    expect(text).toContain(
      '  host-web: createWebInputIngressSource(target: EventTarget, pixelRatio: number = 1): Source [own install]\n',
    );
  });
});
