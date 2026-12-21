struct SignalInventoryEntry {
    item: String,
    declared: String,
    payload: String,
}

struct SignalLoweringContext<'a> {
    ref_owned_owners: &'a BTreeSet<String>,
    enum_variants: &'a BTreeMap<String, Vec<String>>,
}

fn qualify_type(ty: &str) -> String {
    format!("flight_sdk::{ty}")
}

fn get_signal_payload_stem(payload: &str) -> String {
    match payload {
        "()" => "unit".to_string(),
        "FrameTick" => "frame_tick".to_string(),
        "Ref<GuiDialogCloseResult>" => "gui_dialog_close_result".to_string(),
        "InputPointerData" => "input_pointer_data".to_string(),
        "KeyboardEventData" => "keyboard_event_data".to_string(),
        other => panic!("unexpected historical payload {other}"),
    }
}

fn generate_signal_field_producers(_inventory: &[SignalInventoryEntry]) -> String {
    "// established field producers\n".to_string()
}

#[path = "../signal_lowering.rs"]
mod signal_lowering;

use std::collections::{BTreeMap, BTreeSet};

use signal_lowering::{
    SignalFieldSpec, SignalLoweringContext as ModuleSignalLoweringContext, SignalPayloadClass,
    SignalPayloadSpec, classify_signal_payload, generate_signal_connection_query,
    generate_signal_field_retainers, generate_signal_payload_operations,
    signal_generic_compositions, signal_owner_field_stem, signal_payload_stem,
};

const INVENTORY: &str = include_str!("../signal_inventory.txt");

#[test]
fn unit_scalar_and_erased_payloads_emit_their_distinct_c_carriers() {
    let specs = [
        SignalPayloadSpec {
            payload: "()",
            rust_type: "()",
            stem: "unit",
            class: SignalPayloadClass::Unit,
            timer_safe: true,
            emit_free: false,
        },
        SignalPayloadSpec {
            payload: "f64",
            rust_type: "f64",
            stem: "f64",
            class: SignalPayloadClass::Scalar { c_type: "f64" },
            timer_safe: true,
            emit_free: true,
        },
        SignalPayloadSpec {
            payload: "(String, Unknown)",
            rust_type: "(String, flight_sdk::Unknown)",
            stem: "string_unknown",
            class: SignalPayloadClass::Erased,
            timer_safe: false,
            emit_free: true,
        },
    ];

    let ref_owned_owners = BTreeSet::new();
    let enum_variants = BTreeMap::new();
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };
    let generated = generate_signal_payload_operations(&specs, &context);
    syn::parse_file(&generated).expect("representative signal lowering must be valid Rust");

    assert!(
        generated.contains("fn flight_connect_unit_signal(")
            && generated.contains("move |ctx, _payload: &()|")
            && generated.contains("fn flight_emit_unit_signal(")
            && generated.contains("emit_signal(unsafe { &*signal }, &())")
    );
    assert!(
        generated.contains("fn flight_connect_f64_signal(")
            && generated.contains("callback(ctx, *payload)")
            && generated.contains("payload: f64")
            && generated.contains("emit_signal(unsafe { &*signal }, &payload)")
    );
    assert!(
        generated.contains("fn flight_connect_string_unknown_signal(")
            && generated.contains("erase_signal_payload(payload)")
            && generated.contains("payload: *const FfiSignalPayloadRef")
            && generated.contains("fn flight_emit_string_unknown_signal(")
            && generated.contains("as *const FfiSignalPayloadRef")
            && generated.contains("emit_erased_signal(unsafe { &*signal }, payload)")
    );
}

#[test]
fn pointer_event_payload_emits_canonical_constructor_pair() {
    let specs = [SignalPayloadSpec {
        payload: "PointerEventData",
        rust_type: "flight_sdk::PointerEventData",
        stem: "pointer_event_data",
        class: SignalPayloadClass::BorrowedStruct,
        timer_safe: false,
        emit_free: true,
    }];
    let ref_owned_owners = BTreeSet::new();
    let enum_variants = BTreeMap::new();
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };

    let generated = generate_signal_payload_operations(&specs, &context);
    syn::parse_file(&generated).expect("pointer event lowering must be valid Rust");

    assert!(
        generated
            .contains("fn flight_create_pointer_event_data() -> *mut flight_sdk::PointerEventData")
    );
    assert!(generated.contains("flight_sdk::interaction::contract::create_pointer_event_data()"));
    assert!(
        generated
            .contains("fn flight_free_pointer_event_data(data: *mut flight_sdk::PointerEventData)")
    );
}

