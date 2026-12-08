//! Typed coverage of the value-generic entity helpers in the native headline census.
//!
//! `allocateEntity`, `cloneEntity` and `createGuardedEntity` are generic over every entity type, so
//! C cannot call them directly; a C caller uses a concrete projection or each type's own typed
//! `create*` and `clone*` functions instead. This census derives the remaining gaps: entity types
//! with a C surface but no C producer, and TypeScript `clone*` exports that are still residual
//! rows. The committed ceiling may shrink but never grow. While it is not empty each generic
//! helper must remain an actionable residual or have a reachable concrete projection.

use std::collections::BTreeSet;
use std::path::Path;

const CEILING: &str = include_str!("ffi_entity_typed_coverage_native.tsv");
const HELPERS: &[&str] = &["allocateEntity", "cloneEntity", "createGuardedEntity"];
const HELPER_PROJECTIONS: &[(&str, &str)] = &[
    ("allocateEntity", "flight_allocate_sampler_entity"),
    ("cloneEntity", "flight_clone_sampler_entity"),
    (
        "createGuardedEntity",
        "flight_create_guarded_sampler_entity",
    ),
];

fn crates_root() -> &'static Path {
    return Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
}

// Every type a scanned crate declares an entity with `impl_entity!(Type)`.
fn collect_entity_types() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut pending = vec![crates_root().to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            if path.is_dir() {
                if name != "target" && name != "tests" && !name.starts_with('.') {
                    pending.push(path);
                }
                continue;
            }
            if !name.ends_with(".rs") || !path.to_string_lossy().contains("/src/") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            for (index, _) in text.match_indices("impl_entity!(") {
                let rest = &text[index + "impl_entity!(".len()..];
                let name: String = rest
                    .trim_start()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if name.chars().next().is_some_and(char::is_uppercase) {
                    out.insert(name);
                }
            }
        }
    }
    return out;
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (index, c) in name.chars().enumerate() {
        if c.is_uppercase() && index > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    return out;
}

// Whether `text` names `flight_sdk::{name}` as a whole type name.
fn mentions(text: &str, name: &str) -> bool {
    let needle = format!("flight_sdk::{name}");
    return text.match_indices(&needle).any(|(index, _)| {
        return !text[index + needle.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
    });
}

// The base node's type argument names the payload. Its constructor name alone would
// imply "Node", which is the trait and has no concrete entity slot.
fn produces_plain_node_fields(wrappers: &str, graph: &str) -> bool {
    let Some((_, constructor)) = wrappers.split_once(
        "pub unsafe extern \"C\" fn flight_create_node(kind: *const std::ffi::c_char) -> *mut FlightNode {",
    ) else {
        return false;
    };
    let Some((body, _)) = constructor.split_once("\n}") else {
        return false;
    };
    graph
        .lines()
        .any(|row| row == "function|flight_create_node|surface|reachable|-")
        && graph
            .lines()
            .any(|row| row == "produce|flight_create_node|Box<FlightNode>")
        && body.contains(
            "let value = flight_sdk::node::contract::create_node::<flight_sdk::NodeFields>(kind);",
        )
        && body.contains("let node = flight_sdk::publish_node(value);")
        && body.contains("Box::into_raw(Box::new(ffi_node_from_concrete(node)))")
}

fn derive_gaps() -> BTreeSet<String> {
    let wrappers = crate::generated("ffi_generated.rs");
    let graph = crate::generated("ffi_reachability_graph.tsv");
    let residual = crate::generated("ffi_root_census_residual.tsv");
    // Types some C function produces, owned or lent, through any carrier spelling.
    let produced: BTreeSet<String> = graph
        .lines()
        .filter_map(|line| line.strip_prefix("produce|"))
        .filter_map(|line| line.split('|').nth(1))
        .filter_map(|carrier| {
            let carrier = carrier.trim_end_matches('>');
            let index = carrier.rfind("flight_sdk::")?;
            return Some(carrier[index + "flight_sdk::".len()..].to_string());
        })
        .collect();
    // Node types C creates: their own data travels with the FlightNode that holds it.
    let created_nodes: BTreeSet<String> = wrappers
        .match_indices("ffi_node_from_concrete")
        .filter_map(|(index, _)| {
            let rest = &wrappers[index..];
            let call = rest.find("flight_sdk::create_")?;
            let name: String = rest[call + "flight_sdk::create_".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            return Some(name);
        })
        .collect();
    let mut gaps = BTreeSet::new();
    for entity in collect_entity_types() {
        if !mentions(wrappers, &entity)
            || produced.contains(&entity)
            || (entity == "NodeFields" && produces_plain_node_fields(wrappers, graph))
        {
            continue;
        }
        let node_data = entity
            .strip_suffix("Data")
            .is_some_and(|node| created_nodes.contains(&snake(node)));
        if created_nodes.contains(&snake(&entity)) || node_data {
            continue;
        }
        gaps.insert(format!("uncreated\t{entity}"));
    }
    for line in residual.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split('\t');
        let (Some(package), Some(export)) = (fields.next(), fields.next()) else {
            continue;
        };
        if export.starts_with("clone") && !HELPERS.contains(&export) {
            gaps.insert(format!("unclonable\t{package}\t{export}"));
        }
    }
    return gaps;
}

fn ceiling() -> BTreeSet<String> {
    return CEILING
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect();
}

#[test]
fn typed_entity_coverage_gaps_stay_within_the_committed_ceiling() {
    if !cfg!(feature = "native") {
        // The native build is the headline census; other feature sets see fewer types.
        return;
    }
    let derived = derive_gaps();
    let ceiling = ceiling();
    let grown: Vec<&String> = derived.difference(&ceiling).collect();
    assert!(
        grown.is_empty(),
        "typed entity coverage regressed against the committed ceiling: {grown:#?}"
    );
}

#[test]
fn value_generic_entity_helpers_stay_actionable_or_projected_while_typed_coverage_has_gaps() {
    if !cfg!(feature = "native") || ceiling().is_empty() {
        return;
    }
    let residual = crate::generated("ffi_root_census_residual.tsv");
    let graph = crate::generated("ffi_reachability_graph.tsv");
    for (helper, projection) in HELPER_PROJECTIONS {
        let remains_actionable = residual
            .lines()
            .any(|line| line.starts_with(&format!("entity\t{helper}\t")));
        let is_projected = graph
            .lines()
            .any(|line| line == format!("function|{projection}|surface|reachable|-"));
        assert!(
            remains_actionable || is_projected,
            "{helper} left the residual without a reachable concrete projection"
        );
    }
}
