// Haxe JavaScript externs for the packages no Rust crate describes, read from the typed public API that
// `npm run api -- --typed-api` writes beside this crate. They sit beside the Rust-derived JavaScript externs
// in `flight._js`, reuse a Rust-derived type wherever one has the same name, and exist only on the
// JavaScript target: nothing here names a native symbol, and every module refuses hl and cpp.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value as Json;

use crate::haxe_common::{crate_dir_to_module, write_if_changed};
use crate::parse::HAXE_KEYWORDS;

const PKG: &str = "flight._js";

pub const TYPED_API_FILE: &str = "typescript_api.json";

#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Any,
    Boolean,
    Never,
    Null,
    Number,
    String,
    Undefined,
    Unknown,
    Void,
    Literal(Literal),
    Array(Box<Ty>),
    /// `readonly T[]`: `haxe.ds.ReadOnlyArray<T>`, which refuses writes as TypeScript does.
    ReadonlyArray(Box<Ty>),
    Tuple(Vec<Ty>),
    Union(Vec<Ty>),
    Intersection(Vec<Ty>),
    Function(Vec<Signature>),
    Promise(Box<Ty>),
    Record(Box<Ty>),
    Object(Vec<Member>),
    Parameter(String),
    Ref {
        name: String,
        package: Option<String>,
        args: Vec<Ty>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Bool(bool),
    Number(f64),
    String(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub optional: bool,
    pub rest: bool,
    pub ty: Ty,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Signature {
    pub parameters: Vec<Parameter>,
    pub returns: Ty,
    pub type_parameters: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub name: String,
    pub optional: bool,
    pub readonly: bool,
    pub ty: Ty,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeDecl {
    Alias {
        name: String,
        type_parameters: Vec<String>,
        ty: Ty,
    },
    Record {
        name: String,
        type_parameters: Vec<String>,
        members: Vec<Member>,
    },
}

impl TypeDecl {
    pub fn name(&self) -> &str {
        return match self {
            TypeDecl::Alias { name, .. } | TypeDecl::Record { name, .. } => name,
        };
    }

    fn type_parameters(&self) -> &[String] {
        return match self {
            TypeDecl::Alias {
                type_parameters, ..
            }
            | TypeDecl::Record {
                type_parameters, ..
            } => type_parameters,
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Constant {
        name: String,
        ty: Ty,
    },
    Function {
        name: String,
        signatures: Vec<Signature>,
    },
}

impl Value {
    pub fn name(&self) -> &str {
        return match self {
            Value::Constant { name, .. } | Value::Function { name, .. } => name,
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    pub name: String,
    pub types: Vec<TypeDecl>,
    pub values: Vec<Value>,
}

impl Package {
    /// The directory name under `packages/`: `@flighthq/scene2d-canvas` is `scene2d-canvas`.
    pub fn dir(&self) -> &str {
        return self.name.strip_prefix("@flighthq/").unwrap_or(&self.name);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypedApi {
    pub excluded: Vec<(String, String)>,
    pub packages: Vec<Package>,
    /// Types of other packages the typed packages' public types reach, transitively: declared so the
    /// externs stay typed through the whole closure. They carry types only, never a module.
    pub supporting: Vec<Package>,
}

/// What generation wrote, for the summary line and the output checks.
pub struct TypedOutput {
    /// Rust-derived types kept although their typed declaration differs, because it is generic.
    pub generic_kept: Vec<String>,
    pub modules: Vec<String>,
    /// Rust-derived types whose JavaScript declaration the typed one replaced.
    pub refined: Vec<String>,
    pub shared_types: Vec<String>,
    pub types: Vec<String>,
    pub withheld_facades: Vec<String>,
}

/// The names the Rust-derived output already writes: `types` and `modules` in `flight._js`, `facades`
/// as `flight.<Name>`.
pub struct RustNames<'a> {
    pub facades: &'a BTreeSet<String>,
    pub modules: &'a BTreeSet<String>,
    pub types: &'a BTreeSet<String>,
}

/// What a Rust-derived JavaScript declaration exposes, read back from the file the Rust-derived output
/// wrote, so a typed declaration of the same name is reused only when it says the same thing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RustShape {
    /// `public var <field>(get, set)` accessors of an `abstract <Name>(Dynamic)`.
    pub fields: BTreeSet<String>,
    /// `public static inline var <Variant>:<Name> = <n>` of an `abstract <Name>(Int)` facade.
    pub int_variants: Vec<String>,
}

/// Reads a Rust-derived declaration's shape from its generated Haxe source.
pub fn read_rust_shape(source: &str) -> RustShape {
    let mut shape = RustShape::default();
    for line in source.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("public var ")
            && let Some(name) = rest.split('(').next()
            && rest.contains("(get, set)")
        {
            shape.fields.insert(name.to_string());
        }
        if let Some(rest) = line.strip_prefix("public static inline var ")
            && let Some(name) = rest.split(':').next()
        {
            shape.int_variants.push(name.to_string());
        }
    }
    return shape;
}

// Whether a typed declaration says what the Rust-derived declaration of its name says: a record with
// exactly the Rust fields. Anything else (more fields, fewer, or a non-record such as an array alias)
// is a different JavaScript shape.
fn is_rust_compatible(decl: &TypeDecl, shape: &RustShape) -> bool {
    let TypeDecl::Record { members, .. } = decl else {
        return false;
    };
    let names: BTreeSet<String> = members.iter().map(|member| member.name.clone()).collect();
    return names == shape.fields;
}

pub fn load_typed_api(path: &Path) -> Result<TypedApi, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let json: Json = serde_json::from_str(&text)
        .map_err(|error| format!("{} is not JSON: {error}", path.display()))?;
    return parse_typed_api(&json);
}

pub fn parse_typed_api(json: &Json) -> Result<TypedApi, String> {
    let excluded = array(json, "excluded")?
        .iter()
        .map(|entry| Ok((string(entry, "name")?, string(entry, "reason")?)))
        .collect::<Result<Vec<_>, String>>()?;
    let packages = parse_packages(json, "packages")?;
    let supporting = parse_packages(json, "supporting")?;
    return Ok(TypedApi {
        excluded,
        packages,
        supporting,
    });
}

fn parse_packages(json: &Json, key: &str) -> Result<Vec<Package>, String> {
    return array(json, key)?
        .iter()
        .map(|package| {
            let name = string(package, "name")?;
            let types = array(package, "types")?
                .iter()
                .map(parse_type_decl)
                .collect::<Result<Vec<_>, String>>()
                .map_err(|error| format!("{name}: {error}"))?;
            let values = array(package, "values")?
                .iter()
                .map(parse_value)
                .collect::<Result<Vec<_>, String>>()
                .map_err(|error| format!("{name}: {error}"))?;
            Ok(Package {
                name,
                types,
                values,
            })
        })
        .collect::<Result<Vec<_>, String>>();
}

/// Writes the externs of every typed package into `out_dir`. A typed declaration named like a
/// Rust-derived `flight._js` type is that type, never a second one. One named like a Rust-derived
/// `flight.<Name>` facade alone (a Rust enum, the same on every target) keeps its JavaScript declaration
/// in `flight._js`, which the typed externs use, and leaves the facade to the Rust-derived output.
pub fn generate(
    api: &TypedApi,
    out_dir: &Path,
    rust: &RustNames<'_>,
) -> Result<TypedOutput, Vec<String>> {
    let js_dir = out_dir.join("flight").join("_js");
    // The Rust-derived declarations and facades a typed declaration shares a name with, as written.
    let mut shapes = BTreeMap::new();
    let mut facade_sources = BTreeMap::new();
    for package in api.packages.iter().chain(&api.supporting) {
        for decl in &package.types {
            let name = decl.name();
            if rust.types.contains(name)
                && let Ok(source) = std::fs::read_to_string(js_dir.join(format!("{name}.hx")))
            {
                shapes.insert(name.to_string(), read_rust_shape(&source));
            }
            if rust.facades.contains(name)
                && let Ok(source) =
                    std::fs::read_to_string(out_dir.join("flight").join(format!("{name}.hx")))
            {
                facade_sources.insert(name.to_string(), source);
            }
        }
    }
    let mut plan = plan(api, rust, &shapes)?;
    // A withheld Rust enum facade whose JavaScript representation differs (an Int abstract where
    // JavaScript holds strings) selects the typed declaration on JavaScript and stays as written on
    // every other target; the typed variants keep the facade's spelling so source written against it
    // compiles on both.
    let mut conditional_facades = BTreeMap::new();
    for (name, source) in &facade_sources {
        let Some(decl) = plan.declared.get(name) else {
            continue;
        };
        let shape = read_rust_shape(source);
        if shape.int_variants.is_empty() || !is_string_enum(decl.decl) {
            continue;
        }
        plan.variant_spellings
            .insert(name.clone(), shape.int_variants.clone());
        conditional_facades.insert(name.clone(), js_conditional_facade(name, source));
    }
    let write = |path: PathBuf, content: String| write_if_changed(&path, &content);
    std::fs::create_dir_all(js_dir.join("_fn")).unwrap();
    for (name, decl) in &plan.declared {
        write(
            js_dir.join(format!("{name}.hx")),
            emit_type_decl(decl.decl, &plan),
        );
        if let Some(facade) = conditional_facades.get(name) {
            write(
                out_dir.join("flight").join(format!("{name}.hx")),
                facade.clone(),
            );
        } else if !plan.withheld.contains(name) {
            write(
                out_dir.join("flight").join(format!("{name}.hx")),
                emit_type_facade(name, decl.decl.type_parameters(), &decl.package),
            );
        }
    }
    for (package, module) in api.packages.iter().zip(&plan.modules) {
        write(
            js_dir.join("_fn").join(format!("{module}.hx")),
            emit_module(package, module, &plan),
        );
        write(
            out_dir.join("flight").join(format!("{module}.hx")),
            emit_module_facade(package, module),
        );
    }
    return Ok(TypedOutput {
        generic_kept: plan.generic_kept.iter().cloned().collect(),
        modules: plan.modules.clone(),
        refined: plan.refined.iter().cloned().collect(),
        shared_types: plan.shared.iter().cloned().collect(),
        types: plan.declared.keys().cloned().collect(),
        withheld_facades: plan.withheld.iter().cloned().collect(),
    });
}

struct DeclaredType<'a> {
    decl: &'a TypeDecl,
    package: String,
}

struct Plan<'a> {
    declared: BTreeMap<String, DeclaredType<'a>>,
    // Rust-derived types whose differing typed declaration is generic, kept as Rust wrote them.
    generic_kept: BTreeSet<String>,
    modules: Vec<String>,
    refined: BTreeSet<String>,
    // A string enum's variant spellings taken from the Rust facade of its name, case-insensitively.
    variant_spellings: BTreeMap<String, Vec<String>>,
    rust_types: &'a BTreeSet<String>,
    shared: BTreeSet<String>,
    withheld: BTreeSet<String>,
}

// Names every module and type, and refuses output that would collide with itself or with the
// Rust-derived externs: two typed packages declaring one type name, a module named like a type, or a
// module the Rust-derived externs already write.
fn plan<'a>(
    api: &'a TypedApi,
    rust: &RustNames<'a>,
    shapes: &BTreeMap<String, RustShape>,
) -> Result<Plan<'a>, Vec<String>> {
    let rust_types = rust.types;
    let mut errors = Vec::new();
    let mut declared: BTreeMap<String, DeclaredType<'a>> = BTreeMap::new();
    let mut shared = BTreeSet::new();
    // Rust-derived `flight._js` types whose JavaScript shape the typed declaration replaces; their
    // Rust-derived facades already select a backend per target and stay as written.
    let mut refined = BTreeSet::new();
    let mut generic_kept = BTreeSet::new();
    for package in api.packages.iter().chain(&api.supporting) {
        for decl in &package.types {
            let name = decl.name();
            if !is_haxe_type_name(name) {
                errors.push(format!(
                    "{}: type {name} is not a valid Haxe type name",
                    package.name
                ));
                continue;
            }
            if rust_types.contains(name) {
                match shapes.get(name) {
                    // Rust-derived references name the type without type arguments, so a generic
                    // typed declaration cannot take its place: the Rust declaration is kept and the
                    // name is reported, never silently reused.
                    Some(shape)
                        if !is_rust_compatible(decl, shape)
                            && !decl.type_parameters().is_empty() =>
                    {
                        generic_kept.insert(name.to_string());
                        shared.insert(name.to_string());
                        continue;
                    }
                    Some(shape) if !is_rust_compatible(decl, shape) => {
                        refined.insert(name.to_string());
                    }
                    _ => {
                        shared.insert(name.to_string());
                        continue;
                    }
                }
            }
            if let Some(existing) = declared.get(name) {
                errors.push(format!(
                    "type {name} is declared by both {} and {}",
                    existing.package, package.name
                ));
                continue;
            }
            declared.insert(
                name.to_string(),
                DeclaredType {
                    decl,
                    package: package.name.clone(),
                },
            );
        }
    }
    // Every package type the closure names is declared or Rust-derived: none is silently `Dynamic`.
    let mut unresolved = BTreeSet::new();
    for package in api.packages.iter().chain(&api.supporting) {
        for decl in &package.types {
            match decl {
                TypeDecl::Alias { ty, .. } => collect_package_refs(ty, &mut unresolved),
                TypeDecl::Record { members, .. } => {
                    for member in members {
                        collect_package_refs(&member.ty, &mut unresolved);
                    }
                }
            }
        }
        for value in &package.values {
            match value {
                Value::Constant { ty, .. } => collect_package_refs(ty, &mut unresolved),
                Value::Function { signatures, .. } => {
                    collect_signature_refs(signatures, &mut unresolved);
                }
            }
        }
    }
    for (package, name) in unresolved {
        let resolved = declared
            .get(&name)
            .is_some_and(|decl| decl.package == package)
            || rust_types.contains(&name);
        if !resolved {
            errors.push(format!(
                "{package}: type {name} is referenced but neither declared nor Rust-derived"
            ));
        }
    }
    let withheld: BTreeSet<String> = declared
        .keys()
        .filter(|name| rust.facades.contains(*name) || refined.contains(*name))
        .cloned()
        .collect();
    let mut known: BTreeSet<String> = rust_types
        .iter()
        .filter(|name| !refined.contains(*name))
        .cloned()
        .collect();
    known.extend(rust.facades.iter().cloned());
    known.extend(declared.keys().cloned());
    let mut modules = Vec::new();
    let mut module_keys = BTreeSet::new();
    for package in &api.packages {
        let module = crate_dir_to_module(&format!("flight-{}", package.dir()), &BTreeSet::new());
        let key = module.to_ascii_lowercase();
        if rust
            .modules
            .iter()
            .chain(rust.facades.iter())
            .any(|existing| existing.eq_ignore_ascii_case(&module))
        {
            errors.push(format!(
                "{}: module {module} is already written by the Rust-derived externs",
                package.name
            ));
        }
        if known.iter().any(|ty| ty.eq_ignore_ascii_case(&module)) {
            errors.push(format!(
                "{}: module {module} would share a file with the type of that name",
                package.name
            ));
        }
        if !module_keys.insert(key) {
            errors.push(format!("{}: module {module} is not unique", package.name));
        }
        modules.push(module);
    }
    let lower: Vec<String> = known.iter().map(|ty| ty.to_ascii_lowercase()).collect();
    for name in declared.keys() {
        if lower
            .iter()
            .filter(|ty| **ty == name.to_ascii_lowercase())
            .count()
            > 1
        {
            errors.push(format!(
                "type {name} differs only in case from another type and would share its file"
            ));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    return Ok(Plan {
        declared,
        generic_kept,
        modules,
        refined,
        rust_types,
        shared,
        variant_spellings: BTreeMap::new(),
        withheld,
    });
}

// Every `(package, name)` reference to a package-owned type inside `ty`.
fn collect_package_refs(ty: &Ty, out: &mut BTreeSet<(String, String)>) {
    match ty {
        Ty::Array(inner) | Ty::ReadonlyArray(inner) | Ty::Promise(inner) | Ty::Record(inner) => {
            collect_package_refs(inner, out)
        }
        Ty::Tuple(parts) | Ty::Union(parts) | Ty::Intersection(parts) => {
            for part in parts {
                collect_package_refs(part, out);
            }
        }
        Ty::Function(signatures) => collect_signature_refs(signatures, out),
        Ty::Object(members) => {
            for member in members {
                collect_package_refs(&member.ty, out);
            }
        }
        Ty::Ref {
            name,
            package,
            args,
        } => {
            if let Some(package) = package {
                out.insert((package.clone(), name.clone()));
            }
            for arg in args {
                collect_package_refs(arg, out);
            }
        }
        _ => {}
    }
}

fn collect_signature_refs(signatures: &[Signature], out: &mut BTreeSet<(String, String)>) {
    for signature in signatures {
        for parameter in &signature.parameters {
            collect_package_refs(&parameter.ty, out);
        }
        collect_package_refs(&signature.returns, out);
    }
}

fn emit_module(package: &Package, module: &str, plan: &Plan<'_>) -> String {
    let mut out = format!(
        "package {PKG}._fn;\n\n@:jsRequire(\"{}\")\nextern class {module} {{\n",
        package.name
    );
    for value in &package.values {
        let native = value.name();
        let name = haxe_identifier(native);
        match value {
            Value::Constant { ty, .. } => {
                let ty = map_type(ty, plan, &Scope::default(), Position::Value);
                writeln!(out, "\t@:native(\"{native}\")").unwrap();
                writeln!(out, "\tpublic static final {name}:{ty};").unwrap();
            }
            Value::Function { signatures, .. } => {
                let Some((first, overloads)) = signatures.split_first() else {
                    continue;
                };
                for overload in overloads {
                    let (params, returns, _) = function_parts(overload, plan, false);
                    writeln!(
                        out,
                        "\t@:overload(function({}):{returns} {{}})",
                        params.join(", ")
                    )
                    .unwrap();
                }
                let (params, returns, generics) = function_parts(first, plan, true);
                writeln!(out, "\t@:native(\"{native}\")").unwrap();
                writeln!(
                    out,
                    "\tpublic static function {name}{generics}({}):{returns};",
                    params.join(", ")
                )
                .unwrap();
            }
        }
    }
    out.push_str("}\n");
    return out;
}

// The parameter list, return type and type parameter clause of one extern signature. An overload
// cannot be generic in Haxe, so its type parameters read as `Dynamic`.
fn function_parts(
    signature: &Signature,
    plan: &Plan<'_>,
    generic: bool,
) -> (Vec<String>, String, String) {
    let scope = if generic {
        Scope::with(&signature.type_parameters)
    } else {
        Scope::default()
    };
    let mut params = Vec::new();
    for parameter in &signature.parameters {
        let name = haxe_identifier(&parameter.name);
        if parameter.rest {
            let element = match &parameter.ty {
                Ty::Array(element) => map_type(element, plan, &scope, Position::Value),
                _ => "Dynamic".to_string(),
            };
            params.push(format!("{name}:haxe.extern.Rest<{element}>"));
            continue;
        }
        let ty = map_type(&parameter.ty, plan, &scope, Position::Value);
        let optional = if parameter.optional { "?" } else { "" };
        params.push(format!("{optional}{name}:{ty}"));
    }
    let returns = map_type(&signature.returns, plan, &scope, Position::Return);
    let generics = if !generic || signature.type_parameters.is_empty() {
        String::new()
    } else {
        format!("<{}>", signature.type_parameters.join(", "))
    };
    return (params, returns, generics);
}

fn emit_module_facade(package: &Package, module: &str) -> String {
    return js_only_facade(
        &format!("typedef {module} = {PKG}._fn.{module};"),
        module,
        &package.name,
    );
}

fn emit_type_facade(name: &str, type_parameters: &[String], package: &str) -> String {
    let params = generic_clause(type_parameters);
    return js_only_facade(
        &format!("typedef {name}{params} = {PKG}.{name}{params};"),
        name,
        package,
    );
}

// The `flight.<Name>` facade of a JavaScript-only declaration. Rust-derived facades select hl, cpp or
// JavaScript; these have no native backend, so every other target is a compile error naming why.
fn js_only_facade(body: &str, name: &str, package: &str) -> String {
    return format!(
        "package flight;\n\n#if (js && flight_esm)\n\n{body}\n\n#elseif js\n\n#error \"flight.{name} on js requires flight_esm.\"\n\n#else\n\n#error \"flight.{name} is JavaScript-only: {package} has no native backend.\"\n\n#end\n"
    );
}

fn is_string_enum(decl: &TypeDecl) -> bool {
    let TypeDecl::Alias {
        ty: Ty::Union(parts),
        ..
    } = decl
    else {
        return false;
    };
    return parts
        .iter()
        .all(|part| matches!(part, Ty::Literal(Literal::String(_))));
}

// The Rust-derived facade wrapped so JavaScript sees the typed declaration and every other target the
// Rust facade, byte for byte.
fn js_conditional_facade(name: &str, rust_facade: &str) -> String {
    let body = rust_facade
        .strip_prefix("package flight;\n\n")
        .unwrap_or(rust_facade)
        .trim_end();
    return format!(
        "package flight;\n\n#if (js && flight_esm)\n\ntypedef {name} = {PKG}.{name};\n\n#elseif js\n\n#error \"flight.{name} on js requires flight_esm.\"\n\n#else\n\n{body}\n\n#end\n"
    );
}

fn emit_type_decl(decl: &TypeDecl, plan: &Plan<'_>) -> String {
    let scope = Scope::with(decl.type_parameters());
    let params = generic_clause(decl.type_parameters());
    let mut out = format!("package {PKG};\n\n");
    match decl {
        TypeDecl::Record { name, members, .. } => {
            writeln!(
                out,
                "typedef {name}{params} = {};",
                structure(members, plan, &scope, "\n")
            )
            .unwrap();
        }
        TypeDecl::Alias { name, ty, .. } => {
            if let Some(body) = enum_abstract(name, ty, plan.variant_spellings.get(name.as_str())) {
                out.push_str(&body);
            } else {
                let ty = map_type(ty, plan, &scope, Position::Value);
                writeln!(out, "typedef {name}{params} = {ty};").unwrap();
            }
        }
    }
    return out;
}

// A named union of string or integer literals is an `enum abstract`, as the Rust-derived externs give
// a Rust enum; its values convert to the underlying String or Int, which is what JavaScript holds.
fn enum_abstract(name: &str, ty: &Ty, spellings: Option<&Vec<String>>) -> Option<String> {
    let Ty::Union(parts) = ty else {
        return None;
    };
    let mut strings = Vec::new();
    let mut integers = Vec::new();
    for part in parts {
        match part {
            Ty::Literal(Literal::String(value)) => strings.push(value.clone()),
            Ty::Literal(Literal::Number(value)) if value.fract() == 0.0 => {
                integers.push(*value as i64)
            }
            _ => return None,
        }
    }
    let mut out = String::new();
    let mut used = BTreeSet::new();
    if integers.is_empty() {
        writeln!(out, "enum abstract {name}(String) to String {{").unwrap();
        for value in &strings {
            let derived = enum_variant_name(value);
            let spelled = spellings
                .and_then(|names| {
                    names
                        .iter()
                        .find(|name| name.eq_ignore_ascii_case(&derived))
                })
                .cloned()
                .unwrap_or(derived);
            let variant = unique(&mut used, spelled);
            writeln!(out, "\tvar {variant} = \"{}\";", escape_string(value)).unwrap();
        }
    } else if strings.is_empty() {
        writeln!(out, "enum abstract {name}(Int) to Int {{").unwrap();
        for value in &integers {
            let label = if *value < 0 {
                format!("Minus{}", -value)
            } else {
                format!("{value}")
            };
            let variant = unique(&mut used, format!("Value{label}"));
            writeln!(out, "\tvar {variant} = {value};").unwrap();
        }
    } else {
        return None;
    }
    out.push_str("}\n");
    return Some(out);
}

fn enum_variant_name(value: &str) -> String {
    let mut out = String::new();
    let mut upper = true;
    for c in value.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(if upper { c.to_ascii_uppercase() } else { c });
            upper = false;
        } else {
            upper = true;
        }
    }
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        out.insert_str(0, "Value");
    }
    return out;
}

