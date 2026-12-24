use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

// The C ABI flight-ffi actually generated, read from its build output rather than inferred from
// names: `flight_ffi.h` carries each symbol's C signature and `flight_hl.c` carries the HashLink
// primitive (`DEFINE_PRIM`) carriers. A callback crosses as a function-pointer + context pair, so
// its logical arity of one is two physical carriers on both surfaces.
#[derive(Default)]
pub struct FfiSurface {
    pub c: BTreeMap<String, FfiSignature>,
    pub hl: BTreeMap<String, FfiSignature>,
    // Symbols present on the C surface whose generic HashLink/hxcpp lowering is known to disagree
    // with the hand-lowered flight-ffi wrapper. Native backends skip them; JS/ESM never consults
    // this set because it binds the TypeScript SDK, not the C ABI.
    pub native_skips: BTreeSet<String>,
    // Functions emitted inside one generated host feature guard. The flat C/HL maps above remain
    // the complete native surface; this index lets bindgen distinguish an enabled host section
    // from the SDK crates it scans itself.
    pub host_sections: BTreeMap<String, HostSectionSurface>,
    // Every exported C function as flight-ffi described it, with the lowering of each parameter.
    pub described: BTreeMap<String, crate::c_surface::DescribedFunction>,
    // Optional field families (owner, field) flight-ffi left partial on purpose, from
    // `flight_field_accessors.tsv`: an accessor it declined for a read-only record or a taken name.
    pub omitted_field_accessors: BTreeSet<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostSectionSurface {
    pub c: BTreeMap<String, FfiSignature>,
    pub hl: BTreeMap<String, FfiSignature>,
    pub functions: BTreeMap<String, HostFunctionMetadata>,
    pub enums: BTreeMap<String, HostEnumMetadata>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostFunctionMetadata {
    pub params: Vec<HostValueMetadata>,
    pub ret: HostValueMetadata,
    pub ownership: Option<String>,
    pub ownership_type: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostValueMetadata {
    pub name: String,
    pub rust_type: String,
    pub nullable: bool,
    pub enum_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostEnumMetadata {
    pub variants: Vec<(String, i32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FfiSignature {
    pub ret: String,
    pub params: Vec<String>,
}

// The free function named by flight-ffi immediately before an owned pointer return. A vector is
// retained per producer so duplicate/contradictory ownership claims remain visible to bindgen
// enforcement instead of being silently overwritten.
pub type OwnedReturnFrees = BTreeMap<String, Vec<String>>;

// Source-derived owner and field-path metadata attached to generated accessors whose symbol stem
// alone does not name the Haxe handle that owns them. A vector is retained per getter so duplicate
// or contradictory claims fail closed in the family-specific bindgen enforcement.
pub type BindgenFields = BTreeMap<String, Vec<BindgenField>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindgenField {
    pub owner: String,
    pub property: String,
    pub source: String,
    pub rust_type: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeNodeCarrier {
    Node,
    NodeArray,
    NodePointerArray,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldAccess {
    pub get: bool,
    pub set: bool,
}

#[derive(Debug, Default)]
pub struct ExternVerification {
    pub checked: usize,
    pub mismatches: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct BackendExternCoverage {
    pub typed: usize,
    pub raw_fallback: usize,
    pub missing: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ExternCoverage {
    pub c_symbols: usize,
    pub backends: BTreeMap<String, BackendExternCoverage>,
    pub missing_unique: Vec<String>,
}

#[derive(Debug, Default)]
pub struct NodeExternVerification {
    pub checked: usize,
    pub mismatches: Vec<String>,
}

#[derive(Debug, PartialEq)]
struct NativeExtern {
    symbol: String,
    params: Vec<String>,
    ret: String,
}

fn c_param_type(param: &str) -> String {
    let param = param.trim();
    if param.contains("(*") {
        return "fn *".to_string();
    }
    // Strip the trailing `argN` name; the remainder is the type.
    let ty = match param.rfind([' ', '*']) {
        Some(i) if param[i + 1..].starts_with("arg") => &param[..=i],
        _ => param,
    };
    normalize_c_type(ty)
}

fn c_signature_to_class(signature: &FfiSignature) -> Option<FfiSignature> {
    Some(FfiSignature {
        ret: c_type_class(&signature.ret)?,
        params: signature
            .params
            .iter()
            .map(|p| c_type_class(p))
            .collect::<Option<Vec<_>>>()?,
    })
}

// hxcpp calls the C symbol from C++ source, so integer width is converted by the compiler while
// pointer/scalar class, float precision, and arity must agree exactly.
pub(crate) fn c_type_class(c_ty: &str) -> Option<String> {
    let class = match c_ty {
        "void" => "void",
        "bool" => "bool",
        "float" => "f32",
        "double" => "f64",
        "int64_t" | "uint64_t" => "i64",
        "int8_t" | "uint8_t" | "int16_t" | "uint16_t" | "int32_t" | "uint32_t" | "size_t" => "int",
        "const char *" | "char *" => "cstr",
        "float *" => "f32 *",
        "double *" => "f64 *",
        "bool *" => "bool *",
        "uint8_t *" => "u8 *",
        "uint16_t *" => "u16 *",
        "int32_t *" | "uint32_t *" => "int *",
        "void *" | "fn *" => "ptr",
        other if other.ends_with('*') => "ptr",
        _ => return None,
    };
    Some(class.to_string())
}

// Compares one emitted extern's physical carriers with the native surface of its backend.
fn check_native_extern(
    ext: &NativeExtern,
    backend: &str,
    surface: &FfiSurface,
    opaque_abstracts: &BTreeSet<String>,
) -> Result<(), String> {
    let expected = if backend == "_hl" {
        surface.hl.get(&ext.symbol).cloned()
    } else {
        surface.c.get(&ext.symbol).and_then(c_signature_to_class)
    };
    let Some(expected) = expected else {
        return Err(format!("{} has no native symbol", ext.symbol));
    };
    let actual = if backend == "_hl" {
        haxe_signature_to_hl(ext, &expected, surface)
    } else {
        haxe_signature_to_c_class(ext)
    };
    if actual.as_ref() != Some(&expected) {
        return Err(format!(
            "{} declared {actual:?} but native is {expected:?}",
            ext.symbol
        ));
    }
    if backend == "_cpp"
        && let Some(c) = surface.c.get(&ext.symbol)
    {
        for (index, (c_ty, haxe)) in c.params.iter().zip(&ext.params).enumerate() {
            if is_untyped_cpp_downgrade(c_ty, haxe, opaque_abstracts) {
                return Err(format!(
                    "{} argument {index}: C `{c_ty}` crosses hxcpp untyped as `{haxe}`",
                    ext.symbol
                ));
            }
        }
    }
    return Ok(());
}

fn collect_hx_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(dir).unwrap().filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            out.extend(collect_hx_files(&path));
        } else if path.extension().is_some_and(|ext| ext == "hx") {
            out.push(path);
        }
    }
    out
}

/// The hxcpp SDK abstracts written over an untyped `cpp.Star<cpp.Void>`, by name.
fn collect_opaque_cpp_abstracts(cpp_dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Ok(entries) = fs::read_dir(cpp_dir) else {
        return out;
    };
    for entry in entries.filter_map(|entry| entry.ok()) {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "hx") {
            continue;
        }
        for line in fs::read_to_string(&path).unwrap().lines() {
            let Some(rest) = line.strip_prefix("abstract ") else {
                continue;
            };
            if let Some((name, underlying)) = rest.split_once('(')
                && underlying.starts_with("cpp.Star<cpp.Void>)")
            {
                out.insert(name.to_string());
            }
        }
    }
    return out;
}

pub fn contains_ffi_symbol(surface: &FfiSurface, name: &str) -> bool {
    surface.c.contains_key(name)
}

fn exact_node_haxe_type(backend: &str, carrier: NativeNodeCarrier) -> String {
    let name = match carrier {
        NativeNodeCarrier::Node => "FlightNode",
        NativeNodeCarrier::NodeArray => "FlightNodeArray",
        NativeNodeCarrier::NodePointerArray => "FlightNodePointerArray",
    };
    return format!("flight.{backend}.{name}");
}

// The `flight._cpp._fn.<Module>.<name>(args)` call on one line, with its arguments.
fn get_cpp_module_call(line: &str) -> Option<(String, String, Vec<String>)> {
    let start = line.find("flight._cpp._fn.")? + "flight._cpp._fn.".len();
    let rest = &line[start..];
    let open = rest.find('(')?;
    let (module, name) = rest[..open].split_once('.')?;
    let mut depth = 0i32;
    let mut close = None;
    for (offset, c) in rest[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let args = split_top_level(&rest[open + 1..close?]);
    return Some((module.to_string(), name.to_string(), args));
}

// A field accessor is only bound when the symbol named like one also has accessor shape on BOTH
// native surfaces: `T get(handle)` and `T set(handle, T)` in flight_ffi.h, and the matching
// `DEFINE_PRIM` carriers in flight_hl.c. An SDK function may share the name with different
// parameters (`set_audio_bus_gain(mixer, bus, ramp, gain)`), and binding it as a setter would call
// it with the wrong arity; a carrier that drifted on one surface only must not bind either. Each
// direction is judged on its own. The record handle is `void *` / `_BYTES`, or a typed handle whose
// C struct and HashLink abstract carry the same name.
pub fn get_ffi_field_access(
    surface: &FfiSurface,
    getter_symbol: &str,
    setter_symbol: &str,
    rust_ty: &str,
) -> FieldAccess {
    let (Some(c_ty), Some(hl_ty)) = (rust_scalar_to_c(rust_ty), rust_scalar_to_hl(rust_ty)) else {
        return FieldAccess::default();
    };
    let c_get = surface.c.get(getter_symbol);
    let c_set = surface.c.get(setter_symbol);
    let hl_get = surface.hl.get(getter_symbol);
    let hl_set = surface.hl.get(setter_symbol);
    let get = match (c_get, hl_get) {
        (Some(c), Some(hl)) => {
            c.ret == c_ty
                && hl.ret == hl_ty
                && c.params.len() == 1
                && hl.params.len() == 1
                && is_record_handle(&c.params[0], &hl.params[0])
        }
        _ => false,
    };
    let set = match (c_set, hl_set) {
        (Some(c), Some(hl)) => {
            c.ret == c_ty
                && hl.ret == hl_ty
                && c.params.len() == 2
                && hl.params.len() == 2
                && is_record_handle(&c.params[0], &hl.params[0])
                && c.params[1] == c_ty
                && hl.params[1] == hl_ty
        }
        _ => false,
    };
    return FieldAccess { get, set };
}

/// The facade feature a host section's guard declares (`Sdl` for `FLIGHT_HOST_SDL`, `Gl` for
/// `FLIGHT_GL`): its Haxe owner is `<feature>Host` and its module `Host<feature>`. Panics for a
/// guard the table does not declare, so a new header section fails generation instead of being
/// left out of the bindings.
pub fn get_host_section_feature(guard: &str) -> &'static str {
    return HOST_SECTION_GUARDS
        .iter()
        .find(|(declared, _)| *declared == guard)
        .map(|(_, feature)| *feature)
        .unwrap_or_else(|| {
            panic!(
                "header section guard {guard} has no declared Haxe facade in HOST_SECTION_GUARDS"
            )
        });
}

// A wrapper's parameters by name, each with the type it has on hxcpp: the `#if cpp` branch of a
// per-target type, otherwise the declared type.
fn get_wrapper_cpp_params(line: &str) -> Option<BTreeMap<String, String>> {
    let start = line.find("function ")?;
    let open = line[start..].find('(')? + start;
    let close = line.rfind("):")?;
    let mut params = BTreeMap::new();
    for param in split_top_level(&line[open + 1..close]) {
        let (name, ty) = param.split_once(':')?;
        let ty = ty.trim();
        let ty = match ty.strip_prefix("#if cpp ") {
            Some(rest) => rest.split(" #else").next().unwrap_or(rest).trim(),
            None => ty,
        };
        params.insert(
            name.trim().trim_start_matches('?').to_string(),
            ty.to_string(),
        );
    }
    return Some(params);
}

// Whether a C parameter and its HashLink carrier both pass a record handle: an erased `void *`
// carried as `_BYTES`, or a typed handle `[const] FlightX *` carried as `_ABSTRACT(FlightX)`.
fn is_record_handle(c: &str, hl: &str) -> bool {
    if c == "void *" {
        return hl == "_BYTES";
    }
    let Some(name) = c
        .strip_prefix("const ")
        .unwrap_or(c)
        .strip_suffix(" *")
        .filter(|name| return name.starts_with("Flight"))
    else {
        return false;
    };
    return hl == format!("_ABSTRACT({name})");
}

// True when a native (HashLink/hxcpp) backend may bind `symbol`: it is on the C surface and not a
// reviewed native skip.
pub fn has_native_ffi_symbol(surface: &FfiSurface, symbol: &str) -> bool {
    return surface.c.contains_key(symbol) && !surface.native_skips.contains(symbol);
}

fn haxe_signature_to_c_class(ext: &NativeExtern) -> Option<FfiSignature> {
    Some(FfiSignature {
        ret: haxe_type_to_c_class(&ext.ret)?,
        params: ext
            .params
            .iter()
            .map(|p| haxe_type_to_c_class(p))
            .collect::<Option<Vec<_>>>()?,
    })
}

fn haxe_signature_to_hl(
    ext: &NativeExtern,
    expected: &FfiSignature,
    surface: &FfiSurface,
) -> Option<FfiSignature> {
    if ext.params.len() != expected.params.len() {
        return None;
    }
    Some(FfiSignature {
        ret: haxe_type_to_hl_carrier(&ext.ret, surface)?,
        params: ext
            .params
            .iter()
            .zip(&expected.params)
            .map(|(haxe, _)| haxe_type_to_hl_carrier(haxe, surface))
            .collect::<Option<Vec<_>>>()?,
    })
}

// A named SDK opaque uses an exact typed HashLink abstract when flight-ffi proves that carrier
// anywhere on the surface. Keep this name-exact and surface-wide: an arbitrary SDK opaque remains
// `_BYTES`, while a later `_BYTES` use of a proven typed family becomes a visible mismatch.
pub(crate) fn haxe_type_to_hl_carrier(ty: &str, surface: &FfiSurface) -> Option<String> {
    let ty = without_null(ty);
    if let Some(name) = ty.strip_prefix("flight._hl.")
        && let Some(carrier) = exact_hl_abstract_carrier(Some(surface), name)
    {
        return Some(format!("_ABSTRACT({carrier})"));
    }
    return haxe_type_to_hl(ty);
}

pub(crate) fn haxe_type_to_c_class(ty: &str) -> Option<String> {
    let ty = ty
        .strip_prefix("Null<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(ty);
    let class = match ty {
        "Void" => "void",
        "Bool" => "bool",
        "Single" => "f32",
        "Float" => "f64",
        "Int" => "int",
        "haxe.Int64" => "i64",
        "cpp.ConstCharStar" | "cpp.RawPointer<cpp.Char>" => "cstr",
        "cpp.RawPointer<cpp.Float32>" => "f32 *",
        "cpp.RawPointer<cpp.Float64>" => "f64 *",
        "cpp.RawPointer<Bool>" => "bool *",
        "cpp.RawPointer<cpp.UInt8>" => "u8 *",
        "cpp.RawPointer<cpp.UInt16>" => "u16 *",
        "cpp.RawPointer<cpp.Int32>" | "cpp.RawPointer<cpp.UInt32>" => "int *",
        "cpp.Star<cpp.Void>" => "ptr",
        other
            if other.starts_with("cpp.Function<")
                || other.starts_with("cpp.Star<flight._cpp.raw.types.")
                || other.starts_with("cpp.ConstStar<flight._cpp.raw.types.")
                || other.starts_with("cpp.RawConstPointer<")
                || other.starts_with("cpp.RawPointer<") =>
        {
            "ptr"
        }
        other if other.starts_with("flight._cpp.") => "ptr",
        _ => return None,
    };
    Some(class.to_string())
}

fn haxe_type_to_hl(ty: &str) -> Option<String> {
    let ty = ty
        .strip_prefix("Null<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(ty);
    if let Some(name) = ty
        .strip_prefix("hl.Abstract<\"")
        .and_then(|inner| inner.strip_suffix("\">"))
    {
        return Some(format!("_ABSTRACT({name})"));
    }
    let code = match ty {
        "Void" => "_VOID",
        "Bool" => "_BOOL",
        "Single" => "_F32",
        "Float" => "_F64",
        "Int" => "_I32",
        "haxe.Int64" => "_I64",
        "hl.Bytes" => "_BYTES",
        "hl.NativeArray<Float>" => "_ARR",
        "hl.Ref<Single>" => "_REF(_F32)",
        "hl.Ref<Float>" => "_REF(_F64)",
        "hl.Ref<Int>" => "_REF(_I32)",
        "hl.Ref<Bool>" => "_REF(_BOOL)",
        "hl.Ref<hl.UI8>" => "_REF(_I8)",
        "hl.Ref<hl.UI16>" => "_REF(_I16)",
        other if other.starts_with("flight._hl.") => "_BYTES",
        _ => return None,
    };
    Some(code.to_string())
}

// The exact HashLink abstract storage for a named SDK opaque, but only when the emitted surface
// actually uses `_ABSTRACT(Flight<Type>)`. This keeps ordinary pointer-backed SDK types on
// `hl.Bytes` while allowing typed callable values to preserve their distinct runtime identities.
pub fn exact_hl_abstract_carrier(surface: Option<&FfiSurface>, rust_type: &str) -> Option<String> {
    let name = format!("Flight{rust_type}");
    let carrier = format!("_ABSTRACT({name})");
    let found = surface?.hl.values().any(|signature| {
        signature.ret == carrier || signature.params.iter().any(|param| param == &carrier)
    });
    return found.then_some(name);
}

/// Whether flight-ffi left the `owner.field` optional accessor family partial on purpose.
pub fn has_omitted_field_accessor(surface: &FfiSurface, owner: &str, field: &str) -> bool {
    return surface
        .omitted_field_accessors
        .contains(&(owner.to_string(), field.to_string()));
}

pub fn load_ffi_surface(ffi_dir: &Path) -> FfiSurface {
    let read = |name: &str| {
        let path = ffi_dir.join(name);
        fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
    };
    let header = read("flight_ffi.h");
    let hl_shim = read("flight_hl.c");
    let mut host_sections: BTreeMap<String, HostSectionSurface> = parse_guarded_ffi_header(&header)
        .into_iter()
        .map(|(guard, c)| {
            (
                guard,
                HostSectionSurface {
                    c,
                    hl: BTreeMap::new(),
                    functions: BTreeMap::new(),
                    enums: BTreeMap::new(),
                },
            )
        })
        .collect();
    for (guard, hl) in parse_guarded_hl_primitives(&hl_shim) {
        host_sections.entry(guard).or_default().hl = hl;
    }
    let metadata_path = ffi_dir.join("flight_host_surface.tsv");
    if metadata_path.exists() {
        let metadata = fs::read_to_string(&metadata_path)
            .unwrap_or_else(|error| panic!("could not read {}: {error}", metadata_path.display()));
        for (guard, section) in parse_host_surface_metadata(&metadata)
            .unwrap_or_else(|error| panic!("{}: {error}", metadata_path.display()))
        {
            let target = host_sections.entry(guard).or_default();
            target.functions = section.functions;
            target.enums = section.enums;
        }
    }
    FfiSurface {
        c: parse_ffi_header(&header),
        hl: parse_hl_primitives(&hl_shim),
        native_skips: BTreeSet::new(),
        host_sections,
        described: crate::c_surface::parse_c_surface(&read(crate::c_surface::C_SURFACE_FILE))
            .unwrap_or_else(|error| panic!("{}: {error}", crate::c_surface::C_SURFACE_FILE)),
        omitted_field_accessors: parse_omitted_field_accessors(&read(FIELD_ACCESSORS_FILE))
            .unwrap_or_else(|error| panic!("{FIELD_ACCESSORS_FILE}: {error}")),
    }
}

pub const FIELD_ACCESSORS_FILE: &str = "flight_field_accessors.tsv";

pub fn parse_host_surface_metadata(
    text: &str,
) -> Result<BTreeMap<String, HostSectionSurface>, String> {
    let mut sections: BTreeMap<String, HostSectionSurface> = BTreeMap::new();
    let mut lines = text.lines();
    if lines.next() != Some("flight-host-surface\t1") {
        return Err("expected flight-host-surface version 1 header".to_string());
    }
    for (line_index, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let line_number = line_index + 2;
        match fields.as_slice() {
            [
                "function",
                guard,
                symbol,
                rust_type,
                nullable,
                ownership,
                ownership_type,
                enum_name,
            ] => {
                let section = sections.entry((*guard).to_string()).or_default();
                let function = HostFunctionMetadata {
                    ret: HostValueMetadata {
                        rust_type: (*rust_type).to_string(),
                        nullable: parse_metadata_bool(nullable, line_number)?,
                        enum_name: nonempty(enum_name),
                        ..HostValueMetadata::default()
                    },
                    ownership: nonempty(ownership),
                    ownership_type: nonempty(ownership_type),
                    ..HostFunctionMetadata::default()
                };
                if section
                    .functions
                    .insert((*symbol).to_string(), function)
                    .is_some()
                {
                    return Err(format!("line {line_number}: duplicate function {symbol}"));
                }
            }
            [
                "param",
                guard,
                symbol,
                index,
                name,
                rust_type,
                nullable,
                enum_name,
            ] => {
                let index = index
                    .parse::<usize>()
                    .map_err(|_| format!("line {line_number}: invalid parameter index {index}"))?;
                let Some(function) = sections
                    .get_mut(*guard)
                    .and_then(|section| section.functions.get_mut(*symbol))
                else {
                    return Err(format!(
                        "line {line_number}: parameter for unknown function {symbol}"
                    ));
                };
                if index != function.params.len() {
                    return Err(format!(
                        "line {line_number}: parameter {index} for {symbol} is out of order"
                    ));
                }
                function.params.push(HostValueMetadata {
                    name: (*name).to_string(),
                    rust_type: (*rust_type).to_string(),
                    nullable: parse_metadata_bool(nullable, line_number)?,
                    enum_name: nonempty(enum_name),
                });
            }
            ["enum", guard, name, variant, value] => {
                let value = value
                    .parse::<i32>()
                    .map_err(|_| format!("line {line_number}: invalid enum value {value}"))?;
                sections
                    .entry((*guard).to_string())
                    .or_default()
                    .enums
                    .entry((*name).to_string())
                    .or_default()
                    .variants
                    .push(((*variant).to_string(), value));
            }
            _ => {
                return Err(format!("line {line_number}: malformed host-surface record"));
            }
        }
    }
    return Ok(sections);
}

/// The (owner, field) optional field families with an accessor flight-ffi declined on purpose.
pub fn parse_omitted_field_accessors(text: &str) -> Result<BTreeSet<(String, String)>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("flight-field-accessors\t1") {
        return Err("missing `flight-field-accessors\t1` header".to_string());
    }
    let mut omitted = BTreeSet::new();
    for line in lines {
        match line.split('\t').collect::<Vec<_>>().as_slice() {
            [
                "omitted",
                owner,
                field,
                _symbol,
                "read-only-record" | "name-taken",
            ] => {
                omitted.insert((owner.to_string(), field.to_string()));
            }
            _ => return Err(format!("malformed field accessor row {line}")),
        }
    }
    return Ok(omitted);
}

fn parse_metadata_bool(value: &str, line_number: usize) -> Result<bool, String> {
    return match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("line {line_number}: invalid boolean {value}")),
    };
}

fn nonempty(value: &str) -> Option<String> {
    return (!value.is_empty()).then(|| value.to_string());
}

pub fn native_node_carrier(c_ty: &str) -> Option<NativeNodeCarrier> {
    return match c_ty {
        "FlightNode *" | "const FlightNode *" => Some(NativeNodeCarrier::Node),
        "FlightNodeArray *" | "const FlightNodeArray *" => Some(NativeNodeCarrier::NodeArray),
        "const FlightNode * const *" => Some(NativeNodeCarrier::NodePointerArray),
        _ => None,
    };
}

pub(crate) fn normalize_c_type(ty: &str) -> String {
    let collapsed = ty.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .replace(" *", "*")
        .replace('*', " *")
        .trim()
        .to_string()
}

fn parse_ffi_declaration(line: &str) -> Option<(String, FfiSignature)> {
    let line = strip_c_comments(line);
    let body = line.trim().strip_suffix(");")?;
    let name_start = body.find("flight_")?;
    let open = body[name_start..].find('(')? + name_start;
    let ret = normalize_c_type(&body[..name_start]);
    if ret.is_empty() || ret.contains('(') {
        return None;
    }
    let name = body[name_start..open].to_string();
    let params = split_top_level(&body[open + 1..])
        .into_iter()
        .map(|param| c_param_type(&param))
        .collect();
    Some((name, FfiSignature { ret, params }))
}

// Retain callback prototypes separately from the "fn *" carrier used by policy checks.
// Each key is the physical C slot, including any earlier context or release arguments.
pub type CallbackSignatures = BTreeMap<(String, usize), FfiSignature>;

pub fn callback_signatures(header: &str) -> CallbackSignatures {
    let mut signatures = CallbackSignatures::new();
    for line in header.lines().filter(|line| line.contains("(*")) {
        let Some((name, signature)) = parse_ffi_declaration(line) else {
            continue;
        };
        let clean = strip_c_comments(line);
        let params = clean
            .split_once('(')
            .unwrap()
            .1
            .trim()
            .strip_suffix(");")
            .unwrap();
        for (i, param) in split_top_level(params).iter().enumerate() {
            if signature.params[i] != "fn *" {
                continue;
            }
            let (ret, tail) = param.split_once("(*").unwrap();
            assert!(
                tail.contains(")("),
                "{name} argument {i}: unknown callback {param}"
            );
            let args = tail.split_once(")(").unwrap().1.strip_suffix(')').unwrap();
            let signature = FfiSignature {
                ret: normalize_c_type(ret),
                params: split_top_level(args)
                    .iter()
                    .map(|ty| normalize_c_type(ty))
                    .collect(),
            };
            signatures.insert((name.clone(), i), signature);
        }
    }
    return signatures;
}

pub fn parse_ffi_header(text: &str) -> BTreeMap<String, FfiSignature> {
    return text.lines().filter_map(parse_ffi_declaration).collect();
}

pub fn parse_owned_return_frees(text: &str) -> OwnedReturnFrees {
    let mut out = BTreeMap::new();
    let mut pending = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(free) = line
            .strip_prefix("/* Caller owns the return value; call ")
            .and_then(|rest| rest.strip_suffix(" when done. */"))
        {
            pending = Some(free.to_string());
            continue;
        }
        let Some(free) = pending.as_ref() else {
            continue;
        };
        if line.starts_with("/*") || line.is_empty() {
            continue;
        }
        if let Some((symbol, _)) = parse_ffi_declaration(line) {
            out.entry(symbol)
                .or_insert_with(Vec::new)
                .push(free.clone());
        }
        pending = None;
    }
    out
}

pub fn load_owned_return_frees(ffi_dir: &Path) -> OwnedReturnFrees {
    let path = ffi_dir.join("flight_ffi.h");
    let header = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
    parse_owned_return_frees(&header)
}

pub fn parse_bindgen_fields(text: &str) -> BindgenFields {
    let mut out = BTreeMap::new();
    let mut pending = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(metadata) = line
            .strip_prefix("/* flight-ffi bindgen-field|")
            .and_then(|rest| rest.strip_suffix(" */"))
        {
            let fields: Vec<&str> = metadata.split('|').collect();
            if let [owner, property, source, rust_type] = fields.as_slice() {
                pending = Some(BindgenField {
                    owner: (*owner).to_string(),
                    property: (*property).to_string(),
                    source: (*source).to_string(),
                    rust_type: (*rust_type).to_string(),
                });
            } else {
                pending = None;
            }
            continue;
        }
        let Some(metadata) = pending.as_ref() else {
            continue;
        };
        if line.starts_with("/*") || line.is_empty() {
            continue;
        }
        if let Some((symbol, _)) = parse_ffi_declaration(line) {
            out.entry(symbol)
                .or_insert_with(Vec::new)
                .push(metadata.clone());
        }
        pending = None;
    }
    out
}

pub fn load_bindgen_fields(ffi_dir: &Path) -> BindgenFields {
    let path = ffi_dir.join("flight_ffi.h");
    let header = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
    parse_bindgen_fields(&header)
}

fn parse_haxe_function_signature(line: &str) -> Option<(Vec<String>, String)> {
    let start = line.find("function ")?;
    let open = line[start..].find('(')? + start;
    let close = line.rfind("):")?;
    let ret = line[close + 2..]
        .trim()
        .trim_end_matches(';')
        .trim()
        .to_string();
    let params = split_top_level(&line[open + 1..close])
        .into_iter()
        .map(|param| {
            param
                .split_once(':')
                .map(|(_, ty)| ty.trim().to_string())
                .unwrap_or_default()
        })
        .collect();
    Some((params, ret))
}

fn parse_hl_primitive(line: &str) -> Option<(String, FfiSignature)> {
    let body = line
        .trim()
        .strip_prefix("DEFINE_PRIM(")?
        .strip_suffix(");")?;
    let mut parts = body.splitn(3, ',').map(str::trim);
    let (ret, name, args) = (parts.next()?, parts.next()?, parts.next()?);
    let params = if args == "_NO_ARG" {
        Vec::new()
    } else {
        args.split_whitespace().map(str::to_string).collect()
    };
    Some((
        name.to_string(),
        FfiSignature {
            ret: ret.to_string(),
            params,
        },
    ))
}

pub fn parse_hl_primitives(text: &str) -> BTreeMap<String, FfiSignature> {
    return text.lines().filter_map(parse_hl_primitive).collect();
}

fn guarded_declarations(
    text: &str,
    parse: fn(&str) -> Option<(String, FfiSignature)>,
) -> BTreeMap<String, BTreeMap<String, FfiSignature>> {
    let mut out: BTreeMap<String, BTreeMap<String, FfiSignature>> = BTreeMap::new();
    let mut guards: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(guard) = trimmed.strip_prefix("#ifdef ") {
            let guard = guard.trim();
            if guard.starts_with("FLIGHT_") {
                get_host_section_feature(guard);
            }
            guards.push(guard.to_string());
            continue;
        }
        // An include guard or a record guard (`#ifndef`) and a computed condition (`#if`) open no
        // host section.
        if trimmed.starts_with("#ifndef ") || trimmed.starts_with("#if ") {
            guards.push(String::new());
            continue;
        }
        if trimmed.starts_with("#endif") {
            guards.pop();
            continue;
        }
        let Some(guard) = guards.iter().rev().find(|guard| {
            HOST_SECTION_GUARDS
                .iter()
                .any(|(declared, _)| declared == guard)
        }) else {
            continue;
        };
        if let Some((name, signature)) = parse(line) {
            out.entry(guard.clone())
                .or_default()
                .insert(name, signature);
        }
    }
    return out;
}

pub fn parse_guarded_ffi_header(text: &str) -> BTreeMap<String, BTreeMap<String, FfiSignature>> {
    return guarded_declarations(text, parse_ffi_declaration);
}

pub fn parse_guarded_hl_primitives(text: &str) -> BTreeMap<String, BTreeMap<String, FfiSignature>> {
    return guarded_declarations(text, parse_hl_primitive);
}

// Reads `@:hlNative("flight", "sym")` / `@:native("sym")` declarations and the Haxe function
// signature that follows on the same or next line.
fn parse_native_externs(content: &str, backend: &str) -> Vec<NativeExtern> {
    let lines: Vec<&str> = content.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let symbol = if backend == "_hl" {
            line.trim()
                .strip_prefix("@:hlNative(\"flight\", \"")
                .and_then(|rest| rest.split('"').next())
        } else {
            line.trim()
                .strip_prefix("@:native(\"")
                .and_then(|rest| rest.split('"').next())
                .filter(|symbol| symbol.starts_with("flight_"))
        };
        let Some(symbol) = symbol else {
            continue;
        };
        let declaration = if line.contains("function ") {
            *line
        } else {
            lines.get(i + 1).copied().unwrap_or("")
        };
        if let Some((params, ret)) = parse_haxe_function_signature(declaration) {
            out.push(NativeExtern {
                symbol: symbol.to_string(),
                params,
                ret,
            });
        }
    }
    out
}

// The native symbols one generated Haxe file declares for `backend` (`_hl` or `_cpp`), in file order.
pub fn parse_native_extern_symbols(content: &str, backend: &str) -> Vec<String> {
    return parse_native_externs(content, backend)
        .into_iter()
        .map(|ext| ext.symbol)
        .collect();
}

fn rust_scalar_to_c(rust_ty: &str) -> Option<&'static str> {
    Some(match rust_ty {
        "f32" => "float",
        "f64" => "double",
        "bool" => "bool",
        "i8" => "int8_t",
        "i16" => "int16_t",
        "i32" => "int32_t",
        "i64" => "int64_t",
        "u8" => "uint8_t",
        "u16" => "uint16_t",
        "u32" => "uint32_t",
        "u64" => "uint64_t",
        "usize" => "size_t",
        _ => return None,
    })
}

