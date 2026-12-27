// Emit native artifacts from the exact Rust C ABI surface, including generated accessors/frees.
// This belongs with flight-ffi, rather than a downstream Haxe-signature approximation.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;
use syn::visit::Visit;
use syn::{Expr, ExprCall, ExprMethodCall, FnArg, Item, ReturnType, Type};

struct Carrier {
    c: String,
    hl: String,
    signature: String,
}

const OWNERSHIP_DOC_PREFIX: &str = "flight-ffi ownership|";
const CONTRACT_DOC_PREFIX: &str = "flight-ffi contract|";
const BINDGEN_FIELD_DOC_PREFIX: &str = "flight-ffi bindgen-field|";
const LOWERING_DOC_PREFIX: &str = "flight-ffi lowering|";
// The C surface description: every exported C function with each C parameter and its return, the
// lowering the generator chose for each, and the Rust type a carrier stands for where its C type
// does not say. Bindings emit from this file, never from Rust.
const C_SURFACE_HEADER: &str = "flight-c-surface\t2\n";
const HASHLINK_FLOAT_PACK_THRESHOLD: usize = 6;

const UNIX_IPC_SCOPED_C_HANDLES: &[(&str, &str)] = &[
    (
        "FfiUnixIpcMessageSubscription",
        "FlightUnixIpcMessageSubscription",
    ),
    (
        "FfiUnixIpcInvokeRegistration",
        "FlightUnixIpcInvokeRegistration",
    ),
    (
        "FfiUnixIpcInvokeCompletion",
        "FlightUnixIpcInvokeCompletion",
    ),
];

const NATIVE_SHELL_SCOPED_C_HANDLES: &[(&str, &str)] = &[
    (
        "FfiNativeShellProcessCapabilityHandle",
        "FlightNativeShellProcessCapability",
    ),
    ("FfiNativeShellProcessHandle", "FlightNativeShellProcess"),
];

fn local_typed_c_handles() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        &[("FfiAssetByteAcquisition", "FlightAssetByteAcquisition")],
        &[("FfiNativeWindowHandle", "FlightNativeWindow")],
        &[("FfiNativeWakeHandle", "FlightNativeWake")],
        NATIVE_SHELL_SCOPED_C_HANDLES,
        &[("FfiUnixIpcTargetHandle", "FlightUnixIpcTarget")],
        &[("WgpuCustomDrawToken", "FlightWgpuCustomDrawHandle")],
        WGPU_CUSTOM_DRAW_RESOURCE_C_HANDLES,
        UNIX_IPC_SCOPED_C_HANDLES,
        crate::entity_node_seam::C_HANDLES,
        crate::gui_controller_seam::C_HANDLES,
        crate::json_registry_seam::C_HANDLES,
        crate::morph_binding_carriers::C_HANDLES,
        crate::node_material_data_list::C_HANDLES,
        crate::node_tween_seam::C_HANDLES,
        crate::resource_loader_seam::C_HANDLES,
        crate::skeleton_json_seam::C_HANDLES,
    ]
    .into_iter()
    .flatten()
    .copied()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OwnershipKind {
    OwnedReturn,
    OwnedCallback,
    OwnedOutput,
    Borrowed,
}

#[derive(Debug)]
struct Ownership {
    kind: OwnershipKind,
    free: Option<String>,
    owned_type: Option<String>,
    anchor: Option<String>,
}

fn function_ownership(function: &syn::ItemFn) -> Option<Ownership> {
    let mut ownership = None;
    for attribute in &function.attrs {
        if !attribute.path().is_ident("doc") {
            continue;
        }
        let syn::Meta::NameValue(meta) = &attribute.meta else {
            continue;
        };
        let Expr::Lit(literal) = &meta.value else {
            continue;
        };
        let syn::Lit::Str(value) = &literal.lit else {
            continue;
        };
        let value = value.value();
        let Some(payload) = value.strip_prefix(OWNERSHIP_DOC_PREFIX) else {
            continue;
        };
        assert!(
            ownership.is_none(),
            "duplicate ownership metadata on {}",
            function.sig.ident
        );
        let fields: Vec<_> = payload.split('|').collect();
        let parsed = match fields.as_slice() {
            ["owned-return", free, owned_type] => Ownership {
                kind: OwnershipKind::OwnedReturn,
                free: Some((*free).to_string()),
                owned_type: Some((*owned_type).to_string()),
                anchor: None,
            },
            ["owned-callback", free, owned_type] => Ownership {
                kind: OwnershipKind::OwnedCallback,
                free: Some((*free).to_string()),
                owned_type: Some((*owned_type).to_string()),
                anchor: None,
            },
            ["owned-output", free, owned_type] => Ownership {
                kind: OwnershipKind::OwnedOutput,
                free: Some((*free).to_string()),
                owned_type: Some((*owned_type).to_string()),
                anchor: None,
            },
            ["borrowed", anchor] => Ownership {
                kind: OwnershipKind::Borrowed,
                free: None,
                owned_type: None,
                anchor: Some((*anchor).to_string()),
            },
            _ => panic!(
                "malformed ownership metadata on {}: {value}",
                function.sig.ident
            ),
        };
        ownership = Some(parsed);
    }
    ownership
}

#[derive(Default)]
struct RawOwnerVisitor {
    allocations: usize,
}

impl<'ast> Visit<'ast> for RawOwnerVisitor {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(path) = &*call.func {
            if path
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "into_raw")
            {
                self.allocations += 1;
            }
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "into_raw" {
            self.allocations += 1;
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

// A callback parameter's C function-pointer type, `ret (*)(params)`; `name` places the declarator
// (`ret (*name)(params)`). HashLink still carries it as bytes and casts at the call.
fn bare_fn_c_type(function: &syn::TypeBareFn, name: &str, typed_scalar_pointers: bool) -> String {
    let inputs: Vec<String> = function
        .inputs
        .iter()
        .map(|input| {
            if typed_scalar_pointers {
                scalar_pointer_c_type(&input.ty).unwrap_or_else(|| carrier(&input.ty).c)
            } else {
                carrier(&input.ty).c
            }
        })
        .collect();
    let output = match &function.output {
        ReturnType::Default => "void".to_string(),
        ReturnType::Type(_, ty) => carrier(ty).c,
    };
    let inputs = if inputs.is_empty() {
        "void".to_string()
    } else {
        inputs.join(", ")
    };
    return format!("{output} (*{name})({inputs})");
}

// A callback parameter: a bare `extern "C" fn`, or an `Option` of one, which C sees as the same
// function-pointer type where NULL is `None` (Rust guarantees the null-pointer optimization).
fn callback_parameter(ty: &Type) -> Option<&syn::TypeBareFn> {
    match ty {
        Type::BareFn(function) => Some(function),
        Type::Path(path) => {
            let last = path.path.segments.last()?;
            if last.ident != "Option" {
                return None;
            }
            let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
                return None;
            };
            match args.args.first() {
                Some(syn::GenericArgument::Type(Type::BareFn(function))) => Some(function),
                _ => None,
            }
        }
        _ => None,
    }
}

fn carrier(ty: &Type) -> Carrier {
    match ty {
        Type::Ptr(pointer) => {
            if let Type::Ptr(inner) = &*pointer.elem {
                let pointee = match &*inner.elem {
                    Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
                    _ => None,
                };
                // `c_char` pointees are arrays of borrowed C strings (`&[&str]` parameters).
                // Built-in handle pointees (`FfiBuiltin*`) are arrays of borrowed SDK statics,
                // spelled in C by their `FlightBuiltin*` names.
                let builtin = pointee
                    .as_deref()
                    .filter(|name| name.starts_with("FfiBuiltin"))
                    .map(|name| name.replacen("Ffi", "Flight", 1));
                let pointee = match (pointee.as_deref(), builtin.as_deref()) {
                    (_, Some(builtin)) => builtin,
                    (Some("c_void"), _) => "void",
                    (Some("c_char"), _) => "char",
                    (Some("FlightNode"), _) => "FlightNode",
                    _ => panic!("unsupported pointer-to-pointer ABI"),
                };
                let inner_const = if inner.const_token.is_some() {
                    "const "
                } else {
                    ""
                };
                let pointer_const = if pointer.const_token.is_some() {
                    " const"
                } else {
                    ""
                };
                return Carrier {
                    c: format!("{inner_const}{pointee} *{pointer_const} *"),
                    hl: "vbyte *".into(),
                    signature: "_BYTES".into(),
                };
            }
            let is_shape_bounds_vtable = matches!(
                &*pointer.elem,
                Type::Path(p)
                    if p.path.segments.last().is_some_and(|segment| {
                        segment.ident == "FfiShapeBoundsContextVTable"
                    })
            );
            let is_signal_payload_ref = matches!(
                &*pointer.elem,
                Type::Path(p)
                    if p.path.segments.last().is_some_and(|segment| {
                        segment.ident == "FfiSignalPayloadRef"
                    })
            );
            let opaque_name = match &*pointer.elem {
                Type::Path(path) => path.path.segments.last().and_then(|segment| {
                    matches!(
                        segment.ident.to_string().as_str(),
                        "FlightNode" | "FlightNodeArray"
                    )
                    .then(|| segment.ident.to_string())
                }),
                _ => None,
            };
            let is_char = matches!(&*pointer.elem, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "c_char"));
            // The borrow-erased pass handle is the one opaque SDK carrier C sees by name, so a pass
            // cannot be passed where a state or target is expected.
            let is_render_pass_handle = matches!(
                &*pointer.elem,
                Type::Path(p)
                    if p.path.segments.last().is_some_and(|segment| {
                        segment.ident == "FfiWgpuRenderPassHandle"
                    })
            );
            // A native host handle is named too, so a host cannot be passed for any other carrier.
            let host_handle = match &*pointer.elem {
                Type::Path(path) => path.path.segments.last().and_then(|segment| {
                    crate::host_seam::HOST_FEATURES
                        .iter()
                        .find(|feature| segment.ident == feature.handle)
                }),
                _ => None,
            };
            let caller_wgpu_record = match &*pointer.elem {
                Type::Path(path) => path.path.segments.last().and_then(|segment| {
                    match segment.ident.to_string().as_str() {
                        "FlightNativeWindowDescriptor" => Some("FlightNativeWindowDescriptor"),
                        "FlightCallerWgpuOptions" => Some("FlightCallerWgpuOptions"),
                        _ => None,
                    }
                }),
                _ => None,
            };
            // A borrowed built-in renderer handle is its family's own opaque C type, never `void *`,
            // so it cannot be passed to an owned renderer's free or to another family's consumer.
            // A callable alias with a typed handle is its own opaque C struct, so one family's box
            // cannot be passed to another family's consumer or free.
            // A format registry is its entry's own opaque C struct, so registries of different
            // entries cannot stand in for one another.
            let typed_handle = match &*pointer.elem {
                Type::Path(path) => path.path.segments.last().and_then(|segment| {
                    if segment.ident == "KindMap"
                        && let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments
                        && let Some(syn::GenericArgument::Type(Type::Path(entry))) =
                            arguments.args.first()
                    {
                        return entry.path.segments.last().and_then(|entry| {
                            crate::function_values::get_typed_c_registry(&entry.ident.to_string())
                        });
                    }
                    crate::function_values::get_typed_c_handle(&segment.ident.to_string()).or_else(
                        || {
                            local_typed_c_handles()
                                .find(|(rust, _)| segment.ident == *rust)
                                .map(|(_, c)| c)
                        },
                    )
                }),
                _ => None,
            };
            let builtin_renderer = match &*pointer.elem {
                Type::Path(path) => path.path.segments.last().and_then(|segment| {
                    let name = segment.ident.to_string();
                    if name == "FfiGlEffectRunner" {
                        Some("FlightGlEffectRunner".to_string())
                    } else {
                        name.strip_prefix("FfiBuiltin")
                            .map(|rest| format!("FlightBuiltin{rest}"))
                    }
                }),
                _ => None,
            };
            // HashLink carries it as its family's own abstract type rather than erased bytes, so a
            // Haxe caller cannot pass it to another family or to an owned free without a cast.
            // A typed handle (a callable alias's box or a format registry) is an abstract of its own
            // too, so Haxe refuses one family's handle where another's is expected, as C does.
            if let Some(name) = builtin_renderer.or_else(|| typed_handle.map(str::to_string)) {
                let c = if pointer.const_token.is_some() {
                    format!("const {name} *")
                } else {
                    format!("{name} *")
                };
                return Carrier {
                    hl: c.clone(),
                    c,
                    signature: format!("_ABSTRACT({name})"),
                };
            }
            let c = if let Some(name) = typed_handle {
                if pointer.const_token.is_some() {
                    format!("const {name} *")
                } else {
                    format!("{name} *")
                }
            } else if is_render_pass_handle {
                "FlightWgpuRenderPassHandle *".to_string()
            } else if let Some(feature) = host_handle {
                format!("{} *", feature.c_handle)
            } else if let Some(record) = caller_wgpu_record {
                if pointer.const_token.is_some() {
                    format!("const {record} *")
                } else {
                    format!("{record} *")
                }
            } else if is_signal_payload_ref {
                if pointer.const_token.is_some() {
                    "const FlightSignalPayloadRef *".to_string()
                } else {
                    "FlightSignalPayloadRef *".to_string()
                }
            } else if is_shape_bounds_vtable {
                if pointer.const_token.is_some() {
                    "const FlightShapeBoundsContextVTable *".to_string()
                } else {
                    "FlightShapeBoundsContextVTable *".to_string()
                }
            } else if let Some(name) = opaque_name {
                if pointer.const_token.is_some() {
                    format!("const {name} *")
                } else {
                    format!("{name} *")
                }
            } else if is_char {
                if pointer.const_token.is_some() {
                    "const char *".to_string()
                } else {
                    "char *".to_string()
                }
            } else if pointer.const_token.is_some()
                && matches!(&*pointer.elem, Type::Path(path) if path.path.segments.last().is_some_and(|part| part.ident == "HostFileSystemCapability"))
            {
                "const void *".to_string()
            } else {
                // Expose SDK pointers as opaque C carriers, matching the generated Haxe handles.
                "void *".to_string()
            };
            Carrier {
                c,
                hl: "vbyte *".into(),
                signature: "_BYTES".into(),
            }
        }
        Type::BareFn(_) => Carrier {
            c: "void *".into(),
            hl: "vbyte *".into(),
            signature: "_BYTES".into(),
        },
        Type::Path(p) => {
            let last = p.path.segments.last().unwrap();
            if last.ident == "Option" {
                let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
                    panic!("Option ABI");
                };
                let Some(syn::GenericArgument::Type(Type::BareFn(_))) = args.args.first() else {
                    panic!("unsupported Option ABI");
                };
                return Carrier {
                    c: "void *".into(),
                    hl: "vbyte *".into(),
                    signature: "_BYTES".into(),
                };
            }
            let (c, hl, signature) = match last.ident.to_string().as_str() {
                "f32" => ("float", "float", "_F32"),
                "f64" => ("double", "double", "_F64"),
                "bool" => ("bool", "bool", "_BOOL"),
                "i8" => ("int8_t", "int", "_I32"),
                "u8" => ("uint8_t", "int", "_I32"),
                "i16" => ("int16_t", "int", "_I32"),
                "u16" => ("uint16_t", "int", "_I32"),
                "i32" => ("int32_t", "int", "_I32"),
                "u32" => ("uint32_t", "int", "_I32"),
                "i64" => ("int64_t", "int64", "_I64"),
                "u64" => ("uint64_t", "int64", "_I64"),
                "isize" => ("intptr_t", "int", "_I32"),
                "usize" => ("size_t", "int", "_I32"),
                _ => panic!("unsupported ABI carrier {}", last.ident),
            };
            Carrier {
                c: c.into(),
                hl: hl.into(),
                signature: signature.into(),
            }
        }
        _ => panic!("unsupported generated ABI type"),
    }
}

