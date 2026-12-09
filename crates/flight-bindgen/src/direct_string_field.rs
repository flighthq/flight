use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::ffi_surface::{FfiSignature, FfiSurface, OwnedReturnFrees};
use crate::haxe_common::{to_snake_case, write_if_changed};
use crate::native_string::{
    borrowed_string_type, generate_native_string_ffi, owned_string_type, verify_native_string_ffi,
};
use crate::option_field::NativeOptionTarget;
use crate::parse::{
    CANVAS_SCAN_CRATES, GL_SCAN_CRATES, ParsedStruct, SCAN_CRATES, collect_pub_string_structs,
    to_camel_case,
};
use crate::raw_extern::declared_native_symbols;

// A required `String` field has an asymmetric native contract: get returns an owned UTF-8 copy
// released exactly once with `flight_free_string`, while set borrows UTF-8 only for the call and
// copies it into the Rust String. This pass binds only a source-unique field, an exact getter/setter
// pair on both native surfaces, and the getter's explicit owned-return metadata.

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DirectStringField {
    pub owner: String,
    pub field: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirectStringFields {
    pub bound: Vec<DirectStringField>,
    pub errors: Vec<String>,
}

fn signature(ret: &str, params: &[&str]) -> FfiSignature {
    return FfiSignature {
        ret: ret.to_string(),
        params: params.iter().map(|value| (*value).to_string()).collect(),
    };
}

fn expected_family(field: &DirectStringField) -> Vec<(String, FfiSignature, FfiSignature)> {
    let suffix = format!("{}_{}", to_snake_case(&field.owner), field.field);
    return vec![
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

pub fn enforce_direct_string_fields(
    structs: &[ParsedStruct],
    surface: &FfiSurface,
    owned_return_frees: &OwnedReturnFrees,
) -> DirectStringFields {
    let mut groups: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for structure in structs {
        for field in &structure.fields {
            if field.ty == "String" {
                groups
                    .entry((&structure.name, &field.name))
                    .or_default()
                    .push(&field.ty);
            }
        }
    }

    let mut result = DirectStringFields::default();
    for ((owner, name), definitions) in groups {
        let field = DirectStringField {
            owner: owner.to_string(),
            field: name.to_string(),
        };
        let expected = expected_family(&field);
        let setter = &expected[1].0;
        if !surface.c.contains_key(setter) && !surface.hl.contains_key(setter) {
            continue;
        }
        if definitions.len() != 1 {
            result.errors.push(format!(
                "{owner}.{name} has a direct String setter but {} public field definitions; source ownership is ambiguous",
                definitions.len()
            ));
            continue;
        }
        let getter = &expected[0].0;
        let mut family_errors = Vec::new();
        for (symbol, expected_c, expected_hl) in &expected {
            match surface.c.get(symbol) {
                Some(actual) if *actual == *expected_c => {}
                Some(actual) => family_errors.push(format!(
                    "{symbol} is {actual:?} on the C surface, expected {expected_c:?}"
                )),
                None => family_errors.push(format!("{symbol} is missing from the C surface")),
            }
            match surface.hl.get(symbol) {
                Some(actual) if *actual == *expected_hl => {}
                Some(actual) => family_errors.push(format!(
                    "{symbol} is {actual:?} on the HashLink surface, expected {expected_hl:?}"
                )),
                None => {
                    family_errors.push(format!("{symbol} is missing from the HashLink surface"))
                }
            }
            if surface.native_skips.contains(symbol) {
                family_errors.push(format!("{symbol} is a reviewed native skip"));
            }
        }
        match owned_return_frees.get(getter).map(Vec::as_slice) {
            Some([free]) if free == "flight_free_string" => {}
            Some(frees) => family_errors.push(format!(
                "{getter} has owned-return frees {frees:?}, expected exactly flight_free_string"
            )),
            None => family_errors.push(format!(
                "{getter} has no explicit owned-return flight_free_string contract"
            )),
        }
        if family_errors.is_empty() {
            result.bound.push(field);
        } else {
            result.errors.extend(family_errors);
        }
    }
    result.bound.sort();
    result.errors.sort();
    return result;
}

pub fn collect_direct_string_structs(crates_dir: &Path) -> Vec<ParsedStruct> {
    let mut structs = Vec::new();
    for crate_name in SCAN_CRATES
        .iter()
        .chain(GL_SCAN_CRATES)
        .chain(CANVAS_SCAN_CRATES)
    {
        structs.extend(collect_pub_string_structs(
            &crates_dir.join(crate_name).join("src"),
        ));
    }
    structs.sort_by(|left, right| left.name.cmp(&right.name));
    return structs;
}

fn render_ffi_class(
    owner: &str,
    fields: &[&DirectStringField],
    target: NativeOptionTarget,
) -> String {
    let mut output = String::new();
    writeln!(
        output,
        "private extern class {owner}_DirectStringFieldFfi {{"
    )
    .unwrap();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let suffix = format!("{}_{}", to_snake_case(owner), field.field);
        for (verb, params, ret) in [
            (
                "get",
                format!("ptr:{}", target.handle()),
                owned_string_type(target),
            ),
            (
                "set",
                format!(
                    "ptr:{}, value:{}",
                    target.handle(),
                    borrowed_string_type(target)
                ),
                "Bool",
            ),
        ] {
            let symbol = format!("flight_{verb}_{suffix}");
            writeln!(output, "\t{}", target.attribute(&symbol)).unwrap();
            writeln!(
                output,
                "\tstatic function {verb}_{haxe_name}({params}):{ret};"
            )
            .unwrap();
        }
    }
    writeln!(output, "}}").unwrap();
    return output;
}

fn render_getter(output: &mut String, ffi: &str, haxe_name: &str, target: NativeOptionTarget) {
    writeln!(output, "\tinline function get_{haxe_name}():String {{").unwrap();
    writeln!(output, "\t\tvar raw = {ffi}.get_{haxe_name}(this);").unwrap();
    writeln!(output, "\t\tif (raw == null) return null;").unwrap();
    match target {
        NativeOptionTarget::Hl => {
            writeln!(
                output,
                "\t\tvar value = @:privateAccess String.fromUTF8(raw);"
            )
            .unwrap();
        }
        NativeOptionTarget::Cpp => {
            writeln!(
                output,
                "\t\tvar value:String = (cast raw : cpp.ConstCharStar);"
            )
            .unwrap();
        }
    }
    writeln!(
        output,
        "\t\tflight.{}.NativeStringFfi.freeString(raw);",
        target.backend()
    )
    .unwrap();
    writeln!(output, "\t\treturn value;").unwrap();
    writeln!(output, "\t}}").unwrap();
}

fn render_setter(output: &mut String, ffi: &str, haxe_name: &str, target: NativeOptionTarget) {
    writeln!(
        output,
        "\tinline function set_{haxe_name}(value:String):String {{"
    )
    .unwrap();
    match target {
        NativeOptionTarget::Hl => {
            writeln!(output, "\t\tvar encoded = haxe.io.Bytes.ofString(value);").unwrap();
            writeln!(output, "\t\tvar raw = new hl.Bytes(encoded.length + 1);").unwrap();
            writeln!(
                output,
                "\t\traw.blit(0, encoded.getData(), 0, encoded.length);"
            )
            .unwrap();
            writeln!(output, "\t\traw.setUI8(encoded.length, 0);").unwrap();
            writeln!(output, "\t\t{ffi}.set_{haxe_name}(this, raw);").unwrap();
        }
        NativeOptionTarget::Cpp => {
            writeln!(output, "\t\t{ffi}.set_{haxe_name}(this, cast value);").unwrap();
        }
    }
    writeln!(output, "\t\treturn value;").unwrap();
    writeln!(output, "\t}}").unwrap();
}

fn render_members(fields: &[&DirectStringField], target: NativeOptionTarget) -> String {
    let mut output = String::new();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let ffi = format!("{}_DirectStringFieldFfi", field.owner);
        writeln!(output, "\tpublic var {haxe_name}(get, set):String;").unwrap();
        writeln!(output).unwrap();
        render_getter(&mut output, &ffi, &haxe_name, target);
        writeln!(output).unwrap();
        render_setter(&mut output, &ffi, &haxe_name, target);
        writeln!(output).unwrap();
    }
    return output;
}

pub fn generate_direct_string_fields(
    out_dir: &Path,
    fields: &[DirectStringField],
    target: NativeOptionTarget,
) {
    if !fields.is_empty() {
        generate_native_string_ffi(out_dir, target);
    }
    let grouped = fields.iter().fold(
        BTreeMap::<&str, Vec<&DirectStringField>>::new(),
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

pub fn verify_direct_string_fields(
    out_dir: &Path,
    fields: &[DirectStringField],
    targets: &[NativeOptionTarget],
) -> Vec<String> {
    let mut errors = Vec::new();
    for target in targets {
        let backend_dir = out_dir.join("flight").join(target.backend());
        let raw_symbols = declared_native_symbols(&backend_dir.join("raw"), target.backend());
        if !fields.is_empty() {
            if let Some(error) = verify_native_string_ffi(&backend_dir, *target) {
                errors.push(error);
            }
        }
        let mut type_contents = BTreeMap::new();
        for field in fields {
            let content = type_contents.entry(&field.owner).or_insert_with(|| {
                fs::read_to_string(backend_dir.join(format!("{}.hx", field.owner)))
                    .unwrap_or_default()
            });
            let haxe_name = to_camel_case(&field.field);
            let property = format!("public var {haxe_name}(get, set):String");
            if !content.contains(&property) {
                errors.push(format!(
                    "{} {}.{} is missing typed property {property}",
                    target.backend(),
                    field.owner,
                    field.field
                ));
            }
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
            let getter_start = format!("inline function get_{haxe_name}():String {{");
            let setter_start = format!("inline function set_{haxe_name}(");
            let getter = content
                .split_once(&getter_start)
                .and_then(|(_, rest)| rest.split_once(&setter_start).map(|(getter, _)| getter));
            let free = format!("flight.{}.NativeStringFfi.freeString", target.backend());
            let free_count = getter.map_or(0, |getter| getter.matches(&free).count());
            if free_count != 1 {
                errors.push(format!(
                    "{} {}.{} releases its owned getter {free_count} times, expected exactly once",
                    target.backend(),
                    field.owner,
                    field.field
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
    use crate::parse::StructField;

    fn structs() -> Vec<ParsedStruct> {
        return vec![ParsedStruct {
            name: "Descriptor".into(),
            fields: vec![StructField {
                name: "label".into(),
                ty: "String".into(),
            }],
        }];
    }

    fn surface(drop: &str) -> (FfiSurface, OwnedReturnFrees) {
        let field = DirectStringField {
            owner: "Descriptor".into(),
            field: "label".into(),
        };
        let mut surface = FfiSurface::default();
        for (symbol, c, hl) in expected_family(&field) {
            if symbol != drop {
                surface.c.insert(symbol.clone(), c);
                surface.hl.insert(symbol, hl);
            }
        }
        let owned = OwnedReturnFrees::from([(
            "flight_get_descriptor_label".to_string(),
            vec!["flight_free_string".to_string()],
        )]);
        return (surface, owned);
    }

    #[test]
    fn binds_only_an_exact_pair_with_owned_getter_proof() {
        let (complete_surface, owned) = surface("");
        let complete = enforce_direct_string_fields(&structs(), &complete_surface, &owned);
        assert_eq!(complete.bound.len(), 1);
        assert!(complete.errors.is_empty(), "{:?}", complete.errors);

        let absent =
            enforce_direct_string_fields(&structs(), &complete_surface, &OwnedReturnFrees::new());
        assert!(absent.bound.is_empty());
        assert_eq!(absent.errors.len(), 1);
        assert!(absent.errors[0].contains("no explicit owned-return"));

        let (partial, owned) = surface("flight_get_descriptor_label");
        let partial = enforce_direct_string_fields(&structs(), &partial, &owned);
        assert!(partial.bound.is_empty());
        assert_eq!(partial.errors.len(), 2);
    }

    #[test]
    fn renders_owned_getter_release_and_borrowed_setter_copy() {
        let field = DirectStringField {
            owner: "Descriptor".into(),
            field: "label".into(),
        };
        let fields = [&field];
        let hl = format!(
            "{}\n{}",
            render_ffi_class("Descriptor", &fields, NativeOptionTarget::Hl),
            render_members(&fields, NativeOptionTarget::Hl)
        );
        assert!(hl.contains("get_label(ptr:hl.Bytes):hl.Bytes"), "{hl}");
        assert!(
            hl.contains("set_label(ptr:hl.Bytes, value:hl.Bytes):Bool"),
            "{hl}"
        );
        assert!(hl.contains("public var label(get, set):String"), "{hl}");
        assert!(hl.contains("String.fromUTF8(raw)"), "{hl}");
        assert_eq!(
            hl.matches("flight._hl.NativeStringFfi.freeString(raw)")
                .count(),
            1,
            "{hl}"
        );
        assert!(hl.contains("new hl.Bytes(encoded.length + 1)"), "{hl}");

        let cpp = format!(
            "{}\n{}",
            render_ffi_class("Descriptor", &fields, NativeOptionTarget::Cpp),
            render_members(&fields, NativeOptionTarget::Cpp)
        );
        assert!(cpp.contains("value:cpp.ConstCharStar"), "{cpp}");
        assert_eq!(
            cpp.matches("flight._cpp.NativeStringFfi.freeString(raw)")
                .count(),
            1,
            "{cpp}"
        );
    }

    #[test]
    fn production_source_inventory_contains_asset_descriptor_text() {
        let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let structs = collect_direct_string_structs(crates_dir);
        assert!(structs.iter().any(|structure| {
            structure.name == "AssetDescriptor"
                && structure
                    .fields
                    .iter()
                    .any(|field| field.name == "id" && field.ty == "String")
        }));
    }
}
