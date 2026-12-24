import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';

import ts from 'typescript5';
import { describe, expect, it } from 'vitest';

import * as hostWebContract from '../packages/host-web/src/contract.ts';
import * as hostWebPublic from '../packages/host-web/src/index.ts';
import * as mediaWebContract from '../packages/media-web/src/contract.ts';
import * as mediaWebPublic from '../packages/media-web/src/index.ts';
import * as mediaContract from '../packages/media/src/contract.ts';
import * as mediaPublic from '../packages/media/src/index.ts';

const ROOT = process.cwd();
const SELF = 'scripts/media-host-seam.test.ts';
const PORTABLE_MEDIA_ROOT = resolve(ROOT, 'packages/media/src');
const BROWSER_MEDIA_IDENTIFIERS = new Set([
  'AudioBuffer',
  'AudioBufferSourceNode',
  'AudioContext',
  'AudioNode',
  'GainNode',
  'HTMLMediaElement',
  'HTMLVideoElement',
  'StereoPannerNode',
]);
// The node and context lookups are intentionally a web-only structural extension. Portable
// consumers see only HostAudioDeviceCapability, while media-web helpers narrow to these own operations.
const WEB_AUDIO_DEVICE_EXTENSION_METHODS = ['getDeviceAudioContext', 'getSourceBufferSourceNode', 'getSourceGainNode'];
// Optional mixer operations the web engine leaves absent because Web Audio has nothing for them to do:
// its nodes advance on the audio thread, so there is no per-frame step.
const WEB_AUDIO_MIXER_ABSENT_OPERATIONS: ReadonlySet<string> = new Set(['updateMixerGraph']);
// Mixer operations that describe the engine rather than address one of its graphs.
const ENGINE_SUPPORT_QUERIES: ReadonlySet<string> = new Set(['isEffectKindSupported']);
const EXPECTED_MIXER_HANDLE_TYPES: ReadonlyMap<string, string> = new Map([
  ['AudioBusNodeHandle', "number & { readonly __brand: 'AudioBusNodeHandle' }"],
  ['AudioMixerGraphHandle', "number & { readonly __brand: 'AudioMixerGraphHandle' }"],
]);
const PROVIDER_FIRST_FUNCTIONS: ReadonlyMap<string, ProviderFirstFunction> = new Map([
  ['addAudioBusToMixer', { minimumArguments: 3, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['createAudioMixer', { minimumArguments: 2, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['destroyAudioMixer', { minimumArguments: 2, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['destroyVideoChannel', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['fadeAudioBusGain', { minimumArguments: 5, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['fadeAudioChannelGain', { minimumArguments: 4, providerType: 'Readonly<HostAudioDeviceCapability>' }],
  ['getVideoChannelCurrentTime', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['getVideoChannelHeight', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['getVideoChannelWidth', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['pauseVideoChannel', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['playVideoResource', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['resumeVideoChannel', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['routeAudioChannelToMixerBus', { minimumArguments: 4, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['setAudioBusGain', { minimumArguments: 3, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['setAudioBusMuted', { minimumArguments: 3, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['setAudioBusPan', { minimumArguments: 3, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['setAudioMixerMasterGain', { minimumArguments: 3, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['setAudioMixerMasterMuted', { minimumArguments: 3, providerType: 'Readonly<HostAudioMixerCapability>' }],
  ['setVideoChannelCurrentTime', { minimumArguments: 3, providerType: 'HostVideoCapability' }],
  ['setVideoChannelGain', { minimumArguments: 3, providerType: 'HostVideoCapability' }],
  ['setVideoChannelMuted', { minimumArguments: 3, providerType: 'HostVideoCapability' }],
  ['setVideoChannelPlaybackRate', { minimumArguments: 3, providerType: 'HostVideoCapability' }],
  ['stopVideoChannel', { minimumArguments: 2, providerType: 'HostVideoCapability' }],
  ['unrouteAudioChannelFromMixerBus', { minimumArguments: 3, providerType: 'Readonly<HostAudioMixerCapability>' }],
]);
const RETIRED_MEDIA_EXPORTS = [
  'connectAudioChannelToNode',
  'createWebAudioDeviceBackend',
  'getAudioSourceBufferSourceNode',
  'getAudioSourceGainNode',
  'getAudioChannelInputNode',
  'getAudioChannelOutputNode',
  'hasAudioDeviceWebNodeAccess',
  'hasAudioChannelNodeAccess',
  'initializeWebAudioDeviceBackend',
] as const;
const RELOCATED_WEB_APIS = [
  'createWebAudioDeviceBackend',
  'getAudioSourceBufferSourceNode',
  'getAudioSourceGainNode',
  'hasAudioDeviceWebNodeAccess',
  'initializeWebAudioDeviceBackend',
] as const;
// The audio and video backend factories are deliberately unexported — the const singleton is the API,
// per the entity boundary rule that dispatch infrastructure is plain data. An unexported function cannot
// be constructed anywhere else, so the location invariant this table enforces is carried by the
// webHostAudioDevice / webHostAudioMixer / webHostVideo entries below.
const WEB_BACKEND_DECLARATIONS: ReadonlyMap<string, string> = new Map([
  ['getAudioDeviceContext', 'packages/media-web/src/webAudioDevice.ts'],
  ['getAudioSourceBufferSourceNode', 'packages/media-web/src/webAudioDevice.ts'],
  ['getAudioSourceGainNode', 'packages/media-web/src/webAudioDevice.ts'],
  ['hasAudioDeviceWebNodeAccess', 'packages/media-web/src/webAudioDevice.ts'],
  ['webHostAudioDevice', 'packages/media-web/src/webAudioDevice.ts'],
  ['webHostAudioMixer', 'packages/media-web/src/webAudioMixer.ts'],
  ['webHostVideo', 'packages/host-web/src/webVideoCapability.ts'],
]);
const REPOSITORY_SOURCE_TEXTS: readonly RepositorySourceText[] = [
  'examples',
  'functional',
  'packages',
  'scripts',
  'tools',
]
  .flatMap((directory) => sourcePaths(resolve(ROOT, directory)))
  .filter((path) => relative(ROOT, path).replaceAll('\\', '/') !== SELF)
  .map((path) => ({ path, text: readFileSync(path, 'utf8') }));

describe('media host-seam closure', () => {
  it('recognizes every forbidden portable browser media fixture', () => {
    const source = parseSource(
      'fixture.ts',
      `
        let video: HTMLVideoElement;
        let media: HTMLMediaElement;
        let context: AudioContext;
        let gain: GainNode;
        let panner: StereoPannerNode;
        let source: AudioBufferSourceNode;
        let node: AudioNode;
        let buffer: AudioBuffer;
      `,
    );

    expect(new Set(findBrowserMediaReferences(source).map(({ identifier }) => identifier))).toEqual(
      BROWSER_MEDIA_IDENTIFIERS,
    );
  });

  it('keeps portable media production free of browser media types', () => {
    expect(productionMediaSources().flatMap(findBrowserMediaReferences)).toEqual([]);
  });

  it('keeps every HostAudioMixerCapability operation graph-first over branded handles', () => {
    const methods = interfaceMethods('HostAudioMixerCapability');
    expect(methods.length).toBeGreaterThan(0);
    // Only the operation that creates a graph may precede one; every other operation addresses a graph.
    // A kind-support query asks about the engine, not a graph, so it is the one named exception.
    const notGraphFirst = methods
      .filter(({ returnType }) => returnType !== 'AudioMixerGraphHandle')
      .filter(({ name }) => !ENGINE_SUPPORT_QUERIES.has(name))
      .filter(({ parameters }) => parameters[0] !== 'graph: AudioMixerGraphHandle')
      .map(({ name }) => name);
    expect(notGraphFirst).toEqual([]);
    expect(methods.filter(({ text }) => referencesBrowserMediaType(text)).map(({ name }) => name)).toEqual([]);
    expect(interfaceHeritage('HostAudioMixerCapability')).toEqual([]);
    expect(interfacePropertySignatures('HostAudioCapabilities', new Set(['mixer']))).toEqual([
      'readonly mixer?: HostAudioMixerCapability',
    ]);
  });

  it('keeps mixer graph and bus-node handles as distinct branded numbers', () => {
    for (const [name, expected] of EXPECTED_MIXER_HANDLE_TYPES) {
      expect(typeAliasDefinition(name), name).toBe(expected);
    }
  });

  it('keeps HostAudioDeviceCapability free of browser media types, with fade as an optional capability', () => {
    const methods = interfaceMethods('HostAudioDeviceCapability');
    expect(methods.length).toBeGreaterThan(0);
    expect(methods.filter(({ text }) => referencesBrowserMediaType(text)).map(({ name }) => name)).toEqual([]);
    expect(methods.find(({ name }) => name === 'fadeSourceGain')?.optional).toBe(true);
  });

  it('keeps every HostVideoCapability operation on an element optional and free of browser media types', () => {
    const methods = interfaceMethods('HostVideoCapability');
    expect(methods.length).toBeGreaterThan(0);
    // Transport and inspection act on a host element a provider may not be able to drive; each is a
    // capability the host either has or omits, never a required member.
    const requiredElementOperations = methods
      .filter(({ parameters }) => parameters[0]?.endsWith(': HostImageSource') === true)
      .filter(({ optional }) => !optional)
      .map(({ name }) => name);
    expect(requiredElementOperations).toEqual([]);
    expect(methods.filter(({ text }) => referencesBrowserMediaType(text)).map(({ name }) => name)).toEqual([]);
  });

  it('implements every declared media provider operation on the web and composes the same singletons', () => {
    expect(providerOperationNames(exportedValue(hostWebContract, 'webHostVideo'))).toEqual(
      interfaceMethodNames('HostVideoCapability'),
    );
    expect(providerOperationNames(exportedValue(mediaWebContract, 'webHostAudioDevice'))).toEqual(
      [...interfaceMethodNames('HostAudioDeviceCapability'), ...WEB_AUDIO_DEVICE_EXTENSION_METHODS].sort(),
    );
    expect(providerOperationNames(exportedValue(mediaWebContract, 'webHostAudioMixer'))).toEqual(
      interfaceMethodNames('HostAudioMixerCapability').filter((name) => !WEB_AUDIO_MIXER_ABSENT_OPERATIONS.has(name)),
    );

    // The audio engine is owned by media-web; host-web composes it into webHost.
    const providerLanes = [
      ['webHostAudioDevice', mediaWebContract, mediaWebPublic],
      ['webHostAudioMixer', mediaWebContract, mediaWebPublic],
      ['webHostVideo', hostWebContract, hostWebPublic],
    ] as const;
    for (const [name, contractLane, publicLane] of providerLanes) {
      const provider = exportedValue(contractLane, name);
      expect(exportedValue(publicLane, name), name).toBe(provider);
      expect(composedMediaProvider(name), name).toBe(provider);
    }
  });

  it('keeps the web mixer on the runtime device-context resolver', () => {
    const path = resolve(ROOT, 'packages/media-web/src/webAudioMixer.ts');
    const source = parseSource(path, readFileSync(path, 'utf8'));
    const resolverCalls: string[] = [];
    const retiredHelperReferences: string[] = [];
    visit(source, (node) => {
      if (ts.isIdentifier(node) && node.text === 'getAudioDeviceContext') {
        retiredHelperReferences.push(location(source, node));
      }
      if (
        ts.isCallExpression(node) &&
        ts.isIdentifier(node.expression) &&
        node.expression.text === 'getDeviceAudioContext'
      ) {
        resolverCalls.push(node.getText(source).replace(/\s+/gu, ' '));
      }
    });

    expect(resolverCalls).toEqual(['getDeviceAudioContext(webHostAudioDevice, device)']);
    expect(retiredHelperReferences).toEqual([]);
  });

  it('makes every host-dependent portable media API explicitly provider-first', () => {
    const signatures = exportedMediaFunctions();
    const violations = [...PROVIDER_FIRST_FUNCTIONS].flatMap(([name, expected]) => {
      const declaration = signatures.get(name);
      if (declaration === undefined) return [`${name}: missing`];
      const first = declaration.parameters[0];
      const type = first?.type?.getText(declaration.getSourceFile()) ?? '<missing>';
      return type === expected.providerType ? [] : [`${name}: ${type}`];
    });

    expect(violations).toEqual([]);
  });

  it('passes a host provider only as the first parameter of any exported media function', () => {
    const declarations = [...exportedMediaFunctions()];
    expect(declarations.length).toBeGreaterThan(0);
    // Derived over every export rather than a roster: a host dependency is visible at the call site only
    // when the provider leads, and a function needing two hosts would be two responsibilities. Starting a
    // stream is the one exception: the stream provider creates the source that the device provider plays.
    const violations = declarations.flatMap(([name, declaration]) => {
      const source = declaration.getSourceFile();
      const positions = declaration.parameters
        .map((parameter, index) =>
          /\bHost[A-Za-z]*Capability\b/u.test(parameter.type?.getText(source) ?? '') ? index : -1,
        )
        .filter((index) => index !== -1);
      const allowed = name === 'playAudioStream' ? 2 : 1;
      return positions.length <= allowed && positions.every((position, order) => position === order)
        ? []
        : [`${name}: provider at ${positions.join(', ')}`];
    });

    expect(violations).toEqual([]);
  });

  it('removes Web-only APIs from both media export lanes and keeps relocated APIs out of media source', () => {
    for (const name of RETIRED_MEDIA_EXPORTS) {
      expect(Object.hasOwn(mediaPublic, name), name).toBe(false);
      expect(Object.hasOwn(mediaContract, name), name).toBe(false);
    }
    for (const name of RELOCATED_WEB_APIS) {
      expect(findIdentifierReferencesUnder(PORTABLE_MEDIA_ROOT, name), name).toEqual([]);
    }
  });

  it('keeps browser media backend construction in host-web and media-web only', () => {
    const violations = [...WEB_BACKEND_DECLARATIONS].flatMap(([name, expected]) => {
      const actual = findExportedDeclarations(name);
      return actual.length === 1 && actual[0] === expected ? [] : [`${name}: ${actual.join(', ') || 'missing'}`];
    });

    expect(violations).toEqual([]);
  });
});

interface ProviderFirstFunction {
  minimumArguments: number;
  providerType: string;
}

interface InterfaceMethod {
  name: string;
  optional: boolean;
  parameters: readonly string[];
  returnType: string;
  text: string;
}

interface ImportedMediaBindings {
  names: ReadonlyMap<string, string>;
  namespaces: ReadonlySet<string>;
}

interface BrowserMediaReference {
  file: string;
  identifier: string;
  line: number;
}

interface RepositorySourceText {
  path: string;
  text: string;
}

function findBrowserMediaReferences(source: ts.SourceFile): BrowserMediaReference[] {
  const references: BrowserMediaReference[] = [];
  visit(source, (node) => {
    if (!ts.isIdentifier(node) || !BROWSER_MEDIA_IDENTIFIERS.has(node.text)) return;
    const { line } = source.getLineAndCharacterOfPosition(node.getStart(source));
    references.push({
      file: relative(ROOT, source.fileName).replaceAll('\\', '/'),
      identifier: node.text,
      line: line + 1,
    });
  });
  return references;
}

function productionMediaSources(): ts.SourceFile[] {
  return sourcePaths(PORTABLE_MEDIA_ROOT)
    .filter((path) => !path.endsWith('.test.ts'))
    .map((path) => parseSource(path, readFileSync(path, 'utf8')));
}

function interfaceMethods(name: string): InterfaceMethod[] {
  for (const source of typeSources()) {
    for (const statement of source.statements) {
      if (!ts.isInterfaceDeclaration(statement) || statement.name.text !== name) continue;
      return statement.members.filter(ts.isMethodSignature).map((member) => ({
        name: member.name.getText(source),
        optional: member.questionToken !== undefined,
        parameters: member.parameters.map((parameter) => parameter.getText(source).replace(/\s+/gu, ' ')),
        returnType: member.type?.getText(source) ?? '',
        text: member.getText(source),
      }));
    }
  }
  return [];
}

function referencesBrowserMediaType(text: string): boolean {
  return [...BROWSER_MEDIA_IDENTIFIERS].some((identifier) => new RegExp(`\\b${identifier}\\b`, 'u').test(text));
}

function interfaceMethodNames(name: string): string[] {
  for (const source of typeSources()) {
    for (const statement of source.statements) {
      if (!ts.isInterfaceDeclaration(statement) || statement.name.text !== name) continue;
      return statement.members
        .filter(ts.isMethodSignature)
        .map((member) => member.name.getText(source))
        .sort();
    }
  }
  return [];
}

function interfacePropertySignatures(name: string, selected: ReadonlySet<string>): string[] {
  for (const source of typeSources()) {
    for (const statement of source.statements) {
      if (!ts.isInterfaceDeclaration(statement) || statement.name.text !== name) continue;
      return statement.members
        .filter(ts.isPropertySignature)
        .filter((member) => selected.has(member.name.getText(source)))
        .map((member) => member.getText(source).replace(/\s+/gu, ' ').replace(/;$/u, ''))
        .sort();
    }
  }
  return [];
}

function interfaceHeritage(name: string): string[] {
  for (const source of typeSources()) {
    for (const statement of source.statements) {
      if (!ts.isInterfaceDeclaration(statement) || statement.name.text !== name) continue;
      return (statement.heritageClauses ?? [])
        .flatMap(({ types }) => types.map((type) => type.expression.getText(source)))
        .sort();
    }
  }
  return [];
}

function typeAliasDefinition(name: string): string | null {
  for (const source of typeSources()) {
    for (const statement of source.statements) {
      if (ts.isTypeAliasDeclaration(statement) && statement.name.text === name) return statement.type.getText(source);
    }
  }
  return null;
}

function exportedValue(module: object, name: string): unknown {
  return Reflect.get(module, name);
}

function providerOperationNames(value: unknown): string[] {
  return value !== null && typeof value === 'object'
    ? Object.entries(value)
        .filter(([, operation]) => typeof operation === 'function')
        .map(([name]) => name)
        .sort()
    : [];
}

function composedMediaProvider(name: string): unknown {
  const host = exportedValue(hostWebContract, 'webHost');
  if (host === null || typeof host !== 'object') return undefined;
  if (name === 'webHostAudioDevice') {
    const audio = Reflect.get(host, 'audio') as unknown;
    return audio !== null && typeof audio === 'object' ? Reflect.get(audio, 'device') : undefined;
  }
  if (name === 'webHostAudioMixer') {
    const audio = Reflect.get(host, 'audio') as unknown;
    return audio !== null && typeof audio === 'object' ? Reflect.get(audio, 'mixer') : undefined;
  }
  const video = Reflect.get(host, 'video') as unknown;
  return video !== null && typeof video === 'object' ? Reflect.get(video, 'playback') : undefined;
}

function exportedMediaFunctions(): ReadonlyMap<string, ts.FunctionDeclaration> {
  const declarations = new Map<string, ts.FunctionDeclaration>();
  for (const source of productionMediaSources()) {
    for (const statement of source.statements) {
      if (!ts.isFunctionDeclaration(statement) || statement.name === undefined || !isExported(statement)) continue;
      declarations.set(statement.name.text, statement);
    }
  }
  return declarations;
}

function findIdentifierReferencesUnder(root: string, name: string): string[] {
  const findings: string[] = [];
  for (const path of sourcePaths(root)) {
    const text = readFileSync(path, 'utf8');
    if (!new RegExp(`\\b${name}\\b`, 'u').test(text)) continue;
    const source = parseSource(path, text);
    visit(source, (node) => {
      if (ts.isIdentifier(node) && node.text === name) findings.push(location(source, node));
    });
  }
  return findings.sort();
}

function findExportedDeclarations(name: string): string[] {
  const findings: string[] = [];
  for (const source of repositorySources(new RegExp(`\\b${name}\\b`, 'u'))) {
    for (const statement of source.statements) {
      if (
        ((ts.isFunctionDeclaration(statement) && statement.name?.text === name) ||
          (ts.isVariableStatement(statement) &&
            statement.declarationList.declarations.some(
              ({ name: declarationName }) => ts.isIdentifier(declarationName) && declarationName.text === name,
            ))) &&
        isExported(statement)
      ) {
        findings.push(relative(ROOT, source.fileName).replaceAll('\\', '/'));
      }
    }
  }
  return findings.sort();
}

// Capability contracts live in their owner packages: every package's `src/types.ts`, `src/types/` tree,
// and the Host vocabulary in `@flighthq/host`.
function typeSources(): ts.SourceFile[] {
  return readdirSync(resolve(ROOT, 'packages'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .flatMap((entry) => {
      const src = resolve(ROOT, 'packages', entry.name, 'src');
      return [
        ...[resolve(src, 'types.ts'), resolve(src, 'hostCapabilities.ts')].filter((path) => existsSync(path)),
        ...sourcePaths(resolve(src, 'types')),
      ];
    })
    .filter((path) => !path.endsWith('.test.ts'))
    .map((path) => parseSource(path, readFileSync(path, 'utf8')));
}

function repositorySources(candidate: RegExp): ts.SourceFile[] {
  return REPOSITORY_SOURCE_TEXTS.flatMap(({ path, text }) => (candidate.test(text) ? [parseSource(path, text)] : []));
}

function sourcePaths(directory: string): string[] {
  if (!existsSync(directory)) return [];
  return readdirSync(directory, { withFileTypes: true })
    .flatMap((entry) => {
      const path = join(directory, entry.name);
      if (entry.isDirectory()) return ['build', 'dist', 'node_modules'].includes(entry.name) ? [] : sourcePaths(path);
      return entry.isFile() && /\.tsx?$/u.test(entry.name) ? [path] : [];
    })
    .sort();
}

function parseSource(path: string, source: string): ts.SourceFile {
  return ts.createSourceFile(
    path,
    source,
    ts.ScriptTarget.Latest,
    true,
    path.endsWith('.tsx') ? ts.ScriptKind.TSX : ts.ScriptKind.TS,
  );
}

function isExported(node: ts.Node): boolean {
  return (
    ts.canHaveModifiers(node) &&
    (ts.getModifiers(node)?.some(({ kind }) => kind === ts.SyntaxKind.ExportKeyword) ?? false)
  );
}

function location(source: ts.SourceFile, node: ts.Node): string {
  const { line } = source.getLineAndCharacterOfPosition(node.getStart(source));
  return `${relative(ROOT, source.fileName).replaceAll('\\', '/')}:${line + 1}`;
}

function visit(node: ts.Node, callback: (node: ts.Node) => void): void {
  callback(node);
  ts.forEachChild(node, (child) => visit(child, callback));
}
