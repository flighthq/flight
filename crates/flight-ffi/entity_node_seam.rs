//! The node-backed entity runtime and binding operations.
//!
//! The `Node: Entity` bound lets these wrappers use the node's own lock and runtime. Every
//! handle to the same node sees the same UID and binding.

/// One seam wrapper: the `crate-dir|function` census key, the C symbol and its source.
pub struct EntityNodeSeam {
    pub census_key: &'static str,
    pub symbol: &'static str,
    pub source: &'static str,
}

/// The owned return of `strip_entity_runtime`, released by its generated free.
pub const STRIPPED_ENTITY: &str = "flight_sdk::EntityWithoutRuntime";

pub const C_HANDLES: &[(&str, &str)] = &[("FfiEntityBindingRef", "FlightEntityBinding")];

// Animation tracks use the SDK's entity allocation and clone helpers. Node binding reads use
// the checked downcast to the C-owned binding type.
pub const EXISTING_INSTANTIATIONS: &[(&str, &str)] = &[
    ("flight-entity|allocate_entity", "flight_create_animation_track"),
    ("flight-entity|clone_entity", "flight_clone_animation_track"),
    ("flight-entity|get_entity_binding_as", "flight_get_entity_binding"),
];

pub const BINDING_SUPPORT_SYMBOLS: &[&str] = &[
    "flight_create_entity_binding",
    "flight_free_entity_binding",
    "flight_get_entity_binding_context",
];

pub const BINDING_SUPPORT: &str = r#"
pub struct FfiEntityBinding {
    owner: FfiSignalCallbackRelease,
}

pub type FfiEntityBindingRef = std::sync::Arc<FfiEntityBinding>;

#[doc = "flight-ffi contract|Owns the supplied context until the last binding handle or node attachment releases it. Calls the optional release function once on the thread that drops the last reference."]
#[doc = "flight-ffi ownership|owned-return|flight_free_entity_binding|FfiEntityBindingRef"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_entity_binding(context: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut FfiEntityBindingRef {
    let owner = FfiSignalCallbackRelease { ctx: context as usize, release: release_fn };
    Box::into_raw(Box::new(std::sync::Arc::new(FfiEntityBinding { owner })))
}

#[doc = "flight-ffi contract|Releases the caller's reference to the entity binding. A node holding an attachment keeps its own reference."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_entity_binding(binding: *mut FfiEntityBindingRef) {
    if !binding.is_null() {
        drop(unsafe { Box::from_raw(binding) });
    }
}

#[doc = "flight-ffi contract|Lends the context of a binding for as long as the caller keeps its binding handle. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the caller's binding handle stays live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_entity_binding_context(binding: *const FfiEntityBindingRef) -> *mut std::ffi::c_void {
    (unsafe { binding.as_ref() }).map_or(std::ptr::null_mut(), |binding| binding.owner.ctx())
}

fn ffi_take_node_binding(node: &mut dyn flight_sdk::Node) -> Option<Box<dyn std::any::Any + Send + Sync>> {
    node.entity_runtime_mut().data.as_mut()?.binding.take()
}
"#;

