use std::collections::BTreeSet;

use crate::c_surface::{DescribedFunction, DescribedParam, get_described_group};
use crate::ffi_surface::{
    FfiSurface, c_type_class, haxe_type_to_c_class, haxe_type_to_hl_carrier, hl_param_c_positions,
    native_node_carrier,
};
use crate::haxe_common::native_node_type;
use crate::list_handle::{NATIVE_LIST_HANDLE_ELEMENTS, check_list_handle_family, list_type};
use crate::parse::{
    ParamKind, ParsedFn, ReturnKind, classify_param, classify_return, to_camel_case,
};
use crate::raw_extern::{CPosition, hl_raw_type};

// A typed HashLink or hxcpp extern whose parameter list is the C surface description's, one Haxe
// parameter per C parameter in C order. The Rust signature only chooses a more specific Haxe type
// for a parameter the description lowers as one value, and only when that type crosses as the same
// carrier; every other parameter takes the type of its own C carrier.

// Lowerings that carry one source value in one C parameter, which a typed Haxe type may name.
const SINGLE_VALUE_LOWERINGS: &[&str] = &[
    "direct", "enum", "handle", "sentinel", "taken", "text", "value",
];

#[derive(Debug, PartialEq)]
pub struct DescribedExtern {
    /// `name:Type` for each C parameter, in C order.
    pub params: Vec<String>,
    pub ret: String,
}

/// One native backend's view of the typed Haxe types the Rust signature suggests.
pub struct NativeBackend<'a> {
    /// `_hl` or `_cpp`.
    pub name: &'static str,
    /// The Haxe package of the backend's typed declarations (`flight._hl`).
    pub package: &'static str,
    pub param_type: &'a dyn Fn(&ParamKind) -> String,
    pub return_type: &'a dyn Fn(&ReturnKind) -> String,
}

// What one C parameter crosses as on the backend: its carrier class for comparison and the Haxe type
// its carrier alone gives.
struct ParamCarrier {
    class: String,
    raw: String,
}

fn get_c_class(c_type: &str) -> Option<String> {
    if c_type.contains("(*)") {
        return Some("ptr".to_string());
    }
    return c_type_class(c_type);
}

fn get_carrier_of(backend: &str, ty: &str, surface: &FfiSurface) -> Option<String> {
    return if backend == "_hl" {
        haxe_type_to_hl_carrier(ty, surface)
    } else {
        haxe_type_to_c_class(ty)
    };
}

// The hxcpp type of a C carrier: scalars and C strings by value, and every pointer typed as its C type
// is, so only a true `void *` is an untyped `cpp.Star<cpp.Void>`.
fn get_cpp_raw_type(c_type: &str, class: &str) -> String {
    let ty = match class {
        "void" => "Void",
        "bool" => "Bool",
        "f32" => "Single",
        "f64" => "Float",
        "int" => "Int",
        "i64" => "haxe.Int64",
        // hxcpp passes a C string, owned or borrowed, as `cpp.ConstCharStar`.
        // An owned `char *` (a string handed back to be freed) is not a `const char *`: C++ will not
        // drop the qualifier, so it crosses as the mutable pointer it is.
        "cstr" if c_type == "char *" => "cpp.RawPointer<cpp.Char>",
        "cstr" => "cpp.ConstCharStar",
        "f32 *" => "cpp.RawPointer<cpp.Float32>",
        "f64 *" => "cpp.RawPointer<cpp.Float64>",
        "bool *" => "cpp.RawPointer<Bool>",
        "u8 *" => "cpp.RawPointer<cpp.UInt8>",
        "u16 *" => "cpp.RawPointer<cpp.UInt16>",
        "int *" if c_type.starts_with("uint32_t") => "cpp.RawPointer<cpp.UInt32>",
        "int *" => "cpp.RawPointer<cpp.Int32>",
        // Every other pointer keeps its C type: hxcpp calls the C symbol directly, and C++ converts
        // no `void *` to a typed pointer. Only a true `void *` crosses untyped.
        _ => {
            return crate::raw_extern::cpp_typed_param_carrier(c_type)
                .unwrap_or_else(|| "cpp.Star<cpp.Void>".to_string());
        }
    };
    return ty.to_string();
}

