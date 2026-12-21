//! flight-compiler: rust-only

use std::collections::HashMap;
use std::sync::Arc;

use flight_entity::Ref;
use flight_geometry::Rectangle;
use flight_input::PointerType;
use flight_node::NodeRef;
use flight_path::Path;
use flight_signals::{Signal, SlotId};

pub use flight_scene_document::NodeInteractiveStateBindingRuntime;
pub use flight_scene_document::NodeInteractiveStateExplanation;
pub use flight_scene_document::NodeInteractiveStateExtensionRuntime;
pub use flight_scene_document::NodeInteractiveStateFlags;
pub use flight_scene_document::NodeInteractiveStateProperty;
pub use flight_scene_document::NodeInteractiveStateRefusalReason;
pub use flight_scene_document::NodeInteractiveStateTransition;
pub use flight_scene_document::NodeInteractiveStateTransitionRequest;
pub use flight_scene_document::NodeInteractiveStateTransitionValue;

/// Named refusal reasons shared with the scene document binding runtime.
pub const NODE_INTERACTIVE_STATE_REFUSAL_REASON: &[(&str, NodeInteractiveStateRefusalReason)] = &[
    (
        "ExtensionCreationFailed",
        NodeInteractiveStateRefusalReason::ExtensionCreationFailed,
    ),
    (
        "ExtensionKindUnregistered",
        NodeInteractiveStateRefusalReason::ExtensionKindUnregistered,
    ),
    (
        "ExtensionTargetUnsupported",
        NodeInteractiveStateRefusalReason::ExtensionTargetUnsupported,
    ),
    (
        "PropertyTargetUnsupported",
        NodeInteractiveStateRefusalReason::PropertyTargetUnsupported,
    ),
    (
        "TransitionCreationFailed",
        NodeInteractiveStateRefusalReason::TransitionCreationFailed,
    ),
    (
        "TransitionKindUnregistered",
        NodeInteractiveStateRefusalReason::TransitionKindUnregistered,
    ),
];

// ── Cursor ──

pub type Cursor = String;

// ── CursorBackend ──

pub trait CursorBackend: Send + Sync {
    fn set_cursor(&self, cursor: Option<&str>);
}

// ── PointerEventData ──

pub struct PointerEventData {
    pub alt_key: bool,
    pub button: i32,
    pub buttons: i32,
    pub ctrl_key: bool,
    pub current_target: Option<NodeRef>,
    pub delta_x: f64,
    pub delta_y: f64,
    pub local_x: f64,
    pub local_y: f64,
    pub meta_key: bool,
    pub pointer_id: i32,
    pub pointer_type: PointerType,
    pub shift_key: bool,
    pub target: Option<NodeRef>,
    pub world_x: f64,
    pub world_y: f64,
    pub x: f64,
    pub y: f64,
}

// ── KeyboardEventData ──

pub struct KeyboardEventData {
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub key: String,
    pub key_code: i32,
    pub meta_key: bool,
    pub shift_key: bool,
}

// ── FocusEventData ──

pub struct FocusEventData {
    pub current_target: Option<NodeRef>,
    pub related_target: Option<NodeRef>,
    pub target: Option<NodeRef>,
}

// ── HitArea ──

// A clone shares the `Path` or `Node` handle an arm holds, as the TypeScript value does.
#[derive(Clone)]
pub enum HitArea {
    Bounds,
    Rect(Rectangle),
    Path(Ref<Path>),
    Node(NodeRef),
}

// ── NodeInteractionState ──

pub struct NodeInteractionState {
    pub children_hit_test_enabled: bool,
    pub cursor: Option<Cursor>,
    pub focusable: bool,
    pub hit_area: Option<HitArea>,
    pub hit_test_enabled: bool,
    pub pointer_double_click_enabled: bool,
    pub tab_index: i32,
}

// ── HitTestResult ──

pub struct HitTestResult {
    pub local_x: f64,
    pub local_y: f64,
    pub node: Option<NodeRef>,
    pub sub_index: i32,
}

