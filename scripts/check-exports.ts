import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import pc from 'picocolors';

import {
  getGeneratedExportLane,
  getModulePublishedValueExports,
  getModuleValueExports,
  isTestSupportSource,
} from './export-lane-source.ts';

const rootFlagIndex = process.argv.indexOf('--root');
const rootArgument = rootFlagIndex === -1 ? undefined : process.argv[rootFlagIndex + 1];
if (rootFlagIndex !== -1 && rootArgument === undefined) throw new Error('--root requires a path');
const ROOT =
  rootArgument === undefined ? resolve(dirname(fileURLToPath(import.meta.url)), '..') : resolve(rootArgument);
const PACKAGES_DIR = join(ROOT, 'packages');
const FIX = process.argv.includes('--fix');

const GOVERNED_PACKAGES = [
  'abc',
  'accessibility',
  'adjustments',
  'animation',
  'app',
  'assets',
  'audio',
  'audio-effects',
  'binpack',
  'bitmap',
  'bitmapfont',
  'bitmapfont-formats',
  'bitmaptext',
  'buffer',
  'camera',
  'camera-controls',
  'capture',
  'clip',
  'clipboard',
  'clock',
  'collision',
  'color',
  'command',
  'compression',
  'connectivity',
  'debug',
  'device',
  'dialog',
  'easing',
  'effects',
  'effects-canvas',
  'effects-gl',
  'effects-wgpu',
  'encoding',
  'entity',
  'filesystem',
  'flow',
  'font',
  'font-formats',
  'geolocation',
  'geometry',
  'gizmo',
  'glyphatlas',
  'gui',
  'haptics',
  'host',
  'host-capacitor',
  'host-electron',
  'host-tauri',
  'host-web',
  'image',
  'image-codec',
  'importdiagnostics',
  'input',
  'interaction',
  'intl',
  'ipc',
  'keyboard',
  'layout',
  'lifecycle',
  'lighting',
  'loader',
  'log',
  'materials',
  'math',
  'media',
  'media-web',
  'mediasession',
  'menu',
  'meshgeometry',
  'midi',
  'motionpath',
  'movieclip',
  'net',
  'node',
  'notification',
  'particleemitter',
  'particles',
  'particles-formats',
  'path',
  'path-boolean',
  'path-formats',
  'permissions',
  'physics2d',
  'physics2d-abi',
  'physics3d',
  'physics3d-abi',
  'picking',
  'platform',
  'power',
  'preferences',
  'protocol',
  'quadbatch',
  'registry',
  'requirement-catalog',
  'requirement-codegen',
  'render',
  'render-gl',
  'render-wgpu',
  'requirements',
  'resource',
  'scene-document',
  'scene2d',
  'scene2d-canvas',
  'scene2d-dom',
  'scene2d-formats',
  'scene2d-gl',
  'scene2d-resources',
  'scene2d-wgpu',
  'scene3d',
  'scene3d-formats',
  'scene3d-gl',
  'scene3d-resources',
  'scene3d-wgpu',
  'screen',
  // sdk is the aggregate barrel, not an owner lane. Its root package re-exports and one-line
  // per-package subpath barrels are derived and enforced by check-sdk-subpaths.ts.
  'selection',
  'sensors',
  'shading',
  'shape',
  'shape-formats',
  'share',
  'shell',
  'shortcut',
  'signals',
  'skeleton2d',
  'skeleton2d-formats',
  'skeleton3d',
  'snapshot',
  'socket',
  'spatial',
  'spring',
  'spritesheet',
  'spritesheet-formats',
  'statechart',
  'statusbar',
  'surface',
  'swf',
  'text',
  'text-markup',
  'textbidi',
  'textformat',
  'textinput',
  'textlayout',
  'textsegment',
  'textshaper',
  'texture',
  'texture-formats',
  'textureatlas',
  'textureatlas-formats',
  'tilemap',
  'tilemap-formats',
  'timeline',
  'tokens',
  'tool-capture',
  'tool-pipeline',
  'tool-registry',
  'tray',
  'trianglebatch',
  'tween',
  'updater',
  'useragent',
  'velocity',
  'video',
  'webcam',
  'xml',
];

const PROTECTED_PATTERNS: { pattern: RegExp; label: string }[] = [
  { pattern: /^initialize\w+/, label: 'initialize*' },
  { pattern: /^populate\w+/, label: 'populate*' },
  { pattern: /ForTest$/, label: '*ForTest' },
  { pattern: /^set\w+Guard$/, label: 'set*Guard' },
  { pattern: /^report\w+/, label: 'report*' },
  { pattern: /^compile\w+/, label: 'compile*' },
  { pattern: /^create\w+Runtime$/, label: 'create*Runtime' },
  { pattern: /^get\w+Runtime$/, label: 'get*Runtime' },
];