#[test]
fn enum_safe_emit_reports_a_refused_discriminant() {
    let specs = [SignalPayloadSpec {
        payload: "SignalPhase",
        rust_type: "flight_sdk::SignalPhase",
        stem: "signal_phase",
        class: SignalPayloadClass::EnumU32,
        timer_safe: true,
        emit_free: true,
    }];
    let ref_owned_owners = BTreeSet::new();
    let enum_variants = BTreeMap::from([(
        "SignalPhase".to_string(),
        vec![
            "SignalPhase::First".to_string(),
            "SignalPhase::Last".to_string(),
        ],
    )]);
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };

    let generated = generate_signal_payload_operations(&specs, &context);
    syn::parse_file(&generated).expect("enum signal lowering must be valid Rust");
    assert!(generated.contains(
        "fn flight_emit_signal_phase_signal_safe(signal: *const flight_sdk::Signal<flight_sdk::SignalPhase>, payload: u32) -> bool"
    ));
    assert!(generated.contains("let Some(payload) = ffi_enum_from_u32!"));
    assert!(generated.contains("else { return false; }"));
}

#[test]
fn every_inventory_payload_receives_the_full_signal_operation_set() {
    let policies: Vec<_> = INVENTORY
        .lines()
        .filter_map(|line| line.strip_prefix("policy|"))
        .map(|line| {
            let mut parts = line.split('|');
            let payload = parts.next().unwrap();
            let decision = parts.next().unwrap();
            let detail = parts.next().unwrap();
            (payload, decision, detail)
        })
        .collect();
    assert_eq!(policies.len(), 91);

    let stems: Vec<String> = policies
        .iter()
        .map(|(payload, decision, _)| {
            decision
                .strip_prefix("flight_connect_")
                .and_then(|name| name.strip_suffix("_signal"))
                .map(str::to_string)
                .unwrap_or_else(|| signal_payload_stem(payload))
        })
        .collect();
    assert_eq!(stems.iter().collect::<BTreeSet<_>>().len(), 91);

    let erased_count = policies
        .iter()
        .filter(|(_, decision, _)| *decision == "skip")
        .count();
    assert_eq!(erased_count, 25);

    let ref_owned_owners = BTreeSet::new();
    let enum_variants: BTreeMap<_, _> = policies
        .iter()
        .filter(|(_, decision, class)| *decision != "skip" && *class == "enum-u32")
        .map(|(payload, _, _)| {
            (
                (*payload).to_string(),
                vec![format!("Resolved{payload}::Variant")],
            )
        })
        .collect();
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };
    let specs: Vec<_> = policies
        .iter()
        .zip(&stems)
        .enumerate()
        .map(|(index, ((payload, decision, detail), stem))| {
            let class = classify_signal_payload(payload, &context);
            if *decision == "skip" {
                assert_eq!(class, SignalPayloadClass::Erased, "{payload}");
            } else {
                assert_eq!(class, inventory_class(payload, detail), "{payload}");
            }
            let timer_safe = matches!(
                class,
                SignalPayloadClass::Unit
                    | SignalPayloadClass::Scalar { .. }
                    | SignalPayloadClass::EnumU32
            );
            SignalPayloadSpec {
                payload,
                rust_type: Box::leak(format!("ResolvedSignalPayload{index}").into_boxed_str()),
                stem,
                class,
                timer_safe,
                emit_free: !matches!(*payload, "()" | "FrameTick"),
            }
        })
        .collect();
    let generated = generate_signal_payload_operations(&specs, &context);
    syn::parse_file(&generated).expect("inventory signal lowering must be valid Rust");

    for (index, ((payload, _, _), stem)) in policies.iter().zip(&stems).enumerate() {
        let mut expected = vec![
            format!("fn flight_create_{stem}_signal("),
            format!("fn flight_cancel_{stem}_signal("),
            format!("fn flight_clear_{stem}_signal("),
            format!("fn flight_connect_{stem}_signal("),
            format!("fn flight_retain_{stem}_signal("),
            format!("fn flight_emit_{stem}_signal("),
            format!("fn flight_emit_{stem}_signal_safe("),
            format!("fn flight_has_{stem}_signal_slots("),
            format!("fn flight_get_{stem}_signal_slot_count("),
        ];
        if specs[index].timer_safe {
            expected.push(format!("fn flight_connect_{stem}_signal_debounced("));
            expected.push(format!("fn flight_connect_{stem}_signal_throttled("));
        }
        if !matches!(*payload, "()" | "FrameTick") {
            expected.push(format!("fn flight_free_{stem}_signal("));
        }
        for expected in expected {
            assert!(
                generated.contains(&expected),
                "{expected} missing for {stem}"
            );
        }
    }
    assert_eq!(
        generated.matches("erase_signal_payload(payload)").count(),
        25
    );
    assert_eq!(generated.matches("emit_erased_signal(").count(), 25);
}

