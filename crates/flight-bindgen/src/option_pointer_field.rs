use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::ffi_surface::{FfiSignature, FfiSurface, OwnedReturnFrees};
use crate::haxe_common::{to_snake_case, write_if_changed};
use crate::option_field::NativeOptionTarget;
use crate::parse::{
    CANVAS_SCAN_CRATES, GL_SCAN_CRATES, SCAN_CRATES, collect_pub_optional_structs, to_camel_case,
    to_pascal_case,
};
use crate::raw_extern::declared_native_symbols;

// A pointer quartet is typed only on the scanned ABI's evidence: has, clear, get and set are all
// present on both the C and HashLink surfaces, flight-ffi says the getter returns an owned clone,
// and it names exactly one free function, present on both surfaces. The setter borrows a non-null
// pointer and clones the value. This pass then exposes a typed nullable property and a `free()`
// method on every pointee. A family the scan shows incomplete in this build (a retained callback
// field with no borrowed-pointer setter, such as an image fetch, or a free a feature build leaves
// out) stays raw rather than failing generation, so the same rule holds under every feature set.
// Present symbols whose signatures disagree with the quartet still refuse generation.

// Fields whose source type has no named pointee record, whatever the native surface offers.
const OPTIONAL_POINTER_FIELD_EXCLUSIONS: &[(&str, &str, &str)] = &[(
    "Slot2D",
    "attachment",
    "a shared dyn Attachment2D has no named pointee record; it crosses as an opaque Attachment2DRef handle",
)];

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OptionalPointerField {
    pub owner: String,
    pub field: String,
    pub pointee: String,
    pub free: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionalPointerFields {
    pub bound: Vec<OptionalPointerField>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug)]
struct OptionalSourceField {
    owner: String,
    field: String,
    source_type: String,
}

fn signature(ret: &str, params: &[&str]) -> FfiSignature {
    FfiSignature {
        ret: ret.to_string(),
        params: params.iter().map(|value| (*value).to_string()).collect(),
    }
}

fn suffix(owner: &str, field: &str) -> String {
    format!("{}_{}", to_snake_case(owner), field)
}

fn expected_family(owner: &str, field: &str) -> Vec<(String, FfiSignature, FfiSignature)> {
    let suffix = suffix(owner, field);
    vec![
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
            signature("void *", &["void *"]),
            signature("_BYTES", &["_BYTES"]),
        ),
        (
            format!("flight_set_{suffix}"),
            signature("bool", &["void *", "void *"]),
            signature("_BOOL", &["_BYTES", "_BYTES"]),
        ),
    ]
}

fn option_named_inner(source_type: &str) -> Option<String> {
    let compact: String = source_type.split_whitespace().collect();
    let inner = compact.strip_prefix("Option<")?.strip_suffix('>')?;
    if inner.is_empty()
        || inner
            .chars()
            .any(|character| !character.is_alphanumeric() && character != '_' && character != ':')
    {
        return None;
    }
    inner.rsplit("::").next().map(str::to_string)
}

fn collect_optional_pointer_source(crates_dir: &Path) -> Vec<OptionalSourceField> {
    let mut crate_names = SCAN_CRATES.to_vec();
    crate_names.extend_from_slice(GL_SCAN_CRATES);
    crate_names.extend_from_slice(CANVAS_SCAN_CRATES);
    collect_optional_pointer_source_from_crates(crates_dir, &crate_names)
}

fn collect_optional_pointer_source_from_crates(
    crates_dir: &Path,
    crate_names: &[&str],
) -> Vec<OptionalSourceField> {
    let mut source = Vec::new();
    for crate_name in crate_names {
        let source_dir = crates_dir.join(crate_name).join("src");
        if !source_dir.is_dir() {
            continue;
        }
        for structure in collect_pub_optional_structs(&source_dir) {
            for field in structure.fields {
                source.push(OptionalSourceField {
                    owner: structure.name.clone(),
                    field: field.name,
                    source_type: field.ty,
                });
            }
        }
    }
    source.sort_by(|left, right| {
        (&left.owner, &left.field, &left.source_type).cmp(&(
            &right.owner,
            &right.field,
            &right.source_type,
        ))
    });
    source
}

