import { relative, sep } from 'node:path';

import { Node, SymbolFlags } from 'ts-morph';
import type { Project, Signature, SourceFile, Symbol as MorphSymbol, Type } from 'ts-morph';

import { collectEntryPointInventory } from './export-inventory.ts';

// The public lane of the packages whose JavaScript surface no Rust crate describes, typed precisely enough
// for flight-bindgen to emit Haxe JavaScript externs from it. It is the same root-barrel inventory `npm run
// api` lists, resolved through the type checker instead of printed as text.

// Packages with no Rust crate behind them, and `render`, whose Rust surface is generic over the backend
// state and so yields no JavaScript module from the Rust scan. Every other public package without a crate
// must appear in TYPED_API_EXCLUDED with the reason it has no meaning in a Haxe JavaScript program.
export const TYPED_API_PACKAGES: readonly string[] = [
  '@flighthq/effects-canvas',
  '@flighthq/host-capacitor',
  '@flighthq/host-electron',
  '@flighthq/host-tauri',
  '@flighthq/host-web',
  '@flighthq/render',
  '@flighthq/scene2d-canvas',
  '@flighthq/scene2d-dom',
];

export const TYPED_API_EXCLUDED: Readonly<Record<string, string>> = {
  '@flighthq/tool-capture': 'Node command-line and browser-automation tooling run beside an app, not inside one',
  '@flighthq/tool-manifest': 'Node build tooling that analyzes content at build time',
  '@flighthq/tool-pipeline': 'Node server and CI asset publishing tooling',
  '@flighthq/tool-registry': 'Node command-line registry tooling',
  '@flighthq/vite-plugin-manifest': 'a Vite build plugin, loaded by the bundler and never by app code',
};

export type TypedApiType =
  | { k: 'any' | 'boolean' | 'never' | 'null' | 'number' | 'string' | 'undefined' | 'unknown' | 'void' }
  | { k: 'literal'; value: boolean | number | string }
  | { k: 'array'; element: TypedApiType }
  | { k: 'tuple'; elements: TypedApiType[] }
  | { k: 'union'; types: TypedApiType[] }
  | { k: 'intersection'; types: TypedApiType[] }
  | { k: 'function'; signatures: TypedApiSignature[] }
  | { k: 'promise'; value: TypedApiType }
  | { k: 'record'; value: TypedApiType }
  | { k: 'object'; members: TypedApiMember[] }
  | { k: 'parameter'; name: string }
  | { k: 'ref'; name: string; package: string | null; args: TypedApiType[] };

export interface TypedApiParameter {
  name: string;
  optional: boolean;
  rest: boolean;
  type: TypedApiType;
}

export interface TypedApiSignature {
  parameters: TypedApiParameter[];
  returns: TypedApiType;
  typeParameters: string[];
}

export interface TypedApiMember {
  name: string;
  optional: boolean;
  readonly: boolean;
  type: TypedApiType;
}

export type TypedApiValue =
  | { kind: 'constant'; name: string; type: TypedApiType }
  | { kind: 'function'; name: string; signatures: TypedApiSignature[] };

export type TypedApiTypeDeclaration =
  | { kind: 'alias'; name: string; type: TypedApiType; typeParameters: string[] }
  | { kind: 'record'; members: TypedApiMember[]; name: string; typeParameters: string[] };

export interface TypedApiPackage {
  name: string;
  types: TypedApiTypeDeclaration[];
  values: TypedApiValue[];
}

export interface TypedApiData {
  excluded: Array<{ name: string; reason: string }>;
  packages: TypedApiPackage[];
}

export interface TypedApiPackageSource {
  name: string;
  dir: string;
  indexPath: string;
}