pub const ENTITY_NODE_SEAMS: &[EntityNodeSeam] = &[
    EntityNodeSeam {
        census_key: "flight-entity|attach_entity_binding",
        symbol: "flight_attach_entity_binding",
        source: r#"#[doc = "flight-ffi contract|Attaches a shared reference to the binding. NULL inputs return false and change nothing. Replaced bindings release after the node lock has been dropped."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_attach_entity_binding(node: *const FlightNode, binding: *const FfiEntityBindingRef) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(binding) = (unsafe { binding.as_ref() }) else { return false; };
    let replacement = binding.clone();
    let mut guard = node.node.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let old = ffi_take_node_binding(&mut *guard);
    flight_sdk::attach_entity_binding(&mut *guard, Box::new(replacement));
    drop(guard);
    drop(old);
    true
}"#,
    },
    EntityNodeSeam {
        census_key: "flight-entity|detach_entity_binding",
        symbol: "flight_detach_entity_binding",
        source: r#"#[doc = "flight-ffi contract|Detaches the node's binding. A NULL node does nothing. Any release runs after the node lock has been dropped."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_detach_entity_binding(node: *const FlightNode) {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return; };
    let mut guard = node.node.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let old = ffi_take_node_binding(&mut *guard);
    flight_sdk::detach_entity_binding(&mut *guard);
    drop(guard);
    drop(old);
}"#,
    },
    EntityNodeSeam {
        census_key: "flight-entity|get_entity_binding",
        symbol: "flight_get_entity_binding",
        source: r#"#[doc = "flight-ffi contract|Returns an owned reference to the node's C entity binding. Absent bindings, bindings of another native type, and NULL nodes return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_entity_binding|FfiEntityBindingRef"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_entity_binding(node: *const FlightNode) -> *mut FfiEntityBindingRef {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let guard = node.node.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(binding) = flight_sdk::get_entity_binding_as::<FfiEntityBindingRef, _>(&*guard) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(binding.clone()))
}"#,
    },
    EntityNodeSeam {
        census_key: "flight-entity|get_entity_uid",
        symbol: "flight_get_entity_uid",
        source: r#"#[doc = "flight-ffi contract|Returns the node's entity uid as an owned string, first minting and storing a process-unique uid when the node has none, so every later read of the same node returns it. A NULL node returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_entity_uid(node: *const FlightNode) -> *mut std::ffi::c_char {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let mut guard = node.node.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let uid = flight_sdk::get_entity_uid::<dyn flight_sdk::Node>(&mut *guard);
    match std::ffi::CString::new(uid) { Ok(value) => value.into_raw(), Err(_) => std::ptr::null_mut() }
}"#,
    },
    EntityNodeSeam {
        census_key: "flight-entity|has_entity_binding",
        symbol: "flight_has_entity_binding",
        source: r#"#[doc = "flight-ffi contract|Reports whether the node has a binding of any native type. A NULL node returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_has_entity_binding(node: *const FlightNode) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let guard = node.node.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    flight_sdk::has_entity_binding(&*guard)
}"#,
    },
    EntityNodeSeam {
        census_key: "flight-entity|has_entity_runtime",
        symbol: "flight_has_entity_runtime",
        source: r#"#[doc = "flight-ffi contract|Returns whether the node's entity runtime exists, which a uid read or write creates. A NULL node returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_has_entity_runtime(node: *const FlightNode) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let guard = node.node.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    return flight_sdk::has_entity_runtime::<dyn flight_sdk::Node>(&*guard);
}"#,
    },
    EntityNodeSeam {
        census_key: "flight-entity|set_entity_uid",
        symbol: "flight_set_entity_uid",
        source: r#"#[doc = "flight-ffi contract|Stores uid as the node's entity uid, creating its entity runtime if needed, and returns true. A NULL node, a NULL uid or a uid that is not valid UTF-8 returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_entity_uid(node: *const FlightNode, uid: *const std::ffi::c_char) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    if uid.is_null() { return false; }
    let Ok(uid) = unsafe { std::ffi::CStr::from_ptr(uid) }.to_str() else { return false; };
    let mut guard = node.node.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    flight_sdk::set_entity_uid::<dyn flight_sdk::Node>(&mut *guard, uid.to_string());
    return true;
}"#,
    },
    EntityNodeSeam {
        census_key: "flight-entity|strip_entity_runtime",
        symbol: "flight_strip_entity_runtime",
        source: r#"#[doc = "flight-ffi contract|Returns the node's base entity value without its runtime slot, which the base Entity type leaves with no fields; the node and its runtime are unchanged. A NULL node returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_entity_without_runtime|flight_sdk::EntityWithoutRuntime"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_strip_entity_runtime(node: *const FlightNode) -> *mut flight_sdk::EntityWithoutRuntime {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let guard = node.node.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    return Box::into_raw(Box::new(flight_sdk::strip_entity_runtime::<dyn flight_sdk::Node>(&*guard)));
}"#,
    },
];
