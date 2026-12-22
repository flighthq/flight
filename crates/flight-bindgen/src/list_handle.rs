use std::fs;
use std::path::Path;

// `super::` rather than `crate::`: like `byte_result`, this module stays self-contained so the
// integration tests can compile it beside their own copies of `ffi_surface` and `parse`.
use super::ffi_surface::{FfiSignature, FfiSurface};
use super::parse::CrateExports;

// Owned list handles. flight-ffi passes a slice of a vec-handle element as one tagged
// `FfiVecHandle` built and read through five generated companions: `flight_vec_<e>_create()`,
// `_push(list, value)` (copies the value), `_len(list)`, `_get(list, index)` (a borrowed element
// pointer, null out of range) and `_free(list)`. The element itself is created and released with
// `flight_create_<e>` / `flight_free_<e>`. HashLink and hxcpp bind each reviewed element as an owned
// `<E>List` and a borrowed, read-only `<E>View`; the owned element gains `create` and `free`. The C
// ABI is unchanged: these are existing flight-ffi functions, verified here before anything binds.

/// The elements whose list handles HashLink and hxcpp bind, each reviewed with a real consumer.
pub const NATIVE_LIST_HANDLE_ELEMENTS: &[&str] = &[
    "ColorKeyframe",
    "CurveKeyframe",
    "ParticleObject",
    "TextSegment",
    "VideoResourceUrl",
];