export function collectTypedApi(
  project: Project,
  packages: readonly TypedApiPackageSource[],
  packagesDir: string,
): TypedApiData {
  const packageNameByDir = new Map(packages.map((pkg) => [relative(packagesDir, pkg.dir), pkg.name]));
  const selected = packages
    .filter((pkg) => TYPED_API_PACKAGES.includes(pkg.name))
    .sort((a, b) => a.name.localeCompare(b.name));
  const files = selected.map((pkg) => project.addSourceFileAtPath(pkg.indexPath));
  const context: TypeContext = { packageNameByDir, packagesDir, referenced: new Map() };
  const collected = selected.map((pkg, index) => collectTypedPackage(pkg.name, files[index], context));
  addReferencedDeclarations(collected, context);
  return {
    excluded: Object.keys(TYPED_API_EXCLUDED)
      .sort()
      .map((name) => ({ name, reason: TYPED_API_EXCLUDED[name] })),
    packages: collected,
  };
}

// A public signature may name a type its package exports only through `./contract`, or not at all
// (`registerNodeRenderer` takes a `NodeRenderer`). Such a type is declared too, by the package that owns
// it, so the extern is typed rather than `Dynamic`; its own references are followed the same way.
function addReferencedDeclarations(packages: TypedApiPackage[], context: TypeContext): void {
  const byName = new Map(packages.map((pkg) => [pkg.name, pkg]));
  const declared = (pkg: TypedApiPackage, name: string) => pkg.types.some((type) => type.name === name);
  for (;;) {
    const pending = [...context.referenced].filter(([key]) => {
      const [owner, name] = key.split('\0');
      const pkg = byName.get(owner);
      return pkg !== undefined && !declared(pkg, name);
    });
    if (pending.length === 0) break;
    for (const [key, declaration] of pending) {
      const [owner, name] = key.split('\0');
      const pkg = byName.get(owner)!;
      if (!declared(pkg, name)) pkg.types.push(collectTypeDeclaration(name, declaration, context));
    }
  }
  for (const pkg of packages) pkg.types.sort((a, b) => a.name.localeCompare(b.name));
}

// The interfaces and type aliases a package's public lane exports that the package itself declares: the
// types its typed API must carry. A type re-exported from another package is that package's to carry.
export function findOwnedTypeExports(project: Project, indexPath: string, packageDir: string): string[] {
  const sourceFile = project.addSourceFileAtPath(indexPath);
  const inventory = collectEntryPointInventory(sourceFile);
  const prefix = packageDir.endsWith(sep) ? packageDir : `${packageDir}${sep}`;
  return sourceFile
    .getExportSymbols()
    .filter((symbol) => !inventory.valueNames.has(symbol.getName()))
    .filter((symbol) =>
      resolveAlias(symbol)
        .getDeclarations()
        .some(
          (declaration) =>
            (Node.isInterfaceDeclaration(declaration) || Node.isTypeAliasDeclaration(declaration)) &&
            declaration.getSourceFile().getFilePath().startsWith(prefix),
        ),
    )
    .map((symbol) => symbol.getName())
    .sort();
}

// Packages that are public, have no crate behind them and so must be listed in TYPED_API_PACKAGES or
// TYPED_API_EXCLUDED: an unclassified one is an error, never a silent omission.
export function findUnclassifiedPackages(
  publicPackageNames: readonly string[],
  crateDirs: ReadonlySet<string>,
): string[] {
  return publicPackageNames
    .filter((name) => !crateDirs.has(`flight-${name.slice('@flighthq/'.length)}`))
    .filter((name) => !TYPED_API_PACKAGES.includes(name) && TYPED_API_EXCLUDED[name] === undefined)
    .sort();
}

interface TypeContext {
  packageNameByDir: Map<string, string>;
  packagesDir: string;
  // Interface and alias declarations of the generated packages that a collected type references, keyed
  // by `<package>\0<name>`.
  referenced: Map<string, Node>;
}

