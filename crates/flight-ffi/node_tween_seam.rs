//! Public tween operations over scalar 2D node properties and owned packed RGB values.

pub const C_HANDLES: &[(&str, &str)] = &[
    ("FfiColorTween", "FlightColorTween"),
    ("FfiNode2DTween", "FlightNode2DTween"),
    ("FfiNode2DTweenList", "FlightNode2DTweenList"),
    ("FfiTweenColor", "FlightTweenColor"),
];

pub const OPERATIONS: &[(&str, &str)] = &[
    ("apply_tween", "flight_apply_node_2d_tween"),
    ("create_color_tween", "flight_create_color_tween"),
    ("create_tween", "flight_create_node_2d_tween"),
    (
        "create_tween_stagger",
        "flight_create_node_2d_tween_stagger",
    ),
    ("get_tweens_of", "flight_get_node_2d_tweens_of"),
    ("has_tweens_of", "flight_has_node_2d_tweens_of"),
    ("pause_tweens", "flight_pause_node_2d_tweens"),
    ("resume_tweens", "flight_resume_node_2d_tweens"),
    ("stop_tweens", "flight_stop_node_2d_tweens"),
];

pub const SUPPORT: &[&str] = &[
    "flight_complete_node_2d_tween",
    "flight_create_tween_color",
    "flight_free_color_tween",
    "flight_free_node_2d_tween",
    "flight_free_node_2d_tween_list",
    "flight_free_tween_color",
    "flight_get_node_2d_tween_list_at",
    "flight_get_node_2d_tween_list_len",
    "flight_get_node_2d_tween_progress",
    "flight_get_tween_color",
    "flight_get_tween_stagger_options_from_origin",
    "flight_pause_node_2d_tween",
    "flight_restart_node_2d_tween",
    "flight_resume_node_2d_tween",
    "flight_seek_node_2d_tween",
    "flight_set_node_2d_tween_progress",
    "flight_set_tween_stagger_options_from",
    "flight_stop_node_2d_tween",
];

pub const SOURCE: &str = r#"
pub type FfiColorTween = flight_sdk::Tween<flight_sdk::ColorComponents>;
pub type FfiNode2DTween = flight_sdk::Tween<dyn flight_sdk::Node2D>;
pub type FfiNode2DTweenList = Vec<FfiNode2DTween>;
pub type FfiTweenColor = flight_sdk::Ref<f32>;

unsafe fn ffi_tween_node_2d(node: *const FlightNode) -> Option<flight_sdk::Node2DRef> {
    unsafe { ffi_node_handle(node) }?.node2d.clone()
}

fn ffi_node_2d_tween_property(key: &str, value: f64) -> Option<flight_sdk::TweenProp<dyn flight_sdk::Node2D>> {
    use flight_sdk::{Node2D, tween_with, tween_with_f32};
    macro_rules! transform {
        ($field:ident, $key:literal) => {
            tween_with::<dyn Node2D>(|node| {
                let runtime = node.node_runtime_mut();
                runtime.local_transform_id = runtime.local_transform_id.wrapping_add(1);
                &mut node.node2d_fields_mut().$field
            }, $key, value)
        };
    }
    Some(match key {
        "alpha" => tween_with_f32::<dyn Node2D>(|node| {
            let runtime = node.node_runtime_mut();
            runtime.appearance_id = runtime.appearance_id.wrapping_add(1);
            &mut node.node2d_fields_mut().alpha
        }, "alpha", value),
        "pivotX" => transform!(pivot_x, "pivotX"),
        "pivotY" => transform!(pivot_y, "pivotY"),
        "rotation" => transform!(rotation, "rotation"),
        "scaleX" => transform!(scale_x, "scaleX"),
        "scaleY" => transform!(scale_y, "scaleY"),
        "skewX" => transform!(skew_x, "skewX"),
        "skewY" => transform!(skew_y, "skewY"),
        "x" => transform!(x, "x"),
        "y" => transform!(y, "y"),
        _ => return None,
    })
}

