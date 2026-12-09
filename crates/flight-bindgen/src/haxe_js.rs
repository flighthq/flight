use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::byte_result::{BYTE_RESULT_TYPE, byte_result_base_source, has_byte_results};
use crate::ffi_surface::FfiSurface;
use crate::haxe_common::{
    TypeMethod, build_struct_map, build_type_methods, collect_opaque_types, crate_dir_to_module,
    derive_method_name, find_self_param, has_ffi_function, write_if_changed,
};
use crate::node_types::NodeKind;
use crate::parse::{
    CrateExports, Param, ParamKind, ParsedFn, ParsedStruct, ReturnKind, classify_param,
    classify_return, to_camel_case,
};

const PKG: &str = "flight._js";

fn scalar_to_haxe(ty: &str) -> &str {
    match ty {
        "f32" | "f64" | "i64" | "u64" => "Float",
        "bool" => "Bool",
        "String" => "String",
        "i8" | "i16" | "i32" | "isize" | "u8" | "u16" | "u32" | "usize" => "Int",
        _ => "Dynamic",
    }
}

// JavaScript consumes SDK objects, arrays and callbacks directly. Never lower to C pointer/length,
// callback/context pairs or numeric Option sentinels on this target.
fn param_type(ty: &str, prefix: &str) -> Option<String> {
    let trimmed = ty.trim();
    if let Some(inner) = trimmed
        .strip_prefix("Option<")
        .and_then(|s| s.strip_suffix('>'))
    {
        return Some(format!("Null<{}>", param_type(inner, prefix)?));
    }
    Some(match classify_param(ty)? {
        ParamKind::Scalar(t) => scalar_to_haxe(&t).into(),
        ParamKind::RefConst(t) | ParamKind::RefMut(t) | ParamKind::DynMono(t) => {
            format!("{prefix}{t}")
        }
        ParamKind::StrRef | ParamKind::StringParam => "String".into(),
        _ => "Dynamic".into(),
    })
}

fn return_type(ty: Option<&str>, prefix: &str) -> Option<String> {
    let Some(ty) = ty else {
        return Some("Void".into());
    };
    let trimmed = ty.trim();
    if let Some(inner) = trimmed
        .strip_prefix("Option<")
        .and_then(|s| s.strip_suffix('>'))
    {
        // TypeScript returns an optional tuple as `readonly [...] | null`; `Null<Array<...>>` covers
        // it once the element types pass the same native storage policy as a plain tuple.
        return Some(format!("Null<{}>", return_type(Some(inner), prefix)?));
    }
    Some(match classify_return(ty)? {
        ReturnKind::Void => "Void".into(),
        ReturnKind::Scalar(t) => scalar_to_haxe(&t).into(),
        ReturnKind::Struct(t) => format!("{prefix}{t}"),
        ReturnKind::StringReturn => "String".into(),
        // The TypeScript SDK returns owned bytes as a `Uint8Array`, which `ByteResult` is at runtime.
        ReturnKind::BoxSliceReturn(element) | ReturnKind::VecReturn(element) if element == "u8" => {
            format!("{prefix}{BYTE_RESULT_TYPE}")
        }
        ReturnKind::Tuple(elements) => {
            for element in &elements {
                crate::haxe_common::tuple_element_storage(element)?;
            }
            tuple_array_type(&elements)
        }
        _ => "Dynamic".into(),
    })
}

// The TypeScript SDK returns tuples as readonly arrays (`readonly [number, number]`).
fn tuple_array_type(elements: &[String]) -> String {
    let first = scalar_to_haxe(&elements[0]);
    if elements
        .iter()
        .all(|element| scalar_to_haxe(element) == first)
    {
        return format!("Array<{first}>");
    }
    return "Array<Dynamic>".to_string();
}

/// The structure type the dispatch layer gives a tuple on JavaScript, where every number is a
/// `Float` and there is no `haxe.Int64`.
pub fn tuple_struct_type(elements: &[String]) -> String {
    return crate::haxe_common::tuple_struct_type(elements, scalar_to_haxe);
}

pub fn parameters(func: &ParsedFn) -> Cow<'_, [Param]> {
    // The TS constructor initializes the family as part of object creation.
    if func.name == "create_font_resource" {
        return Cow::Owned(vec![Param {
            name: "family".into(),
            ty: "&str".into(),
        }]);
    }
    Cow::Borrowed(&func.params)
}