function collectTypedPackage(name: string, sourceFile: SourceFile, context: TypeContext): TypedApiPackage {
  const inventory = collectEntryPointInventory(sourceFile);
  const values: TypedApiValue[] = [];
  const types: TypedApiTypeDeclaration[] = [];
  const symbols = [...sourceFile.getExportSymbols()].sort((a, b) => a.getName().localeCompare(b.getName()));
  for (const exported of symbols) {
    const exportedName = exported.getName();
    const target = resolveAlias(exported);
    const declarations = target.getDeclarations();
    if (inventory.valueNames.has(exportedName)) {
      values.push(collectValue(exportedName, target, declarations[0], context));
      continue;
    }
    const declaration = declarations.find((d) => Node.isInterfaceDeclaration(d) || Node.isTypeAliasDeclaration(d));
    // A type re-exported from another package is that package's declaration; references name its owner.
    if (declaration === undefined || declaringPackage(declaration.getSourceFile().getFilePath(), context) !== name) {
      continue;
    }
    types.push(collectTypeDeclaration(exportedName, declaration, context));
  }
  return { name, types, values };
}

function collectValue(name: string, symbol: MorphSymbol, declaration: Node, context: TypeContext): TypedApiValue {
  const type = symbol.getTypeAtLocation(declaration);
  const callable = Node.isFunctionDeclaration(declaration) || isFunctionVariable(declaration);
  if (callable) {
    return { kind: 'function', name, signatures: collectSignatures(type.getCallSignatures(), declaration, context) };
  }
  return { kind: 'constant', name, type: typeTree(type, declaration, context, new Set()) };
}

function collectTypeDeclaration(name: string, declaration: Node, context: TypeContext): TypedApiTypeDeclaration {
  const typeParameters =
    Node.isInterfaceDeclaration(declaration) || Node.isTypeAliasDeclaration(declaration)
      ? declaration.getTypeParameters().map((parameter) => parameter.getName())
      : [];
  const type = declaration.getType();
  if (Node.isInterfaceDeclaration(declaration) || (Node.isTypeAliasDeclaration(declaration) && isPlainObject(type))) {
    return { kind: 'record', members: collectMembers(type, declaration, context, new Set()), name, typeParameters };
  }
  return { kind: 'alias', name, type: expandedTypeTree(type, declaration, context, new Set()), typeParameters };
}

function collectSignatures(signatures: readonly Signature[], at: Node, context: TypeContext): TypedApiSignature[] {
  return signatures.map((signature) => ({
    parameters: signature.getParameters().map((parameter) => collectParameter(parameter, at, context)),
    returns: typeTree(signature.getReturnType(), at, context, new Set()),
    typeParameters: signature.getTypeParameters().map((parameter) => parameter.getText()),
  }));
}

function collectParameter(parameter: MorphSymbol, at: Node, context: TypeContext): TypedApiParameter {
  const declaration = parameter.getValueDeclaration() ?? parameter.getDeclarations()[0];
  const isParameter = declaration !== undefined && Node.isParameterDeclaration(declaration);
  const optional =
    (isParameter && (declaration.hasQuestionToken() || declaration.hasInitializer())) ||
    (parameter.getFlags() & SymbolFlags.Optional) !== 0;
  const rest = isParameter && declaration.isRestParameter();
  const type = typeTree(parameter.getTypeAtLocation(declaration ?? at), declaration ?? at, context, new Set());
  // An optional parameter's checker type carries an added `| undefined`; the optional flag says it.
  return { name: parameter.getName(), optional, rest, type: optional ? withoutUndefined(type) : type };
}

function collectMembers(type: Type, at: Node, context: TypeContext, seen: Set<Type>): TypedApiMember[] {
  return type
    .getProperties()
    .map((property) => {
      const declaration = property.getValueDeclaration() ?? property.getDeclarations()[0] ?? at;
      const optional = (property.getFlags() & SymbolFlags.Optional) !== 0;
      const memberType = typeTree(property.getTypeAtLocation(declaration), declaration, context, seen);
      const readonly =
        (Node.isPropertySignature(declaration) || Node.isPropertyDeclaration(declaration)) && declaration.isReadonly();
      return {
        name: property.getName(),
        optional,
        readonly,
        type: optional ? withoutUndefined(memberType) : memberType,
      };
    })
    .sort((a, b) => a.name.localeCompare(b.name));
}

// A reference to a named declared type stays a reference; everything structural is spelled out.
function typeTree(type: Type, at: Node, context: TypeContext, seen: Set<Type>): TypedApiType {
  const named = namedReference(type, at, context, seen);
  return named ?? expandedTypeTree(type, at, context, seen);
}

