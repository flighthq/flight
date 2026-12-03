use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

fn wrapper<'a>(wrappers: &'a str, name: &str) -> &'a str {
    return wrappers
        .split_once(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("missing generated wrapper {name}"))
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
}

#[test]
fn cff_dict_uses_a_typed_owned_map_result() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(
        census
            .lines()
            .any(|actual| actual == "font-formats\treadCffDict\tgenerated\t")
    );
    for row in [
        "function|flight_read_cff_dict|surface|reachable|-",
        "consume|flight_read_cff_dict_result_free|Box<std::collections::HashMap<usize,Vec<f32>>>",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    // The result free waits on its boxed map carrier, or is reachable once the graph produces it.
    assert!(graph.lines().any(|actual| {
        actual
            == "function|flight_read_cff_dict_result_free|support|unreachable|Box<std::collections::HashMap<usize,Vec<f32>>>"
            || actual == "function|flight_read_cff_dict_result_free|support|reachable|-"
    }));

    let read = wrapper(&wrappers, "flight_read_cff_dict");
    assert!(read.contains("Box::into_raw(Box::new(vec))"));
    let get = wrapper(&wrappers, "flight_read_cff_dict_result_get");
    assert!(get.contains("key: usize, index: usize, out_value: *mut f32"));
    assert!(get.contains("values.get(index)"));
    let get_len = wrapper(&wrappers, "flight_read_cff_dict_result_get_len");
    assert!(get_len.contains("get(&key).map_or(0, Vec::len)"));
    let get_key = wrapper(&wrappers, "flight_read_cff_dict_result_get_key");
    assert!(get_key.contains("keys.sort_unstable()"));

    for contract in [
        "call flight_read_cff_dict_result_free when done",
        "Copies one scalar value for key and index into out_value",
        "Returns the number of scalar values stored for key",
    ] {
        assert!(header.contains(contract), "missing contract: {contract}");
    }
}