/// The outcome of checking every reviewed list element against the native surfaces: the bound
/// elements in sorted order, and every violation that must refuse generation.
#[derive(Clone, Debug, PartialEq)]
pub struct ListHandleFamilies {
    pub bound: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NativeListTarget {
    Cpp,
    Hl,
}

/// The exact C and HashLink signature every companion of `element` must have.
fn expected_family(element: &str) -> Vec<(String, FfiSignature, FfiSignature)> {
    let snake = element_snake_case(element);
    let signature = |ret: &str, params: &[&str]| FfiSignature {
        ret: ret.to_string(),
        params: params.iter().map(|param| param.to_string()).collect(),
    };
    return vec![
        (
            format!("flight_vec_{snake}_create"),
            signature("void *", &[]),
            signature("_BYTES", &[]),
        ),
        (
            format!("flight_vec_{snake}_push"),
            signature("bool", &["void *", "void *"]),
            signature("_BOOL", &["_BYTES", "_BYTES"]),
        ),
        (
            format!("flight_vec_{snake}_len"),
            signature("size_t", &["void *"]),
            signature("_I32", &["_BYTES"]),
        ),
        (
            format!("flight_vec_{snake}_get"),
            signature("void *", &["void *", "size_t"]),
            signature("_BYTES", &["_BYTES", "_I32"]),
        ),
        (
            format!("flight_vec_{snake}_free"),
            signature("void", &["void *"]),
            signature("_VOID", &["_BYTES"]),
        ),
        (
            format!("flight_create_{snake}"),
            signature("void *", &[]),
            signature("_BYTES", &[]),
        ),
        (
            format!("flight_free_{snake}"),
            signature("void", &["void *"]),
            signature("_VOID", &["_BYTES"]),
        ),
    ];
}

pub fn check_list_handle_family(surface: &FfiSurface, element: &str) -> Result<(), String> {
    for (symbol, c_expected, hl_expected) in expected_family(element) {
        match surface.c.get(&symbol) {
            None => return Err(format!("{symbol} is missing from the C surface")),
            Some(actual) if *actual != c_expected => {
                return Err(format!(
                    "{symbol} is {actual:?} on the C surface, expected {c_expected:?}"
                ));
            }
            Some(_) => {}
        }
        match surface.hl.get(&symbol) {
            None => return Err(format!("{symbol} is missing from the HashLink surface")),
            Some(actual) if *actual != hl_expected => {
                return Err(format!(
                    "{symbol} is {actual:?} on the HashLink surface, expected {hl_expected:?}"
                ));
            }
            Some(_) => {}
        }
        if surface.native_skips.contains(&symbol) {
            return Err(format!("{symbol} is a native skip"));
        }
    }
    return Ok(());
}

fn element_snake_case(element: &str) -> String {
    let mut out = String::new();
    for (index, character) in element.chars().enumerate() {
        if character.is_ascii_uppercase() {
            if index > 0 {
                out.push('_');
            }
            out.push(character.to_ascii_lowercase());
        } else {
            out.push(character);
        }
    }
    return out;
}

/// Checks every reviewed element: it must be a parsed SDK struct, no SDK type may already own the
/// generated `<E>List` / `<E>View` names, and its seven companions must match exactly on both native
/// surfaces. Any error refuses generation.
pub fn enforce_list_handle_families(
    exports: &[CrateExports],
    surface: &FfiSurface,
    elements: &[&str],
) -> ListHandleFamilies {
    let mut errors = Vec::new();
    let mut bound = Vec::new();
    for element in elements {
        let mut parsed = false;
        for crate_export in exports {
            for parsed_struct in &crate_export.structs {
                if parsed_struct.name == *element {
                    parsed = true;
                }
                if parsed_struct.name == list_type(element)
                    || parsed_struct.name == view_type(element)
                {
                    errors.push(format!(
                        "{} defines a type named {}, which the generated {element} list handle owns",
                        crate_export.dir_name, parsed_struct.name
                    ));
                }
            }
        }
        if !parsed {
            errors.push(format!("{element} is not a parsed SDK struct"));
            continue;
        }
        match check_list_handle_family(surface, element) {
            Ok(()) => bound.push(element.to_string()),
            Err(reason) => errors.push(format!("{element} list handle: {reason}")),
        }
    }
    bound.sort();
    return ListHandleFamilies { bound, errors };
}

pub fn list_type(element: &str) -> String {
    return format!("{element}List");
}

/// The public Haxe type a borrowed list view may safely forward through the owned element. Fields
/// outside this exact set stay off the view rather than becoming `Dynamic` or naming an owner
/// property no typed native pass generated.
pub fn list_view_field_type(ty: &str) -> Option<String> {
    let scalar = |ty| match ty {
        "f32" => Some("Single"),
        "f64" => Some("Float"),
        "bool" => Some("Bool"),
        "i8" | "i16" | "i32" | "isize" | "u8" | "u16" | "u32" | "usize" => Some("Int"),
        "i64" | "u64" => Some("haxe.Int64"),
        _ => None,
    };
    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|ty| ty.strip_suffix('>'))
    {
        if inner == "String" {
            return Some("Null<String>".to_string());
        }
        return scalar(inner).map(|ty| format!("Null<{ty}>"));
    }
    return scalar(ty).map(str::to_string);
}

