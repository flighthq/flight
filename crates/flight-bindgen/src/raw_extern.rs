use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::ffi_surface::{
    CallbackSignatures, FfiSignature, FfiSurface, NativeNodeCarrier, hl_param_c_positions,
    native_node_carrier, parse_native_extern_symbols,
};

// Raw externs complete native coverage. The typed HashLink/hxcpp externs are derived from
// bindgen's own parse of the Rust crates, so every C function flight-ffi generates that bindgen
// does not model (field accessors, frees, mono instantiations, vec handles, host sections) would
// otherwise have no Haxe extern at all. This pass runs after typed generation and declares each
// remaining symbol once, straight from the native surface it binds: HashLink from its
// `DEFINE_PRIM` carriers in `flight_hl.c`, hxcpp from its prototype in `flight_ffi.h`. A symbol
// that has a typed extern is never declared again, and a symbol that cannot be mapped must be
// listed in `RAW_EXTERN_EXCLUSIONS`; anything else is a residual that refuses generation.

/// The Haxe package, below `flight.<backend>`, that holds the raw externs.
pub const RAW_EXTERN_PACKAGE: &str = "raw";

/// The most externs one generated raw class holds before its letter group is split.
pub const RAW_EXTERN_CLASS_LIMIT: usize = 1500;

/// A C function that has no extern on `backend` (`_hl`, `_cpp`, or `*` for both) on purpose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawExternExclusion {
    pub backend: &'static str,
    pub symbol: &'static str,
    pub reason: &'static str,
}

/// Reviewed C functions that neither a typed nor a raw extern binds. A symbol whose carriers do not
/// map must be listed here with its reason, or generation is refused.
pub const RAW_EXTERN_EXCLUSIONS: &[RawExternExclusion] = &[];

#[derive(Clone, Debug, PartialEq)]
pub struct RawExtern {
    pub symbol: String,
    pub name: String,
    pub params: Vec<String>,
    pub ret: String,
}

/// What the raw pass did for one backend: the C function count, the symbols typed externs already
/// declared, the raw externs it planned, the reviewed exclusions it honored, and every error that
/// must refuse generation (residual symbols, stale exclusions, name collisions).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawExternPlan {
    pub c_functions: usize,
    pub typed: usize,
    pub externs: Vec<RawExtern>,
    pub excluded: Vec<(String, String)>,
    pub errors: Vec<String>,
}

