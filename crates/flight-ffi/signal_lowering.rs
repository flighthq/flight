use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

// Payloads whose value cannot cross the current typed callback ABI. They use the borrow-scoped,
// type-checked erased token instead. Keeping this set explicit prevents a nominal struct with a
// non-C field (for example WgpuDeviceLostInfo's String) from being guessed as a borrowed C layout.
const ERASED_SIGNAL_PAYLOADS: &[&str] = &[
    "(Ref<Notification>, String)",
    "(Ref<Notification>, String, String)",
    "(Ref<TreeViewControllerItem>, bool)",
    "(RenderRegistryTable, Kind)",
    "(String, Unknown)",
    "(String, Unknown, usize)",
    "(String, usize, f64)",
    "(Unknown, String)",
    "(f64, f64)",
    "(i32, i32, i16)",
    "(i32, i32, i32)",
    "(i32, i32, i32, i32)",
    "(usize, i32)",
    "AppLifecycleStateBag",
    "NodeRef",
    "Option<HostTextShaperCapability>",
    "Option<NodeRef>",
    "Option<Ref<GuiDialogEntry>>",
    "Option<Ref<TreeViewControllerItem>>",
    "ResourceLoadReports",
    "String",
    "Unknown",
    "Vec<NodeRef>",
    "Vec<String>",
    "WgpuDeviceLostInfo",
];

const SIGNAL_SCALARS: &[&str] = &[
    "bool", "f32", "f64", "i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize",
];

/// Scanned generator facts shared by every signal payload and owner-field lowering.
pub struct SignalLoweringContext<'a> {
    /// Owner types C holds as `Ref<T>` handles; every other owner crosses as raw `T`.
    pub ref_owned_owners: &'a BTreeSet<String>,
    /// Known `#[repr(u32)]` enums by bare name, with fully qualified variants in source order.
    pub enum_variants: &'a BTreeMap<String, Vec<String>>,
}

/// The C callback and emit carrier for one concrete `Signal<T>` instantiation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignalPayloadClass<'a> {
    Unit,
    Scalar { c_type: &'a str },
    EnumU32,
    BorrowedStruct,
    BorrowedRefHandle,
    Erased,
}

/// Fully resolved input for one concrete signal payload family.
///
/// `rust_type` is deliberately supplied by the extraction layer: that layer owns SDK type
/// identity and contract-lane qualification, while this module owns only signal ABI emission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignalPayloadSpec<'a> {
    pub payload: &'a str,
    pub rust_type: &'a str,
    pub stem: &'a str,
    pub class: SignalPayloadClass<'a>,
    /// Whether the payload class proves the `Clone + Send` bound required for trailing timers.
    pub timer_safe: bool,
    /// Whether this module must emit the boxed free. Function-return signal families already have
    /// a generator-owned free and must not duplicate it.
    pub emit_free: bool,
}

/// Fully resolved input for one signal field owned by a public SDK record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignalFieldSpec<'a> {
    pub owner: &'a str,
    pub owner_rust_type: &'a str,
    pub field: &'a str,
    pub signal_rust_type: &'a str,
    pub payload_stem: &'a str,
    pub optional: bool,
    pub shared: bool,
}

/// Generated signal code plus the exact native operations that satisfy each public generic root.
pub(super) struct SignalLoweringOutput {
    pub code: String,
    pub generic_compositions: BTreeMap<&'static str, BTreeSet<String>>,
}

impl std::ops::Deref for SignalLoweringOutput {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        return &self.code;
    }
}

