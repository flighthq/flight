use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::ffi_surface::{FfiSignature, FfiSurface};
use crate::haxe_common::{collect_opaque_types, scalar_to_haxe, to_snake_case, write_if_changed};
use crate::parse::{
    CrateExports, ParsedStruct, collect_pub_optional_scalar_structs, to_camel_case, to_pascal_case,
};
use crate::raw_extern::declared_native_symbols;

// A generated `Option<scalar>` record field crosses through an exact four-operation family:
// has/clear operate on the record, get writes through a typed scalar reference and set takes the
// scalar by value. Keeping this inventory surface-derived prevents a coincidentally named SDK
// function or a partial family from becoming a typed property.

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OptionalScalarField {
    pub owner: String,
    pub field: String,
    pub scalar: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionalScalarFields {
    pub bound: Vec<OptionalScalarField>,
    pub errors: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeOptionTarget {
    Hl,
    Cpp,
}

impl NativeOptionTarget {
    pub(crate) fn backend(self) -> &'static str {
        match self {
            Self::Hl => "_hl",
            Self::Cpp => "_cpp",
        }
    }

    pub(crate) fn handle(self) -> &'static str {
        match self {
            Self::Hl => "hl.Bytes",
            Self::Cpp => "cpp.Star<cpp.Void>",
        }
    }

    pub(crate) fn attribute(self, symbol: &str) -> String {
        match self {
            Self::Hl => format!("@:hlNative(\"flight\", \"{symbol}\")"),
            Self::Cpp => format!("@:native(\"{symbol}\")"),
        }
    }
}

#[derive(Clone, Copy)]
struct ScalarCarriers {
    c_value: &'static str,
    c_pointer: &'static str,
    hl_value: &'static str,
    hl_reference: &'static str,
    hl_storage: &'static str,
    cpp_storage: &'static str,
}

fn scalar_carriers(scalar: &str) -> Option<ScalarCarriers> {
    Some(match scalar {
        "f32" => ScalarCarriers {
            c_value: "float",
            c_pointer: "float *",
            hl_value: "_F32",
            hl_reference: "_REF(_F32)",
            hl_storage: "Single",
            cpp_storage: "cpp.Float32",
        },
        "f64" => ScalarCarriers {
            c_value: "double",
            c_pointer: "double *",
            hl_value: "_F64",
            hl_reference: "_REF(_F64)",
            hl_storage: "Float",
            cpp_storage: "cpp.Float64",
        },
        "i32" => ScalarCarriers {
            c_value: "int32_t",
            c_pointer: "int32_t *",
            hl_value: "_I32",
            hl_reference: "_REF(_I32)",
            hl_storage: "Int",
            cpp_storage: "cpp.Int32",
        },
        "u32" => ScalarCarriers {
            c_value: "uint32_t",
            c_pointer: "uint32_t *",
            hl_value: "_I32",
            hl_reference: "_REF(_I32)",
            hl_storage: "Int",
            cpp_storage: "cpp.UInt32",
        },
        "u8" => ScalarCarriers {
            c_value: "uint8_t",
            c_pointer: "uint8_t *",
            hl_value: "_I32",
            hl_reference: "_REF(_UI8)",
            hl_storage: "hl.UI8",
            cpp_storage: "cpp.UInt8",
        },
        "u16" => ScalarCarriers {
            c_value: "uint16_t",
            c_pointer: "uint16_t *",
            hl_value: "_I32",
            hl_reference: "_REF(_UI16)",
            hl_storage: "hl.UI16",
            cpp_storage: "cpp.UInt16",
        },
        "bool" => ScalarCarriers {
            c_value: "bool",
            c_pointer: "bool *",
            hl_value: "_BOOL",
            hl_reference: "_REF(_BOOL)",
            hl_storage: "Bool",
            cpp_storage: "Bool",
        },
        _ => return None,
    })
}

fn option_scalar(ty: &str) -> Option<&str> {
    let scalar = ty.strip_prefix("Option<")?.strip_suffix('>')?;
    scalar_carriers(scalar)?;
    return Some(scalar);
}

fn signature(ret: &str, params: &[&str]) -> FfiSignature {
    return FfiSignature {
        ret: ret.to_string(),
        params: params.iter().map(|value| (*value).to_string()).collect(),
    };
}

