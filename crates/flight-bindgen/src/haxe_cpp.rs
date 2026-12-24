use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::byte_result::{
    BYTE_RESULT_TYPE, NativeByteTarget, byte_result_accessor_externs, byte_result_base_source,
    byte_result_return, byte_result_subclass_source, get_byte_result_optional, has_byte_results,
};
use crate::described_extern::{NativeBackend, get_described_extern};
use crate::ffi_surface::{FfiSurface, FieldAccess};
use crate::haxe_common::{
    FLIGHT_NODE_ARRAY_TYPE, FLIGHT_NODE_POINTER_ARRAY_TYPE, FLIGHT_NODE_TYPE, NativeNodeTarget,
    TypeMethod, build_struct_map, build_type_methods, collect_opaque_types, crate_dir_to_module,
    derive_method_name, field_property_declaration, find_self_param, flight_node_array_source,
    flight_node_source, function_has_native_node, has_native_ffi_function,
    native_list_handle_parameter, native_node_function_return, native_node_parameter,
    native_node_return, native_node_type, native_optional_list_handle, native_signature_for,
    resolve_ffi_field_access, scalar_to_haxe, to_snake_case, tuple_element_storage,
    write_if_changed,
};
use crate::list_handle::{
    NATIVE_LIST_HANDLE_ELEMENTS, NativeListTarget, enforce_list_handle_families,
    list_handle_source, list_type, list_view_field_type, splice_owned_element_api, view_source,
    view_type,
};
use crate::parse::{
    CrateExports, ParamKind, ParsedFn, ParsedStruct, ReturnKind, StructField, classify_param,
    classify_return, to_camel_case,
};

const PKG: &str = "flight._cpp";

pub fn generate(crate_exports: &[CrateExports], out_dir: &Path, ffi_surface: Option<&FfiSurface>) {
    let cpp_dir = out_dir.join("flight").join("_cpp");
    let fn_dir = cpp_dir.join("_fn");
    fs::create_dir_all(&cpp_dir).unwrap();
    fs::create_dir_all(&fn_dir).unwrap();
    if has_byte_results(crate_exports) {
        write_if_changed(
            &cpp_dir.join(format!("{BYTE_RESULT_TYPE}.hx")),
            &byte_result_base_source(PKG),
        );
    }

    let mut all_opaque_types: BTreeSet<String> = BTreeSet::new();
    for crate_export in crate_exports {
        for func in &crate_export.fns {
            collect_opaque_types(func, &mut all_opaque_types);
        }
        for s in &crate_export.structs {
            all_opaque_types.insert(s.name.clone());
        }
    }
    if ffi_surface.is_some_and(|surface| {
        surface
            .c
            .values()
            .any(crate::ffi_surface::signature_has_native_node)
    }) {
        all_opaque_types.insert(FLIGHT_NODE_TYPE.to_string());
        all_opaque_types.insert(FLIGHT_NODE_ARRAY_TYPE.to_string());
        all_opaque_types.insert(FLIGHT_NODE_POINTER_ARRAY_TYPE.to_string());
    }

    let struct_map = build_struct_map(crate_exports);
    let list_elements: BTreeSet<String> = ffi_surface
        .map(|surface| {
            enforce_list_handle_families(crate_exports, surface, NATIVE_LIST_HANDLE_ELEMENTS).bound
        })
        .unwrap_or_default()
        .into_iter()
        .collect();
    all_opaque_types.extend(list_elements.iter().cloned());
    for element in &list_elements {
        let fields: Vec<(String, String)> = struct_map
            .get(element.as_str())
            .map(|parsed| {
                parsed
                    .fields
                    .iter()
                    .filter(|field| resolve_ffi_field_access(element, field, ffi_surface).get)
                    .filter_map(|field| {
                        list_view_field_type(&field.ty).map(|ty| (to_camel_case(&field.name), ty))
                    })
                    .collect()
            })
            .unwrap_or_default();
        write_if_changed(
            &cpp_dir.join(format!("{}.hx", list_type(element))),
            &list_handle_source(PKG, element, NativeListTarget::Cpp),
        );
        write_if_changed(
            &cpp_dir.join(format!("{}.hx", view_type(element))),
            &view_source(PKG, element, &fields, NativeListTarget::Cpp),
        );
    }
    let type_methods = build_type_methods(crate_exports, &all_opaque_types);

    let mut total_files = 0usize;
    let mut types_with_fields = 0usize;
    let mut types_with_methods = 0usize;
    let mut total_methods = 0usize;
    for ty in &all_opaque_types {
        let parsed_struct = struct_map.get(ty.as_str()).copied();
        let methods = type_methods.get(ty.as_str());
        let type_output = emit_type_file(
            ty,
            parsed_struct,
            methods.map(|v| v.as_slice()),
            ffi_surface,
        );
        let type_output = if list_elements.contains(ty) {
            splice_owned_element_api(&type_output, ty, NativeListTarget::Cpp).unwrap_or_else(|| {
                panic!("{ty}.hx has no _Ffi class or abstract to receive its owned create and free")
            })
        } else {
            type_output
        };
        let type_path = cpp_dir.join(format!("{ty}.hx"));
        write_if_changed(&type_path, &type_output);
        total_files += 1;
        if parsed_struct.is_some_and(|s| !s.fields.is_empty()) {
            types_with_fields += 1;
        }
        if let Some(m) = methods {
            if !m.is_empty() {
                types_with_methods += 1;
                total_methods += m.len();
            }
        }
    }

    let mut total_fns = 0usize;
    for crate_export in crate_exports {
        let module_name = crate_dir_to_module(&crate_export.dir_name, &all_opaque_types);
        let module_output = emit_module_file(&module_name, &crate_export.fns, ffi_surface);
        if !module_output.is_empty() {
            let module_path = fn_dir.join(format!("{module_name}.hx"));
            write_if_changed(&module_path, &module_output);
            total_fns += crate_export.fns.len();
            total_files += 1;
        }
    }

    eprintln!(
        "wrote {total_files} files ({total_fns} functions, {} types, {types_with_fields} with fields, {types_with_methods} with methods, {total_methods} methods) to {}",
        all_opaque_types.len(),
        cpp_dir.display()
    );
}