/// An hxcpp abstract that carries a named C struct pointer, read from the typed output.
#[derive(Clone, Debug, PartialEq)]
pub struct CppStructCarrier {
    pub haxe_type: String,
    pub is_const: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CPosition {
    Param,
    Return,
}

/// The hxcpp abstracts the typed output declares over `cpp.Star<...>` / `cpp.ConstStar<...>` of an
/// `@:native("Flight...")` struct, keyed by that C struct name. Node carriers are excluded: their
/// exact Haxe types come from `native_node_carrier`.
pub fn collect_cpp_struct_carriers(cpp_dir: &Path) -> BTreeMap<String, CppStructCarrier> {
    let mut out = BTreeMap::new();
    let Ok(entries) = fs::read_dir(cpp_dir) else {
        return out;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.extension().is_none_or(|ext| ext != "hx") {
            continue;
        }
        let content = fs::read_to_string(&path).unwrap();
        for (struct_name, carrier) in parse_cpp_struct_carriers(&content) {
            out.entry(struct_name).or_insert(carrier);
        }
    }
    return out;
}

/// The hxcpp type for one normalized C carrier, or `None` when it does not map. Integer width is
/// converted by the C++ compiler, so every integer up to 32 bits crosses as `Int`; the remaining
/// classes agree exactly with the carrier verification in `ffi_surface`.
pub fn cpp_raw_type(
    c_ty: &str,
    position: CPosition,
    carriers: &BTreeMap<String, CppStructCarrier>,
) -> Option<String> {
    if let Some(carrier) = native_node_carrier(c_ty) {
        return Some(node_haxe_type("_cpp", carrier));
    }
    let ty = match c_ty {
        "void" if position == CPosition::Return => "Void",
        "bool" => "Bool",
        "float" => "Single",
        "double" => "Float",
        "int8_t" | "uint8_t" | "int16_t" | "uint16_t" | "int32_t" | "uint32_t" | "size_t" => "Int",
        "int64_t" | "uint64_t" => "haxe.Int64",
        "const char *" => "cpp.ConstCharStar",
        "char *" => "cpp.RawPointer<cpp.Char>",
        "fn *" | "void *" => "cpp.Star<cpp.Void>",
        other if other.ends_with('*') => {
            return struct_carrier_type(other, position, carriers)
                .or_else(|| cpp_pointer_type(other));
        }
        _ => return None,
    };
    return Some(ty.to_string());
}

/// The typed hxcpp carrier of a described C parameter that is a pointer other than `void *`: a
/// callback as `cpp.Function`, any other pointer through `cpp_pointer_type`. `None` for a non-pointer,
/// a true `void *` (which stays `cpp.Star<cpp.Void>`), or a pointee hxcpp has no type for.
pub fn cpp_typed_param_carrier(c_ty: &str) -> Option<String> {
    if c_ty.contains("(*)") {
        return cpp_callback_carrier(c_ty);
    }
    if matches!(c_ty, "void *" | "const void *") || !c_ty.ends_with('*') {
        return None;
    }
    return cpp_pointer_type(c_ty);
}

/// The `cpp.Function` carrier of a C function pointer type written `ret (*)(args)`, with the lanes a
/// raw extern binds its callbacks with.
pub fn cpp_callback_carrier(c_ty: &str) -> Option<String> {
    let (ret, rest) = c_ty.split_once("(*)")?;
    let args = rest.trim().strip_prefix('(')?.strip_suffix(')')?;
    let mut types: Vec<String> = crate::ffi_surface::split_top_level(args)
        .iter()
        .map(|ty| crate::ffi_surface::normalize_c_type(ty))
        .filter(|ty| ty != "void")
        .collect();
    types.push(crate::ffi_surface::normalize_c_type(ret));
    let mut lanes = types
        .iter()
        .map(|ty| callback_lane(ty))
        .collect::<Option<Vec<_>>>()?;
    if lanes.len() == 1 {
        lanes.insert(0, "Void".into());
    }
    return Some(format!("cpp.Function<{}, cpp.abi.Abi>", lanes.join("->")));
}

// Hxcpp emits a direct C++ call. In particular a void pointer cannot stand in for a
// pointer to a named incomplete type, even if both have the same size.
fn cpp_pointer_type(c_ty: &str) -> Option<String> {
    let pointee = c_ty.strip_suffix(" *")?;
    // `T * const *`: hxcpp writes `RawConstPointer<X>` as `const X *`, which for a pointer pointee is
    // `const const T **`, not C++. The carrier is `T **` instead, which C++ converts to the declared
    // `T * const *` implicitly (a qualification conversion), so the pointee type is still kept.
    if let Some(inner) = pointee.strip_suffix(" const") {
        return Some(format!("cpp.RawPointer<{}>", cpp_pointer_type(inner)?));
    }
    if pointee.ends_with('*') {
        return Some(format!("cpp.RawPointer<{}>", cpp_pointer_type(pointee)?));
    }
    let (name, constant) = match pointee.strip_prefix("const ") {
        Some(name) => (name, true),
        None => (pointee, false),
    };
    let primitive = match name {
        "char" => "cpp.Char",
        "float" => "cpp.Float32",
        "double" => "cpp.Float64",
        "bool" => "Bool",
        "int8_t" => "cpp.Int8",
        "uint8_t" => "cpp.UInt8",
        "int16_t" => "cpp.Int16",
        "uint16_t" => "cpp.UInt16",
        "int" | "int32_t" => "cpp.Int32",
        "uint32_t" => "cpp.UInt32",
        "int64_t" => "cpp.Int64",
        "uint64_t" => "cpp.UInt64",
        "size_t" => "cpp.SizeT",
        "void" => "cpp.Void",
        _ if is_flight_struct(name) => {
            let star = if constant { "ConstStar" } else { "Star" };
            return Some(format!("cpp.{star}<flight._cpp.raw.types.{name}>"));
        }
        _ => return None,
    };
    let pointer = if constant {
        "RawConstPointer"
    } else {
        "RawPointer"
    };
    return Some(format!("cpp.{pointer}<{primitive}>"));
}

fn is_flight_struct(name: &str) -> bool {
    return name.starts_with("Flight")
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
}

fn write_cpp_pointees(raw_dir: &Path, surface: &FfiSurface, callbacks: &CallbackSignatures) {
    let dir = raw_dir.join("types");
    fs::create_dir_all(&dir).unwrap();
    let names: BTreeSet<_> = surface
        .c
        .values()
        .chain(callbacks.values())
        .flat_map(|sig| sig.params.iter().chain(std::iter::once(&sig.ret)))
        .filter_map(|ty| ty.split_once(" *"))
        .map(|(ty, _)| ty.strip_prefix("const ").unwrap_or(ty))
        .filter(|name| is_flight_struct(name))
        .collect();
    for name in names {
        let source = format!(
            "package flight._cpp.raw.types;\n\n@:unreflective\n@:native(\"{name}\")\nextern class {name} {{}}\n"
        );
        fs::write(dir.join(format!("{name}.hx")), source).unwrap();
    }
}

/// The declared native symbols of every generated Haxe file under `backend_dir`, recursively.
pub fn declared_native_symbols(backend_dir: &Path, backend: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    if !backend_dir.is_dir() {
        return out;
    }
    let mut stack = vec![backend_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "hx") {
                let content = fs::read_to_string(&path).unwrap();
                out.extend(parse_native_extern_symbols(&content, backend));
            }
        }
    }
    return out;
}

