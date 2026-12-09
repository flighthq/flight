use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::Path;

use crate::ffi_surface::{BindgenFields, FfiSignature, FfiSurface};
use crate::haxe_common::{scalar_to_haxe, to_snake_case, write_if_changed};
use crate::option_field::NativeOptionTarget;
use crate::parse::{
    CANVAS_SCAN_CRATES, CrateExports, GL_SCAN_CRATES, ParsedStruct, SCAN_CRATES,
    collect_pub_scalar_structs, to_camel_case,
};
use crate::raw_extern::declared_native_symbols;

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DirectF64Field {
    pub owner: String,
    pub field: String,
    pub symbol_suffix: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirectF64Fields {
    pub bound: Vec<DirectF64Field>,
    pub errors: Vec<String>,
}

fn signature(ret: &str, params: &[&str]) -> FfiSignature {
    return FfiSignature {
        ret: ret.to_string(),
        params: params.iter().map(|param| param.to_string()).collect(),
    };
}

fn expected_family(suffix: &str) -> Vec<(String, FfiSignature, FfiSignature)> {
    return vec![
        (
            format!("flight_get_{suffix}"),
            signature("double", &["void *"]),
            signature("_F64", &["_BYTES"]),
        ),
        (
            format!("flight_set_{suffix}"),
            signature("double", &["void *", "double"]),
            signature("_F64", &["_BYTES", "_F64"]),
        ),
    ];
}

fn setter_is_present(suffix: &str, surface: &FfiSurface) -> bool {
    let (symbol, _, _) = &expected_family(suffix)[1];
    return surface.c.contains_key(symbol) || surface.hl.contains_key(symbol);
}

fn exported_f64_fields(exports: &[CrateExports]) -> BTreeSet<(String, String)> {
    return exports
        .iter()
        .flat_map(|crate_export| crate_export.structs.iter())
        .flat_map(|structure| {
            structure.fields.iter().filter_map(|field| {
                (field.ty == "f64").then_some((structure.name.clone(), field.name.clone()))
            })
        })
        .collect();
}

pub fn enforce_direct_f64_fields(
    structs: &[ParsedStruct],
    exports: &[CrateExports],
    surface: &FfiSurface,
    metadata: &BindgenFields,
) -> DirectF64Fields {
    let exported = exported_f64_fields(exports);
    let mut groups: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for structure in structs {
        for field in &structure.fields {
            if field.ty == "f64"
                && !exported.contains(&(structure.name.clone(), field.name.clone()))
            {
                groups
                    .entry((&structure.name, &field.name))
                    .or_default()
                    .push(&field.ty);
            }
        }
    }

    let mut result = DirectF64Fields::default();
    for ((owner, field), definitions) in groups {
        let suffix = format!("{}_{}", to_snake_case(owner), field);
        if !setter_is_present(&suffix, surface) {
            continue;
        }
        if definitions.len() != 1 {
            result.errors.push(format!(
                "{owner}.{field} has a direct f64 setter but {} public field definitions; source ownership is ambiguous",
                definitions.len()
            ));
            continue;
        }
        let mut family_errors = Vec::new();
        for (symbol, expected_c, expected_hl) in expected_family(&suffix) {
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
            result.bound.push(DirectF64Field {
                owner: owner.to_string(),
                field: field.to_string(),
                symbol_suffix: suffix,
            });
        } else {
            result.errors.extend(family_errors);
        }
    }

    for (getter, definitions) in metadata {
        let applicable: Vec<_> = definitions
            .iter()
            .filter(|field| field.rust_type == "f64")
            .collect();
        if applicable.is_empty() {
            continue;
        }
        let Some(suffix) = getter.strip_prefix("flight_get_") else {
            result.errors.push(format!(
                "{getter} carries f64 bindgen-field metadata but is not a getter"
            ));
            continue;
        };
        if applicable.len() != 1 {
            result.errors.push(format!(
                "{getter} has {} f64 bindgen-field claims; source ownership is ambiguous",
                applicable.len()
            ));
            continue;
        }
        let field = applicable[0];
        if !setter_is_present(suffix, surface) {
            continue;
        }
        let mut family_errors = Vec::new();
        for (symbol, expected_c, expected_hl) in expected_family(suffix) {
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
            result.bound.push(DirectF64Field {
                owner: field.owner.clone(),
                field: field.property.clone(),
                symbol_suffix: suffix.to_string(),
            });
        } else {
            result.errors.extend(family_errors);
        }
    }

    result.bound.sort();
    for fields in result.bound.windows(2) {
        if fields[0].owner == fields[1].owner && fields[0].field == fields[1].field {
            result.errors.push(format!(
                "{}.{} maps to both flight_get_{} and flight_get_{}",
                fields[0].owner, fields[0].field, fields[0].symbol_suffix, fields[1].symbol_suffix
            ));
        }
    }
    result.errors.sort();
    return result;
}

pub fn collect_direct_f64_structs(crates_dir: &Path) -> Vec<ParsedStruct> {
    let mut structs = Vec::new();
    for crate_name in SCAN_CRATES
        .iter()
        .chain(GL_SCAN_CRATES)
        .chain(CANVAS_SCAN_CRATES)
    {
        structs.extend(collect_pub_scalar_structs(
            &crates_dir.join(crate_name).join("src"),
        ));
    }
    structs.sort_by(|left, right| left.name.cmp(&right.name));
    return structs;
}

fn render_ffi_class(owner: &str, fields: &[&DirectF64Field], target: NativeOptionTarget) -> String {
    let mut output = String::new();
    writeln!(output, "private extern class {owner}_DirectF64FieldFfi {{").unwrap();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let suffix = &field.symbol_suffix;
        for (verb, params) in [
            ("get", format!("ptr:{}", target.handle())),
            (
                "set",
                format!("ptr:{}, value:{}", target.handle(), scalar_to_haxe("f64")),
            ),
        ] {
            let symbol = format!("flight_{verb}_{suffix}");
            writeln!(output, "\t{}", target.attribute(&symbol)).unwrap();
            writeln!(
                output,
                "\tstatic function {verb}_{haxe_name}({params}):{};",
                scalar_to_haxe("f64")
            )
            .unwrap();
        }
    }
    writeln!(output, "}}").unwrap();
    return output;
}