fn scalar_pointer_c_type(ty: &Type) -> Option<String> {
    let Type::Ptr(pointer) = ty else {
        return None;
    };
    let Type::Path(path) = &*pointer.elem else {
        return None;
    };
    let scalar = match path.path.segments.last()?.ident.to_string().as_str() {
        "f32" => "float",
        "f64" => "double",
        "i8" => "int8_t",
        "u8" => "uint8_t",
        "i16" => "int16_t",
        "u16" => "uint16_t",
        "i32" => "int32_t",
        "u32" => "uint32_t",
        "i64" => "int64_t",
        "u64" => "uint64_t",
        "isize" => "intptr_t",
        "usize" => "size_t",
        "bool" => "bool",
        _ => return None,
    };
    return Some(if pointer.const_token.is_some() {
        format!("const {scalar} *")
    } else {
        format!("{scalar} *")
    });
}

// flight-ffi returns a scalar tuple through trailing `out_0`, `out_1`, ... `*mut scalar` parameters.
// C sees each as its exact scalar pointer (`size_t *` for `usize`). HashLink passes the elements
// it can reference as `hl.Ref<T>` (`_REF`); that element set matches flight-bindgen's
// `tuple_element_storage`. Any other scalar element keeps the opaque `_BYTES` HashLink carrier,
// which the shim casts to the exact C pointer, and flight-bindgen declares no Haxe extern for it.
fn tuple_out_carrier(name: &str, ty: &Type) -> Option<Carrier> {
    let index = name.strip_prefix("out_")?;
    if index.is_empty() || !index.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let Type::Ptr(pointer) = ty else {
        panic!("tuple output {name} must be a pointer");
    };
    assert!(
        pointer.mutability.is_some(),
        "tuple output {name} must be a mutable pointer"
    );
    return Some(
        scalar_ref_carrier(ty)
            .unwrap_or_else(|| panic!("tuple output {name} must point to a scalar")),
    );
}

// A scalar output that HashLink can carry as `hl.Ref<T>`. The C declaration keeps the exact scalar
// pointer too, so hxcpp can bind it as `cpp.RawPointer<T>` instead of erasing it to `void *`.
fn scalar_ref_carrier(ty: &Type) -> Option<Carrier> {
    let Type::Ptr(pointer) = ty else {
        return None;
    };
    if pointer.mutability.is_none() {
        return None;
    }
    let Type::Path(path) = &*pointer.elem else {
        return None;
    };
    let element = path.path.segments.last().unwrap().ident.to_string();
    let (c, hl, signature) = match element.as_str() {
        "f32" => ("float *", "float *", "_REF(_F32)"),
        "f64" => ("double *", "double *", "_REF(_F64)"),
        "i32" => ("int32_t *", "int *", "_REF(_I32)"),
        "u32" => ("uint32_t *", "int *", "_REF(_I32)"),
        "u8" => ("uint8_t *", "unsigned char *", "_REF(_I8)"),
        "u16" => ("uint16_t *", "unsigned short *", "_REF(_I16)"),
        "bool" => ("bool *", "bool *", "_REF(_BOOL)"),
        _ => {
            return scalar_pointer_c_type(ty).map(|c| {
                return Carrier {
                    c,
                    hl: "vbyte *".into(),
                    signature: "_BYTES".into(),
                };
            });
        }
    };
    return Some(Carrier {
        c: c.into(),
        hl: hl.into(),
        signature: signature.into(),
    });
}

fn function_parameter_count(function: &syn::ItemFn) -> usize {
    return function.sig.inputs.len();
}

fn returns_bool(function: &syn::ItemFn) -> bool {
    return function_return(function).is_some_and(|ty| type_fingerprint(ty) == "bool");
}

fn const_pointer_pointee(function: &syn::ItemFn, index: usize) -> Option<String> {
    let pointer = pointer_type(function_param(function, index))?;
    if pointer.const_token.is_none() {
        return None;
    }
    return Some(type_fingerprint(&pointer.elem));
}

fn mutable_pointer_pointee(function: &syn::ItemFn, index: usize) -> Option<String> {
    let pointer = pointer_type(function_param(function, index))?;
    if pointer.mutability.is_none() {
        return None;
    }
    return Some(type_fingerprint(&pointer.elem));
}

// The generated ABI gives every `Option<scalar>` field four companions. Recognize the complete
// family from the Rust signatures before choosing a typed HashLink reference for the getter: a
// similarly named one-off function must not silently acquire a different ABI.
fn optional_scalar_getters(file: &syn::File) -> std::collections::BTreeSet<String> {
    let functions: BTreeMap<String, &syn::ItemFn> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(function) => Some((function.sig.ident.to_string(), function)),
            _ => None,
        })
        .collect();
    let mut getters = std::collections::BTreeSet::new();
    for (name, get) in &functions {
        let Some(suffix) = name.strip_prefix("flight_get_") else {
            continue;
        };
        let Some(has) = functions.get(&format!("flight_has_{suffix}")) else {
            continue;
        };
        let Some(clear) = functions.get(&format!("flight_clear_{suffix}")) else {
            continue;
        };
        let Some(set) = functions.get(&format!("flight_set_{suffix}")) else {
            continue;
        };
        if ![get, has, clear, set]
            .iter()
            .all(|function| returns_bool(function))
            || function_parameter_count(get) != 2
            || function_parameter_count(has) != 1
            || function_parameter_count(clear) != 1
            || function_parameter_count(set) != 2
        {
            continue;
        }
        let Some(owner) = const_pointer_pointee(get, 0) else {
            continue;
        };
        if const_pointer_pointee(has, 0).as_deref() != Some(owner.as_str())
            || mutable_pointer_pointee(clear, 0).as_deref() != Some(owner.as_str())
            || mutable_pointer_pointee(set, 0).as_deref() != Some(owner.as_str())
        {
            continue;
        }
        let out = function_param(get, 1);
        let Some(out_scalar) = mutable_pointer_pointee(get, 1) else {
            continue;
        };
        let Some(out_carrier) = scalar_ref_carrier(out) else {
            continue;
        };
        if out_carrier.signature == "_BYTES"
            || type_fingerprint(function_param(set, 1)) != out_scalar
        {
            continue;
        }
        getters.insert((*name).clone());
    }
    return getters;
}