// Callback arguments cross a real function pointer, so the C++ compiler cannot
// perform the integer widening permitted for a normal extern call.
fn callback_lane(ty: &str) -> Option<String> {
    let lane = match ty {
        "void" => "Void",
        "bool" => "Bool",
        "float" => "cpp.Float32",
        "double" => "cpp.Float64",
        "size_t" => "cpp.SizeT",
        "int8_t" => "cpp.Int8",
        "uint8_t" => "cpp.UInt8",
        "int16_t" => "cpp.Int16",
        "uint16_t" => "cpp.UInt16",
        "int32_t" => "cpp.Int32",
        "uint32_t" => "cpp.UInt32",
        "int64_t" => "cpp.Int64",
        "uint64_t" => "cpp.UInt64",
        _ => {
            return cpp_pointer_type(ty).map(|value| {
                value
                    .replace("cpp.Star<", "cpp.RawPointer<")
                    .replace("cpp.ConstStar<", "cpp.RawConstPointer<")
            });
        }
    };
    return Some(lane.to_string());
}

pub fn bind_cpp_callbacks(plan: &mut RawExternPlan, callbacks: &CallbackSignatures) {
    for ext in &mut plan.externs {
        for (i, param) in ext.params.iter_mut().enumerate() {
            let Some(callback) = callbacks.get(&(ext.symbol.clone(), i)) else {
                continue;
            };
            let lanes = callback
                .params
                .iter()
                .chain(std::iter::once(&callback.ret))
                .map(|ty| callback_lane(ty))
                .collect::<Option<Vec<_>>>();
            let Some(mut lanes) = lanes else {
                plan.errors.push(format!(
                    "{} argument {i}: unsupported callback {callback:?}",
                    ext.symbol
                ));
                continue;
            };
            if lanes.len() == 1 {
                lanes.insert(0, "Void".into());
            }
            *param = format!("cpp.Function<{}, cpp.abi.Abi>", lanes.join("->"));
        }
    }
}

/// Runs the raw pass for `backend` over a typed output already written to `out_dir`: plans the raw
/// externs, writes them under `flight.<backend>.raw`, and returns the plan. The caller refuses
/// generation when `errors` is non-empty.
pub fn generate_raw_externs(
    out_dir: &Path,
    surface: &FfiSurface,
    backend: &str,
    exclusions: &[RawExternExclusion],
    callbacks: &CallbackSignatures,
) -> RawExternPlan {
    let backend_dir = out_dir.join("flight").join(backend);
    let raw_dir = raw_extern_dir(out_dir, backend);
    if raw_dir.exists() {
        fs::remove_dir_all(&raw_dir).unwrap();
    }
    let declared = declared_native_symbols(&backend_dir, backend);
    let carriers = if backend == "_cpp" {
        collect_cpp_struct_carriers(&backend_dir)
    } else {
        BTreeMap::new()
    };
    let mut plan = plan_raw_externs(surface, backend, &declared, exclusions, &carriers);
    if backend == "_cpp" {
        bind_cpp_callbacks(&mut plan, callbacks);
    }
    if plan.errors.is_empty() {
        fs::create_dir_all(&raw_dir).unwrap();
        if backend == "_cpp" {
            write_cpp_pointees(&raw_dir, surface, callbacks);
        }
        for (class_name, content) in render_raw_extern_classes(&plan.externs, backend) {
            fs::write(raw_dir.join(format!("{class_name}.hx")), content).unwrap();
        }
    }
    return plan;
}