/// The owned `<E>List` source for one native package. Its `get` returns the borrowed `<E>View`.
pub fn list_handle_source(package: &str, element: &str, target: NativeListTarget) -> String {
    let snake = element_snake_case(element);
    let list = list_type(element);
    let view = view_type(element);
    let (raw, native) = native_handle(target);
    let owned = format!("{package}.{element}");
    let mut natives = String::new();
    for (name, symbol, params, ret) in [
        (
            "create",
            format!("flight_vec_{snake}_create"),
            String::new(),
            raw.to_string(),
        ),
        (
            "push",
            format!("flight_vec_{snake}_push"),
            format!("list:{raw}, value:{raw}"),
            "Bool".to_string(),
        ),
        (
            "length",
            format!("flight_vec_{snake}_len"),
            format!("list:{raw}"),
            "Int".to_string(),
        ),
        (
            "get",
            format!("flight_vec_{snake}_get"),
            format!("list:{raw}, index:Int"),
            raw.to_string(),
        ),
        (
            "free",
            format!("flight_vec_{snake}_free"),
            format!("list:{raw}"),
            "Void".to_string(),
        ),
    ] {
        natives.push_str(&format!(
            "\t{}\n\tstatic function {name}({params}):{ret};\n",
            native(&symbol)
        ));
    }
    return format!(
        "package {package};\n\n\
private extern class {list}_Ffi {{\n{natives}}}\n\n\
/** Generated by flight-bindgen. An owned list of {element} values (flight-ffi `flight_vec_{snake}`).
\tThe caller owns it and releases it with `free` exactly once. `push` copies the value, so the
\tcaller still frees its own {element}. `get` returns a borrowed, read-only {view}; it stays
\tvalid only until the next `push`, the next call that writes this list, or `free`. */
abstract {list}({raw}) {{
\tpublic static inline function create():{list} return cast {list}_Ffi.create();
\tpublic var length(get, never):Int;
\tinline function get_length():Int return {list}_Ffi.length(cast this);
\tpublic inline function push(value:{owned}):Bool return {list}_Ffi.push(cast this, cast value);
\tpublic inline function get(index:Int):{package}.{view} {{
\t\t// An Int local: hxcpp's native length is size_t, which String concatenation cannot take.
\t\tvar count:Int = get_length();
\t\tif (index < 0 || index >= count) throw new haxe.Exception('{list} index $index is outside 0...$count');
\t\treturn cast {list}_Ffi.get(cast this, index);
\t}}
\tpublic inline function free():Void {list}_Ffi.free(cast this);
}}
"
    );
}

/// The `create` and `free` natives and members the owned element gains, spliced into its generated
/// type file: `natives` joins the element's private `_Ffi` class, `members` its abstract.
pub fn owned_element_api(element: &str, target: NativeListTarget) -> (String, String) {
    let snake = element_snake_case(element);
    let (raw, native) = native_handle(target);
    let natives = format!(
        "\t{}\n\tstatic function create():{raw};\n\t{}\n\tstatic function free(ptr:{raw}):Void;\n",
        native(&format!("flight_create_{snake}")),
        native(&format!("flight_free_{snake}")),
    );
    let members = format!(
        "\t/** Creates an owned {element} at its SDK default; release it with `free` exactly once. */\n\
         \tpublic static inline function create():{element} return cast {element}_Ffi.create();\n\n\
         \tpublic inline function free():Void {element}_Ffi.free(cast this);\n"
    );
    return (natives, members);
}

/// Splices the owned element API into the element's generated type file: the natives join its
/// `_Ffi` class, or open one before its abstract when every field binds by layout offset and the
/// file has none, and the members close its abstract. `None` when the file has no abstract.
pub fn splice_owned_element_api(
    type_source: &str,
    element: &str,
    target: NativeListTarget,
) -> Option<String> {
    let (natives, members) = owned_element_api(element, target);
    let ffi_open = format!("private extern class {element}_Ffi {{\n");
    let abstract_open = format!("abstract {element}(");
    let abstract_at = type_source.find(&abstract_open)?;
    let mut out = match type_source.find(&ffi_open) {
        Some(at) => {
            let at = at + ffi_open.len();
            format!("{}{natives}{}", &type_source[..at], &type_source[at..])
        }
        None => format!(
            "{}{ffi_open}{natives}}}\n\n{}",
            &type_source[..abstract_at],
            &type_source[abstract_at..]
        ),
    };
    let close = out.trim_end().rfind('}')?;
    out.insert_str(close, &format!("\n{members}"));
    return Some(out);
}

/// The borrowed `<E>View` source: read-only getters over the element's readable fields, forwarded
/// through the owned element's own getters. It has no setters and no `free`.
pub fn view_source(
    package: &str,
    element: &str,
    fields: &[(String, String)],
    target: NativeListTarget,
) -> String {
    let view = view_type(element);
    let list = list_type(element);
    let (raw, _) = native_handle(target);
    let mut members = String::new();
    for (name, haxe_ty) in fields {
        members.push_str(&format!(
            "\tpublic var {name}(get, never):{haxe_ty};\n\
             \tinline function get_{name}():{haxe_ty} return (cast this : {package}.{element}).{name};\n"
        ));
    }
    return format!(
        "package {package};\n\n\
/** Generated by flight-bindgen. A borrowed, read-only {element} inside a {list}. It is never
\tfreed by the caller and is invalid after the next `push`, the next call that writes the list, or
\tthe list's `free`. */
abstract {view}({raw}) {{
{members}}}
"
    );
}