// Every `FfiImportDiagnosticList` pointer comes from the one constructor: helpers that mutate or
// release the list take it `*mut`, readers take it `*const`, and a wrapper borrows at most one list.
fn validate_import_diagnostic_list(file: &syn::File) {
    let list_type = "FfiImportDiagnosticList";
    let mut seen = Vec::new();
    for item in &file.items {
        let Item::Fn(function) = item else {
            continue;
        };
        let name = function.sig.ident.to_string();
        if name == "flight_create_import_diagnostic_list" {
            let pointer = function_return(function)
                .and_then(pointer_type)
                .expect("flight_create_import_diagnostic_list must return a list pointer");
            assert!(
                pointer.mutability.is_some() && type_fingerprint(&pointer.elem) == list_type,
                "flight_create_import_diagnostic_list must return an owned *mut {list_type}"
            );
            seen.push(name);
            continue;
        }
        let lists: Vec<_> = function
            .sig
            .inputs
            .iter()
            .filter_map(|argument| match argument {
                FnArg::Typed(parameter) => pointer_type(&parameter.ty),
                FnArg::Receiver(_) => None,
            })
            .filter(|pointer| type_fingerprint(&pointer.elem) == list_type)
            .collect();
        if lists.is_empty() || !name.starts_with("flight_") {
            continue;
        }
        assert_eq!(lists.len(), 1, "{name} borrows more than one {list_type}");
        let mutable = lists[0].mutability.is_some();
        if name.contains("_import_diagnostic_list") {
            let mutates = name == "flight_clear_import_diagnostic_list"
                || name == "flight_destroy_import_diagnostic_list";
            assert_eq!(
                mutable, mutates,
                "{name} has the wrong {list_type} mutability"
            );
            seen.push(name);
        } else {
            assert!(mutable, "{name} must borrow its {list_type} as *mut");
        }
    }
    seen.sort();
    assert_eq!(
        seen,
        [
            "flight_clear_import_diagnostic_list",
            "flight_create_import_diagnostic_list",
            "flight_destroy_import_diagnostic_list",
            "flight_get_import_diagnostic_list_detail_bool",
            "flight_get_import_diagnostic_list_detail_key",
            "flight_get_import_diagnostic_list_detail_kind",
            "flight_get_import_diagnostic_list_detail_length",
            "flight_get_import_diagnostic_list_detail_number",
            "flight_get_import_diagnostic_list_detail_string",
            "flight_get_import_diagnostic_list_kind",
            "flight_get_import_diagnostic_list_length",
            "flight_get_import_diagnostic_list_message",
            "flight_get_import_diagnostic_list_origin",
            "flight_get_import_diagnostic_list_severity",
        ],
        "{list_type} helper ABI changed"
    );
}

fn validate_vec_result_helpers(file: &syn::File) {
    let mut groups: BTreeMap<String, u8> = BTreeMap::new();
    for item in &file.items {
        let Item::Fn(function) = item else {
            continue;
        };
        let name = function.sig.ident.to_string();
        for (suffix, bit) in [("_result_len", 1), ("_result_get", 2), ("_result_free", 4)] {
            if let Some(root) = name.strip_suffix(suffix) {
                *groups.entry(root.to_string()).or_default() |= bit;
            }
        }
    }
    for (root, helpers) in groups {
        assert_eq!(
            helpers, 7,
            "incomplete Vec result helper set for {root}: mask {helpers}"
        );
    }
}

// `#[doc = "ffi-param <name>: <note>"]` attributes the generator writes for parameters whose
// ownership is not obvious from the pointer shape (a transferred box, a cloned Ref handle).
fn get_param_ownership_notes(function: &syn::ItemFn) -> BTreeMap<String, String> {
    let mut notes = BTreeMap::new();
    for attribute in &function.attrs {
        let syn::Meta::NameValue(meta) = &attribute.meta else {
            continue;
        };
        if !meta.path.is_ident("doc") {
            continue;
        }
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) = &meta.value
        else {
            continue;
        };
        let text = text.value();
        if let Some((name, note)) = text
            .strip_prefix("ffi-param ")
            .and_then(|rest| rest.split_once(": "))
        {
            notes.insert(name.to_string(), note.to_string());
        }
    }
    return notes;
}

// How the generator lowered a wrapper: each C parameter it claimed, by name, with the lowering and
// the Rust parameter it carries, and the return's lowering. A claim naming a C parameter the final
// wrapper does not have is stale and refused.
#[derive(Default)]
struct FunctionLowering {
    params: BTreeMap<String, (String, String)>,
    ret: Option<String>,
    // Callback parameters whose generator declares their scalar pointer arguments by exact type.
    typed_callbacks: BTreeSet<String>,
    // The enum each Rust parameter (or `return`) that crosses as an enum discriminant names.
    enum_types: BTreeMap<String, String>,
    // The Rust type a C parameter stands for, by C name, where its generator states one (the
    // fixed-length array an out-array return writes, or `return` for an untyped pointer return).
    types: BTreeMap<String, String>,
    // The C parameter a borrowed return borrows from, when the generator states it.
    lender: Option<String>,
    // Each function-pointer parameter, by C name, with the argument of its own signature that
    // receives the caller's context.
    contexts: BTreeMap<String, usize>,
    // Each vtable parameter, by C name, with every function-pointer member of its struct: (member,
    // C function type, the argument that receives the caller's context).
    members: BTreeMap<String, Vec<(String, String, usize)>>,
    // Each function-pointer parameter's pointer arguments the C type erases to `void *`, by C name
    // then argument index, with the Rust type each points at.
    payloads: BTreeMap<String, BTreeMap<usize, String>>,
    // Output parameters whose written value the caller owns, by C name, with the function that
    // releases it.
    releases: BTreeMap<String, String>,
}

fn get_function_lowering(function: &syn::ItemFn) -> FunctionLowering {
    let mut lowering = FunctionLowering::default();
    for attribute in &function.attrs {
        let syn::Meta::NameValue(meta) = &attribute.meta else {
            continue;
        };
        if !meta.path.is_ident("doc") {
            continue;
        }
        let Expr::Lit(literal) = &meta.value else {
            continue;
        };
        let syn::Lit::Str(value) = &literal.lit else {
            continue;
        };
        let value = value.value();
        let Some(payload) = value.strip_prefix(LOWERING_DOC_PREFIX) else {
            continue;
        };
        let fields: Vec<_> = payload.split('|').collect();
        match fields.as_slice() {
            ["param", rust, kind, c_names] => {
                for c_name in c_names.split(',').filter(|c_name| !c_name.is_empty()) {
                    let previous = lowering
                        .params
                        .insert(c_name.to_string(), (kind.to_string(), rust.to_string()));
                    assert!(
                        previous.is_none(),
                        "{} lowers C parameter {c_name} twice",
                        function.sig.ident
                    );
                }
            }
            ["enum", rust, name] => {
                lowering
                    .enum_types
                    .insert(rust.to_string(), name.to_string());
            }
            ["releases", c_name, free] => {
                assert!(
                    lowering
                        .releases
                        .insert(c_name.to_string(), free.to_string())
                        .is_none(),
                    "{} releases {c_name} twice",
                    function.sig.ident
                );
            }
            ["payload", c_name, index, ty] => {
                let index = index
                    .parse()
                    .unwrap_or_else(|_| panic!("{} payload index {index}", function.sig.ident));
                lowering
                    .payloads
                    .entry(c_name.to_string())
                    .or_default()
                    .insert(index, ty.to_string());
            }
            ["context", c_name, index] => {
                let index = index
                    .parse()
                    .unwrap_or_else(|_| panic!("{} context index {index}", function.sig.ident));
                lowering.contexts.insert(c_name.to_string(), index);
            }
            ["lends", c_name] => {
                assert!(
                    lowering.lender.replace(c_name.to_string()).is_none(),
                    "{} names two lenders",
                    function.sig.ident
                );
            }
            ["type", c_name, ty] => {
                lowering.types.insert(c_name.to_string(), ty.to_string());
            }
            ["typed-callback", c_name] => {
                lowering.typed_callbacks.insert(c_name.to_string());
            }
            ["return", kind] => {
                assert!(
                    lowering.ret.replace(kind.to_string()).is_none(),
                    "{} has two return lowerings",
                    function.sig.ident
                );
            }
            _ => panic!(
                "{} has malformed lowering metadata {payload}",
                function.sig.ident
            ),
        }
    }
    return lowering;
}

// A return that appends C parameters (out values, an out length, a completion callback) owns the
// unclaimed parameters it appended.
fn is_appending_return_lowering(kind: &str) -> bool {
    return matches!(
        kind,
        "out-values" | "out-array" | "borrowed-pointer-length" | "completion-callback"
    );
}

// The guard macro of the host section a wrapper belongs to, from its section tag.
fn get_function_section(function: &syn::ItemFn) -> Option<String> {
    return function.attrs.iter().find_map(|attribute| {
        let syn::Meta::NameValue(meta) = &attribute.meta else {
            return None;
        };
        if !meta.path.is_ident("doc") {
            return None;
        }
        let Expr::Lit(literal) = &meta.value else {
            return None;
        };
        let syn::Lit::Str(value) = &literal.lit else {
            return None;
        };
        return value
            .value()
            .strip_prefix(crate::host_seam::SECTION_DOC_PREFIX)
            .map(str::to_string);
    });
}

// Contract docs use an explicit prefix so ordinary implementation prose never leaks into the
// consumer ABI. Attribute order is source order, which keeps multiple contract lines stable.
fn get_function_contracts(function: &syn::ItemFn) -> Vec<String> {
    let mut contracts = Vec::new();
    for attribute in &function.attrs {
        let syn::Meta::NameValue(meta) = &attribute.meta else {
            continue;
        };
        if !meta.path.is_ident("doc") {
            continue;
        }
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) = &meta.value
        else {
            continue;
        };
        let value = text.value();
        let Some(contract) = value.strip_prefix(CONTRACT_DOC_PREFIX) else {
            continue;
        };
        assert!(
            !contract.contains('\n') && !contract.contains("*/"),
            "{} has a contract doc that cannot be emitted as one C comment",
            function.sig.ident
        );
        contracts.push(contract.to_string());
    }
    return contracts;
}

// A source-derived field owner and path that downstream bindgen can consume without guessing from
// a flattened symbol. This is emitted verbatim as a machine-readable C comment directly before
// the declaration; exactly one claim may describe a function.
fn get_bindgen_field(function: &syn::ItemFn) -> Option<String> {
    let mut field = None;
    for attribute in &function.attrs {
        let syn::Meta::NameValue(meta) = &attribute.meta else {
            continue;
        };
        if !meta.path.is_ident("doc") {
            continue;
        }
        let Expr::Lit(literal) = &meta.value else {
            continue;
        };
        let syn::Lit::Str(value) = &literal.lit else {
            continue;
        };
        let value = value.value();
        let Some(payload) = value.strip_prefix(BINDGEN_FIELD_DOC_PREFIX) else {
            continue;
        };
        assert!(
            field.is_none(),
            "duplicate bindgen field metadata on {}",
            function.sig.ident
        );
        assert!(
            !payload.contains('\n') && !payload.contains("*/") && payload.split('|').count() == 4,
            "malformed bindgen field metadata on {}: {value}",
            function.sig.ident
        );
        field = Some(payload.to_string());
    }
    return field;
}

fn type_fingerprint(ty: &Type) -> String {
    match ty {
        Type::Path(path) => path
            .path
            .segments
            .iter()
            .map(|segment| {
                let mut value = segment.ident.to_string();
                if let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments {
                    let types: Vec<_> = arguments
                        .args
                        .iter()
                        .filter_map(|argument| match argument {
                            syn::GenericArgument::Type(ty) => Some(type_fingerprint(ty)),
                            _ => None,
                        })
                        .collect();
                    value.push('<');
                    value.push_str(&types.join(","));
                    value.push('>');
                }
                value
            })
            .collect::<Vec<_>>()
            .join("::"),
        Type::TraitObject(object) => {
            let bounds: Vec<_> = object
                .bounds
                .iter()
                .filter_map(|bound| match bound {
                    syn::TypeParamBound::Trait(trait_bound) => Some(
                        trait_bound
                            .path
                            .segments
                            .iter()
                            .map(|segment| segment.ident.to_string())
                            .collect::<Vec<_>>()
                            .join("::"),
                    ),
                    _ => None,
                })
                .collect();
            format!("dyn {}", bounds.join("+"))
        }
        Type::Ptr(pointer) => format!(
            "*{} {}",
            if pointer.mutability.is_some() {
                "mut"
            } else {
                "const"
            },
            type_fingerprint(&pointer.elem)
        ),
        Type::Tuple(tuple) => format!(
            "({})",
            tuple
                .elems
                .iter()
                .map(type_fingerprint)
                .collect::<Vec<_>>()
                .join(",")
        ),
        // Boxed scalar fixed arrays are released by `flight_free_<scalar>_array_<length>`.
        Type::Array(array) => format!("[{}; _]", type_fingerprint(&array.elem)),
        Type::Slice(slice) => format!("[{}]", type_fingerprint(&slice.elem)),
        _ => panic!("unsupported generated handle type"),
    }
}

