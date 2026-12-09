const reserved = new Set(
  "abstract break callback case cast catch class continue default do dynamic else enum extends extern false final for function if implements import in inline interface macro new null operator overload override package private public return static super switch this throw true try typedef untyped using var while".split(
    " ",
  ),
);

export function identifier(name) {
  const clean = name.replace(/[^A-Za-z0-9_]/g, "_");
  const valid = /^[A-Za-z_]/.test(clean) ? clean : "_" + clean;
  return reserved.has(valid) ? valid + "_" : valid;
}

export function typeName(name) {
  const title = name
    .replace(/(^|[-_/])([a-zA-Z0-9])/g, (_, __, start) => start.toUpperCase())
    .replace(/([23])d(?=[A-Z]|$)/g, "$1D");
  const clean = identifier(title);
  return /^[A-Z]/.test(clean) ? clean : "Type" + clean;
}

export function nativeName(original, name) {
  return original === name ? [] : [`@:native(${JSON.stringify(original)})`];
}

const browserTypes = new Map(
  Object.entries({
    AbortController: "js.html.AbortController",
    AbortSignal: "js.html.AbortSignal",
    CanvasRenderingContext2D: "js.html.CanvasRenderingContext2D",
    CanvasGradient: "js.html.CanvasGradient",
    CanvasPattern: "js.html.CanvasPattern",
    Document: "js.html.Document",
    Element: "js.html.Element",
    Event: "js.html.Event",
    EventTarget: "js.html.EventTarget",
    HTMLElement: "js.html.Element",
    HTMLCanvasElement: "js.html.CanvasElement",
    HTMLImageElement: "js.html.ImageElement",
    HTMLVideoElement: "js.html.VideoElement",
    HTMLAudioElement: "js.html.AudioElement",
    ImageBitmap: "js.html.ImageBitmap",
    ImageData: "js.html.ImageData",
    File: "js.html.File",
    Blob: "js.html.Blob",
    Storage: "js.html.Storage",
    Window: "js.html.Window",
    WebGLRenderingContext: "js.html.webgl.RenderingContext",
    WebGL2RenderingContext: "js.html.webgl.WebGL2RenderingContext",
  }),
);
const jsTypes = new Set(
  "ArrayBuffer DataView Date Error Float32Array Float64Array Int8Array Int16Array Int32Array Uint8Array Uint8ClampedArray Uint16Array Uint32Array".split(
    " ",
  ),
);
const iterableTypes = new Set([
  "Array",
  "ReadonlyArray",
  "Promise",
  "PromiseLike",
  "Map",
  "ReadonlyMap",
  "Set",
  "ReadonlySet",
]);

export class HaxeTypes {
  constructor(ts, checker, publicTypes) {
    this.ts = ts;
    this.checker = checker;
    this.publicTypes = publicTypes;
  }

  value(item, name) {
    const type = this.symbolType(item.symbol);
    if (item.symbol.flags & this.ts.SymbolFlags.Class) {
      return [
        ...nativeName(item.name, name),
        `public static final ${name}:Dynamic;`,
      ];
    }
    return this.member(item.name, name, type, new Map(), "static ");
  }

  member(original, name, type, scope, access = "") {
    const signatures = type.getCallSignatures();
    if (signatures.length > 0 && type.getProperties().length === 0) {
      const [first, ...overloads] = signatures.map((signature) =>
        this.signature(signature, scope),
      );
      return [
        ...nativeName(original, name),
        ...overloads.map((overload) => this.overload(overload)),
        `public ${access}function ${name}${first.generics}(${first.params}):${first.result};`,
      ];
    }
    return [
      ...nativeName(original, name),
      `public ${access}final ${name}:${this.render(type, scope)};`,
    ];
  }

  overload(signature) {
    return `@:overload(function${signature.generics}(${signature.params}):${signature.result} {})`;
  }

  declaration(item, specifier) {
    const canonical = this.publicTypes.get(item.symbol);
    const parameters = this.typeParameters(item.symbol);
    const names = this.parameterNames(parameters);
    const generics = this.generics(names);
    if (canonical.haxePath !== item.haxePath) {
      return `typedef ${item.haxeName}${generics} = ${canonical.haxePath}${generics};\n`;
    }
    const type = this.checker.getDeclaredTypeOfSymbol(item.symbol);
    if (
      item.runtime === item.symbol &&
      item.symbol.flags & this.ts.SymbolFlags.Class
    ) {
      return this.classDeclaration(item, specifier, type, names);
    }
    const projected = this.render(type, names, {
      exclude: item.symbol,
      record: true,
    });
    // Before narrowing a tagged union, TypeScript exposes only its shared
    // properties. Keep that structural view so each case remains assignable.
    const shape =
      projected === "Dynamic" && this.isTaggedRecord(type)
        ? this.record(type, names, 0)
        : projected;
    return `typedef ${item.haxeName}${generics} = ${shape};\n`;
  }

