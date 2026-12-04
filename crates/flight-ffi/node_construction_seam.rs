//! Concrete default-runtime calls to the SDK's open node constructors.

pub const OPERATIONS: &[(&str, &str)] = &[
    ("flight-node", "create_node"),
    ("flight-scene2d", "create_node2d"),
    ("flight-scene3d", "create_node3d"),
];

pub const SOURCE: &str = r#"
unsafe fn ffi_node_construction_kind(kind: *const std::ffi::c_char, default: &str) -> Option<String> {
    if kind.is_null() {
        return Some(default.to_string());
    }
    (unsafe { ffi_c_str(kind) }).map(str::to_string)
}

#[doc = "flight-ffi contract|Creates an owned generic node for the supplied custom kind. NULL selects the built-in Node kind; invalid UTF-8 returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node|FlightNode"]
#[doc = "flight-ffi nullable|kind"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_node(kind: *const std::ffi::c_char) -> *mut FlightNode {
    let Some(kind) = (unsafe { ffi_node_construction_kind(kind, flight_sdk::NODE_KIND) }) else { return std::ptr::null_mut(); };
    let value = flight_sdk::node::contract::create_node::<flight_sdk::NodeFields>(kind);
    let node = flight_sdk::publish_node(value);
    Box::into_raw(Box::new(ffi_node_from_concrete(node)))
}

#[doc = "flight-ffi contract|Creates an owned 2D display object with the supplied custom kind and default 2D runtime. NULL selects DisplayObject; invalid UTF-8 returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node|FlightNode"]
#[doc = "flight-ffi nullable|kind"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_node2d(kind: *const std::ffi::c_char) -> *mut FlightNode {
    let Some(kind) = (unsafe { ffi_node_construction_kind(kind, flight_sdk::scene2d::contract::DISPLAY_OBJECT_KIND) }) else { return std::ptr::null_mut(); };
    let value = flight_sdk::scene2d::contract::create_node2d::<flight_sdk::DisplayObject>(kind, None);
    let node = flight_sdk::scene2d::contract::publish_node2d(value);
    Box::into_raw(Box::new(ffi_node_from_concrete_2d(node)))
}

#[doc = "flight-ffi contract|Creates an owned 3D node with the supplied custom kind and default 3D runtime. NULL selects Node3D; invalid UTF-8 returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node|FlightNode"]
#[doc = "flight-ffi nullable|kind"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_node3d(kind: *const std::ffi::c_char) -> *mut FlightNode {
    let Some(kind) = (unsafe { ffi_node_construction_kind(kind, flight_sdk::scene3d::contract::NODE3D_KIND) }) else { return std::ptr::null_mut(); };
    let value = flight_sdk::scene3d::contract::create_node3d::<flight_sdk::scene3d::contract::Node3DFields>(Some(kind));
    let node = flight_sdk::scene3d::contract::publish_node3d(value);
    Box::into_raw(Box::new(ffi_node_from_concrete_3d(node)))
}
"#;