fn rust_scalar_to_hl(rust_ty: &str) -> Option<&'static str> {
    return Some(match rust_ty {
        "f32" => "_F32",
        "f64" => "_F64",
        "bool" => "_BOOL",
        "i8" | "i16" | "i32" | "u8" | "u16" | "u32" | "usize" => "_I32",
        "i64" | "u64" => "_I64",
        _ => return None,
    });
}

pub fn signature_has_native_node(signature: &FfiSignature) -> bool {
    return native_node_carrier(&signature.ret).is_some()
        || signature
            .params
            .iter()
            .any(|param| native_node_carrier(param).is_some());
}

/// Maps each physical HashLink parameter back to its C parameter when possible. Above six
/// floating-point lanes, flight-ffi replaces every C float/double parameter with one `_ARR` at the
/// first float's position while retaining each non-float parameter in order. The array therefore
/// has no single C position, but node handles and other non-float carriers still do.
pub fn hl_param_c_positions(c: &FfiSignature, hl: &FfiSignature) -> Option<Vec<Option<usize>>> {
    if c.params.len() == hl.params.len() {
        return Some((0..c.params.len()).map(Some).collect());
    }
    if hl
        .params
        .iter()
        .filter(|code| code.as_str() == "_ARR")
        .count()
        != 1
    {
        return None;
    }
    let mut packed = false;
    let mut positions = Vec::new();
    for (index, c_ty) in c.params.iter().enumerate() {
        if matches!(c_ty.as_str(), "float" | "double") {
            if !packed {
                positions.push(None);
                packed = true;
            }
        } else {
            positions.push(Some(index));
        }
    }
    if positions.len() != hl.params.len() {
        return None;
    }
    for (code, position) in hl.params.iter().zip(&positions) {
        if (code == "_ARR") != position.is_none() {
            return None;
        }
    }
    Some(positions)
}