unsafe fn ffi_node_2d_tween_properties(keys: *const *const std::ffi::c_char, values: *const f64, count: usize) -> Option<Vec<flight_sdk::TweenProp<dyn flight_sdk::Node2D>>> {
    if count == 0 { return Some(Vec::new()); }
    if keys.is_null() || values.is_null() { return None; }
    let keys = unsafe { ffi_slice_from_raw_parts(keys, count) };
    let values = unsafe { ffi_slice_from_raw_parts(values, count) };
    keys.iter().zip(values).map(|(&key, &value)| {
        ffi_node_2d_tween_property(unsafe { ffi_c_str(key) }?, value)
    }).collect()
}

#[doc = "flight-ffi contract|Applies the named scalar 2D node properties immediately. Accepts alpha, pivotX, pivotY, rotation, scaleX, scaleY, skewX, skewY, x and y. An invalid handle, key or nonempty array is refused before any property changes."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_apply_node_2d_tween(manager: *const flight_sdk::TweenManager, target: *const FlightNode, keys: *const *const std::ffi::c_char, values: *const f64, count: usize) -> bool {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return false; };
    let Some(target) = (unsafe { ffi_tween_node_2d(target) }) else { return false; };
    let Some(props) = (unsafe { ffi_node_2d_tween_properties(keys, values, count) }) else { return false; };
    flight_sdk::apply_tween(manager, &target, &props);
    true
}

#[doc = "flight-ffi contract|Creates a tween on a 2D node for the same scalar property keys as flight_apply_node_2d_tween. The manager owns the active registration and the caller owns the returned tween handle. Invalid input returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_2d_tween|FfiNode2DTween"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_node_2d_tween(manager: *const flight_sdk::TweenManager, target: *const FlightNode, duration: f64, keys: *const *const std::ffi::c_char, values: *const f64, count: usize, options: *const flight_sdk::TweenOptions) -> *mut FfiNode2DTween {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(target) = (unsafe { ffi_tween_node_2d(target) }) else { return std::ptr::null_mut(); };
    let Some(props) = (unsafe { ffi_node_2d_tween_properties(keys, values, count) }) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::create_tween(manager, &target, duration, &props, unsafe { options.as_ref() })))
}

#[doc = "flight-ffi contract|Creates staggered tweens after checking that all targets are 2D nodes and all keys are supported. Returns a caller-owned list of handles, or NULL for invalid input."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_2d_tween_list|FfiNode2DTweenList"]
#[doc = "flight-ffi nullable|stagger"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_node_2d_tween_stagger(manager: *const flight_sdk::TweenManager, targets: *const FlightNodeArray, duration: f64, keys: *const *const std::ffi::c_char, values: *const f64, count: usize, stagger: *const flight_sdk::TweenStaggerOptions, options: *const flight_sdk::TweenOptions) -> *mut FfiNode2DTweenList {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(targets) = (unsafe { targets.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(targets) = targets.values.iter().map(flight_sdk::as_node2d_ref).collect::<Option<Vec<_>>>() else { return std::ptr::null_mut(); };
    let Some(props) = (unsafe { ffi_node_2d_tween_properties(keys, values, count) }) else { return std::ptr::null_mut(); };
    let tweens = flight_sdk::create_tween_stagger(manager, &targets, duration, &props, unsafe { stagger.as_ref() }, unsafe { options.as_ref() });
    Box::into_raw(Box::new(tweens))
}

#[doc = "flight-ffi contract|Completes one 2D node tween now: its properties take their end values (start values when reversed), the node's local transform is invalidated, and on_complete fires once. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_complete_node_2d_tween(tween: *const FfiNode2DTween) {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return; };
    flight_sdk::complete_tween(tween);
}

#[doc = "flight-ffi contract|Pauses one 2D node tween; later manager updates leave it and its node unchanged. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pause_node_2d_tween(tween: *const FfiNode2DTween) {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return; };
    flight_sdk::pause_tween(tween);
}

#[doc = "flight-ffi contract|Resumes one paused 2D node tween. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_resume_node_2d_tween(tween: *const FfiNode2DTween) {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return; };
    flight_sdk::resume_tween(tween);
}

#[doc = "flight-ffi contract|Returns one 2D node tween's progress through its duration, from 0 to 1; it stays 0 while the tween waits out its delay. NULL returns 0."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_2d_tween_progress(tween: *const FfiNode2DTween) -> f32 {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return 0.0; };
    flight_sdk::get_tween_progress(tween)
}

