//! Every ownership-skipped public function names the owned inputs it waits on, so its residual row
//! says which producer would lower it.

use std::fs;
use std::path::Path;

#[test]
fn every_ownership_skip_names_the_carrier_it_waits_on() {
    let stats = fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_stats.txt")).unwrap();
    let skipped: Vec<&str> = stats
        .lines()
        .filter_map(|line| line.strip_prefix("  public skip: "))
        .filter_map(|rest| rest.split_once(": "))
        .filter(|(_, reason)| reason.starts_with("ownership_policy_skip("))
        .map(|(name, _)| name)
        .collect();
    assert!(!skipped.is_empty());
    for name in skipped {
        // An explicitly listed ownership policy carries its reason in OWNERSHIP_POLICY_SKIP_FNS.
        if name == "create_fanout_log_sink" {
            continue;
        }
        let prefix = format!("  ownership blocker: {name}: needs a producer of ");
        assert!(
            stats.lines().any(|line| line.starts_with(&prefix)),
            "{name} names no blocker"
        );
    }
}

// An open string alias (`pub type SoftKeyboardStyleKind = String;`) by value is owned text, not a
// carrier waiting on a producer: it crosses as a borrowed C string the wrapper copies.
#[test]
fn open_string_aliases_cross_as_text_rather_than_waiting_on_a_producer() {
    let out = Path::new(env!("OUT_DIR"));
    let stats = fs::read_to_string(out.join("ffi_stats.txt")).unwrap();
    let wrappers = fs::read_to_string(out.join("ffi_generated.rs")).unwrap();
    let header = fs::read_to_string(out.join("flight_ffi.h")).unwrap();
    for (function, param) in [
        ("set_soft_keyboard_resize_mode", "mode"),
        ("set_soft_keyboard_style", "style"),
    ] {
        assert!(
            !stats.contains(&format!("public skip: {function}:")),
            "{function}"
        );
        let start = wrappers
            .find(&format!("pub unsafe extern \"C\" fn flight_{function}("))
            .unwrap_or_else(|| panic!("{function} is generated"));
        let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
        assert!(body.contains(&format!("{param}: *const std::ffi::c_char")));
        assert!(body.contains(&format!(
            "let Some(ffi_text_{param}) = (unsafe {{ ffi_c_str({param}) }}) else {{ return None; }};"
        )));
        assert!(header.contains(&format!(
            "void flight_{function}(void * arg0, const char * arg1,"
        )));
        assert!(!wrappers.contains(&format!(
            "#[doc = \"ffi-param {param}: ownership transferred; do not use or free after call\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_{function}("
        )));
    }
}

// Options records taken by value are produced by their generated field constructors: a scalar list
// field is a pointer and count the constructor copies, and a NULL list with a count is refused.
#[test]
fn by_value_options_get_field_constructors_that_copy_scalar_lists() {
    let out = Path::new(env!("OUT_DIR"));
    let stats = fs::read_to_string(out.join("ffi_stats.txt")).unwrap();
    let wrappers = fs::read_to_string(out.join("ffi_generated.rs")).unwrap();
    for function in [
        "create_mesh_geometry",
        "create_mesh_geometry_from_attributes",
    ] {
        assert!(
            !stats.contains(&format!("public skip: {function}:")),
            "{function}"
        );
    }
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_mesh_geometry_options(vertices_ptr: *const f32, vertices_len: usize, layout: *const std::ffi::c_void) -> *mut flight_sdk::MeshGeometryOptions {"
    ));
    assert!(wrappers.contains(
        "    if vertices_ptr.is_null() && vertices_len != 0 { return std::ptr::null_mut(); }"
    ));
    assert!(wrappers.contains("vertices: vertices.into_boxed_slice()"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_mesh_geometry_from_attributes_options(positions_ptr: *const f64, positions_len: usize) -> *mut flight_sdk::MeshGeometryFromAttributesOptions {"
    ));
}

// Tilemap import options are consumed by value, and their field constructor (all fields optional)
// is their producer, so applying them crosses to C.
#[test]
fn tilemap_import_options_are_produced_for_their_by_value_consumer() {
    let out = Path::new(env!("OUT_DIR"));
    let stats = fs::read_to_string(out.join("ffi_stats.txt")).unwrap();
    assert!(!stats.contains("public skip: apply_tilemap_import_options:"));
    assert!(stats.contains("  options constructor: flight_create_tilemap_import_options\n"));
}
