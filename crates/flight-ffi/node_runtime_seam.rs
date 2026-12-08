//! Concrete node projections for the package-private runtime-tier initializers.
//!
//! C owns `FlightNode`, never the detached runtime records. These wrappers apply the same SDK
//! initializers to the runtime tier inside a compatible node. Bounds behavior is retained while
//! its caches are reset, so a kind-specific bounds computer is never replaced by the default.

/// One node runtime seam: the `crate-dir|function` census key, C symbol and source.
pub struct NodeRuntimeSeam {
    pub census_key: &'static str,
    pub symbol: &'static str,
    pub source: &'static str,
}

pub const NODE_RUNTIME_SEAMS: &[NodeRuntimeSeam] = &[
    NodeRuntimeSeam {
        census_key: "flight-node|init_appearance_runtime_trait",
        symbol: "flight_init_node_appearance_runtime_trait",
        source: r#"#[doc = "flight-ffi contract|Resets the resolved appearance cache inside a 2D or 3D node. Returns false for NULL or a node without an appearance runtime."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_init_node_appearance_runtime_trait(node: *const FlightNode) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    if let Some(view) = node.node2d.as_ref() {
        let mut guard = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        let runtime = &mut flight_sdk::Node2D::node2d_fields_mut(&mut *guard).node2d_runtime_mut().appearance;
        flight_sdk::init_appearance_runtime_trait(runtime);
        return true;
    }
    if let Some(view) = node.node3d.as_ref() {
        let mut guard = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        let runtime = &mut flight_sdk::Node3D::node3d_fields_mut(&mut *guard).node3d_runtime_mut().appearance;
        flight_sdk::init_appearance_runtime_trait(runtime);
        return true;
    }
    false
}"#,
    },
    NodeRuntimeSeam {
        census_key: "flight-node|init_bounds_rectangle_runtime_trait",
        symbol: "flight_init_node_bounds_rectangle_runtime_trait",
        source: r#"#[doc = "flight-ffi contract|Resets the bounds caches inside a 2D node while preserving its configured local-bounds behavior. Returns false for NULL or a non-2D node."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_init_node_bounds_rectangle_runtime_trait(node: *const FlightNode) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = node.node2d.as_ref() else { return false; };
    let mut guard = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let runtime = &mut flight_sdk::Node2D::node2d_fields_mut(&mut *guard).node2d_runtime_mut().bounds;
    let methods = flight_sdk::node::contract::BoundsRectangleRuntimeMethods {
        compute_local_bounds_rectangle: Some(runtime.compute_local_bounds_rectangle.clone()),
        is_local_bounds_rectangle_valid: runtime.is_local_bounds_rectangle_valid.clone(),
    };
    flight_sdk::init_bounds_rectangle_runtime_trait(runtime, Some(&methods));
    true
}"#,
    },
    NodeRuntimeSeam {
        census_key: "flight-node|init_transform2d_runtime_trait",
        symbol: "flight_init_node_transform2_d_runtime_trait",
        source: r#"#[doc = "flight-ffi contract|Resets the transform caches inside a 2D node. Returns false for NULL or a non-2D node."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_init_node_transform2_d_runtime_trait(node: *const FlightNode) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = node.node2d.as_ref() else { return false; };
    let mut guard = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let runtime = &mut flight_sdk::Node2D::node2d_fields_mut(&mut *guard).node2d_runtime_mut().transform2d;
    flight_sdk::init_transform2d_runtime_trait(runtime, None);
    true
}"#,
    },
    NodeRuntimeSeam {
        census_key: "flight-node|init_transform3d_runtime_trait",
        symbol: "flight_init_node_transform3_d_runtime_trait",
        source: r#"#[doc = "flight-ffi contract|Resets the transform caches inside a 3D node. Returns false for NULL or a non-3D node."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_init_node_transform3_d_runtime_trait(node: *const FlightNode) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = node.node3d.as_ref() else { return false; };
    let mut guard = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let runtime = &mut flight_sdk::Node3D::node3d_fields_mut(&mut *guard).node3d_runtime_mut().transform3d;
    flight_sdk::init_transform3d_runtime_trait(runtime);
    true
}"#,
    },
];