/// The HashLink type for one `DEFINE_PRIM` carrier, or `None` when it does not map. A `_BYTES` that
/// carries a node handle on the C surface takes the exact node carrier type.
pub fn hl_raw_type(
    code: &str,
    position: CPosition,
    node: Option<NativeNodeCarrier>,
) -> Option<String> {
    if let Some(name) = code
        .strip_prefix("_ABSTRACT(")
        .and_then(|inner| inner.strip_suffix(')'))
    {
        return Some(format!("hl.Abstract<\"{name}\">"));
    }
    let ty = match code {
        "_VOID" if position == CPosition::Return => "Void",
        "_BOOL" => "Bool",
        "_I32" => "Int",
        "_F32" => "Single",
        "_F64" => "Float",
        "_I64" => "haxe.Int64",
        "_BYTES" => {
            return Some(match node {
                Some(carrier) => node_haxe_type("_hl", carrier),
                None => "hl.Bytes".to_string(),
            });
        }
        // flight-ffi packs a run of doubles into one HashLink array; the shim reads it with
        // `hl_aptr(values, double)`.
        "_ARR" => "hl.NativeArray<Float>",
        "_REF(_I32)" => "hl.Ref<Int>",
        "_REF(_F32)" => "hl.Ref<Single>",
        "_REF(_F64)" => "hl.Ref<Float>",
        "_REF(_BOOL)" => "hl.Ref<Bool>",
        "_REF(_I8)" => "hl.Ref<hl.UI8>",
        "_REF(_I16)" => "hl.Ref<hl.UI16>",
        _ => return None,
    };
    return Some(ty.to_string());
}

fn is_haxe_keyword(name: &str) -> bool {
    return matches!(
        name,
        "abstract"
            | "break"
            | "case"
            | "cast"
            | "catch"
            | "class"
            | "continue"
            | "default"
            | "do"
            | "dynamic"
            | "else"
            | "enum"
            | "extends"
            | "extern"
            | "false"
            | "final"
            | "for"
            | "function"
            | "if"
            | "implements"
            | "import"
            | "in"
            | "inline"
            | "interface"
            | "macro"
            | "new"
            | "null"
            | "operator"
            | "overload"
            | "override"
            | "package"
            | "private"
            | "public"
            | "return"
            | "static"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typedef"
            | "untyped"
            | "using"
            | "var"
            | "while"
    );
}