/// Whether an hxcpp carrier drops the type of a typed C pointer. hxcpp emits a direct C++ call, and
/// C++ converts no `void *` to a typed pointer implicitly, so such an extern type-checks in Haxe and
/// then fails to compile. Only a true `void *` (or `const void *`) may cross untyped; a callback must
/// cross as a typed `cpp.Function`.
pub(crate) fn is_untyped_cpp_downgrade(
    c_ty: &str,
    haxe: &str,
    opaque_abstracts: &BTreeSet<String>,
) -> bool {
    let haxe = without_null(haxe.trim());
    // A callback crosses as a `cpp.Function` or an SDK abstract over one; an opaque abstract is untyped.
    if c_ty == "fn *" {
        if haxe.starts_with("cpp.Function<") {
            return false;
        }
        return haxe
            .strip_prefix("flight._cpp.")
            .is_none_or(|name| opaque_abstracts.contains(name));
    }
    // An owned `char *` is not a `const char *`; C++ will not drop the qualifier.
    if c_ty == "char *" {
        return haxe == "cpp.ConstCharStar";
    }
    if !c_ty.ends_with('*') || matches!(c_ty, "void *" | "const void *") {
        return false;
    }
    if matches!(
        haxe,
        "cpp.Star<cpp.Void>" | "cpp.RawPointer<cpp.Void>" | "Dynamic"
    ) {
        return true;
    }
    // An opaque SDK abstract is an untyped handle in C++, so it cannot carry a typed record pointer.
    return native_node_carrier(c_ty).is_none()
        && haxe
            .strip_prefix("flight._cpp.")
            .is_some_and(|name| opaque_abstracts.contains(name));
}