/// The one signal-emission hook called by the extracted generator.
///
/// The parent owns inventory discovery and type qualification. This module owns the complete
/// signal ABI text, while continuing to compose the established per-field get/enable/ref-connect
/// producers until those helpers move verbatim into the extracted generator module.
pub(super) fn generate_signal_lowering(
    inventory: &[super::SignalInventoryEntry],
    parent_context: &super::SignalLoweringContext<'_>,
) -> SignalLoweringOutput {
    let context = SignalLoweringContext {
        ref_owned_owners: parent_context.ref_owned_owners,
        enum_variants: parent_context.enum_variants,
    };
    let mut seen_payloads = BTreeSet::new();
    let payload_entries: Vec<_> = inventory
        .iter()
        .filter(|entry| seen_payloads.insert(entry.payload.as_str()))
        .collect();
    let rust_types: Vec<_> = payload_entries
        .iter()
        .map(|entry| qualify_signal_payload_rust_type(&entry.payload))
        .collect();
    let stems: Vec<_> = payload_entries
        .iter()
        .map(|entry| {
            if matches!(
                classify_signal_payload(&entry.payload, &context),
                SignalPayloadClass::Erased
            ) {
                signal_payload_stem(&entry.payload)
            } else {
                super::get_signal_payload_stem(&entry.payload)
            }
        })
        .collect();
    let payload_specs: Vec<_> = payload_entries
        .iter()
        .zip(&rust_types)
        .zip(&stems)
        .map(|((entry, rust_type), stem)| {
            let class = classify_signal_payload(&entry.payload, &context);
            let timer_safe = matches!(
                class,
                SignalPayloadClass::Unit
                    | SignalPayloadClass::Scalar { .. }
                    | SignalPayloadClass::EnumU32
            );
            SignalPayloadSpec {
                payload: &entry.payload,
                rust_type,
                stem,
                class,
                timer_safe,
                emit_free: !inventory.iter().any(|candidate| {
                    candidate.payload == entry.payload
                        && candidate.item.starts_with("fn ")
                        && (candidate.declared.starts_with("Signal<")
                            || candidate.declared.starts_with("Option<Signal<"))
                }),
            }
        })
        .collect();

    let field_entries: Vec<_> = inventory
        .iter()
        .filter(|entry| {
            entry.item.contains('.')
                && (entry.declared.starts_with("Signal<")
                    || entry.declared.starts_with("Ref<Signal<")
                    || entry.declared.starts_with("Option<Signal<")
                    || entry.declared.starts_with("Option<Ref<Signal<"))
        })
        .collect();
    let owner_types: Vec<_> = field_entries
        .iter()
        .map(|entry| super::qualify_type(entry.item.split_once('.').unwrap().0))
        .collect();
    let field_payload_types: Vec<_> = field_entries
        .iter()
        .map(|entry| qualify_signal_payload_rust_type(&entry.payload))
        .collect();
    let field_payload_stems: Vec<_> = field_entries
        .iter()
        .map(|entry| {
            payload_entries
                .iter()
                .position(|payload| payload.payload == entry.payload)
                .map(|index| stems[index].as_str())
                .unwrap()
        })
        .collect();
    let field_specs: Vec<_> = field_entries
        .iter()
        .zip(&owner_types)
        .zip(&field_payload_types)
        .zip(&field_payload_stems)
        .map(
            |(((entry, owner_rust_type), signal_rust_type), payload_stem)| {
                let (owner, field) = entry.item.split_once('.').unwrap();
                SignalFieldSpec {
                    owner,
                    owner_rust_type,
                    field,
                    signal_rust_type,
                    payload_stem,
                    optional: entry.declared.starts_with("Option<"),
                    shared: entry.declared.contains("Ref<Signal<"),
                }
            },
        )
        .collect();

    let generic_compositions = signal_generic_compositions(&payload_specs);
    let mut output = generate_signal_payload_operations(&payload_specs, &context);
    output.push_str(generate_signal_connection_query());
    output.push_str(&generate_signal_owner_support(&field_specs));
    output.push_str(&generate_signal_field_retainers(&field_specs, &context));
    output.push_str(&super::generate_signal_field_producers(inventory));
    SignalLoweringOutput {
        code: output,
        generic_compositions,
    }
}

// InputSignals is contract-only in Rust, but its fifteen generated signal getters and retainers
// take a raw owner. Preserve that established carrier while using the contract factory to build
// the fully initialized signal group; the fresh Ref is unique, so it can be unwrapped safely.
fn generate_signal_owner_support(fields: &[SignalFieldSpec<'_>]) -> String {
    if !fields.iter().any(|field| field.owner == "InputSignals") {
        return String::new();
    }
    return r#"#[doc = "flight-ffi contract|Creates an InputSignals owner with all fifteen inert signals for the generated field getters and retainers."]
#[doc = "flight-ffi ownership|owned-return|flight_free_input_signals|flight_sdk::InputSignals"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_input_signals() -> *mut flight_sdk::InputSignals {
    let signals = flight_sdk::input::contract::create_input_signals();
    let signals = std::sync::Arc::try_unwrap(signals)
        .unwrap_or_else(|_| unreachable!("fresh InputSignals unexpectedly shared"))
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    return Box::into_raw(Box::new(signals));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_input_signals(signals: *mut flight_sdk::InputSignals) {
    if !signals.is_null() { unsafe { drop(Box::from_raw(signals)); } }
}
"#
    .to_string();
}

// The extraction helper predates erased structural payloads and only qualifies a nominal type or
// a top-level Ref<T>. Lowering owns the new tuple/generic families, so qualify every nested SDK
// name here before the type is written into generated Rust.
fn qualify_signal_payload_rust_type(payload: &str) -> String {
    let payload = payload.trim();
    if payload == "()" || payload == "String" || SIGNAL_SCALARS.contains(&payload) {
        return payload.to_string();
    }
    if let Some(inner) = payload
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts = split_type_arguments(inner);
        let qualified: Vec<_> = parts
            .iter()
            .map(|part| qualify_signal_payload_rust_type(part))
            .collect();
        if qualified.len() == 1 {
            return format!("({},)", qualified[0]);
        }
        return format!("({})", qualified.join(", "));
    }
    if let Some((outer, inner)) = outer_generic_parts(payload) {
        let outer = match outer {
            "Vec" | "Option" | "Box" => outer.to_string(),
            "Arc" => "std::sync::Arc".to_string(),
            "HashMap" => "std::collections::HashMap".to_string(),
            "HashSet" => "std::collections::HashSet".to_string(),
            other => super::qualify_type(other),
        };
        let arguments: Vec<_> = split_type_arguments(inner)
            .iter()
            .map(|argument| qualify_signal_payload_rust_type(argument))
            .collect();
        return format!("{outer}<{}>", arguments.join(", "));
    }
    return super::qualify_type(payload);
}

fn outer_generic_parts(ty: &str) -> Option<(&str, &str)> {
    let start = ty.find('<')?;
    if !ty.ends_with('>') {
        return None;
    }
    let mut depth = 0usize;
    for (index, character) in ty.char_indices().skip_while(|(index, _)| *index < start) {
        match character {
            '<' => depth += 1,
            '>' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 && index != ty.len() - 1 {
                    return None;
                }
            }
            _ => {}
        }
    }
    (depth == 0).then(|| (ty[..start].trim(), ty[start + 1..ty.len() - 1].trim()))
}