fn unique(used: &mut BTreeSet<String>, name: String) -> String {
    let mut candidate = name.clone();
    let mut index = 2;
    while !used.insert(candidate.clone()) {
        candidate = format!("{name}{index}");
        index += 1;
    }
    return candidate;
}

#[derive(Clone, Copy, PartialEq)]
enum Position {
    Return,
    Value,
}

#[derive(Default)]
struct Scope {
    parameters: BTreeSet<String>,
}

impl Scope {
    fn with(parameters: &[String]) -> Scope {
        return Scope {
            parameters: parameters.iter().cloned().collect(),
        };
    }
}

// The Haxe spelling of a TypeScript type, by the conventions of the Rust-derived JavaScript externs:
// a nullable value is `Null<T>`, a number `Float`, an array `Array<T>`, a tuple the array JavaScript
// holds, and anything with no faithful Haxe shape `Dynamic`.
fn map_type(ty: &Ty, plan: &Plan<'_>, scope: &Scope, position: Position) -> String {
    return match ty {
        Ty::Any | Ty::Unknown | Ty::Never | Ty::Null => "Dynamic".to_string(),
        Ty::Void | Ty::Undefined => {
            if position == Position::Return {
                "Void".to_string()
            } else {
                "Dynamic".to_string()
            }
        }
        Ty::Boolean | Ty::Literal(Literal::Bool(_)) => "Bool".to_string(),
        Ty::Number | Ty::Literal(Literal::Number(_)) => "Float".to_string(),
        Ty::String | Ty::Literal(Literal::String(_)) => "String".to_string(),
        Ty::Array(element) => format!("Array<{}>", map_type(element, plan, scope, Position::Value)),
        Ty::ReadonlyArray(element) => format!(
            "haxe.ds.ReadOnlyArray<{}>",
            map_type(element, plan, scope, Position::Value)
        ),
        Ty::Tuple(elements) => {
            let mapped: BTreeSet<String> = elements
                .iter()
                .map(|element| map_type(element, plan, scope, Position::Value))
                .collect();
            if mapped.len() == 1 {
                format!("Array<{}>", mapped.into_iter().next().unwrap())
            } else {
                "Array<Dynamic>".to_string()
            }
        }
        Ty::Union(parts) => map_union(parts, plan, scope, position),
        Ty::Intersection(parts) => map_intersection(parts, plan, scope),
        Ty::Function(signatures) => map_function(signatures, plan, scope),
        Ty::Promise(value) => {
            let value = map_type(value, plan, scope, Position::Return);
            let value = if value == "Void" {
                "Any".to_string()
            } else {
                value
            };
            format!("js.lib.Promise<{value}>")
        }
        Ty::Record(value) => format!(
            "haxe.DynamicAccess<{}>",
            map_type(value, plan, scope, Position::Value)
        ),
        Ty::Object(members) => structure(members, plan, scope, " "),
        Ty::Parameter(name) => {
            if scope.parameters.contains(name) {
                name.clone()
            } else {
                "Dynamic".to_string()
            }
        }
        Ty::Ref {
            name,
            package,
            args,
        } => map_reference(name, package.as_deref(), args, plan, scope),
    };
}

