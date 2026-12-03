const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn storage_namespace_has_one_owned_required_field_constructor() {
    let constructor = GENERATED
        .split_once(
            "pub unsafe extern \"C\" fn flight_create_storage_namespace(prefix: *const std::ffi::c_char)",
        )
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(constructor.contains("ffi_c_str(prefix)"));
    assert!(constructor.contains("prefix: prefix.to_string()"));
    assert!(constructor.contains("Box::into_raw(Box::new(value))"));
    assert!(GENERATED.contains(
        "pub unsafe extern \"C\" fn flight_free_storage_namespace(ptr: *mut flight_sdk::StorageNamespace)"
    ));
    assert!(HEADER.contains("void * flight_create_storage_namespace(const char * arg0);"));
    assert!(HEADER.contains("void flight_free_storage_namespace(void * arg0);"));
}

#[test]
fn storage_namespace_unlocks_every_public_namespaced_operation() {
    assert!(GRAPH.contains(
        "function|flight_create_storage_namespace|surface|reachable|-\nproduce|flight_create_storage_namespace|Box<flight_sdk::StorageNamespace>"
    ));
    for (rust_name, export) in [
        ("clear_storage_namespace", "clearStorageNamespace"),
        (
            "get_namespaced_storage_byte_size",
            "getNamespacedStorageByteSize",
        ),
        (
            "get_namespaced_storage_entries",
            "getNamespacedStorageEntries",
        ),
        ("get_namespaced_storage_item", "getNamespacedStorageItem"),
        (
            "get_namespaced_storage_item_presence",
            "getNamespacedStorageItemPresence",
        ),
        ("get_namespaced_storage_keys", "getNamespacedStorageKeys"),
        (
            "remove_namespaced_storage_item",
            "removeNamespacedStorageItem",
        ),
        ("set_namespaced_storage_item", "setNamespacedStorageItem"),
    ] {
        assert!(
            ROOT_CENSUS.contains(&format!("preferences\t{export}\tgenerated\t")),
            "{export} remains unreachable",
        );
        let body = GENERATED
            .split_once(&format!("fn flight_{rust_name}("))
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(
            body.contains("if namespace.is_null() { return std::ptr::null_mut(); }"),
            "{export} dereferences a NULL namespace",
        );
    }
}