// ── InteractionHitEligibility ──

pub struct InteractionHitEligibility {
    pub eligible: bool,
    pub has_eligible_in_subtree: bool,
}

// ── HitTestFunction / HitTestPreciseFunction ──

pub type HitTestFunction = Arc<dyn Fn(&NodeRef, f64, f64) -> bool + Send + Sync>;
pub type HitTestPreciseFunction = Arc<dyn Fn(&NodeRef, f64, f64) -> i32 + Send + Sync>;

// ── InteractionSignals ──

pub struct InteractionSignals {
    pub on_click: Signal<PointerEventData>,
    pub on_context_menu: Signal<PointerEventData>,
    pub on_double_click: Signal<PointerEventData>,
    pub on_focus_in: Signal<FocusEventData>,
    pub on_focus_out: Signal<FocusEventData>,
    pub on_key_down: Signal<KeyboardEventData>,
    pub on_key_up: Signal<KeyboardEventData>,
    pub on_pointer_cancel: Signal<PointerEventData>,
    pub on_pointer_double_click: Signal<PointerEventData>,
    pub on_pointer_down: Signal<PointerEventData>,
    pub on_pointer_move: Signal<PointerEventData>,
    pub on_pointer_out: Signal<PointerEventData>,
    pub on_pointer_over: Signal<PointerEventData>,
    pub on_pointer_roll_out: Signal<PointerEventData>,
    pub on_pointer_roll_over: Signal<PointerEventData>,
    pub on_pointer_up: Signal<PointerEventData>,
    pub on_release_outside: Signal<PointerEventData>,
    pub on_wheel: Signal<PointerEventData>,
}

// ── InteractionSignalName ──

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum InteractionSignalName {
    OnClick,
    OnContextMenu,
    OnDoubleClick,
    OnFocusIn,
    OnFocusOut,
    OnKeyDown,
    OnKeyUp,
    OnPointerCancel,
    OnPointerDoubleClick,
    OnPointerDown,
    OnPointerMove,
    OnPointerOut,
    OnPointerOver,
    OnPointerRollOut,
    OnPointerRollOver,
    OnPointerUp,
    OnReleaseOutside,
    OnWheel,
}

// ── InteractionPointerState ──

// flight-lint: allow(f64) D1: click timestamps are JS millisecond-precision doubles
pub struct InteractionPointerState {
    pub last_click_target: Option<NodeRef>,
    pub last_click_time: f64,
    pub last_pointer_click_button: i32,
    pub last_pointer_click_interaction_state: Option<Arc<NodeInteractionState>>,
    pub last_pointer_click_target: Option<NodeRef>,
    pub last_pointer_click_time: f64,
    pub last_pointer_click_x: f64,
    pub last_pointer_click_y: f64,
    pub pointer_down_target: Option<NodeRef>,
    pub pointer_over_target: Option<NodeRef>,
}

// ── AnyInteractionSignalSlot ──

pub type AnyInteractionSignalSlot = Arc<dyn Fn(&PointerEventData) + Send + Sync>;

// ── InteractionDispatchLayer ──

pub type InteractionDispatchLayer =
    Arc<dyn Fn(&NodeRef, InteractionSignalName, &PointerEventData) -> bool + Send + Sync>;

pub struct InteractionDispatchLayerEntry {
    pub layer: InteractionDispatchLayer,
    pub priority: i32,
}

pub struct InteractionDispatchLayerOptions {
    pub priority: Option<i32>,
}

// ── InteractionInputSource ──

/// The input events interaction consumes (TS `InteractionInputSource`, a `Pick` of
/// `InputSignals` that TS callers satisfy with their `InputManager`): the shared input manager
/// hosts feed through `attach_*_input`. It is read-locked only while a connection is made.
pub type InteractionInputSource = Ref<flight_input::InputManager>;

// ── InteractionManager ──

