//! Native MorphShape accessors preserving the live path identity and command layout.

pub const C_HANDLES: &[(&str, &str)] = &[
    (
        "FfiMorphShapePaintBindings",
        "FlightMorphShapePaintBindings",
    ),
    ("FfiMorphShapePathBindings", "FlightMorphShapePathBindings"),
];

pub const OPERATIONS: &[(&str, &str)] = &[
    (
        "set_morph_shape_primary_morph",
        "flight_set_morph_shape_morph",
    ),
    (
        "save_morph_shape_path_bindings",
        "flight_get_morph_shape_path_bindings",
    ),
    (
        "restore_morph_shape_path_bindings",
        "flight_set_morph_shape_path_bindings",
    ),
    (
        "save_morph_shape_paint_bindings",
        "flight_get_morph_shape_paint_bindings",
    ),
    (
        "restore_morph_shape_paint_bindings",
        "flight_set_morph_shape_paint_bindings",
    ),
];

pub const SUPPORT: &str = r#"
pub type FfiMorphShapePaintBindings = flight_sdk::MorphShapeBindingSnapshot<flight_sdk::MorphShapePaintBinding>;
pub type FfiMorphShapePathBindings = flight_sdk::MorphShapeBindingSnapshot<flight_sdk::MorphShapePathBinding>;
"#;

const GET_MORPH: &str = r#"#[doc = "flight-ffi contract|Returns an owned handle to the MorphShape's primary path morph or NULL for a NULL or wrong-kind node."]
#[doc = "flight-ffi ownership|owned-return|flight_free_path_morph_ref|flight_sdk::Ref<flight_sdk::PathMorph>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_morph_shape_morph(node: *const FlightNode) -> *mut flight_sdk::Ref<flight_sdk::PathMorph> {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let Some(view) = ffi_node_concrete::<flight_sdk::MorphShape>(node) else { return std::ptr::null_mut(); };
    let morph = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.morph.clone();
    Box::into_raw(Box::new(morph))
}
"#;

const SET_MORPH: &str = r#"#[doc = "flight-ffi contract|Replaces the primary morph and samples it into the existing live path at the current progress. NULL, wrong-kind nodes, malformed command streams and a shape with no primary binding return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_morph_shape_morph(node: *mut FlightNode, morph: *const flight_sdk::Ref<flight_sdk::PathMorph>) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = ffi_node_concrete::<flight_sdk::MorphShape>(node) else { return false; };
    let Some(morph) = (unsafe { morph.as_ref() }) else { return false; };
    flight_sdk::set_morph_shape_primary_morph(&view, morph)
}
"#;

pub fn generate_accessors(field: &str) -> Vec<(String, String)> {
    let handle = match field {
        "morph" => {
            return vec![
                (
                    "flight_get_morph_shape_morph".to_string(),
                    GET_MORPH.to_string(),
                ),
                (
                    "flight_set_morph_shape_morph".to_string(),
                    SET_MORPH.to_string(),
                ),
            ];
        }
        "paint_bindings" => "FfiMorphShapePaintBindings",
        "path_bindings" => "FfiMorphShapePathBindings",
        _ => return Vec::new(),
    };
    let get = format!("flight_get_morph_shape_{field}");
    let set = format!("flight_set_morph_shape_{field}");
    let len = format!("flight_get_morph_shape_{field}_len");
    let free = format!("flight_free_morph_shape_{field}");
    vec![
        (
            get.clone(),
            format!(
                r#"#[doc = "flight-ffi contract|Returns a caller-owned {field} snapshot for this shape and command layout. Invalid nodes or malformed command streams return NULL."]
#[doc = "flight-ffi ownership|owned-return|{free}|{handle}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {get}(node: *const FlightNode) -> *mut {handle} {{
    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return std::ptr::null_mut(); }};
    let Some(view) = ffi_node_concrete::<flight_sdk::MorphShape>(node) else {{ return std::ptr::null_mut(); }};
    flight_sdk::save_morph_shape_{field}(&view).map_or(std::ptr::null_mut(), |snapshot| Box::into_raw(Box::new(snapshot)))
}}
"#
            ),
        ),
        (
            set.clone(),
            format!(
                r#"#[doc = "flight-ffi contract|Restores {field} to the same shape with a matching command layout and compatible primary morph. The caller retains the snapshot. Incompatible inputs return false and leave the shape unchanged."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {set}(node: *mut FlightNode, snapshot: *const {handle}) -> bool {{
    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};
    let Some(view) = ffi_node_concrete::<flight_sdk::MorphShape>(node) else {{ return false; }};
    let Some(snapshot) = (unsafe {{ snapshot.as_ref() }}) else {{ return false; }};
    flight_sdk::restore_morph_shape_{field}(&view, snapshot)
}}
"#
            ),
        ),
        (
            len.clone(),
            format!(
                r#"#[doc = "flight-ffi contract|Reports the number of bindings in the snapshot. NULL returns zero."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {len}(snapshot: *const {handle}) -> usize {{
    (unsafe {{ snapshot.as_ref() }}).map_or(0, flight_sdk::get_morph_shape_binding_count)
}}
"#
            ),
        ),
        (
            free.clone(),
            format!(
                r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn {free}(snapshot: *mut {handle}) {{
    if !snapshot.is_null() {{ drop(unsafe {{ Box::from_raw(snapshot) }}); }}
}}
"#
            ),
        ),
    ]
}