function matchesPrefix(name: string, prefixes: ReadonlySet<string>): boolean {
  for (const prefix of prefixes) if (name.startsWith(prefix)) return true;
  return false;
}

function classifierSaysProtected(name: string): boolean {
  return PROTECTED_PATTERNS.some((p) => p.pattern.test(name));
}

// ── Minimal exports.yml parser ───────────────────────────────────────
// Handles: top-level keys, string list items, and `file:` object items.
// No full YAML parser needed for this shape.

interface ExportsPolicy {
  forcePublic: Set<string>;
  forceProtected: Set<string>;
  exclude: Set<string>;
  publicFiles: Set<string>;
  protectedFiles: Set<string>;
  excludeFiles: Set<string>;
  // `- prefix: foo` — a lane rule for a whole naming family. The alternative for a family of any size
  // is one line per name, and such a list only stays true while every future member is remembered; the
  // one that is forgotten rejoins the lane silently, which is the failure the rule was written to stop.
  // A prefix matching nothing is reported as a stale rule, so this cannot rot in the other direction.
  publicPrefixes: Set<string>;
  protectedPrefixes: Set<string>;
  excludePrefixes: Set<string>;
}

function parseExportsYml(content: string): ExportsPolicy {
  const policy: ExportsPolicy = {
    forcePublic: new Set(),
    forceProtected: new Set(),
    exclude: new Set(),
    publicFiles: new Set(),
    protectedFiles: new Set(),
    excludeFiles: new Set(),
    publicPrefixes: new Set(),
    protectedPrefixes: new Set(),
    excludePrefixes: new Set(),
  };

  const laneMap: Record<string, { symbols: Set<string>; files: Set<string>; prefixes: Set<string> }> = {
    public: { symbols: policy.forcePublic, files: policy.publicFiles, prefixes: policy.publicPrefixes },
    protected: {
      symbols: policy.forceProtected,
      files: policy.protectedFiles,
      prefixes: policy.protectedPrefixes,
    },
    exclude: { symbols: policy.exclude, files: policy.excludeFiles, prefixes: policy.excludePrefixes },
  };

  let currentLane: { symbols: Set<string>; files: Set<string>; prefixes: Set<string> } | null = null;

  for (const raw of content.split(/\r?\n/)) {
    const line = raw.replace(/#.*$/, '').trimEnd();
    if (line.trim() === '') continue;

    const keyMatch = line.match(/^(\w+):\s*$/);
    if (keyMatch) {
      currentLane = laneMap[keyMatch[1]] ?? null;
      continue;
    }

    const itemMatch = line.match(/^\s+-\s+(.+)/);
    if (itemMatch && currentLane) {
      const value = itemMatch[1].trim();
      const prefixMatch = value.match(/^prefix:\s*(.+)/);
      if (prefixMatch) {
        currentLane.prefixes.add(prefixMatch[1].trim());
        continue;
      }
      const fileMatch = value.match(/^file:\s*(.+)/);
      if (fileMatch) {
        const filePath = fileMatch[1]
          .trim()
          .replace(/^src\//, '')
          .replace(/\.ts$/, '');
        currentLane.files.add(filePath);
      } else {
        currentLane.symbols.add(value);
      }
    }
  }

  return policy;
}

function loadExportsYml(pkgDir: string): ExportsPolicy {
  const ymlPath = join(pkgDir, 'exports.yml');
  if (!existsSync(ymlPath)) {
    return {
      forcePublic: new Set(),
      forceProtected: new Set(),
      exclude: new Set(),
      publicFiles: new Set(),
      protectedFiles: new Set(),
      excludeFiles: new Set(),
      publicPrefixes: new Set(),
      protectedPrefixes: new Set(),
      excludePrefixes: new Set(),
    };
  }
  return parseExportsYml(readFileSync(ymlPath, 'utf8'));
}

// ── Source discovery ─────────────────────────────────────────────────

function getSourceModules(srcDir: string): string[] {
  return readdirSync(srcDir)
    .filter(
      (f) =>
        f.endsWith('.ts') && !f.endsWith('.test.ts') && !f.endsWith('.d.ts') && f !== 'index.ts' && f !== 'contract.ts',
    )
    .filter((fileName) => !isTestSupportSource(readFileSync(join(srcDir, fileName), 'utf8'), join(srcDir, fileName)))
    .map((f) => f.replace('.ts', ''))
    .sort();
}

interface ModuleExports {
  module: string;
  names: string[];
  publishedNames: string[];
}

function getExportsByModule(srcDir: string): ModuleExports[] {
  const modules = getSourceModules(srcDir);
  const result: ModuleExports[] = [];
  for (const mod of modules) {
    const filePath = join(srcDir, mod + '.ts');
    const nested = getNestedValueExports(filePath, srcDir);
    const published = getModulePublishedValueExports(filePath);
    const names = [
      ...new Set([...getModuleValueExports(filePath), ...published.filter((n) => nested.has(n)), ...nested]),
    ];
    if (names.length > 0) result.push({ module: mod, names, publishedNames: [...new Set([...published, ...nested])] });
  }
  const ownedNames = new Set(result.flatMap(({ names }) => names));
  for (const moduleExports of result) {
    moduleExports.publishedNames = moduleExports.publishedNames.filter((name) => ownedNames.has(name));
  }
  return result;
}

// A top-level module owns the values declared in the subdirectory files it re-exports (`src/types/**` behind
// `types.ts`), because only top-level files are lane modules: a constant declared in `types/Node2D.ts` reaches
// the lanes through `types.ts` and nowhere else. Sibling top-level modules are scanned on their own.
function getNestedValueExports(filePath: string, srcDir: string, visited = new Set<string>()): Set<string> {
  const names = new Set<string>();
  if (!existsSync(filePath) || visited.has(filePath)) return names;
  visited.add(filePath);
  const src = readFileSync(filePath, 'utf8');
  for (const m of src.matchAll(/export\s*(\*|\{[^}]*\})\s*from\s*'(\.\/[^']+)'/g)) {
    const target = resolve(dirname(filePath), m[2]);
    if (dirname(target) === srcDir) continue;
    const listed =
      m[1] === '*'
        ? null
        : new Set(
            m[1]
              .slice(1, -1)
              .split(',')
              .map((item) => item.trim()),
          );
    for (const name of [...getModuleValueExports(target), ...getNestedValueExports(target, srcDir, visited)]) {
      if (listed === null || listed.has(name)) names.add(name);
    }
  }
  return names;
}

