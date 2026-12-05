//! The interaction values C supplies: a dispatch layer implemented by a C callback, and the hit
//! result record a graph hit description fills.
//!
//! A dispatch layer is a shared callable the manager clones into each dispatch plan and runs with no
//! manager lock held. Its C context is released once, when the last clone drops. The target node
//! reaches the callback as a FlightNode handle borrowed for that call.

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Wraps a C interaction dispatch layer as a caller-owned InteractionDispatchLayer for flight_connect_interaction_dispatch_layer. Before each pointer signal is delivered, layer_fn is called with ctx, the target node (a handle borrowed for the call), the InteractionSignalName discriminant and the pointer event data (borrowed for the call); returning false suppresses that delivery. The handle and every manager it is connected to share ctx; release, if not NULL, is called with ctx once the last of them drops. A NULL layer_fn returns NULL and releases nothing."]
#[doc = "flight-ffi ownership|owned-return|flight_free_interaction_dispatch_layer|flight_sdk::InteractionDispatchLayer"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_interaction_dispatch_layer(layer_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const FlightNode, u32, *const flight_sdk::PointerEventData) -> bool>, ctx: *mut std::ffi::c_void, release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut flight_sdk::InteractionDispatchLayer {
    let Some(layer_fn) = layer_fn else { return std::ptr::null_mut(); };
    let guard = FfiSignalCallbackRelease { ctx: ctx.expose_provenance(), release };
    let layer: flight_sdk::InteractionDispatchLayer = std::sync::Arc::new(move |target, name, data| {
        let target = ffi_node_from_node_ref(target.clone());
        layer_fn(guard.ctx(), &target, name as u32, data)
    });
    Box::into_raw(Box::new(layer))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_interaction_dispatch_layer(layer: *mut flight_sdk::InteractionDispatchLayer) {
    if !layer.is_null() {
        unsafe { drop(Box::from_raw(layer)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned HitTestResult with no node, zero local coordinates and sub-index -1, for flight_describe_graph_hit to fill."]
#[doc = "flight-ffi ownership|owned-return|flight_free_hit_test_result|flight_sdk::HitTestResult"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_hit_test_result() -> *mut flight_sdk::HitTestResult {
    Box::into_raw(Box::new(flight_sdk::HitTestResult { local_x: 0.0, local_y: 0.0, node: None, sub_index: -1 }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_hit_test_result(result: *mut flight_sdk::HitTestResult) {
    if !result.is_null() {
        unsafe { drop(Box::from_raw(result)); }
    }
}
#[doc = "flight-ffi contract|Returns a new caller-owned handle to the node result describes, released with flight_free_node; NULL when result is NULL or describes no node."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node|FlightNode"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_hit_test_result_node(result: *const flight_sdk::HitTestResult) -> *mut FlightNode {
    let Some(node) = unsafe { result.as_ref() }.and_then(|result| result.node.clone()) else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(ffi_node_from_node_ref(node)))
}
"#;