pub(crate) fn split_top_level(list: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for c in list.chars() {
        match c {
            '(' | '<' => depth += 1,
            '>' if current.ends_with('-') => {}
            ')' | '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(std::mem::take(&mut current));
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    if !current.trim().is_empty() {
        parts.push(current);
    }
    parts
        .into_iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty() && p != "void")
        .collect()
}

// Checks every native extern bindgen wrote against the surface it binds: HashLink externs must
// carry exactly the `DEFINE_PRIM` codes, hxcpp externs must match each C parameter's carrier
// class and arity, and no native symbol may be declared by more than one `_fn` module.
// Ownership notes ride inline as `/* ... */` after a parameter; they are not part of the type.
fn strip_c_comments(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = match rest[start..].find("*/") {
            Some(end) => &rest[start + end + 2..],
            None => "",
        };
    }
    out.push_str(rest);
    return out;
}

pub fn symbol_has_native_node(surface: &FfiSurface, symbol: &str) -> bool {
    return surface.c.get(symbol).is_some_and(signature_has_native_node);
}

/// Checks, over the generated text, that every Haxe wrapper (a `flight.<Module>` facade or a record
/// method) that passes one of its own parameters to an hxcpp module extern at a typed pointer position
/// declares that parameter with exactly the extern's carrier on hxcpp. A `Dynamic` or untyped parameter
/// there type-checks in Haxe and fails only in the C++ compiler. Returns the number of typed
/// positions checked and every disagreement.
pub fn verify_facade_cpp_carriers(out_dir: &Path) -> (usize, Vec<String>) {
    let flight = out_dir.join("flight");
    let module_dir = flight.join("_cpp").join("_fn");
    let mut externs: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    if module_dir.is_dir() {
        for path in collect_hx_files(&module_dir) {
            let module = path.file_stem().unwrap().to_string_lossy().to_string();
            // A host module wraps a private extern in a class of the module's name, whose inline
            // functions convert their own arguments; a caller reaches that wrapper, so its signature
            // stands for the name.
            let mut wrappers = BTreeMap::new();
            for line in fs::read_to_string(&path).unwrap().lines() {
                let trimmed = line.trim();
                let (rest, wrapper) = match trimmed.strip_prefix("public static inline function ") {
                    Some(rest) => (rest, true),
                    None => match trimmed.strip_prefix("public static function ") {
                        Some(rest) => (rest, false),
                        None => continue,
                    },
                };
                let name = rest.split('(').next().unwrap_or_default().to_string();
                // A wrapper's body follows its signature on the same line.
                let signature = line.split(" return ").next().unwrap_or(line);
                let signature = signature.split(" {").next().unwrap_or(signature);
                if let Some((params, _)) = parse_haxe_function_signature(signature) {
                    if wrapper {
                        wrappers.insert((module.clone(), name), params);
                    } else {
                        externs.insert((module.clone(), name), params);
                    }
                }
            }
            externs.extend(wrappers);
        }
    }
    let skipped = ["_hl", "_js", "esm"].map(|dir| flight.join(dir));
    let mut checked = 0;
    let mut mismatches = Vec::new();
    if !flight.is_dir() {
        return (checked, mismatches);
    }
    for path in collect_hx_files(&flight) {
        if path.starts_with(&module_dir)
            || path.starts_with(flight.join("_cpp").join("raw"))
            || skipped.iter().any(|dir| path.starts_with(dir))
        {
            continue;
        }
        let relative = path.strip_prefix(out_dir).unwrap().display().to_string();
        let content = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            if !line.contains("function ") || !line.trim_end().ends_with('{') {
                continue;
            }
            let Some(params) = get_wrapper_cpp_params(line) else {
                continue;
            };
            for body in lines
                .iter()
                .skip(index + 1)
                .take_while(|body| !body.contains("function "))
            {
                let Some((module, name, args)) = get_cpp_module_call(body) else {
                    continue;
                };
                let Some(extern_params) = externs.get(&(module.clone(), name.clone())) else {
                    continue;
                };
                for (arg, carrier) in args.iter().zip(extern_params) {
                    if !crate::haxe_cpp::is_typed_cpp_pointer(carrier) {
                        continue;
                    }
                    let Some(declared) = params.get(arg.as_str()) else {
                        continue;
                    };
                    checked += 1;
                    if declared != carrier {
                        mismatches.push(format!(
                            "{relative}: passes `{arg}` declared `{declared}` on hxcpp to {module}.{name}, which takes `{carrier}`"
                        ));
                    }
                }
            }
        }
    }
    return (checked, mismatches);
}