fn emit_type_file(
    ty: &str,
    parsed_struct: Option<&ParsedStruct>,
    methods: Option<&[TypeMethod<'_>]>,
    ffi_surface: Option<&FfiSurface>,
) -> String {
    if matches!(ty, "NodeFields" | "Node2DFields" | "Node3DFields") && ffi_surface.is_some() {
        return format!("package {PKG};\n\ntypedef {ty} = {FLIGHT_NODE_TYPE};\n");
    }
    if ty == FLIGHT_NODE_TYPE {
        return flight_node_source(PKG, NativeNodeTarget::Cpp);
    }
    if ty == FLIGHT_NODE_ARRAY_TYPE {
        return flight_node_array_source(PKG, NativeNodeTarget::Cpp);
    }
    if ty == FLIGHT_NODE_POINTER_ARRAY_TYPE {
        return format!(
            "package {PKG};\n\n@:unreflective\n@:native(\"FlightNode\")\nprivate extern class FlightNodePointerNative {{}}\n\nabstract {ty}(cpp.RawConstPointer<cpp.ConstStar<FlightNodePointerNative>>) {{}}\n"
        );
    }
    let mut output = String::new();
    writeln!(output, "package {PKG};").unwrap();
    writeln!(output).unwrap();

    let all_fields = parsed_struct.map(|s| &s.fields[..]).unwrap_or(&[]);
    let fields: Vec<_> = all_fields
        .iter()
        .filter_map(|f| {
            let access = resolve_ffi_field_access(ty, f, ffi_surface);
            return (access.get || access.set).then_some((f, access));
        })
        .collect();
    let method_strs = methods
        .map(|ms| emit_methods(ty, ms, ffi_surface))
        .unwrap_or_default();

    if fields.is_empty() && method_strs.is_empty() {
        writeln!(output, "abstract {ty}(cpp.Star<cpp.Void>) {{}}").unwrap();
        return output;
    }

    if !fields.is_empty() {
        emit_ffi_class(&mut output, ty, &fields, ffi_surface);
        writeln!(output).unwrap();
    }

    writeln!(output, "abstract {ty}(cpp.Star<cpp.Void>) {{").unwrap();

    let snake = to_snake_case(ty);
    for (field, access) in &fields {
        let haxe_ty = scalar_to_haxe(&field.ty);
        let haxe_name = to_camel_case(&field.name);
        let ffi_class = format!("{ty}_Ffi");
        let getter_self =
            get_accessor_self(&format!("flight_get_{snake}_{}", field.name), ffi_surface).1;
        let setter_self =
            get_accessor_self(&format!("flight_set_{snake}_{}", field.name), ffi_surface).1;

        writeln!(
            output,
            "\t{}",
            field_property_declaration(&haxe_name, haxe_ty, *access)
        )
        .unwrap();
        if access.get {
            writeln!(output).unwrap();
            writeln!(
                output,
                "\tinline function get_{haxe_name}():{haxe_ty} return {ffi_class}.get_{haxe_name}({getter_self});"
            )
            .unwrap();
        }
        if access.set {
            writeln!(output).unwrap();
            writeln!(
                output,
                "\tinline function set_{haxe_name}(value:{haxe_ty}):{haxe_ty} {{ {ffi_class}.set_{haxe_name}({setter_self}, value); return value; }}"
            )
            .unwrap();
        }
    }

    if !fields.is_empty() && !method_strs.is_empty() {
        writeln!(output).unwrap();
    }

    for method_str in &method_strs {
        writeln!(output, "{method_str}").unwrap();
    }

    writeln!(output, "}}").unwrap();
    output
}

// The record a field accessor reads or writes, as its C symbol declares it: the extern carrier, and the
// argument the abstract (an untyped handle) passes for it. A typed record pointer keeps its type, and
// the handle is converted with an explicit C++ cast, which is the only conversion C++ allows from
// `void *`.
fn get_accessor_self(symbol: &str, ffi_surface: Option<&FfiSurface>) -> (String, String) {
    let c_self = ffi_surface
        .and_then(|surface| surface.c.get(symbol))
        .and_then(|signature| signature.params.first());
    if let Some(c_self) = c_self
        && let Some(carrier) = crate::raw_extern::cpp_typed_param_carrier(c_self)
    {
        return (
            carrier,
            format!("untyped __cpp__(\"({c_self}){{0}}\", this)"),
        );
    }
    return ("cpp.Star<cpp.Void>".to_string(), "this".to_string());
}

fn emit_ffi_class(
    output: &mut String,
    ty: &str,
    fields: &[(&StructField, FieldAccess)],
    ffi_surface: Option<&FfiSurface>,
) {
    let snake = to_snake_case(ty);
    writeln!(output, "private extern class {ty}_Ffi {{").unwrap();
    for (field, access) in fields {
        let haxe_ty = scalar_to_haxe(&field.ty);
        let haxe_name = to_camel_case(&field.name);
        let getter_ffi = format!("flight_get_{snake}_{}", field.name);
        let setter_ffi = format!("flight_set_{snake}_{}", field.name);

        if access.get {
            let ptr = get_accessor_self(&getter_ffi, ffi_surface).0;
            writeln!(
                output,
                "\t@:native(\"{getter_ffi}\") static function get_{haxe_name}(ptr:{ptr}):{haxe_ty};"
            )
            .unwrap();
        }
        if access.set {
            let ptr = get_accessor_self(&setter_ffi, ffi_surface).0;
            writeln!(
                output,
                "\t@:native(\"{setter_ffi}\") static function set_{haxe_name}(ptr:{ptr}, value:{haxe_ty}):{haxe_ty};"
            )
            .unwrap();
        }
    }
    writeln!(output, "}}").unwrap();
}

fn emit_methods(
    ty: &str,
    methods: &[TypeMethod<'_>],
    ffi_surface: Option<&FfiSurface>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen_names: BTreeSet<String> = BTreeSet::new();

    for tm in methods {
        if !has_native_ffi_function(&tm.func.name, ffi_surface) {
            continue;
        }
        if function_has_native_node(tm.func, ffi_surface) {
            continue;
        }
        if let Some(method) = emit_one_method(ty, tm, ffi_surface) {
            let method_name = derive_method_name(&tm.func.name, ty).unwrap_or_default();
            if seen_names.insert(method_name) {
                out.push(method);
            }
        }
    }
    out
}

fn emit_one_method(
    ty: &str,
    tm: &TypeMethod<'_>,
    ffi_surface: Option<&FfiSurface>,
) -> Option<String> {
    let func = tm.func;
    let method_name = derive_method_name(&func.name, ty)?;
    let haxe_fn_name = to_camel_case(&func.name);

    let self_index = find_self_param(func, ty);
    let is_static = self_index.is_none();

    let mut method_params = Vec::new();
    let mut call_args = Vec::new();

    for (i, param) in func.params.iter().enumerate() {
        let kind = classify_param(&param.ty)?;

        if Some(i) == self_index {
            call_args.push("cast this".to_string());
        } else {
            let pname = to_camel_case(&param.name);
            match &kind {
                ParamKind::SliceConst(_)
                | ParamKind::SliceMut(_)
                | ParamKind::OptionSliceConst(_)
                | ParamKind::OptionSliceMut(_)
                | ParamKind::BoxSlice(_) => {
                    method_params.push(format!("{pname}:cpp.Star<cpp.Void>"));
                    method_params.push(format!("{pname}Len:Int"));
                    call_args.push(pname.clone());
                    call_args.push(format!("{pname}Len"));
                }
                ParamKind::FixedArrayConst(_, _) | ParamKind::FixedArrayMut(_, _) => {
                    method_params.push(format!("{pname}:cpp.Star<cpp.Void>"));
                    call_args.push(pname);
                }
                ParamKind::Closure | ParamKind::OptionClosure => {
                    method_params.push(format!("{pname}Fn:cpp.Star<cpp.Void>"));
                    method_params.push(format!("{pname}Ctx:cpp.Star<cpp.Void>"));
                    call_args.push(format!("{pname}Fn"));
                    call_args.push(format!("{pname}Ctx"));
                }
                _ => {
                    let haxe_ty = param_kind_to_haxe(&kind);
                    method_params.push(format!("{pname}:{haxe_ty}"));
                    call_args.push(pname);
                }
            }
        }
    }

    // Each call argument reaches the described extern at its own position. Where that extern takes a
    // typed pointer, the method takes the same carrier, and a typed record `this` (an untyped handle) is
    // converted with an explicit C++ cast: C++ converts no `void *` to a typed pointer implicitly.
    let c_params = ffi_surface.map(|surface| get_described_c_types(func, surface));
    if let Some(typed) = ffi_surface.and_then(|surface| get_facade_cpp_types(func, surface)) {
        for (index, (arg, carrier)) in call_args.iter_mut().zip(typed).enumerate() {
            let Some(carrier) = carrier else {
                continue;
            };
            if arg == "cast this" {
                if let Some(c_self) = c_params.as_ref().and_then(|params| params.get(index)) {
                    *arg = format!("untyped __cpp__(\"({c_self}){{0}}\", this)");
                }
                continue;
            }
            let untyped = format!("{arg}:cpp.Star<cpp.Void>");
            if let Some(param) = method_params.iter_mut().find(|param| **param == untyped) {
                *param = format!("{arg}:{carrier}");
                continue;
            }
            // An SDK abstract is an untyped handle in C++: it reaches a typed C pointer through an
            // explicit cast.
            let declared = format!("{arg}:");
            let is_abstract = method_params.iter().any(|param| {
                param.strip_prefix(&declared).is_some_and(|ty| {
                    ty.starts_with(&format!("{PKG}.")) && !is_typed_cpp_pointer(ty)
                })
            });
            if is_abstract
                && let Some(c_type) = c_params.as_ref().and_then(|params| params.get(index))
            {
                *arg = format!("untyped __cpp__(\"({c_type}){{0}}\", {arg})");
            }
        }
    }

    let ret_kind = match &func.ret {
        None => ReturnKind::Void,
        Some(ret_ty) => classify_return(ret_ty)?,
    };
    // Tuple results need out-parameter locals; the module-level dispatch function provides them.
    if matches!(ret_kind, ReturnKind::Tuple(_) | ReturnKind::OptionTuple(_)) {
        return None;
    }
    let byte_result = get_byte_result_optional(func);
    let haxe_ret = match byte_result {
        Some(true) => format!("Null<{PKG}.{BYTE_RESULT_TYPE}>"),
        Some(false) => format!("{PKG}.{BYTE_RESULT_TYPE}"),
        None => return_kind_to_haxe(&ret_kind),
    };

    let params_str = method_params.join(", ");
    let args_str = call_args.join(", ");
    let module = &tm.module;

    let call = format!("{PKG}._fn.{module}.{haxe_fn_name}({args_str})");
    let body = if let Some(optional) = byte_result {
        // The statement carries its own `;`; the method template appends another.
        byte_result_return(PKG, module, func, &call, optional)
            .trim_end_matches(';')
            .to_string()
    } else if matches!(ret_kind, ReturnKind::Void) {
        call
    } else {
        format!("return {call}")
    };

    let static_kw = if is_static { "static " } else { "" };

    Some(format!(
        "\t{static_kw}extern inline public function {method_name}({params_str}):{haxe_ret} {{\n\t\t{body};\n\t}}"
    ))
}

fn emit_module_file(
    module_name: &str,
    fns: &[ParsedFn],
    ffi_surface: Option<&FfiSurface>,
) -> String {
    let mut emitted: Vec<String> = Vec::new();
    let mut byte_results: Vec<String> = Vec::new();
    for func in fns {
        if !has_native_ffi_function(&func.name, ffi_surface) {
            continue;
        }
        if let Some(decl) = emit_function(func, ffi_surface) {
            emitted.push(decl);
            if let Some(optional) = get_byte_result_optional(func) {
                emitted.push(byte_result_accessor_externs(func, NativeByteTarget::Cpp));
                byte_results.push(byte_result_subclass_source(
                    func,
                    module_name,
                    NativeByteTarget::Cpp,
                    optional,
                ));
            }
        }
    }
    if emitted.is_empty() {
        return String::new();
    }

    let mut output = String::new();
    writeln!(output, "package {PKG}._fn;").unwrap();
    writeln!(output).unwrap();
    writeln!(output, "extern class {module_name} {{").unwrap();
    for decl in &emitted {
        writeln!(output, "{decl}").unwrap();
    }
    writeln!(output, "}}").unwrap();
    for byte_result in &byte_results {
        writeln!(output).unwrap();
        write!(output, "{byte_result}").unwrap();
    }
    output
}

pub(crate) fn emit_function(func: &ParsedFn, ffi_surface: Option<&FfiSurface>) -> Option<String> {
    let ffi_name = format!("flight_{}", func.name);
    let haxe_name = to_camel_case(&func.name);

    let backend = NativeBackend {
        name: "_cpp",
        package: PKG,
        param_type: &param_kind_to_haxe,
        return_type: &return_kind_to_haxe,
    };
    let described = get_described_extern(&backend, func, ffi_surface?)?;
    let haxe_params = described.params;
    let haxe_ret = described.ret;

    let params_str = haxe_params.join(", ");
    Some(format!(
        "\t@:native(\"{ffi_name}\")\n\tpublic static function {haxe_name}({params_str}):{haxe_ret};"
    ))
}

// The extern signature a `flight.<Name>` facade calls with, shaped from the Rust signature as the
// facade's own arguments are. It is never emitted: a facade has a native branch only when this agrees
// with the extern the C surface description gives.
pub(crate) fn get_facade_extern_signature(
    func: &ParsedFn,
    ffi_surface: Option<&FfiSurface>,
) -> Option<(Vec<String>, String)> {
    let mut haxe_params = Vec::new();
    let signature = native_signature_for(ffi_surface, func);
    let mut c_index = 0usize;
    for param in &func.params {
        let kind = classify_param(&param.ty)?;
        let pname = to_camel_case(&param.name);
        if let Some(element) = native_list_handle_parameter(ffi_surface, func, &mut c_index, &kind)
        {
            haxe_params.push(format!("{pname}:{PKG}.{}", list_type(&element)));
            continue;
        }
        if native_optional_list_handle(ffi_surface, func, &mut c_index, &kind) {
            haxe_params.push(format!("{pname}:cpp.Star<cpp.Void>"));
            continue;
        }
        if let Some(node) = native_node_parameter(signature, &mut c_index, &kind, &param.ty) {
            haxe_params.push(format!(
                "{pname}:{}",
                native_node_type(PKG, node.carrier, node.optional)
            ));
            if node.includes_len {
                haxe_params.push(format!("{pname}Len:Int"));
            }
            continue;
        }
        match &kind {
            ParamKind::SliceConst(_)
            | ParamKind::SliceMut(_)
            | ParamKind::OptionSliceConst(_)
            | ParamKind::OptionSliceMut(_)
            | ParamKind::BoxSlice(_) => {
                haxe_params.push(format!("{pname}:cpp.Star<cpp.Void>"));
                haxe_params.push(format!("{pname}Len:Int"));
            }
            ParamKind::FixedArrayConst(_, _) | ParamKind::FixedArrayMut(_, _) => {
                haxe_params.push(format!("{pname}:cpp.Star<cpp.Void>"));
            }
            ParamKind::Closure | ParamKind::OptionClosure => {
                haxe_params.push(format!("{pname}Fn:cpp.Star<cpp.Void>"));
                haxe_params.push(format!("{pname}Ctx:cpp.Star<cpp.Void>"));
            }
            // The synthesized string free takes back the owned `char *` a string return handed out.
            // It crosses as that mutable pointer: C++ will not pass a `const char *` for it.
            _ if param.ty == "Ref<CString>" => {
                haxe_params.push(format!("{pname}:cpp.RawPointer<cpp.Char>"));
            }
            _ => {
                let haxe_ty = param_kind_to_haxe(&kind);
                haxe_params.push(format!("{pname}:{haxe_ty}"));
            }
        }
    }

    let ret_kind = match &func.ret {
        None => ReturnKind::Void,
        Some(ty) => classify_return(ty)?,
    };
    let haxe_ret = native_node_return(signature, func.ret.as_deref())
        .map(|(carrier, optional)| native_node_type(PKG, carrier, optional))
        .or_else(|| native_node_function_return(signature))
        .unwrap_or_else(|| return_kind_to_haxe(&ret_kind));
    if let ReturnKind::Tuple(elements) | ReturnKind::OptionTuple(elements) = &ret_kind {
        for (index, element) in elements.iter().enumerate() {
            let storage = tuple_element_storage(element)?.1;
            haxe_params.push(format!("out{index}:cpp.RawPointer<{storage}>"));
        }
    }
    // The facade takes a typed pointer as the described extern types it (see `get_facade_cpp_types`),
    // so it calls with that carrier rather than an untyped one.
    if let Some(typed) = ffi_surface.and_then(|surface| get_facade_cpp_types(func, surface)) {
        for (param, carrier) in haxe_params.iter_mut().zip(typed) {
            let Some(carrier) = carrier else {
                continue;
            };
            if let Some((name, ty)) = param.split_once(':')
                && (ty == "cpp.Star<cpp.Void>" || ty.starts_with("flight._cpp."))
            {
                *param = format!("{name}:{carrier}");
            }
        }
    }
    return Some((haxe_params, haxe_ret));
}

/// For each parameter of the described hxcpp extern of `func`, in order, the typed pointer carrier it
/// takes, or `None` for any other parameter. A `flight.<Name>` facade passes its native arguments to
/// that extern position by position, so on hxcpp it declares each such argument with exactly this
/// carrier: C++ converts no untyped value to a typed C pointer.
pub(crate) fn get_facade_cpp_types(
    func: &ParsedFn,
    surface: &FfiSurface,
) -> Option<Vec<Option<String>>> {
    let backend = NativeBackend {
        name: "_cpp",
        package: PKG,
        param_type: &param_kind_to_haxe,
        return_type: &return_kind_to_haxe,
    };
    let described = get_described_extern(&backend, func, surface)?;
    return Some(
        described
            .params
            .iter()
            .map(|param| {
                let ty = param.split_once(':').map_or(param.as_str(), |(_, ty)| ty);
                return is_typed_cpp_pointer(ty).then(|| ty.to_string());
            })
            .collect(),
    );
}

/// The C type of each parameter of `func`'s described extern, in order, which an explicit C++ cast
/// names. The description covers host sections too, which the flat C map does not.
pub(crate) fn get_described_c_types(func: &ParsedFn, surface: &FfiSurface) -> Vec<String> {
    return surface
        .described
        .get(&format!("flight_{}", func.name))
        .map(|described| {
            described
                .params
                .iter()
                .map(|param| param.c_type.clone())
                .collect()
        })
        .unwrap_or_default();
}

/// Whether an hxcpp type is a pointer carrier that keeps its pointee type.
pub(crate) fn is_typed_cpp_pointer(ty: &str) -> bool {
    return ty.starts_with("cpp.RawPointer<")
        || ty.starts_with("cpp.RawConstPointer<")
        || ty.starts_with("cpp.Function<")
        || ty.starts_with("cpp.Star<flight._cpp.raw.types.")
        || ty.starts_with("cpp.ConstStar<flight._cpp.raw.types.");
}

// Whether the `flight.<Name>` facade can call this function's described extern: its Rust-shaped
// arguments cross as exactly the described parameter and return types.
pub(crate) fn has_facade_compatible_extern(func: &ParsedFn, surface: &FfiSurface) -> bool {
    let backend = NativeBackend {
        name: "_cpp",
        package: PKG,
        param_type: &param_kind_to_haxe,
        return_type: &return_kind_to_haxe,
    };
    let (Some(described), Some((params, ret))) = (
        get_described_extern(&backend, func, surface),
        get_facade_extern_signature(func, Some(surface)),
    ) else {
        return false;
    };
    let types = |params: &[String]| -> Vec<String> {
        return params
            .iter()
            .map(|param| {
                param
                    .split_once(':')
                    .map_or(param.clone(), |(_, ty)| ty.to_string())
            })
            .collect();
    };
    return described.ret == ret && types(&described.params) == types(&params);
}

fn param_kind_to_haxe(kind: &ParamKind) -> String {
    match kind {
        ParamKind::Scalar(ty) => scalar_to_haxe(ty).to_string(),
        ParamKind::RefConst(ty) | ParamKind::OptionRefConst(ty) => format!("{PKG}.{ty}"),
        ParamKind::RefMut(ty) | ParamKind::OptionRefMut(ty) => format!("{PKG}.{ty}"),
        ParamKind::ArcRef | ParamKind::ArcRefMut => "cpp.Star<cpp.Void>".to_string(),
        ParamKind::OptionF32 => "Single".to_string(),
        ParamKind::OptionF64 => "Float".to_string(),
        ParamKind::OptionI32 => "Int".to_string(),
        ParamKind::OptionBool => "Int".to_string(),
        ParamKind::StrRef
        | ParamKind::StringParam
        | ParamKind::OptionStr
        | ParamKind::OptionStringParam => "cpp.ConstCharStar".to_string(),
        ParamKind::SliceConst(_)
        | ParamKind::SliceMut(_)
        | ParamKind::OptionSliceConst(_)
        | ParamKind::OptionSliceMut(_) => "cpp.Star<cpp.Void>".to_string(),
        ParamKind::FixedArrayConst(_, _) | ParamKind::FixedArrayMut(_, _) => {
            "cpp.Star<cpp.Void>".to_string()
        }
        ParamKind::Enum(_) => "Int".to_string(),
        ParamKind::DynOpaque(_) => "cpp.Star<cpp.Void>".to_string(),
        ParamKind::DynMono(ty) => format!("{PKG}.{ty}"),
        ParamKind::VecMut(_) | ParamKind::VecConst(_) | ParamKind::VecOwned(_) => {
            "cpp.Star<cpp.Void>".to_string()
        }
        ParamKind::Closure | ParamKind::OptionClosure => "cpp.Star<cpp.Void>".to_string(),
        ParamKind::BoxSlice(_) => "cpp.Star<cpp.Void>".to_string(),
    }
}

fn return_kind_to_haxe(kind: &ReturnKind) -> String {
    match kind {
        ReturnKind::Void => "Void".to_string(),
        ReturnKind::Scalar(ty) => scalar_to_haxe(ty).to_string(),
        ReturnKind::Struct(ty) => format!("{PKG}.{ty}"),
        ReturnKind::StringReturn | ReturnKind::OptionString => "cpp.ConstCharStar".to_string(),
        ReturnKind::ArcRefReturn | ReturnKind::OptionArcRefReturn => {
            "cpp.Star<cpp.Void>".to_string()
        }
        ReturnKind::Enum(_) => "Int".to_string(),
        ReturnKind::VecReturn(_) | ReturnKind::OptionVecReturn(_) => {
            "cpp.Star<cpp.Void>".to_string()
        }
        ReturnKind::BoxSliceReturn(_) | ReturnKind::OptionBoxSliceReturn(_) => {
            "cpp.Star<cpp.Void>".to_string()
        }
        ReturnKind::FixedArrayReturn(_, _) => "cpp.Star<cpp.Void>".to_string(),
        ReturnKind::OptionStruct(ty) => format!("{PKG}.{ty}"),
        ReturnKind::Tuple(_) => "Void".to_string(),
        ReturnKind::OptionTuple(_) => "Bool".to_string(),
    }
}

#[cfg(test)]
mod cpp_tuple_tests {
    use super::*;
    use crate::parse::{random_gaussian_pair_fixture, random_gaussian_pair_surface};
    #[test]
    fn scalar_tuple_return_becomes_trailing_out_parameters() {
        assert_eq!(
            emit_function(
                &random_gaussian_pair_fixture(),
                Some(&random_gaussian_pair_surface(
                    "float",
                    "_REF(_F32)",
                    "void",
                    "_VOID"
                ))
            )
            .unwrap(),
            "\t@:native(\"flight_random_gaussian_pair\")\n\tpublic static function randomGaussianPair(randomFn:cpp.Function<cpp.RawPointer<cpp.Void>->cpp.Float32, cpp.abi.Abi>, randomCtx:cpp.Star<cpp.Void>, mean:Single, standardDeviation:Single, out0:cpp.RawPointer<cpp.Float32>, out1:cpp.RawPointer<cpp.Float32>):Void;"
        );
    }
    #[test]
    fn optional_tuple_returns_presence_with_the_same_out_parameters() {
        let mut function = random_gaussian_pair_fixture();
        function.ret = Some("Option<(f64, f64)>".into());
        let surface = random_gaussian_pair_surface("double", "_REF(_F64)", "bool", "_BOOL");
        let text = emit_function(&function, Some(&surface)).unwrap();
        assert!(
            text.ends_with(
                ", out0:cpp.RawPointer<cpp.Float64>, out1:cpp.RawPointer<cpp.Float64>):Bool;"
            ),
            "{text}"
        );
    }
    #[test]
    fn an_out_pointer_without_exact_width_storage_keeps_its_c_pointee() {
        let mut function = random_gaussian_pair_fixture();
        function.ret = Some("(i64, i64)".into());
        let surface = random_gaussian_pair_surface("int64_t", "_REF(_I64)", "void", "_VOID");
        let text = emit_function(&function, Some(&surface)).unwrap();
        assert!(
            text.ends_with(
                ", out0:cpp.RawPointer<cpp.Int64>, out1:cpp.RawPointer<cpp.Int64>):Void;"
            ),
            "{text}"
        );
    }
    #[test]
    fn native_accessors_bind_only_directions_with_accessor_shape() {
        let surface = crate::ffi_surface::FfiSurface {
            c: crate::ffi_surface::parse_ffi_header(
                "float flight_get_audio_bus_gain(void * arg0);\n\
                 float flight_set_audio_bus_gain(void * arg0, void * arg1, void * arg2, float arg3);\n\
                 bool flight_get_audio_bus_muted(void * arg0);\n\
                 bool flight_set_audio_bus_muted(void * arg0, bool arg1);\n\
                 float flight_get_audio_bus_pan(void * arg0, void * arg1);",
            ),
            hl: crate::ffi_surface::parse_hl_primitives(
                "DEFINE_PRIM(_F32, flight_get_audio_bus_gain, _BYTES);\n\
                 DEFINE_PRIM(_F32, flight_set_audio_bus_gain, _BYTES _BYTES _BYTES _F32);\n\
                 DEFINE_PRIM(_BOOL, flight_get_audio_bus_muted, _BYTES);\n\
                 DEFINE_PRIM(_BOOL, flight_set_audio_bus_muted, _BYTES _BOOL);\n\
                 DEFINE_PRIM(_F32, flight_get_audio_bus_pan, _BYTES _BYTES);",
            ),
            native_skips: BTreeSet::new(),
            host_sections: Default::default(),
            described: std::collections::BTreeMap::new(),
            omitted_field_accessors: std::collections::BTreeSet::new(),
        };
        let audio_bus = ParsedStruct {
            name: "AudioBus".into(),
            fields: ["gain", "muted", "pan"]
                .iter()
                .map(|name| crate::parse::StructField {
                    name: name.to_string(),
                    ty: if *name == "muted" { "bool" } else { "f32" }.into(),
                })
                .collect(),
        };
        let text = emit_type_file("AudioBus", Some(&audio_bus), None, Some(&surface));
        assert!(
            text.contains("public var gain(get, never):Single;"),
            "{text}"
        );
        assert!(
            text.contains("@:native(\"flight_get_audio_bus_gain\")"),
            "{text}"
        );
        assert!(!text.contains("flight_set_audio_bus_gain"), "{text}");
        assert!(!text.contains("function set_gain"), "{text}");
        assert!(text.contains("public var muted(get, set):Bool;"), "{text}");
        assert!(
            text.contains("@:native(\"flight_set_audio_bus_muted\")"),
            "{text}"
        );
        assert!(!text.contains("pan"), "{text}");
    }
    #[test]
    fn string_free_takes_the_owned_char_pointer_its_c_symbol_declares() {
        let free = crate::parse::ParsedFn {
            name: "free_string".into(),
            source_name: None,
            params: vec![crate::parse::Param {
                name: "ptr".into(),
                ty: "Ref<CString>".into(),
            }],
            ret: None,
        };
        let surface = crate::c_surface::build_fixture_surface(&[(
            "flight_free_string",
            "void",
            "_VOID",
            "void",
            &[("ptr", "char *", "_BYTES", "direct", "-")],
        )]);
        assert!(
            emit_function(&free, Some(&surface))
                .unwrap()
                .ends_with("freeString(ptr:cpp.RawPointer<cpp.Char>):Void;")
        );
    }
}
