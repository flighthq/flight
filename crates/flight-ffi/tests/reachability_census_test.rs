use std::collections::{BTreeMap, BTreeSet};

// A native host supplies the wgpu carriers. Winit's additional carriers change the hosted
// baseline by the committed delta below.
#[cfg(not(any(
    feature = "host-audio-codecs",
    feature = "host-headless",
    feature = "host-image-codecs",
    feature = "host-net",
    feature = "host-sdl",
    feature = "host-text",
    feature = "host-winit"
)))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline.tsv");
// The native text host supplies the shaper and font loading capabilities the text consumers take
// and adds its own carriers.
#[cfg(all(
    feature = "host-text",
    not(any(
        feature = "host-audio-codecs",
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_text.tsv");
// The native audio codec host supplies the decode capabilities the audio loaders take and adds its
// own carriers.
#[cfg(all(
    feature = "host-audio-codecs",
    not(any(
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_audio_codecs.tsv");
// The native image codec host supplies the decode and encode capabilities the image consumers take
// and adds its own carriers.
#[cfg(all(
    feature = "host-image-codecs",
    not(any(
        feature = "host-headless",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_image_codecs.tsv");
// The native HTTP host supplies the net capability the URL loaders consume and adds its own
// response carriers.
#[cfg(all(
    feature = "host-net",
    not(any(feature = "host-headless", feature = "host-winit", feature = "native"))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_net.tsv");
// The bundled native library: the SDL host with its native services and the net, image codec, audio
// codec and text hosts in one build.
#[cfg(all(
    feature = "native",
    not(any(feature = "host-headless", feature = "host-winit"))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_native.tsv");
// The SDL host's GL backend scan adds its own carriers and reachable wrappers.
#[cfg(all(
    feature = "host-sdl",
    not(any(
        feature = "host-headless",
        feature = "host-net",
        feature = "host-winit"
    ))
))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_sdl.tsv");
#[cfg(any(feature = "host-headless", feature = "host-winit"))]
const COMMITTED_BASELINE: &str = include_str!("ffi_reachability_baseline_host_headless.tsv");
// A host whose capabilities only change rows of its committed baseline carries the change as a
// delta: the hosted summary line, then the rows it removes. Winit's carriers change the headless
// baseline; the SDL native services host supplies the file system, preferences, clipboard, audio
// and dialog capabilities, so their consumers stop being policy-exempt in the default baseline.
#[cfg(feature = "host-winit")]
const HOST_BASELINE_DELTA: Option<&str> =
    Some(include_str!("ffi_reachability_baseline_host_winit.delta"));
#[cfg(all(
    feature = "host-sdl-services",
    not(any(
        feature = "host-audio-codecs",
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-net",
        feature = "host-sdl",
        feature = "host-text",
        feature = "host-winit"
    ))
))]
const HOST_BASELINE_DELTA: Option<&str> = Some(include_str!(
    "ffi_reachability_baseline_host_sdl_services.delta"
));
#[cfg(not(any(
    feature = "host-winit",
    all(
        feature = "host-sdl-services",
        not(any(
            feature = "host-audio-codecs",
            feature = "host-headless",
            feature = "host-image-codecs",
            feature = "host-net",
            feature = "host-sdl",
            feature = "host-text",
            feature = "host-winit"
        ))
    )
)))]
const HOST_BASELINE_DELTA: Option<&str> = None;
#[cfg(feature = "host-headless")]
const DEFAULT_BASELINE: &str = include_str!("ffi_reachability_baseline.tsv");
const GENERATED_BASELINE: &str =
    include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_baseline.tsv"));
const GENERATED_GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));

fn gate_rows(report: &str) -> BTreeSet<String> {
    report
        .lines()
        .filter(|line| line.starts_with("unreachable|") || line.starts_with("exempt|"))
        .map(str::to_string)
        .collect()
}

fn baseline_drift(
    committed: &BTreeSet<String>,
    generated: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let newly_unreachable = generated.difference(committed).cloned().collect();
    let stale = committed.difference(generated).cloned().collect();
    (newly_unreachable, stale)
}

fn preview(rows: &[String]) -> String {
    rows.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
}

fn assert_baseline(expected: &str) {
    if expected != GENERATED_BASELINE {
        let committed = gate_rows(expected);
        let generated = gate_rows(GENERATED_BASELINE);
        let (newly_unreachable, stale) = baseline_drift(&committed, &generated);
        panic!(
            "FFI reachability baseline drifted: {} new rows, {} stale rows\nnew:\n{}\nstale:\n{}",
            newly_unreachable.len(),
            stale.len(),
            preview(&newly_unreachable),
            preview(&stale)
        );
    }
}