// flight-lint: allow(f64) D1: double-click delay/distance thresholds are JS millisecond-precision doubles
// flight-lint: allow(contract-vocabulary) D5: dyn CursorBackend is a host-provided trait object
pub struct InteractionManager {
    pub cursor_backend: Option<Arc<dyn CursorBackend>>,
    pub cursor_target: Option<NodeRef>,
    pub dispatch_layers: Option<Vec<InteractionDispatchLayerEntry>>,
    pub double_click_delay: f64,
    pub double_click_distance: f64,
    pub enabled: bool,
    /// Extra reach for small targets, in dispatched pointer units (TS `hitSlop`): a pointer that hits
    /// nothing picks the eligible node whose world bounds are nearest, within this distance; the
    /// front-most wins a tie and a direct hit always wins. 0 picks direct hits only.
    pub hit_slop: f64,
    // flight-lint: allow(conform-extra) D5: caller-owned hit test context replaces TS module-level registries
    pub hit_test_ctx: crate::hit_tests::HitTestContext,
    pub pointer_captures: HashMap<i32, NodeRef>,
    pub pointer_states: HashMap<i32, InteractionPointerState>,
    pub precise: bool,
    pub root: NodeRef,
    pub spatial_index: Option<Ref<flight_spatial::SpatialIndex2D>>,
    pub signal_subscriber_counts: HashMap<InteractionSignalName, u32>,
    pub suppress_touch_hover: bool,
    // Keyed by target address; each entry retains its target, as the TS map key does.
    pub tracked_signal_slots: HashMap<usize, InteractionTrackedSignalSlots>,
    pub tracked_subscribers_only: bool,
}

// flight-lint: allow(f64) D1: double-click delay/distance thresholds are JS millisecond-precision doubles
// flight-lint: allow(contract-vocabulary) D5: dyn CursorBackend is a host-provided trait object
pub struct InteractionManagerOptions {
    pub cursor_backend: Option<Arc<dyn CursorBackend>>,
    pub double_click_delay: Option<f64>,
    pub double_click_distance: Option<f64>,
    pub enabled: Option<bool>,
    pub hit_slop: Option<f64>,
    pub precise: Option<bool>,
    pub spatial_index: Option<Ref<flight_spatial::SpatialIndex2D>>,
    pub suppress_touch_hover: Option<bool>,
    pub tracked_subscribers_only: Option<bool>,
}

// ── InteractionTrackedSignalSlots ──

/// The registrations `connect_interaction_signal` made on one target: by signal name, then by slot
/// identity (the slot `Arc`'s data address). The entry retains `target`, so the address it is
/// keyed by cannot be reused while any of its slots is tracked.
// flight-lint: allow(conform-extra) D5: Rust spelling of one TS trackedSignalSlots map entry
pub struct InteractionTrackedSignalSlots {
    pub slots: HashMap<InteractionSignalName, HashMap<usize, SlotId>>,
    pub target: NodeRef,
}

// ── InteractionPointerOptions ──

// flight-lint: allow(f64) D1: timestamp option is a JS millisecond-precision double
pub struct InteractionPointerOptions {
    pub alt_key: Option<bool>,
    pub buttons: Option<i32>,
    pub ctrl_key: Option<bool>,
    pub meta_key: Option<bool>,
    pub pointer_id: Option<i32>,
    pub pointer_type: Option<PointerType>,
    pub shift_key: Option<bool>,
    pub time_stamp: Option<f64>,
}

// ── InteractionConnectGuard ──

pub type InteractionConnectGuard = Arc<dyn Fn(&NodeRef, InteractionSignalName) + Send + Sync>;

// ── FocusManager ──

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum FocusDirection {
    Down,
    Left,
    Right,
    Up,
}

pub struct FocusManager {
    pub focused: Option<NodeRef>,
    pub root: NodeRef,
    pub wrap: bool,
}

pub struct FocusManagerOptions {
    pub wrap: Option<bool>,
}

pub struct FocusNavigationInput {
    pub on_key_down: Signal<crate::types::KeyboardEventData>,
}

pub struct FocusNavigationOptions {
    pub arrow_keys: Option<bool>,
}