fn map_union(parts: &[Ty], plan: &Plan<'_>, scope: &Scope, position: Position) -> String {
    let nullable = parts
        .iter()
        .any(|part| matches!(part, Ty::Null | Ty::Undefined | Ty::Void));
    let present: Vec<&Ty> = parts
        .iter()
        .filter(|part| !matches!(part, Ty::Null | Ty::Undefined | Ty::Void))
        .collect();
    if present.is_empty() {
        return if position == Position::Return {
            "Void".to_string()
        } else {
            "Dynamic".to_string()
        };
    }
    let mut mapped: Vec<String> = Vec::new();
    for part in &present {
        let ty = map_type(part, plan, scope, Position::Value);
        if !mapped.contains(&ty) {
            mapped.push(ty);
        }
    }
    let inner = if mapped.iter().any(|ty| ty == "Dynamic") {
        "Dynamic".to_string()
    } else {
        // Two or more distinct shapes are an `EitherType`, nested from the right.
        let mut iter = mapped.into_iter().rev();
        let mut folded = iter.next().unwrap();
        for ty in iter {
            folded = format!("haxe.extern.EitherType<{ty}, {folded}>");
        }
        folded
    };
    return if nullable && inner != "Dynamic" {
        format!("Null<{inner}>")
    } else {
        inner
    };
}