fn split_type_arguments(arguments: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, character) in arguments.char_indices() {
        match character {
            '<' | '[' | '(' => depth += 1,
            '>' | ']' | ')' => {
                depth = depth
                    .checked_sub(1)
                    .expect("unbalanced signal payload type");
            }
            ',' if depth == 0 => {
                let argument = arguments[start..index].trim();
                assert!(!argument.is_empty(), "empty signal payload type argument");
                result.push(argument);
                start = index + 1;
            }
            _ => {}
        }
    }
    assert_eq!(depth, 0, "unbalanced signal payload type");
    let argument = arguments[start..].trim();
    assert!(!argument.is_empty(), "empty signal payload type argument");
    result.push(argument);
    return result;
}

/// Chooses the callback and emit carrier for one inventoried payload.
pub fn classify_signal_payload<'a>(
    payload: &'a str,
    context: &SignalLoweringContext<'_>,
) -> SignalPayloadClass<'a> {
    if ERASED_SIGNAL_PAYLOADS.contains(&payload) {
        return SignalPayloadClass::Erased;
    }
    if payload == "()" {
        return SignalPayloadClass::Unit;
    }
    if SIGNAL_SCALARS.contains(&payload) {
        return SignalPayloadClass::Scalar { c_type: payload };
    }
    if context.enum_variants.contains_key(payload) {
        return SignalPayloadClass::EnumU32;
    }
    if let Some(inner) = payload
        .strip_prefix("Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
        && !inner.contains(['<', '(', ','])
    {
        return SignalPayloadClass::BorrowedRefHandle;
    }
    if !payload.contains(['<', '(', ',']) {
        return SignalPayloadClass::BorrowedStruct;
    }
    return SignalPayloadClass::Erased;
}

/// A stable C identifier stem for a signal payload.
///
/// Existing `Ref<T>` payloads retain their historical `T` stem. Other generic and tuple shapes
/// keep every structural token, so payloads that previously had no C carrier also receive a
/// deterministic name.
pub fn signal_payload_stem(payload: &str) -> String {
    if payload == "()" {
        return "unit".to_string();
    }
    // Keep signal helpers out of the retired `flight_free_node_ref*` namespace. The payload still
    // crosses through the erased NodeRef carrier; only its generated signal-operation stem differs.
    if payload == "NodeRef" {
        return "node_handle".to_string();
    }
    if let Some(inner) = payload
        .strip_prefix("Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return signal_payload_stem(inner);
    }

    let mut identifiers = Vec::new();
    let mut identifier = String::new();
    for character in payload.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            identifier.push(character);
        } else if !identifier.is_empty() {
            identifiers.push(snake_identifier(&identifier));
            identifier.clear();
        }
    }
    if !identifier.is_empty() {
        identifiers.push(snake_identifier(&identifier));
    }
    assert!(
        !identifiers.is_empty(),
        "signal payload `{payload}` has no identifier stem"
    );
    return identifiers.join("_");
}

/// The existing generator-compatible owner and field stem.
pub fn signal_owner_field_stem(owner: &str, field: &str) -> String {
    let mut owner_stem = String::new();
    let characters: Vec<char> = owner.chars().collect();
    for (index, &character) in characters.iter().enumerate() {
        if character.is_ascii_uppercase()
            && index > 0
            && !characters[index - 1].is_ascii_uppercase()
            && characters[index - 1] != '_'
        {
            owner_stem.push('_');
        }
        owner_stem.push(character.to_ascii_lowercase());
    }
    return format!("{owner_stem}_{field}");
}

fn snake_identifier(identifier: &str) -> String {
    let characters: Vec<char> = identifier.chars().collect();
    let mut out = String::new();
    for (index, &character) in characters.iter().enumerate() {
        if character.is_ascii_uppercase() && index > 0 {
            let previous = characters[index - 1];
            let next_is_lower = characters
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase()
                || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_is_lower)
            {
                out.push('_');
            }
        }
        out.push(character.to_ascii_lowercase());
    }
    return out;
}