#[test]
fn all_thirteen_generic_signal_roots_name_their_exact_native_composition() {
    let specs = [SignalPayloadSpec {
        payload: "()",
        rust_type: "()",
        stem: "unit",
        class: SignalPayloadClass::Unit,
        timer_safe: true,
        emit_free: false,
    }];
    let compositions = signal_generic_compositions(&specs);
    assert_eq!(compositions.len(), 13);
    assert_eq!(
        compositions["connect_signal"],
        ["flight_connect_unit_signal".to_string()].into()
    );
    assert_eq!(
        compositions["connect_signal_tracked"],
        compositions["connect_signal"]
    );
    assert_eq!(
        compositions["disconnect_signal"],
        ["flight_disconnect_signal_connection".to_string()].into()
    );
    assert_eq!(
        compositions["is_slot_connected"],
        ["flight_is_signal_connection_connected".to_string()].into()
    );
    for (root, wrapper) in [
        ("cancel_signal", "flight_cancel_unit_signal"),
        ("clear_signal", "flight_clear_unit_signal"),
        (
            "connect_signal_debounced",
            "flight_connect_unit_signal_debounced",
        ),
        (
            "connect_signal_throttled",
            "flight_connect_unit_signal_throttled",
        ),
        ("create_signal", "flight_create_unit_signal"),
        ("emit_signal", "flight_emit_unit_signal"),
        ("emit_signal_safe", "flight_emit_unit_signal_safe"),
        ("get_signal_slot_count", "flight_get_unit_signal_slot_count"),
        ("has_signal_slots", "flight_has_unit_signal_slots"),
    ] {
        assert_eq!(compositions[root], [wrapper.to_string()].into(), "{root}");
    }
}

#[test]
fn skipped_structural_payloads_receive_stable_c_identifier_stems() {
    assert_eq!(signal_payload_stem("(i32, i32, i16)"), "i32_i32_i16");
    assert_eq!(signal_payload_stem("NodeRef"), "node_handle");
    assert_eq!(
        signal_payload_stem("Option<Ref<GuiDialogEntry>>"),
        "option_ref_gui_dialog_entry"
    );
    assert_eq!(signal_payload_stem("Vec<NodeRef>"), "vec_node_ref");
    assert_eq!(
        signal_payload_stem("Ref<AssetLoadProgress>"),
        "asset_load_progress"
    );
}

#[test]
fn connect_contract_does_not_impersonate_an_ownership_comment() {
    let ref_owned_owners = BTreeSet::new();
    let enum_variants = BTreeMap::new();
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };
    let generated = generate_signal_payload_operations(
        &[SignalPayloadSpec {
            payload: "NodeRef",
            rust_type: "flight_sdk::NodeRef",
            stem: "node_handle",
            class: SignalPayloadClass::Erased,
            timer_safe: false,
            emit_free: true,
        }],
        &context,
    );

    assert!(generated.contains("The returned connection retains callback_ctx"));
    assert!(!generated.contains("connection owns callback_ctx"));
    assert!(generated.contains("fn flight_free_node_handle_signal("));
    assert!(!generated.contains("flight_free_node_ref"));
}

