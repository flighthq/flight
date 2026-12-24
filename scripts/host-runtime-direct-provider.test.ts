import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { relative, resolve } from 'node:path';

import ts from 'typescript5';
import { describe, expect, it } from 'vitest';

const ROOT = process.cwd();
const PACKAGES = resolve(ROOT, 'packages');
const HOST_TYPE_NAME = /\bHost\b|\bHost\w*(?:Capabilities|Capability)\b/u;
const CODEC_SLOT_GROUP = /\bHost(?:Image|Audio)(?:Decode|Encode)Capabilities\b/u;

interface Violation {
  declaration: string;
  file: string;
  type: string;
}

describe('runtime APIs use direct Host providers', () => {
  it('does not accept the whole Host, a Host capability group, or a structural Host group', () => {
    expect(collectOverbroadRuntimeParameters(runtimeSourceFiles())).toEqual([]);
  });

  it('does not retain structural Host group lookup types behind direct API parameters', () => {
    expect(collectStructuralHostGroupTypes(runtimeSourceFiles())).toEqual([]);
  });

  it('recognizes overbroad fixtures without rejecting direct providers', () => {
    const source = `
      interface Host {}
      interface HostImageDecodeCapabilities {}
      interface HostTrayCapabilities {}
      interface HostTrayImageCapability {}
      export function whole(host: Host): void {}
      export function group(tray: Readonly<HostTrayCapabilities>): void {}
      export function structural<T extends { readonly tray: { readonly image: HostTrayImageCapability } }>(host: T): void {}
      export function structuralMethod(host: { readonly 'tray'?: { readonly create(): void } }): void {}
      export function direct(hostTrayImage: Readonly<HostTrayImageCapability>): void {}
      export function dataSelectedCodec(imageDecode: Readonly<HostImageDecodeCapabilities>): void {}
      export const arrow = (host: Host): void => {};
      export const directArrow = (hostTrayImage: Readonly<HostTrayImageCapability>): void => {};
    `;

    expect(collectOverbroadRuntimeParameters([{ file: 'fixture.ts', source }])).toEqual([
      { declaration: 'arrow', file: 'fixture.ts', type: 'Host' },
      { declaration: 'group', file: 'fixture.ts', type: 'Readonly<HostTrayCapabilities>' },
      {
        declaration: 'structural',
        file: 'fixture.ts',
        type: '{ readonly tray: { readonly image: HostTrayImageCapability } }',
      },
      {
        declaration: 'structuralMethod',
        file: 'fixture.ts',
        type: "{ readonly 'tray'?: { readonly create(): void } }",
      },
      { declaration: 'whole', file: 'fixture.ts', type: 'Host' },
    ]);
  });

  it('permits codec slot group types while rejecting ordinary Host groups', () => {
    const source = `
      interface Host {}
      interface HostDecompressCapabilities {}
      interface HostTrayCapabilities {}
      interface HostImageDecodeCapabilities {}
      interface HostImageEncodeCapabilities {}
      interface HostAudioDecodeCapabilities {}
      interface HostImageDecodeFormatCapability {}
      export function decodeImage(caps: Readonly<HostImageDecodeCapabilities>): void {}
      export function encodeImage(caps: Readonly<HostImageEncodeCapabilities>): void {}
      export function decodeAudio(caps: Readonly<HostAudioDecodeCapabilities>): void {}
      export function directSlot(slot: Readonly<HostImageDecodeFormatCapability>): void {}
      export function wholeHost(host: Host): void {}
      export function decompress(caps: Readonly<HostDecompressCapabilities>): void {}
      export function tray(caps: Readonly<HostTrayCapabilities>): void {}
    `;

    expect(collectOverbroadRuntimeParameters([{ file: 'fixture.ts', source }])).toEqual([
      { declaration: 'decompress', file: 'fixture.ts', type: 'Readonly<HostDecompressCapabilities>' },
      { declaration: 'tray', file: 'fixture.ts', type: 'Readonly<HostTrayCapabilities>' },
      { declaration: 'wholeHost', file: 'fixture.ts', type: 'Host' },
    ]);
  });
});