// An intersection of structures is one structure holding every member; a later part's member replaces
// an earlier one of the same name, as TypeScript narrows it (Haxe's `A & B` refuses such a redefinition).
// An intersection with any part that is not a structure has no Haxe form.
fn map_intersection(parts: &[Ty], plan: &Plan<'_>, scope: &Scope) -> String {
    let mut members: Vec<Member> = Vec::new();
    for part in parts {
        let part_members: Vec<Member> = match part {
            Ty::Object(members) => members.clone(),
            Ty::Ref { name, package, .. } => match plan.declared.get(name) {
                Some(DeclaredType {
                    decl: TypeDecl::Record { members, .. },
                    package: owner,
                }) if Some(owner) == package.as_ref() => members.clone(),
                _ => return "Dynamic".to_string(),
            },
            _ => return "Dynamic".to_string(),
        };
        for member in part_members {
            members.retain(|existing| existing.name != member.name);
            members.push(member);
        }
    }
    members.sort_by(|a, b| a.name.cmp(&b.name));
    return structure(&members, plan, scope, " ");
}

// A callback is a Haxe function type with its parameter names. A callback with overloads or a rest
// parameter has no single Haxe function type and is `Dynamic`.
fn map_function(signatures: &[Signature], plan: &Plan<'_>, scope: &Scope) -> String {
    let [signature] = signatures else {
        return "Dynamic".to_string();
    };
    if signature.parameters.iter().any(|parameter| parameter.rest) {
        return "Dynamic".to_string();
    }
    // A generic callback cannot be expressed as a Haxe function type; its parameters are open.
    let scope = Scope {
        parameters: scope
            .parameters
            .iter()
            .filter(|name| !signature.type_parameters.contains(name))
            .cloned()
            .collect(),
    };
    let params: Vec<String> = signature
        .parameters
        .iter()
        .map(|parameter| {
            let optional = if parameter.optional { "?" } else { "" };
            format!(
                "{optional}{}:{}",
                haxe_identifier(&parameter.name),
                grouped(map_type(&parameter.ty, plan, &scope, Position::Value))
            )
        })
        .collect();
    let returns = grouped(map_type(&signature.returns, plan, &scope, Position::Return));
    return format!("({}) -> {returns}", params.join(", "));
}