#[test]
fn timed_connect_contract_documents_the_already_taken_callback_race() {
    let ref_owned_owners = BTreeSet::new();
    let enum_variants = BTreeMap::new();
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };
    let generated = generate_signal_payload_operations(
        &[SignalPayloadSpec {
            payload: "()",
            rust_type: "()",
            stem: "unit",
            class: SignalPayloadClass::Unit,
            timer_safe: true,
            emit_free: false,
        }],
        &context,
    );

    assert!(generated.contains("cancels delivery that is still pending"));
    assert!(generated.contains(
        "a callback already taken by flight_advance_signal_timers may finish after teardown returns"
    ));
    assert!(generated.contains("release_fn runs after that invocation completes"));
}

#[test]
fn connection_query_is_null_safe_and_reads_the_tracked_handle() {
    let generated = generate_signal_connection_query();
    assert!(generated.contains("fn flight_is_signal_connection_connected("));
    assert!(generated.contains("!connection.is_null()"));
    assert!(generated.contains("flight_sdk::is_signal_connection_connected"));
}

#[test]
fn field_retainers_release_owner_and_shared_field_locks_before_returning() {
    let fields = [
        SignalFieldSpec {
            owner: "NodeSignals",
            owner_rust_type: "flight_sdk::NodeSignals",
            field: "on_children_changed",
            signal_rust_type: "()",
            payload_stem: "unit",
            optional: false,
            shared: false,
        },
        SignalFieldSpec {
            owner: "LoadOptions",
            owner_rust_type: "flight_sdk::LoadOptions",
            field: "progress",
            signal_rust_type: "flight_sdk::Ref<flight_sdk::LoadProgress>",
            payload_stem: "load_progress",
            optional: true,
            shared: true,
        },
    ];
    let ref_owned_owners = BTreeSet::from(["NodeSignals".to_string()]);
    let enum_variants = BTreeMap::new();
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };

    let generated = generate_signal_field_retainers(&fields, &context);
    syn::parse_file(&generated).expect("representative field retainers must be valid Rust");

    assert!(
        generated.contains("fn flight_retain_node_signals_on_children_changed(")
            && generated.contains("*const flight_sdk::Ref<flight_sdk::NodeSignals>")
            && generated.contains("let owner = owner.read().unwrap()")
    );
    assert!(
        generated.contains("fn flight_retain_load_options_progress(")
            && generated.contains("let Some(signal) = &owner.progress")
            && generated.contains("let signal = signal.read().unwrap()")
    );
    assert_eq!(generated.matches("retain_signal(signal)").count(), 2);
}

#[test]
fn every_actual_inventory_signal_field_receives_a_retained_accessor() {
    let fields: Vec<_> = INVENTORY
        .lines()
        .filter_map(|line| line.strip_prefix("signal|"))
        .filter_map(|line| {
            let mut parts = line.split('|');
            let _crate_name = parts.next().unwrap();
            let _source = parts.next().unwrap();
            let item = parts.next().unwrap();
            let declared = parts.next().unwrap();
            let payload = parts.next().unwrap();
            let (owner, field) = item.split_once('.')?;
            let supported = declared.starts_with("Signal<")
                || declared.starts_with("Ref<Signal<")
                || declared.starts_with("Option<Signal<")
                || declared.starts_with("Option<Ref<Signal<");
            supported.then_some((owner, field, declared, payload))
        })
        .collect();
    assert_eq!(fields.len(), 256);

    let ref_owned_owners: BTreeSet<_> = INVENTORY
        .lines()
        .filter_map(|line| line.strip_prefix("producer|"))
        .filter_map(|line| {
            let mut parts = line.split('|');
            let owner = parts.next().unwrap();
            let _item = parts.next().unwrap();
            (parts.next() == Some("ref-connect")).then(|| owner.to_string())
        })
        .collect();
    let enum_variants = BTreeMap::new();
    let context = ModuleSignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };
    let specs: Vec<_> = fields
        .iter()
        .enumerate()
        .map(
            |(index, (owner, field, declared, payload))| SignalFieldSpec {
                owner,
                owner_rust_type: Box::leak(format!("ResolvedSignalOwner{index}").into_boxed_str()),
                field,
                signal_rust_type: Box::leak(
                    format!("ResolvedFieldPayload{index}").into_boxed_str(),
                ),
                payload_stem: Box::leak(signal_payload_stem(payload).into_boxed_str()),
                optional: declared.starts_with("Option<"),
                shared: declared.contains("Ref<Signal<"),
            },
        )
        .collect();
    let generated = generate_signal_field_retainers(&specs, &context);
    syn::parse_file(&generated).expect("inventory field retainers must be valid Rust");

    for (owner, field, _, _) in fields {
        let base = signal_owner_field_stem(owner, field);
        assert!(
            generated.contains(&format!("fn flight_retain_{base}(")),
            "retainer missing for {owner}.{field}"
        );
    }
}

