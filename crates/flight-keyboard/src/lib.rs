//! flight-compiler: target-native

mod host_explain;
mod keyboard;
mod types;

pub mod contract;

// Public lane: the thirteen functions the pinned TS `index.ts` names, plus their types, exact
// source constants, and the D9e string tables. `initialize_soft_keyboard` stays in `contract`.
pub use contract::HostSoftKeyboardAccessoryBarCapability;
pub use contract::HostSoftKeyboardCapabilities;
pub use contract::HostSoftKeyboardChangeCapability;
pub use contract::HostSoftKeyboardInfoCapability;
pub use contract::HostSoftKeyboardResizeModeWriteCapability;
pub use contract::HostSoftKeyboardScrollAssistCapability;
pub use contract::HostSoftKeyboardStyleCapability;
pub use contract::HostSoftKeyboardVisibilityCapability;
pub use contract::SOFT_KEYBOARD_ATTACH_ACQUISITION_FAILED_KIND;
pub use contract::SOFT_KEYBOARD_ATTACH_OK_KIND;
pub use contract::SOFT_KEYBOARD_RESIZE_BODY_KIND;
pub use contract::SOFT_KEYBOARD_RESIZE_NONE_KIND;
pub use contract::SOFT_KEYBOARD_SETTER_OK_KIND;
pub use contract::SOFT_KEYBOARD_SETTER_OPERATION_FAILED_KIND;
pub use contract::SOFT_KEYBOARD_SETTER_OPERATION_UNAVAILABLE_KIND;
pub use contract::SOFT_KEYBOARD_STYLE_DARK_KIND;
pub use contract::SOFT_KEYBOARD_STYLE_DEFAULT_KIND;
pub use contract::SOFT_KEYBOARD_VISIBILITY_OK_KIND;
pub use contract::SOFT_KEYBOARD_VISIBILITY_OPERATION_FAILED_KIND;
pub use contract::SoftKeyboard;
pub use contract::SoftKeyboardAttachOperationResult;
pub use contract::SoftKeyboardAttachResult;
pub use contract::SoftKeyboardChangeListener;
pub use contract::SoftKeyboardChangeSubscription;
pub use contract::SoftKeyboardChangeSubscriptionFuture;
pub use contract::SoftKeyboardInfo;
pub use contract::SoftKeyboardResizeMode;
pub use contract::SoftKeyboardSetterFuture;
pub use contract::SoftKeyboardSetterOperationResult;
pub use contract::SoftKeyboardSetterResult;
pub use contract::SoftKeyboardStyleKind;
pub use contract::SoftKeyboardUnsubscribe;
pub use contract::SoftKeyboardVisibilityFuture;
pub use contract::SoftKeyboardVisibilityOperationResult;
pub use contract::SoftKeyboardVisibilityResult;
pub use contract::attach_soft_keyboard;
pub use contract::create_soft_keyboard;
pub use contract::create_soft_keyboard_info;
pub use contract::detach_soft_keyboard;
pub use contract::dispose_soft_keyboard;
pub use contract::get_soft_keyboard_attach_result_string;
pub use contract::get_soft_keyboard_height;
pub use contract::get_soft_keyboard_info;
pub use contract::get_soft_keyboard_setter_result_string;
pub use contract::get_soft_keyboard_visibility_result_string;
pub use contract::hide_soft_keyboard;
pub use contract::is_soft_keyboard_visible;
pub use contract::parse_soft_keyboard_attach_result;
pub use contract::parse_soft_keyboard_setter_result;
pub use contract::parse_soft_keyboard_visibility_result;
pub use contract::set_soft_keyboard_accessory_bar_visible;
pub use contract::set_soft_keyboard_resize_mode;
pub use contract::set_soft_keyboard_scroll_assist_enabled;
pub use contract::set_soft_keyboard_style;
pub use contract::show_soft_keyboard;