pub fn verify_generated_externs(out_dir: &Path, surface: &FfiSurface) -> ExternVerification {
    let mut report = ExternVerification::default();
    let opaque_abstracts = collect_opaque_cpp_abstracts(&out_dir.join("flight").join("_cpp"));
    let mut module_symbols: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for backend in ["_hl", "_cpp"] {
        let dir = out_dir.join("flight").join(backend);
        if !dir.is_dir() {
            continue;
        }
        for path in collect_hx_files(&dir) {
            let relative = path
                .strip_prefix(out_dir)
                .unwrap()
                .display()
                .to_string()
                .replace('\\', "/");
            let in_module = relative.contains("/_fn/");
            let content = fs::read_to_string(&path).unwrap();
            for ext in parse_native_externs(&content, backend) {
                report.checked += 1;
                if in_module {
                    module_symbols
                        .entry(format!("{backend}:{}", ext.symbol))
                        .or_default()
                        .push(relative.clone());
                }
                if let Err(reason) = check_native_extern(&ext, backend, surface, &opaque_abstracts)
                {
                    report.mismatches.push(format!("{relative}: {reason}"));
                }
            }
        }
    }
    for (symbol, files) in module_symbols {
        if files.len() > 1 {
            report.mismatches.push(format!(
                "{symbol} declared by {} modules: {files:?}",
                files.len()
            ));
        }
    }
    return report;
}