/// Checks the generated tree on every native backend: each bound element has its list with all five
/// companions, a view with no `free`, and an owned element with `create` and `free`.
pub fn verify_list_handle_modules(out_dir: &Path, bound: &[String]) -> Vec<String> {
    let mut errors = Vec::new();
    for backend in ["_hl", "_cpp"] {
        let dir = out_dir.join("flight").join(backend);
        if !dir.is_dir() {
            continue;
        }
        let read =
            |name: &str| fs::read_to_string(dir.join(format!("{name}.hx"))).unwrap_or_default();
        for element in bound {
            let snake = element_snake_case(element);
            let list = read(&list_type(element));
            for operation in ["create", "push", "len", "get", "free"] {
                if !list.contains(&format!("\"flight_vec_{snake}_{operation}\"")) {
                    errors.push(format!(
                        "{backend}/{}.hx does not bind flight_vec_{snake}_{operation}",
                        list_type(element)
                    ));
                }
            }
            let view = read(&view_type(element));
            if view.is_empty() {
                errors.push(format!("{backend}/{}.hx is missing", view_type(element)));
            }
            if view.contains("function free") || view.contains("function set_") {
                errors.push(format!(
                    "{backend}/{}.hx exposes free or a setter on a borrowed view",
                    view_type(element)
                ));
            }
            let owned = read(element);
            for symbol in [
                format!("flight_create_{snake}"),
                format!("flight_free_{snake}"),
            ] {
                if !owned.contains(&format!("\"{symbol}\"")) {
                    errors.push(format!("{backend}/{element}.hx does not bind {symbol}"));
                }
            }
        }
    }
    return errors;
}

pub fn view_type(element: &str) -> String {
    return format!("{element}View");
}