fn expected_family(field: &OptionalScalarField) -> Vec<(String, FfiSignature, FfiSignature)> {
    let carriers = scalar_carriers(&field.scalar).unwrap();
    let suffix = format!("{}_{}", to_snake_case(&field.owner), field.field);
    return vec![
        (
            format!("flight_has_{suffix}"),
            signature("bool", &["void *"]),
            signature("_BOOL", &["_BYTES"]),
        ),
        (
            format!("flight_clear_{suffix}"),
            signature("bool", &["void *"]),
            signature("_BOOL", &["_BYTES"]),
        ),
        (
            format!("flight_get_{suffix}"),
            signature("bool", &["void *", carriers.c_pointer]),
            signature("_BOOL", &["_BYTES", carriers.hl_reference]),
        ),
        (
            format!("flight_set_{suffix}"),
            signature("bool", &["void *", carriers.c_value]),
            signature("_BOOL", &["_BYTES", carriers.hl_value]),
        ),
    ];
}

pub fn enforce_optional_scalar_fields(
    structs: &[ParsedStruct],
    surface: &FfiSurface,
) -> OptionalScalarFields {
    let mut result = OptionalScalarFields::default();
    for parsed in structs {
        let owner = &parsed.name;
        for parsed_field in &parsed.fields {
            let Some(scalar) = option_scalar(&parsed_field.ty) else {
                continue;
            };
            let field = OptionalScalarField {
                owner: owner.clone(),
                field: parsed_field.name.clone(),
                scalar: scalar.to_string(),
            };
            let expected = expected_family(&field);
            let any_present = expected
                .iter()
                .any(|(symbol, _, _)| surface.c.contains_key(symbol) || surface.hl.contains_key(symbol));
            if !any_present {
                continue;
            }
            let mut family_errors = Vec::new();
            for (symbol, expected_c, expected_hl) in expected {
                match surface.c.get(&symbol) {
                    Some(actual) if *actual == expected_c => {}
                    Some(actual) => family_errors.push(format!(
                        "{symbol} is {actual:?} on the C surface, expected {expected_c:?}"
                    )),
                    None => family_errors.push(format!("{symbol} is missing from the C surface")),
                }
                match surface.hl.get(&symbol) {
                    Some(actual) if *actual == expected_hl => {}
                    Some(actual) => family_errors.push(format!(
                        "{symbol} is {actual:?} on the HashLink surface, expected {expected_hl:?}"
                    )),
                    None => {
                        family_errors.push(format!("{symbol} is missing from the HashLink surface"))
                    }
                }
                if surface.native_skips.contains(&symbol) {
                    family_errors.push(format!("{symbol} is a reviewed native skip"));
                }
            }
            if family_errors.is_empty() {
                result.bound.push(field);
            } else {
                result.errors.extend(family_errors);
            }
        }
    }
    result.bound.sort();
    result.errors.sort();
    return result;
}

pub fn collect_optional_scalar_structs(
    crates_dir: &Path,
    exports: &[CrateExports],
) -> Vec<ParsedStruct> {
    let mut generated_types = std::collections::BTreeSet::new();
    for crate_export in exports {
        for function in &crate_export.fns {
            collect_opaque_types(function, &mut generated_types);
        }
        generated_types.extend(crate_export.structs.iter().map(|structure| structure.name.clone()));
    }

    let mut structs = BTreeMap::new();
    for crate_export in exports {
        let source_dir = crates_dir.join(&crate_export.dir_name).join("src");
        for structure in collect_pub_optional_scalar_structs(&source_dir) {
            if generated_types.contains(&structure.name) {
                structs.entry(structure.name.clone()).or_insert(structure);
            }
        }
    }
    structs.into_values().collect()
}