// A function type nested as a parameter or return type is parenthesized, as Haxe parses it.
fn grouped(ty: String) -> String {
    if ty.starts_with('(') && ty.contains(") -> ") {
        return format!("({ty})");
    }
    return ty;
}

fn map_reference(
    name: &str,
    package: Option<&str>,
    args: &[Ty],
    plan: &Plan<'_>,
    scope: &Scope,
) -> String {
    let Some(package) = package else {
        return platform_type(name, args, plan, scope);
    };
    if let Some(decl) = plan.declared.get(name)
        && decl.package == package
    {
        let count = decl.decl.type_parameters().len();
        if count == 0 {
            return format!("{PKG}.{name}");
        }
        let mapped: Vec<String> = (0..count)
            .map(|index| {
                args.get(index).map_or("Dynamic".to_string(), |arg| {
                    map_type(arg, plan, scope, Position::Value)
                })
            })
            .collect();
        return format!("{PKG}.{name}<{}>", mapped.join(", "));
    }
    if plan.rust_types.contains(name) {
        return format!("{PKG}.{name}");
    }
    return "Dynamic".to_string();
}

// The platform and standard-library types the typed packages name, as Haxe's own JavaScript externs
// spell them. One with no Haxe extern is `Dynamic`.
fn platform_type(name: &str, args: &[Ty], plan: &Plan<'_>, scope: &Scope) -> String {
    let arg = |index: usize| {
        args.get(index).map_or("Dynamic".to_string(), |arg| {
            map_type(arg, plan, scope, Position::Value)
        })
    };
    let haxe = match name {
        "AbortSignal" => "js.html.AbortSignal",
        "AudioBuffer" => "js.html.audio.AudioBuffer",
        "AudioContext" => "js.html.audio.AudioContext",
        "Blob" => "js.html.Blob",
        "CanvasRenderingContext2D" => "js.html.CanvasRenderingContext2D",
        "Date" => "Date",
        "Element" => "js.html.Element",
        "EventTarget" => "js.html.EventTarget",
        "HTMLCanvasElement" => "js.html.CanvasElement",
        "HTMLElement" => "js.html.Element",
        "HTMLImageElement" => "js.html.ImageElement",
        "HTMLVideoElement" => "js.html.VideoElement",
        "ImageBitmap" => "js.html.ImageBitmap",
        "KeyboardEvent" => "js.html.KeyboardEvent",
        "MediaStream" => "js.html.MediaStream",
        "Navigator" => "js.html.Navigator",
        "Permissions" => "js.html.Permissions",
        "PointerEvent" => "js.html.PointerEvent",
        "SVGImageElement" => "js.html.svg.ImageElement",
        "WheelEvent" => "js.html.WheelEvent",
        "Window" => "js.html.Window",
        "ArrayBuffer" => "js.lib.ArrayBuffer",
        "DataView" => "js.lib.DataView",
        "Float32Array" => "js.lib.Float32Array",
        "Float64Array" => "js.lib.Float64Array",
        "Int16Array" => "js.lib.Int16Array",
        "Int32Array" => "js.lib.Int32Array",
        "Int8Array" => "js.lib.Int8Array",
        "Uint16Array" => "js.lib.Uint16Array",
        "Uint32Array" => "js.lib.Uint32Array",
        "Uint8Array" => "js.lib.Uint8Array",
        "Uint8ClampedArray" => "js.lib.Uint8ClampedArray",
        "Map" | "ReadonlyMap" => return format!("js.lib.Map<{}, {}>", arg(0), arg(1)),
        // Haxe's WeakMap is keyed by any object and typed by its value alone.
        "WeakMap" => return format!("js.lib.WeakMap<{}>", arg(1)),
        "Set" | "ReadonlySet" => return format!("js.lib.Set<{}>", arg(0)),
        "GlobalCompositeOperation" | "ImageSmoothingQuality" => "String",
        _ => "Dynamic",
    };
    return haxe.to_string();
}