/// The extern the description gives `func` on `backend`, or `None` when the description has no such
/// function or a C carrier has no Haxe type.
pub fn get_described_extern(
    backend: &NativeBackend<'_>,
    func: &ParsedFn,
    surface: &FfiSurface,
) -> Option<DescribedExtern> {
    let symbol = format!("flight_{}", func.name);
    let described = surface.described.get(&symbol)?;
    let carriers = get_param_carriers(backend.name, &symbol, described, surface)?;
    let mut params = Vec::new();
    let mut names = BTreeSet::new();
    let mut index = 0;
    while index < described.params.len() {
        let group = get_described_group(described, index);
        // An unclaimed C parameter that a wrapper passes through under its Rust name still names its
        // typed source; the carrier comparison below decides whether that type applies.
        let rust_name = group[0].rust.as_deref().unwrap_or(group[0].name.as_str());
        let source = func.params.iter().find(|param| param.name == rust_name);
        let rust_ty = source.map(|param| param.ty.as_str());
        let typed = get_typed_group(backend, group, rust_ty, &carriers[index..], surface);
        let types = match typed {
            Some(types) => types,
            None => carriers[index..index + group.len()]
                .iter()
                .map(|carrier| carrier.raw.clone())
                .collect(),
        };
        for (offset, ty) in types.into_iter().enumerate() {
            let name = get_param_name(group, offset, &mut names);
            // A Rust-shaped type never drops the pointee a typed C carrier has: neither an untyped
            // pointer nor an opaque SDK abstract (an untyped handle in C++) stands in for a typed record.
            let raw = &carriers[index + offset].raw;
            let opaque_record = ty.starts_with("flight._cpp.")
                && native_node_carrier(&group[offset].c_type).is_none()
                && (raw.starts_with("cpp.Star<flight._cpp.raw.types.")
                    || raw.starts_with("cpp.ConstStar<flight._cpp.raw.types."));
            let ty = if (ty == "cpp.Star<cpp.Void>" || opaque_record) && raw != &ty {
                raw.clone()
            } else {
                ty
            };
            params.push(format!("{name}:{ty}"));
        }
        index += group.len();
    }
    let ret = get_return_type(backend, func, &symbol, described, surface)?;
    return Some(DescribedExtern { params, ret });
}

fn get_param_carriers(
    backend: &str,
    symbol: &str,
    described: &DescribedFunction,
    surface: &FfiSurface,
) -> Option<Vec<ParamCarrier>> {
    if backend == "_hl" {
        let c = surface.c.get(symbol)?;
        let hl = surface.hl.get(symbol)?;
        let positions = hl_param_c_positions(c, hl)?;
        let mut codes: Vec<Option<&str>> = vec![None; described.params.len()];
        for (hl_index, c_index) in positions.iter().enumerate() {
            if let Some(c_index) = c_index {
                *codes.get_mut(*c_index)? = Some(hl.params[hl_index].as_str());
            }
        }
        return described
            .params
            .iter()
            .zip(codes)
            .map(|(param, code)| {
                // A double packed into the HashLink float array keeps its own lane type here; the
                // emitter packs typed lanes again.
                let code = code.or(match param.c_type.as_str() {
                    "float" => Some("_F32"),
                    "double" => Some("_F64"),
                    _ => None,
                })?;
                let raw = hl_raw_type(code, CPosition::Param, native_node_carrier(&param.c_type))?;
                return Some(ParamCarrier {
                    class: code.to_string(),
                    raw,
                });
            })
            .collect();
    }
    return described
        .params
        .iter()
        .map(|param| {
            let class = get_c_class(&param.c_type)?;
            let raw = get_cpp_raw_type(&param.c_type, &class);
            return Some(ParamCarrier { class, raw });
        })
        .collect();
}