// Every struct `header` declares with function-pointer members, by name, with each member as
// (member, C function type, the zero-based argument receiving the caller's context: its one
// `void *` argument).
fn get_header_vtables(header: &str) -> BTreeMap<String, Vec<(String, String, usize)>> {
    let mut vtables = BTreeMap::new();
    let mut rest = header;
    while let Some(start) = rest.find("typedef struct ") {
        let after = &rest[start + "typedef struct ".len()..];
        let Some(open) = after.find('{') else {
            break;
        };
        // A forward declaration (`typedef struct X X;`) ends before any body.
        if after[..open].contains(';') {
            rest = after;
            continue;
        }
        let name = after[..open].trim().to_string();
        let Some(close) = after.find('}') else {
            break;
        };
        let mut members = Vec::new();
        for line in after[open + 1..close].lines() {
            let line = line.trim().trim_end_matches(';');
            let Some((ret, tail)) = line.split_once("(*") else {
                continue;
            };
            let Some((member, arguments)) = tail.split_once(")(") else {
                continue;
            };
            let arguments: Vec<&str> = arguments.trim_end_matches(')').split(", ").collect();
            // An argument's type without its name: `void *context` is `void *`.
            let types: Vec<String> = arguments
                .iter()
                .map(|argument| match argument.rfind(['*', ' ']) {
                    Some(at) => argument[..=at].trim().to_string(),
                    None => argument.to_string(),
                })
                .collect();
            let contexts: Vec<usize> = types
                .iter()
                .enumerate()
                .filter(|(_, ty)| *ty == "void *")
                .map(|(index, _)| index)
                .collect();
            let [context] = contexts[..] else {
                panic!("{name}.{member} has no single void * context argument");
            };
            members.push((
                member.trim().to_string(),
                format!("{} (*)({})", ret.trim(), types.join(", ")),
                context,
            ));
        }
        if !members.is_empty() {
            vtables.insert(name, members);
        }
        rest = &after[close..];
    }
    return vtables;
}

// The struct a pointee names, without module paths or a shared `Ref<..>` wrapper:
// `flight_sdk::Ref<flight_sdk::TextFormat>` names `TextFormat`.
fn get_record_type_name(pointee: &str) -> String {
    let inner = pointee
        .strip_prefix("flight_sdk::Ref<")
        .or_else(|| pointee.strip_prefix("Ref<"))
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(pointee);
    return inner.rsplit("::").next().unwrap_or(inner).to_string();
}

// Each function that resolves an erased pointer to a typed one, by name: one `*const c_void`
// parameter and an `Option<*const T>` return, as T.
fn get_erased_resolvers(file: &syn::File) -> BTreeMap<String, String> {
    let mut resolvers = BTreeMap::new();
    for item in &file.items {
        let Item::Fn(function) = item else {
            continue;
        };
        let [FnArg::Typed(parameter)] = function.sig.inputs.iter().collect::<Vec<_>>()[..] else {
            continue;
        };
        if !pointer_pointee(&parameter.ty)
            .is_some_and(|pointee| type_fingerprint(pointee).ends_with("c_void"))
        {
            continue;
        }
        let ReturnType::Type(_, ret) = &function.sig.output else {
            continue;
        };
        let Type::Path(path) = &**ret else {
            continue;
        };
        let Some(segment) = path.path.segments.last() else {
            continue;
        };
        if segment.ident != "Option" {
            continue;
        }
        let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
            continue;
        };
        let Some(syn::GenericArgument::Type(inner)) = arguments.args.first() else {
            continue;
        };
        if let Some(pointee) = pointer_pointee(inner) {
            resolvers.insert(function.sig.ident.to_string(), type_fingerprint(pointee));
        }
    }
    return resolvers;
}

// The type an erased argument resolves to when the wrapper hands it to exactly one resolver.
fn get_resolved_type<'a>(
    function: &syn::ItemFn,
    parameter: &str,
    resolvers: &'a BTreeMap<String, String>,
) -> Option<&'a String> {
    let block = &function.block;
    let body = quote::quote!(#block).to_string();
    let mut types = resolvers
        .iter()
        .filter(|(resolver, _)| body.contains(&format!("{resolver} ({parameter} ")))
        .map(|(_, ty)| ty);
    let first = types.next()?;
    return types.all(|ty| ty == first).then_some(first);
}

// The Rust type a pointer carrier points at, for the C surface description: the wrapper's own
// pointee, or for a `c_void` carrier the type its one rooted cast names; `-` when nothing types it.
fn get_pointee_name(ty: &Type, erased: Option<&String>) -> String {
    let Some(pointee) = pointer_pointee(ty) else {
        return "-".to_string();
    };
    let name = type_fingerprint(pointee);
    if name.ends_with("c_void") {
        return erased.cloned().unwrap_or_else(|| "-".to_string());
    }
    return name;
}

fn pointer_pointee(ty: &Type) -> Option<&Type> {
    pointer_type(ty).map(|pointer| &*pointer.elem)
}

fn pointer_type(ty: &Type) -> Option<&syn::TypePtr> {
    match ty {
        Type::Ptr(pointer) => Some(pointer),
        _ => None,
    }
}

fn function_param(function: &syn::ItemFn, index: usize) -> &Type {
    let Some(FnArg::Typed(parameter)) = function.sig.inputs.iter().nth(index) else {
        panic!("missing generated FFI parameter {index}");
    };
    &parameter.ty
}

fn function_named_param<'a>(function: &'a syn::ItemFn, name: &str) -> Option<&'a Type> {
    function.sig.inputs.iter().find_map(|argument| {
        let FnArg::Typed(parameter) = argument else {
            return None;
        };
        let syn::Pat::Ident(ident) = &*parameter.pat else {
            return None;
        };
        (ident.ident == name).then_some(&*parameter.ty)
    })
}

fn function_return(function: &syn::ItemFn) -> Option<&Type> {
    match &function.sig.output {
        ReturnType::Default => None,
        ReturnType::Type(_, ty) => Some(ty),
    }
}

fn owned_delivery_pointer<'a>(
    function: &'a syn::ItemFn,
    kind: OwnershipKind,
) -> Option<&'a syn::TypePtr> {
    match kind {
        OwnershipKind::OwnedReturn => function_return(function).and_then(pointer_type),
        OwnershipKind::OwnedCallback => {
            // The delivering callback is a nullable function pointer, `Option<extern "C" fn(..)>`:
            // the async `complete_fn`, or a retained `load_fn` that hands the callee a completion.
            let mut parameter = function_named_param(function, "complete_fn")
                .or_else(|| function_named_param(function, "load_fn"))?;
            if let Type::Path(path) = parameter
                && let Some(segment) = path.path.segments.last()
                && segment.ident == "Option"
                && let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments
                && let Some(syn::GenericArgument::Type(inner)) = arguments.args.first()
            {
                parameter = inner;
            }
            let Type::BareFn(callback) = parameter else {
                return None;
            };
            // The owned pointer is the first mutable pointer after the context argument.
            callback
                .inputs
                .iter()
                .skip(1)
                .filter_map(|argument| pointer_type(&argument.ty))
                .find(|pointer| pointer.mutability.is_some())
        }
        OwnershipKind::OwnedOutput => function_named_param(function, "out_values")
            .and_then(pointer_type)
            .and_then(|outer| pointer_type(&outer.elem)),
        OwnershipKind::Borrowed => None,
    }
}

fn is_generated_ffi_function(function: &syn::ItemFn) -> bool {
    function.sig.ident.to_string().starts_with("flight_")
        && function
            .sig
            .abi
            .as_ref()
            .and_then(|abi| abi.name.as_ref())
            .is_some_and(|name| name.value() == "C")
}

fn canonical_type(source: &str) -> String {
    let ty: Type = syn::parse_str(source)
        .unwrap_or_else(|error| panic!("invalid ownership type {source}: {error}"));
    type_fingerprint(&ty)
}

fn validate_return_ownership(file: &syn::File) {
    let mut functions = BTreeMap::new();
    for item in &file.items {
        let Item::Fn(function) = item else {
            continue;
        };
        if !is_generated_ffi_function(function) {
            continue;
        }
        let name = function.sig.ident.to_string();
        assert!(
            functions.insert(name.clone(), function).is_none(),
            "duplicate generated FFI function {name}"
        );
    }

    let mut errors = Vec::new();
    for (name, function) in &functions {
        let ownership = function_ownership(function);
        let pointer_return = function_return(function).and_then(pointer_type);
        let mut visitor = RawOwnerVisitor::default();
        visitor.visit_block(&function.block);

        if pointer_return.is_some() && ownership.is_none() {
            errors.push(format!(
                "{name} returns a pointer without ownership metadata"
            ));
            continue;
        }
        if visitor.allocations > 0 && ownership.is_none() {
            errors.push(format!(
                "{name} creates {} raw owner(s) without ownership metadata",
                visitor.allocations
            ));
            continue;
        }
        let Some(ownership) = ownership else {
            continue;
        };
        match ownership.kind {
            OwnershipKind::Borrowed => {
                if pointer_return.is_none() {
                    errors.push(format!("{name} marks a non-pointer return as borrowed"));
                }
                if visitor.allocations > 0 {
                    errors.push(format!("{name} marks a raw owner as borrowed"));
                }
                if ownership.anchor.as_deref().is_none_or(str::is_empty) {
                    errors.push(format!("{name} has no borrowed lifetime anchor"));
                }
            }
            OwnershipKind::OwnedReturn
            | OwnershipKind::OwnedCallback
            | OwnershipKind::OwnedOutput => {
                if ownership.kind == OwnershipKind::OwnedReturn && pointer_return.is_none() {
                    errors.push(format!("{name} marks a non-pointer return as owned"));
                }
                if ownership.kind != OwnershipKind::OwnedReturn && pointer_return.is_some() {
                    errors.push(format!(
                        "{name} uses {:?} metadata for a pointer return",
                        ownership.kind
                    ));
                }
                let Some(free_name) = ownership.free.as_deref() else {
                    errors.push(format!("{name} has no paired free name"));
                    continue;
                };
                let Some(owned_type) = ownership.owned_type.as_deref() else {
                    errors.push(format!("{name} has no owned Rust type"));
                    continue;
                };
                let Some(free) = functions.get(free_name) else {
                    errors.push(format!("{name} names missing paired free {free_name}"));
                    continue;
                };
                if free.sig.inputs.len() != 1 || function_return(free).is_some() {
                    errors.push(format!(
                        "{name} paired free {free_name} must take one pointer and return void"
                    ));
                    continue;
                }
                let Some(pointer) = pointer_type(function_param(free, 0)) else {
                    errors.push(format!(
                        "{name} paired free {free_name} does not take a pointer"
                    ));
                    continue;
                };
                if pointer.mutability.is_none() {
                    errors.push(format!(
                        "{name} paired free {free_name} does not take a mutable owner pointer"
                    ));
                }
                let expected = canonical_type(owned_type);
                let actual = type_fingerprint(&pointer.elem);
                if expected != actual {
                    errors.push(format!(
                        "{name} owns {expected}, but {free_name} releases {actual}"
                    ));
                }
                let Some(delivery) = owned_delivery_pointer(function, ownership.kind) else {
                    errors.push(format!(
                        "{name} has no {:?} delivery pointer",
                        ownership.kind
                    ));
                    continue;
                };
                if delivery.mutability.is_none() {
                    errors.push(format!("{name} delivers an immutable owned pointer"));
                }
                let delivered = type_fingerprint(&delivery.elem);
                if delivered != "std::ffi::c_void" && delivered != expected {
                    errors.push(format!(
                        "{name} declares {expected} ownership but delivers {delivered}"
                    ));
                }
            }
        }
    }
    assert!(
        errors.is_empty(),
        "generated return ownership invariant failed:\n{}",
        errors.join("\n")
    );
}

