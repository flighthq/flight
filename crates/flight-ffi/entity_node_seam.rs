//! The one dyn `Entity` seam C reaches: the entity runtime functions over a `FlightNode`.
//!
//! Every node is an entity (`Node: Entity`), so `&dyn Node` is a `&dyn Entity`, and the four
//! runtime functions whose bound is `T: Entity + ?Sized` take it directly. Each wrapper reads or
//! writes the node itself, through its lock, never the handle, so every handle to the same node
//! sees the same uid and runtime. Entities that are not nodes have no handle here; their rows stay
//! in the census.

/// One seam wrapper: the `crate-dir|function` census key, the C symbol and its source.
pub struct EntityNodeSeam {
    pub census_key: &'static str,
    pub symbol: &'static str,
    pub source: &'static str,
}

/// The owned return of `strip_entity_runtime`, released by its generated free.
pub const STRIPPED_ENTITY: &str = "flight_sdk::EntityWithoutRuntime";

pub const ENTITY_NODE_SEAMS: &[EntityNodeSeam] = &[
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