  classDeclaration(item, specifier, instance, scope) {
    const declared = this.symbolType(item.symbol);
    const isAbstract = item.symbol.declarations.some(
      (declaration) =>
        this.ts.getCombinedModifierFlags(declaration) &
        this.ts.ModifierFlags.Abstract,
    );
    const constructors = isAbstract
      ? []
      : declared.getConstructSignatures().filter((signature) => {
          const modifiers = signature.declaration
            ? this.ts.getCombinedModifierFlags(signature.declaration)
            : 0;
          return !(
            modifiers &
            (this.ts.ModifierFlags.Private | this.ts.ModifierFlags.Protected)
          );
        });
    const members = [];
    if (constructors.length) {
      const [first, ...overloads] = constructors.map((signature) => ({
        ...this.signature(signature, scope),
        result: "Void",
      }));
      members.push(...overloads.map((overload) => this.overload(overload)));
      members.push(`public function new(${first.params});`);
    }
    for (const [properties, access] of [
      [instance.getProperties(), ""],
      [declared.getProperties(), "static "],
    ]) {
      for (const property of properties) {
        const original = property.getName();
        const declaration =
          property.valueDeclaration ?? property.declarations?.[0];
        const modifiers = declaration
          ? this.ts.getCombinedModifierFlags(declaration)
          : 0;
        if (
          original === "prototype" ||
          original.startsWith("__@") ||
          modifiers &
            (this.ts.ModifierFlags.Private | this.ts.ModifierFlags.Protected)
        )
          continue;
        const name = identifier(original);
        members.push(
          ...this.member(
            original,
            name,
            this.symbolType(property),
            scope,
            access,
          ),
        );
      }
    }
    return [
      `@:jsRequire(${JSON.stringify(specifier)}, ${JSON.stringify(item.name)})`,
      `extern class ${item.haxeName}${this.generics(scope)} {`,
      ...members.map((line) => `  ${line}`),
      "}",
      "",
    ].join("\n");
  }

  symbolType(symbol) {
    return this.checker.getTypeOfSymbolAtLocation(
      symbol,
      symbol.valueDeclaration ?? symbol.declarations?.[0],
    );
  }

  typeParameters(symbol) {
    const declaration = symbol.declarations?.find(
      (item) => item.typeParameters?.length,
    );
    return (
      declaration?.typeParameters.map((parameter) =>
        this.checker.getTypeAtLocation(parameter),
      ) ?? []
    );
  }

  parameterNames(parameters) {
    const names = new Map();
    for (const parameter of parameters)
      names.set(parameter, typeName(parameter.symbol?.getName() ?? "T"));
    return names;
  }

  generics(names) {
    return names.size ? `<${[...names.values()].join(", ")}>` : "";
  }

  signature(signature, scope = new Map(), depth = 0) {
    const ownNames = this.parameterNames(signature.typeParameters ?? []);
    const names = new Map([...scope, ...ownNames]);
    const params = signature.getParameters().map((symbol, index) => {
      const declaration = symbol.valueDeclaration ?? symbol.declarations?.[0];
      const type = this.checker.getTypeOfSymbolAtLocation(
        symbol,
        declaration ?? signature.declaration,
      );
      const name =
        symbol.getName() === "__0"
          ? `arg${index}`
          : identifier(symbol.getName());
      if (declaration?.dotDotDotToken) {
        const item = this.checker.getIndexTypeOfType(
          type,
          this.ts.IndexKind.Number,
        );
        return `...${name}:${item ? this.render(item, names, {}, depth + 1) : "Dynamic"}`;
      }
      const optional =
        declaration?.questionToken ||
        declaration?.initializer ||
        symbol.flags & this.ts.SymbolFlags.Optional;
      return `${optional ? "?" : ""}${name}:${this.render(type, names, {}, depth + 1)}`;
    });
    return {
      generics: this.generics(ownNames),
      params: params.join(", "),
      result: this.render(signature.getReturnType(), names, {}, depth + 1),
    };
  }