fn render_members(fields: &[&DirectF64Field]) -> String {
    let mut output = String::new();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let ffi = format!("{}_DirectF64FieldFfi", field.owner);
        writeln!(output, "\tpublic var {haxe_name}(get, set):Float;").unwrap();
        writeln!(output).unwrap();
        writeln!(
            output,
            "\tinline function get_{haxe_name}():Float return {ffi}.get_{haxe_name}(this);"
        )
        .unwrap();
        writeln!(output).unwrap();
        writeln!(
            output,
            "\tinline function set_{haxe_name}(value:Float):Float return {ffi}.set_{haxe_name}(this, value);"
        )
        .unwrap();
        writeln!(output).unwrap();
    }
    return output;
}

pub fn generate_direct_f64_fields(
    out_dir: &Path,
    fields: &[DirectF64Field],
    target: NativeOptionTarget,
) {
    let grouped = fields.iter().fold(
        BTreeMap::<&str, Vec<&DirectF64Field>>::new(),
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
            render_members(&owner_fields)
        );
        write_if_changed(&path, &content.replacen(&marker, &replacement, 1));
    }
}

pub fn verify_direct_f64_fields(
    out_dir: &Path,
    fields: &[DirectF64Field],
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
            let haxe_name = to_camel_case(&field.field);
            let property = format!("public var {haxe_name}(get, set):Float");
            if !content.contains(&property) {
                errors.push(format!(
                    "{} {}.{} is missing typed property {property}",
                    target.backend(),
                    field.owner,
                    field.field
                ));
            }
            for (symbol, _, _) in expected_family(&field.symbol_suffix) {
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
    use crate::parse::{ParsedEnum, StructField};

    fn parsed(owner: &str, field: &str) -> ParsedStruct {
        return ParsedStruct {
            name: owner.into(),
            fields: vec![StructField {
                name: field.into(),
                ty: "f64".into(),
            }],
        };
    }

    fn surface(owner: &str, field: &str) -> FfiSurface {
        let mut surface = FfiSurface::default();
        let suffix = format!("{}_{}", to_snake_case(owner), field);
        for (symbol, c, hl) in expected_family(&suffix) {
            surface.c.insert(symbol.clone(), c);
            surface.hl.insert(symbol, hl);
        }
        return surface;
    }

    fn exports(structs: Vec<ParsedStruct>) -> Vec<CrateExports> {
        return vec![CrateExports {
            dir_name: "flight-example".into(),
            fns: Vec::new(),
            structs,
            enums: Vec::<ParsedEnum>::new(),
        }];
    }

    #[test]
    fn binds_an_exact_non_exported_f64_pair() {
        let result = enforce_direct_f64_fields(
            &[parsed("Measurement", "amount")],
            &exports(Vec::new()),
            &surface("Measurement", "amount"),
            &BindgenFields::new(),
        );
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.bound.len(), 1);
        assert_eq!(result.bound[0].owner, "Measurement");
        assert_eq!(result.bound[0].field, "amount");
    }

    #[test]
    fn leaves_an_exported_f64_field_to_the_generic_typed_path() {
        let field = parsed("Measurement", "amount");
        let result = enforce_direct_f64_fields(
            std::slice::from_ref(&field),
            &exports(vec![field.clone()]),
            &surface("Measurement", "amount"),
            &BindgenFields::new(),
        );
        assert!(result.bound.is_empty());
        assert!(result.errors.is_empty());
    }

    #[test]
    fn refuses_a_partial_or_drifted_f64_pair() {
        let mut partial = surface("Measurement", "amount");
        partial.c.remove("flight_get_measurement_amount");
        partial.hl.remove("flight_get_measurement_amount");
        let result = enforce_direct_f64_fields(
            &[parsed("Measurement", "amount")],
            &exports(Vec::new()),
            &partial,
            &BindgenFields::new(),
        );
        assert!(result.bound.is_empty());
        assert_eq!(result.errors.len(), 2);

        let mut drifted = surface("Measurement", "amount");
        drifted.c.insert(
            "flight_set_measurement_amount".into(),
            signature("float", &["void *", "float"]),
        );
        let result = enforce_direct_f64_fields(
            &[parsed("Measurement", "amount")],
            &exports(Vec::new()),
            &drifted,
            &BindgenFields::new(),
        );
        assert!(result.bound.is_empty());
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].contains("expected"));
    }

    #[test]
    fn ignores_a_read_only_f64_field() {
        let mut read_only = surface("Measurement", "amount");
        read_only.c.remove("flight_set_measurement_amount");
        read_only.hl.remove("flight_set_measurement_amount");
        let result = enforce_direct_f64_fields(
            &[parsed("Measurement", "amount")],
            &exports(Vec::new()),
            &read_only,
            &BindgenFields::new(),
        );
        assert!(result.bound.is_empty());
        assert!(result.errors.is_empty());
    }

    #[test]
    fn refuses_ambiguous_source_ownership() {
        let result = enforce_direct_f64_fields(
            &[
                parsed("Measurement", "amount"),
                parsed("Measurement", "amount"),
            ],
            &exports(Vec::new()),
            &surface("Measurement", "amount"),
            &BindgenFields::new(),
        );
        assert!(result.bound.is_empty());
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].contains("ambiguous"));
    }

    #[test]
    fn renders_float_properties_with_exact_native_pairs() {
        let field = DirectF64Field {
            owner: "Measurement".into(),
            field: "amount".into(),
            symbol_suffix: "measurement_amount".into(),
        };
        let fields = [&field];
        let hl = format!(
            "{}\n{}",
            render_ffi_class("Measurement", &fields, NativeOptionTarget::Hl),
            render_members(&fields)
        );
        assert!(hl.contains("ptr:hl.Bytes):Float"), "{hl}");
        assert!(hl.contains("value:Float):Float"), "{hl}");
        assert!(hl.contains("public var amount(get, set):Float"), "{hl}");
    }

    #[test]
    fn binds_an_exact_source_annotated_nested_f64_pair() {
        let surface = surface("ClipRegion", "rect_x");
        let metadata = BindgenFields::from([(
            "flight_get_clip_region_rect_x".to_string(),
            vec![crate::ffi_surface::BindgenField {
                owner: "ClipRegion".to_string(),
                property: "rect_x".to_string(),
                source: "ClipRegion.rect.x".to_string(),
                rust_type: "f64".to_string(),
            }],
        )]);
        let result = enforce_direct_f64_fields(&[], &exports(Vec::new()), &surface, &metadata);
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(
            result.bound,
            vec![DirectF64Field {
                owner: "ClipRegion".to_string(),
                field: "rect_x".to_string(),
                symbol_suffix: "clip_region_rect_x".to_string(),
            }]
        );
    }

    #[test]
    fn production_source_inventory_contains_physics_mass_data() {
        let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let structs = collect_direct_f64_structs(crates_dir);
        assert!(structs.iter().any(|structure| {
            structure.name == "Physics3DMassData"
                && structure
                    .fields
                    .iter()
                    .any(|field| field.name == "mass" && field.ty == "f64")
        }));
    }
}