/// Emits concrete connect, retain, free, emit and slot-query wrappers for every payload family.
///
/// The surrounding generator supplies `ffi_connect_signal` and the enum conversion macro. An
/// erased callback receives a pointer to a borrow-scoped `SignalPayloadRef`; it is valid only for
/// that callback. Its matching emit wrapper type-checks the token before dispatch.
pub fn generate_signal_payload_operations(
    specs: &[SignalPayloadSpec<'_>],
    context: &SignalLoweringContext<'_>,
) -> String {
    let mut out = String::new();
    if specs
        .iter()
        .any(|spec| matches!(spec.class, SignalPayloadClass::Erased))
    {
        out.push_str("pub struct FfiSignalPayloadRef {\n    _private: [u8; 0],\n}\n");
    }
    let mut stems = BTreeSet::new();
    for spec in specs {
        assert!(
            stems.insert(spec.stem),
            "duplicate signal payload stem `{}`",
            spec.stem
        );
        generate_connect_wrapper(&mut out, spec);
        generate_signal_operations(&mut out, spec, context);
    }
    if specs.iter().any(|spec| spec.payload == "KeyboardEventData") {
        out.push_str(
            r#"#[doc = "flight-ffi contract|Creates empty KeyboardEventData for a C caller to fill with the generated field setters and pass to flight_emit_keyboard_event_data_signal."]
#[doc = "flight-ffi ownership|owned-return|flight_free_keyboard_event_data|flight_sdk::KeyboardEventData"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_keyboard_event_data() -> *mut flight_sdk::KeyboardEventData {
    return Box::into_raw(Box::new(flight_sdk::KeyboardEventData::new()));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_keyboard_event_data(data: *mut flight_sdk::KeyboardEventData) {
    if !data.is_null() { unsafe { drop(Box::from_raw(data)); } }
}
"#,
        );
    }
    if specs.iter().any(|spec| spec.payload == "PointerEventData") {
        out.push_str(
            r#"#[doc = "flight-ffi contract|Creates canonical PointerEventData for a C caller to fill with the generated field setters and pass to flight_emit_pointer_event_data_signal."]
#[doc = "flight-ffi ownership|owned-return|flight_free_pointer_event_data|flight_sdk::PointerEventData"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_pointer_event_data() -> *mut flight_sdk::PointerEventData {
    return Box::into_raw(Box::new(flight_sdk::interaction::contract::create_pointer_event_data()));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_pointer_event_data(data: *mut flight_sdk::PointerEventData) {
    if !data.is_null() { unsafe { drop(Box::from_raw(data)); } }
}
"#,
        );
    }
    if specs
        .iter()
        .any(|spec| spec.payload == "Option<Ref<GuiDialogEntry>>")
    {
        out.push_str(
            r#"#[doc = "flight-ffi contract|Creates a shared GuiDialogEntry for a C caller to enqueue and produce Option<Ref<GuiDialogEntry>> signal payloads. The id is copied and root is cloned; NULL, invalid UTF-8 or a non-2D root returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gui_dialog_entry_ref|flight_sdk::Ref<flight_sdk::GuiDialogEntry>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gui_dialog_entry(id: *const std::ffi::c_char, root: *const FlightNode) -> *mut std::ffi::c_void {
    let Some(id) = (unsafe { ffi_c_str(id) }) else { return std::ptr::null_mut(); };
    let Some(root) = (unsafe { ffi_node_handle(root) }).and_then(|node| node.node2d.clone()) else { return std::ptr::null_mut(); };
    let entry: flight_sdk::Ref<flight_sdk::GuiDialogEntry> = std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::GuiDialogEntry {
        dismiss_on_backdrop: None,
        id: id.to_string(),
        initial_focus: None,
        root,
    }));
    return Box::into_raw(Box::new(entry)).cast();
}
"#,
        );
    }
    if specs
        .iter()
        .any(|spec| spec.payload == "Ref<GuiDialogCloseResult>")
    {
        out.push_str(
            r#"#[doc = "flight-ffi contract|Creates a shared GuiDialogCloseResult for a C caller to close a dialog and produce Ref<GuiDialogCloseResult> signal payloads. The entry id is copied, value starts absent, and an invalid close-reason discriminant, NULL or invalid UTF-8 returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gui_dialog_close_result_ref|flight_sdk::Ref<flight_sdk::GuiDialogCloseResult>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gui_dialog_close_result(entry_id: *const std::ffi::c_char, reason: u32) -> *mut std::ffi::c_void {
    let Some(entry_id) = (unsafe { ffi_c_str(entry_id) }) else { return std::ptr::null_mut(); };
    let Some(reason) = ffi_enum_from_u32!(reason, [flight_sdk::GuiDialogCloseReason::Accepted, flight_sdk::GuiDialogCloseReason::Cancelled, flight_sdk::GuiDialogCloseReason::Dismissed]) else { return std::ptr::null_mut(); };
    let result: flight_sdk::Ref<flight_sdk::GuiDialogCloseResult> = std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::GuiDialogCloseResult {
        entry_id: entry_id.to_string(),
        reason,
        value: None,
    }));
    return Box::into_raw(Box::new(result)).cast();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gui_dialog_close_result_ref(result: *mut flight_sdk::Ref<flight_sdk::GuiDialogCloseResult>) {
    if !result.is_null() { unsafe { drop(Box::from_raw(result)); } }
}
#[doc = "flight-ffi contract|Returns an owned copy of entry_id from a borrowed Ref<GuiDialogCloseResult> callback handle, or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gui_dialog_close_result_ref_entry_id(result: *const std::ffi::c_void) -> *mut std::ffi::c_char {
    if result.is_null() { return std::ptr::null_mut(); }
    let result = unsafe { &*(result as *const flight_sdk::Ref<flight_sdk::GuiDialogCloseResult>) }.read().unwrap();
    return std::ffi::CString::new(result.entry_id.as_str()).unwrap_or_default().into_raw();
}
#[doc = "flight-ffi contract|Returns the close-reason discriminant from a borrowed Ref<GuiDialogCloseResult> callback handle; NULL returns zero."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gui_dialog_close_result_ref_reason(result: *const std::ffi::c_void) -> u32 {
    if result.is_null() { return 0; }
    let result = unsafe { &*(result as *const flight_sdk::Ref<flight_sdk::GuiDialogCloseResult>) }.read().unwrap();
    return result.reason as u32;
}
"#,
        );
    }
    if specs.iter().any(|spec| {
        matches!(
            spec.payload,
            "Ref<TreeViewControllerItem>"
                | "(Ref<TreeViewControllerItem>, bool)"
                | "Option<Ref<TreeViewControllerItem>>"
        )
    }) {
        out.push_str(
            r#"#[doc = "flight-ffi contract|Creates a shared TreeViewControllerItem for a C caller to build a non-empty tree and produce its three signal payload families. The visual is cloned, the nullable child is cloned into a one-element child list, and NULL or a non-2D visual returns NULL."]
#[doc = "flight-ffi nullable|child"]
#[doc = "flight-ffi ownership|owned-return|flight_free_tree_view_controller_item_ref|flight_sdk::Ref<flight_sdk::TreeViewControllerItem>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_tree_view_controller_item(visual: *const FlightNode, child: *const flight_sdk::Ref<flight_sdk::TreeViewControllerItem>) -> *mut std::ffi::c_void {
    let Some(visual) = (unsafe { ffi_node_handle(visual) }).and_then(|node| node.node2d.clone()) else { return std::ptr::null_mut(); };
    let child = unsafe { child.as_ref() }.cloned();
    let item: flight_sdk::Ref<flight_sdk::TreeViewControllerItem> = std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::TreeViewControllerItem {
        children: child.map(|child| vec![child]),
        expanded: None,
        visual,
    }));
    return Box::into_raw(Box::new(item)).cast();
}
#[doc = "flight-ffi contract|Appends a cloned shared item as a root of TreeViewControllerOptions. The caller retains both handles; NULL returns false without mutation."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_tree_view_controller_options_item(options: *mut flight_sdk::TreeViewControllerOptions, item: *const flight_sdk::Ref<flight_sdk::TreeViewControllerItem>) -> bool {
    let (Some(options), Some(item)) = (unsafe { options.as_mut() }, unsafe { item.as_ref() }) else { return false; };
    options.items.push(item.clone());
    return true;
}
"#,
        );
    }
    return out;
}