pub fn signature(func: &ParsedFn, prefix: &str) -> Option<(Vec<String>, String)> {
    let params = parameters(func)
        .iter()
        .map(|p| {
            Some(format!(
                "{}:{}",
                to_camel_case(&p.name),
                param_type(&p.ty, prefix)?
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some((params, return_type(func.ret.as_deref(), prefix)?))
}

/// The functions, modules, and types emitted into `flight._js`. Later generators use these names
/// to select public dispatch branches and avoid rewriting modules and types.
pub struct RustJsNames {
    pub functions: BTreeSet<String>,
    pub node_types: BTreeSet<String>,
    pub modules: BTreeSet<String>,
    pub types: BTreeSet<String>,
}

pub type SdkExports = BTreeMap<String, BTreeSet<String>>;

pub fn read_sdk_exports(out_dir: &Path) -> SdkExports {
    let filename = out_dir.join("flight/esm/exports.json");
    let exports: serde_json::Value = serde_json::from_reader(
        fs::File::open(filename).expect("missing Flight SDK export inventory"),
    )
    .expect("invalid Flight SDK export inventory");
    exports
        .as_array()
        .expect("expected a Flight SDK package list")
        .iter()
        .map(|entry| {
            let specifier = entry["specifier"]
                .as_str()
                .expect("expected an SDK specifier");
            let names = entry["values"]
                .as_array()
                .expect("expected SDK value exports")
                .iter()
                .map(|value| {
                    value["name"]
                        .as_str()
                        .expect("expected a value export name")
                        .to_string()
                })
                .collect();
            (specifier.to_string(), names)
        })
        .collect()
}

fn sdk_specifier(crate_dir: &str) -> String {
    format!(
        "@flighthq/{}",
        crate_dir.strip_prefix("flight-").unwrap_or(crate_dir)
    )
}

pub const HOST_FACADES: &[(&str, &str)] = &[
    ("HostApp", include_str!("host_app.hx.in")),
    ("HostWeb", include_str!("host_web.hx.in")),
    ("HostElectron", include_str!("host_electron.hx.in")),
    ("HostTauri", include_str!("host_tauri.hx.in")),
    ("HostCapacitor", include_str!("host_capacitor.hx.in")),
];

pub fn generate(
    exports: &[CrateExports],
    out_dir: &Path,
    ffi_surface: Option<&FfiSurface>,
    node_types: &BTreeMap<String, NodeKind>,
    sdk_exports: Option<&SdkExports>,
) -> RustJsNames {
    let js_dir = out_dir.join("flight").join("_js");
    let fn_dir = js_dir.join("_fn");
    fs::create_dir_all(&fn_dir).unwrap();
    for (module, source) in HOST_FACADES {
        write_if_changed(&out_dir.join("flight").join(format!("{module}.hx")), source);
    }
    if has_byte_results(exports) {
        write_if_changed(
            &js_dir.join(format!("{BYTE_RESULT_TYPE}.hx")),
            &byte_result_base_source(PKG),
        );
    }
    let mut types = BTreeSet::new();
    for package in exports {
        for func in &package.fns {
            collect_opaque_types(func, &mut types);
        }
        for s in &package.structs {
            types.insert(s.name.clone());
        }
    }
    types.extend(node_types.keys().cloned());
    let structs = build_struct_map(exports);
    let methods = build_type_methods(exports, &types);
    let mut functions = BTreeSet::new();
    let mut modules = BTreeSet::new();
    for package in exports {
        let specifier = sdk_specifier(&package.dir_name);
        for func in &package.fns {
            if has_ffi_function(&func.name, ffi_surface)
                && func.source_name.as_deref().is_none_or(|source| {
                    sdk_exports.is_none_or(|exports| {
                        exports
                            .get(&specifier)
                            .is_some_and(|names| names.contains(&sdk_name(source)))
                    })
                })
                && signature(func, "").is_some()
            {
                functions.insert(func.name.clone());
            }
        }
    }
    for ty in &types {
        let content = emit_type(
            ty,
            structs.get(ty.as_str()).copied(),
            methods.get(ty).map(|v| v.as_slice()).unwrap_or(&[]),
            &functions,
            node_types.get(ty).copied(),
        );
        write_if_changed(&js_dir.join(format!("{ty}.hx")), &content);
    }
    for package in exports {
        let module = crate_dir_to_module(&package.dir_name, &types);
        let mut content = format!(
            "package {PKG}._fn;\n\n@:jsRequire(\"{}\")\nextern class {module} {{\n",
            sdk_specifier(&package.dir_name)
        );
        let mut count = 0;
        for func in &package.fns {
            if !functions.contains(&func.name) {
                continue;
            }
            if let Some(decl) = emit_function(func) {
                content.push_str(&decl);
                count += 1;
            }
        }
        content.push_str("}\n");
        if count > 0 {
            write_if_changed(&fn_dir.join(format!("{module}.hx")), &content);
            modules.insert(module);
        }
    }
    eprintln!(
        "wrote JavaScript ESM bindings for {} packages and {} types",
        exports.len(),
        types.len()
    );
    if has_byte_results(exports) {
        types.insert(BYTE_RESULT_TYPE.to_string());
    }
    return RustJsNames {
        functions,
        node_types: node_types.keys().cloned().collect(),
        modules,
        types,
    };
}

fn emit_function(func: &ParsedFn) -> Option<String> {
    let (params, ret) = signature(func, &format!("{PKG}."))?;
    let name = to_camel_case(&func.name);
    let params = params.join(", ");
    if let Some(source_name) = &func.source_name {
        let js_name = sdk_name(source_name);
        Some(format!(
            "\t@:native(\"{js_name}\")\n\tpublic static function {name}({params}):{ret};\n"
        ))
    } else {
        // Box/CString free helpers exist solely for native ownership. JS objects are GC-managed.
        Some(format!(
            "\t/** Native allocation release is unnecessary on JavaScript. */\n\tpublic static inline function {name}({params}):Void {{}}\n"
        ))
    }
}

fn sdk_name(source_name: &str) -> String {
    // These public SDK exports use legacy acronym spellings.
    match source_name {
        "decode_utf8" => "decodeUTF8".into(),
        "encode_utf8" => "encodeUTF8".into(),
        "get_closest_point_between_ray3ds" => "getClosestPointBetweenRay3Ds".into(),
        "hit_test_node2ds_shape" => "hitTestNode2DsShape".into(),
        _ => flight_compiler::typescript_item_name(source_name),
    }
}

fn emit_type(
    ty: &str,
    parsed: Option<&ParsedStruct>,
    methods: &[TypeMethod<'_>],
    functions: &BTreeSet<String>,
    node_kind: Option<NodeKind>,
) -> String {
    let mut out = format!("package {PKG};\n\nabstract {ty}(Dynamic) {{\n");
    if node_kind.is_some() {
        emit_node_field(&mut out, "name", "Null<String>", false);
    }
    if matches!(node_kind, Some(NodeKind::Node2D | NodeKind::Node3D)) {
        emit_node_field(&mut out, "alpha", "Float", true);
        emit_node_field(&mut out, "visible", "Bool", true);
    }
    if node_kind == Some(NodeKind::Node2D) {
        emit_node_field(&mut out, "blendMode", "Null<String>", true);
    }
    if let Some(parsed) = parsed {
        for field in &parsed.fields {
            if node_kind.is_some()
                && matches!(
                    field.name.as_str(),
                    "name" | "alpha" | "visible" | "blend_mode"
                )
            {
                continue;
            }
            let haxe_name = to_camel_case(&field.name);
            let js_name = flight_compiler::typescript_item_name(&field.name);
            let member = if haxe_name.strip_suffix('_') == Some(js_name.as_str()) {
                format!("this[{js_name:?}]")
            } else {
                format!("this.{js_name}")
            };
            let t = scalar_to_haxe(&field.ty);
            writeln!(out, "\tpublic var {haxe_name}(get, set):{t};").unwrap();
            writeln!(
                out,
                "\tinline function get_{haxe_name}():{t} return untyped {member};"
            )
            .unwrap();
            writeln!(
                out,
                "\tinline function set_{haxe_name}(value:{t}):{t} return untyped {member} = value;"
            )
            .unwrap();
        }
    }
    let mut seen = BTreeSet::new();
    for tm in methods {
        if !functions.contains(&tm.func.name) {
            continue;
        }
        let Some(name) = derive_method_name(&tm.func.name, ty) else {
            continue;
        };
        if !seen.insert(name.clone()) {
            continue;
        }
        // As on HashLink and C++, tuple results are exposed only by the module-level dispatch
        // function, which returns the `{ _0, _1, ... }` structure on every target.
        if matches!(
            tm.func.ret.as_deref().and_then(classify_return),
            Some(ReturnKind::Tuple(_) | ReturnKind::OptionTuple(_))
        ) {
            continue;
        }
        let Some((params, ret)) = signature(tm.func, &format!("{PKG}.")) else {
            continue;
        };
        let receiver = find_self_param(tm.func, ty);
        let mut decl = Vec::new();
        let mut args = Vec::new();
        for (index, param) in tm.func.params.iter().enumerate() {
            if Some(index) == receiver {
                args.push("cast this".to_string());
            } else {
                decl.push(params[index].clone());
                args.push(to_camel_case(&param.name));
            }
        }
        let static_kw = if receiver.is_none() { "static " } else { "" };
        let ret_kw = if ret == "Void" { "" } else { "return " };
        writeln!(
            out,
            "\t{static_kw}inline public function {name}({}):{ret} {{",
            decl.join(", ")
        )
        .unwrap();
        writeln!(
            out,
            "\t\t{ret_kw}{PKG}._fn.{}.{}({});",
            tm.module,
            to_camel_case(&tm.func.name),
            args.join(", ")
        )
        .unwrap();
        writeln!(out, "\t}}").unwrap();
    }
    out.push_str("}\n");
    out
}

fn emit_node_field(out: &mut String, name: &str, ty: &str, appearance: bool) {
    let invalidate = if appearance {
        " flight.Node.invalidateNodeAppearance(cast this);"
    } else {
        ""
    };
    writeln!(out, "\tpublic var {name}(get, set):{ty};").unwrap();
    writeln!(
        out,
        "\tinline function get_{name}():{ty} return untyped this.{name};"
    )
    .unwrap();
    writeln!(out, "\tinline function set_{name}(value:{ty}):{ty} {{ untyped this.{name} = value;{invalidate} return value; }}").unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::Param;
    fn sample() -> ParsedFn {
        ParsedFn {
            name: "hash_2d".into(),
            source_name: Some("hash_2d".into()),
            params: vec![
                Param {
                    name: "items".into(),
                    ty: "&[f32]".into(),
                },
                Param {
                    name: "callback".into(),
                    ty: "&dyn Fn(f32) -> f32".into(),
                },
            ],
            ret: Some("Option<u32>".into()),
        }
    }
    #[test]
    fn esm_uses_logical_arrays_callbacks_and_options() {
        let (params, ret) = signature(&sample(), "").unwrap();
        assert_eq!(params, ["items:Dynamic", "callback_:Dynamic"]);
        assert_eq!(ret, "Null<Int>");
    }
    #[test]
    fn esm_uses_compiler_acronym_names_and_preserved_generic_name() {
        let mut f = sample();
        f.name = "hash_2d__material".into();
        let text = emit_function(&f).unwrap();
        assert!(text.contains("@:native(\"hash2D\")"));
        assert!(!text.contains("flight_hash"));
    }
    #[test]
    fn esm_scalar_tuple_returns_the_typescript_array() {
        let function = crate::parse::random_gaussian_pair_fixture();
        let (params, ret) = signature(&function, "").unwrap();
        assert_eq!(
            params,
            [
                "random:Dynamic",
                "mean:Null<Float>",
                "standardDeviation:Null<Float>"
            ]
        );
        assert_eq!(ret, "Array<Float>");
        assert_eq!(
            tuple_struct_type(&["f32".into(), "u32".into()]),
            "{ _0:Float, _1:Int }"
        );
    }
    #[test]
    fn esm_optional_tuple_returns_the_nullable_typescript_array() {
        let mut function = crate::parse::random_gaussian_pair_fixture();
        function.ret = Some("Option<(f64, f64)>".into());
        assert_eq!(signature(&function, "").unwrap().1, "Null<Array<Float>>");
        function.ret = Some("Option<(i64, i64)>".into());
        assert!(signature(&function, "").is_none());
    }
    #[test]
    fn esm_native_free_is_a_gc_noop() {
        let mut f = sample();
        f.source_name = None;
        f.ret = None;
        assert!(emit_function(&f).unwrap().contains("):Void {}"));
    }
}