// One raw extern for `symbol`, or the reason it does not map.
fn map_raw_extern(
    surface: &FfiSurface,
    backend: &str,
    symbol: &str,
    c: &FfiSignature,
    carriers: &BTreeMap<String, CppStructCarrier>,
) -> Result<(Vec<String>, String), String> {
    if backend == "_hl" {
        let Some(hl) = surface.hl.get(symbol) else {
            return Err("no DEFINE_PRIM in flight_hl.c".to_string());
        };
        let positions = hl_param_c_positions(c, hl).ok_or_else(|| {
            format!(
                "cannot align {} HashLink carriers with {} C parameters",
                hl.params.len(),
                c.params.len()
            )
        })?;
        let node_at = |index: usize| {
            positions[index].and_then(|c_index| native_node_carrier(&c.params[c_index]))
        };
        let ret = hl_raw_type(&hl.ret, CPosition::Return, native_node_carrier(&c.ret))
            .ok_or_else(|| format!("unmapped HashLink return carrier {}", hl.ret))?;
        let params = hl
            .params
            .iter()
            .enumerate()
            .map(|(index, code)| {
                hl_raw_type(code, CPosition::Param, node_at(index))
                    .ok_or_else(|| format!("unmapped HashLink parameter carrier {code}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok((params, ret));
    }
    let ret = cpp_raw_type(&c.ret, CPosition::Return, carriers)
        .ok_or_else(|| format!("unmapped C return type {}", c.ret))?;
    let params = c
        .params
        .iter()
        .map(|ty| {
            cpp_raw_type(ty, CPosition::Param, carriers)
                .ok_or_else(|| format!("unmapped C parameter type {ty}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    return Ok((params, ret));
}

fn node_haxe_type(backend: &str, carrier: NativeNodeCarrier) -> String {
    let name = match carrier {
        NativeNodeCarrier::Node => "FlightNode",
        NativeNodeCarrier::NodeArray => "FlightNodeArray",
        NativeNodeCarrier::NodePointerArray => "FlightNodePointerArray",
    };
    return format!("flight.{backend}.{name}");
}

/// Reads `@:native("FlightX") ... abstract Name(cpp.Star<...>)` pairs from one hxcpp file.
pub fn parse_cpp_struct_carriers(content: &str) -> Vec<(String, CppStructCarrier)> {
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(name) = trimmed
            .strip_prefix("@:native(\"")
            .and_then(|rest| rest.split('"').next())
            .filter(|name| name.starts_with("Flight"))
        {
            pending = Some(name.to_string());
            continue;
        }
        let Some(rest) = trimmed.strip_prefix("abstract ") else {
            continue;
        };
        let Some(struct_name) = pending.take() else {
            continue;
        };
        let Some((name, underlying)) = rest.split_once('(') else {
            continue;
        };
        let is_const = if underlying.starts_with("cpp.ConstStar<") {
            true
        } else if underlying.starts_with("cpp.Star<") {
            false
        } else {
            continue;
        };
        if native_node_carrier(&format!("{struct_name} *")).is_some() {
            continue;
        }
        out.push((
            struct_name,
            CppStructCarrier {
                haxe_type: format!("flight._cpp.{}", name.trim()),
                is_const,
            },
        ));
    }
    return out;
}

/// Plans the raw externs of `backend`: every C function that no typed extern declares and no
/// exclusion lists, mapped from its native carriers, with a unique plain Haxe name.
pub fn plan_raw_externs(
    surface: &FfiSurface,
    backend: &str,
    declared: &BTreeSet<String>,
    exclusions: &[RawExternExclusion],
    carriers: &BTreeMap<String, CppStructCarrier>,
) -> RawExternPlan {
    let mut plan = RawExternPlan {
        c_functions: surface.c.len(),
        typed: surface
            .c
            .keys()
            .filter(|symbol| declared.contains(*symbol))
            .count(),
        ..RawExternPlan::default()
    };
    let excluded: BTreeMap<&str, &str> = exclusions
        .iter()
        .filter(|exclusion| exclusion.backend == backend || exclusion.backend == "*")
        .map(|exclusion| (exclusion.symbol, exclusion.reason))
        .collect();
    for (symbol, reason) in &excluded {
        if !surface.c.contains_key(*symbol) {
            plan.errors.push(format!(
                "stale exclusion {symbol}: not in flight_ffi.h ({reason})"
            ));
        } else if declared.contains(*symbol) {
            plan.errors.push(format!(
                "stale exclusion {symbol}: a typed extern already binds it ({reason})"
            ));
        }
    }
    for (symbol, c) in &surface.c {
        if declared.contains(symbol) {
            continue;
        }
        if let Some(reason) = excluded.get(symbol.as_str()) {
            plan.excluded.push((symbol.clone(), reason.to_string()));
            continue;
        }
        match map_raw_extern(surface, backend, symbol, c, carriers) {
            Ok((params, ret)) => plan.externs.push(RawExtern {
                symbol: symbol.clone(),
                name: String::new(),
                params,
                ret,
            }),
            Err(reason) => plan.errors.push(format!(
                "residual {symbol}: no extern and no listed exclusion; {reason}"
            )),
        }
    }
    assign_raw_extern_names(&mut plan);
    return plan;
}

// Plain names: the C name without `flight_`, camel-cased per `__`-separated segment, so a mono
// instantiation `flight_get_x__f32` reads `getX_f32`. Names that collide fall back to the verbatim
// snake-case remainder, which is unique because C symbols are.
fn assign_raw_extern_names(plan: &mut RawExternPlan) {
    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    for ext in &plan.externs {
        *by_name.entry(raw_extern_name(&ext.symbol)).or_default() += 1;
    }
    for ext in &mut plan.externs {
        let camel = raw_extern_name(&ext.symbol);
        ext.name = if by_name[&camel] > 1 {
            haxe_safe_name(ext.symbol.strip_prefix("flight_").unwrap_or(&ext.symbol))
        } else {
            camel
        };
    }
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    for ext in &plan.externs {
        if let Some(other) = seen.insert(ext.name.clone(), &ext.symbol) {
            plan.errors.push(format!(
                "raw extern name {} is shared by {other} and {}",
                ext.name, ext.symbol
            ));
        }
    }
}

fn haxe_safe_name(name: &str) -> String {
    let mut out = name.to_string();
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if is_haxe_keyword(&out) {
        out.push('_');
    }
    return out;
}

/// The plain Haxe name of a raw extern for C `symbol`.
pub fn raw_extern_name(symbol: &str) -> String {
    let remainder = symbol.strip_prefix("flight_").unwrap_or(symbol);
    let segments: Vec<String> = remainder
        .split("__")
        .map(|segment| {
            let mut out = String::new();
            for (index, word) in segment.split('_').filter(|w| !w.is_empty()).enumerate() {
                if index == 0 {
                    out.push_str(word);
                } else {
                    let mut chars = word.chars();
                    if let Some(first) = chars.next() {
                        out.extend(first.to_uppercase());
                        out.push_str(chars.as_str());
                    }
                }
            }
            out
        })
        .collect();
    return haxe_safe_name(&segments.join("_"));
}

/// The class a raw extern lives in: `Raw` plus the upper-cased first letter of its name.
fn raw_extern_group(name: &str) -> String {
    let first = name
        .chars()
        .find(|c| c.is_ascii_alphabetic())
        .unwrap_or('_')
        .to_ascii_uppercase();
    return format!("Raw{first}");
}

/// Renders the raw externs as `extern class` modules of the `flight.<backend>.raw` package, one
/// per leading letter, splitting a letter into numbered classes past `RAW_EXTERN_CLASS_LIMIT`.
pub fn render_raw_extern_classes(externs: &[RawExtern], backend: &str) -> Vec<(String, String)> {
    let mut groups: BTreeMap<String, Vec<&RawExtern>> = BTreeMap::new();
    for ext in externs {
        groups
            .entry(raw_extern_group(&ext.name))
            .or_default()
            .push(ext);
    }
    let mut out = Vec::new();
    for (group, mut members) in groups {
        members.sort_by(|a, b| a.name.cmp(&b.name));
        let chunks: Vec<&[&RawExtern]> = members.chunks(RAW_EXTERN_CLASS_LIMIT).collect();
        let split = chunks.len() > 1;
        for (index, chunk) in chunks.into_iter().enumerate() {
            let class_name = if split {
                format!("{group}{index}")
            } else {
                group.clone()
            };
            out.push((
                class_name.clone(),
                render_raw_extern_class(&class_name, chunk, backend),
            ));
        }
    }
    return out;
}

fn render_raw_extern_class(class_name: &str, externs: &[&RawExtern], backend: &str) -> String {
    let mut out = format!(
        "package flight.{backend}.{RAW_EXTERN_PACKAGE};\n\n\
         // Raw externs generated from the native surface for C functions no typed extern binds.\n\
         extern class {class_name} {{\n"
    );
    for ext in externs {
        let params: Vec<String> = ext
            .params
            .iter()
            .enumerate()
            .map(|(index, ty)| format!("arg{index}:{ty}"))
            .collect();
        if backend == "_hl" {
            out.push_str(&format!("\t@:hlNative(\"flight\", \"{}\")\n", ext.symbol));
        } else {
            out.push_str(&format!("\t@:native(\"{}\")\n", ext.symbol));
        }
        out.push_str(&format!(
            "\tpublic static function {}({}):{};\n",
            ext.name,
            params.join(", "),
            ext.ret
        ));
    }
    out.push_str("}\n");
    return out;
}

// A typed struct abstract for a C pointer, when one exists with compatible constness: a const
// parameter accepts either abstract, a mutable parameter needs a mutable one, and a const return
// needs a const one.
fn struct_carrier_type(
    c_ty: &str,
    position: CPosition,
    carriers: &BTreeMap<String, CppStructCarrier>,
) -> Option<String> {
    let base = c_ty.strip_suffix(" *")?;
    let (is_const, name) = match base.strip_prefix("const ") {
        Some(name) => (true, name),
        None => (false, base),
    };
    if name.contains(' ') || name.contains('*') {
        return None;
    }
    let carrier = carriers.get(name)?;
    let compatible = match position {
        CPosition::Param => is_const || !carrier.is_const,
        CPosition::Return => !is_const || carrier.is_const,
    };
    return compatible.then(|| carrier.haxe_type.clone());
}

/// The directory the raw externs of `backend` are written to.
pub fn raw_extern_dir(out_dir: &Path, backend: &str) -> PathBuf {
    return out_dir
        .join("flight")
        .join(backend)
        .join(RAW_EXTERN_PACKAGE);
}