// ── Classification ───────────────────────────────────────────────────

type Lane = 'public' | 'protected' | 'exclude';

interface Classification {
  lane: Lane;
  module: string;
  source: string;
}

function classifyExports(exportsByModule: ModuleExports[], policy: ExportsPolicy): Map<string, Classification> {
  const classification = new Map<string, Classification>();

  for (const { module: mod, names } of exportsByModule) {
    const moduleExcluded = policy.excludeFiles.has(mod);
    const moduleProtected = policy.protectedFiles.has(mod);
    const modulePublic = policy.publicFiles.has(mod);

    for (const name of names) {
      let lane: Lane;
      let source: string;

      if (policy.exclude.has(name)) {
        lane = 'exclude';
        source = 'exports.yml';
      } else if (policy.forceProtected.has(name)) {
        lane = 'protected';
        source = 'exports.yml';
      } else if (policy.forcePublic.has(name)) {
        lane = 'public';
        source = 'exports.yml';
      } else if (matchesPrefix(name, policy.excludePrefixes)) {
        lane = 'exclude';
        source = 'exports.yml (prefix)';
      } else if (matchesPrefix(name, policy.protectedPrefixes)) {
        lane = 'protected';
        source = 'exports.yml (prefix)';
      } else if (matchesPrefix(name, policy.publicPrefixes)) {
        lane = 'public';
        source = 'exports.yml (prefix)';
      } else if (moduleExcluded) {
        lane = 'exclude';
        source = 'exports.yml (file)';
      } else if (moduleProtected) {
        lane = 'protected';
        source = 'exports.yml (file)';
      } else if (modulePublic) {
        lane = 'public';
        source = 'exports.yml (file)';
      } else if (classifierSaysProtected(name)) {
        lane = 'protected';
        source = 'classifier';
      } else {
        lane = 'public';
        source = 'default';
      }

      const existing = classification.get(name);
      if (existing && existing.lane !== 'exclude' && lane === 'exclude') {
        continue;
      }
      classification.set(name, { lane, module: mod, source });
    }
  }

  return classification;
}

function classifyGeneratedExports(
  exportsByModule: ModuleExports[],
  contractNames: ReadonlySet<string>,
  publicNames: ReadonlySet<string>,
): Map<string, Classification> {
  const classification = new Map<string, Classification>();
  for (const { module, names } of exportsByModule) {
    for (const name of names) {
      classification.set(name, {
        lane: getGeneratedExportLane(name, contractNames, publicNames),
        module,
        source: 'generated Rust lane',
      });
    }
  }
  return classification;
}