fn validate_vec_ref_handles(file: &syn::File) {
    let functions: BTreeMap<_, _> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(function) => Some((function.sig.ident.to_string(), function)),
            _ => None,
        })
        .collect();
    let expected = [
        (
            "app_window",
            "FfiVecRefHandle<flight_sdk::AppWindow>",
            "flight_get_app_loop_windows",
        ),
        (
            "audio_channel",
            "FfiVecRefHandle<flight_sdk::AudioChannel>",
            "flight_get_audio_mixer_active_channels",
        ),
        (
            "dyn_adjustment",
            "FfiVecRefHandle<dyn flight_sdk::Adjustment>",
            "flight_read_swf_filter_list",
        ),
        (
            "dyn_effect",
            "FfiVecRefHandle<dyn flight_sdk::Effect>",
            "flight_read_swf_filter_list",
        ),
        (
            "dyn_material3_d",
            "FfiVecRefHandle<dyn flight_sdk::Material3D>",
            "flight_get_scene3d_materials",
        ),
        (
            "dyn_modifier",
            "FfiVecRefHandle<dyn flight_sdk::Modifier>",
            "flight_order_modifier_stack",
        ),
        (
            "flow_state",
            "FfiVecRefHandle<flight_sdk::FlowState>",
            "flight_get_flow_stack_visible_states",
        ),
        (
            "gltf_core_feature_handler",
            "FfiVecRefHandle<flight_sdk::GltfCoreFeatureHandler>",
            "flight_register_gltf_core_feature_handler",
        ),
        (
            "gltf_extension_handler",
            "FfiVecRefHandle<flight_sdk::GltfExtensionHandler>",
            "flight_register_gltf_extension_handler",
        ),
        (
            "gui_dialog_entry",
            "FfiVecRefHandle<flight_sdk::GuiDialogEntry>",
            "flight_get_gui_dialog_entries",
        ),
        (
            "texture",
            "FfiVecRefHandle<flight_sdk::Texture>",
            "flight_get_scene3d_resource_textures",
        ),
        (
            "texture_atlas_region",
            "FfiVecRefHandle<flight_sdk::TextureAtlasRegion>",
            "flight_get_texture_atlas_region_sequence",
        ),
        (
            "tray_icon",
            "FfiVecRefHandle<flight_sdk::TrayIcon>",
            "flight_get_tray_icons",
        ),
    ];
    let expected_types: BTreeMap<_, _> = expected
        .iter()
        .map(|(slug, ty, _)| ((*ty).to_string(), *slug))
        .collect();

    for (slug, expected_type, wrapper_name) in expected {
        let root = format!("flight_vec_ref_{slug}");
        let create = functions
            .get(&format!("{root}_create"))
            .unwrap_or_else(|| panic!("missing {root}_create"));
        let len = functions
            .get(&format!("{root}_len"))
            .unwrap_or_else(|| panic!("missing {root}_len"));
        let get = functions
            .get(&format!("{root}_get"))
            .unwrap_or_else(|| panic!("missing {root}_get"));
        let free = functions
            .get(&format!("{root}_free"))
            .unwrap_or_else(|| panic!("missing {root}_free"));
        let wrapper = functions
            .get(wrapper_name)
            .unwrap_or_else(|| panic!("missing {wrapper_name}"));

        assert!(
            create.sig.inputs.is_empty(),
            "{root}_create must require no existing handle"
        );
        let created_pointer = function_return(create)
            .and_then(pointer_type)
            .unwrap_or_else(|| panic!("{root}_create must return an exact handle pointer"));
        assert!(
            created_pointer.mutability.is_some(),
            "{root}_create must return an owned mutable handle"
        );
        let created_type = type_fingerprint(&created_pointer.elem);
        assert_eq!(created_type, expected_type, "wrong {root} handle type");
        for (name, function) in [("len", len), ("get", get), ("free", free)] {
            let parameter = pointer_type(function_param(function, 0))
                .unwrap_or_else(|| panic!("{root}_{name} must accept a handle pointer"));
            let parameter_type = type_fingerprint(&parameter.elem);
            assert_eq!(
                parameter_type, expected_type,
                "{root}_{name} accepts a different handle type"
            );
            assert_eq!(
                parameter.mutability.is_some(),
                name == "free",
                "{root}_{name} has the wrong handle mutability"
            );
        }
        assert_eq!(len.sig.inputs.len(), 1, "{root}_len ABI changed");
        assert_eq!(
            function_return(len).map(type_fingerprint).as_deref(),
            Some("usize"),
            "{root}_len must return usize"
        );
        assert_eq!(get.sig.inputs.len(), 2, "{root}_get ABI changed");
        assert_eq!(
            type_fingerprint(function_param(get, 1)),
            "usize",
            "{root}_get must accept a usize index"
        );
        assert_eq!(
            function_return(get)
                .and_then(pointer_pointee)
                .map(type_fingerprint)
                .as_deref(),
            Some("std::ffi::c_void"),
            "{root}_get must return an opaque Ref pointer"
        );
        assert_eq!(free.sig.inputs.len(), 1, "{root}_free ABI changed");
        assert!(
            function_return(free).is_none(),
            "{root}_free must not return a value"
        );
        assert!(
            wrapper.sig.inputs.iter().any(|argument| {
                let FnArg::Typed(parameter) = argument else {
                    return false;
                };
                pointer_type(&parameter.ty).is_some_and(|pointer| {
                    pointer.mutability.is_some() && type_fingerprint(&pointer.elem) == expected_type
                })
            }),
            "{wrapper_name} is not callable with {root}_create's exact handle type"
        );
    }

    for (name, function) in &functions {
        if !name.starts_with("flight_") {
            continue;
        }
        for argument in &function.sig.inputs {
            let FnArg::Typed(parameter) = argument else {
                continue;
            };
            let Some(handle_type) = pointer_pointee(&parameter.ty).map(type_fingerprint) else {
                continue;
            };
            if handle_type.starts_with("FfiVecRefHandle<") {
                assert!(
                    expected_types.contains_key(&handle_type),
                    "{name} accepts a Vec<Ref<_>> handle with no exact constructor: {handle_type}"
                );
            }
        }
    }
}

// Every plain Vec<T> handle a generated function accepts belongs to one exact family: an owned
// create, a len and get over the same handle type, an optional push of that exact element, and a
// free. No consumer takes a handle C has no way to make.
fn validate_vec_handles(file: &syn::File) {
    let functions: BTreeMap<_, _> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(function) => Some((function.sig.ident.to_string(), function)),
            _ => None,
        })
        .collect();
    let mut families = BTreeMap::new();
    for (name, create) in &functions {
        let Some(slug) = name
            .strip_prefix("flight_vec_")
            .and_then(|rest| rest.strip_suffix("_create"))
            .filter(|slug| !slug.starts_with("ref_"))
        else {
            continue;
        };
        let created = function_return(create)
            .and_then(pointer_type)
            .unwrap_or_else(|| panic!("{name} must return an exact handle pointer"));
        assert!(
            created.mutability.is_some(),
            "{name} must return an owned mutable handle"
        );
        assert!(
            create.sig.inputs.is_empty(),
            "{name} must require no existing handle"
        );
        let handle_type = type_fingerprint(&created.elem);
        assert!(
            handle_type.starts_with("FfiVecHandle<"),
            "{name} creates {handle_type}"
        );
        let root = format!("flight_vec_{slug}");
        for (part, mutable) in [("len", false), ("get", false), ("free", true)] {
            let function = functions
                .get(&format!("{root}_{part}"))
                .unwrap_or_else(|| panic!("missing {root}_{part}"));
            let handle = pointer_type(function_param(function, 0))
                .unwrap_or_else(|| panic!("{root}_{part} must accept a handle pointer"));
            assert_eq!(
                type_fingerprint(&handle.elem),
                handle_type,
                "{root}_{part} accepts another handle type"
            );
            assert_eq!(
                handle.mutability.is_some(),
                mutable,
                "{root}_{part} has the wrong handle mutability"
            );
        }
        if let Some(push) = functions.get(&format!("{root}_push")) {
            let handle = pointer_type(function_param(push, 0)).expect("push handle");
            assert_eq!(
                type_fingerprint(&handle.elem),
                handle_type,
                "{root}_push accepts another handle type"
            );
            assert!(
                handle.mutability.is_some(),
                "{root}_push must take a mutable handle"
            );
            let element = handle_type
                .trim_start_matches("FfiVecHandle<")
                .trim_end_matches('>');
            // The text list copies a UTF-8 C string; text has no by-value element pointer.
            let element = if element == "String" {
                "std::ffi::c_char"
            } else {
                element
            };
            let value = function_param(push, 1);
            if let Some(value) = pointer_type(value) {
                assert_eq!(
                    type_fingerprint(&value.elem),
                    element,
                    "{root}_push copies another element type"
                );
            } else {
                // Known Rust enums cross only as validated u32 discriminants. Their getter writes
                // another u32 instead of lending C a writable pointer into Rust enum storage.
                assert_eq!(
                    type_fingerprint(value),
                    "u32",
                    "{root}_push's by-value element is not an enum discriminant"
                );
                let get = functions.get(&format!("{root}_get")).unwrap();
                assert_eq!(
                    get.sig.inputs.len(),
                    3,
                    "{root}_get must write an enum discriminant through an out pointer"
                );
                let out = pointer_type(function_param(get, 2)).expect("enum get out pointer");
                assert!(out.mutability.is_some(), "{root}_get out must be mutable");
                assert_eq!(
                    type_fingerprint(&out.elem),
                    "u32",
                    "{root}_get writes another discriminant type"
                );
                assert_eq!(
                    function_return(get).map(type_fingerprint).as_deref(),
                    Some("bool"),
                    "{root}_get must report whether it wrote a discriminant"
                );
            }
        }
        assert!(
            families
                .insert(handle_type.clone(), slug.to_string())
                .is_none(),
            "two families create {handle_type}"
        );
    }
    for (name, function) in &functions {
        for argument in &function.sig.inputs {
            let FnArg::Typed(parameter) = argument else {
                continue;
            };
            let Some(handle_type) = pointer_pointee(&parameter.ty).map(type_fingerprint) else {
                continue;
            };
            if handle_type.starts_with("FfiVecHandle<") {
                assert!(
                    families.contains_key(&handle_type),
                    "{name} accepts a plain Vec<T> handle with no exact family: {handle_type}"
                );
            }
        }
    }
}