// A record's members as a Haxe structure. A member whose name is not a Haxe identifier keeps its
// JavaScript name through `@:native`.
fn structure(members: &[Member], plan: &Plan<'_>, scope: &Scope, separator: &str) -> String {
    if members.is_empty() {
        return "{}".to_string();
    }
    let indent = if separator == "\n" { "\t" } else { "" };
    let mut fields = Vec::new();
    for member in members {
        let ty = map_type(&member.ty, plan, scope, Position::Value);
        let name = haxe_identifier(&member.name);
        let mut meta = String::new();
        if name != member.name {
            write!(meta, "@:native(\"{}\") ", escape_string(&member.name)).unwrap();
        }
        if member.optional {
            meta.push_str("@:optional ");
        }
        let keyword = if member.readonly { "final" } else { "var" };
        fields.push(format!("{indent}{meta}{keyword} {name}:{ty};"));
    }
    return if separator == "\n" {
        format!("{{\n{}\n}}", fields.join("\n"))
    } else {
        format!("{{ {} }}", fields.join(" "))
    };
}

fn generic_clause(parameters: &[String]) -> String {
    return if parameters.is_empty() {
        String::new()
    } else {
        format!("<{}>", parameters.join(", "))
    };
}

/// A TypeScript name as a Haxe field or parameter name: a Haxe keyword gains a trailing underscore,
/// as in the Rust-derived externs, and a character Haxe identifiers cannot hold becomes `_`.
pub fn haxe_identifier(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        out.insert(0, '_');
    }
    if HAXE_KEYWORDS.contains(&out.as_str()) {
        out.push('_');
    }
    return out;
}

fn is_haxe_type_name(name: &str) -> bool {
    let mut chars = name.chars();
    return chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
}

fn escape_string(value: &str) -> String {
    return value.replace('\\', "\\\\").replace('"', "\\\"");
}

fn array<'a>(json: &'a Json, key: &str) -> Result<&'a Vec<Json>, String> {
    return json
        .get(key)
        .and_then(Json::as_array)
        .ok_or_else(|| format!("missing array `{key}`"));
}

fn string(json: &Json, key: &str) -> Result<String, String> {
    return json
        .get(key)
        .and_then(Json::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("missing string `{key}`"));
}

fn boolean(json: &Json, key: &str) -> Result<bool, String> {
    return json
        .get(key)
        .and_then(Json::as_bool)
        .ok_or_else(|| format!("missing boolean `{key}`"));
}

fn strings(json: &Json, key: &str) -> Result<Vec<String>, String> {
    return array(json, key)?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("`{key}` holds a non-string"))
        })
        .collect();
}

fn parse_type_decl(json: &Json) -> Result<TypeDecl, String> {
    let name = string(json, "name")?;
    let type_parameters = strings(json, "typeParameters")?;
    return match string(json, "kind")?.as_str() {
        "alias" => Ok(TypeDecl::Alias {
            ty: parse_type(json.get("type").ok_or("alias without `type`")?)
                .map_err(|error| format!("{name}: {error}"))?,
            name,
            type_parameters,
        }),
        "record" => Ok(TypeDecl::Record {
            members: parse_members(json).map_err(|error| format!("{name}: {error}"))?,
            name,
            type_parameters,
        }),
        other => Err(format!("{name}: unknown type declaration kind `{other}`")),
    };
}

fn parse_value(json: &Json) -> Result<Value, String> {
    let name = string(json, "name")?;
    return match string(json, "kind")?.as_str() {
        "constant" => Ok(Value::Constant {
            ty: parse_type(json.get("type").ok_or("constant without `type`")?)
                .map_err(|error| format!("{name}: {error}"))?,
            name,
        }),
        "function" => Ok(Value::Function {
            signatures: parse_signatures(json).map_err(|error| format!("{name}: {error}"))?,
            name,
        }),
        other => Err(format!("{name}: unknown value kind `{other}`")),
    };
}

