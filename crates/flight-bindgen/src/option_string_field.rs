use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::ffi_surface::{FfiSignature, FfiSurface};
use crate::haxe_common::{to_snake_case, write_if_changed};
use crate::option_field::NativeOptionTarget;
use crate::parse::{
    ParsedStruct, SCAN_CRATES, collect_pub_optional_string_structs, to_camel_case, to_pascal_case,
};
use crate::raw_extern::declared_native_symbols;

// A generated `Option<String>` field has a deliberately asymmetric native ownership contract:
// get returns a fresh `char *` released exactly once with `flight_free_string`, while set borrows
// `const char *` only long enough to copy it into the Rust String. This pass binds only a complete,
// exact has/clear/get/set quartet and keeps the ownership conversion inside the public property.

// These source fields intentionally expose only readers on the native surface. Keeping the exact
// owner/field and reason here prevents a read-only partial family from weakening quartet validation.
const OPTIONAL_STRING_FIELD_EXCLUSIONS: &[(&str, &str, &str)] = &[(
    "FileDialogHandle",
    "path",
    "host-issued dialog handles are read-only, so native code receives has/get readers without clear/set writers",
)];

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OptionalStringField {
    pub owner: String,
    pub field: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionalStringFields {
    pub bound: Vec<OptionalStringField>,
    pub errors: Vec<String>,
}

fn signature(ret: &str, params: &[&str]) -> FfiSignature {
    return FfiSignature {
        ret: ret.to_string(),
        params: params.iter().map(|value| (*value).to_string()).collect(),
    };
}

fn expected_family(field: &OptionalStringField) -> Vec<(String, FfiSignature, FfiSignature)> {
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
            signature("char *", &["void *"]),
            signature("_BYTES", &["_BYTES"]),
        ),
        (
            format!("flight_set_{suffix}"),
            signature("bool", &["void *", "const char *"]),
            signature("_BOOL", &["_BYTES", "_BYTES"]),
        ),
    ];
}

