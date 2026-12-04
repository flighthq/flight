//! `clone_skeleton3d_joint_hierarchy` takes its joint cloner as a C callback. The SDK calls the
//! cloner once per joint, in order, and then reparents the clones; a C callback can return a node
//! that is not 3D or no node at all, which the SDK closure could not refuse. So the wrapper asks C
//! for every clone first, keeps each returned node, and only calls the SDK, whose closure replays
//! those nodes by index, once every joint has a distinct 3D clone. A return that repeats an earlier
//! one or hands back the borrowed source is refused before the wrapper would own it twice, and a
//! joint list that changes during the callbacks refuses the clone instead of reading past the
//! collected clones. A refusal frees what C returned and leaves the skeleton untouched.

/// The generated wrapper this module replaces, exactly as the generic lowering emits it.
pub const GENERATED: &str = "pub unsafe extern \"C\" fn flight_clone_skeleton3d_joint_hierarchy(skeleton: *const flight_sdk::Skeleton3D, clone_joint: *const flight_sdk::Skeleton3DJointCloner) -> *mut flight_sdk::Skeleton3D {\n    if skeleton.is_null() { return std::ptr::null_mut(); }\n    if clone_joint.is_null() { return std::ptr::null_mut(); }\n    return Box::into_raw(Box::new(flight_sdk::clone_skeleton3d_joint_hierarchy(unsafe { &*skeleton }, unsafe { (*clone_joint).clone() })));\n}";

/// The doc line the generic lowering puts on the erased cloner parameter.
pub const GENERATED_PARAM_DOC: &str =
    "#[doc = \"ffi-param clone_joint: cloned; caller retains its handle\"]\n";

pub const REPLACEMENT: &str = r#"#[doc = "flight-ffi contract|Clones the skeleton's joint hierarchy with clone_fn: it is called once per joint, in joint order, with a borrowed handle to the source joint (valid only during the call) and the joint index, and must return a distinct, newly owned 3D FlightNode, never the source handle and never one it returned before; the wrapper takes ownership of each return. If clone_fn is NULL, the skeleton is NULL, any return is NULL, not 3D, the source handle or a repeat, or the joints change while cloning, the wrapper frees what clone_fn returned and returns NULL without cloning. clone_fn must not free or mutate the skeleton during the call."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clone_skeleton3d_joint_hierarchy(skeleton: *const flight_sdk::Skeleton3D, clone_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const FlightNode, usize) -> *mut FlightNode>, clone_ctx: *mut std::ffi::c_void) -> *mut flight_sdk::Skeleton3D {
    if skeleton.is_null() { return std::ptr::null_mut(); }
    let Some(clone_fn) = clone_fn else { return std::ptr::null_mut(); };
    let skeleton = unsafe { &*skeleton };
    let sources: Vec<flight_sdk::Node3DRef> = skeleton.joints.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    // Every returned box stays alive until the clone finishes, so two returns can only share an
    // address when C returned the same node twice.
    let mut returned_nodes: Vec<Box<FlightNode>> = Vec::with_capacity(sources.len());
    let mut clones: Vec<flight_sdk::Node3DRef> = Vec::with_capacity(sources.len());
    for (index, source) in sources.iter().enumerate() {
        let borrowed = ffi_node_from_node3d_ref(source.clone());
        let returned = clone_fn(clone_ctx, &borrowed, index);
        if returned.is_null()
            || std::ptr::eq(returned, &borrowed)
            || returned_nodes.iter().any(|node| std::ptr::eq(&**node, returned))
        {
            return std::ptr::null_mut();
        }
        let returned = unsafe { Box::from_raw(returned) };
        let Some(clone) = returned.node3d.clone().or_else(|| flight_sdk::as_node3d_ref(&returned.node)) else { return std::ptr::null_mut(); };
        clones.push(clone);
        returned_nodes.push(returned);
    }
    let count = clones.len();
    let cloner: flight_sdk::Skeleton3DJointCloner = std::sync::Arc::new(move |_source: &flight_sdk::Node3DRef, index: usize| {
        return clones.get(index).cloned().expect("the joints changed while cloning");
    });
    let cloned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::clone_skeleton3d_joint_hierarchy(skeleton, cloner)));
    return match cloned {
        Ok(cloned) if cloned.joints.read().unwrap_or_else(std::sync::PoisonError::into_inner).len() == count => Box::into_raw(Box::new(cloned)),
        _ => std::ptr::null_mut(),
    };
}"#;
