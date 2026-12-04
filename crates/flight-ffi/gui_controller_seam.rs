//! The public GUI operations instantiated with a runtime that carries no application fields.

pub const C_HANDLES: &[(&str, &str)] = &[
    ("FfiGuiController", "FlightGuiController"),
    ("FfiGuiControllerRuntime", "FlightGuiControllerRuntime"),
];

pub const OPERATIONS: &[&str] = &[
    "configure_gui_hit_area",
    "create_gui_controller",
    "dispose_gui_controller",
    "set_gui_position",
    "set_gui_scale",
    "set_gui_visible",
    "set_gui_visual_property",
];

pub const SUPPORT: &[&str] = &[
    "create_gui_controller_runtime",
    "free_gui_controller",
    "free_gui_controller_runtime",
];

pub const SOURCE: &str = r#"
pub type FfiGuiController = flight_sdk::GuiController<()>;
pub type FfiGuiControllerRuntime = flight_sdk::Ref<flight_sdk::GuiControllerRuntime<()>>;

#[doc = "flight-ffi contract|Creates a GUI runtime with no application fields and no custom transition."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gui_controller_runtime|FfiGuiControllerRuntime"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_gui_controller_runtime() -> *mut FfiGuiControllerRuntime {
    Box::into_raw(Box::new(flight_sdk::gui::contract::create_gui_controller_runtime((), None)))
}

#[doc = "flight-ffi contract|Releases the caller's GUI runtime handle. Controllers sharing it keep their own reference."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gui_controller_runtime(runtime: *mut FfiGuiControllerRuntime) {
    if !runtime.is_null() {
        drop(unsafe { Box::from_raw(runtime) });
    }
}

#[doc = "flight-ffi contract|Creates a controller sharing the supplied runtime. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gui_controller|FfiGuiController"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gui_controller(runtime: *const FfiGuiControllerRuntime) -> *mut FfiGuiController {
    let Some(runtime) = (unsafe { runtime.as_ref() }) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::create_gui_controller(runtime.clone())))
}

#[doc = "flight-ffi contract|Releases the controller handle. Dispose the controller to run its cleanups."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gui_controller(controller: *mut FfiGuiController) {
    if !controller.is_null() {
        drop(unsafe { Box::from_raw(controller) });
    }
}

#[doc = "flight-ffi contract|Runs controller cleanups once and calls the optional clear callback synchronously. NULL controller does nothing."]
#[doc = "flight-ffi nullable|clear_fn"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_dispose_gui_controller(controller: *const FfiGuiController, clear_fn: Option<extern "C" fn(*mut std::ffi::c_void)>, clear_ctx: *mut std::ffi::c_void) {
    let Some(controller) = (unsafe { controller.as_ref() }) else { return; };
    flight_sdk::dispose_gui_controller(controller, &|| {
        if let Some(clear) = clear_fn {
            clear(clear_ctx);
        }
    });
}

unsafe fn ffi_gui_node_2d(node: *const FlightNode) -> Option<flight_sdk::Node2DRef> {
    unsafe { ffi_node_handle(node) }?.node2d.clone()
}

#[doc = "flight-ffi contract|Uses one 2D node as another's hit area until controller disposal. NULL or wrong-kind inputs do nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_configure_gui_hit_area(runtime: *const FfiGuiControllerRuntime, target: *const FlightNode, hit_area: *const FlightNode) {
    let Some(runtime) = (unsafe { runtime.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_gui_node_2d(target) }) else { return; };
    let Some(hit_area) = (unsafe { ffi_gui_node_2d(hit_area) }) else { return; };
    flight_sdk::configure_gui_hit_area(runtime, &target, &hit_area);
}

fn ffi_gui_orientation(orientation: u32) -> Option<flight_sdk::GuiOrientation> {
    use flight_sdk::GuiOrientation::{Horizontal, Vertical};
    ffi_enum_from_u32!(orientation, [Horizontal, Vertical])
}

#[doc = "flight-ffi contract|Sets a 2D node's position on the selected GUI axis. Invalid handles or orientation do nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gui_position(runtime: *const FfiGuiControllerRuntime, target: *const FlightNode, orientation: u32, value: f64) {
    let Some(runtime) = (unsafe { runtime.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_gui_node_2d(target) }) else { return; };
    let Some(orientation) = ffi_gui_orientation(orientation) else { return; };
    flight_sdk::set_gui_position(runtime, Some(&target), orientation, value);
}

#[doc = "flight-ffi contract|Sets a 2D node's scale on the selected GUI axis. Invalid handles or orientation do nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gui_scale(runtime: *const FfiGuiControllerRuntime, target: *const FlightNode, orientation: u32, value: f64) {
    let Some(runtime) = (unsafe { runtime.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_gui_node_2d(target) }) else { return; };
    let Some(orientation) = ffi_gui_orientation(orientation) else { return; };
    flight_sdk::set_gui_scale(runtime, Some(&target), orientation, value);
}

#[doc = "flight-ffi contract|Sets a 2D node's visibility through the GUI runtime. Invalid handles do nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gui_visible(runtime: *const FfiGuiControllerRuntime, target: *const FlightNode, visible: bool) {
    let Some(runtime) = (unsafe { runtime.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_gui_node_2d(target) }) else { return; };
    flight_sdk::set_gui_visible(runtime, Some(&target), visible);
}

#[doc = "flight-ffi contract|Sets a 2D node's GUI visual property. Visible reads the boolean argument, and the numeric properties read the number argument. Invalid handles or property do nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gui_visual_property(runtime: *const FfiGuiControllerRuntime, target: *const FlightNode, property: u32, number: f64, visible: bool) {
    use flight_sdk::GuiTransitionProperty::{Alpha, ScaleX, ScaleY, Visible, X, Y};
    let Some(runtime) = (unsafe { runtime.as_ref() }) else { return; };
    let Some(target) = (unsafe { ffi_gui_node_2d(target) }) else { return; };
    let Some(property) = ffi_enum_from_u32!(property, [Alpha, ScaleX, ScaleY, Visible, X, Y]) else { return; };
    let value = match property {
        Visible => flight_sdk::GuiTransitionValue::Boolean(visible),
        _ => flight_sdk::GuiTransitionValue::Number(number),
    };
    flight_sdk::set_gui_visual_property(runtime, Some(&target), property, value);
}
"#;