#[test]
fn committed_reachability_baseline_is_exact_and_byte_identical() {
    let Some(delta) = HOST_BASELINE_DELTA else {
        assert_baseline(COMMITTED_BASELINE);
        return;
    };
    let (summary, removals) = delta.split_once('\n').unwrap();
    let mut removals: BTreeSet<_> = removals.lines().collect();
    let mut expected = String::with_capacity(COMMITTED_BASELINE.len());
    for line in COMMITTED_BASELINE.lines() {
        let line = if line.starts_with("summary|") {
            summary
        } else if removals.remove(line) {
            continue;
        } else {
            line
        };
        expected.push_str(line);
        expected.push('\n');
    }
    assert!(
        removals.is_empty(),
        "stale host baseline delta: {removals:?}"
    );
    assert_baseline(&expected);
}

#[test]
fn gate_rejects_both_new_unreachable_and_stale_baseline_rows() {
    let generated = gate_rows(GENERATED_BASELINE);
    let first = generated
        .iter()
        .find(|row| row.starts_with("unreachable|"))
        .expect("unreachable baseline row")
        .clone();

    let mut missing_current_row = generated.clone();
    assert!(missing_current_row.remove(&first));
    let (newly_unreachable, stale) = baseline_drift(&missing_current_row, &generated);
    assert_eq!(newly_unreachable, [first]);
    assert!(stale.is_empty());

    let stale_row = "unreachable|flight_removed_stale_fixture|*const RemovedCarrier".to_string();
    let mut stale_baseline = generated.clone();
    assert!(stale_baseline.insert(stale_row.clone()));
    let (newly_unreachable, stale) = baseline_drift(&stale_baseline, &generated);
    assert!(newly_unreachable.is_empty());
    assert_eq!(stale, [stale_row]);
}

#[derive(Debug)]
struct FunctionRow<'a> {
    kind: &'a str,
    classification: &'a str,
    blocker: &'a str,
}

fn function_rows() -> BTreeMap<&'static str, FunctionRow<'static>> {
    GENERATED_GRAPH
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('|');
            if fields.next()? != "function" {
                return None;
            }
            let name = fields.next()?;
            let kind = fields.next()?;
            let classification = fields.next()?;
            let blocker = fields.next()?;
            assert!(fields.next().is_none(), "malformed function row: {line}");
            Some((
                name,
                FunctionRow {
                    kind,
                    classification,
                    blocker,
                },
            ))
        })
        .collect()
}

fn edge_rows(edge: &str, function: &str) -> BTreeSet<&'static str> {
    GENERATED_GRAPH
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('|');
            (fields.next()? == edge && fields.next()? == function).then(|| fields.next().unwrap())
        })
        .collect()
}