#[doc = "flight-ffi contract|Rewinds one 2D node tween without writing the node: the next manager update re-reads the node's current values as the start. include_delay waits out the delay again first. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_restart_node_2d_tween(tween: *const FfiNode2DTween, include_delay: bool) {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return; };
    flight_sdk::restart_tween(tween, include_delay);
}

#[doc = "flight-ffi contract|Moves one 2D node tween to time_seconds of its delay plus duration (clamped) and writes the eased values for that time to the node, invalidating its local transform. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_seek_node_2d_tween(tween: *const FfiNode2DTween, time_seconds: f64) {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return; };
    flight_sdk::seek_tween(tween, time_seconds);
}

#[doc = "flight-ffi contract|Moves one 2D node tween to progress (0 to 1, clamped) of its duration after its delay and writes the eased values to the node. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node_2d_tween_progress(tween: *const FfiNode2DTween, progress: f32) {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return; };
    flight_sdk::set_tween_progress(tween, progress);
}

#[doc = "flight-ffi contract|Stops one 2D node tween: it is marked complete, so later updates no longer move its node. With options.complete it first writes its end values and fires on_complete unless options.send_event is false. NULL tween is ignored; options may be NULL."]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_stop_node_2d_tween(tween: *const FfiNode2DTween, options: *const flight_sdk::StopTweenOptions) {
    let Some(tween) = (unsafe { tween.as_ref() }) else { return; };
    flight_sdk::stop_tween(tween, unsafe { options.as_ref() });
}

#[doc = "flight-ffi contract|Returns an owned snapshot of the manager's tween handles for a valid 2D node. An invalid input returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_2d_tween_list|FfiNode2DTweenList"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_2d_tweens_of(manager: *const flight_sdk::TweenManager, target: *const FlightNode) -> *mut FfiNode2DTweenList {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(target) = (unsafe { ffi_tween_node_2d(target) }) else { return std::ptr::null_mut(); };
    let mut tweens = Vec::new();
    flight_sdk::get_tweens_of(&mut tweens, manager, &target);
    Box::into_raw(Box::new(tweens))
}

#[doc = "flight-ffi contract|Reports whether the manager holds any tweens for the 2D node. Invalid inputs return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_has_node_2d_tweens_of(manager: *const flight_sdk::TweenManager, target: *const FlightNode) -> bool {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return false; };
    let Some(target) = (unsafe { ffi_tween_node_2d(target) }) else { return false; };
    flight_sdk::has_tweens_of(manager, &target)
}

#[doc = "flight-ffi contract|Pauses the manager's tweens for the 2D node. Invalid inputs do nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pause_node_2d_tweens(manager: *const flight_sdk::TweenManager, target: *const FlightNode) {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_tween_node_2d(target) }) else { return; };
    flight_sdk::pause_tweens(manager, &target);
}

#[doc = "flight-ffi contract|Resumes the manager's tweens for the 2D node. Invalid inputs do nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_resume_node_2d_tweens(manager: *const flight_sdk::TweenManager, target: *const FlightNode) {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_tween_node_2d(target) }) else { return; };
    flight_sdk::resume_tweens(manager, &target);
}

#[doc = "flight-ffi contract|Stops the manager's tweens for the 2D node. A NULL key list with count zero stops all. A non-NULL list stops tweens with a matching scalar property. Invalid inputs do nothing."]
#[doc = "flight-ffi nullable|keys"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_stop_node_2d_tweens(manager: *const flight_sdk::TweenManager, target: *const FlightNode, keys: *const *const std::ffi::c_char, count: usize, options: *const flight_sdk::StopTweenOptions) {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_tween_node_2d(target) }) else { return; };
    let props = if keys.is_null() {
        if count != 0 { return; }
        None
    } else {
        let keys = unsafe { ffi_slice_from_raw_parts(keys, count) };
        let Some(props) = keys.iter().map(|&key| {
            ffi_node_2d_tween_property(unsafe { ffi_c_str(key) }?, 0.0)
        }).collect::<Option<Vec<_>>>() else { return; };
        Some(props)
    };
    flight_sdk::stop_tweens(manager, &target, props.as_deref(), unsafe { options.as_ref() });
}