pub fn enforce_optional_pointer_fields(
    crates_dir: &Path,
    surface: &FfiSurface,
    owned_returns: &OwnedReturnFrees,
) -> OptionalPointerFields {
    enforce_optional_pointer_source(
        &collect_optional_pointer_source(crates_dir),
        surface,
        owned_returns,
    )
}

fn enforce_optional_pointer_source(
    source: &[OptionalSourceField],
    surface: &FfiSurface,
    owned_returns: &OwnedReturnFrees,
) -> OptionalPointerFields {
    let mut result = OptionalPointerFields::default();
    let mut definitions: BTreeMap<(&str, &str), Vec<&OptionalSourceField>> = BTreeMap::new();
    for field in source {
        definitions
            .entry((&field.owner, &field.field))
            .or_default()
            .push(field);
    }
    let mut matched_getters = BTreeSet::new();
    for ((owner, field), candidates) in definitions {
        if OPTIONAL_POINTER_FIELD_EXCLUSIONS
            .iter()
            .any(|(excluded_owner, excluded_field, _)| {
                owner == *excluded_owner && field == *excluded_field
            })
        {
            continue;
        }
        let expected = expected_family(owner, field);
        let getter = format!("flight_get_{}", suffix(owner, field));
        let is_pointer_family = surface
            .c
            .get(&getter)
            .is_some_and(|actual| *actual == signature("void *", &["void *"]));
        let frees = owned_returns
            .get(&getter)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let symbols: Vec<&str> = expected
            .iter()
            .map(|(symbol, _, _)| symbol.as_str())
            .collect();
        if !is_pointer_family || !is_scanned_family_complete(surface, &symbols, frees) {
            continue;
        }
        if candidates.len() != 1 {
            result.errors.push(format!(
                "{owner}.{field} source ownership is ambiguous across {} public definitions",
                candidates.len()
            ));
            continue;
        }
        let Some(pointee) = option_named_inner(&candidates[0].source_type) else {
            result.errors.push(format!(
                "{owner}.{field} has unsupported pointer source type {}",
                candidates[0].source_type
            ));
            continue;
        };
        // Every symbol is present; a drifted signature is contradictory evidence, not a raw field.
        let mut family_errors = Vec::new();
        for (symbol, expected_c, expected_hl) in expected {
            if surface.c.get(&symbol) != Some(&expected_c) {
                family_errors.push(format!(
                    "{symbol} is {:?} on the C surface, expected {expected_c:?}",
                    surface.c.get(&symbol)
                ));
            }
            if surface.hl.get(&symbol) != Some(&expected_hl) {
                family_errors.push(format!(
                    "{symbol} is {:?} on the HashLink surface, expected {expected_hl:?}",
                    surface.hl.get(&symbol)
                ));
            }
        }
        let free = frees[0].clone();
        if surface.c.get(&free) != Some(&signature("void", &["void *"])) {
            family_errors.push(format!(
                "{getter} names {free}, but its C signature is not void (void *)"
            ));
        }
        if surface.hl.get(&free) != Some(&signature("_VOID", &["_BYTES"])) {
            family_errors.push(format!(
                "{getter} names {free}, but its HashLink signature is not _VOID (_BYTES)"
            ));
        }
        if family_errors.is_empty() {
            matched_getters.insert(getter);
            result.bound.push(OptionalPointerField {
                owner: owner.to_string(),
                field: field.to_string(),
                pointee,
                free,
            });
        } else {
            result.errors.extend(family_errors);
        }
    }

    let get_signature = signature("void *", &["void *"]);
    for (getter, frees) in owned_returns {
        let Some(field_suffix) = getter.strip_prefix("flight_get_") else {
            continue;
        };
        if surface.c.get(getter) != Some(&get_signature) {
            continue;
        }
        let has = format!("flight_has_{field_suffix}");
        let clear = format!("flight_clear_{field_suffix}");
        let set = format!("flight_set_{field_suffix}");
        // An unclaimed exact quartet is an inventory gap unless the scan leaves it raw anyway; an
        // ambiguous free claim never makes a quartet raw.
        if surface.c.get(&has) == Some(&signature("bool", &["void *"]))
            && surface.c.get(&clear) == Some(&signature("bool", &["void *"]))
            && surface.c.get(&set) == Some(&signature("bool", &["void *", "void *"]))
            && !matched_getters.contains(getter)
            && (frees.len() != 1
                || is_scanned_family_complete(
                    surface,
                    &[has.as_str(), clear.as_str(), getter.as_str(), set.as_str()],
                    frees,
                ))
        {
            result.errors.push(format!(
                "{getter} is an exact owned-pointer Option quartet with {} free claim(s), but has no matching unique supported public Option source field",
                frees.len()
            ));
        }
    }

    let mut pointee_frees: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for field in &result.bound {
        pointee_frees
            .entry(field.pointee.clone())
            .or_default()
            .insert(field.free.clone());
    }
    for (pointee, frees) in pointee_frees {
        if frees.len() != 1 {
            result.errors.push(format!(
                "{pointee} pointer fields disagree on authoritative free functions: {frees:?}"
            ));
            result.bound.retain(|field| field.pointee != pointee);
        }
    }
    result.bound.sort();
    result.errors.sort();
    result
}

