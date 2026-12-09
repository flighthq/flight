import {
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { HaxeTypes, identifier, typeName } from "./haxe-types.mjs";

const require = createRequire(import.meta.url);
const ts = loadTypeScript();
if (ts.version !== "5.9.3")
  throw new Error(
    `Flight Haxe ESM generation requires TypeScript 5.9.3, found ${ts.version}`,
  );
const [rootArgument, outputArgument] = process.argv.slice(2);
if (!rootArgument || !outputArgument)
  throw new Error("Usage: node generate.mjs <Flight root> <output directory>");
const root = path.resolve(rootArgument);
const output = path.resolve(outputArgument);
const entries = packageEntries(root);

const tsConfig = ts.readConfigFile(
  path.join(root, "tsconfig.base.json"),
  ts.sys.readFile,
);
if (tsConfig.error)
  throw new Error(
    ts.flattenDiagnosticMessageText(tsConfig.error.messageText, "\n"),
  );
const options = ts.convertCompilerOptionsFromJson(
  tsConfig.config.compilerOptions,
  root,
);
if (options.errors.length)
  throw new Error(
    ts.flattenDiagnosticMessageText(options.errors[0].messageText, "\n"),
  );
const paths = { ...options.options.paths };
for (const entry of entries) paths[entry.specifier] = [entry.source];

const program = ts.createProgram(
  entries.map(({ source }) => source),
  {
    ...options.options,
    baseUrl: root,
    paths,
    types: [],
    skipLibCheck: true,
    noEmit: true,
  },
);
const checker = program.getTypeChecker();
const publicTypes = new Map();
for (const entry of entries) {
  const source = program.getSourceFile(entry.source);
  const module = source && checker.getSymbolAtLocation(source);
  if (!module)
    throw new Error(`Cannot resolve public entry ${entry.specifier}`);
  entry.exports = checker
    .getExportsOfModule(module)
    .map((exported) => {
      const symbol = unalias(exported);
      const name = exported.getName();
      const ambient = isAmbient(symbol);
      const runtime = runtimeSymbol(source, exported);
      const isType = Boolean(symbol.flags & ts.SymbolFlags.Type) || !runtime;
      if (!symbol.declarations?.length)
        throw new Error(`Unresolved public export ${entry.specifier}#${name}`);
      return {
        name,
        symbol,
        runtime,
        isType,
        isValue: Boolean(runtime),
        ambient,
      };
    })
    .sort((left, right) => compare(left.name, right.name));
  const usedTypes = new Set();
  for (const item of entry.exports.filter((item) => item.isType)) {
    item.haxeName = uniqueName(typeName(item.name), usedTypes);
    item.haxePath = `${entry.typesPackage}.Types.${item.haxeName}`;
  }
}

// Prefer the defining package, then its root entry, for cross-package type references.
for (const entry of entries) {
  for (const item of entry.exports.filter((item) => item.isType)) {
    const declaration = item.symbol.declarations?.[0];
    const owner =
      declaration &&
      path
        .relative(
          path.join(root, "packages"),
          declaration.getSourceFile().fileName,
        )
        .split(path.sep)[0];
    const hasConstructor =
      item.runtime === item.symbol && item.symbol.flags & ts.SymbolFlags.Class;
    const priority =
      (hasConstructor ? 4 : 0) +
      (owner === entry.packageName ? 2 : 0) +
      (entry.subpath === "" ? 1 : 0);
    if ((publicTypes.get(item.symbol)?.priority ?? -1) < priority) {
      publicTypes.set(item.symbol, { ...item, priority });
    }
  }
}

const haxe = new HaxeTypes(ts, checker, publicTypes);
const inventory = [];
for (const entry of entries) {
  const values = [];
  const types = [];
  const usedMembers = new Set();
  const valueLines = [];
  const typeLines = [];
  for (const item of entry.exports) {
    if (item.isValue) {
      const member = uniqueName(identifier(item.name), usedMembers);
      valueLines.push(...haxe.value({ ...item, symbol: item.runtime }, member));
      values.push({ name: item.name, member });
    }
    if (item.isType) {
      typeLines.push(haxe.declaration(item, entry.specifier));
      types.push({
        name: item.name,
        type: item.haxePath,
        ...(item.ambient ? { ambient: true } : {}),
      });
    }
  }
  write(
    entry.haxePackage,
    entry.moduleName,
    [
      `package ${entry.haxePackage};`,
      "",
      "#if (js && flight_esm)",
      `@:jsRequire(${JSON.stringify(entry.specifier)})`,
      `extern class ${entry.moduleName} {`,
      ...valueLines.map((line) => `  ${line}`),
      "}",
      "#else",
      '#error "Flight ESM bindings require the JavaScript target and flight_esm."',
      "#end",
      "",
    ].join("\n"),
  );
  if (types.length) {
    write(
      entry.typesPackage,
      "Types",
      [
        `package ${entry.typesPackage};`,
        "",
        "#if (js && flight_esm)",
        ...typeLines,
        "#else",
        '#error "Flight ESM bindings require the JavaScript target and flight_esm."',
        "#end",
        "",
      ].join("\n"),
    );
  }
  inventory.push({
    specifier: entry.specifier,
    module: `${entry.haxePackage}.${entry.moduleName}`,
    values,
    types,
  });
}

writeFileSync(
  path.join(output, "flight/esm/exports.json"),
  "[\n" +
    inventory.map((entry) => "  " + JSON.stringify(entry)).join(",\n") +
    "\n]\n",
);
const counts = inventory.reduce(
  (total, entry) => [
    total[0] + entry.values.length,
    total[1] + entry.types.length,
  ],
  [0, 0],
);
process.stderr.write(
  `Generated ${counts[0]} ESM value exports and ${counts[1]} type exports across ${entries.length} public entry points.\n`,
);

function unalias(symbol) {
  return symbol.flags & ts.SymbolFlags.Alias
    ? checker.getAliasedSymbol(symbol)
    : symbol;
}

function isAmbient(symbol) {
  return (
    Boolean(symbol.declarations?.length) &&
    symbol.declarations.every(
      (declaration) =>
        declaration.getSourceFile().isDeclarationFile ||
        declaration.flags & ts.NodeFlags.Ambient,
    )
  );
}

function runtimeSymbol(source, exported, seen = new Set()) {
  const symbol = unalias(exported);
  const typeOnly = checker.getTypeOnlyAliasDeclaration(
    exported,
    ts.SymbolFlags.Value,
  );
  if (symbol.flags & ts.SymbolFlags.Value && !typeOnly && !isAmbient(symbol))
    return symbol;
  if (!typeOnly || seen.has(source)) return undefined;
  seen.add(source);
  // An explicit type re-export cannot hide the runtime name supplied by an export-star.
  for (const declaration of source.statements) {
    if (
      !ts.isExportDeclaration(declaration) ||
      declaration.isTypeOnly ||
      declaration.exportClause ||
      !declaration.moduleSpecifier
    )
      continue;
    const targetModule = checker.getSymbolAtLocation(
      declaration.moduleSpecifier,
    );
    const targetSource = targetModule?.declarations?.find(ts.isSourceFile);
    if (!targetSource) continue;
    const match = checker
      .getExportsOfModule(targetModule)
      .find((item) => item.getName() === exported.getName());
    if (match) {
      const found = runtimeSymbol(targetSource, match, seen);
      if (found) return found;
    }
  }
  return undefined;
}

function loadTypeScript() {
  const configured = process.env.FLIGHT_HAXE_TYPESCRIPT;
  if (configured) return require(configured);
  for (const name of ["typescript5", "typescript"]) {
    try {
      return require(name);
    } catch (error) {
      if (error.code !== "MODULE_NOT_FOUND") throw error;
    }
  }
  throw new Error(
    "Install TypeScript 5.9.3 or set FLIGHT_HAXE_TYPESCRIPT to its module path.",
  );
}

function packageEntries(root) {
  const manifests = readdirSync(path.join(root, "packages")).sort(compare);
  const entries = [];
  const modules = new Set();
  for (const packageName of manifests) {
    const folder = path.join(root, "packages", packageName);
    const file = path.join(folder, "package.json");
    if (!existsSync(file)) continue;
    const manifest = JSON.parse(readFileSync(file, "utf8"));
    if (
      manifest.private ||
      manifest.flight?.environment === "node" ||
      !manifest.name?.startsWith("@flighthq/")
    )
      continue;
    for (const [key, conditions] of Object.entries(manifest.exports ?? {}).sort(
      ([left], [right]) => compare(left, right),
    )) {
      const runtime =
        typeof conditions === "string"
          ? conditions
          : (conditions.import ?? conditions.default);
      if (!runtime) continue;
      const subpath = key === "." ? "" : key.slice(2);
      const specifier = subpath ? `${manifest.name}/${subpath}` : manifest.name;
      if (!runtime.startsWith("./dist/") || !runtime.endsWith(".js")) {
        throw new Error(
          `Unsupported public ESM declaration ${specifier} → ${runtime}`,
        );
      }
      const source = path.join(
        folder,
        "src",
        runtime.slice("./dist/".length, -3) + ".ts",
      );
      if (!existsSync(source))
        throw new Error(`Missing TypeScript source for ${specifier}`);
      const stem = packageName.replaceAll("-", "_");
      const parts = subpath.split("/").filter(Boolean);
      const haxePackage = parts.length ? `flight.esm.${stem}` : "flight.esm";
      const moduleName = typeName(parts.length ? parts.join("-") : packageName);
      const typesPackage = `flight.esm.types.${[stem, ...parts].join("_").replaceAll("-", "_")}`;
      const module = `${haxePackage}.${moduleName}`.toLowerCase();
      if (modules.has(module))
        throw new Error(
          `Haxe module name collision for ${specifier}: ${module}`,
        );
      modules.add(module);
      entries.push({
        specifier,
        source,
        packageName,
        subpath,
        haxePackage,
        moduleName,
        typesPackage,
      });
    }
  }
  return entries;
}

function write(haxePackage, moduleName, text) {
  const directory = path.join(output, ...haxePackage.split("."));
  mkdirSync(directory, { recursive: true });
  writeFileSync(path.join(directory, moduleName + ".hx"), text);
}

function compare(left, right) {
  return left < right ? -1 : left > right ? 1 : 0;
}

function uniqueName(name, used) {
  let unique = name;
  for (let suffix = 2; used.has(unique); suffix++) unique = `${name}_${suffix}`;
  used.add(unique);
  return unique;
}