#[doc = "flight-ffi contract|Reports the number of handles in the list. NULL returns zero."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_2d_tween_list_len(list: *const FfiNode2DTweenList) -> usize {
    unsafe { list.as_ref() }.map_or(0, Vec::len)
}

#[doc = "flight-ffi contract|Returns an owned handle to the same tween. NULL and out-of-range indices return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_2d_tween|FfiNode2DTween"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_2d_tween_list_at(list: *const FfiNode2DTweenList, index: usize) -> *mut FfiNode2DTween {
    let Some(tween) = (unsafe { list.as_ref() }).and_then(|list| list.get(index)) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(tween.clone()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_node_2d_tween(tween: *mut FfiNode2DTween) {
    if !tween.is_null() { drop(unsafe { Box::from_raw(tween) }); }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_node_2d_tween_list(list: *mut FfiNode2DTweenList) {
    if !list.is_null() { drop(unsafe { Box::from_raw(list) }); }
}

#[doc = "flight-ffi contract|Creates an owned packed RGB tween target. Values beyond 24 bits return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_tween_color|FfiTweenColor"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_tween_color(rgb: u32) -> *mut FfiTweenColor {
    if rgb > 0xff_ffff { return std::ptr::null_mut(); }
    let color = std::sync::Arc::new(std::sync::RwLock::new(rgb as f32));
    Box::into_raw(Box::new(color))
}

#[doc = "flight-ffi contract|Reads the current packed RGB color. NULL returns zero."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_tween_color(color: *const FfiTweenColor) -> u32 {
    (unsafe { color.as_ref() }).map_or(0, |color| *color.read().unwrap() as u32)
}

#[doc = "flight-ffi contract|Creates a managed color tween to the packed RGB value. The caller owns its handle, and the active tween retains its color target. Invalid inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_color_tween|FfiColorTween"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_color_tween(manager: *const flight_sdk::TweenManager, color: *const FfiTweenColor, duration: f64, rgb: u32, options: *const flight_sdk::TweenOptions) -> *mut FfiColorTween {
    let Some(manager) = (unsafe { manager.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(color) = (unsafe { color.as_ref() }) else { return std::ptr::null_mut(); };
    if rgb > 0xff_ffff { return std::ptr::null_mut(); }
    let tween = flight_sdk::create_color_tween(manager, color, |color| color, "color", duration, rgb, unsafe { options.as_ref() });
    Box::into_raw(Box::new(tween))
}

#[doc = "flight-ffi contract|Sets where the stagger starts, using the kinds flight_get_tween_stagger_options_from_kind reports: 0 Start, 1 End, 2 Center, or 3 Index, which staggers outward from target index origin. A NULL handle or an unknown kind returns false and changes nothing; origin is read only for Index."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_tween_stagger_options_from(options: *mut flight_sdk::TweenStaggerOptions, kind: i64, origin: f64) -> bool {
    let Some(options) = (unsafe { options.as_mut() }) else { return false; };
    options.from = Some(match kind {
        0 => flight_sdk::StaggerFrom::Start,
        1 => flight_sdk::StaggerFrom::End,
        2 => flight_sdk::StaggerFrom::Center,
        3 => flight_sdk::StaggerFrom::Index(origin),
        _ => return false,
    });
    true
}

#[doc = "flight-ffi contract|Writes the Index stagger's origin to out and returns true when the options stagger from an index; otherwise, or for NULL, returns false and writes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_tween_stagger_options_from_origin(options: *const flight_sdk::TweenStaggerOptions, out: *mut f64) -> bool {
    let Some(options) = (unsafe { options.as_ref() }) else { return false; };
    let Some(flight_sdk::StaggerFrom::Index(origin)) = &options.from else { return false; };
    if !out.is_null() { unsafe { *out = *origin; } }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_tween_color(color: *mut FfiTweenColor) {
    if !color.is_null() { drop(unsafe { Box::from_raw(color) }); }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_color_tween(tween: *mut FfiColorTween) {
    if !tween.is_null() { drop(unsafe { Box::from_raw(tween) }); }
}
"#;