fn parse_signatures(json: &Json) -> Result<Vec<Signature>, String> {
    return array(json, "signatures")?
        .iter()
        .map(|signature| {
            Ok(Signature {
                parameters: array(signature, "parameters")?
                    .iter()
                    .map(|parameter| {
                        Ok(Parameter {
                            name: string(parameter, "name")?,
                            optional: boolean(parameter, "optional")?,
                            rest: boolean(parameter, "rest")?,
                            ty: parse_type(
                                parameter.get("type").ok_or("parameter without `type`")?,
                            )?,
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?,
                returns: parse_type(
                    signature
                        .get("returns")
                        .ok_or("signature without `returns`")?,
                )?,
                type_parameters: strings(signature, "typeParameters")?,
            })
        })
        .collect();
}

fn parse_members(json: &Json) -> Result<Vec<Member>, String> {
    return array(json, "members")?
        .iter()
        .map(|member| {
            Ok(Member {
                name: string(member, "name")?,
                optional: boolean(member, "optional")?,
                readonly: boolean(member, "readonly")?,
                ty: parse_type(member.get("type").ok_or("member without `type`")?)?,
            })
        })
        .collect();
}

fn parse_types(json: &Json, key: &str) -> Result<Vec<Ty>, String> {
    return array(json, key)?.iter().map(parse_type).collect();
}

pub fn parse_type(json: &Json) -> Result<Ty, String> {
    let kind = string(json, "k")?;
    return Ok(match kind.as_str() {
        "any" => Ty::Any,
        "boolean" => Ty::Boolean,
        "never" => Ty::Never,
        "null" => Ty::Null,
        "number" => Ty::Number,
        "string" => Ty::String,
        "undefined" => Ty::Undefined,
        "unknown" => Ty::Unknown,
        "void" => Ty::Void,
        "literal" => match json.get("value") {
            Some(Json::Bool(value)) => Ty::Literal(Literal::Bool(*value)),
            Some(Json::Number(value)) => Ty::Literal(Literal::Number(
                value.as_f64().ok_or("literal out of range")?,
            )),
            Some(Json::String(value)) => Ty::Literal(Literal::String(value.clone())),
            _ => return Err("literal without a value".to_string()),
        },
        "array" => {
            let element = Box::new(parse_type(
                json.get("element").ok_or("array without `element`")?,
            )?);
            if json.get("readonly") == Some(&Json::Bool(true)) {
                Ty::ReadonlyArray(element)
            } else {
                Ty::Array(element)
            }
        }
        "tuple" => Ty::Tuple(parse_types(json, "elements")?),
        "union" => Ty::Union(parse_types(json, "types")?),
        "intersection" => Ty::Intersection(parse_types(json, "types")?),
        "function" => Ty::Function(parse_signatures(json)?),
        "promise" => Ty::Promise(Box::new(parse_type(
            json.get("value").ok_or("promise without `value`")?,
        )?)),
        "record" => Ty::Record(Box::new(parse_type(
            json.get("value").ok_or("record without `value`")?,
        )?)),
        "object" => Ty::Object(parse_members(json)?),
        "parameter" => Ty::Parameter(string(json, "name")?),
        "ref" => Ty::Ref {
            name: string(json, "name")?,
            package: match json.get("package") {
                Some(Json::Null) => None,
                Some(Json::String(package)) => Some(package.clone()),
                _ => return Err("reference without `package`".to_string()),
            },
            args: parse_types(json, "args")?,
        },
        other => return Err(format!("unknown type kind `{other}`")),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(name: &str, package: &str) -> Ty {
        return Ty::Ref {
            name: name.into(),
            package: Some(package.into()),
            args: Vec::new(),
        };
    }

    fn record(name: &str, members: Vec<Member>) -> TypeDecl {
        return TypeDecl::Record {
            name: name.into(),
            type_parameters: Vec::new(),
            members,
        };
    }

    fn member(name: &str, optional: bool, ty: Ty) -> Member {
        return Member {
            name: name.into(),
            optional,
            readonly: false,
            ty,
        };
    }

    fn sample() -> TypedApi {
        return TypedApi {
            excluded: Vec::new(),
            packages: vec![Package {
                name: "@flighthq/sample-web".into(),
                types: vec![
                    record("SampleOptions", vec![member("width", true, Ty::Number)]),
                    TypeDecl::Alias {
                        name: "SampleMode".into(),
                        type_parameters: Vec::new(),
                        ty: Ty::Union(vec![
                            Ty::Literal(Literal::String("fit-width".into())),
                            Ty::Literal(Literal::String("none".into())),
                        ]),
                    },
                ],
                values: Vec::new(),
            }],
            supporting: vec![Package {
                name: "@flighthq/scene2d".into(),
                types: vec![record("Node2D", vec![member("x", false, Ty::Number)])],
                values: Vec::new(),
            }],
        };
    }

    fn names(list: &[&str]) -> BTreeSet<String> {
        return list.iter().map(|name| name.to_string()).collect();
    }

    fn with_plan<R>(api: &TypedApi, rust_types: &[&str], run: impl FnOnce(&Plan<'_>) -> R) -> R {
        let (types, none) = (names(rust_types), BTreeSet::new());
        let rust = RustNames {
            facades: &none,
            modules: &none,
            types: &types,
        };
        let plan = plan(api, &rust, &BTreeMap::new()).unwrap();
        return run(&plan);
    }

    fn mapped(ty: &Ty) -> String {
        return with_plan(&sample(), &["Matrix"], |plan| {
            map_type(ty, plan, &Scope::default(), Position::Value)
        });
    }

    mod map_type {
        use super::*;

        #[test]
        fn makes_a_nullable_union_null_and_keeps_the_present_type() {
            assert_eq!(
                mapped(&Ty::Union(vec![
                    Ty::Null,
                    reference("Matrix", "@flighthq/geometry")
                ])),
                "Null<flight._js.Matrix>"
            );
            assert_eq!(
                mapped(&Ty::Union(vec![Ty::Number, Ty::Undefined])),
                "Null<Float>"
            );
        }

        #[test]
        fn joins_distinct_shapes_as_either_type_and_literals_as_their_primitive() {
            assert_eq!(
                mapped(&Ty::Union(vec![Ty::String, Ty::Number])),
                "haxe.extern.EitherType<String, Float>"
            );
            assert_eq!(
                mapped(&Ty::Union(vec![
                    Ty::Literal(Literal::String("a".into())),
                    Ty::Literal(Literal::String("b".into()))
                ])),
                "String"
            );
        }

        #[test]
        fn types_a_callback_with_named_optional_parameters_and_a_promise() {
            let callback = Ty::Function(vec![Signature {
                parameters: vec![
                    Parameter {
                        name: "event".into(),
                        optional: false,
                        rest: false,
                        ty: Ty::String,
                    },
                    Parameter {
                        name: "default".into(),
                        optional: true,
                        rest: false,
                        ty: Ty::Number,
                    },
                ],
                returns: Ty::Promise(Box::new(Ty::Void)),
                type_parameters: Vec::new(),
            }]);
            assert_eq!(
                mapped(&callback),
                "(event:String, ?default_:Float) -> js.lib.Promise<Any>"
            );
        }

        #[test]
        fn leaves_an_overloaded_or_variadic_callback_dynamic() {
            let signature = Signature {
                parameters: vec![Parameter {
                    name: "values".into(),
                    optional: false,
                    rest: true,
                    ty: Ty::Array(Box::new(Ty::Number)),
                }],
                returns: Ty::Void,
                type_parameters: Vec::new(),
            };
            assert_eq!(mapped(&Ty::Function(vec![signature.clone()])), "Dynamic");
            assert_eq!(
                mapped(&Ty::Function(vec![signature.clone(), signature])),
                "Dynamic"
            );
        }

        #[test]
        fn references_a_typed_declaration_a_rust_type_a_platform_type_or_nothing() {
            assert_eq!(
                mapped(&reference("SampleOptions", "@flighthq/sample-web")),
                "flight._js.SampleOptions"
            );
            assert_eq!(
                mapped(&reference("Matrix", "@flighthq/geometry")),
                "flight._js.Matrix"
            );
            assert_eq!(
                mapped(&Ty::Ref {
                    name: "HTMLCanvasElement".into(),
                    package: None,
                    args: Vec::new()
                }),
                "js.html.CanvasElement"
            );
            // A type another package owns is declared from the closure, not erased.
            assert_eq!(
                mapped(&reference("Node2D", "@flighthq/scene2d")),
                "flight._js.Node2D"
            );
            // A same-named type of another package is not the typed declaration.
            assert_eq!(
                mapped(&reference("SampleOptions", "@flighthq/other")),
                "Dynamic"
            );
        }

        #[test]
        fn maps_records_tuples_and_typed_arrays() {
            assert_eq!(
                mapped(&Ty::Record(Box::new(Ty::Boolean))),
                "haxe.DynamicAccess<Bool>"
            );
            assert_eq!(
                mapped(&Ty::Tuple(vec![Ty::Number, Ty::Number])),
                "Array<Float>"
            );
            assert_eq!(
                mapped(&Ty::Ref {
                    name: "Uint8Array".into(),
                    package: None,
                    args: Vec::new()
                }),
                "js.lib.Uint8Array"
            );
        }
    }

    mod emit_type_decl {
        use super::*;

        #[test]
        fn writes_a_record_as_a_structure_with_optional_members() {
            let api = sample();
            let text = with_plan(&api, &[], |plan| {
                emit_type_decl(&api.packages[0].types[0], plan)
            });
            assert_eq!(
                text,
                "package flight._js;\n\ntypedef SampleOptions = {\n\t@:optional var width:Float;\n};\n"
            );
        }

        #[test]
        fn writes_a_named_string_union_as_an_enum_abstract() {
            let api = sample();
            let text = with_plan(&api, &[], |plan| {
                emit_type_decl(&api.packages[0].types[1], plan)
            });
            assert!(text.contains("enum abstract SampleMode(String) to String {"));
            assert!(text.contains("\tvar FitWidth = \"fit-width\";"));
            assert!(text.contains("\tvar None = \"none\";"));
        }
    }

    mod plan {
        use super::*;

        // A package type the closure names must be declared or Rust-derived; erasing it to
        // `Dynamic` would hide its members from the externs and from drift checking.
        #[test]
        fn refuses_a_package_reference_the_closure_does_not_declare() {
            let mut api = sample();
            api.packages[0].types.push(record(
                "SampleHost",
                vec![
                    member("node", false, reference("Node2D", "@flighthq/scene2d")),
                    member("effect", false, reference("Effect", "@flighthq/effects")),
                ],
            ));
            let none = BTreeSet::new();
            let rust = RustNames {
                facades: &none,
                modules: &none,
                types: &none,
            };
            let errors = plan(&api, &rust, &BTreeMap::new()).err().unwrap();
            assert_eq!(
                errors,
                vec![
                    "@flighthq/effects: type Effect is referenced but neither declared nor Rust-derived"
                        .to_string()
                ]
            );
            api.supporting.push(Package {
                name: "@flighthq/effects".into(),
                types: vec![record("Effect", vec![member("kind", false, Ty::String)])],
                values: Vec::new(),
            });
            let plan = plan(&api, &rust, &BTreeMap::new()).unwrap();
            assert_eq!(plan.declared["Effect"].package, "@flighthq/effects");
            assert_eq!(plan.declared["Node2D"].package, "@flighthq/scene2d");
        }

        // Reuse is structural: a Rust-derived declaration with other fields, or a non-record typed
        // declaration of its name, is replaced on JavaScript and its per-target facade kept.
        #[test]
        fn reuses_only_a_rust_shape_with_exactly_the_typed_fields() {
            let api = sample();
            let (types, none) = (names(&["SampleOptions", "SampleMode"]), BTreeSet::new());
            let rust = RustNames {
                facades: &none,
                modules: &none,
                types: &types,
            };
            let same = read_rust_shape(
                "abstract SampleOptions(Dynamic) {\n\tpublic var width(get, set):Float;\n}\n",
            );
            let narrower = read_rust_shape("abstract SampleOptions(Dynamic) {\n}\n");
            let shapes = BTreeMap::from([
                ("SampleOptions".to_string(), same),
                ("SampleMode".to_string(), RustShape::default()),
            ]);
            let reused = plan(&api, &rust, &shapes).unwrap();
            assert!(reused.shared.contains("SampleOptions"));
            assert_eq!(reused.refined, names(&["SampleMode"]));
            assert!(reused.withheld.contains("SampleMode"));
            let shapes = BTreeMap::from([("SampleOptions".to_string(), narrower)]);
            let refined = plan(&api, &rust, &shapes).unwrap();
            assert!(refined.refined.contains("SampleOptions"));
            assert!(refined.declared.contains_key("SampleOptions"));
        }

        #[test]
        fn reuses_a_rust_derived_type_instead_of_declaring_it_again() {
            let api = sample();
            let (types, none) = (names(&["SampleOptions"]), BTreeSet::new());
            let rust = RustNames {
                facades: &none,
                modules: &none,
                types: &types,
            };
            let plan = plan(&api, &rust, &BTreeMap::new()).unwrap();
            assert!(!plan.declared.contains_key("SampleOptions"));
            assert!(plan.shared.contains("SampleOptions"));
        }

        // A Rust enum's facade serves every target; the typed declaration of that name stays in
        // `flight._js` and the facade is left alone.
        #[test]
        fn withholds_the_facade_of_a_name_a_rust_enum_already_writes() {
            let api = sample();
            let (facades, none) = (names(&["SampleMode"]), BTreeSet::new());
            let rust = RustNames {
                facades: &facades,
                modules: &none,
                types: &none,
            };
            let plan = plan(&api, &rust, &BTreeMap::new()).unwrap();
            assert!(plan.declared.contains_key("SampleMode"));
            assert_eq!(plan.withheld, names(&["SampleMode"]));
        }

        #[test]
        fn refuses_one_type_name_from_two_packages_and_a_taken_module() {
            let mut api = sample();
            let mut second = api.packages[0].clone();
            second.name = "@flighthq/sample-dom".into();
            api.packages.push(second);
            let (modules, none) = (names(&["SampleWeb"]), BTreeSet::new());
            let rust = RustNames {
                facades: &none,
                modules: &modules,
                types: &none,
            };
            let errors = plan(&api, &rust, &BTreeMap::new()).err().unwrap();
            assert!(errors.iter().any(|error| error.contains(
                "type SampleOptions is declared by both @flighthq/sample-web and @flighthq/sample-dom"
            )));
            assert!(
                errors
                    .iter()
                    .any(|error| error.contains("module SampleWeb is already written"))
            );
        }
    }

    mod haxe_identifier {
        use super::*;

        #[test]
        fn escapes_keywords_and_characters_haxe_cannot_hold() {
            assert_eq!(haxe_identifier("callback"), "callback_");
            assert_eq!(haxe_identifier("default"), "default_");
            assert_eq!(haxe_identifier("content-type"), "content_type");
            assert_eq!(haxe_identifier("3d"), "_3d");
            assert_eq!(haxe_identifier("width"), "width");
        }
    }

    mod parse_typed_api {
        use super::*;

        #[test]
        fn refuses_a_type_kind_it_does_not_know() {
            let json: Json = serde_json::from_str(
                r#"{"excluded":[],"packages":[{"name":"@flighthq/x","types":[],"values":[{"kind":"constant","name":"c","type":{"k":"mystery"}}]}]}"#,
            )
            .unwrap();
            let error = parse_typed_api(&json).err().unwrap();
            assert!(error.contains("unknown type kind `mystery`"), "{error}");
        }
    }
}