  render(type, scope, options = {}, depth = 0) {
    if (depth > 5) return "Dynamic";
    const { ts, checker } = this;
    const flags = type.flags;
    const render = (child) => this.render(child, scope, {}, depth + 1);
    if (scope.has(type)) return scope.get(type);
    const symbol = type.aliasSymbol ?? type.symbol;
    if (symbol && symbol !== options.exclude) {
      const exported = this.publicTypes.get(symbol);
      if (exported) {
        const count = this.typeParameters(symbol).length;
        const args = this.arguments(type);
        const types = Array.from({ length: count }, (_, index) =>
          args[index] ? render(args[index]) : "Dynamic",
        );
        return (
          exported.haxePath + (types.length ? `<${types.join(", ")}>` : "")
        );
      }
      const name = symbol.getName();
      if (browserTypes.has(name)) return browserTypes.get(name);
      if (jsTypes.has(name)) return `js.lib.${name}`;
      if (iterableTypes.has(name)) {
        const args = this.arguments(type);
        const element = (index) =>
          args[index] ? render(args[index]) : "Dynamic";
        if (name === "Array" || name === "ReadonlyArray")
          return `Array<${element(0)}>`;
        if (name === "Promise" || name === "PromiseLike")
          return `js.lib.Promise<${element(0)}>`;
        if (name === "Set" || name === "ReadonlySet")
          return `js.lib.Set<${element(0)}>`;
        return `js.lib.Map<${element(0)}, ${element(1)}>`;
      }
      if (name === "Readonly" || name === "Partial" || name === "Required") {
        const [wrapped] = this.arguments(type);
        if (wrapped && name === "Readonly") return render(wrapped);
      }
    }

    if (flags & ts.TypeFlags.StringLike) return "String";
    if (flags & ts.TypeFlags.NumberLike) return "Float";
    if (flags & ts.TypeFlags.BooleanLike) return "Bool";
    if (flags & ts.TypeFlags.Void) return "Void";
    if (flags & ts.TypeFlags.BigIntLike) return "Dynamic";
    if (
      flags &
      (ts.TypeFlags.Any |
        ts.TypeFlags.Unknown |
        ts.TypeFlags.Never |
        ts.TypeFlags.TypeParameter |
        ts.TypeFlags.Null |
        ts.TypeFlags.Undefined)
    )
      return "Dynamic";

    if (type.isUnion()) {
      const defined = type.types.filter(
        (item) => !(item.flags & (ts.TypeFlags.Null | ts.TypeFlags.Undefined)),
      );
      const projected = [...new Set(defined.map(render))];
      if (projected.length !== 1 || projected[0] === "Void") return "Dynamic";
      return defined.length < type.types.length && projected[0] !== "Dynamic"
        ? `Null<${projected[0]}>`
        : projected[0];
    }
    if (checker.isTupleType(type) || checker.isArrayType(type)) {
      const projected = [...new Set(this.arguments(type).map(render))];
      return `Array<${projected.length === 1 ? projected[0] : "Dynamic"}>`;
    }
    const signatures = type.getCallSignatures();
    if (
      signatures.length === 1 &&
      !signatures[0].typeParameters?.length &&
      depth < 3
    ) {
      const signature = this.signature(signatures[0], scope, depth + 1);
      // A callback can accept additional arguments from JS, so expose its fixed parameter list.
      if (!signature.params.includes("..."))
        return `((${signature.params}) -> ${signature.result})`;
    }
    const anonymous = !symbol || symbol.flags & ts.SymbolFlags.ObjectLiteral;
    const mapped =
      flags & ts.TypeFlags.Object && type.objectFlags & ts.ObjectFlags.Mapped;
    const intersection =
      type.isIntersection() &&
      type.types.every((branch) => branch.flags & ts.TypeFlags.Object);
    if (
      options.record ||
      ((anonymous || mapped || intersection) && depth < 2)
    ) {
      return this.record(type, scope, depth);
    }
    return "Dynamic";
  }

  record(type, scope, depth) {
    const properties = this.checker
      .getPropertiesOfType(type)
      .filter(
        (property) =>
          identifier(property.getName()) === property.getName() &&
          !property.getName().startsWith("__@"),
      );
    if (properties.length === 0 || (depth > 0 && properties.length > 50))
      return "Dynamic";
    const fields = properties.map((property) => {
      const declaration =
        property.valueDeclaration ?? property.declarations?.[0];
      const value = this.checker.getTypeOfSymbolAtLocation(
        property,
        declaration,
      );
      const optional = property.flags & this.ts.SymbolFlags.Optional;
      return `${optional ? "?" : ""}${property.getName()}:${this.render(value, scope, {}, depth + 1)}`;
    });
    return `{ ${fields.join(", ")} }`;
  }

  isTaggedRecord(type) {
    const { ts, checker } = this;
    if (
      !type.isUnion() ||
      !type.types.every(
        (branch) =>
          branch.flags & (ts.TypeFlags.Object | ts.TypeFlags.Intersection),
      )
    )
      return false;

    return checker.getPropertiesOfType(type).some((property) => {
      if (property.flags & ts.SymbolFlags.Optional) return false;
      const tags = type.types.map((branch) =>
        checker.getTypeOfPropertyOfType(branch, property.getName()),
      );
      return (
        tags.every(
          (tag) =>
            tag?.flags &
            (ts.TypeFlags.StringLiteral | ts.TypeFlags.NumberLiteral),
        ) && new Set(tags.map((tag) => tag.value)).size === type.types.length
      );
    });
  }

  arguments(type) {
    if (type.aliasTypeArguments?.length) return type.aliasTypeArguments;
    return type.objectFlags & this.ts.ObjectFlags.Reference
      ? this.checker.getTypeArguments(type)
      : [];
  }
}