// One `function` row (symbol, section guard or `-`, C return type, return lowering, free function
// or `-`, ownership, type) followed by one `param` row per C parameter (symbol, position, name, C type,
// lowering, Rust parameter or `-`, who decided: `generator` when the wrapper's generator claimed it,
// `carrier` when it follows from the carriers this writer emitted, and type), and, for a field
// accessor, one `context` row per function-pointer parameter (symbol, parameter, the zero-based
// argument of its own signature that receives the caller's context), for a vtable parameter one
// `member` row per function-pointer member of its struct (symbol, parameter, member, C function type,
// the argument receiving the context), one `payload` row per pointer
// argument of a callback the Rust callback type names (symbol, parameter, argument index, the Rust
// type it points at), one `release` row per output
// parameter whose written value the caller owns (symbol,
// parameter, the function that releases it), then, for a field accessor, one `field` row (symbol, the field of the record its handle points at, its role: get,
// set, has, clear, len, at or at-mut, the field's declared Rust type or `-`, and the crate that
// declares the record or `-`). The type is the Rust
// type a carrier stands for where its C type does not say: the enum an integer lane carries the
// discriminant of, or the type a pointer points at, as the wrapper names it or, for a `c_void`
// carrier, as the one cast rooted in it names it; `-` for anything else. The ownership says what the
// free function releases: `owned-return` (the return), `owned-output` (each handle the call writes
// to its output), `owned-callback` (the value a successful completion hands its callback), or
// `borrowed` for a borrowed return, `borrowed(<param>)` when the generator names the C parameter it
// borrows from; `-` when the function states none. Unclaimed parameters are read
// from their carriers: a function pointer, the `void *` context after it and, when present, the
// `void (*)(void *)` release after that form one callback; anything else is `direct`, taken as is.
fn write_c_surface_function(
    surface: &mut String,
    name: &str,
    section: Option<&str>,
    ret: &str,
    ownership: Option<Ownership>,
    lowering: &FunctionLowering,
    ret_type: &str,
    params: &[(String, String, String)],
) {
    let ret_lowering = lowering
        .ret
        .clone()
        .unwrap_or_else(|| (if ret == "void" { "void" } else { "direct" }).to_string());
    for c_name in lowering.params.keys() {
        assert!(
            params.iter().any(|(param, ..)| param == c_name),
            "{name} records a lowering for C parameter {c_name}, which the wrapper does not have"
        );
    }
    if let Some(lender) = &lowering.lender {
        assert!(
            params.iter().any(|(param, ..)| param == lender),
            "{name} lends its return from C parameter {lender}, which the wrapper does not have"
        );
        assert!(
            ownership
                .as_ref()
                .is_some_and(|ownership| matches!(ownership.kind, OwnershipKind::Borrowed)),
            "{name} names a lender but does not lend a borrowed return"
        );
    }
    // A borrowed return names the parameter it borrows from when its generator states it.
    let kind = ownership
        .as_ref()
        .map_or("-".to_string(), |ownership| match ownership.kind {
            OwnershipKind::OwnedReturn => "owned-return".to_string(),
            OwnershipKind::OwnedCallback => "owned-callback".to_string(),
            OwnershipKind::OwnedOutput => "owned-output".to_string(),
            OwnershipKind::Borrowed => match &lowering.lender {
                Some(lender) => format!("borrowed({lender})"),
                None => "borrowed".to_string(),
            },
        });
    writeln!(
        surface,
        "function\t{name}\t{}\t{ret}\t{ret_lowering}\t{}\t{kind}\t{ret_type}",
        section.unwrap_or("-"),
        ownership
            .as_ref()
            .and_then(|ownership| ownership.free.as_deref())
            .unwrap_or("-")
    )
    .unwrap();
    let unclaimed = |index: usize| -> bool {
        return params
            .get(index)
            .is_some_and(|(param, ..)| !lowering.params.contains_key(param));
    };
    let mut rows: Vec<(String, String, &str)> = Vec::new();
    let mut index = 0;
    while index < params.len() {
        let (param, c_type, _) = &params[index];
        if let Some((kind, rust)) = lowering.params.get(param) {
            rows.push((kind.clone(), rust.clone(), "generator"));
            index += 1;
            continue;
        }
        if is_appending_return_lowering(&ret_lowering) {
            rows.push((ret_lowering.clone(), "return".to_string(), "generator"));
            index += 1;
            continue;
        }
        if c_type.contains("(*)") && unclaimed(index + 1) && params[index + 1].1 == "void *" {
            let retained = unclaimed(index + 2) && params[index + 2].1 == RELEASE_C_TYPE;
            let kind = if retained {
                "retained-callback"
            } else {
                "borrowed-callback"
            };
            let rust = param.strip_suffix("_fn").unwrap_or(param).to_string();
            for _ in 0..(if retained { 3 } else { 2 }) {
                rows.push((kind.to_string(), rust.clone(), "carrier"));
            }
            index += if retained { 3 } else { 2 };
            continue;
        }
        rows.push(("direct".to_string(), "-".to_string(), "carrier"));
        index += 1;
    }
    for (index, ((param, c_type, pointee), (kind, rust, claim))) in
        params.iter().zip(&rows).enumerate()
    {
        writeln!(
            surface,
            "param\t{name}\t{index}\t{param}\t{c_type}\t{kind}\t{rust}\t{claim}\t{pointee}"
        )
        .unwrap();
    }
    for (param, index) in &lowering.contexts {
        assert!(
            params
                .iter()
                .any(|(name, c_type, _)| name == param && c_type.contains("(*)")),
            "{name} states a context for {param}, which is not one of its function pointers"
        );
        writeln!(surface, "context\t{name}\t{param}\t{index}").unwrap();
    }
    // A completion delivers the value the function's callback ownership names, through the one
    // pointer argument besides its context that nothing else types.
    let mut payloads = lowering.payloads.clone();
    if let Some(owned) = ownership
        .as_ref()
        .filter(|ownership| matches!(ownership.kind, OwnershipKind::OwnedCallback))
        .and_then(|ownership| ownership.owned_type.clone())
    {
        for (param, c_type, _) in params {
            let Some((_, arguments)) = c_type.split_once("(*)") else {
                continue;
            };
            let arguments: Vec<&str> = arguments
                .trim()
                .trim_start_matches('(')
                .trim_end_matches(')')
                .split(", ")
                .collect();
            let context = lowering.contexts.get(param);
            let typed = payloads.get(param);
            let erased: Vec<usize> = arguments
                .iter()
                .enumerate()
                .filter(|(index, argument)| {
                    **argument == "void *"
                        && Some(index) != context
                        && typed.is_none_or(|typed| !typed.contains_key(index))
                })
                .map(|(index, _)| index)
                .collect();
            if let [index] = erased[..] {
                payloads
                    .entry(param.clone())
                    .or_default()
                    .insert(index, owned.clone());
            }
        }
    }
    for (param, members) in &lowering.members {
        for (member, c_type, context) in members {
            writeln!(
                surface,
                "member\t{name}\t{param}\t{member}\t{c_type}\t{context}"
            )
            .unwrap();
        }
    }
    for (param, arguments) in &payloads {
        for (index, ty) in arguments {
            writeln!(surface, "payload\t{name}\t{param}\t{index}\t{ty}").unwrap();
        }
    }
    for (param, free) in &lowering.releases {
        assert!(
            params
                .iter()
                .any(|(name, c_type, _)| name == param && c_type.ends_with("* *")),
            "{name} releases {param}, which is not one of its output pointer parameters"
        );
        writeln!(surface, "release\t{name}\t{param}\t{free}").unwrap();
    }
    if let Some((field, role, ty)) = crate::FIELD_ACCESSOR_ROLES.lock().unwrap().get(name) {
        // The crate that declares the record the accessor's handle points at, or `-`.
        let record = params
            .first()
            .map(|(_, _, pointee)| get_record_type_name(pointee))
            .unwrap_or_default();
        let origin = crate::RECORD_CRATES
            .get()
            .and_then(|crates| crates.get(&record))
            .map_or("-", String::as_str);
        writeln!(surface, "field\t{name}\t{field}\t{role}\t{ty}\t{origin}").unwrap();
    }
}

// The C carrier of the release a retained callback context is handed to exactly once.
const RELEASE_C_TYPE: &str = "void (*)(void *)";