// ── Parse current file state ─────────────────────────────────────────

function getModulesFromFile(filePath: string): Set<string> | null {
  if (!existsSync(filePath)) return null;
  const src = readFileSync(filePath, 'utf8');
  const modules = new Set<string>();
  for (const m of src.matchAll(/export \* from '\.\/([^']+)'/g)) modules.add(withoutTypeScriptExtension(m[1]));
  for (const m of src.matchAll(/export\s*\{[^}]*\}\s*from\s*'\.\/([^']+)'/g)) {
    modules.add(withoutTypeScriptExtension(m[1]));
  }
  return modules;
}

function withoutTypeScriptExtension(moduleSpecifier: string): string {
  return moduleSpecifier.replace(/\.ts$/, '');
}

function getExportNamesFromFile(
  filePath: string,
  srcDir: string,
  expandContract = false,
  visited = new Set<string>(),
): Set<string> | 'all' | null {
  if (!existsSync(filePath)) return null;
  if (visited.has(filePath)) return new Set();
  visited.add(filePath);
  const src = readFileSync(filePath, 'utf8');
  const names = new Set(getModulePublishedValueExports(filePath));

  for (const m of src.matchAll(/export\s*\{([^}]+)\}/g)) {
    for (const item of m[1].split(',')) {
      if (item.includes('type ')) continue;
      const name = item
        .trim()
        .split(/\s+as\s+/)
        .pop()!
        .trim();
      if (name && name !== 'type') names.add(name);
    }
  }

  for (const m of src.matchAll(/export \* from '\.\/([^']+)'/g)) {
    const moduleName = withoutTypeScriptExtension(m[1]);
    if (moduleName === 'contract' && !expandContract) return 'all';
    const fp = join(srcDir, moduleName + '.ts');
    const nestedNames = getExportNamesFromFile(fp, srcDir, true, visited);
    if (nestedNames === null || nestedNames === 'all') return nestedNames;
    for (const name of nestedNames) names.add(name);
  }

  return names;
}

function getTypeOnlyExportStatements(filePath: string): string[] {
  if (!existsSync(filePath)) return [];
  return [...readFileSync(filePath, 'utf8').matchAll(/^export type [^;]*;/gms)].map((m) => m[0]);
}

function hasGeneratedRustProvenance(filePath: string): boolean {
  return existsSync(filePath) && readFileSync(filePath, 'utf8').startsWith('// Generated from crates/flight-');
}

function getIndexDuplicateNames(filePath: string, srcDir: string): string[] {
  if (!existsSync(filePath)) return [];
  const src = readFileSync(filePath, 'utf8');
  const seen = new Set<string>();
  const duplicates = new Set<string>();

  for (const m of src.matchAll(/export\s*\{([^}]+)\}/g)) {
    for (const item of m[1].split(',')) {
      if (item.includes('type ')) continue;
      const name = item
        .trim()
        .split(/\s+as\s+/)
        .pop()!
        .trim();
      if (!name || name === 'type') continue;
      if (seen.has(name)) duplicates.add(name);
      seen.add(name);
    }
  }

  for (const m of src.matchAll(/export \* from '\.\/([^']+)'/g)) {
    const fp = join(srcDir, withoutTypeScriptExtension(m[1]) + '.ts');
    for (const n of getModuleValueExports(fp)) {
      if (seen.has(n)) duplicates.add(n);
      seen.add(n);
    }
  }

  return [...duplicates].sort();
}

// ── Generate file content ────────────────────────────────────────────

// ★ A MODULE CARRYING AN EXCLUDED NAME GETS A NAMED LIST, NOT `export *`, AND THAT IS THE WHOLE
// POINT OF THIS FUNCTION'S SHAPE. `export *` re-exports a module WHOLE, so it cannot express "every
// name here except that one": an exclusion on a module that keeps any other name used to be accepted
// by the policy, counted in the summary, and then published anyway. The gate could not see it either,
// because it compared contract.ts by MODULE while comparing index.ts by NAME — so the surface read
// clean while carrying the excluded name. Measured on host-electron: the gate printed "both files
// match (240 total, 154 public, 85 protected, 1 excluded)" while the contract lane still exported all
// 240, the excluded one included.
//
// The wildcard is kept where nothing is excluded, because it is the more durable spelling: a new
// export joins the lane without an edit here. The named list is the price of an exclusion, paid only
// by the modules that actually declare one.
function generateContract(
  exportsByModule: ModuleExports[],
  classification: Map<string, Classification>,
  skippedModules: ReadonlySet<string> = new Set(),
): string {
  const lines: string[] = [];

  for (const { module: mod, names, publishedNames } of exportsByModule) {
    if (skippedModules.has(mod)) continue;
    const owned = names.filter((n) => classification.get(n)?.module === mod);
    const laneNames = owned.filter((n) => classification.get(n)?.lane !== 'exclude');
    if (laneNames.length === 0) continue;

    const wildcardPublishesOnlyContractNames = publishedNames.every(
      (name) => classification.get(name)?.lane !== 'exclude',
    );
    if (laneNames.length === owned.length && wildcardPublishesOnlyContractNames) {
      lines.push(`export * from './${mod}.ts';`);
      continue;
    }
    lines.push('export {');
    for (const n of laneNames) lines.push(`  ${n},`);
    lines.push(`} from './${mod}.ts';`);
  }

  return lines.join('\n') + '\n';
}