#[test]
fn carrier_graph_preserves_thin_fat_raw_and_policy_distinctions() {
    let functions = function_rows();
    assert!(
        functions.len() > 7_000,
        "every emitted C function is classified"
    );

    assert_eq!(
        edge_rows("produce", "flight_create_sprite"),
        ["Box<FlightNode>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("consume", "flight_add_node_child"),
        ["Box<FlightNode>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_add_node_child"),
        ["Box<FlightNode>"].into_iter().collect()
    );
    assert_eq!(
        functions["flight_add_node_child"].classification,
        "reachable"
    );
    assert_eq!(functions["flight_add_node_child"].blocker, "-");
    assert_eq!(
        edge_rows("consume", "flight_add_node_children"),
        ["Box<FlightNode>", "Box<FlightNodeArray>"]
            .into_iter()
            .collect(),
        "a node slice consumes only the shared node and node-array carriers"
    );
    // The slice is an `Option`, so its carrier is optional coverage rather than a blocker.
    assert_eq!(
        edge_rows("optional", "flight_resolve_color_adjustments_color_matrix"),
        ["Box<flight_sdk::Ref<dyn flight_sdk::Adjustment>>"]
            .into_iter()
            .collect(),
        "a c_void handle slice retains the exact dynamic trait carrier"
    );

    let node2d_accessors: Vec<_> = functions
        .iter()
        .filter(|(name, _)| {
            (name.starts_with("flight_get_node2d_")
                || name.starts_with("flight_set_node2d_")
                || **name == "flight_has_node2d_blend_mode")
                && **name != "flight_get_node2d_overlap_rectangle"
        })
        .collect();
    assert_eq!(node2d_accessors.len(), 31);
    assert!(node2d_accessors.iter().all(|(name, row)| {
        if matches!(
            **name,
            "flight_set_node2d_material" | "flight_set_node2d_material_data"
        ) {
            row.kind == "surface"
                && row.classification == "unreachable"
                && row
                    .blocker
                    .starts_with("Box<flight_sdk::Ref<dyn flight_sdk::Material")
        } else {
            row.kind == "surface" && row.classification == "reachable" && row.blocker == "-"
        }
    }));

    // Item C: the per-payload connect wrappers produce an owned SignalConnection, so its
    // operations left the unreachable census.
    let node3d_accessors: Vec<_> = functions
        .iter()
        .filter(|(name, _)| {
            name.starts_with("flight_get_node3d_") || name.starts_with("flight_set_node3d_")
        })
        .collect();
    // Root-census discovery adds the SDK's get_node3d_signals, get_node3d_world_alpha,
    // get_node3d_world_bounds and set_node3d_look_at beside the 25 field accessors, and the
    // NODE3D_KIND constant projects to flight_get_node3d_kind.
    assert_eq!(
        node3d_accessors.len(),
        30,
        "the canonical invalidating alpha setter and raw alpha field setter are distinct surfaces"
    );
    // get_node3d_world_alpha borrows a Scene3DAppearanceState nothing produces yet; the root
    // census lists it as an actionable unreachable carrier. Every other accessor is reachable.
    assert!(node3d_accessors.iter().all(|(name, row)| {
        if name.to_string() == "flight_get_node3d_world_alpha" {
            return row.classification == "unreachable"
                && row.blocker == "*mut flight_sdk::Scene3DAppearanceState";
        }
        row.kind == "surface" && row.classification == "reachable" && row.blocker == "-"
    }));

    assert_eq!(
        edge_rows("consume", "flight_get_clock_elapsed"),
        ["Box<flight_sdk::Ref<flight_sdk::Clock>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        functions["flight_get_clock_elapsed"].classification,
        "reachable"
    );

    for function in [
        "flight_disconnect_signal_connection",
        "flight_pause_signal_connection",
        "flight_resume_signal_connection",
    ] {
        assert_eq!(functions[function].classification, "reachable");
        assert_eq!(functions[function].blocker, "-");
    }
    assert!(
        edge_rows("produce", "flight_connect_unit_signal")
            .contains("Box<flight_sdk::SignalConnection>")
    );

    // A nullable parameter never blocks: `set_interaction_connect_guard(NULL)` clears the guard,
    // so the call is reachable while the guard carrier is reported as optional coverage.
    assert_eq!(
        functions["flight_set_interaction_connect_guard"].classification,
        "reachable"
    );
    assert!(GENERATED_GRAPH.lines().any(|line| line
        == "optional|flight_set_interaction_connect_guard|*const flight_sdk::InteractionConnectGuard"));

    assert!(GENERATED_BASELINE.contains(
        "policy|host_capability|feature-gated native host crates supply borrowed Host*Capability carriers"
    ));
}

#[test]
fn bitmap_view_produces_the_texture_source_handle_that_texture_assignment_requires() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("consume", "flight_bitmap_as_texture_source"),
        ["Box<flight_sdk::Ref<flight_sdk::Bitmap>>"]
            .into_iter()
            .collect()
    );
    assert_eq!(
        edge_rows("produce", "flight_bitmap_as_texture_source"),
        ["Box<flight_sdk::TextureSourceRef>"].into_iter().collect()
    );
    for function in [
        "flight_bitmap_as_texture_source",
        "flight_set_texture_source__texture",
        "flight_free_texture_source_ref",
    ] {
        assert_eq!(functions[function].classification, "reachable");
        assert_eq!(functions[function].blocker, "-");
    }
    assert_eq!(
        edge_rows("consume", "flight_set_texture_source__texture"),
        [
            "Box<flight_sdk::Ref<flight_sdk::Texture>>",
            "Box<flight_sdk::TextureSourceRef>",
        ]
        .into_iter()
        .collect()
    );
    for function in [
        "flight_bitmap_as_texture_source",
        "flight_set_texture_source__texture",
        "flight_free_texture_source_ref",
    ] {
        assert!(
            !GENERATED_BASELINE.contains(&format!("unreachable|{function}|")),
            "{function} remained unreachable"
        );
    }
}