pub fn emit(
    source: &str,
    out: &Path,
    caller_producible: &std::collections::BTreeSet<String>,
    reachability_aliases: &std::collections::BTreeMap<String, String>,
    reachability_callable_types: &std::collections::BTreeSet<String>,
    reachability_surface: &std::collections::BTreeSet<String>,
) {
    let file = syn::parse_file(source).expect("generated FFI Rust must parse");
    validate_import_diagnostic_list(&file);
    validate_vec_result_helpers(&file);
    validate_vec_ref_handles(&file);
    validate_vec_handles(&file);
    validate_return_ownership(&file);
    let optional_scalar_getters = optional_scalar_getters(&file);
    let reachability = crate::reachability::generate(
        source,
        caller_producible,
        reachability_aliases,
        reachability_callable_types,
        reachability_surface,
    );
    // The type each erased `c_void` argument is cast to, by symbol and argument position.
    let erased: std::collections::BTreeMap<(String, usize), String> = reachability
        .erased
        .lines()
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let [symbol, index, ty] = fields[..] else {
                panic!("malformed erased parameter row {line}");
            };
            return ((symbol.to_string(), index.parse().unwrap()), ty.to_string());
        })
        .collect();
    // Resolvers the wrappers hand an erased argument to, by name, with the type each yields: a
    // function taking one `c_void` pointer and returning `Option<*const T>`.
    let resolvers = get_erased_resolvers(&file);
    std::fs::write(out.join("ffi_erased_parameters.tsv"), reachability.erased).unwrap();
    std::fs::write(out.join("ffi_reachability_graph.tsv"), reachability.graph).unwrap();
    std::fs::write(
        out.join("ffi_reachability_baseline.tsv"),
        reachability.baseline,
    )
    .unwrap();
    let mut surface = String::from(C_SURFACE_HEADER);
    let mut header = String::from(
        "/* Generated by flight-ffi. Opaque pointers preserve ABI without exposing Rust layouts. */\n#ifndef FLIGHT_FFI_H\n#define FLIGHT_FFI_H\n#include <stdbool.h>\n#include <stdint.h>\n#include <stddef.h>\n",
    );
    if source.contains("flight-ffi section|FLIGHT_GL") {
        header.push_str(
            "#if defined(FLIGHT_HOST_SDL) && !defined(FLIGHT_GL)\n#define FLIGHT_GL\n#endif\n",
        );
    }
    if source.contains("flight-ffi section|FLIGHT_HOST_WINIT") {
        header.push_str(
            "#if defined(FLIGHT_HOST_WINIT) && !defined(FLIGHT_HOST_CANVAS)\n#define FLIGHT_HOST_CANVAS\n#endif\n\
             #if defined(FLIGHT_HOST_WINIT) && !defined(FLIGHT_HOST_TEXT)\n#define FLIGHT_HOST_TEXT\n#endif\n",
        );
    }
    if source.contains("flight-ffi section|FLIGHT_NATIVE_LOOP") {
        header.push_str(
            "#if (defined(FLIGHT_HOST_SDL) || defined(FLIGHT_HOST_WINIT)) && !defined(FLIGHT_NATIVE_LOOP)\n#define FLIGHT_NATIVE_LOOP\n#endif\n",
        );
    }
    header.push_str(
        "typedef struct FlightNode FlightNode;\n\
typedef struct FlightNodeArray FlightNodeArray;\n\
typedef struct FlightShapeBoundsContextVTable {\n\
  bool (*close_path)(void *context);\n\
  bool (*cubic_curve_to)(void *context, double control_x1, double control_y1, double control_x2, double control_y2, double x, double y);\n\
  bool (*draw_circle)(void *context, double center_x, double center_y, double radius);\n\
  bool (*draw_ellipse)(void *context, double center_x, double center_y, double radius_x, double radius_y);\n\
  bool (*draw_rectangle)(void *context, double x, double y, double width, double height);\n\
  bool (*draw_rounded_rectangle)(void *context, double x, double y, double width, double height, double radius);\n\
  bool (*expand_point)(void *context, double x, double y);\n\
  bool (*flush_path)(void *context);\n\
  bool (*line_to)(void *context, double x, double y);\n\
  bool (*move_to)(void *context, double x, double y);\n\
  bool (*quadratic_curve_to)(void *context, double control_x, double control_y, double x, double y);\n\
  bool (*set_stroke_style)(void *context, double width, uint32_t caps, uint32_t joints, double miter_limit);\n\
} FlightShapeBoundsContextVTable;\n\
typedef struct FlightWgpuRenderPassHandle FlightWgpuRenderPassHandle;\n\
#ifdef __cplusplus\nextern \"C\" {\n#endif\n",
    );
    if source.contains("pub struct FfiSignalPayloadRef") {
        header = header.replacen(
            "typedef struct FlightNodeArray FlightNodeArray;\n",
            "typedef struct FlightNodeArray FlightNodeArray;\ntypedef struct FlightSignalPayloadRef FlightSignalPayloadRef;\n",
            1,
        );
    }
    // Each built-in borrowed handle family is an opaque C type of its own.
    let mut builtin_typedefs = String::new();
    for family in crate::renderer_handles::RendererFamily::ALL {
        builtin_typedefs.push_str(&format!("typedef struct {0} {0};\n", family.borrowed_c()));
    }
    for (rust, c) in [
        ("FfiGlEffectRunner", "FlightGlEffectRunner"),
        ("FfiBuiltinGlEffectRunner", "FlightBuiltinGlEffectRunner"),
        (
            "FfiBuiltinGlEffectResolver",
            "FlightBuiltinGlEffectResolver",
        ),
    ] {
        if source.contains(&format!("pub struct {rust}")) {
            builtin_typedefs.push_str(&format!("typedef struct {c} {c};\n"));
        }
    }
    for (rust, c) in crate::function_values::TYPED_C_HANDLES {
        if mentions_sdk_type(&source, rust) {
            builtin_typedefs.push_str(&format!("typedef struct {c} {c};\n"));
        }
    }
    for (rust, c) in local_typed_c_handles() {
        if source.contains(&format!("pub type {rust} =")) {
            builtin_typedefs.push_str(&format!("typedef struct {c} {c};\n"));
        }
    }
    if source.contains("pub struct WgpuCustomDrawToken {") {
        builtin_typedefs
            .push_str("typedef struct FlightWgpuCustomDrawHandle FlightWgpuCustomDrawHandle;\n");
    }
    for (rust, c) in WGPU_CUSTOM_DRAW_RESOURCE_C_HANDLES {
        if source.contains(&format!("pub struct {rust} {{")) {
            builtin_typedefs.push_str(&format!("typedef struct {c} {c};\n"));
        }
    }
    for (entry, c) in crate::function_values::TYPED_C_REGISTRIES {
        if source.contains(&format!("flight_sdk::KindMap<flight_sdk::{entry}>")) {
            builtin_typedefs.push_str(&format!("typedef struct {c} {c};\n"));
        }
    }
    let extern_c = "#ifdef __cplusplus\nextern \"C\" {\n#endif\n";
    assert_eq!(
        header.matches(extern_c).count(),
        1,
        "the header prelude changed shape"
    );
    header = header.replacen(extern_c, &format!("{builtin_typedefs}{extern_c}"), 1);
    let mut shim = String::from(
        "/* Generated by flight-ffi for the HashLink native ABI. */\n#define HL_NAME(n) flight_hl_##n\n#include <hl.h>\n#include \"flight_ffi.h\"\n",
    );
    // A host section opens its guard, and declares its handle type, before its first wrapper and
    // closes it after its last; sections never interleave with the unguarded surface.
    let mut open_section: Option<String> = None;
    let mut closed_sections = std::collections::BTreeSet::new();
    let mut native_window_descriptor_declared = false;
    // The function-pointer members of every struct the header declares, each with its context.
    let vtables = get_header_vtables(&header);
    for item in file.items {
        let Item::Fn(function) = item else {
            continue;
        };
        if function
            .sig
            .abi
            .as_ref()
            .and_then(|a| a.name.as_ref())
            .is_none_or(|n| n.value() != "C")
        {
            continue;
        }
        let name = function.sig.ident.to_string();
        if !name.starts_with("flight_") {
            continue;
        }
        let section = get_function_section(&function);
        if section != open_section {
            if let Some(guard) = open_section.take() {
                writeln!(header, "#endif /* {guard} */").unwrap();
                writeln!(shim, "#endif /* {guard} */").unwrap();
                closed_sections.insert(guard);
            }
            if let Some(guard) = &section {
                assert!(
                    !closed_sections.contains(guard),
                    "the {guard} section must be contiguous"
                );
                // The native-window record is named by both the caller-WGPU and the native-loop
                // sections, so it is declared once, outside either guard, before the first of them.
                if (guard == "FLIGHT_CALLER_WGPU" || guard == "FLIGHT_NATIVE_LOOP")
                    && !native_window_descriptor_declared
                {
                    header.push_str(NATIVE_WINDOW_DESCRIPTOR_C);
                    native_window_descriptor_declared = true;
                }
                writeln!(header, "#ifdef {guard}").unwrap();
                // A section that lends no host object (a codec registration provider) names no
                // handle type.
                for feature in crate::host_seam::HOST_FEATURES {
                    if feature.guard == guard && !feature.c_handle.is_empty() {
                        writeln!(header, "typedef struct {0} {0};", feature.c_handle).unwrap();
                    }
                }
                if guard == "FLIGHT_CALLER_WGPU" {
                    header.push_str(
                        "#define FLIGHT_CALLER_WGPU_POWER_NONE 0u\n\
#define FLIGHT_CALLER_WGPU_POWER_LOW 1u\n\
#define FLIGHT_CALLER_WGPU_POWER_HIGH 2u\n\
typedef struct FlightCallerWgpuOptions {\n\
  uint32_t struct_size; /* sizeof(FlightCallerWgpuOptions) or a larger future size */\n\
  uint32_t width; /* nonzero physical pixels */\n\
  uint32_t height; /* nonzero physical pixels */\n\
  uint32_t power_preference; /* one FLIGHT_CALLER_WGPU_POWER_* value */\n\
} FlightCallerWgpuOptions;\n",
                    );
                }
                if guard == "FLIGHT_HOST_SDL" {
                    // Source compatibility for the original single-call SDL API: the common GL
                    // context owner is the same opaque token, so the legacy name remains an alias
                    // rather than a second incompatible pointer family.
                    writeln!(header, "typedef FlightGlContext FlightSdlGlHost;").unwrap();
                }
                if guard == "FLIGHT_HOST_IPC_UNIX" {
                    for (_, handle) in UNIX_IPC_SCOPED_C_HANDLES {
                        writeln!(header, "typedef struct {handle} {handle};").unwrap();
                    }
                }
                if guard == "FLIGHT_HOST_SHELL" {
                    for (_, handle) in NATIVE_SHELL_SCOPED_C_HANDLES {
                        writeln!(header, "typedef struct {handle} {handle};").unwrap();
                    }
                }
                writeln!(shim, "#ifdef {guard}").unwrap();
            }
            open_section = section.clone();
        }
        let notes = get_param_ownership_notes(&function);
        let mut lowering = get_function_lowering(&function);
        let mut surface_params = Vec::new();
        let contracts = get_function_contracts(&function);
        let bindgen_field = get_bindgen_field(&function);
        let result = match &function.sig.output {
            ReturnType::Default => None,
            ReturnType::Type(_, ty) => Some(carrier(ty)),
        };
        let mut c_params = Vec::new();
        let mut hl_params = Vec::new();
        let mut hl_args = Vec::new();
        let mut call_args = Vec::new();
        let mut signatures = Vec::new();
        // HashLink's native-call bridge corrupts by-value floating-point arguments after six
        // lanes. Derive the workaround from the generated ABI signature: both f32 and f64 lanes
        // count, references do not, and the public C declaration remains unchanged. The HashLink
        // primitive receives one GC-rooted NativeArray<Float> at the first float position and
        // restores every value, in order, immediately before the C ABI call.
        let packed_float_count = function
            .sig
            .inputs
            .iter()
            .filter(|argument| {
                let FnArg::Typed(parameter) = argument else {
                    return false;
                };
                return matches!(carrier(&parameter.ty).signature.as_str(), "_F32" | "_F64");
            })
            .count();
        let pack_floats = packed_float_count > HASHLINK_FLOAT_PACK_THRESHOLD;
        let mut packed_float_index = 0usize;
        for (index, argument) in function.sig.inputs.iter().enumerate() {
            let FnArg::Typed(parameter) = argument else {
                panic!("C ABI receiver");
            };
            let parameter_name = match &*parameter.pat {
                syn::Pat::Ident(ident) => ident.ident.to_string(),
                _ => String::new(),
            };
            let mut ty = if optional_scalar_getters.contains(&name) && parameter_name == "out" {
                scalar_ref_carrier(&parameter.ty)
                    .unwrap_or_else(|| panic!("{name}.out must be a supported scalar pointer"))
            } else {
                tuple_out_carrier(&parameter_name, &parameter.ty)
                    .unwrap_or_else(|| carrier(&parameter.ty))
            };
            // A scalar pointer keeps its exact C type when the caller hands it over read-only (an
            // input array) or when its generator lowered it as an out value. A mutable scalar
            // buffer stays `void *`: native bindings pass it as an untyped byte buffer.
            if let Some(typed) = scalar_pointer_c_type(&parameter.ty)
                && (typed.starts_with("const ")
                    || lowering
                        .params
                        .get(&parameter_name)
                        .is_some_and(|(kind, _)| kind == "out-values"))
            {
                ty.c = typed;
            }
            // A hand-written host wrapper says what each mutable scalar pointer is: an out value it
            // claims, or a buffer whose length follows it. Anything else would reach C and every
            // binding as an untyped `void *`.
            if section.is_some()
                && scalar_pointer_c_type(&parameter.ty).is_some_and(|typed| {
                    !typed.starts_with("const ") && !lowering.params.contains_key(&parameter_name)
                })
            {
                let length_follows = match function.sig.inputs.iter().nth(index + 1) {
                    Some(FnArg::Typed(next)) => {
                        matches!(&*next.ty, Type::Path(path) if path.path.is_ident("usize"))
                    }
                    _ => false,
                };
                assert!(
                    length_follows,
                    "{name}.{parameter_name} is a mutable scalar pointer with no length after it; \
                     claim it with `flight-ffi lowering|param|{parameter_name}|out-values|{parameter_name}`"
                );
            }
            let arg = format!("arg{index}");
            let callback = callback_parameter(&parameter.ty);
            if let Some(function_type) = callback {
                // The type each pointer argument points at, where the wrapper's own callback type
                // states it: C callers see only `void *` there.
                for (index, argument) in function_type.inputs.iter().enumerate() {
                    let Some(pointee) = pointer_pointee(&argument.ty).map(type_fingerprint) else {
                        continue;
                    };
                    if pointee.ends_with("c_void") || pointee.ends_with("c_char") {
                        continue;
                    }
                    lowering
                        .payloads
                        .entry(parameter_name.clone())
                        .or_default()
                        .entry(index)
                        .or_insert(pointee);
                }
            }
            if let Some(function_type) = callback
                && !lowering.contexts.contains_key(&parameter_name)
            {
                // A generator's callback always takes its context first; a hand-written one is
                // read from its one `c_void` argument unless a `context` note states it.
                let contexts: Vec<usize> = function_type
                    .inputs
                    .iter()
                    .enumerate()
                    .filter(|(_, argument)| {
                        pointer_pointee(&argument.ty)
                            .is_some_and(|pointee| type_fingerprint(pointee).ends_with("c_void"))
                    })
                    .map(|(index, _)| index)
                    .collect();
                // A static callback carries no context at all.
                let lowered = lowering
                    .params
                    .get(&parameter_name)
                    .map(|(kind, _)| kind.as_str());
                let generated = matches!(lowered, Some("borrowed-callback" | "retained-callback"))
                    || (lowered.is_none()
                        && lowering.ret.as_deref() == Some("completion-callback"));
                if lowered == Some("static-callback") {
                } else if generated {
                    assert_eq!(
                        contexts.first(),
                        Some(&0),
                        "{name}.{parameter_name}: a generated callback takes its context first"
                    );
                    lowering.contexts.insert(parameter_name.clone(), 0);
                } else if let [index] = contexts[..] {
                    lowering.contexts.insert(parameter_name.clone(), index);
                }
            }
            // A callback C callers implement keeps its scalar pointer arguments typed only when its
            // generator says so: retyping an existing callback breaks every implementation.
            let typed_scalar_pointers = lowering.typed_callbacks.contains(&parameter_name);
            surface_params.push((
                parameter_name.clone(),
                callback.map_or_else(
                    || ty.c.clone(),
                    |function| bare_fn_c_type(function, "", typed_scalar_pointers),
                ),
                // A carrier no generator lowered names its enum by its own C parameter name.
                lowering
                    .types
                    .get(&parameter_name)
                    .or_else(|| {
                        lowering
                            .params
                            .get(&parameter_name)
                            .map_or(Some(&parameter_name), |(_, rust)| Some(rust))
                            .and_then(|rust| lowering.enum_types.get(rust))
                    })
                    .cloned()
                    .unwrap_or_else(|| {
                        get_pointee_name(
                            &parameter.ty,
                            erased.get(&(name.clone(), index)).or_else(|| {
                                get_resolved_type(&function, &parameter_name, &resolvers)
                            }),
                        )
                    }),
            ));
            if let Some(function) = callback {
                c_params.push(bare_fn_c_type(function, &arg, typed_scalar_pointers));
            } else {
                let note = notes
                    .get(&parameter_name)
                    .map(|note| format!(" /* {note} */"))
                    .unwrap_or_default();
                c_params.push(format!("{} {arg}{note}", ty.c));
            }
            if pack_floats && matches!(ty.signature.as_str(), "_F32" | "_F64") {
                if packed_float_index == 0 {
                    hl_params.push("varray *flight_values".to_string());
                    hl_args.push("flight_values".to_string());
                    signatures.push("_ARR".to_string());
                }
                call_args.push(format!(
                    "({})hl_aptr(flight_values, double)[{packed_float_index}]",
                    ty.c
                ));
                packed_float_index += 1;
                continue;
            }
            let call_carrier = callback.map_or_else(
                || ty.c.clone(),
                |function| bare_fn_c_type(function, "", typed_scalar_pointers),
            );
            call_args.push(format!("({call_carrier}){arg}"));
            hl_params.push(format!("{} {arg}", ty.hl));
            hl_args.push(arg);
            signatures.push(ty.signature);
        }
        let ret = result.as_ref().map(|r| r.c.as_str()).unwrap_or("void");
        let hl_ret = result.as_ref().map_or("void", |r| r.hl.as_str());
        let ret_signature = result.as_ref().map_or("_VOID", |r| r.signature.as_str());
        let c_params = if c_params.is_empty() {
            "void".into()
        } else {
            c_params.join(", ")
        };
        let hl_params = if hl_params.is_empty() {
            "void".into()
        } else {
            hl_params.join(", ")
        };
        for contract in &contracts {
            writeln!(header, "/* {contract} */").unwrap();
        }
        if let Some(field) = &bindgen_field {
            writeln!(header, "/* {BINDGEN_FIELD_DOC_PREFIX}{field} */").unwrap();
        }
        if let Some(ownership) = function_ownership(&function) {
            match ownership.kind {
                OwnershipKind::OwnedReturn => writeln!(
                    header,
                    "/* Caller owns the return value; call {} when done. */",
                    ownership.free.as_deref().unwrap()
                )
                .unwrap(),
                OwnershipKind::OwnedCallback => writeln!(
                    header,
                    "/* On successful completion, caller owns the callback value; call {} when done. */",
                    ownership.free.as_deref().unwrap()
                )
                .unwrap(),
                OwnershipKind::OwnedOutput => writeln!(
                    header,
                    "/* Caller owns each handle written to the output; call {} for each when done. */",
                    ownership.free.as_deref().unwrap()
                )
                .unwrap(),
                OwnershipKind::Borrowed => writeln!(
                    header,
                    "/* Borrowed return; do not free; valid while {}. */",
                    ownership.anchor.as_deref().unwrap()
                )
                .unwrap(),
            }
        }
        writeln!(header, "{ret} {name}({c_params});").unwrap();
        for (param, c_type, _) in &surface_params {
            let pointee = c_type
                .trim_start_matches("const ")
                .trim_end_matches('*')
                .trim();
            if let Some(members) = vtables.get(pointee) {
                lowering.members.insert(param.clone(), members.clone());
            }
        }
        write_c_surface_function(
            &mut surface,
            &name,
            section.as_deref(),
            ret,
            function_ownership(&function),
            &lowering,
            &match (
                &function.sig.output,
                lowering
                    .enum_types
                    .get("return")
                    .or_else(|| lowering.types.get("return")),
            ) {
                (_, Some(name)) => name.clone(),
                (ReturnType::Default, None) => "-".to_string(),
                (ReturnType::Type(_, ty), None) => get_pointee_name(ty, None),
            },
            &surface_params,
        );
        let call = format!("{name}({})", call_args.join(", "));
        let body = if result.is_some() {
            format!("return ({hl_ret}){call};")
        } else {
            format!("{call};")
        };
        for contract in &contracts {
            writeln!(shim, "/* {contract} */").unwrap();
        }
        writeln!(
            shim,
            "HL_PRIM {hl_ret} HL_NAME({name})({hl_params}) {{ {body} }}"
        )
        .unwrap();
        let signature = if signatures.is_empty() {
            "_NO_ARG".into()
        } else {
            signatures.join(" ")
        };
        writeln!(shim, "DEFINE_PRIM({ret_signature}, {name}, {signature});").unwrap();
        // HashLink/C links library_primitive directly. Forward its physical HL arguments
        // to the same implementation used by DEFINE_PRIM, including any packed float array.
        let arguments = hl_args.join(", ");
        let prefix = if result.is_some() { "return " } else { "" };
        writeln!(
            shim,
            "HL_PRIM {hl_ret} flight_{name}({hl_params}) {{ {prefix}flight_hl_{name}({arguments}); }}"
        )
        .unwrap();
    }
    if let Some(guard) = open_section {
        writeln!(header, "#endif /* {guard} */").unwrap();
        writeln!(shim, "#endif /* {guard} */").unwrap();
    }
    header.push_str("#ifdef __cplusplus\n}\n#endif\n#endif\n");
    let version = get_ffi_version(&surface);
    let include_guard = "#define FLIGHT_FFI_H\n";
    let header = header.replacen(
        include_guard,
        &format!("{include_guard}/* What flight_get_ffi_version returns for the library this header was generated with. */\n#define FLIGHT_FFI_VERSION \"{version}\"\n"),
        1,
    );
    std::fs::write(out.join("flight_ffi_version.txt"), version).unwrap();
    std::fs::write(out.join("flight_ffi.h"), header).unwrap();
    std::fs::write(out.join("flight_c_surface.tsv"), surface).unwrap();
    std::fs::write(out.join("flight_hl.c"), shim).unwrap();
}