fn backend_type(pointee: &str, target: NativeOptionTarget) -> String {
    format!("flight.{}.{}", target.backend(), pointee)
}

// Whether every accessor and the single claimed free are on both native surfaces and none is a
// reviewed native skip: the scanned evidence a typed property needs.
fn is_scanned_family_complete(surface: &FfiSurface, symbols: &[&str], frees: &[String]) -> bool {
    let present = |symbol: &str| {
        surface.c.contains_key(symbol)
            && surface.hl.contains_key(symbol)
            && !surface.native_skips.contains(symbol)
    };
    return frees.len() == 1 && present(&frees[0]) && symbols.iter().all(|symbol| present(symbol));
}

fn render_field_ffi(
    owner: &str,
    fields: &[&OptionalPointerField],
    target: NativeOptionTarget,
) -> String {
    let mut output = String::new();
    writeln!(
        output,
        "private extern class {owner}_OptionPointerFieldFfi {{"
    )
    .unwrap();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let pointee = backend_type(&field.pointee, target);
        let suffix = suffix(owner, &field.field);
        for (verb, params, ret) in [
            (
                "has",
                format!("ptr:{}", target.handle()),
                "Bool".to_string(),
            ),
            (
                "clear",
                format!("ptr:{}", target.handle()),
                "Bool".to_string(),
            ),
            ("get", format!("ptr:{}", target.handle()), pointee.clone()),
            (
                "set",
                format!("ptr:{}, value:{pointee}", target.handle()),
                "Bool".to_string(),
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
    output
}

fn render_field_members(fields: &[&OptionalPointerField]) -> String {
    let mut output = String::new();
    for field in fields {
        let haxe_name = to_camel_case(&field.field);
        let pascal_name = to_pascal_case(&field.field);
        let ffi = format!("{}_OptionPointerFieldFfi", field.owner);
        writeln!(
            output,
            "\tpublic var {haxe_name}(get, set):Null<flight.{}>;",
            field.pointee
        )
        .unwrap();
        writeln!(output).unwrap();
        writeln!(
            output,
            "\tinline function get_{haxe_name}():Null<flight.{}> return {ffi}.get_{haxe_name}(this);",
            field.pointee
        )
        .unwrap();
        writeln!(output).unwrap();
        writeln!(
            output,
            "\tinline function set_{haxe_name}(value:Null<flight.{}>):Null<flight.{}> {{",
            field.pointee, field.pointee
        )
        .unwrap();
        writeln!(output, "\t\tif (value == null) {{").unwrap();
        writeln!(output, "\t\t\t{ffi}.clear_{haxe_name}(this);").unwrap();
        writeln!(output, "\t\t\treturn null;").unwrap();
        writeln!(output, "\t\t}}").unwrap();
        writeln!(output, "\t\t{ffi}.set_{haxe_name}(this, value);").unwrap();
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
    output
}

fn render_pointee_ffi(field: &OptionalPointerField, target: NativeOptionTarget) -> String {
    format!(
        "private extern class {}_OwnedPointerFfi {{\n\t{}\n\tstatic function free(ptr:{}):Void;\n}}",
        field.pointee,
        target.attribute(&field.free),
        backend_type(&field.pointee, target)
    )
}

pub fn generate_optional_pointer_fields(
    out_dir: &Path,
    fields: &[OptionalPointerField],
    target: NativeOptionTarget,
) {
    let grouped = fields.iter().fold(
        BTreeMap::<&str, Vec<&OptionalPointerField>>::new(),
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
            render_field_ffi(owner, &owner_fields, target),
            render_field_members(&owner_fields)
        );
        write_if_changed(&path, &content.replacen(&marker, &replacement, 1));
    }

    let pointees: BTreeMap<&str, &OptionalPointerField> = fields
        .iter()
        .map(|field| (field.pointee.as_str(), field))
        .collect();
    for (pointee, field) in pointees {
        let path = out_dir
            .join("flight")
            .join(target.backend())
            .join(format!("{pointee}.hx"));
        let content = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let marker = format!("abstract {pointee}({}) {{", target.handle());
        assert_eq!(
            content.matches(&marker).count(),
            1,
            "{} must contain one {marker}",
            path.display()
        );
        let replacement = format!(
            "{}\n{marker}\n\tpublic inline function free():Void {pointee}_OwnedPointerFfi.free(cast this);\n",
            render_pointee_ffi(field, target)
        );
        write_if_changed(&path, &content.replacen(&marker, &replacement, 1));
    }
}

pub fn verify_optional_pointer_fields(
    out_dir: &Path,
    fields: &[OptionalPointerField],
    targets: &[NativeOptionTarget],
) -> Vec<String> {
    let mut errors = Vec::new();
    for target in targets {
        let backend_dir = out_dir.join("flight").join(target.backend());
        let raw_symbols = declared_native_symbols(&backend_dir.join("raw"), target.backend());
        let mut owner_contents = BTreeMap::new();
        let mut pointee_contents = BTreeMap::new();
        for field in fields {
            let owner_content = owner_contents.entry(&field.owner).or_insert_with(|| {
                fs::read_to_string(backend_dir.join(format!("{}.hx", field.owner)))
                    .unwrap_or_default()
            });
            let property = format!(
                "public var {}(get, set):Null<flight.{}>",
                to_camel_case(&field.field),
                field.pointee
            );
            if !owner_content.contains(&property) {
                errors.push(format!(
                    "{} {}.{} is missing typed property {property}",
                    target.backend(),
                    field.owner,
                    field.field
                ));
            }
            for (symbol, _, _) in expected_family(&field.owner, &field.field) {
                if !owner_content.contains(&target.attribute(&symbol)) {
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
            let pointee_content = pointee_contents.entry(&field.pointee).or_insert_with(|| {
                fs::read_to_string(backend_dir.join(format!("{}.hx", field.pointee)))
                    .unwrap_or_default()
            });
            if !pointee_content.contains(&target.attribute(&field.free))
                || !pointee_content.contains("public inline function free():Void")
            {
                errors.push(format!(
                    "{} {} has no typed owned-pointer free method for {}",
                    target.backend(),
                    field.pointee,
                    field.free
                ));
            }
            if raw_symbols.contains(&field.free) {
                errors.push(format!(
                    "{} {} was duplicated in raw externs",
                    target.backend(),
                    field.free
                ));
            }
        }
    }
    errors.sort();
    errors
}

pub fn owner_and_pointee_types(fields: &[OptionalPointerField]) -> BTreeSet<String> {
    fields
        .iter()
        .flat_map(|field| [field.owner.clone(), field.pointee.clone()])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> Vec<OptionalSourceField> {
        vec![OptionalSourceField {
            owner: "Options".into(),
            field: "value".into(),
            source_type: "Option<Value>".into(),
        }]
    }

    fn fixture_surface(drop: &str) -> (FfiSurface, OwnedReturnFrees) {
        let mut c = BTreeMap::new();
        let mut hl = BTreeMap::new();
        for (symbol, c_signature, hl_signature) in expected_family("Options", "value") {
            if symbol != drop {
                c.insert(symbol.clone(), c_signature);
                hl.insert(symbol, hl_signature);
            }
        }
        c.insert("flight_free_value".into(), signature("void", &["void *"]));
        hl.insert("flight_free_value".into(), signature("_VOID", &["_BYTES"]));
        (
            FfiSurface {
                c,
                hl,
                ..FfiSurface::default()
            },
            BTreeMap::from([(
                "flight_get_options_value".into(),
                vec!["flight_free_value".into()],
            )]),
        )
    }

    #[test]
    fn binds_only_an_exact_owned_get_borrowed_set_pointer_quartet() {
        let (surface, owned) = fixture_surface("");
        let result = enforce_optional_pointer_source(&source(), &surface, &owned);
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        assert_eq!(result.bound.len(), 1);
        assert_eq!(result.bound[0].pointee, "Value");
        assert_eq!(result.bound[0].free, "flight_free_value");

        let (mut surface, owned) = fixture_surface("");
        surface.c.insert(
            "flight_set_options_value".into(),
            signature("void", &["void *", "void *"]),
        );
        let drifted = enforce_optional_pointer_source(&source(), &surface, &owned);
        assert!(drifted.bound.is_empty());
        assert!(
            drifted
                .errors
                .iter()
                .any(|error| error.contains("flight_set_options_value is"))
        );
    }

    #[test]
    fn keeps_a_family_the_scan_shows_incomplete_raw_without_refusing() {
        for drop in [
            "flight_has_options_value",
            "flight_clear_options_value",
            "flight_set_options_value",
        ] {
            let (surface, owned) = fixture_surface(drop);
            let result = enforce_optional_pointer_source(&source(), &surface, &owned);
            assert!(result.bound.is_empty(), "{drop}");
            assert!(result.errors.is_empty(), "{drop}: {:?}", result.errors);
        }
        let (mut surface, owned) = fixture_surface("");
        surface.hl.remove("flight_set_options_value");
        let result = enforce_optional_pointer_source(&source(), &surface, &owned);
        assert!(result.bound.is_empty() && result.errors.is_empty());
        let (mut surface, owned) = fixture_surface("");
        surface.hl.remove("flight_free_value");
        let result = enforce_optional_pointer_source(&source(), &surface, &owned);
        assert!(result.bound.is_empty() && result.errors.is_empty());
        let (mut surface, owned) = fixture_surface("");
        surface.native_skips.insert("flight_free_value".into());
        let result = enforce_optional_pointer_source(&source(), &surface, &owned);
        assert!(result.bound.is_empty() && result.errors.is_empty());
    }

    #[test]
    fn ignores_unestablished_ownership_and_refuses_ambiguous_owned_return_claims() {
        let (surface, mut owned) = fixture_surface("");
        owned.clear();
        let missing = enforce_optional_pointer_source(&source(), &surface, &owned);
        assert!(missing.bound.is_empty());
        assert!(missing.errors.is_empty());

        owned.insert(
            "flight_get_options_value".into(),
            vec!["flight_free_value".into(), "flight_free_other".into()],
        );
        let ambiguous = enforce_optional_pointer_source(&source(), &surface, &owned);
        assert!(ambiguous.bound.is_empty());
        assert!(
            ambiguous
                .errors
                .iter()
                .any(|error| error.contains("with 2 free claim(s)"))
        );
    }

    #[test]
    fn renders_typed_pointer_properties_and_explicit_free_methods() {
        let (surface, owned) = fixture_surface("");
        let result = enforce_optional_pointer_source(&source(), &surface, &owned);
        let fields = [&result.bound[0]];
        let hl = format!(
            "{}\n{}\n{}",
            render_field_ffi("Options", &fields, NativeOptionTarget::Hl),
            render_field_members(&fields),
            render_pointee_ffi(&result.bound[0], NativeOptionTarget::Hl)
        );
        assert!(
            hl.contains("get_value(ptr:hl.Bytes):flight._hl.Value"),
            "{hl}"
        );
        assert!(hl.contains("Null<flight.Value>"), "{hl}");
        assert!(hl.contains("flight_free_value"), "{hl}");
        let cpp = render_field_ffi("Options", &fields, NativeOptionTarget::Cpp);
        assert!(cpp.contains("value:flight._cpp.Value"), "{cpp}");
    }

    // The image fetch callbacks are retained, so the scanned ABI offers has/clear and an owned
    // getter with its free but no borrowed-pointer setter: both stay raw with no refusal, under any
    // feature set, and would type as ImageResourceFetch the day a setter is scanned.
    #[test]
    fn pins_the_image_fetch_fields_raw_while_the_scan_lacks_their_setter() {
        let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let production = collect_optional_pointer_source(crates_dir);
        for (owner, field, c_suffix) in [
            (
                "LoadScene2DImageResourcesOptions",
                "fetch",
                "load_scene2_dimage_resources_options_fetch",
            ),
            (
                "Scene3DResourceResolverOptions",
                "fetch",
                "scene3_dresource_resolver_options_fetch",
            ),
        ] {
            assert_eq!(suffix(owner, field), c_suffix);
            assert!(
                !OPTIONAL_POINTER_FIELD_EXCLUSIONS
                    .iter()
                    .any(|(excluded, name, _)| *excluded == owner && *name == field),
                "{owner}.{field} must be decided by the scan, not a name list"
            );
            let source: Vec<OptionalSourceField> = production
                .iter()
                .filter(|candidate| candidate.owner == owner && candidate.field == field)
                .cloned()
                .collect();
            assert_eq!(source.len(), 1, "{owner}.{field}");
            assert_eq!(
                option_named_inner(&source[0].source_type).as_deref(),
                Some("ImageResourceFetch")
            );

            let free = "flight_free_image_resource_fetch".to_string();
            let mut c = BTreeMap::new();
            let mut hl = BTreeMap::new();
            for (symbol, c_signature, hl_signature) in expected_family(owner, field) {
                c.insert(symbol.clone(), c_signature);
                hl.insert(symbol, hl_signature);
            }
            c.insert(free.clone(), signature("void", &["void *"]));
            hl.insert(free.clone(), signature("_VOID", &["_BYTES"]));
            let owned = BTreeMap::from([(format!("flight_get_{c_suffix}"), vec![free.clone()])]);
            let set = format!("flight_set_{c_suffix}");
            let mut scanned = FfiSurface {
                c: c.clone(),
                hl: hl.clone(),
                ..FfiSurface::default()
            };
            scanned.c.remove(&set);
            scanned.hl.remove(&set);
            let raw = enforce_optional_pointer_source(&source, &scanned, &owned);
            assert!(raw.bound.is_empty(), "{owner}.{field}");
            assert!(raw.errors.is_empty(), "{owner}.{field}: {:?}", raw.errors);

            let complete = FfiSurface {
                c,
                hl,
                ..FfiSurface::default()
            };
            let typed = enforce_optional_pointer_source(&source, &complete, &owned);
            assert!(typed.errors.is_empty(), "{:?}", typed.errors);
            assert_eq!(typed.bound.len(), 1);
            assert_eq!(typed.bound[0].pointee, "ImageResourceFetch");
            assert_eq!(typed.bound[0].free, free);
        }
    }

    #[test]
    fn production_inventory_has_all_established_owned_pointer_quartets() {
        let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let ffi_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("target/debug/build");
        let source = collect_optional_pointer_source(crates_dir);
        for (owner, field) in [
            ("FlightDocumentInteractiveStates", "disabled"),
            ("FlightDocumentInteractiveStates", "hover"),
            ("FlightDocumentInteractiveStates", "pressed"),
            ("DebugOptions", "sink"),
            ("ConsoleLogSinkOptions", "formatter"),
            ("FileLogSinkOptions", "formatter"),
            ("ShapeBoundsCommand", "fill_bounds"),
            ("ShapeBoundsCommand", "stroke_bounds"),
        ] {
            assert!(
                source
                    .iter()
                    .any(|candidate| candidate.owner == owner && candidate.field == field),
                "missing {owner}.{field}; build outputs live under {}",
                ffi_dir.display()
            );
        }
    }
}