function expandedTypeTree(type: Type, at: Node, context: TypeContext, seen: Set<Type>): TypedApiType {
  if (type.isAny()) return { k: 'any' };
  if (type.isUnknown()) return { k: 'unknown' };
  if (type.isNever()) return { k: 'never' };
  if (type.isNull()) return { k: 'null' };
  if (type.isUndefined()) return { k: 'undefined' };
  if (type.getText() === 'void') return { k: 'void' };
  if (type.isBoolean()) return { k: 'boolean' };
  if (type.isNumber()) return { k: 'number' };
  if (type.isString() || type.isTemplateLiteral()) return { k: 'string' };
  if (type.isBooleanLiteral()) return { k: 'literal', value: type.getText() === 'true' };
  if (type.isStringLiteral() || type.isNumberLiteral()) {
    return { k: 'literal', value: type.getLiteralValue() as number | string };
  }
  if (type.isTypeParameter()) return { k: 'parameter', name: type.getText() };
  if (type.isUnion()) return union(type.getUnionTypes(), at, context, seen);
  if (type.isIntersection()) {
    return { k: 'intersection', types: type.getIntersectionTypes().map((part) => typeTree(part, at, context, seen)) };
  }
  if (type.isTuple())
    return { k: 'tuple', elements: type.getTupleElements().map((e) => typeTree(e, at, context, seen)) };
  const arrayElement = type.getArrayElementType() ?? readonlyArrayElement(type);
  if (arrayElement !== undefined) return { k: 'array', element: typeTree(arrayElement, at, context, seen) };
  const symbolName = type.getSymbol()?.getName();
  if (symbolName === 'Promise' && type.getTypeArguments().length === 1) {
    return { k: 'promise', value: typeTree(type.getTypeArguments()[0], at, context, seen) };
  }
  const callSignatures = type.getCallSignatures();
  if (callSignatures.length > 0 && type.getProperties().length === 0) {
    return { k: 'function', signatures: collectSignatures(callSignatures, at, context) };
  }
  const index = type.getStringIndexType() ?? type.getNumberIndexType();
  if (index !== undefined && type.getProperties().length === 0) {
    return { k: 'record', value: typeTree(index, at, context, seen) };
  }
  if (type.isObject()) {
    if (seen.has(type)) return { k: 'any' };
    const nested = new Set(seen).add(type);
    return { k: 'object', members: collectMembers(type, at, context, nested) };
  }
  return { k: 'unknown' };
}

// `boolean` arrives as `true | false` inside a larger union; keep it whole.
function union(parts: readonly Type[], at: Node, context: TypeContext, seen: Set<Type>): TypedApiType {
  const types: TypedApiType[] = [];
  let sawTrue = false;
  let sawFalse = false;
  for (const part of parts) {
    if (part.isBooleanLiteral()) {
      if (part.getText() === 'true') sawTrue = true;
      else sawFalse = true;
      continue;
    }
    types.push(typeTree(part, at, context, seen));
  }
  if (sawTrue && sawFalse) types.push({ k: 'boolean' });
  else if (sawTrue || sawFalse) types.push({ k: 'literal', value: sawTrue });
  return types.length === 1 ? types[0] : { k: 'union', types };
}