#[test]
fn provisional_wgpu_host_carriers_reach_the_declared_render_sequence() {
    let expected_seeds = [
        "*const flight_sdk::SurfaceRef",
        "*const flight_sdk::WgpuDevice",
        "*const flight_sdk::WgpuRenderTarget",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    for report in [GENERATED_GRAPH, GENERATED_BASELINE] {
        let seeds = report
            .lines()
            .filter_map(|line| line.strip_prefix("seed|provisional_wgpu_host|"))
            .collect::<BTreeSet<_>>();
        assert_eq!(seeds, expected_seeds);
        assert!(report.contains(
            "policy|provisional_wgpu_host|native hosts must supply the borrowed WGPU device, abstract render target and surface carriers"
        ));
    }

    let functions = function_rows();
    assert_eq!(
        functions["flight_create_wgpu_scene_2d_render_proxies"].classification,
        "reachable"
    );
    for function in [
        "flight_create_wgpu_render_state",
        "flight_register_wgpu_standard_material",
        "flight_register_standard_wgpu_texture_resolvers",
        "flight_register_wgpu_scene2d_render_preset",
        "flight_prepare_wgpu_scene_2d_render",
        "flight_begin_wgpu_render_pass",
        "flight_render_wgpu_scene2d",
        "flight_end_wgpu_render_pass",
        "flight_submit_wgpu_frame",
        "flight_create_wgpu_screen_render_target",
        "flight_end_wgpu_screen_render_target_frame",
        "flight_sync_wgpu_screen_render_target_extent",
        "flight_destroy_wgpu_render_state",
        "flight_create_wgpu_offscreen_render_state",
    ] {
        // A host feature produces the provisional carriers, so the sequence is reachable outright.
        let (classification, blocker) =
            if cfg!(any(feature = "host-headless", feature = "host-winit")) {
                ("reachable", "-")
            } else {
                ("policy-exempt", "provisional_wgpu_host")
            };
        assert_eq!(
            functions[function].classification, classification,
            "{function} must join the provisional host fixed point"
        );
        assert_eq!(functions[function].blocker, blocker);
    }

    assert!(
        edge_rows("consume", "flight_create_wgpu_render_state")
            .contains("*const flight_sdk::WgpuDevice")
    );
    assert!(
        edge_rows("consume", "flight_begin_wgpu_render_pass")
            .contains("*const flight_sdk::WgpuRenderTarget")
    );
    assert!(
        edge_rows("consume", "flight_create_wgpu_screen_render_target")
            .contains("*const flight_sdk::SurfaceRef")
    );
    assert!(
        edge_rows("produce", "flight_create_wgpu_screen_render_target")
            .contains("Box<flight_sdk::WgpuScreenRenderTarget>")
    );
}

#[test]
fn nested_alias_carriers_join_the_real_fixed_point() {
    let functions = function_rows();
    assert_eq!(
        edge_rows("produce", "flight_get_effect_kinds"),
        ["Box<Vec<String>>"].into_iter().collect()
    );
    assert_eq!(
        edge_rows(
            "consume",
            "flight_get_skeleton_2d_animation_target_binder_kinds"
        ),
        [
            // The registry now has a caller-owned producer, so its borrowed parameter joins the
            // fixed point through that owned Box carrier rather than remaining a raw blocker.
            "Box<flight_sdk::Skeleton2DAnimationTargetBinderRegistry>",
            "Box<Vec<String>>",
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(
        functions["flight_get_skeleton_2d_animation_target_binder_kinds"].blocker,
        "-"
    );
    assert!(!GENERATED_GRAPH.contains("Box<Vec<flight_sdk::Kind>>"));
}

#[test]
fn graph_and_baseline_have_one_stable_classification_per_surface_wrapper() {
    let functions = function_rows();
    let surface: BTreeSet<_> = functions
        .iter()
        .filter(|(_, row)| row.kind == "surface")
        .map(|(name, _)| *name)
        .collect();
    let unreachable: BTreeSet<_> = GENERATED_BASELINE
        .lines()
        .filter_map(|line| line.strip_prefix("unreachable|")?.split('|').next())
        .collect();
    let exempt: BTreeSet<_> = GENERATED_BASELINE
        .lines()
        .filter_map(|line| line.strip_prefix("exempt|")?.split('|').next())
        .collect();
    assert!(unreachable.is_subset(&surface));
    assert!(exempt.is_subset(&surface));
    assert!(unreachable.is_disjoint(&exempt));
    assert!(surface.iter().all(|name| {
        matches!(
            functions[name].classification,
            "reachable" | "policy-exempt" | "unreachable"
        )
    }));
}

// The headless host lends the device, surface and render target that the default library can
// only assume a native host supplies. With it, every function the default baseline exempts under
// that provisional policy is reachable outright, the full render sequence among them, and no
// function becomes unreachable that was not before.
#[cfg(feature = "host-headless")]
#[test]
fn headless_host_feature_produces_the_provisional_wgpu_host_carriers() {
    let rows = |report: &str, kind: &str| -> BTreeSet<String> {
        return report
            .lines()
            .filter_map(|line| line.strip_prefix(kind))
            .map(|row| row.split('|').next().unwrap().to_string())
            .collect();
    };
    let provisional = |report: &str| -> BTreeSet<String> {
        return report
            .lines()
            .filter_map(|line| line.strip_prefix("exempt|"))
            .filter(|row| row.contains("|provisional_wgpu_host|"))
            .map(|row| row.split('|').next().unwrap().to_string())
            .collect();
    };
    let default_unreachable = rows(DEFAULT_BASELINE, "unreachable|");
    let hosted_unreachable = rows(COMMITTED_BASELINE, "unreachable|");
    let added: Vec<_> = hosted_unreachable
        .difference(&default_unreachable)
        .collect();
    assert!(
        added.is_empty(),
        "newly unreachable with the host: {added:?}"
    );
    let assumed = provisional(DEFAULT_BASELINE);
    assert!(assumed.len() > 100, "the provisional policy became vacuous");
    assert!(
        provisional(COMMITTED_BASELINE).is_empty(),
        "a function still relies on the provisional host policy"
    );
    let reachable: BTreeSet<String> = GENERATED_GRAPH
        .lines()
        .filter_map(|line| line.strip_prefix("function|"))
        .filter(|row| row.contains("|reachable|"))
        .map(|row| row.split('|').next().unwrap().to_string())
        .collect();
    // The surface verbs also take the resize and display capabilities, which only a windowed host
    // fills; with the surface produced they stay exempt under that policy alone.
    let host_capability: BTreeSet<String> = COMMITTED_BASELINE
        .lines()
        .filter_map(|line| line.strip_prefix("exempt|"))
        .filter(|row| row.contains("|host_capability|"))
        .map(|row| row.split('|').next().unwrap().to_string())
        .collect();
    let unresolved: Vec<_> = assumed
        .iter()
        .filter(|name| !reachable.contains(*name) && !host_capability.contains(*name))
        .collect();
    assert!(
        unresolved.is_empty(),
        "provisionally exempt and still unreachable: {unresolved:?}"
    );
    for function in [
        "flight_attach_window_render_state",
        "flight_resize_surface",
        "flight_set_surface_display_size",
    ] {
        assert!(host_capability.contains(function), "{function}");
    }
    for function in [
        "flight_create_wgpu_render_state",
        "flight_register_wgpu_scene2d_render_preset",
        "flight_prepare_wgpu_scene_2d_render",
        "flight_begin_wgpu_render_pass",
        "flight_render_wgpu_scene2d",
        "flight_end_wgpu_render_pass",
        "flight_submit_wgpu_frame",
        "flight_create_wgpu_screen_render_target",
        "flight_create_bitmap_from_headless_screen_render_target",
    ] {
        assert!(
            reachable.contains(function),
            "{function} is not reachable with the host"
        );
    }
    let produced: BTreeSet<(String, String)> = GENERATED_GRAPH
        .lines()
        .filter_map(|line| line.strip_prefix("produce|"))
        .filter_map(|row| row.split_once('|'))
        .map(|(name, carrier)| (name.to_string(), carrier.to_string()))
        .collect();
    for (producer, carrier) in [
        ("flight_create_headless_host", "Box<FfiHeadlessHostHandle>"),
        (
            "flight_create_headless_host_surface",
            "*const flight_sdk::SurfaceRef",
        ),
        (
            "flight_create_headless_host_render_target",
            "*const flight_sdk::WgpuRenderTarget",
        ),
        (
            "flight_get_headless_host_wgpu_device",
            "*const flight_sdk::WgpuDevice",
        ),
        (
            "flight_get_headless_host_wgpu_capability",
            "*const flight_sdk::HostWgpuCapability",
        ),
    ] {
        assert!(
            produced.contains(&(producer.to_string(), carrier.to_string())),
            "{producer} does not produce {carrier}"
        );
    }
}