#[test]
fn exact_generator_hook_composes_new_operations_with_established_field_producers() {
    let inventory = [
        SignalInventoryEntry {
            item: "NodeSignals.on_children_changed".to_string(),
            declared: "Signal<()>".to_string(),
            payload: "()".to_string(),
        },
        SignalInventoryEntry {
            item: "TilemapSignals.on_tile_changed".to_string(),
            declared: "Signal<(i32, i32, i16)>".to_string(),
            payload: "(i32, i32, i16)".to_string(),
        },
        SignalInventoryEntry {
            item: "fn enable_command_history_signals -> return".to_string(),
            declared: "Signal<()>".to_string(),
            payload: "()".to_string(),
        },
        SignalInventoryEntry {
            item: "fn enable_clock_signals -> return".to_string(),
            declared: "Signal<FrameTick>".to_string(),
            payload: "FrameTick".to_string(),
        },
        SignalInventoryEntry {
            item: "fn tree_expand_signal -> return".to_string(),
            declared: "Signal<(Ref<TreeViewControllerItem>, bool)>".to_string(),
            payload: "(Ref<TreeViewControllerItem>, bool)".to_string(),
        },
        SignalInventoryEntry {
            item: "fn registry_miss_signal -> return".to_string(),
            declared: "Signal<(RenderRegistryTable, Kind)>".to_string(),
            payload: "(RenderRegistryTable, Kind)".to_string(),
        },
        SignalInventoryEntry {
            item: "FocusNavigationInput.on_key_down".to_string(),
            declared: "Signal<KeyboardEventData>".to_string(),
            payload: "KeyboardEventData".to_string(),
        },
        SignalInventoryEntry {
            item: "InputSignals.on_pointer_down".to_string(),
            declared: "Signal<InputPointerData>".to_string(),
            payload: "InputPointerData".to_string(),
        },
        SignalInventoryEntry {
            item: "GuiDialogSignals.on_active_change".to_string(),
            declared: "Ref<Signal<Option<Ref<GuiDialogEntry>>>>".to_string(),
            payload: "Option<Ref<GuiDialogEntry>>".to_string(),
        },
        SignalInventoryEntry {
            item: "GuiDialogSignals.on_close".to_string(),
            declared: "Ref<Signal<Ref<GuiDialogCloseResult>>>".to_string(),
            payload: "Ref<GuiDialogCloseResult>".to_string(),
        },
    ];
    let ref_owned_owners =
        BTreeSet::from(["GuiDialogSignals".to_string(), "NodeSignals".to_string()]);
    let enum_variants = BTreeMap::new();
    let context = SignalLoweringContext {
        ref_owned_owners: &ref_owned_owners,
        enum_variants: &enum_variants,
    };

    let generated = signal_lowering::generate_signal_lowering(&inventory, &context);
    syn::parse_file(&generated).expect("exact signal hook output must be valid Rust");
    // The hook hands build.rs each generic root's composition over the inventory's payloads.
    assert_eq!(generated.generic_compositions.len(), 13);
    assert!(
        generated.generic_compositions["connect_signal"]
            .contains("flight_connect_frame_tick_signal")
    );

    assert!(generated.contains("fn flight_connect_unit_signal("));
    assert!(generated.contains("fn flight_connect_frame_tick_signal("));
    assert!(generated.contains("fn flight_connect_i32_i32_i16_signal("));
    assert!(
        generated.contains("Signal<(flight_sdk::Ref<flight_sdk::TreeViewControllerItem>, bool)>")
    );
    assert!(generated.contains("Signal<(flight_sdk::RenderRegistryTable, flight_sdk::Kind)>"));
    assert!(
        generated.contains(
            "fn flight_create_keyboard_event_data() -> *mut flight_sdk::KeyboardEventData"
        )
    );
    assert!(
        generated.contains(
            "fn flight_free_keyboard_event_data(data: *mut flight_sdk::KeyboardEventData)"
        )
    );
    assert!(
        generated.contains("fn flight_create_input_signals() -> *mut flight_sdk::InputSignals")
    );
    assert!(generated.contains("flight_sdk::input::contract::create_input_signals()"));
    assert!(
        generated.contains("fn flight_free_input_signals(signals: *mut flight_sdk::InputSignals)")
    );
    assert!(generated.contains(
        "fn flight_create_gui_dialog_entry(id: *const std::ffi::c_char, root: *const FlightNode) -> *mut std::ffi::c_void"
    ));
    assert!(generated.contains(
        "flight-ffi ownership|owned-return|flight_free_gui_dialog_entry_ref|flight_sdk::Ref<flight_sdk::GuiDialogEntry>"
    ));
    assert!(generated.contains(
        "fn flight_create_gui_dialog_close_result(entry_id: *const std::ffi::c_char, reason: u32) -> *mut std::ffi::c_void"
    ));
    assert!(generated.contains(
        "fn flight_free_gui_dialog_close_result_ref(result: *mut flight_sdk::Ref<flight_sdk::GuiDialogCloseResult>)"
    ));
    assert!(generated.contains(
        "fn flight_get_gui_dialog_close_result_ref_entry_id(result: *const std::ffi::c_void) -> *mut std::ffi::c_char"
    ));
    assert!(generated.contains(
        "fn flight_get_gui_dialog_close_result_ref_reason(result: *const std::ffi::c_void) -> u32"
    ));
    assert!(generated.contains(
        "fn flight_create_tree_view_controller_item(visual: *const FlightNode, child: *const flight_sdk::Ref<flight_sdk::TreeViewControllerItem>) -> *mut std::ffi::c_void"
    ));
    assert!(generated.contains("flight-ffi nullable|child"));
    assert!(generated.contains(
        "flight-ffi ownership|owned-return|flight_free_tree_view_controller_item_ref|flight_sdk::Ref<flight_sdk::TreeViewControllerItem>"
    ));
    assert!(generated.contains(
        "fn flight_append_tree_view_controller_options_item(options: *mut flight_sdk::TreeViewControllerOptions, item: *const flight_sdk::Ref<flight_sdk::TreeViewControllerItem>) -> bool"
    ));
    assert!(!generated.contains("fn flight_free_unit_signal("));
    assert!(!generated.contains("fn flight_free_frame_tick_signal("));
    assert!(generated.contains("fn flight_free_i32_i32_i16_signal("));
    assert!(generated.contains("fn flight_retain_node_signals_on_children_changed("));
    assert!(generated.contains("fn flight_retain_tilemap_signals_on_tile_changed("));
    assert!(generated.contains("// established field producers"));
}

fn inventory_class<'a>(payload: &'a str, class: &str) -> SignalPayloadClass<'a> {
    return match class {
        "unit" => SignalPayloadClass::Unit,
        "scalar" => SignalPayloadClass::Scalar { c_type: payload },
        "enum-u32" => SignalPayloadClass::EnumU32,
        "borrowed-struct" => SignalPayloadClass::BorrowedStruct,
        "borrowed-ref-handle" => SignalPayloadClass::BorrowedRefHandle,
        other => panic!("unknown inventory signal class {other}"),
    };
}
