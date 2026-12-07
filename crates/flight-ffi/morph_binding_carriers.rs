//! Native MorphShape accessors preserving the live path identity and command layout.

pub const C_HANDLES: &[(&str, &str)] = &[
    (
        "FfiMorphShapePaintBindings",
        "FlightMorphShapePaintBindings",
    ),
    ("FfiMorphShapePathBindings", "FlightMorphShapePathBindings"),
];

pub const SUPPORT: &str = r#"
pub struct FfiMorphShapeBindingSnapshot<T> {
    owner: std::sync::Weak<std::sync::RwLock<flight_sdk::MorphShape>>,
    layout: Vec<(String, usize)>,
    values: Vec<T>,
}

pub type FfiMorphShapePaintBindings = FfiMorphShapeBindingSnapshot<flight_sdk::MorphShapePaintBinding>;
pub type FfiMorphShapePathBindings = FfiMorphShapeBindingSnapshot<flight_sdk::MorphShapePathBinding>;

fn ffi_morph_shape_command_layout(commands: &[flight_sdk::ShapeCommandToken]) -> Option<Vec<(String, usize)>> {
    let mut cursor = 0_usize;
    let mut layout = Vec::new();
    while cursor < commands.len() {
        let key = commands[cursor].as_str()?;
        let arity = commands.get(cursor + 1)?.as_number()?;
        if !arity.is_finite() || arity < 0.0 || arity.fract() != 0.0 || arity > commands.len() as f64 {
            return None;
        }
        let arity = arity as usize;
        let minimum_arity = match key {
            "beginFill" | "beginTextureFill" | "lineTextureStyle" => 2,
            "drawPath" | "lineStyle" => 3,
            "beginGradientFill" | "lineGradientStyle" => 8,
            _ => 0,
        };
        if arity < minimum_arity {
            return None;
        }
        cursor = cursor.checked_add(2)?.checked_add(arity)?;
        if cursor > commands.len() {
            return None;
        }
        layout.push((key.to_string(), arity));
    }
    Some(layout)
}

fn ffi_resample_morph_shape(shape: &mut flight_sdk::MorphShape) {
    flight_sdk::shape::contract::resample_morph_shape_data(&mut shape.data);
    let runtime = flight_sdk::Node::node_runtime_mut(shape);
    runtime.local_content_id = runtime.local_content_id.wrapping_add(1);
    runtime.local_bounds_id = runtime.local_bounds_id.wrapping_add(1);
}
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
    let mut shape = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    if ffi_morph_shape_command_layout(&shape.data.commands).is_none() {
        return false;
    }
    let path = shape.data.path.clone();
    let Some(primary) = shape.data.path_bindings
        .iter_mut()
        .find(|binding| std::sync::Arc::ptr_eq(&binding.path, &path))
    else { return false; };
    primary.morph = morph.clone();
    shape.data.morph = morph.clone();
    ffi_resample_morph_shape(&mut shape);
    true
}
"#;

pub fn generate_accessors(field: &str) -> Vec<(String, String)> {
    let (handle, validate) = match field {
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
        "paint_bindings" => ("FfiMorphShapePaintBindings", ""),
        "path_bindings" => (
            "FfiMorphShapePathBindings",
            r#"    if !snapshot.values.iter().any(|binding| {
        std::sync::Arc::ptr_eq(&binding.path, &shape.data.path)
            && std::sync::Arc::ptr_eq(&binding.morph, &shape.data.morph)
    }) {
        return false;
    }
"#,
        ),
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
    let shape = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(layout) = ffi_morph_shape_command_layout(&shape.data.commands) else {{ return std::ptr::null_mut(); }};
    Box::into_raw(Box::new(FfiMorphShapeBindingSnapshot {{
        owner: std::sync::Arc::downgrade(&view),
        layout,
        values: shape.data.{field}.clone(),
    }}))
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
    let Some(owner) = snapshot.owner.upgrade() else {{ return false; }};
    if !std::sync::Arc::ptr_eq(&owner, &view) {{ return false; }}
    let mut shape = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    if ffi_morph_shape_command_layout(&shape.data.commands).as_ref() != Some(&snapshot.layout) {{ return false; }}
{validate}    shape.data.{field}.clone_from(&snapshot.values);
    ffi_resample_morph_shape(&mut shape);
    true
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
    (unsafe {{ snapshot.as_ref() }}).map_or(0, |snapshot| snapshot.values.len())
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