fn native_handle(target: NativeListTarget) -> (&'static str, fn(&str) -> String) {
    return match target {
        NativeListTarget::Hl => ("hl.Bytes", |symbol| {
            format!("@:hlNative(\"flight\", \"{symbol}\")")
        }),
        NativeListTarget::Cpp => ("cpp.Star<cpp.Void>", |symbol| {
            format!("@:native(\"{symbol}\")")
        }),
    };
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::parse::{ParsedStruct, StructField};

    fn family_surface(
        drop: &str,
        c_drift: Option<(&str, &str)>,
        hl_drift: Option<(&str, &str)>,
    ) -> FfiSurface {
        let mut header = String::new();
        let mut hl = String::new();
        for (symbol, c, prim) in [
            (
                "flight_vec_particle_object_create",
                "void * {}(void);",
                "DEFINE_PRIM(_BYTES, {}, _NO_ARG);",
            ),
            (
                "flight_vec_particle_object_push",
                "bool {}(void * arg0, void * arg1);",
                "DEFINE_PRIM(_BOOL, {}, _BYTES _BYTES);",
            ),
            (
                "flight_vec_particle_object_len",
                "size_t {}(void * arg0);",
                "DEFINE_PRIM(_I32, {}, _BYTES);",
            ),
            (
                "flight_vec_particle_object_get",
                "void * {}(void * arg0, size_t arg1);",
                "DEFINE_PRIM(_BYTES, {}, _BYTES _I32);",
            ),
            (
                "flight_vec_particle_object_free",
                "void {}(void * arg0);",
                "DEFINE_PRIM(_VOID, {}, _BYTES);",
            ),
            (
                "flight_create_particle_object",
                "void * {}(void);",
                "DEFINE_PRIM(_BYTES, {}, _NO_ARG);",
            ),
            (
                "flight_free_particle_object",
                "void {}(void * arg0);",
                "DEFINE_PRIM(_VOID, {}, _BYTES);",
            ),
        ] {
            if symbol == drop {
                continue;
            }
            let c = match c_drift {
                Some((drifted, replacement)) if drifted == symbol => replacement,
                _ => c,
            };
            let prim = match hl_drift {
                Some((drifted, replacement)) if drifted == symbol => replacement,
                _ => prim,
            };
            header.push_str(&c.replace("{}", symbol));
            header.push('\n');
            hl.push_str(&prim.replace("{}", symbol));
            hl.push('\n');
        }
        return FfiSurface {
            c: crate::ffi_surface::parse_ffi_header(&header),
            hl: crate::ffi_surface::parse_hl_primitives(&hl),
            native_skips: BTreeSet::new(),
            host_sections: BTreeMap::new(),
            described: std::collections::BTreeMap::new(),
            omitted_field_accessors: std::collections::BTreeSet::new(),
        };
    }

    fn exports(structs: &[&str]) -> Vec<CrateExports> {
        return vec![CrateExports {
            dir_name: "flight-particles".to_string(),
            fns: Vec::new(),
            structs: structs
                .iter()
                .map(|name| ParsedStruct {
                    name: name.to_string(),
                    fields: vec![StructField {
                        name: "x".to_string(),
                        ty: "f32".to_string(),
                    }],
                })
                .collect(),
            enums: Vec::new(),
        }];
    }

    #[test]
    fn family_binds_only_when_all_seven_companions_match_on_both_surfaces() {
        assert_eq!(
            check_list_handle_family(&family_surface("", None, None), "ParticleObject"),
            Ok(())
        );

        let missing = check_list_handle_family(
            &family_surface("flight_vec_particle_object_push", None, None),
            "ParticleObject",
        );
        assert_eq!(
            missing,
            Err("flight_vec_particle_object_push is missing from the C surface".to_string())
        );
        let c_drift = check_list_handle_family(
            &family_surface(
                "",
                Some((
                    "flight_vec_particle_object_get",
                    "void * {}(void * arg0, int32_t arg1);",
                )),
                None,
            ),
            "ParticleObject",
        );
        assert!(
            c_drift
                .unwrap_err()
                .starts_with("flight_vec_particle_object_get is ")
        );
        let hl_drift = check_list_handle_family(
            &family_surface(
                "",
                None,
                Some((
                    "flight_free_particle_object",
                    "DEFINE_PRIM(_BOOL, {}, _BYTES);",
                )),
            ),
            "ParticleObject",
        );
        assert!(hl_drift.unwrap_err().contains("on the HashLink surface"));
        let mut skipped = family_surface("", None, None);
        skipped
            .native_skips
            .insert("flight_vec_particle_object_len".to_string());
        assert_eq!(
            check_list_handle_family(&skipped, "ParticleObject"),
            Err("flight_vec_particle_object_len is a native skip".to_string())
        );
    }

    #[test]
    fn enforcement_refuses_unparsed_elements_and_types_that_own_the_generated_names() {
        let surface = family_surface("", None, None);
        let bound = enforce_list_handle_families(
            &exports(&["ParticleObject"]),
            &surface,
            &["ParticleObject"],
        );
        assert_eq!(bound.bound, ["ParticleObject"]);
        assert!(bound.errors.is_empty());

        let unparsed = enforce_list_handle_families(&exports(&[]), &surface, &["ParticleObject"]);
        assert!(unparsed.bound.is_empty());
        assert_eq!(
            unparsed.errors,
            ["ParticleObject is not a parsed SDK struct"]
        );

        let collision = enforce_list_handle_families(
            &exports(&["ParticleObject", "ParticleObjectView"]),
            &surface,
            &["ParticleObject"],
        );
        assert_eq!(
            collision.errors,
            [
                "flight-particles defines a type named ParticleObjectView, which the generated ParticleObject list handle owns"
            ]
        );
    }

    #[test]
    fn reviewed_list_inventories_are_exact_sorted_and_view_fields_stay_typed() {
        assert!(NATIVE_LIST_HANDLE_ELEMENTS.is_sorted());
        // Every reviewed element is a struct the export scan finds, including one a crate
        // re-exports by name through its contract module (`VideoResourceUrl`).
        let crates_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let exports = crate::parse::scan_all_crates(crates_dir);
        for element in NATIVE_LIST_HANDLE_ELEMENTS {
            assert!(
                exports
                    .iter()
                    .any(|crate_export| crate_export.structs.iter().any(|s| s.name == *element)),
                "{element} is not a parsed SDK struct"
            );
        }
        assert_eq!(list_view_field_type("f32").as_deref(), Some("Single"));
        assert_eq!(
            list_view_field_type("Option<bool>").as_deref(),
            Some("Null<Bool>")
        );
        assert_eq!(
            list_view_field_type("Option<String>").as_deref(),
            Some("Null<String>")
        );
        assert_eq!(list_view_field_type("String"), None);
        assert_eq!(list_view_field_type("Ref<Texture>"), None);
    }

    #[test]
    fn generated_list_view_and_owned_element_keep_ownership_apart() {
        for (package, target) in [
            ("flight._hl", NativeListTarget::Hl),
            ("flight._cpp", NativeListTarget::Cpp),
        ] {
            let list = list_handle_source(package, "ParticleObject", target);
            for operation in ["create", "push", "len", "get", "free"] {
                assert!(
                    list.contains(&format!("\"flight_vec_particle_object_{operation}\"")),
                    "{list}"
                );
            }
            assert!(list.contains(&format!(
                "public inline function get(index:Int):{package}.ParticleObjectView"
            )));
            // hxcpp types the native length as size_t: the message concatenates an Int local only.
            assert!(list.contains("var count:Int = get_length();"), "{list}");
            assert!(!list.contains("${get_length()}"), "{list}");

            let fields = [
                ("x".to_string(), "Single".to_string()),
                ("visible".to_string(), "Bool".to_string()),
            ];
            let view = view_source(package, "ParticleObject", &fields, target);
            assert!(view.contains("public var x(get, never):Single;"), "{view}");
            assert!(
                !view.contains("function free") && !view.contains("function set_"),
                "{view}"
            );

            let owned = "package p;\n\nprivate extern class ParticleObject_Ffi {\n}\n\nabstract ParticleObject(hl.Bytes) {\n}\n";
            let spliced = splice_owned_element_api(owned, "ParticleObject", target).unwrap();
            assert!(
                spliced.contains("\"flight_create_particle_object\""),
                "{spliced}"
            );
            assert!(spliced.contains(
                "public inline function free():Void ParticleObject_Ffi.free(cast this);"
            ));
            assert!(spliced.trim_end().ends_with('}'));
            // With layout offsets every field reads from the handle's bytes, so the file has no _Ffi
            // class yet: the splice opens one before the abstract.
            let offset_only = "package p;\n\nabstract ParticleObject(hl.Bytes) {\n\tpublic var x(get, set):Single;\n}\n";
            let spliced = splice_owned_element_api(offset_only, "ParticleObject", target).unwrap();
            let ffi_at = spliced
                .find("private extern class ParticleObject_Ffi {")
                .unwrap();
            assert!(
                ffi_at < spliced.find("abstract ParticleObject(").unwrap(),
                "{spliced}"
            );
            assert!(
                spliced.contains("\"flight_free_particle_object\""),
                "{spliced}"
            );
            assert!(spliced.contains("public static inline function create():ParticleObject"));
            assert_eq!(
                splice_owned_element_api("package p;\n", "ParticleObject", target),
                None,
                "a file without the element's abstract cannot receive create and free"
            );
        }
    }
}