fn render_ffi_class(
    owner: &str,
    fields: &[&OptionalScalarField],
    target: NativeOptionTarget,
) -> String {
    let mut output = String::new();
    writeln!(output, "private extern class {owner}_OptionFieldFfi {{").unwrap();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let public_type = scalar_to_haxe(&field.scalar);
        let carriers = scalar_carriers(&field.scalar).unwrap();
        let out_type = match target {
            NativeOptionTarget::Hl => format!("hl.Ref<{}>", carriers.hl_storage),
            NativeOptionTarget::Cpp => format!("cpp.RawPointer<{}>", carriers.cpp_storage),
        };
        let suffix = format!("{}_{}", to_snake_case(owner), field.field);
        for (verb, params) in [
            ("has", format!("ptr:{}", target.handle())),
            ("clear", format!("ptr:{}", target.handle())),
            (
                "get",
                format!("ptr:{}, out:{out_type}", target.handle()),
            ),
            (
                "set",
                format!("ptr:{}, value:{public_type}", target.handle()),
            ),
        ] {
            let symbol = format!("flight_{verb}_{suffix}");
            writeln!(output, "\t{}", target.attribute(&symbol)).unwrap();
            writeln!(
                output,
                "\tstatic function {verb}_{haxe_name}({params}):Bool;"
            )
            .unwrap();
        }
    }
    writeln!(output, "}}").unwrap();
    return output;
}

fn render_members(fields: &[&OptionalScalarField], target: NativeOptionTarget) -> String {
    let mut output = String::new();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let pascal_name = to_pascal_case(&field.field);
        let public_type = scalar_to_haxe(&field.scalar);
        let carriers = scalar_carriers(&field.scalar).unwrap();
        let (storage, address) = match target {
            NativeOptionTarget::Hl => (carriers.hl_storage, "hl.Ref.make(out)"),
            NativeOptionTarget::Cpp => {
                (carriers.cpp_storage, "cpp.RawPointer.addressOf(out)")
            }
        };
        let zero = if field.scalar == "bool" { "false" } else { "0" };
        let ffi = format!("{}_OptionFieldFfi", field.owner);
        writeln!(
            output,
            "\tpublic var {haxe_name}(get, set):Null<{public_type}>;"
        )
        .unwrap();
        writeln!(output).unwrap();
        writeln!(
            output,
            "\tinline function get_{haxe_name}():Null<{public_type}> {{"
        )
        .unwrap();
        writeln!(output, "\t\tvar out:{storage} = {zero};").unwrap();
        writeln!(
            output,
            "\t\treturn {ffi}.get_{haxe_name}(this, {address}) ? cast out : null;"
        )
        .unwrap();
        writeln!(output, "\t}}").unwrap();
        writeln!(output).unwrap();
        writeln!(
            output,
            "\tinline function set_{haxe_name}(value:Null<{public_type}>):Null<{public_type}> {{"
        )
        .unwrap();
        writeln!(output, "\t\tif (value == null) {{").unwrap();
        writeln!(output, "\t\t\t{ffi}.clear_{haxe_name}(this);").unwrap();
        writeln!(output, "\t\t\treturn null;").unwrap();
        writeln!(output, "\t\t}}").unwrap();
        writeln!(
            output,
            "\t\t{ffi}.set_{haxe_name}(this, cast value);"
        )
        .unwrap();
        writeln!(output, "\t\treturn value;").unwrap();
        writeln!(output, "\t}}").unwrap();
        writeln!(output).unwrap();
        writeln!(
            output,
            "\tpublic inline function has{pascal_name}():Bool return {ffi}.has_{haxe_name}(this);"
        )
        .unwrap();
        writeln!(
            output,
            "\tpublic inline function clear{pascal_name}():Bool return {ffi}.clear_{haxe_name}(this);"
        )
        .unwrap();
        writeln!(output).unwrap();
    }
    return output;
}

pub fn generate_optional_scalar_fields(
    out_dir: &Path,
    fields: &[OptionalScalarField],
    target: NativeOptionTarget,
) {
    let grouped = fields.iter().fold(
        BTreeMap::<&str, Vec<&OptionalScalarField>>::new(),
        |mut grouped, field| {
            grouped.entry(&field.owner).or_default().push(field);
            grouped
        },
    );
    for (owner, owner_fields) in grouped {
        let path = out_dir
            .join("flight")
            .join(target.backend())
            .join(format!("{owner}.hx"));
        let content = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let marker = format!("abstract {owner}({}) {{", target.handle());
        assert_eq!(
            content.matches(&marker).count(),
            1,
            "{} must contain one {marker}",
            path.display()
        );
        let replacement = format!(
            "{}\n{marker}\n{}",
            render_ffi_class(owner, &owner_fields, target),
            render_members(&owner_fields, target)
        );
        write_if_changed(&path, &content.replacen(&marker, &replacement, 1));
    }
}

