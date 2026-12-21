//! flight-compiler: rust-only
//! Checks Rust kind namespaces against the registered readers.

use std::collections::BTreeSet;

use flight_skeleton2d_formats::*;

fn assert_registered_kinds<'a>(
    namespace: &[(&str, &str)],
    registered: impl Iterator<Item = &'a str>,
) {
    let names: BTreeSet<_> = namespace.iter().map(|(name, _)| *name).collect();
    let keys: BTreeSet<_> = namespace.iter().map(|(_, key)| *key).collect();
    assert_eq!(names.len(), namespace.len());
    assert_eq!(keys.len(), namespace.len());
    assert_eq!(keys, registered.collect::<BTreeSet<_>>());
}

#[test]
fn public_kind_namespaces_cover_the_registered_readers() {
    let mut dragon_bones = create_dragon_bones_registry();
    register_all_dragon_bones_handlers(&mut dragon_bones);
    let mut spine_binary = create_spine_binary_registry();
    register_all_spine_binary_handlers(&mut spine_binary);
    let mut spine_json = create_spine_json_registry();
    register_all_spine_json_handlers(&mut spine_json);

    assert_registered_kinds(
        DRAGON_BONES_SECTION_KIND,
        dragon_bones
            .section_handlers
            .iter()
            .map(|entry| entry.kind.as_str()),
    );
    assert_registered_kinds(
        DRAGON_BONES_TIMELINE_KIND,
        dragon_bones
            .timeline_handlers
            .iter()
            .map(|entry| entry.kind.as_str()),
    );
    assert_registered_kinds(
        SPINE_BINARY_SECTION_KIND,
        spine_binary
            .section_handlers
            .iter()
            .map(|entry| entry.kind.as_str()),
    );
    assert_registered_kinds(
        SPINE_BINARY_TIMELINE_KIND,
        spine_binary
            .timeline_handlers
            .iter()
            .map(|entry| entry.kind.as_str()),
    );
    assert_registered_kinds(
        SPINE_JSON_SECTION_KIND,
        spine_json
            .section_handlers
            .iter()
            .map(|entry| entry.kind.as_str()),
    );
    assert_registered_kinds(
        SPINE_JSON_TIMELINE_KIND,
        spine_json
            .timeline_handlers
            .iter()
            .map(|entry| entry.kind.as_str()),
    );
}