// A one-parameter group keeps the source parameter's name; a callback names its function, context
// and release; a pointer and count name the count `Len`; anything else takes its C name. A name
// already used gets the C name instead, and then a numeric suffix.
fn get_param_name(group: &[DescribedParam], offset: usize, used: &mut BTreeSet<String>) -> String {
    let param = &group[offset];
    // Rust raw identifiers (`r#type`) keep their plain spelling in Haxe.
    let to_camel_case = |name: &str| to_camel_case(name.trim_start_matches("r#"));
    let base = param
        .rust
        .as_deref()
        .filter(|rust| *rust != "return")
        .map(to_camel_case);
    let preferred = match (base, group.len(), param.lowering.as_str()) {
        (Some(base), 1, _) => base,
        (Some(base), 2, "pointer-length") if offset == 1 => format!("{base}Len"),
        (Some(base), 2, "pointer-length") => base,
        (Some(base), _, "borrowed-callback" | "retained-callback") if group.len() <= 3 => {
            format!("{base}{}", ["Fn", "Ctx", "Release"][offset])
        }
        _ => to_camel_case(&param.name),
    };
    let mut name = preferred;
    if !used.insert(name.clone()) {
        name = to_camel_case(&param.name);
        let mut suffix = 1;
        while !used.insert(name.clone()) {
            name = format!("{}{suffix}", to_camel_case(&param.name));
            suffix += 1;
        }
    }
    return name;
}

fn get_return_type(
    backend: &NativeBackend<'_>,
    func: &ParsedFn,
    symbol: &str,
    described: &DescribedFunction,
    surface: &FfiSurface,
) -> Option<String> {
    let (class, raw) = if backend.name == "_hl" {
        let code = surface.hl.get(symbol)?.ret.clone();
        let raw = hl_raw_type(
            &code,
            CPosition::Return,
            native_node_carrier(&described.ret),
        )?;
        (code, raw)
    } else {
        let class = get_c_class(&described.ret)?;
        let raw = get_cpp_raw_type(&described.ret, &class);
        (class, raw)
    };
    if let Some(node) = native_node_carrier(&described.ret) {
        let optional = func
            .ret
            .as_deref()
            .is_some_and(|ty| ty.trim().starts_with("Option<"));
        return Some(native_node_type(backend.package, node, optional));
    }
    // A return the C layer turned into out parameters or a completion has no typed counterpart.
    if matches!(
        described.ret_lowering.as_str(),
        "out-values" | "out-array" | "borrowed-pointer-length" | "completion-callback"
    ) {
        return Some(raw);
    }
    let kind = match &func.ret {
        None => ReturnKind::Void,
        Some(ty) => match classify_return(ty) {
            Some(kind) => kind,
            None => return Some(raw),
        },
    };
    let typed = (backend.return_type)(&kind);
    if get_carrier_of(backend.name, &typed, surface).as_deref() == Some(class.as_str()) {
        return Some(typed);
    }
    return Some(raw);
}

// The typed Haxe types for one group, when the Rust parameter names a type that crosses as exactly
// the described carriers: a node handle (with its count), a list handle of a verified element
// family, or one value.
fn get_typed_group(
    backend: &NativeBackend<'_>,
    group: &[DescribedParam],
    rust_ty: Option<&str>,
    carriers: &[ParamCarrier],
    surface: &FfiSurface,
) -> Option<Vec<String>> {
    let optional = rust_ty.is_some_and(|ty| ty.trim().starts_with("Option<"));
    if let Some(node) = native_node_carrier(&group[0].c_type) {
        let ty = native_node_type(backend.package, node, optional);
        return match group.len() {
            1 => Some(vec![ty]),
            2 if group[1].c_type == "size_t" => Some(vec![ty, "Int".to_string()]),
            _ => None,
        };
    }
    if group.len() != 1 {
        return None;
    }
    let kind = classify_param(rust_ty?)?;
    let lowering = group[0].lowering.as_str();
    let ty = if lowering == "list-handle" {
        let (ParamKind::SliceConst(element)
        | ParamKind::SliceMut(element)
        | ParamKind::VecConst(element)
        | ParamKind::VecMut(element)) = &kind
        else {
            return None;
        };
        if !NATIVE_LIST_HANDLE_ELEMENTS.contains(&element.as_str())
            || check_list_handle_family(surface, element).is_err()
        {
            return None;
        }
        format!("{}.{}", backend.package, list_type(element))
    } else if SINGLE_VALUE_LOWERINGS.contains(&lowering) {
        (backend.param_type)(&kind)
    } else {
        return None;
    };
    return (get_carrier_of(backend.name, &ty, surface).as_deref() == Some(&carriers[0].class))
        .then_some(vec![ty]);
}