pub fn verify_optional_scalar_fields(
    out_dir: &Path,
    fields: &[OptionalScalarField],
    targets: &[NativeOptionTarget],
) -> Vec<String> {
    let mut errors = Vec::new();
    for target in targets {
        let backend_dir = out_dir.join("flight").join(target.backend());
        let raw_symbols = declared_native_symbols(&backend_dir.join("raw"), target.backend());
        let mut type_contents = BTreeMap::new();
        for field in fields {
            let content = type_contents.entry(&field.owner).or_insert_with(|| {
                fs::read_to_string(backend_dir.join(format!("{}.hx", field.owner)))
                    .unwrap_or_default()
            });
            for (symbol, _, _) in expected_family(field) {
                if !content.contains(&target.attribute(&symbol)) {
                    errors.push(format!(
                        "{} {symbol} is missing from the typed {} module",
                        target.backend(),
                        field.owner
                    ));
                }
                if raw_symbols.contains(&symbol) {
                    errors.push(format!(
                        "{} {symbol} was duplicated in raw externs",
                        target.backend()
                    ));
                }
            }
        }
    }
    errors.sort();
    return errors;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::{CrateExports, ParsedStruct, StructField};

    fn exports() -> Vec<CrateExports> {
        vec![CrateExports {
            dir_name: "flight-fixture".into(),
            fns: Vec::new(),
            structs: vec![ParsedStruct {
                name: "Options".into(),
                fields: vec![StructField {
                    name: "amount".into(),
                    ty: "Option<f32>".into(),
                }],
            }],
            enums: Vec::new(),
        }]
    }

    fn surface(drop: &str) -> FfiSurface {
        let mut c = BTreeMap::new();
        let mut hl = BTreeMap::new();
        let field = OptionalScalarField {
            owner: "Options".into(),
            field: "amount".into(),
            scalar: "f32".into(),
        };
        for (symbol, c_signature, hl_signature) in expected_family(&field) {
            if symbol != drop {
                c.insert(symbol.clone(), c_signature);
                hl.insert(symbol, hl_signature);
            }
        }
        FfiSurface {
            c,
            hl,
            ..FfiSurface::default()
        }
    }

    #[test]
    fn binds_only_a_complete_exact_quartet() {
        let exports = exports();
        let complete = enforce_optional_scalar_fields(&exports[0].structs, &surface(""));
        assert_eq!(complete.bound.len(), 1);
        assert!(complete.errors.is_empty());

        let partial = enforce_optional_scalar_fields(
            &exports[0].structs,
            &surface("flight_get_options_amount"),
        );
        assert!(partial.bound.is_empty());
        assert_eq!(
            partial.errors,
            ["flight_get_options_amount is missing from the C surface".to_string(),
             "flight_get_options_amount is missing from the HashLink surface".to_string()]
        );
    }

    #[test]
    fn renders_nullable_properties_and_explicit_presence_operations() {
        let field = OptionalScalarField {
            owner: "Options".into(),
            field: "amount".into(),
            scalar: "f32".into(),
        };
        let fields = [&field];
        let hl = format!(
            "{}\n{}",
            render_ffi_class("Options", &fields, NativeOptionTarget::Hl),
            render_members(&fields, NativeOptionTarget::Hl)
        );
        assert!(hl.contains("out:hl.Ref<Single>"), "{hl}");
        assert!(hl.contains("public var amount(get, set):Null<Single>"), "{hl}");
        assert!(hl.contains("hl.Ref.make(out)"), "{hl}");
        assert!(hl.contains("hasAmount():Bool"), "{hl}");
        assert!(hl.contains("clearAmount():Bool"), "{hl}");

        let cpp = format!(
            "{}\n{}",
            render_ffi_class("Options", &fields, NativeOptionTarget::Cpp),
            render_members(&fields, NativeOptionTarget::Cpp)
        );
        assert!(cpp.contains("out:cpp.RawPointer<cpp.Float32>"), "{cpp}");
        assert!(cpp.contains("cpp.RawPointer.addressOf(out)"), "{cpp}");
    }
}