/// Audits the whole generated C header by unique symbol, counting typed externs and raw fallback
/// externs separately for each emitted backend. A symbol missing from both backends appears once in
/// `missing_unique`, not once per backend.
pub fn whole_header_extern_coverage(out_dir: &Path, surface: &FfiSurface) -> ExternCoverage {
    let c_symbols: BTreeSet<&str> = surface.c.keys().map(String::as_str).collect();
    let mut coverage = ExternCoverage {
        c_symbols: c_symbols.len(),
        ..ExternCoverage::default()
    };
    let mut missing_unique = BTreeSet::new();
    for backend in ["_hl", "_cpp"] {
        let backend_dir = out_dir.join("flight").join(backend);
        if !backend_dir.is_dir() {
            continue;
        }
        let raw_dir = backend_dir.join("raw");
        let mut typed = BTreeSet::new();
        let mut raw = BTreeSet::new();
        for path in collect_hx_files(&backend_dir) {
            let symbols = parse_native_externs(&fs::read_to_string(&path).unwrap(), backend)
                .into_iter()
                .map(|ext| ext.symbol)
                .filter(|symbol| surface.c.contains_key(symbol));
            if path.starts_with(&raw_dir) {
                raw.extend(symbols);
            } else {
                typed.extend(symbols);
            }
        }
        let raw_only: BTreeSet<&str> = raw
            .iter()
            .map(String::as_str)
            .filter(|symbol| !typed.contains(*symbol))
            .collect();
        let missing: Vec<String> = c_symbols
            .iter()
            .copied()
            .filter(|symbol| !typed.contains(*symbol) && !raw.contains(*symbol))
            .map(str::to_string)
            .collect();
        missing_unique.extend(missing.iter().cloned());
        coverage.backends.insert(
            backend.to_string(),
            BackendExternCoverage {
                typed: typed.len(),
                raw_fallback: raw_only.len(),
                missing,
            },
        );
    }
    coverage.missing_unique = missing_unique.into_iter().collect();
    coverage
}

