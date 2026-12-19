//! The explicit backend instantiation table: exactly the declared wgpu 2D render instantiations,
//! their proxy carrier and the per-backend node-renderer registrars reach the header and the
//! HashLink shim, each generic call names its concrete backend, and the census keeps them apart from
//! scanned source decisions.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

fn assert_line(text: &str, line: &str) {
    assert!(
        text.lines().any(|candidate| candidate == line),
        "missing generated line:\n{line}"
    );
}

#[test]
fn declares_exactly_the_wgpu_scene_2d_render_pair_and_proxy_carrier() {
    let header = generated("flight_ffi.h");
    for line in [
        "bool flight_prepare_wgpu_scene_2d_render(void * arg0, void * arg1, const FlightNode * arg2);",
        "void flight_destroy_wgpu_scene_2d_render(void * arg0, void * arg1);",
        "void flight_dispose_wgpu_scene_2d_render(void * arg0, void * arg1, const FlightNode * arg2);",
        "/* Caller owns the return value; call flight_free_wgpu_scene_2d_render_proxies when done. */",
        "void * flight_create_wgpu_scene_2d_render_proxies(void);",
        "void flight_free_wgpu_scene_2d_render_proxies(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    let declared: Vec<&str> = header
        .lines()
        .filter(|line| line.contains("wgpu_scene_2d_render"))
        .filter(|line| !line.starts_with("/*"))
        .collect();
    assert_eq!(declared.len(), 5, "{declared:#?}");
    for internal in [
        "get_or_create_render_proxy_2d",
        "create_render_proxy_2d",
        "flight_prepare_scene_2d_render(",
        "flight_destroy_render_state(",
    ] {
        assert!(
            !header.contains(internal),
            "{internal} must stay undeclared"
        );
    }
}

#[test]
fn reaches_the_hashlink_shim() {
    let shim = generated("flight_hl.c");
    for line in [
        "DEFINE_PRIM(_BOOL, flight_prepare_wgpu_scene_2d_render, _BYTES _BYTES _BYTES);",
        "DEFINE_PRIM(_VOID, flight_destroy_wgpu_scene_2d_render, _BYTES _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_wgpu_scene_2d_render_proxies, _NO_ARG);",
        "DEFINE_PRIM(_VOID, flight_free_wgpu_scene_2d_render_proxies, _BYTES);",
    ] {
        assert_line(&shim, line);
    }
}

#[test]
fn calls_each_generic_with_its_explicit_backend() {
    let wrappers = generated("ffi_generated.rs");
    for call in [
        "    return flight_sdk::prepare_scene_2d_render::<flight_sdk::WgpuRenderState>(",
        "    flight_sdk::destroy_render_state::<flight_sdk::WgpuRenderState>(",
    ] {
        assert_eq!(
            wrappers
                .lines()
                .filter(|line| line.starts_with(call))
                .count(),
            1,
            "{call}"
        );
    }
    assert_line(
        &wrappers,
        "    let carrier: flight_sdk::RenderProxies2D<flight_sdk::WgpuRenderState> = Default::default();",
    );
}

#[test]
fn reports_declared_instantiations_outside_the_source_census() {
    let stats = generated("ffi_stats.txt");
    let summary = stats
        .lines()
        .find_map(|line| line.strip_prefix("FFI declared instantiations: "))
        .expect("declared instantiation summary");
    let (table, summary) = summary.split_once(" table wrappers, ").unwrap();
    let (derived, carriers) = summary.split_once(" derived wrappers, ").unwrap();
    assert!(table.parse::<usize>().unwrap() >= 22);
    assert!(derived.parse::<usize>().unwrap() >= 74);
    // The `host-canvas` scan adds the canvas render state's proxy carrier.
    let expected_carriers = if cfg!(feature = "host-canvas") { 2 } else { 1 };
    assert_eq!(carriers, format!("{expected_carriers} carriers"));
    for line in [
        "  declared: flight_explain_wgpu_scene_3d_pipeline_coverage = flight-render::explain_scene_3d_pipeline_coverage<S = WgpuRenderState, T = WgpuMaterialRenderer>",
        "  declared: flight_get_entity_uid = flight-entity|get_entity_uid over FlightNode as dyn Entity",
        "  declared: flight_has_entity_runtime = flight-entity|has_entity_runtime over FlightNode as dyn Entity",
        "  declared: flight_set_entity_uid = flight-entity|set_entity_uid over FlightNode as dyn Entity",
        "  declared: flight_strip_entity_runtime = flight-entity|strip_entity_runtime over FlightNode as dyn Entity",
        "  declared: flight_prepare_wgpu_scene_3d_render = flight-render::prepare_scene_3d_render<S = WgpuRenderState>",
        "  declared: flight_register_gl_node_renderer = flight-render::register_node_renderer<S = GlRenderState>",
        "  declared: flight_register_wgpu_node_renderer = flight-render::register_node_renderer<S = WgpuRenderState>",
        "  declared: flight_prepare_wgpu_scene_2d_render = flight-render::prepare_scene_2d_render<S = WgpuRenderState>",
        "  declared: flight_destroy_wgpu_scene_2d_render = flight-render::destroy_render_state<S = WgpuRenderState>",
        "  declared: flight_create_wgpu_scene_2d_render_proxies / flight_free_wgpu_scene_2d_render_proxies = RenderProxies2D<WgpuRenderState>",
        "  declared: flight_complete_timer_tween = flight-tween::complete_tween<T = TimerTarget>",
        "  declared: flight_pick_number = flight-math::pick<T = f64>",
        "  declared: flight_concat_tilemap_format_kind_map = flight-registry::concat_kind_map<T = TilemapFormatEntry>",
        "  declared: flight_get_tileset_format_kind_map_keys = flight-registry::get_kind_map_keys<T = TilesetFormatEntry>",
    ] {
        assert_line(&stats, line);
    }
    if cfg!(feature = "host-canvas") {
        for line in [
            "  declared: flight_prepare_canvas_scene_2d_render = flight-render::prepare_scene_2d_render<S = CanvasRenderState>",
            "  declared: flight_create_canvas_scene_2d_render_proxies / flight_free_canvas_scene_2d_render_proxies = RenderProxies2D<CanvasRenderState>",
        ] {
            assert_line(&stats, line);
        }
    }
}

#[test]
fn projects_generic_entity_construction_through_owned_samplers() {
    let header = generated("flight_ffi.h");
    for line in [
        "uint64_t flight_get_sampler_entity_id(void * arg0);",
        "void * flight_allocate_sampler_entity(void);",
        "void * flight_clone_sampler_entity(void * arg0);",
        "void * flight_create_guarded_sampler_entity(void * arg0 /* ownership transferred; do not use or free after call */);",
    ] {
        assert_line(&header, line);
    }

    let wrappers = generated("ffi_generated.rs");
    for call in [
        "flight_sdk::allocate_entity::<flight_sdk::Sampler>()",
        "flight_sdk::clone_entity::<flight_sdk::Sampler>(sampler)",
        "flight_sdk::create_guarded_entity::<flight_sdk::Sampler>(sampler)",
    ] {
        assert!(
            wrappers.contains(call),
            "missing exact generic call: {call}"
        );
    }

    let graph = generated("ffi_reachability_graph.tsv");
    for operation in ["allocate", "clone", "create_guarded"] {
        assert!(graph.contains(&format!(
            "function|flight_{operation}_sampler_entity|surface|reachable|-"
        )));
    }
}

// The prepared 3D list borrows the state that reuses it, so it crosses as an owned snapshot under the
// state claim: the wrapper returns the list C frees, and the list has readers but no setters.
#[test]
fn crosses_prepare_scene_3d_render_as_an_owned_read_only_snapshot() {
    let header = generated("flight_ffi.h");
    for line in [
        "/* Caller owns the return value; call flight_free_scene3_drender_list when done. */",
        "void * flight_prepare_wgpu_scene_3d_render(void * arg0, const FlightNode * arg1, void * arg2, void * arg3, double arg4);",
        "size_t flight_get_scene3_drender_list_mesh_count(void * arg0);",
        "void * flight_get_scene3_drender_list_lights(void * arg0);",
        "void * flight_get_scene3_drender_list_view_projection(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    assert!(!header.contains("flight_set_scene3_drender_list_"));
    let wrappers = generated("ffi_generated.rs");
    assert!(wrappers.contains(
        "    let Some(_bracket_state_claim) = ffi_claim_wgpu_render_state(state, true) else { return std::ptr::null_mut(); };\n    if !crate::owned_carrier::accepts(state, false) { return std::ptr::null_mut(); }\n    if state.is_null() { return std::ptr::null_mut(); }\n    let Some(ffi_node_scene)"
    ));
    assert!(wrappers.contains(
        "    return ffi_snapshot_prepare_scene_3d_render::<flight_sdk::WgpuRenderState>(unsafe { &mut *state },"
    ));
    // The glue contains an SDK panic and returns NULL rather than unwinding into C.
    assert!(
        wrappers
            .contains("let snapshot = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {")
    );
}

// Each backend's node-renderer registrar is the generic `register_node_renderer` at that backend's
// state, taking the state, a C string kind and a borrowed renderer handle typed for the backend.
#[test]
fn declares_one_node_renderer_registrar_per_backend() {
    let header = generated("flight_ffi.h");
    for line in [
        "void flight_register_gl_node_renderer(void * arg0, const char * arg1, const FlightBuiltinGlNodeRenderer * arg2);",
        "void flight_register_wgpu_node_renderer(void * arg0, const char * arg1, const FlightBuiltinWgpuNodeRenderer * arg2);",
    ] {
        assert_line(&header, line);
    }
    let shim = generated("flight_hl.c");
    for line in [
        "DEFINE_PRIM(_VOID, flight_register_gl_node_renderer, _BYTES _BYTES _ABSTRACT(FlightBuiltinGlNodeRenderer));",
        "DEFINE_PRIM(_VOID, flight_register_wgpu_node_renderer, _BYTES _BYTES _ABSTRACT(FlightBuiltinWgpuNodeRenderer));",
    ] {
        assert_line(&shim, line);
    }
    let wrappers = generated("ffi_generated.rs");
    for (state, family, borrowed) in [
        ("GlRenderState", "gl", "FfiBuiltinGlNodeRenderer"),
        ("WgpuRenderState", "wgpu", "FfiBuiltinWgpuNodeRenderer"),
    ] {
        assert_line(
            &wrappers,
            &format!(
                "pub unsafe extern \"C\" fn flight_register_{family}_node_renderer(state: *mut flight_sdk::{state}, kind: *const std::ffi::c_char, renderer: *const {borrowed}) {{"
            ),
        );
        assert_eq!(
            wrappers
                .lines()
                .filter(|line| line.starts_with(&format!(
                    "    flight_sdk::register_node_renderer::<flight_sdk::{state}>("
                )))
                .count(),
            1,
            "{state}"
        );
        assert!(wrappers.contains(&format!(
            "    let Some(renderer) = ffi_resolve_{family}_node_renderer(renderer) else {{"
        )));
    }
    assert!(!wrappers.contains("renderer as *const flight_sdk::NodeRenderer"));
}

// Every public function generic over one `S: RenderState` projects onto each backend state that
// crosses the ABI, named with the backend after its verb, and reaches the header and HashLink shim.
// GL states exist only as SDL GL host tokens, so the GL instantiations stay out of builds without
// that host.
#[test]
fn projects_render_state_generics_onto_each_backend_state() {
    let header = generated("flight_ffi.h");
    for line in [
        "bool flight_are_wgpu_color_adjustments_enabled(void * arg0);",
        "void flight_enable_wgpu_color_adjustments(void * arg0);",
        "void flight_register_wgpu_blur_effect_padding_resolver(void * arg0);",
        "void flight_register_wgpu_render_cache_node_renderer(void * arg0, const FlightBuiltinWgpuNodeRenderer * arg1);",
        "void flight_compute_wgpu_effect_padding(void * arg0, void * arg1, const void * const * arg2, size_t arg3);",
        "void * flight_explain_wgpu_render_registries_misses(void * arg0);",
        "/* Caller owns the return value; call flight_free_render_registry_signals when done. */",
        "void * flight_enable_wgpu_render_registry_signals(void * arg0);",
        "void flight_free_render_registry_signals(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    let shim = generated("flight_hl.c");
    for line in [
        "DEFINE_PRIM(_BOOL, flight_are_wgpu_color_adjustments_enabled, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_register_wgpu_blur_effect_padding_resolver, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_register_wgpu_render_cache_node_renderer, _BYTES _ABSTRACT(FlightBuiltinWgpuNodeRenderer));",
        "DEFINE_PRIM(_BYTES, flight_enable_wgpu_render_registry_signals, _BYTES);",
    ] {
        assert_line(&shim, line);
    }
    let wrappers = generated("ffi_generated.rs");
    for call in [
        "flight_sdk::are_color_adjustments_enabled::<flight_sdk::WgpuRenderState>(",
        "flight_sdk::register_blur_effect_padding_resolver::<flight_sdk::WgpuRenderState>(",
        "flight_sdk::compute_effect_padding::<flight_sdk::WgpuRenderState>(",
    ] {
        assert_eq!(wrappers.matches(call).count(), 1, "{call}");
    }
    if cfg!(feature = "host-sdl") {
        for line in [
            "bool flight_are_gl_color_adjustments_enabled(void * arg0);",
            "void flight_enable_gl_color_adjustments(void * arg0);",
            "void flight_register_gl_blur_effect_padding_resolver(void * arg0);",
            "void flight_register_gl_render_cache_node_renderer(void * arg0, const FlightBuiltinGlNodeRenderer * arg1);",
            "void flight_compute_gl_effect_padding(void * arg0, void * arg1, const void * const * arg2, size_t arg3);",
            "void * flight_explain_gl_render_registries_misses(void * arg0);",
            "void * flight_enable_gl_render_registry_signals(void * arg0);",
        ] {
            assert_line(&header, line);
        }
        for line in [
            "DEFINE_PRIM(_BOOL, flight_are_gl_color_adjustments_enabled, _BYTES);",
            "DEFINE_PRIM(_VOID, flight_register_gl_blur_effect_padding_resolver, _BYTES);",
            "DEFINE_PRIM(_VOID, flight_register_gl_render_cache_node_renderer, _BYTES _ABSTRACT(FlightBuiltinGlNodeRenderer));",
            "DEFINE_PRIM(_BYTES, flight_enable_gl_render_registry_signals, _BYTES);",
        ] {
            assert_line(&shim, line);
        }
        for call in [
            "flight_sdk::are_color_adjustments_enabled::<flight_sdk::GlRenderState>(",
            "flight_sdk::register_blur_effect_padding_resolver::<flight_sdk::GlRenderState>(",
            "flight_sdk::compute_effect_padding::<flight_sdk::GlRenderState>(",
        ] {
            assert_eq!(wrappers.matches(call).count(), 1, "{call}");
        }
    } else {
        assert!(
            !header.contains("flight_are_gl_color_adjustments_enabled"),
            "GL instantiations need the SDL GL host that resolves GL state tokens"
        );
    }
    let stats = generated("ffi_stats.txt");
    assert_line(
        &stats,
        "  declared: flight_register_wgpu_blur_effect_padding_resolver = flight-effects::register_blur_effect_padding_resolver<S = WgpuRenderState>",
    );
    assert_line(
        &stats,
        "  declared: flight_register_wgpu_node_renderers = flight-render::register_node_renderers<S = WgpuRenderState> over built-in handle arrays",
    );
    assert_line(
        &header,
        "void flight_register_wgpu_node_renderers(void * arg0, const char * const * arg1, const FlightBuiltinWgpuNodeRenderer * const * arg2, size_t arg3);",
    );
    assert_line(
        &stats,
        "  declared: flight_register_wgpu_render_cache_node_renderer = flight-render::register_render_cache_node_renderer<S = WgpuRenderState>",
    );
    let signature = "pub unsafe extern \"C\" fn flight_register_wgpu_render_cache_node_renderer(state: *mut flight_sdk::WgpuRenderState, renderer: *const FfiBuiltinWgpuNodeRenderer) {";
    let registrar = &wrappers[wrappers.find(signature).unwrap()..];
    let claim = registrar
        .find("let Some(_bracket_state_claim) = ffi_claim_wgpu_render_state(state, true)")
        .unwrap();
    let resolve = registrar
        .find("let Some(renderer) = ffi_resolve_wgpu_node_renderer(renderer) else {")
        .unwrap();
    let call = registrar
        .find("flight_sdk::register_render_cache_node_renderer::<flight_sdk::WgpuRenderState>")
        .unwrap();
    assert!(claim < resolve && resolve < call);
    assert!(
        !wrappers
            .contains("renderer as *const flight_sdk::NodeRenderer<flight_sdk::WgpuRenderState>")
    );
    assert!(header.contains("The renderer remains a borrowed static owned by the SDK."));
    assert!(header.contains("another call on any thread holds state"));
}

// A public function generic over one node trait, using it only through one `&Ref<T>` parameter,
// crosses once over a FlightNode and dispatches on the node's concrete type to every implementer the
// scanned crates declare, directly or through an implementing macro; other kinds take the failure
// path, and a `&dyn Node` input aliasing the dispatched node is refused before it is locked.
#[test]
fn dispatches_node_trait_generics_over_every_implementer() {
    let header = generated("flight_ffi.h");
    for line in [
        "void flight_append_shape_line_to(const FlightNode * arg0, double arg1, double arg2);",
        "void flight_clear_shape_commands(const FlightNode * arg0);",
        "void flight_copy_shape_commands(const FlightNode * arg0, const FlightNode * arg1);",
    ] {
        assert_line(&header, line);
    }
    let shim = generated("flight_hl.c");
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_append_shape_line_to, _BYTES _F64 _F64);",
    );
    let wrappers = generated("ffi_generated.rs");
    for line in [
        "    if let Some(node_shape) = ffi_node_concrete::<flight_sdk::MorphShape>(ffi_node_shape) {",
        "    } else if let Some(node_shape) = ffi_node_concrete::<flight_sdk::Scale9Shape>(ffi_node_shape) {",
        "    } else if let Some(node_shape) = ffi_node_concrete::<flight_sdk::Shape>(ffi_node_shape) {",
        "        flight_sdk::append_shape_line_to(&node_shape, x, y);",
    ] {
        assert_line(&wrappers, line);
    }
    assert_eq!(
        wrappers
            .matches("        if std::ptr::addr_eq(std::sync::Arc::as_ptr(&arc_source), std::sync::Arc::as_ptr(&node_out)) { return; }")
            .count(),
        3,
        "each copy_shape_commands branch refuses an aliased source"
    );
    assert_line(
        &wrappers,
        "#[doc = \"flight-ffi contract|A node input that is the same node as out is refused without writing anything.\"]",
    );
    let stats = generated("ffi_stats.txt");
    assert_line(
        &stats,
        "  declared: flight_append_shape_line_to = flight-shape::append_shape_line_to<T: ShapeNode> over MorphShape | Scale9Shape | Shape",
    );
    assert_line(
        &stats,
        "  declared: flight_append_shape_path = flight-shape::append_shape_path<T: ShapeNode> over MorphShape | Scale9Shape | Shape",
    );
}

// Each implementer of an upcast trait crosses to an owned `Ref<dyn Trait>` handle released by the
// alias's free, and consumers of `&[EffectRef]` take arrays of those handles, never raw fat values.
#[test]
fn upcasts_effect_implementers_to_owned_effect_handles() {
    let header = generated("flight_ffi.h");
    for line in [
        "void * flight_upcast_blur_effect(void * arg0);",
        "void flight_free_effect_ref(void * arg0);",
        "void flight_compute_wgpu_effect_padding(void * arg0, void * arg1, const void * const * arg2, size_t arg3);",
        "int32_t flight_validate_effect_list(const void * const * arg0, size_t arg1, void * arg2, size_t arg3);",
    ] {
        assert_line(&header, line);
    }
    let shim = generated("flight_hl.c");
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_upcast_blur_effect, _BYTES);",
    );
    let wrappers = generated("ffi_generated.rs");
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_upcast_blur_effect(handle: *const flight_sdk::Ref<flight_sdk::BlurEffect>) -> *mut flight_sdk::EffectRef {",
    );
    assert!(!wrappers.contains("effects_ptr: *const flight_sdk::EffectRef,"));
    let stats = generated("ffi_stats.txt");
    assert!(
        stats
            .lines()
            .any(|line| line.starts_with("FFI dyn upcasts: Effect: ")
                && line.ends_with(" upcasts to EffectRef, released by flight_free_effect_ref")),
        "upcast report"
    );
}

