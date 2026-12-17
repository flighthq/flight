use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::ffi_surface::{FfiSignature, FfiSurface};
use crate::haxe_common::{native_only_type_facade, to_snake_case, write_if_changed};
use crate::option_field::NativeOptionTarget;
use crate::parse::{
    CANVAS_SCAN_CRATES, CrateExports, GL_SCAN_CRATES, SCAN_CRATES, collect_pub_record_list_structs,
    to_camel_case, to_pascal_case,
};
use crate::raw_extern::declared_native_symbols;

// Generated record Vec fields cross as a pair of read-only accessors: `_len(owner)` and
// `_at(owner, index)`. The generated Rust signature retains the concrete owner and element types
// erased by the C and HashLink pointer carriers, while its ownership doc establishes that `_at`
// lends an element owned by the record. Only reviewed, high-count element families are bound.
pub const NATIVE_RECORD_LIST_ELEMENTS: &[&str] = &["ImportDiagnostic"];

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RecordListField {
    pub owner: String,
    pub field: String,
    pub element: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordListFields {
    pub bound: Vec<RecordListField>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnershipClaim {
    pub kind: String,
    pub scope: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmittedRustFunction {
    pub params: Vec<String>,
    pub ret: String,
    pub ownership: Vec<OwnershipClaim>,
}

pub type EmittedRustFunctions = BTreeMap<String, Vec<EmittedRustFunction>>;

fn normalize_rust_type(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split_top_level(value: &str) -> Vec<&str> {
    let mut output = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, character) in value.char_indices() {
        match character {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                output.push(value[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    if start < value.len() {
        output.push(value[start..].trim());
    }
    output
}

fn parse_emitted_function(line: &str) -> Option<(String, Vec<String>, String)> {
    let body = line
        .trim()
        .strip_prefix("pub unsafe extern \"C\" fn ")
        .or_else(|| line.trim().strip_prefix("pub extern \"C\" fn "))?;
    let open = body.find('(')?;
    let mut depth = 0usize;
    let mut close = None;
    for (offset, character) in body[open..].char_indices() {
        match character {
            '(' => depth += 1,
            ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    close = Some(open + offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close?;
    let name = body[..open].trim();
    if !name.starts_with("flight_") {
        return None;
    }
    let params = split_top_level(&body[open + 1..close])
        .into_iter()
        .filter(|param| !param.is_empty())
        .map(|param| param.split_once(':').map(|(_, ty)| normalize_rust_type(ty)))
        .collect::<Option<Vec<_>>>()?;
    let rest = body[close + 1..].trim();
    let ret = rest.split_once('{')?.0.trim();
    let ret = if ret.is_empty() {
        "()"
    } else {
        ret.strip_prefix("->")?.trim()
    };
    Some((name.to_string(), params, normalize_rust_type(ret)))
}

pub fn parse_emitted_rust_functions(text: &str) -> EmittedRustFunctions {
    let mut output = BTreeMap::new();
    let mut pending_ownership = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let mut declaration = String::new();
        let mut trimmed = line.trim();
        if trimmed.starts_with("pub unsafe extern \"C\" fn flight_") && !trimmed.contains('{') {
            declaration.push_str(trimmed);
            for continuation in lines.by_ref() {
                declaration.push(' ');
                declaration.push_str(continuation.trim());
                if continuation.contains('{') {
                    break;
                }
            }
            trimmed = &declaration;
        }
        if let Some(doc) = trimmed
            .strip_prefix("#[doc = \"")
            .and_then(|value| value.strip_suffix("\"]"))
        {
            if let Some(claim) = doc.strip_prefix("flight-ffi ownership|") {
                if let Some((kind, scope)) = claim.split_once('|') {
                    pending_ownership.push(OwnershipClaim {
                        kind: kind.to_string(),
                        scope: scope.to_string(),
                    });
                }
            }
            continue;
        }
        let Some((symbol, params, ret)) = parse_emitted_function(trimmed) else {
            continue;
        };
        output
            .entry(symbol)
            .or_insert_with(Vec::new)
            .push(EmittedRustFunction {
                params,
                ret,
                ownership: std::mem::take(&mut pending_ownership),
            });
    }
    output
}

pub fn load_emitted_rust_functions(ffi_dir: &Path) -> EmittedRustFunctions {
    let path = ffi_dir.join("ffi_generated.rs");
    let source = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
    parse_emitted_rust_functions(&source)
}

fn vec_element(source_type: &str) -> Option<String> {
    let compact: String = source_type.split_whitespace().collect();
    let inner = compact.strip_prefix("Vec<")?.strip_suffix('>')?;
    if inner.is_empty()
        || inner
            .chars()
            .any(|character| !character.is_alphanumeric() && character != '_' && character != ':')
    {
        return None;
    }
    inner.rsplit("::").next().map(str::to_string)
}

fn source_fields(crates_dir: &Path, elements: &[&str]) -> Vec<RecordListField> {
    let mut fields = Vec::new();
    for crate_name in SCAN_CRATES
        .iter()
        .chain(GL_SCAN_CRATES)
        .chain(CANVAS_SCAN_CRATES)
    {
        let src_dir = crates_dir.join(crate_name).join("src");
        if !src_dir.is_dir() {
            continue;
        }
        for structure in collect_pub_record_list_structs(&src_dir) {
            for field in structure.fields {
                let Some(element) = vec_element(&field.ty) else {
                    continue;
                };
                if elements.contains(&element.as_str()) {
                    fields.push(RecordListField {
                        owner: structure.name.clone(),
                        field: field.name,
                        element,
                    });
                }
            }
        }
    }
    fields.sort();
    fields
}

fn suffix(field: &RecordListField) -> String {
    format!("{}_{}", to_snake_case(&field.owner), field.field)
}

fn len_symbol(field: &RecordListField) -> String {
    format!("flight_get_{}_len", suffix(field))
}

fn at_symbol(field: &RecordListField) -> String {
    format!("flight_get_{}_at", suffix(field))
}

fn signature(ret: &str, params: &[&str]) -> FfiSignature {
    FfiSignature {
        ret: ret.to_string(),
        params: params.iter().map(|value| (*value).to_string()).collect(),
    }
}

fn expected_surface(field: &RecordListField) -> [(String, FfiSignature, FfiSignature); 2] {
    [
        (
            len_symbol(field),
            signature("size_t", &["void *"]),
            signature("_I32", &["_BYTES"]),
        ),
        (
            at_symbol(field),
            signature("void *", &["void *", "size_t"]),
            signature("_BYTES", &["_BYTES", "_I32"]),
        ),
    ]
}

fn check_surface_family(field: &RecordListField, surface: &FfiSurface) -> Vec<String> {
    let mut errors = Vec::new();
    for (symbol, expected_c, expected_hl) in expected_surface(field) {
        match surface.c.get(&symbol) {
            None => errors.push(format!("{symbol} is missing from the C surface")),
            Some(actual) if *actual != expected_c => errors.push(format!(
                "{symbol} is {actual:?} on the C surface, expected {expected_c:?}"
            )),
            Some(_) => {}
        }
        match surface.hl.get(&symbol) {
            None => errors.push(format!("{symbol} is missing from the HashLink surface")),
            Some(actual) if *actual != expected_hl => errors.push(format!(
                "{symbol} is {actual:?} on the HashLink surface, expected {expected_hl:?}"
            )),
            Some(_) => {}
        }
        if surface.native_skips.contains(&symbol) {
            errors.push(format!("{symbol} is a native skip"));
        }
    }
    errors
}

fn one_emitted<'a>(
    emitted: &'a EmittedRustFunctions,
    symbol: &str,
) -> Result<&'a EmittedRustFunction, String> {
    match emitted.get(symbol).map(Vec::as_slice) {
        None | Some([]) => Err(format!("{symbol} is missing from ffi_generated.rs")),
        Some([function]) => Ok(function),
        Some(functions) => Err(format!(
            "{symbol} has {} emitted Rust definitions; exactly one is required",
            functions.len()
        )),
    }
}

fn check_emitted_family(field: &RecordListField, emitted: &EmittedRustFunctions) -> Vec<String> {
    let mut errors = Vec::new();
    let owner = format!("*const flight_sdk::{}", field.owner);
    let element = format!("*const flight_sdk::{}", field.element);
    let len = len_symbol(field);
    match one_emitted(emitted, &len) {
        Err(error) => errors.push(error),
        Ok(function) => {
            if function.params != [owner.as_str()] || function.ret != "usize" {
                errors.push(format!(
                    "{len} has emitted Rust signature {:?} -> {}, expected [{owner}] -> usize",
                    function.params, function.ret
                ));
            }
        }
    }
    let at = at_symbol(field);
    match one_emitted(emitted, &at) {
        Err(error) => errors.push(error),
        Ok(function) => {
            if function.params != [owner.as_str(), "usize"] || function.ret != element {
                errors.push(format!(
                    "{at} has emitted Rust signature {:?} -> {}, expected [{owner}, usize] -> {element}",
                    function.params, function.ret
                ));
            }
            match function.ownership.as_slice() {
                [claim] if claim.kind == "borrowed" && !claim.scope.trim().is_empty() => {}
                claims => errors.push(format!(
                    "{at} has ownership claims {claims:?}; exactly one authoritative borrowed claim is required"
                )),
            }
        }
    }
    errors
}

pub fn enforce_record_list_fields(
    crates_dir: &Path,
    exports: &[CrateExports],
    surface: &FfiSurface,
    emitted: &EmittedRustFunctions,
    elements: &[&str],
) -> RecordListFields {
    let fields = source_fields(crates_dir, elements);
    enforce_record_list_source(&fields, exports, surface, emitted, elements)
}

fn enforce_record_list_source(
    fields: &[RecordListField],
    exports: &[CrateExports],
    surface: &FfiSurface,
    emitted: &EmittedRustFunctions,
    elements: &[&str],
) -> RecordListFields {
    let mut result = RecordListFields::default();
    let mut source_by_symbol = BTreeMap::<String, Vec<&RecordListField>>::new();
    let parsed_types: BTreeSet<&str> = exports
        .iter()
        .flat_map(|crate_export| {
            crate_export
                .structs
                .iter()
                .map(|structure| structure.name.as_str())
        })
        .collect();
    for field in fields {
        let len = len_symbol(field);
        let at = at_symbol(field);
        if !surface.c.contains_key(&len)
            && !surface.c.contains_key(&at)
            && !emitted.contains_key(&len)
            && !emitted.contains_key(&at)
        {
            // Source-only record fields are outside this raw-inventory batch. A partial arrival is
            // not ignored: any one companion entering either native surface is enforced below.
            continue;
        }
        source_by_symbol.entry(at).or_default().push(field);
        for generated in [field_view_type(field), element_view_type(&field.element)] {
            if parsed_types.contains(generated.as_str()) {
                result.errors.push(format!(
                    "SDK type {generated} collides with the generated borrowed record-list view"
                ));
            }
        }
    }

    for (symbol, candidates) in &source_by_symbol {
        if candidates.len() != 1 {
            result.errors.push(format!(
                "{symbol} maps to {} source record-list fields; exactly one is required",
                candidates.len()
            ));
            continue;
        }
        let field = candidates[0];
        let mut errors = check_surface_family(field, surface);
        errors.extend(check_emitted_family(field, emitted));
        if errors.is_empty() {
            result.bound.push(field.clone());
        } else {
            result.errors.extend(errors);
        }
    }

    // Surface-first audit: every emitted borrowed `_at` returning a selected record type must map
    // back to exactly one reviewed source field. This catches new owners and source-scan drift.
    for (symbol, functions) in emitted {
        if !symbol.ends_with("_at") {
            continue;
        }
        for function in functions {
            let Some(element) = function
                .ret
                .strip_prefix("*const flight_sdk::")
                .filter(|element| elements.contains(element))
            else {
                continue;
            };
            if !source_by_symbol.contains_key(symbol) {
                result.errors.push(format!(
                    "{symbol} lends selected {element} but has no unique Vec<{element}> source field"
                ));
            }
        }
    }

    result.bound.sort();
    result.errors.sort();
    result.errors.dedup();
    result
}

pub fn field_view_type(field: &RecordListField) -> String {
    format!("{}{}View", field.owner, to_pascal_case(&field.field))
}

pub fn element_view_type(element: &str) -> String {
    format!("{element}View")
}

fn render_field_view(field: &RecordListField, target: NativeOptionTarget) -> String {
    let view = field_view_type(field);
    let element_view = element_view_type(&field.element);
    let handle = target.handle();
    let len = len_symbol(field);
    let at = at_symbol(field);
    format!(
        "package flight.{};\n\n\
private extern class {view}_Ffi {{\n\
\t{}\n\tstatic function length(owner:{handle}):Int;\n\
\t{}\n\tstatic function get(owner:{handle}, index:Int):{handle};\n\
}}\n\n\
/** Generated by flight-bindgen. A borrowed read-only view of {}.{}; the owning {} must remain\n\
\talive and must not be passed mutably while this view or an element from it is used. */\n\
abstract {view}({handle}) {{\n\
\tpublic var length(get, never):Int;\n\
\tinline function get_length():Int return {view}_Ffi.length(cast this);\n\
\tpublic inline function get(index:Int):flight.{element_view} {{\n\
\t\tvar count:Int = get_length();\n\
\t\tif (index < 0 || index >= count) throw new haxe.Exception('{view} index $index is outside 0...$count');\n\
\t\treturn cast {view}_Ffi.get(cast this, index);\n\
\t}}\n\
}}\n",
        target.backend(),
        target.attribute(&len),
        target.attribute(&at),
        field.owner,
        field.field,
        field.owner,
    )
}

fn render_element_view(element: &str, target: NativeOptionTarget) -> String {
    let view = element_view_type(element);
    format!(
        "package flight.{};\n\n\
/** Generated by flight-bindgen. A borrowed read-only {element}; its record-list owner controls\n\
\tthe lifetime. This view has no free operation. */\n\
abstract {view}({}) {{}}\n",
        target.backend(),
        target.handle()
    )
}

fn render_owner_members(fields: &[&RecordListField]) -> String {
    let mut output = String::new();
    for field in fields {
        let name = to_camel_case(&field.field);
        let view = field_view_type(field);
        writeln!(
            output,
            "\tpublic var {name}(get, never):flight.{view};\n\tinline function get_{name}():flight.{view} return cast this;\n"
        )
        .unwrap();
    }
    output
}

pub fn generate_record_list_fields(
    out_dir: &Path,
    fields: &[RecordListField],
    target: NativeOptionTarget,
) {
    let flight_dir = out_dir.join("flight");
    let backend_dir = flight_dir.join(target.backend());
    fs::create_dir_all(&backend_dir).unwrap();
    let mut facades = BTreeSet::new();

    let grouped = fields.iter().fold(
        BTreeMap::<&str, Vec<&RecordListField>>::new(),
        |mut grouped, field| {
            grouped.entry(&field.owner).or_default().push(field);
            grouped
        },
    );
    for (owner, owner_fields) in grouped {
        let path = backend_dir.join(format!("{owner}.hx"));
        let content = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let marker = format!("abstract {owner}({}) {{", target.handle());
        assert_eq!(
            content.matches(&marker).count(),
            1,
            "{} must contain one {marker}",
            path.display()
        );
        let replacement = format!("{marker}\n{}", render_owner_members(&owner_fields));
        write_if_changed(&path, &content.replacen(&marker, &replacement, 1));
        for field in owner_fields {
            let view = field_view_type(field);
            write_if_changed(
                &backend_dir.join(format!("{view}.hx")),
                &render_field_view(field, target),
            );
            facades.insert(view);
        }
    }

    for element in fields
        .iter()
        .map(|field| field.element.as_str())
        .collect::<BTreeSet<_>>()
    {
        let view = element_view_type(element);
        write_if_changed(
            &backend_dir.join(format!("{view}.hx")),
            &render_element_view(element, target),
        );
        facades.insert(view);
    }
    for facade in facades {
        write_if_changed(
            &flight_dir.join(format!("{facade}.hx")),
            &native_only_type_facade(&facade),
        );
    }
}

pub fn facade_types(fields: &[RecordListField]) -> BTreeSet<String> {
    fields
        .iter()
        .flat_map(|field| [field_view_type(field), element_view_type(&field.element)])
        .collect()
}

pub fn owner_types(fields: &[RecordListField]) -> BTreeSet<String> {
    fields.iter().map(|field| field.owner.clone()).collect()
}

pub fn verify_record_list_fields(
    out_dir: &Path,
    surface: &FfiSurface,
    fields: &[RecordListField],
    targets: &[NativeOptionTarget],
) -> Vec<String> {
    let mut errors = Vec::new();
    for target in targets {
        let backend_dir = out_dir.join("flight").join(target.backend());
        let raw_symbols = declared_native_symbols(&backend_dir.join("raw"), target.backend());
        let mut owner_contents = BTreeMap::new();
        for field in fields {
            let owner = owner_contents.entry(&field.owner).or_insert_with(|| {
                fs::read_to_string(backend_dir.join(format!("{}.hx", field.owner)))
                    .unwrap_or_default()
            });
            let view = field_view_type(field);
            let property = format!(
                "public var {}(get, never):flight.{view}",
                to_camel_case(&field.field)
            );
            if !owner.contains(&property) {
                errors.push(format!(
                    "{} {}.{} is missing typed record-list property {property}",
                    target.backend(),
                    field.owner,
                    field.field
                ));
            }
            let view_content =
                fs::read_to_string(backend_dir.join(format!("{view}.hx"))).unwrap_or_default();
            for symbol in [len_symbol(field), at_symbol(field)] {
                if !view_content.contains(&target.attribute(&symbol)) {
                    errors.push(format!(
                        "{} {symbol} is missing from typed {view}",
                        target.backend()
                    ));
                }
                if raw_symbols.contains(&symbol) {
                    errors.push(format!(
                        "{} {symbol} was duplicated in raw externs",
                        target.backend()
                    ));
                }
            }
            if view_content.contains("function free") || view_content.contains("function set_") {
                errors.push(format!(
                    "{} {view} exposes free or mutation on a borrowed list view",
                    target.backend()
                ));
            }
            let element_view = element_view_type(&field.element);
            let element_content =
                fs::read_to_string(backend_dir.join(format!("{element_view}.hx")))
                    .unwrap_or_default();
            if element_content.is_empty() || element_content.contains("function free") {
                errors.push(format!(
                    "{} {element_view} is missing or exposes free on a borrowed element",
                    target.backend()
                ));
            }

            // This batch deliberately binds only the immutable len/at pair. The mutable pointer
            // accessor remains raw so no write capability is smuggled into a read-only view.
            let at_mut = format!("{}_mut", at_symbol(field));
            if surface.c.contains_key(&at_mut) && !raw_symbols.contains(&at_mut) {
                errors.push(format!(
                    "{} {at_mut} did not remain in raw externs",
                    target.backend()
                ));
            }
        }
    }
    errors.sort();
    errors.dedup();
    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::{ParsedStruct, StructField};

    fn field() -> RecordListField {
        RecordListField {
            owner: "ParseResult".into(),
            field: "diagnostics".into(),
            element: "ImportDiagnostic".into(),
        }
    }

    fn exports() -> Vec<CrateExports> {
        vec![CrateExports {
            dir_name: "flight-fixture".into(),
            fns: Vec::new(),
            structs: vec![ParsedStruct {
                name: "ParseResult".into(),
                fields: vec![StructField {
                    name: "diagnostics".into(),
                    ty: "Vec<ImportDiagnostic>".into(),
                }],
            }],
            enums: Vec::new(),
        }]
    }

    fn surface() -> FfiSurface {
        let field = field();
        let mut surface = FfiSurface::default();
        for (symbol, c, hl) in expected_surface(&field) {
            surface.c.insert(symbol.clone(), c);
            surface.hl.insert(symbol, hl);
        }
        surface.c.insert(
            format!("{}_mut", at_symbol(&field)),
            signature("void *", &["void *", "size_t"]),
        );
        surface
    }

    fn emitted(ownership: &str) -> EmittedRustFunctions {
        parse_emitted_rust_functions(&format!(
            "#[doc = \"flight-ffi contract|Returns the number of diagnostics elements of the record; NULL returns 0.\"]\n\
             #[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_get_parse_result_diagnostics_len(ptr: *const flight_sdk::ParseResult) -> usize {{ 0 }}\n\
             #[doc = \"flight-ffi ownership|{ownership}|the record remains alive\"]\n\
             #[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_get_parse_result_diagnostics_at(ptr: *const flight_sdk::ParseResult, index: usize) -> *const flight_sdk::ImportDiagnostic {{ std::ptr::null() }}\n"
        ))
    }

    #[test]
    fn parses_concrete_emitted_signatures_and_ownership_claims() {
        let functions = emitted("borrowed");
        assert_eq!(
            functions["flight_get_parse_result_diagnostics_at"][0],
            EmittedRustFunction {
                params: vec!["*const flight_sdk::ParseResult".into(), "usize".into()],
                ret: "*const flight_sdk::ImportDiagnostic".into(),
                ownership: vec![OwnershipClaim {
                    kind: "borrowed".into(),
                    scope: "the record remains alive".into(),
                }],
            }
        );
    }

    #[test]
    fn enforcement_requires_exact_surface_signature_type_and_borrowed_metadata() {
        let complete = enforce_record_list_source(
            &[field()],
            &exports(),
            &surface(),
            &emitted("borrowed"),
            NATIVE_RECORD_LIST_ELEMENTS,
        );
        assert_eq!(complete.bound, [field()]);
        assert!(complete.errors.is_empty(), "{:?}", complete.errors);

        let owned = enforce_record_list_source(
            &[field()],
            &exports(),
            &surface(),
            &emitted("owned-return"),
            NATIVE_RECORD_LIST_ELEMENTS,
        );
        assert!(owned.bound.is_empty());
        assert!(
            owned
                .errors
                .iter()
                .any(|error| error.contains("borrowed claim"))
        );

        let mut drifted = emitted("borrowed");
        drifted
            .get_mut("flight_get_parse_result_diagnostics_at")
            .unwrap()[0]
            .ret = "*const flight_sdk::Other".into();
        let drifted = enforce_record_list_source(
            &[field()],
            &exports(),
            &surface(),
            &drifted,
            NATIVE_RECORD_LIST_ELEMENTS,
        );
        assert!(drifted.bound.is_empty());
        assert!(
            drifted
                .errors
                .iter()
                .any(|error| error.contains("expected"))
        );
    }

    #[test]
    fn renders_read_only_views_without_free_or_mutable_accessors() {
        for target in [NativeOptionTarget::Hl, NativeOptionTarget::Cpp] {
            let source = render_field_view(&field(), target);
            assert!(
                source.contains("public var length(get, never):Int"),
                "{source}"
            );
            assert!(source.contains("flight.ImportDiagnosticView"), "{source}");
            assert!(!source.contains("function free"), "{source}");
            assert!(!source.contains("at_mut"), "{source}");
            let element = render_element_view("ImportDiagnostic", target);
            assert!(element.contains("borrowed read-only ImportDiagnostic"));
            assert!(!element.contains("function free"));
        }
    }

    #[test]
    fn production_source_inventory_has_eight_candidates_before_the_raw_surface_filter() {
        let crates_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let fields = source_fields(crates_dir, NATIVE_RECORD_LIST_ELEMENTS);
        assert_eq!(fields.len(), 8, "{fields:?}");
        assert!(fields.iter().all(|field| field.field == "diagnostics"));
        assert_eq!(
            fields
                .iter()
                .map(|field| field.owner.as_str())
                .collect::<Vec<_>>(),
            [
                "LibgdxParseResult",
                "ParticleConfigParseResult",
                "ParticleDesignerParseResult",
                "ParticleFormatParseDocumentResult",
                "PixiParseResult",
                "SpineParseResult",
                "StarlingPexParseResult",
                "UnityParseResult",
            ]
        );
    }
}