pub fn enforce_optional_string_fields(
    structs: &[ParsedStruct],
    surface: &FfiSurface,
) -> OptionalStringFields {
    let mut result = OptionalStringFields::default();
    for structure in structs {
        for parsed_field in &structure.fields {
            if OPTIONAL_STRING_FIELD_EXCLUSIONS
                .iter()
                .any(|(owner, field, _)| {
                    structure.name == *owner && parsed_field.name == *field
                })
            {
                continue;
            }
            if parsed_field.ty != "Option<String>" {
                continue;
            }
            let field = OptionalStringField {
                owner: structure.name.clone(),
                field: parsed_field.name.clone(),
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

pub fn collect_optional_string_structs(crates_dir: &Path) -> Vec<ParsedStruct> {
    return collect_optional_string_structs_from_crates(crates_dir, SCAN_CRATES);
}

fn collect_optional_string_structs_from_crates(
    crates_dir: &Path,
    crate_names: &[&str],
) -> Vec<ParsedStruct> {
    let mut structs = BTreeMap::new();
    for crate_name in crate_names {
        let source_dir = crates_dir.join(crate_name).join("src");
        for structure in collect_pub_optional_string_structs(&source_dir) {
            structs.entry(structure.name.clone()).or_insert(structure);
        }
    }
    structs.into_values().collect()
}

fn owned_string_type(target: NativeOptionTarget) -> &'static str {
    match target {
        NativeOptionTarget::Hl => "hl.Bytes",
        NativeOptionTarget::Cpp => "cpp.RawPointer<cpp.Char>",
    }
}

fn borrowed_string_type(target: NativeOptionTarget) -> &'static str {
    match target {
        NativeOptionTarget::Hl => "hl.Bytes",
        NativeOptionTarget::Cpp => "cpp.ConstCharStar",
    }
}

fn render_ffi_class(
    owner: &str,
    fields: &[&OptionalStringField],
    target: NativeOptionTarget,
) -> String {
    let mut output = String::new();
    writeln!(output, "private extern class {owner}_OptionStringFieldFfi {{").unwrap();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let suffix = format!("{}_{}", to_snake_case(owner), field.field);
        for (verb, params, ret) in [
            ("has", format!("ptr:{}", target.handle()), "Bool"),
            ("clear", format!("ptr:{}", target.handle()), "Bool"),
            ("get", format!("ptr:{}", target.handle()), owned_string_type(target)),
            (
                "set",
                format!("ptr:{}, value:{}", target.handle(), borrowed_string_type(target)),
                "Bool",
            ),
        ] {
            let symbol = format!("flight_{verb}_{suffix}");
            writeln!(output, "\t{}", target.attribute(&symbol)).unwrap();
            writeln!(output, "\tstatic function {verb}_{haxe_name}({params}):{ret};").unwrap();
        }
    }
    writeln!(output, "}}").unwrap();
    return output;
}

fn render_owned_string_ffi(target: NativeOptionTarget) -> String {
    return format!(
        "package flight.{};\n\n@:noCompletion extern class OptionStringFieldFfi {{\n\t{}\n\tpublic static function freeString(value:{}):Void;\n}}\n",
        target.backend(),
        target.attribute("flight_free_string"),
        owned_string_type(target)
    );
}

fn render_getter(
    output: &mut String,
    ffi: &str,
    haxe_name: &str,
    target: NativeOptionTarget,
) {
    writeln!(output, "\tinline function get_{haxe_name}():Null<String> {{").unwrap();
    writeln!(output, "\t\tvar raw = {ffi}.get_{haxe_name}(this);").unwrap();
    writeln!(output, "\t\tif (raw == null) return null;").unwrap();
    match target {
        NativeOptionTarget::Hl => {
            writeln!(
                output,
                "\t\tvar value = @:privateAccess String.fromUTF8(raw);"
            )
            .unwrap();
            writeln!(
                output,
                "\t\tflight.{}.OptionStringFieldFfi.freeString(raw);",
                target.backend()
            )
            .unwrap();
        }
        NativeOptionTarget::Cpp => {
            writeln!(
                output,
                "\t\tvar value:String = (cast raw : cpp.ConstCharStar);"
            )
            .unwrap();
            writeln!(
                output,
                "\t\tflight.{}.OptionStringFieldFfi.freeString(raw);",
                target.backend()
            )
            .unwrap();
        }
    }
    writeln!(output, "\t\treturn value;").unwrap();
    writeln!(output, "\t}}").unwrap();
}

fn render_setter(
    output: &mut String,
    ffi: &str,
    haxe_name: &str,
    target: NativeOptionTarget,
) {
    writeln!(
        output,
        "\tinline function set_{haxe_name}(value:Null<String>):Null<String> {{"
    )
    .unwrap();
    writeln!(output, "\t\tif (value == null) {{").unwrap();
    writeln!(output, "\t\t\t{ffi}.clear_{haxe_name}(this);").unwrap();
    writeln!(output, "\t\t\treturn null;").unwrap();
    writeln!(output, "\t\t}}").unwrap();
    match target {
        NativeOptionTarget::Hl => {
            writeln!(output, "\t\tvar encoded = haxe.io.Bytes.ofString(value);").unwrap();
            writeln!(
                output,
                "\t\tvar raw = new hl.Bytes(encoded.length + 1);"
            )
            .unwrap();
            writeln!(
                output,
                "\t\traw.blit(0, encoded.getData(), 0, encoded.length);"
            )
            .unwrap();
            writeln!(output, "\t\traw.setUI8(encoded.length, 0);").unwrap();
            writeln!(output, "\t\t{ffi}.set_{haxe_name}(this, raw);").unwrap();
        }
        NativeOptionTarget::Cpp => {
            writeln!(
                output,
                "\t\t{ffi}.set_{haxe_name}(this, cast value);"
            )
            .unwrap();
        }
    }
    writeln!(output, "\t\treturn value;").unwrap();
    writeln!(output, "\t}}").unwrap();
}

fn render_members(fields: &[&OptionalStringField], target: NativeOptionTarget) -> String {
    let mut output = String::new();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let pascal_name = to_pascal_case(&field.field);
        let ffi = format!("{}_OptionStringFieldFfi", field.owner);
        writeln!(output, "\tpublic var {haxe_name}(get, set):Null<String>;").unwrap();
        writeln!(output).unwrap();
        render_getter(&mut output, &ffi, &haxe_name, target);
        writeln!(output).unwrap();
        render_setter(&mut output, &ffi, &haxe_name, target);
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

pub fn generate_optional_string_fields(
    out_dir: &Path,
    fields: &[OptionalStringField],
    target: NativeOptionTarget,
) {
    if !fields.is_empty() {
        let helper_path = out_dir
            .join("flight")
            .join(target.backend())
            .join("OptionStringFieldFfi.hx");
        write_if_changed(&helper_path, &render_owned_string_ffi(target));
    }
    let grouped = fields.iter().fold(
        BTreeMap::<&str, Vec<&OptionalStringField>>::new(),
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

pub fn verify_optional_string_fields(
    out_dir: &Path,
    fields: &[OptionalStringField],
    targets: &[NativeOptionTarget],
) -> Vec<String> {
    let mut errors = Vec::new();
    for target in targets {
        let backend_dir = out_dir.join("flight").join(target.backend());
        let raw_symbols = declared_native_symbols(&backend_dir.join("raw"), target.backend());
        let helper = fs::read_to_string(backend_dir.join("OptionStringFieldFfi.hx"))
            .unwrap_or_default();
        let free_decl = format!(
            "{}\n\tpublic static function freeString(value:{}):Void;",
            target.attribute("flight_free_string"),
            owned_string_type(*target)
        );
        if !fields.is_empty() && !helper.contains(&free_decl) {
            errors.push(format!(
                "{} has no exact owned-pointer flight_free_string helper",
                target.backend()
            ));
        }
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
            let getter_start = format!("inline function get_{}():Null<String> {{", to_camel_case(&field.field));
            let setter_start = format!("inline function set_{}(", to_camel_case(&field.field));
            let getter = content
                .split_once(&getter_start)
                .and_then(|(_, rest)| rest.split_once(&setter_start).map(|(getter, _)| getter));
            let free = format!("flight.{}.OptionStringFieldFfi.freeString", target.backend());
            let free_count = getter.map_or(0, |getter| getter.matches(&free).count());
            if free_count != 1 {
                errors.push(format!(
                    "{} {}.{} releases its owned getter {free_count} times, expected exactly once",
                    target.backend(), field.owner, field.field
                ));
            }
        }
    }
    errors.sort();
    return errors;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::{ParsedStruct, StructField};

    fn structs() -> Vec<ParsedStruct> {
        vec![ParsedStruct {
            name: "Options".into(),
            fields: vec![StructField {
                name: "label".into(),
                ty: "Option<String>".into(),
            }],
        }]
    }

    fn surface(drop: &str) -> FfiSurface {
        let mut c = BTreeMap::new();
        let mut hl = BTreeMap::new();
        let field = OptionalStringField {
            owner: "Options".into(),
            field: "label".into(),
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
    fn binds_only_a_complete_exact_owned_get_borrowed_set_quartet() {
        let complete = enforce_optional_string_fields(&structs(), &surface(""));
        assert_eq!(complete.bound.len(), 1);
        assert!(complete.errors.is_empty());

        let partial = enforce_optional_string_fields(
            &structs(),
            &surface("flight_get_options_label"),
        );
        assert!(partial.bound.is_empty());
        assert_eq!(
            partial.errors,
            ["flight_get_options_label is missing from the C surface".to_string(),
             "flight_get_options_label is missing from the HashLink surface".to_string()]
        );
    }

    #[test]
    fn reviewed_string_field_exclusions_are_exact_sorted_reasoned_and_silent() {
        assert!(OPTIONAL_STRING_FIELD_EXCLUSIONS.is_sorted_by_key(|entry| (entry.0, entry.1)));
        for (owner, field, reason) in OPTIONAL_STRING_FIELD_EXCLUSIONS {
            assert!(!owner.is_empty());
            assert!(!field.is_empty());
            assert!(reason.split_whitespace().count() >= 6, "{owner}.{field}: {reason}");
        }

        let read_only = ParsedStruct {
            name: "FileDialogHandle".into(),
            fields: vec![StructField {
                name: "path".into(),
                ty: "Option<String>".into(),
            }],
        };
        let partial = enforce_optional_string_fields(&[read_only], &FfiSurface::default());
        assert!(partial.bound.is_empty());
        assert!(partial.errors.is_empty());
    }

    #[test]
    fn collects_public_owners_that_no_function_mentions_or_root_exports() {
        let crates_dir = std::env::temp_dir().join(format!(
            "flight-bindgen-option-string-owners-{}",
            std::process::id()
        ));
        let source_dir = crates_dir.join("flight-fixture").join("src");
        let _ = fs::remove_dir_all(&crates_dir);
        fs::create_dir_all(&source_dir).unwrap();
        fs::write(
            source_dir.join("lib.rs"),
            "mod owner_test_helper;\n",
        )
        .unwrap();
        fs::write(
            source_dir.join("owner_test_helper.rs"),
            "pub struct UnmentionedOptions {\n    pub label: Option<String>,\n}\n",
        )
        .unwrap();
        let structs =
            collect_optional_string_structs_from_crates(&crates_dir, &["flight-fixture"]);

        assert_eq!(structs.len(), 1);
        assert_eq!(structs[0].name, "UnmentionedOptions");
        fs::remove_dir_all(&crates_dir).unwrap();
    }

    #[test]
    fn renders_owned_getter_release_and_borrowed_setter_copy() {
        let field = OptionalStringField {
            owner: "Options".into(),
            field: "label".into(),
        };
        let fields = [&field];
        let hl = format!(
            "{}\n{}",
            render_ffi_class("Options", &fields, NativeOptionTarget::Hl),
            render_members(&fields, NativeOptionTarget::Hl)
        );
        assert!(hl.contains("get_label(ptr:hl.Bytes):hl.Bytes"), "{hl}");
        assert!(hl.contains("set_label(ptr:hl.Bytes, value:hl.Bytes):Bool"), "{hl}");
        assert!(hl.contains("String.fromUTF8(raw)"), "{hl}");
        assert!(
            hl.contains("flight._hl.OptionStringFieldFfi.freeString(raw)"),
            "{hl}"
        );
        assert_eq!(
            hl.matches("flight._hl.OptionStringFieldFfi.freeString(raw)")
                .count(),
            1,
            "{hl}"
        );
        assert!(hl.contains("new hl.Bytes(encoded.length + 1)"), "{hl}");
        assert!(hl.contains("public var label(get, set):Null<String>"), "{hl}");

        let cpp = format!(
            "{}\n{}",
            render_ffi_class("Options", &fields, NativeOptionTarget::Cpp),
            render_members(&fields, NativeOptionTarget::Cpp)
        );
        assert!(cpp.contains("get_label(ptr:cpp.Star<cpp.Void>):cpp.RawPointer<cpp.Char>"), "{cpp}");
        assert!(cpp.contains("value:cpp.ConstCharStar"), "{cpp}");
        assert!(
            cpp.contains("flight._cpp.OptionStringFieldFfi.freeString(raw)"),
            "{cpp}"
        );
        assert_eq!(
            cpp.matches("flight._cpp.OptionStringFieldFfi.freeString(raw)")
                .count(),
            1,
            "{cpp}"
        );
        assert!(
            render_owned_string_ffi(NativeOptionTarget::Cpp)
                .contains("freeString(value:cpp.RawPointer<cpp.Char>):Void"),
        );
    }
}