pub fn verify_generated_node_externs(
    out_dir: &Path,
    surface: &FfiSurface,
) -> NodeExternVerification {
    let mut result = NodeExternVerification::default();
    for backend in ["_hl", "_cpp"] {
        let backend_dir = out_dir.join("flight").join(backend);
        if !backend_dir.exists() {
            continue;
        }
        for path in collect_hx_files(&backend_dir) {
            let content = fs::read_to_string(&path).unwrap();
            for ext in parse_native_externs(&content, backend) {
                let Some(signature) = surface.c.get(&ext.symbol) else {
                    continue;
                };
                if !signature_has_native_node(signature) {
                    continue;
                }
                result.checked += 1;
                let positions: Vec<Option<usize>> = if backend == "_hl" {
                    let Some(hl) = surface.hl.get(&ext.symbol) else {
                        result.mismatches.push(format!(
                            "{} in {} has no HashLink primitive",
                            ext.symbol,
                            path.display()
                        ));
                        continue;
                    };
                    let Some(positions) = hl_param_c_positions(signature, hl) else {
                        result.mismatches.push(format!(
                            "{} in {} cannot align {} HashLink carriers with {} C parameters",
                            ext.symbol,
                            path.display(),
                            ext.params.len(),
                            signature.params.len()
                        ));
                        continue;
                    };
                    positions
                } else {
                    (0..signature.params.len()).map(Some).collect()
                };
                if ext.params.len() != positions.len() {
                    result.mismatches.push(format!(
                        "{} in {} cannot type-check node carriers across arity {} != {}",
                        ext.symbol,
                        path.display(),
                        ext.params.len(),
                        positions.len()
                    ));
                    continue;
                }
                if let Some(carrier) = native_node_carrier(&signature.ret) {
                    let expected = exact_node_haxe_type(backend, carrier);
                    if without_null(&ext.ret) != expected {
                        result.mismatches.push(format!(
                            "{} return in {} uses {} instead of {}",
                            ext.symbol,
                            path.display(),
                            ext.ret,
                            expected
                        ));
                    }
                }
                for (index, c_index) in positions.iter().enumerate() {
                    let Some(c_index) = c_index else {
                        continue;
                    };
                    let c_ty = &signature.params[*c_index];
                    let Some(carrier) = native_node_carrier(c_ty) else {
                        continue;
                    };
                    let expected = exact_node_haxe_type(backend, carrier);
                    if without_null(&ext.params[index]) != expected {
                        result.mismatches.push(format!(
                            "{} parameter {} in {} uses {} instead of {}",
                            ext.symbol,
                            index,
                            path.display(),
                            ext.params[index],
                            expected
                        ));
                    }
                }
            }
        }
    }
    return result;
}