// The effects render family uses caller-owned outputs and a borrowed EffectInput slice. C creates
// each output through an explicit lifecycle and supplies the input slice through one contiguous
// owned list, rather than fabricating Rust record or enum layouts.
#[test]
fn constructs_effect_output_and_input_carriers() {
    let header = generated("flight_ffi.h");
    for line in [
        "void * flight_create_effect_capture_geometry(void);",
        "void flight_free_effect_capture_geometry(void * arg0);",
        "void * flight_create_effect_defaults(void);",
        "size_t flight_get_effect_defaults_length(void * arg0);",
        "bool flight_has_effect_default(void * arg0, const char * arg1);",
        "void flight_free_effect_defaults(void * arg0);",
        "void * flight_create_effect_input_list(bool arg0, bool arg1, bool arg2, bool arg3);",
        "void * flight_get_effect_input_list_data(void * arg0);",
        "size_t flight_get_effect_input_list_length(void * arg0);",
        "void flight_free_effect_input_list(void * arg0);",
        "void * flight_create_effect_padding_explanation(void);",
        "void flight_free_effect_padding_explanation(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    let shim = generated("flight_hl.c");
    for line in [
        "DEFINE_PRIM(_BYTES, flight_create_effect_capture_geometry, _NO_ARG);",
        "DEFINE_PRIM(_BYTES, flight_create_effect_defaults, _NO_ARG);",
        "DEFINE_PRIM(_BYTES, flight_create_effect_input_list, _BOOL _BOOL _BOOL _BOOL);",
        "DEFINE_PRIM(_BYTES, flight_get_effect_input_list_data, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_effect_padding_explanation, _NO_ARG);",
    ] {
        assert_line(&shim, line);
    }
    let wrappers = generated("ffi_generated.rs");
    for line in [
        "pub extern \"C\" fn flight_create_effect_capture_geometry() -> *mut flight_sdk::EffectCaptureGeometry {",
        "pub extern \"C\" fn flight_create_effect_defaults() -> *mut flight_sdk::EffectDefaults {",
        "pub extern \"C\" fn flight_create_effect_input_list(hdr: bool, depth: bool, motion: bool, temporal: bool) -> *mut Vec<flight_sdk::EffectInput> {",
        "pub unsafe extern \"C\" fn flight_get_effect_input_list_data(inputs: *const Vec<flight_sdk::EffectInput>) -> *const flight_sdk::EffectInput {",
        "pub extern \"C\" fn flight_create_effect_padding_explanation() -> *mut flight_sdk::EffectPaddingExplanation {",
    ] {
        assert_line(&wrappers, line);
    }
}

#[test]
fn transfers_wgpu_targets_into_their_shared_handles() {
    let header = generated("flight_ffi.h");
    for line in [
        "void * flight_wgpu_screen_render_target_into_ref(void * arg0 /* ownership transferred; do not use or free after call */);",
        "bool flight_with_wgpu_screen_render_target(void * arg0, bool (*arg1)(void *, void *), void * arg2);",
        "void flight_destroy_wgpu_screen_render_target_ref(void * arg0);",
        "void flight_free_wgpu_screen_render_target_ref(void * arg0);",
        "void * flight_wgpu_texture_render_target_into_ref(void * arg0 /* ownership transferred; do not use or free after call */);",
        "void flight_destroy_wgpu_texture_render_target_ref(void * arg0);",
        "void flight_free_wgpu_texture_render_target_ref(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    let shim = generated("flight_hl.c");
    for line in [
        "DEFINE_PRIM(_BYTES, flight_wgpu_screen_render_target_into_ref, _BYTES);",
        "DEFINE_PRIM(_BOOL, flight_with_wgpu_screen_render_target, _BYTES _BYTES _BYTES);",
        "DEFINE_PRIM(_VOID, flight_destroy_wgpu_screen_render_target_ref, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_free_wgpu_screen_render_target_ref, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_wgpu_texture_render_target_into_ref, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_destroy_wgpu_texture_render_target_ref, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_free_wgpu_texture_render_target_ref, _BYTES);",
    ] {
        assert_line(&shim, line);
    }
    let wrappers = generated("ffi_generated.rs");
    for line in [
        "pub unsafe extern \"C\" fn flight_wgpu_screen_render_target_into_ref(target: *mut flight_sdk::WgpuScreenRenderTarget) -> *mut flight_sdk::Ref<flight_sdk::WgpuScreenRenderTarget> {",
        "pub unsafe extern \"C\" fn flight_with_wgpu_screen_render_target(",
        "pub unsafe extern \"C\" fn flight_destroy_wgpu_screen_render_target_ref(target: *const flight_sdk::Ref<flight_sdk::WgpuScreenRenderTarget>) {",
        "pub unsafe extern \"C\" fn flight_free_wgpu_screen_render_target_ref(target: *mut flight_sdk::Ref<flight_sdk::WgpuScreenRenderTarget>) {",
        "pub unsafe extern \"C\" fn flight_wgpu_texture_render_target_into_ref(target: *mut flight_sdk::WgpuTextureRenderTarget) -> *mut flight_sdk::Ref<flight_sdk::WgpuTextureRenderTarget> {",
        "pub unsafe extern \"C\" fn flight_destroy_wgpu_texture_render_target_ref(target: *const flight_sdk::Ref<flight_sdk::WgpuTextureRenderTarget>) {",
        "pub unsafe extern \"C\" fn flight_free_wgpu_texture_render_target_ref(target: *mut flight_sdk::Ref<flight_sdk::WgpuTextureRenderTarget>) {",
    ] {
        assert_line(&wrappers, line);
    }
    let graph = generated("ffi_reachability_graph.tsv");
    assert_line(
        &graph,
        "produce|flight_wgpu_screen_render_target_into_ref|Box<flight_sdk::Ref<flight_sdk::WgpuScreenRenderTarget>>",
    );
    assert!(
        graph.lines().any(|line| {
            line == "function|flight_create_bitmap_from_wgpu_screen_render_target|surface|reachable|-"
                || line == "function|flight_create_bitmap_from_wgpu_screen_render_target|surface|policy-exempt|provisional_wgpu_host"
        }),
        "screen capture did not join the real or provisional WGPU host fixed point"
    );
    assert_line(
        &generated("ffi_root_census.tsv"),
        "render-wgpu\tcreateBitmapFromWgpuScreenRenderTarget\tgenerated\t",
    );
    assert!(
        !generated("ffi_root_census_residual.tsv")
            .contains("render-wgpu\tcreateBitmapFromWgpuScreenRenderTarget\t"),
        "screen capture remains in the residual"
    );
}

#[cfg(feature = "host-sdl")]
#[test]
fn constructs_gl_scene3d_forward_light_outputs() {
    let header = generated("flight_ffi.h");
    for line in [
        "bool flight_append_scene3_dlights_point_light(void * arg0, void * arg1);",
        "void * flight_create_gl_scene_3d_forward_light_list(void);",
        "size_t flight_get_gl_scene3_dforward_light_list_mesh_point_count(void * arg0, size_t arg1);",
        "void flight_free_gl_scene3_dforward_light_list(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    let shim = generated("flight_hl.c");
    for line in [
        "DEFINE_PRIM(_BYTES, flight_create_gl_scene_3d_forward_light_list, _NO_ARG);",
        "DEFINE_PRIM(_VOID, flight_free_gl_scene3_dforward_light_list, _BYTES);",
    ] {
        assert_line(&shim, line);
    }
    let wrappers = generated("ffi_generated.rs");
    for line in [
        "pub unsafe extern \"C\" fn flight_append_scene3_dlights_point_light(lights: *mut flight_sdk::Scene3DLights, light: *const flight_sdk::PointLight) -> bool {",
        "pub unsafe extern \"C\" fn flight_create_gl_scene_3d_forward_light_list() -> *mut flight_sdk::GlScene3DForwardLightList {",
        "pub unsafe extern \"C\" fn flight_get_gl_scene3_dforward_light_list_mesh_point_count(lights: *const flight_sdk::GlScene3DForwardLightList, mesh_index: usize) -> usize {",
        "pub unsafe extern \"C\" fn flight_free_gl_scene3_dforward_light_list(ptr: *mut flight_sdk::GlScene3DForwardLightList) {",
    ] {
        assert_line(&wrappers, line);
    }
    let graph = generated("ffi_reachability_graph.tsv");
    assert_line(
        &graph,
        "produce|flight_create_gl_scene_3d_forward_light_list|Box<flight_sdk::GlScene3DForwardLightList>",
    );
    assert_line(
        &graph,
        "function|flight_prepare_gl_scene3d_forward_lights|surface|reachable|-",
    );
    assert_line(
        &generated("ffi_root_census.tsv"),
        "scene3d-gl\tprepareGlScene3DForwardLights\tgenerated\t",
    );
    assert!(
        !generated("ffi_root_census_residual.tsv")
            .contains("scene3d-gl\tprepareGlScene3DForwardLights\t"),
        "GL forward-light preparation remains in the residual"
    );
}

// The eight built-in shading modifiers are real producers of the open Modifier family. Each
// concrete handle upcasts to one independently owned ModifierRef, and the four public stack
// consumers take arrays of those handles rather than inaccessible Rust trait objects.
#[test]
fn upcasts_modifier_implementers_to_owned_modifier_handles() {
    let header = generated("flight_ffi.h");
    for implementer in [
        "animated_normal_modifier",
        "dissolve_modifier",
        "emissive_modifier",
        "env_reflect_modifier",
        "fog_modifier",
        "rim_modifier",
        "toon_modifier",
        "vertex_displace_modifier",
    ] {
        assert_line(
            &header,
            &format!("void * flight_upcast_{implementer}(void * arg0);"),
        );
        assert_line(
            &header,
            &format!("void flight_free_{implementer}_ref(void * arg0);"),
        );
        assert_line(
            &header,
            &format!("void flight_free_{implementer}(void * arg0);"),
        );
    }
    for line in [
        "void flight_free_modifier_ref(void * arg0);",
        "char * flight_get_modifier_define_key(const void * const * arg0, size_t arg1, void * arg2);",
        "void flight_get_unregistered_modifier_kinds(void * arg0, void * arg1, const void * const * arg2, size_t arg3);",
        "bool flight_is_modifier_stack_valid(void * arg0, const void * const * arg1, size_t arg2);",
        "void flight_order_modifier_stack(void * arg0, const void * const * arg1, size_t arg2);",
    ] {
        assert_line(&header, line);
    }
    let wrappers = generated("ffi_generated.rs");
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_upcast_animated_normal_modifier(handle: *const flight_sdk::Ref<flight_sdk::AnimatedNormalModifier>) -> *mut flight_sdk::ModifierRef {",
    );
    let stats = generated("ffi_stats.txt");
    assert_line(
        &stats,
        "FFI dyn upcasts: Modifier: 8 upcasts to ModifierRef, released by flight_free_modifier_ref",
    );
}

// A C caller holds a render view as its parts: each public backend resize seam whose target
// implements RenderViewTarget yields one stateless view resize that borrows all three for the call.
#[test]
fn lowers_render_view_resize_through_each_public_backend_seam() {
    let header = generated("flight_ffi.h");
    assert_line(
        &header,
        "bool flight_resize_wgpu_texture_render_view(void * arg0, void * arg1, void * arg2, double arg3, double arg4, double arg5);",
    );
    let shim = generated("flight_hl.c");
    assert_line(
        &shim,
        "DEFINE_PRIM(_BOOL, flight_resize_wgpu_texture_render_view, _BYTES _BYTES _BYTES _F64 _F64 _F64);",
    );
    let wrappers = generated("ffi_generated.rs");
    for line in [
        "    let Some(_bracket_state_claim) = ffi_claim_wgpu_render_state(state, true) else { return false; };",
        "        let mut view = flight_sdk::create_render_view::<flight_sdk::WgpuRenderState, flight_sdk::WgpuTextureRenderTarget>(render_state, render_target, render_viewport);",
        "            flight_sdk::resize_wgpu_texture_render_target(&*view_state, view_target, width, height, None);",
    ] {
        assert_line(&wrappers, line);
    }
    let stats = generated("ffi_stats.txt");
    assert_line(
        &stats,
        "FFI render view resize: flight_resize_wgpu_texture_render_view = flight-render::resize_render_view<WgpuRenderState, WgpuTextureRenderTarget> through flight-render-wgpu::resize_wgpu_texture_render_target",
    );
}

#[test]
fn debug_span_result_callback_covers_the_source_root() {
    let census = generated("ffi_root_census.tsv");
    let graph = generated("ffi_reachability_graph.tsv");
    assert!(
        census
            .lines()
            .any(|row| row == "debug\tmeasureDebugSpan\tgenerated\t")
    );
    assert!(
        graph
            .lines()
            .any(|row| row == "function|flight_measure_debug_span|surface|reachable|-")
    );
}
