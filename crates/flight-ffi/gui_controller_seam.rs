//! The public GUI operations instantiated with a runtime that carries no application fields.

pub const C_HANDLES: &[(&str, &str)] = &[
    ("FfiGuiController", "FlightGuiController"),
    ("FfiGuiControllerRuntime", "FlightGuiControllerRuntime"),
    ("FfiGuiUnitSignal", "FlightGuiUnitSignal"),
];

pub const OPERATIONS: &[&str] = &[
    "configure_gui_hit_area",
    "connect_gui_signal",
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
    "free_gui_unit_signal",
    "get_button_controller_click_signal",
];

pub const INTERACTION_CONNECTIONS: &[(&str, &str, &[&str])] = &[
    ("focus", "Focus", &["OnFocusIn", "OnFocusOut"]),
    ("keyboard", "Keyboard", &["OnKeyDown", "OnKeyUp"]),
    (
        "pointer",
        "Pointer",
        crate::INTERACTION_POINTER_SIGNAL_NAMES,
    ),
];

pub fn generate_interaction_connection(
    symbol: &str,
    kind: &str,
    payload: &str,
    names: &[&str],
) -> String {
    let names = names
        .iter()
        .map(|name| format!("flight_sdk::InteractionSignalName::{name}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        r#"#[doc = "flight-ffi contract|Connects the selected {kind} signal through this GUI controller. The event is borrowed during the callback. Invalid inputs or a disposed runtime return false without retaining the callback context. Returning true transfers the context. The release runs once after disconnection and any in-flight callback, or immediately if disposal won the race."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {symbol}(runtime: *const FfiGuiControllerRuntime, target: *const FlightNode, name: u32, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const flight_sdk::{payload}EventData)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {{
    let Some(runtime) = (unsafe {{ runtime.as_ref() }}) else {{ return false; }};
    let Some(target) = (unsafe {{ ffi_gui_node_2d(target) }}) else {{ return false; }};
    let Some(name) = ffi_enum_from_u32!(name, [{names}]) else {{ return false; }};
    let Some(callback) = callback_fn else {{ return false; }};
    if runtime.read().unwrap().disposed {{ return false; }}
    let slot = flight_sdk::Gui{payload}Slot {{
        callback: ffi_signal_slot(callback_ctx, release_fn, move |context, event: &flight_sdk::{payload}EventData| callback(context, event)),
    }};
    flight_sdk::connect_gui_interaction(runtime, &target, name, flight_sdk::GuiInteractionSlot::{payload}(slot));
    true
}}
"#
    )
}

pub const SOURCE: &str = r#"
pub type FfiGuiController = flight_sdk::GuiController<()>;
pub type FfiGuiControllerRuntime = flight_sdk::Ref<flight_sdk::GuiControllerRuntime<()>>;
pub type FfiGuiUnitSignal = flight_sdk::Ref<flight_sdk::Signal<()>>;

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

#[doc = "flight-ffi contract|Returns a shared handle to the button's click signal. The signal handle may outlive the input. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gui_unit_signal|FfiGuiUnitSignal"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_button_controller_click_signal(signals: *const flight_sdk::Ref<flight_sdk::ButtonControllerSignals>) -> *mut FfiGuiUnitSignal {
    let Some(signals) = (unsafe { signals.as_ref() }) else { return std::ptr::null_mut(); };
    let click = signals.read().unwrap().on_click.clone();
    Box::into_raw(Box::new(click))
}

#[doc = "flight-ffi contract|Releases the caller's handle to a GUI unit signal."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gui_unit_signal(signal: *mut FfiGuiUnitSignal) {
    if !signal.is_null() {
        drop(unsafe { Box::from_raw(signal) });
    }
}

#[doc = "flight-ffi contract|Connects a GUI unit signal until controller disposal. Invalid inputs or a disposed runtime return false and leave the context with the caller. Returning true transfers the context. The release runs once after disconnection and any in-flight callback, or immediately if disposal won the race."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_connect_gui_signal(runtime: *const FfiGuiControllerRuntime, signal: *const FfiGuiUnitSignal, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {
    let Some(runtime) = (unsafe { runtime.as_ref() }) else { return false; };
    let Some(signal) = (unsafe { signal.as_ref() }) else { return false; };
    let Some(callback) = callback_fn else { return false; };
    if runtime.read().unwrap().disposed { return false; }
    let slot = ffi_signal_slot(callback_ctx, release_fn, move |context, _: &()| callback(context));
    flight_sdk::connect_gui_signal(runtime, signal, slot);
    true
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
    use flight_sdk::scene_document::NodeInteractiveStateProperty::{Alpha, ScaleX, ScaleY, Visible, X, Y};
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