function collectOverbroadRuntimeParameters(files: readonly Source[]): Violation[] {
  const hostGroups = collectHostGroups();
  const hostGroupProperty = hostGroupPropertyPattern(hostGroups);
  const violations: Violation[] = [];
  for (const { file, source } of files) {
    if (!HOST_TYPE_NAME.test(source) && !hostGroupProperty.test(source)) continue;
    const sourceFile = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, false, ts.ScriptKind.TS);
    for (const statement of sourceFile.statements) {
      if (!hasExportModifier(statement)) continue;
      if (ts.isFunctionDeclaration(statement)) {
        collectSignatureViolations(
          statement.name?.text ?? '<anonymous>',
          statement,
          file,
          sourceFile,
          hostGroups,
          violations,
        );
      } else if (ts.isVariableStatement(statement)) {
        for (const variable of statement.declarationList.declarations) {
          if (!ts.isIdentifier(variable.name)) continue;
          if (variable.initializer !== undefined && ts.isFunctionLike(variable.initializer)) {
            collectSignatureViolations(
              variable.name.text,
              variable.initializer,
              file,
              sourceFile,
              hostGroups,
              violations,
            );
          }
          if (variable.type !== undefined && ts.isFunctionTypeNode(variable.type)) {
            collectSignatureViolations(variable.name.text, variable.type, file, sourceFile, hostGroups, violations);
          }
        }
      }
    }
  }
  return violations.sort((left, right) =>
    `${left.file}:${left.declaration}:${left.type}`.localeCompare(`${right.file}:${right.declaration}:${right.type}`),
  );
}

function collectStructuralHostGroupTypes(files: readonly Source[]): Array<Pick<Violation, 'file' | 'type'>> {
  const hostGroups = collectHostGroups();
  const hostGroupProperty = hostGroupPropertyPattern(hostGroups);
  const violations: Array<Pick<Violation, 'file' | 'type'>> = [];
  for (const { file, source } of files) {
    if (!hostGroupProperty.test(source)) continue;
    const sourceFile = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, false, ts.ScriptKind.TS);
    const visit = (node: ts.Node): void => {
      if (
        ts.isTypeLiteralNode(node) &&
        node.members.some(
          (member) =>
            ts.isPropertySignature(member) &&
            hostGroups.has(propertyName(member.name)) &&
            member.type !== undefined &&
            !isDirectProviderReference(member.type, sourceFile) &&
            containsCapabilityMember(member.type, sourceFile),
        )
      ) {
        violations.push({ file, type: node.getText(sourceFile) });
        return;
      }
      ts.forEachChild(node, visit);
    };
    visit(sourceFile);
  }
  return violations.sort((left, right) => `${left.file}:${left.type}`.localeCompare(`${right.file}:${right.type}`));
}

function collectSignatureViolations(
  declaration: string,
  signature: ts.SignatureDeclaration,
  file: string,
  sourceFile: ts.SourceFile,
  hostGroups: ReadonlySet<string>,
  violations: Violation[],
): void {
  for (const parameter of signature.parameters) {
    if (parameter.type !== undefined && isOverbroadType(parameter.type, sourceFile, hostGroups)) {
      violations.push({ declaration, file, type: parameter.type.getText(sourceFile) });
    }
  }
  for (const typeParameter of signature.typeParameters ?? []) {
    if (typeParameter.constraint !== undefined && isOverbroadType(typeParameter.constraint, sourceFile, hostGroups)) {
      violations.push({ declaration, file, type: typeParameter.constraint.getText(sourceFile) });
    }
  }
}

function isOverbroadType(type: ts.TypeNode, sourceFile: ts.SourceFile, hostGroups: ReadonlySet<string>): boolean {
  const text = type.getText(sourceFile);
  if (CODEC_SLOT_GROUP.test(text)) return false;
  if (/\bHost\b/u.test(text) || /\bHost\w*Capabilities\b/u.test(text)) return true;

  let structuralHostGroup = false;
  const visit = (node: ts.Node): void => {
    if (
      ts.isPropertySignature(node) &&
      hostGroups.has(propertyName(node.name)) &&
      node.type !== undefined &&
      containsCapabilityMember(node.type, sourceFile)
    ) {
      structuralHostGroup = true;
    }
    if (!structuralHostGroup) ts.forEachChild(node, visit);
  };
  visit(type);
  return structuralHostGroup;
}