function generateIndex(
  exportsByModule: ModuleExports[],
  classification: Map<string, Classification>,
  skippedModules: ReadonlySet<string> = new Set(),
): string {
  const lines: string[] = [];

  for (const { module: mod, names, publishedNames } of exportsByModule) {
    if (skippedModules.has(mod)) continue;
    const publicNames = names.filter((n) => {
      const c = classification.get(n);
      return c?.lane === 'public' && c.module === mod;
    });
    if (publicNames.length === 0) continue;

    const owned = names.filter((n) => classification.get(n)?.module === mod);
    const nonExcluded = owned.filter((n) => classification.get(n)?.lane !== 'exclude');
    const allNonExcludedPublic = nonExcluded.every((n) => classification.get(n)?.lane === 'public');

    // `export *` is only sound when the module has NOTHING to omit. The earlier condition asked whether
    // every NON-EXCLUDED name was public, which is true of a module that is entirely public AND of one
    // whose remainder is public after exclusions — and in the second case the wildcard republishes the
    // excluded names anyway. Measured: host-electron re-published all 84 `populateElectronHost*` helpers
    // on the public lane the moment they were excluded, because each module's survivors were all public.
    const wildcardPublishesOnlyPublicNames = publishedNames.every(
      (name) => classification.get(name)?.lane === 'public',
    );
    if (
      allNonExcludedPublic &&
      nonExcluded.length === publicNames.length &&
      owned.length === nonExcluded.length &&
      wildcardPublishesOnlyPublicNames
    ) {
      lines.push(`export * from './${mod}.ts';`);
    } else {
      lines.push('export {');
      for (const n of publicNames) lines.push(`  ${n},`);
      lines.push(`} from './${mod}.ts';`);
    }
  }

  return lines.join('\n') + '\n';
}

// ── Validation ───────────────────────────────────────────────────────

function validatePolicy(policy: ExportsPolicy, allExports: Set<string>): string[] {
  const warnings: string[] = [];
  for (const name of policy.forcePublic) {
    if (!allExports.has(name)) warnings.push(`public override '${name}' not found in source exports`);
  }
  for (const name of policy.forceProtected) {
    if (!allExports.has(name)) warnings.push(`protected override '${name}' not found in source exports`);
  }
  for (const name of policy.exclude) {
    if (!allExports.has(name)) warnings.push(`exclude '${name}' not found in source exports`);
  }
  // A prefix that matches nothing is a rule describing a family that no longer exists. Reported for the
  // same reason a stale exact name is: the list has to keep describing the tree, not merely excuse it.
  for (const [lane, prefixes] of [
    ['public', policy.publicPrefixes],
    ['protected', policy.protectedPrefixes],
    ['exclude', policy.excludePrefixes],
  ] as const) {
    for (const prefix of prefixes) {
      if (![...allExports].some((name) => name.startsWith(prefix))) {
        warnings.push(`${lane} prefix '${prefix}' matches no source export`);
      }
    }
  }
  for (const name of policy.forcePublic) {
    if (policy.forceProtected.has(name)) warnings.push(`'${name}' in both public and protected`);
    if (policy.exclude.has(name)) warnings.push(`'${name}' in both public and exclude`);
  }
  for (const name of policy.forceProtected) {
    if (policy.exclude.has(name)) warnings.push(`'${name}' in both protected and exclude`);
  }
  return warnings;
}

// ── Main ─────────────────────────────────────────────────────────────

let exitCode = 0;
// Failure blocks are held back and printed after every package's line, so a red package is the last
// thing the gate prints rather than one block among a hundred and seventy passes.
const failureReport: string[] = [];
const report = (line: string): void => {
  failureReport.push(line);
};