fn without_null(ty: &str) -> &str {
    return ty
        .strip_prefix("Null<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(ty);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_hashlink_native_abstract_carriers() {
        assert_eq!(
            haxe_type_to_hl("hl.Abstract<\"FlightBuiltinGlQuadMaterialRenderer\">"),
            Some("_ABSTRACT(FlightBuiltinGlQuadMaterialRenderer)".to_string())
        );
    }

    #[test]
    fn associates_owned_return_comments_with_the_next_declaration() {
        let header = "/* Caller owns the return value; call flight_free_value when done. */\n\
            void * flight_get_options_value(void * arg0);\n\
            void flight_free_value(void * arg0);\n";
        assert_eq!(
            parse_owned_return_frees(header),
            BTreeMap::from([(
                "flight_get_options_value".to_string(),
                vec!["flight_free_value".to_string()]
            )])
        );
    }

    #[test]
    fn associates_bindgen_field_metadata_with_the_next_declaration() {
        let header = "/* Reads rect.x through the handle's read lock. */\n\
            /* flight-ffi bindgen-field|ClipRegion|rect_x|ClipRegion.rect.x|f64 */\n\
            double flight_get_clip_region_rect_x(void * arg0);\n\
            double flight_set_clip_region_rect_x(void * arg0, double arg1);\n";
        assert_eq!(
            parse_bindgen_fields(header),
            BTreeMap::from([(
                "flight_get_clip_region_rect_x".to_string(),
                vec![BindgenField {
                    owner: "ClipRegion".to_string(),
                    property: "rect_x".to_string(),
                    source: "ClipRegion.rect.x".to_string(),
                    rust_type: "f64".to_string(),
                }]
            )])
        );
    }
}

/// Every guarded section the generated header can open, each with the feature its Haxe facade is
/// named after. The SDL host's GL entry points live in `FLIGHT_GL`, which the header defines
/// whenever `FLIGHT_HOST_SDL` is set; the native loop and caller WGPU sections are likewise not
/// `FLIGHT_HOST_*` guards, so none of these can be derived from a guard prefix.
pub const HOST_SECTION_GUARDS: &[(&str, &str)] = &[
    ("FLIGHT_CALLER_WGPU", "CallerWgpu"),
    ("FLIGHT_GL", "Gl"),
    ("FLIGHT_HOST_AUDIO_CODECS", "AudioCodecs"),
    ("FLIGHT_HOST_AUDIOTOOLBOX", "AudioToolbox"),
    ("FLIGHT_HOST_CANVAS", "Canvas"),
    ("FLIGHT_HOST_CANVAS_GL", "CanvasGl"),
    ("FLIGHT_HOST_CANVAS_WGPU", "CanvasWgpu"),
    ("FLIGHT_HOST_GSTREAMER", "Gstreamer"),
    ("FLIGHT_HOST_HEADLESS", "Headless"),
    ("FLIGHT_HOST_IMAGE_CODECS", "ImageCodecs"),
    ("FLIGHT_HOST_IMAGE_WGPU", "ImageWgpu"),
    ("FLIGHT_HOST_IPC_UNIX", "IpcUnix"),
    ("FLIGHT_HOST_MEDIA_FOUNDATION", "MediaFoundation"),
    ("FLIGHT_HOST_MEDIACODEC", "MediaCodec"),
    ("FLIGHT_HOST_NET", "Net"),
    ("FLIGHT_HOST_OPENAL", "Openal"),
    ("FLIGHT_HOST_PLATFORM_NATIVE", "PlatformNative"),
    ("FLIGHT_HOST_SDL", "Sdl"),
    ("FLIGHT_HOST_SDL_SERVICES", "SdlServices"),
    ("FLIGHT_HOST_SHELL", "Shell"),
    ("FLIGHT_HOST_TEXT", "Text"),
    ("FLIGHT_HOST_VIDEO_GL", "VideoGl"),
    ("FLIGHT_HOST_VIDEO_WGPU", "VideoWgpu"),
    ("FLIGHT_HOST_VIDEOTOOLBOX", "VideoToolbox"),
    ("FLIGHT_HOST_WINIT", "Winit"),
    ("FLIGHT_NATIVE_LOOP", "NativeLoop"),
];