function namedReference(type: Type, at: Node, context: TypeContext, seen: Set<Type>): TypedApiType | null {
  const alias = type.getAliasSymbol();
  const symbol = alias ?? type.getSymbol();
  if (symbol === undefined) return null;
  const name = symbol.getName();
  if (alias !== undefined && (name === 'Readonly' || name === 'NonNullable')) {
    const argument = type.getAliasTypeArguments()[0];
    return argument === undefined ? null : typeTree(argument, at, context, seen);
  }
  // Mapped utility types have no Haxe counterpart; their resolved members are spelled out instead.
  if (alias !== undefined && EXPANDED_UTILITY_TYPES.has(name)) return null;
  if (name.startsWith('__') || name === 'Array' || name === 'ReadonlyArray' || name === 'Promise') return null;
  const declaration = symbol.getDeclarations()[0];
  if (declaration === undefined) return null;
  if (!alias && !(Node.isInterfaceDeclaration(declaration) || Node.isClassDeclaration(declaration))) {
    if (!Node.isTypeAliasDeclaration(declaration)) return null;
  }
  const owner = declaringPackage(declaration.getSourceFile().getFilePath(), context);
  // A type of this repository that is not inside a package (a script, a fixture) is spelled out.
  if (owner === undefined) return null;
  if (
    owner !== null &&
    TYPED_API_PACKAGES.includes(owner) &&
    (Node.isInterfaceDeclaration(declaration) || Node.isTypeAliasDeclaration(declaration))
  ) {
    context.referenced.set(`${owner}\0${name}`, declaration);
  }
  const args = (alias !== undefined ? type.getAliasTypeArguments() : type.getTypeArguments()).map((argument) =>
    typeTree(argument, at, context, seen),
  );
  return { k: 'ref', name, package: owner, args };
}

// The package that declares a type: its package name, `null` for the platform and library types
// (`HTMLCanvasElement`, `Uint8Array`), or undefined for a repository file outside the packages.
function declaringPackage(filePath: string, context: TypeContext): string | null | undefined {
  if (filePath.includes(`${sep}node_modules${sep}`) || filePath.includes('/node_modules/')) return null;
  const rel = relative(context.packagesDir, filePath);
  if (rel.startsWith('..')) return undefined;
  return context.packageNameByDir.get(rel.split(/[\\/]/)[0]);
}

const EXPANDED_UTILITY_TYPES: ReadonlySet<string> = new Set(['Omit', 'Partial', 'Pick', 'Record', 'Required']);

// One package, type or value per line: diffs of the committed data name the declaration that changed.
export function formatTypedApi(data: TypedApiData): string {
  const lines = ['{', '  "excluded": ['];
  data.excluded.forEach((entry, index) => {
    lines.push(`    ${JSON.stringify(entry)}${index < data.excluded.length - 1 ? ',' : ''}`);
  });
  lines.push('  ],', '  "packages": [');
  data.packages.forEach((pkg, packageIndex) => {
    lines.push('    {', `      "name": ${JSON.stringify(pkg.name)},`, '      "types": [');
    pkg.types.forEach((type, index) =>
      lines.push(`        ${JSON.stringify(type)}${index < pkg.types.length - 1 ? ',' : ''}`),
    );
    lines.push('      ],', '      "values": [');
    pkg.values.forEach((value, index) =>
      lines.push(`        ${JSON.stringify(value)}${index < pkg.values.length - 1 ? ',' : ''}`),
    );
    lines.push('      ]', `    }${packageIndex < data.packages.length - 1 ? ',' : ''}`);
  });
  lines.push('  ]', '}', '');
  return lines.join('\n');
}

function isFunctionVariable(declaration: Node): boolean {
  if (!Node.isVariableDeclaration(declaration)) return false;
  const initializer = declaration.getInitializer();
  return initializer !== undefined && (Node.isArrowFunction(initializer) || Node.isFunctionExpression(initializer));
}

function isPlainObject(type: Type): boolean {
  return type.isObject() && !type.isArray() && type.getCallSignatures().length === 0 && type.getProperties().length > 0;
}

function readonlyArrayElement(type: Type): Type | undefined {
  if (type.getSymbol()?.getName() !== 'ReadonlyArray') return undefined;
  return type.getTypeArguments()[0];
}

function resolveAlias(symbol: MorphSymbol): MorphSymbol {
  let current = symbol;
  const seen = new Set<MorphSymbol>();
  while (!seen.has(current)) {
    seen.add(current);
    const next = current.getAliasedSymbol();
    if (next === undefined) return current;
    current = next;
  }
  return current;
}

function withoutUndefined(type: TypedApiType): TypedApiType {
  if (type.k !== 'union') return type;
  const parts = type.types.filter((part) => part.k !== 'undefined');
  return parts.length === 1 ? parts[0] : { k: 'union', types: parts };
}