for (const pkg of GOVERNED_PACKAGES) {
  const pkgDir = join(PACKAGES_DIR, pkg);
  const srcDir = join(pkgDir, 'src');
  if (!existsSync(srcDir)) {
    console.log(pc.yellow(`⚠  ${pkg}: no src/, skipping`));
    continue;
  }

  const contractPath = join(srcDir, 'contract.ts');
  const contractTypesFile = readdirSync(srcDir).find((file) => /^contract\.[^.]+-types\.ts$/.test(file));
  const contractTypesModule = contractTypesFile?.replace(/\.ts$/, '') ?? 'contract.types';
  const contractTypesPath = join(srcDir, contractTypesFile ?? 'contract.types.ts');
  const indexPath = join(srcDir, 'index.ts');
  const runtimePath = join(srcDir, 'runtime.ts');
  const hasSplitRuntimeLane = existsSync(join(pkgDir, 'tsconfig.runtime.json')) && existsSync(runtimePath);

  const exportsByModule = getExportsByModule(srcDir);
  const allExports = new Set(exportsByModule.flatMap((m) => m.names));

  const policy = loadExportsYml(pkgDir);
  const policyWarnings = validatePolicy(policy, allExports);
  for (const w of policyWarnings) console.log(pc.yellow(`⚠  ${pkg}: ${w}`));

  const derivedContractNames = getExportNamesFromFile(contractPath, srcDir);
  const derivedPublicNames = getExportNamesFromFile(indexPath, srcDir);
  const generatedLanes =
    hasGeneratedRustProvenance(contractPath) &&
    hasGeneratedRustProvenance(indexPath) &&
    derivedContractNames instanceof Set &&
    derivedPublicNames instanceof Set;
  const classification = generatedLanes
    ? classifyGeneratedExports(exportsByModule, derivedContractNames, derivedPublicNames)
    : classifyExports(exportsByModule, policy);

  // A generated Rust contract may intentionally re-export dependency-owned values directly from
  // another package. They have no local source module to classify: generate-rust-package validates
  // them against the dependency contract, while this gate owns only the local package lanes. Keep
  // those generated names in the expected surfaces without pretending they are locally owned.
  const generatedDependencyContractNames = generatedLanes
    ? new Set(getModuleValueExports(contractPath).filter((name) => !classification.has(name)))
    : new Set<string>();
  const generatedDependencyPublicNames =
    derivedPublicNames instanceof Set
      ? new Set([...generatedDependencyContractNames].filter((name) => derivedPublicNames.has(name)))
      : new Set<string>();

  const counts = { public: 0, protected: 0, exclude: 0 };
  for (const { lane } of classification.values()) counts[lane]++;

  const expectedContractModules = new Set(
    exportsByModule
      .filter(({ module: mod, names }) =>
        names.some((n) => {
          const c = classification.get(n);
          return c?.module === mod && c.lane !== 'exclude';
        }),
      )
      .map((m) => m.module),
  );
  const expectedPublicNames = new Set([
    ...[...classification.entries()].filter(([, v]) => v.lane === 'public').map(([k]) => k),
    ...generatedDependencyPublicNames,
  ]);

  // A split owner lane compiles its contract.<owner>-types.ts entry independently, but the actual package
  // contract MUST still be contract.ts: a full runtime barrel over both the type lane and runtime.ts.
  // Only expand the split modules when contract.ts really publishes those barrels. Counting an
  // unexported runtime.ts as part of the contract would certify a surface consumers cannot import.
  const contractSourceModules = getModulesFromFile(contractPath);
  const splitRuntimePublished = !hasSplitRuntimeLane || contractSourceModules?.has('runtime') === true;
  const splitTypesPublished = !hasSplitRuntimeLane || contractSourceModules?.has(contractTypesModule) === true;
  const runtimeSourceModules = hasSplitRuntimeLane && splitRuntimePublished ? getModulesFromFile(runtimePath) : null;
  // A contract.<owner>-types.ts lane forwards its modules whether or not the runtime half is split out.
  const contractTypesSourceModules =
    contractSourceModules?.has(contractTypesModule) === true || (hasSplitRuntimeLane && splitTypesPublished)
      ? getModulesFromFile(contractTypesPath)
      : null;
  const actualContractModules = new Set([
    ...(contractSourceModules ?? []),
    ...(contractTypesSourceModules ?? []),
    ...(runtimeSourceModules ?? []),
  ]);
  const publishedContractNames = getExportNamesFromFile(contractPath, srcDir, true);
  // A module reached through a nested lane (contract.<owner>-types.ts forwarding another lane, or a direct
  // `./types/X.ts` re-export) is present when the lane publishes every one of its lane names.
  const contractMissing = [...expectedContractModules]
    .filter((m) => {
      if (actualContractModules.has(m)) return false;
      if (!(publishedContractNames instanceof Set)) return true;
      const laneNames = [...classification.entries()]
        .filter(([, c]) => c.module === m && c.lane !== 'exclude')
        .map(([name]) => name);
      return !laneNames.every((name) => publishedContractNames.has(name));
    })
    .sort();
  // A module the lane re-exports without contributing a value is a type lane (types.ts,
  // contract.<owner>-types.ts), not a stale module; only a missing file or one whose values all belong
  // elsewhere is stale.
  const ownedModules = new Set(exportsByModule.map(({ module }) => module));
  const contractExtra = [...actualContractModules]
    .filter((module) => {
      if (expectedContractModules.has(module)) return false;
      if (!existsSync(join(srcDir, module + '.ts'))) return true;
      return ownedModules.has(module);
    })
    .sort();

  // ★ CONTRACT IS CHECKED BY NAME, NOT ONLY BY MODULE, because `export *` publishes a module WHOLE.
  // Comparing modules answers "is the right set of files re-exported", which stays true while the lane
  // carries a name the policy excluded — the exact hole that let host-electron report a clean
  // "1 excluded" over a surface that still exported it. index.ts was already checked by name; this is
  // the other half of that symmetry.
  const expectedContractNames = new Set([
    ...[...classification.entries()].filter(([, v]) => v.lane !== 'exclude').map(([k]) => k),
    ...generatedDependencyContractNames,
  ]);
  //
  // Checked in BOTH directions, because the two failures have opposite causes and only one of them is
  // the wildcard's. A LEAK is an excluded name the lane still publishes; a DROP is a lane name a named
  // list forgot — which is what a stale generated file looks like once a module stops using `export *`.
  // Checking only for leaks accepted a named list that had quietly lost a name, so `--fix` saw nothing
  // to repair and left the file stale; that was found by restoring a config and watching the
  // regeneration decline to restore the file with it.
  const actualContractNames = getExportNamesFromFile(contractPath, srcDir, true);
  const contractNameLeaks = [...(actualContractNames instanceof Set ? actualContractNames : [])]
    .filter((n) => !expectedContractNames.has(n))
    .sort();
  const contractNameDrops =
    actualContractNames === null || actualContractNames === 'all'
      ? []
      : [...expectedContractNames].filter((n) => !actualContractNames.has(n)).sort();
  const contractOk =
    contractMissing.length === 0 &&
    contractExtra.length === 0 &&
    contractNameLeaks.length === 0 &&
    contractNameDrops.length === 0 &&
    splitRuntimePublished &&
    splitTypesPublished;

  const actualPublicNames = getExportNamesFromFile(indexPath, srcDir, hasSplitRuntimeLane);
  let indexOk: boolean;
  let indexMissing: string[] = [];
  let indexExtra: string[] = [];
  let indexIsWildcard = false;

  if (actualPublicNames === null) {
    indexOk = false;
    indexMissing = [...expectedPublicNames].sort();
  } else if (actualPublicNames === 'all') {
    indexOk = false;
    indexIsWildcard = true;
  } else {
    indexMissing = [...expectedPublicNames].filter((n) => !actualPublicNames.has(n)).sort();
    indexExtra = [...actualPublicNames].filter((n) => !expectedPublicNames.has(n)).sort();
    indexOk = indexMissing.length === 0 && indexExtra.length === 0;
  }

  const indexDuplicates = getIndexDuplicateNames(indexPath, srcDir);
  const hasDuplicates = indexDuplicates.length > 0;
  if (hasDuplicates) indexOk = false;

  if (contractOk && indexOk) {
    console.log(
      pc.green(`✓  ${pkg}`) +
        `: both files match (${allExports.size} total, ${counts.public} public, ` +
        `${counts.protected} protected, ${counts.exclude} excluded)`,
    );
    continue;
  }

  exitCode = 1;

  if (!contractOk) {
    if (!splitRuntimePublished) {
      report(
        pc.red(`✗  ${pkg} contract.ts`) +
          `: split runtime lane is not exported; add "export * from './runtime.ts'" to the real contract barrel`,
      );
    }
    if (!splitTypesPublished) {
      report(
        pc.red(`✗  ${pkg} contract.ts`) +
          `: split type lane is not exported; add "export * from './${contractTypesModule}.ts'" to the real contract barrel`,
      );
    }
    if (contractMissing.length > 0) {
      report(pc.red(`✗  ${pkg} contract.ts`) + `: ${contractMissing.length} source module(s) missing:`);
      for (const m of contractMissing) {
        const names = getModuleValueExports(join(srcDir, m + '.ts'));
        report(`   + ${m} (${names.length} exports)`);
      }
    }
    if (contractExtra.length > 0) {
      report(pc.red(`✗  ${pkg} contract.ts`) + `: ${contractExtra.length} stale module(s):`);
      for (const m of contractExtra) report(`   - ${m}`);
    }
    if (contractNameLeaks.length > 0) {
      report(
        pc.red(`✗  ${pkg} contract.ts`) +
          `: ${contractNameLeaks.length} excluded name(s) still published by the lane` +
          ` (a wildcard re-export cannot omit a name — regenerate with --fix):`,
      );
      for (const n of contractNameLeaks) report(`   - ${n}`);
    }
    if (contractNameDrops.length > 0) {
      report(
        pc.red(`✗  ${pkg} contract.ts`) +
          `: ${contractNameDrops.length} lane name(s) the file no longer publishes` +
          ` (a stale named list — regenerate with --fix):`,
      );
      for (const n of contractNameDrops) report(`   - ${n}`);
    }
  }

  if (!indexOk) {
    if (hasDuplicates) {
      report(
        pc.red(`✗  ${pkg} index.ts`) +
          `: ${indexDuplicates.length} duplicate export name(s): ${indexDuplicates.join(', ')}`,
      );
    }
    if (indexIsWildcard) {
      report(
        pc.red(`✗  ${pkg} index.ts`) +
          `: uses 'export * from ./contract' — ` +
          `${counts.protected} exports should be protected, ${counts.exclude} excluded`,
      );
      const protectedNames = [...classification.entries()]
        .filter(([, v]) => v.lane === 'protected')
        .map(([k]) => k)
        .sort();
      if (protectedNames.length > 0) {
        report(
          `   Protected (${protectedNames.length}): ` +
            protectedNames.slice(0, 5).join(', ') +
            (protectedNames.length > 5 ? ', ...' : ''),
        );
      }
    } else {
      if (indexMissing.length > 0) {
        report(pc.red(`✗  ${pkg} index.ts`) + `: ${indexMissing.length} export(s) should be public:`);
        for (const n of indexMissing.slice(0, 10)) {
          const c = classification.get(n);
          report(`   + ${n} (${c?.source})`);
        }
        if (indexMissing.length > 10) report(`   ... and ${indexMissing.length - 10} more`);
      }
      if (indexExtra.length > 0) {
        report(pc.red(`✗  ${pkg} index.ts`) + `: ${indexExtra.length} export(s) should not be public:`);
        for (const n of indexExtra) {
          const c = classification.get(n);
          if (c) report(`   - ${n} (→ ${c.lane}, ${c.source})`);
          else report(`   - ${n} (not in source exports)`);
        }
      }
    }
  }

  report(
    `   ${allExports.size} total: ${counts.public} public, ` +
      `${counts.protected} protected, ${counts.exclude} excluded`,
  );

  if (FIX) {
    if (hasSplitRuntimeLane) {
      const contractTypesModules = getModulesFromFile(contractTypesPath) ?? new Set<string>();
      writeFileSync(runtimePath, generateContract(exportsByModule, classification, contractTypesModules));
      writeFileSync(contractPath, `export * from './${contractTypesModule}.ts';\nexport * from './runtime.ts';\n`);
      writeFileSync(
        indexPath,
        `export * from './${contractTypesModule}.ts';\n\n${generateIndex(
          exportsByModule,
          classification,
          contractTypesModules,
        )}`,
      );
      report(pc.green(`   → fixed: regenerated contract.ts + runtime.ts + index.ts`));
    } else {
      // Type lanes carry no values for the generators to see, so they are kept as found rather than dropped.
      const typeLaneModules = [...(contractSourceModules ?? [])].filter(
        (module) => existsSync(join(srcDir, module + '.ts')) && !ownedModules.has(module),
      );
      const typeLaneExports = typeLaneModules.map((module) => `export * from './${module}.ts';\n`).join('');
      writeFileSync(contractPath, typeLaneExports + generateContract(exportsByModule, classification));
      const publicTypeExports = getTypeOnlyExportStatements(indexPath);
      writeFileSync(
        indexPath,
        (publicTypeExports.length > 0 ? publicTypeExports.join('\n') + '\n' : '') +
          generateIndex(exportsByModule, classification),
      );
      report(pc.green(`   → fixed: regenerated contract.ts + index.ts`));
    }
  } else {
    report(`   Run with --fix to regenerate`);
  }
}

if (failureReport.length > 0) {
  console.log('');
  for (const line of failureReport) console.log(line);
}

process.exitCode = exitCode;