/// Names the concrete C operations that implement the thirteen public generic signal roots.
///
/// `connect_signal` and `connect_signal_tracked` share the tracked connect wrapper: the tracked
/// SDK operation calls the raw connect and retains its `Signal + SlotId`. Consequently the
/// connection-wide disconnect/query functions are also the exact native composition of
/// `disconnect_signal` and `is_slot_connected`; C never needs a second raw `SlotId` family.
pub fn signal_generic_compositions(
    specs: &[SignalPayloadSpec<'_>],
) -> BTreeMap<&'static str, BTreeSet<String>> {
    let family = |operation: &str| {
        specs
            .iter()
            .filter_map(|spec| match operation {
                "cancel" => Some(format!("flight_cancel_{}_signal", spec.stem)),
                "clear" => Some(format!("flight_clear_{}_signal", spec.stem)),
                "connect" => Some(format!("flight_connect_{}_signal", spec.stem)),
                "connect_debounced" if spec.timer_safe => {
                    Some(format!("flight_connect_{}_signal_debounced", spec.stem))
                }
                "connect_throttled" if spec.timer_safe => {
                    Some(format!("flight_connect_{}_signal_throttled", spec.stem))
                }
                "connect_debounced" | "connect_throttled" => None,
                "create" => Some(format!("flight_create_{}_signal", spec.stem)),
                "emit" => Some(format!("flight_emit_{}_signal", spec.stem)),
                "emit_safe" => Some(format!("flight_emit_{}_signal_safe", spec.stem)),
                "has_slots" => Some(format!("flight_has_{}_signal_slots", spec.stem)),
                "slot_count" => Some(format!("flight_get_{}_signal_slot_count", spec.stem)),
                _ => unreachable!("unknown signal composition operation {operation}"),
            })
            .collect()
    };
    return BTreeMap::from([
        ("cancel_signal", family("cancel")),
        ("clear_signal", family("clear")),
        ("connect_signal", family("connect")),
        ("connect_signal_debounced", family("connect_debounced")),
        ("connect_signal_throttled", family("connect_throttled")),
        ("connect_signal_tracked", family("connect")),
        ("create_signal", family("create")),
        (
            "disconnect_signal",
            BTreeSet::from(["flight_disconnect_signal_connection".to_string()]),
        ),
        ("emit_signal", family("emit")),
        ("emit_signal_safe", family("emit_safe")),
        ("get_signal_slot_count", family("slot_count")),
        ("has_signal_slots", family("has_slots")),
        (
            "is_slot_connected",
            BTreeSet::from(["flight_is_signal_connection_connected".to_string()]),
        ),
    ]);
}