// flight-lint: allow(conform-extra) D5: explicit constructor — TS uses object literal default
pub fn create_focus_manager_options() -> FocusManagerOptions {
    return FocusManagerOptions { wrap: None };
}

// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the key input the host feeds focus navigation
// flight-ffi: root-state-seam
pub fn create_focus_navigation_input() -> FocusNavigationInput {
    return FocusNavigationInput {
        on_key_down: flight_signals::create_signal(),
    };
}

// flight-lint: allow(conform-extra) D5: explicit constructor — TS uses object literal default
pub fn create_interaction_manager_options() -> InteractionManagerOptions {
    return InteractionManagerOptions {
        cursor_backend: None,
        double_click_delay: None,
        double_click_distance: None,
        enabled: None,
        hit_slop: None,
        precise: None,
        spatial_index: None,
        suppress_touch_hover: None,
        tracked_subscribers_only: None,
    };
}

// flight-lint: allow(conform-extra) D12: Rust and C need an explicit producer for the pointer event payload hosts and tests fill field by field
// flight-ffi: root-state-seam
pub fn create_pointer_event_data() -> PointerEventData {
    return PointerEventData::new();
}

// ── Impl blocks ──

// flight-lint: allow(sugar-delegates) D13: data struct default constructor
impl PointerEventData {
    pub fn new() -> Self {
        return PointerEventData {
            alt_key: false,
            button: 0,
            buttons: 0,
            ctrl_key: false,
            current_target: None,
            delta_x: 0.0,
            delta_y: 0.0,
            local_x: 0.0,
            local_y: 0.0,
            meta_key: false,
            pointer_id: 0,
            pointer_type: PointerType::Mouse,
            shift_key: false,
            target: None,
            world_x: 0.0,
            world_y: 0.0,
            x: 0.0,
            y: 0.0,
        };
    }
}

// flight-lint: allow(sugar-delegates) D13: data struct default constructor
impl KeyboardEventData {
    pub fn new() -> Self {
        return KeyboardEventData {
            alt_key: false,
            ctrl_key: false,
            key: String::new(),
            key_code: 0,
            meta_key: false,
            shift_key: false,
        };
    }
}

// flight-lint: allow(sugar-delegates) D13: data struct default constructor
impl FocusEventData {
    pub fn new() -> Self {
        return FocusEventData {
            current_target: None,
            related_target: None,
            target: None,
        };
    }
}

// flight-lint: allow(sugar-delegates) D13: data struct default constructor
impl HitTestResult {
    pub fn new() -> Self {
        return HitTestResult {
            local_x: 0.0,
            local_y: 0.0,
            node: None,
            sub_index: -1,
        };
    }
}

// flight-lint: allow(sugar-delegates) D13: data struct default constructor
impl InteractionPointerState {
    pub fn new() -> Self {
        return InteractionPointerState {
            last_click_target: None,
            last_click_time: 0.0,
            last_pointer_click_button: 0,
            last_pointer_click_interaction_state: None,
            last_pointer_click_target: None,
            last_pointer_click_time: 0.0,
            last_pointer_click_x: 0.0,
            last_pointer_click_y: 0.0,
            pointer_down_target: None,
            pointer_over_target: None,
        };
    }
}

impl Default for InteractionManagerOptions {
    fn default() -> Self {
        return InteractionManagerOptions {
            cursor_backend: None,
            double_click_delay: None,
            double_click_distance: None,
            enabled: None,
            hit_slop: None,
            precise: None,
            spatial_index: None,
            suppress_touch_hover: None,
            tracked_subscribers_only: None,
        };
    }
}

impl Default for InteractionPointerOptions {
    fn default() -> Self {
        return InteractionPointerOptions {
            alt_key: None,
            buttons: None,
            ctrl_key: None,
            meta_key: None,
            pointer_id: None,
            pointer_type: None,
            shift_key: None,
            time_stamp: None,
        };
    }
}

impl Default for FocusManagerOptions {
    fn default() -> Self {
        return FocusManagerOptions { wrap: None };
    }
}