function containsCapabilityMember(type: ts.TypeNode, sourceFile: ts.SourceFile): boolean {
  if (/\bHost\w*Capability\b/u.test(type.getText(sourceFile))) return true;
  let method = false;
  const visit = (node: ts.Node): void => {
    if (
      ts.isMethodSignature(node) ||
      (ts.isPropertySignature(node) && node.type !== undefined && ts.isFunctionTypeNode(node.type))
    ) {
      method = true;
    }
    if (!method) ts.forEachChild(node, visit);
  };
  visit(type);
  return method;
}

// There is no aggregate Host (D26); the Web provider's own group declaration names every capability group.
function collectHostGroups(): ReadonlySet<string> {
  const source = readFileSync(resolve(PACKAGES, 'host-web/src/webHostGroups.ts'), 'utf8');
  const sourceFile = ts.createSourceFile('webHostGroups.ts', source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const groups = new Set<string>();
  for (const statement of sourceFile.statements) {
    if (!ts.isInterfaceDeclaration(statement) || statement.name.text !== 'WebHostGroups') continue;
    for (const member of statement.members) {
      if (ts.isPropertySignature(member)) groups.add(propertyName(member.name));
    }
  }
  expect(groups.size).toBeGreaterThan(0);
  return groups;
}

// A slot may share its name with a Host group: a notification provider set has a `lifecycle` slot, and the
// web host has a `lifecycle` group. A slot typed as one capability is a direct provider, not a group.
function isDirectProviderReference(type: ts.TypeNode, sourceFile: ts.SourceFile): boolean {
  return /^(?:Readonly<)?Host\w*Capability>?$/u.test(type.getText(sourceFile));
}

function hasExportModifier(node: ts.Node): boolean {
  return (
    ts.canHaveModifiers(node) &&
    (ts.getModifiers(node)?.some(({ kind }) => kind === ts.SyntaxKind.ExportKeyword) ?? false)
  );
}

function hostGroupPropertyPattern(hostGroups: ReadonlySet<string>): RegExp {
  const names = [...hostGroups].join('|');
  return new RegExp(`(?:\\b(?:${names})\\b|['"](?:${names})['"])\\s*\\??\\s*:`, 'u');
}

function propertyName(name: ts.PropertyName): string {
  return ts.isIdentifier(name) || ts.isStringLiteral(name) || ts.isNumericLiteral(name) ? name.text : '';
}

interface Source {
  file: string;
  source: string;
}

function runtimeSourceFiles(): Source[] {
  _runtimeSourceFiles ??= collectRuntimeSourceFiles();
  return _runtimeSourceFiles;
}

function collectRuntimeSourceFiles(): Source[] {
  const files: Source[] = [];
  for (const packageEntry of readdirSync(PACKAGES, { withFileTypes: true })) {
    // The Host layer itself is out of scope. `host` owns the bottom host vocabulary and capability seams, and
    // `host-*` are the platform backends that compose whole hosts; every API in either one is about a host
    // by definition, which is the opposite of the overbroad *runtime* parameter this ratchet catches.
    // `host` does not match the `host-` prefix, so it was scanned for as long as the package has existed.
    if (!packageEntry.isDirectory() || packageEntry.name === 'host' || packageEntry.name.startsWith('host-')) {
      continue;
    }
    const sourceRoot = resolve(PACKAGES, packageEntry.name, 'src');
    if (!existsSync(sourceRoot)) continue;
    for (const entry of readdirSync(sourceRoot, { recursive: true, withFileTypes: true })) {
      if (!entry.isFile() || !entry.name.endsWith('.ts') || entry.name.endsWith('.test.ts')) continue;
      const absolute = resolve(entry.parentPath, entry.name);
      files.push({ file: relative(ROOT, absolute), source: readFileSync(absolute, 'utf8') });
    }
  }
  return files;
}

// Every surviving case reads the same population — the walk differs by nothing between them — so it is
// collected once per run instead of once per case. Run-scoped by construction: the tree cannot change
// while the file executes, so there is nothing to invalidate.
let _runtimeSourceFiles: Source[] | null = null;