/// Emits one owner-backed retained signal accessor per inventoried signal field.
///
/// The accessor shares the field's emit and slot cells, but owns an independent signal handle that
/// remains valid after every owner and field lock is released.
pub fn generate_signal_field_retainers(
    fields: &[SignalFieldSpec<'_>],
    context: &SignalLoweringContext<'_>,
) -> String {
    let mut out = String::new();
    let mut names = BTreeSet::new();
    for field in fields {
        let base = signal_owner_field_stem(field.owner, field.field);
        assert!(
            names.insert(base.clone()),
            "duplicate retained signal field `{base}`"
        );
        let owner_type = field.owner_rust_type;
        let signal_type = field.signal_rust_type;
        let ref_owned = context.ref_owned_owners.contains(field.owner);
        let owner_parameter = if ref_owned {
            "*const std::ffi::c_void".to_string()
        } else {
            format!("*const {owner_type}")
        };
        let owner_bind = if ref_owned {
            format!(
                "let owner = unsafe {{ &*(owner as *const flight_sdk::Ref<{owner_type}>) }};\n    let owner = owner.read().unwrap();"
            )
        } else {
            "let owner = unsafe { &*owner };".to_string()
        };
        let field_bind = if field.optional {
            format!(
                "let Some(signal) = &owner.{} else {{ return std::ptr::null_mut(); }};",
                field.field
            )
        } else {
            format!("let signal = &owner.{};", field.field)
        };
        let shared_bind = if field.shared {
            "let signal = signal.read().unwrap();\n    let signal = &*signal;"
        } else {
            ""
        };
        writeln!(
            out,
            "#[doc = \"flight-ffi contract|Retains the {owner}.{field} signal with the owner's exact emit and slot cells. NULL owner{absent} returns NULL. The returned handle is independent of the owner and must be released with flight_free_{stem}_signal.\"]\n\
             #[doc = \"flight-ffi ownership|owned-return|flight_free_{stem}_signal|flight_sdk::Signal<{signal_type}>\"]\n\
             #[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_retain_{base}(owner: {owner_parameter}) -> *mut flight_sdk::Signal<{signal_type}> {{\n    \
                 if owner.is_null() {{ return std::ptr::null_mut(); }}\n    \
                 {owner_bind}\n    \
                 {field_bind}\n    \
                 {shared_bind}\n    \
                 return Box::into_raw(Box::new(flight_sdk::retain_signal(signal)));\n\
             }}",
            owner = field.owner,
            field = field.field,
            absent = if field.optional {
                " or absent signal"
            } else {
                ""
            },
            stem = field.payload_stem,
        )
        .unwrap();
    }
    return out;
}

fn generate_connect_wrapper(out: &mut String, spec: &SignalPayloadSpec<'_>) {
    let stem = spec.stem;
    let rust_type = spec.rust_type;
    let lent_payload = match spec.class {
        SignalPayloadClass::BorrowedStruct => {
            format!("#[doc = \"flight-ffi callback-lend|*const {rust_type}\"]\n")
        }
        // A shared handle crosses erased; the description names the type it points at.
        SignalPayloadClass::BorrowedRefHandle => {
            format!("#[doc = \"flight-ffi lowering|payload|callback_fn|1|{rust_type}\"]\n")
        }
        _ => String::new(),
    };
    let (callback_args, payload_name, invoke) = match &spec.class {
        SignalPayloadClass::Unit => (String::new(), "_payload", "callback(ctx);".to_string()),
        SignalPayloadClass::Scalar { c_type } => (
            format!(", {c_type}"),
            "payload",
            "callback(ctx, *payload);".to_string(),
        ),
        SignalPayloadClass::EnumU32 => (
            ", u32".to_string(),
            "payload",
            "callback(ctx, *payload as u32);".to_string(),
        ),
        SignalPayloadClass::BorrowedStruct => (
            format!(", *const {rust_type}"),
            "payload",
            format!("callback(ctx, payload as *const {rust_type});"),
        ),
        SignalPayloadClass::BorrowedRefHandle => (
            ", *const std::ffi::c_void".to_string(),
            "payload",
            format!(
                "callback(ctx, payload as *const {rust_type} as *const std::ffi::c_void);"
            ),
        ),
        SignalPayloadClass::Erased => (
            ", *const FfiSignalPayloadRef".to_string(),
            "payload",
            "let payload = flight_sdk::erase_signal_payload(payload);\n        callback(ctx, &payload as *const flight_sdk::SignalPayloadRef<'_> as *const FfiSignalPayloadRef);".to_string(),
        ),
    };

    writeln!(
        out,
        "#[doc = \"flight-ffi contract|Connects a callback to Signal<{payload}>. The returned connection retains callback_ctx until synchronous teardown. Borrowed and erased payload pointers are valid only during the callback.\"]\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_signal_connection|flight_sdk::SignalConnection\"]\n\
         #[doc = \"flight-ffi nullable|scope\"]\n\
         {lent_payload}\
         #[doc = \"flight-ffi lowering|context|callback_fn|0\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_connect_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>, callback_fn: Option<extern \"C\" fn(*mut std::ffi::c_void{callback_args})>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern \"C\" fn(*mut std::ffi::c_void)>, priority: i32, once: bool, scope: *const flight_sdk::SignalScope) -> *mut flight_sdk::SignalConnection {{\n    \
             let Some(callback) = callback_fn else {{ return std::ptr::null_mut(); }};\n    \
             return ffi_connect_signal(signal, callback_ctx, release_fn, priority, once, scope, move |ctx, {payload_name}: &{rust_type}| {{\n        \
                 {invoke}\n    \
             }});\n\
         }}",
        payload = spec.payload,
    )
    .unwrap();

    if !spec.timer_safe {
        return;
    }
    for (suffix, sdk_function, duration) in [
        ("debounced", "connect_signal_debounced", "delay_ms"),
        ("throttled", "connect_signal_throttled", "interval_ms"),
    ] {
        writeln!(
            out,
            "#[doc = \"flight-ffi contract|Connects a callback to Signal<{payload}> with {suffix} delivery using explicit timer state. NULL signal, callback or state returns NULL without taking callback_ctx. The callback runs on whichever thread calls flight_advance_signal_timers, so callback_ctx must be valid and thread-safe until release_fn runs. Clearing the signal, dropping its last handle or calling the returned disposer disconnects and cancels delivery that is still pending; a callback already taken by flight_advance_signal_timers may finish after teardown returns, and release_fn runs after that invocation completes. Free the disposer after calling it. Borrowed and erased payload pointers are valid only during the callback.\"]\n\
             #[doc = \"flight-ffi ownership|owned-return|flight_free_disposer|FfiDisposer\"]\n\
             #[doc = \"flight-ffi nullable|options\"]\n\
             #[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_connect_{stem}_signal_{suffix}(signal: *const flight_sdk::Signal<{rust_type}>, {duration}: f64, callback_fn: Option<extern \"C\" fn(*mut std::ffi::c_void{callback_args})>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern \"C\" fn(*mut std::ffi::c_void)>, options: *const flight_sdk::SignalThrottleOptions, state: *const std::ffi::c_void) -> *mut FfiDisposer {{\n    \
                 if signal.is_null() || state.is_null() {{ return std::ptr::null_mut(); }}\n    \
                 let Some(callback) = callback_fn else {{ return std::ptr::null_mut(); }};\n    \
                 let slot = ffi_signal_slot(callback_ctx, release_fn, move |ctx, {payload_name}: &{rust_type}| {{\n        \
                     {invoke}\n    \
                 }});\n    \
                 let options = if options.is_null() {{ None }} else {{ Some(unsafe {{ &*options }}) }};\n    \
                 let state = unsafe {{ &*(state as *const flight_sdk::Ref<flight_sdk::SignalTimerState>) }};\n    \
                 let dispose = flight_sdk::{sdk_function}(unsafe {{ &*signal }}, {duration}, slot, options, state);\n    \
                 return Box::into_raw(Box::new(FfiDisposer {{ dispose }}));\n\
             }}",
            payload = spec.payload,
        )
        .unwrap();
    }
}

fn generate_signal_operations(
    out: &mut String,
    spec: &SignalPayloadSpec<'_>,
    context: &SignalLoweringContext<'_>,
) {
    let stem = spec.stem;
    let rust_type = spec.rust_type;
    writeln!(
        out,
        "#[doc = \"flight-ffi contract|Creates a standalone Signal<{rust_type}> with no slots.\"]\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_{stem}_signal|flight_sdk::Signal<{rust_type}>\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_create_{stem}_signal() -> *mut flight_sdk::Signal<{rust_type}> {{\n    \
             return Box::into_raw(Box::new(flight_sdk::create_signal::<{rust_type}>()));\n\
         }}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_cancel_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>) {{\n    \
             if !signal.is_null() {{ flight_sdk::cancel_signal(unsafe {{ &*signal }}); }}\n\
         }}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_clear_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>) {{\n    \
             if !signal.is_null() {{ flight_sdk::clear_signal(unsafe {{ &*signal }}); }}\n\
         }}\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_{stem}_signal|flight_sdk::Signal<{rust_type}>\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_retain_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>) -> *mut flight_sdk::Signal<{rust_type}> {{\n    \
             if signal.is_null() {{ return std::ptr::null_mut(); }}\n    \
             return Box::into_raw(Box::new(flight_sdk::retain_signal(unsafe {{ &*signal }})));\n\
         }}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_has_{stem}_signal_slots(signal: *const flight_sdk::Signal<{rust_type}>) -> bool {{\n    \
             return !signal.is_null() && flight_sdk::has_signal_slots(unsafe {{ &*signal }});\n\
         }}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_{stem}_signal_slot_count(signal: *const flight_sdk::Signal<{rust_type}>) -> usize {{\n    \
             if signal.is_null() {{ return 0; }}\n    \
             return flight_sdk::get_signal_slot_count(unsafe {{ &*signal }});\n\
         }}"
    )
    .unwrap();
    if spec.emit_free {
        writeln!(
            out,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_free_{stem}_signal(signal: *mut flight_sdk::Signal<{rust_type}>) {{\n    \
                 if !signal.is_null() {{ unsafe {{ drop(Box::from_raw(signal)); }} }}\n\
             }}"
        )
        .unwrap();
    }

    match &spec.class {
        SignalPayloadClass::Unit => writeln!(
            out,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_emit_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>) {{\n    \
                 if !signal.is_null() {{ flight_sdk::emit_signal(unsafe {{ &*signal }}, &()); }}\n\
             }}"
        )
        .unwrap(),
        SignalPayloadClass::Scalar { c_type } => writeln!(
            out,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_emit_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>, payload: {c_type}) {{\n    \
                 if !signal.is_null() {{ flight_sdk::emit_signal(unsafe {{ &*signal }}, &payload); }}\n\
             }}"
        )
        .unwrap(),
        SignalPayloadClass::EnumU32 => {
            let variants = context
                .enum_variants
                .get(spec.payload)
                .unwrap_or_else(|| panic!("signal enum `{}` has no variants", spec.payload))
                .join(", ");
            writeln!(
                out,
                "#[unsafe(no_mangle)]\n\
                 pub unsafe extern \"C\" fn flight_emit_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>, payload: u32) {{\n    \
                     if signal.is_null() {{ return; }}\n    \
                     let Some(payload) = ffi_enum_from_u32!(payload, [{variants}]) else {{ return; }};\n    \
                     flight_sdk::emit_signal(unsafe {{ &*signal }}, &payload);\n\
                 }}"
            )
            .unwrap();
        }
        SignalPayloadClass::BorrowedStruct => {
            generate_borrowed_emit(out, stem, rust_type, rust_type);
        }
        SignalPayloadClass::BorrowedRefHandle => {
            generate_borrowed_emit(out, stem, rust_type, "std::ffi::c_void");
        }
        SignalPayloadClass::Erased => writeln!(
            out,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_emit_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>, payload: *const FfiSignalPayloadRef) -> bool {{\n    \
                 if signal.is_null() || payload.is_null() {{ return false; }}\n    \
                 let payload = unsafe {{ &*(payload as *const flight_sdk::SignalPayloadRef<'_>) }};\n    \
                 return flight_sdk::emit_erased_signal(unsafe {{ &*signal }}, payload);\n\
             }}"
        )
        .unwrap(),
    }

    generate_safe_emit(out, spec, context);
}

fn generate_borrowed_emit(out: &mut String, stem: &str, rust_type: &str, c_type: &str) {
    writeln!(
        out,
        "#[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_emit_{stem}_signal(signal: *const flight_sdk::Signal<{rust_type}>, payload: *const {c_type}) {{\n    \
             if signal.is_null() || payload.is_null() {{ return; }}\n    \
             let payload = payload as *const {rust_type};\n    \
             flight_sdk::emit_signal(unsafe {{ &*signal }}, unsafe {{ &*payload }});\n\
         }}"
    )
    .unwrap();
}

fn generate_safe_emit(
    out: &mut String,
    spec: &SignalPayloadSpec<'_>,
    context: &SignalLoweringContext<'_>,
) {
    let stem = spec.stem;
    let rust_type = spec.rust_type;
    match &spec.class {
        SignalPayloadClass::Unit => writeln!(
            out,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_emit_{stem}_signal_safe(signal: *const flight_sdk::Signal<{rust_type}>) {{\n    \
                 if !signal.is_null() {{ flight_sdk::emit_signal_safe(unsafe {{ &*signal }}, &()); }}\n\
             }}"
        )
        .unwrap(),
        SignalPayloadClass::Scalar { c_type } => writeln!(
            out,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_emit_{stem}_signal_safe(signal: *const flight_sdk::Signal<{rust_type}>, payload: {c_type}) {{\n    \
                 if !signal.is_null() {{ flight_sdk::emit_signal_safe(unsafe {{ &*signal }}, &payload); }}\n\
             }}"
        )
        .unwrap(),
        SignalPayloadClass::EnumU32 => {
            let variants = context
                .enum_variants
                .get(spec.payload)
                .unwrap_or_else(|| panic!("signal enum `{}` has no variants", spec.payload))
                .join(", ");
            writeln!(
                out,
                "#[unsafe(no_mangle)]\n\
                 pub unsafe extern \"C\" fn flight_emit_{stem}_signal_safe(signal: *const flight_sdk::Signal<{rust_type}>, payload: u32) -> bool {{\n    \
                     if signal.is_null() {{ return false; }}\n    \
                     let Some(payload) = ffi_enum_from_u32!(payload, [{variants}]) else {{ return false; }};\n    \
                     flight_sdk::emit_signal_safe(unsafe {{ &*signal }}, &payload);\n\
                     return true;\n\
                 }}"
            )
            .unwrap();
        }
        SignalPayloadClass::BorrowedStruct => {
            generate_borrowed_safe_emit(out, stem, rust_type, rust_type);
        }
        SignalPayloadClass::BorrowedRefHandle => {
            generate_borrowed_safe_emit(out, stem, rust_type, "std::ffi::c_void");
        }
        SignalPayloadClass::Erased => writeln!(
            out,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_emit_{stem}_signal_safe(signal: *const flight_sdk::Signal<{rust_type}>, payload: *const FfiSignalPayloadRef) -> bool {{\n    \
                 if signal.is_null() || payload.is_null() {{ return false; }}\n    \
                 let payload = unsafe {{ &*(payload as *const flight_sdk::SignalPayloadRef<'_>) }};\n    \
                 return flight_sdk::emit_erased_signal_safe(unsafe {{ &*signal }}, payload);\n\
             }}"
        )
        .unwrap(),
    }
}

fn generate_borrowed_safe_emit(out: &mut String, stem: &str, rust_type: &str, c_type: &str) {
    writeln!(
        out,
        "#[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_emit_{stem}_signal_safe(signal: *const flight_sdk::Signal<{rust_type}>, payload: *const {c_type}) {{\n    \
             if signal.is_null() || payload.is_null() {{ return; }}\n    \
             let payload = payload as *const {rust_type};\n    \
             flight_sdk::emit_signal_safe(unsafe {{ &*signal }}, unsafe {{ &*payload }});\n\
         }}"
    )
    .unwrap();
}

/// The one non-generic connection query required by every generated payload family.
pub fn generate_signal_connection_query() -> &'static str {
    return r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_signal_connection_connected(connection: *const flight_sdk::SignalConnection) -> bool {
    return !connection.is_null() && flight_sdk::is_signal_connection_connected(unsafe { &*connection });
}
"#;
}