/// The Flight version and the 64-bit FNV-1a hash of the surface description. The hash detects a
/// library swapped by accident; it is not a security check. It is spelled out because the standard
/// library's hashers may change between Rust releases.
pub fn get_ffi_version(surface: &str) -> String {
    let hash = surface
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            return (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        });
    return format!("{}+{hash:016x}", env!("CARGO_PKG_VERSION"));
}

// Whether `source` names the SDK type `rust` itself, at the crate root or under a module path
// (`flight_sdk::interaction::contract::NodeInteractionStateRef`), and not merely a longer type
// that starts with the same name.
fn mentions_sdk_type(source: &str, rust: &str) -> bool {
    let is_ident = |c: char| return c.is_alphanumeric() || c == '_';
    let needle = format!("::{rust}");
    return source.match_indices(&needle).any(|(index, _)| {
        let path_start = source[..index]
            .rfind(|c: char| return !is_ident(c) && c != ':')
            .map_or(0, |start| return start + 1);
        let rest = &source[index + needle.len()..];
        return source[path_start..index].starts_with("flight_sdk") && !rest.starts_with(is_ident);
    });
}

// The v1 native-window record, shared by the caller-WGPU section (the caller lends Flight its window)
// and the native-loop section (Flight lends a caller its own window). Either section may come first,
// so the declaration is include-guarded.
const NATIVE_WINDOW_DESCRIPTOR_C: &str = "#ifndef FLIGHT_NATIVE_WINDOW_DESCRIPTOR_V1\n\
#define FLIGHT_NATIVE_WINDOW_DESCRIPTOR_V1 1\n\
/* FlightNativeWindowDescriptor v1 uses only scalar fields. Set struct_size\n\
to sizeof(FlightNativeWindowDescriptor); larger future records are accepted and trailing bytes\n\
are ignored. Handed to Flight, the caller keeps the tagged native objects live on the\n\
creating thread through surface suspension or context destruction; lent by Flight, the values are\n\
borrowed from a Flight window. Android uses a borrowed ANativeWindow pointer in window, all other payload fields zero. */\n\
#define FLIGHT_NATIVE_WINDOW_XLIB 1u\n\
#define FLIGHT_NATIVE_WINDOW_XCB 2u\n\
#define FLIGHT_NATIVE_WINDOW_WAYLAND 3u\n\
#define FLIGHT_NATIVE_WINDOW_ANDROID 4u\n\
#define FLIGHT_NATIVE_WINDOW_WIN32 5u\n\
#define FLIGHT_NATIVE_WINDOW_APPKIT 6u\n\
typedef struct FlightNativeWindowDescriptor {\n\
  uint32_t struct_size;\n\
  uint32_t kind; /* one FLIGHT_NATIVE_WINDOW_* tag */\n\
  uintptr_t display; /* optional Xlib Display/XCB connection; required wl_display */\n\
  uintptr_t window; /* Xlib Window, XCB xcb_window_t, or wl_surface pointer bits */\n\
  uintptr_t auxiliary; /* reserved in v1; must be zero */\n\
  int32_t screen; /* X11 screen; zero for Wayland */\n\
  uint32_t visual_id; /* optional Xlib/XCB visual; zero when unspecified */\n\
} FlightNativeWindowDescriptor;\n\
#endif\n";

// The render-only WGPU resources a custom draw binds, each its own C type so a caller cannot pass
// one kind where another is expected.
const WGPU_CUSTOM_DRAW_RESOURCE_C_HANDLES: &[(&str, &str)] = &[
    ("FfiWgpuBindGroup", "FlightWgpuBindGroup"),
    (
        "FfiWgpuBindGroupDescriptor",
        "FlightWgpuBindGroupDescriptor",
    ),
    ("FfiWgpuBindGroupLayout", "FlightWgpuBindGroupLayout"),
    (
        "FfiWgpuBindGroupLayoutDescriptor",
        "FlightWgpuBindGroupLayoutDescriptor",
    ),
    ("FfiWgpuBuffer", "FlightWgpuBuffer"),
    ("FfiWgpuCustomRenderTarget", "FlightWgpuCustomRenderTarget"),
    ("FfiWgpuRenderPipeline", "FlightWgpuRenderPipeline"),
    (
        "FfiWgpuRenderPipelineDescriptor",
        "FlightWgpuRenderPipelineDescriptor",
    ),
    ("FfiWgpuSampler", "FlightWgpuSampler"),
    ("FfiWgpuSamplerDescriptor", "FlightWgpuSamplerDescriptor"),
    ("FfiWgpuShaderModule", "FlightWgpuShaderModule"),
    ("FfiWgpuTextureView", "FlightWgpuTextureView"),
];
