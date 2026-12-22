//! Uses an explicitly prebuilt flight-ffi static library when configured, otherwise builds each
//! required variant once for a local run. It compiles each C program under `tests/c_consumer/`
//! against that archive and the `flight_ffi.h` header the build script writes to `OUT_DIR`,
//! warning-free, links the executable, and runs it. The C program owns the ABI assertions; this
//! harness owns acquiring the archive, linking, and reporting its output.
//!
//! The consumer is compiled strictly as C by the `cc` crate's compiler (honoring `CC`). The final
//! link is driven by rustc through a `#![no_main]` stub, so the target's native runtime libraries
//! come from rustc rather than a hand-maintained list. The test is compiled only for Linux (see
//! `tests/main.rs`), the one platform it has been run on.

use std::collections::HashMap;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

#[cfg(feature = "host-sdl")]
#[path = "sdl_gl_render_test.rs"]
mod sdl_gl_render_test;
#[cfg(feature = "host-sdl-services")]
#[path = "sdl_services_test.rs"]
mod sdl_services_test;
#[cfg(feature = "host-winit")]
#[path = "winit_window_test.rs"]
mod winit_window_test;

#[test]
fn thin_node_pointer_is_rejected_by_typed_flight_node_parameters() {
    if env!("FLIGHT_FFI_TARGET") != env!("FLIGHT_FFI_HOST") {
        eprintln!(
            "skipping the flight-ffi strict-C negative: it is built for {} and cannot run on host {}",
            env!("FLIGHT_FFI_TARGET"),
            env!("FLIGHT_FFI_HOST")
        );
        return;
    }

    let work_dir = Path::new(env!("OUT_DIR")).join("flight-ffi-thin-node-negative");
    fs::create_dir_all(&work_dir).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("c_consumer")
        .join("thin_node_must_not_compile.c");
    let object = work_dir.join("thin_node_must_not_compile.o");
    let _ = fs::remove_file(&object);

    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(&work_dir)
        .get_compiler();
    let mut compile = compiler.to_command();
    compile
        .args([
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
            "-Werror=incompatible-pointer-types",
        ])
        .arg(format!("-I{}", env!("OUT_DIR")))
        .arg("-c")
        .arg(&source)
        .arg("-o")
        .arg(&object);
    let rejected = compile.output().unwrap();
    let diagnostics = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        !rejected.status.success(),
        "strict C incorrectly accepted a fake thin node pointer"
    );
    assert!(
        diagnostics.contains("incompatible pointer type")
            || diagnostics.contains("incompatible-pointer-types"),
        "strict C failed for an unexpected reason:\n{diagnostics}"
    );
    assert!(
        diagnostics.contains("FlightNode"),
        "diagnostic did not identify the typed FlightNode boundary:\n{diagnostics}"
    );
}

#[test]
fn wgpu_function_values_are_distinct_opaque_c_types() {
    let Some(diagnostics) = z_strict_c_rejects("wgpu_function_value_must_not_compile.c") else {
        return;
    };
    for name in [
        "FlightWgpuEffectResolver",
        "FlightWgpuEffectRunner",
        "FlightWgpuShapeRasterizer",
        "FlightWgpuVelocityWriter",
    ] {
        assert!(
            diagnostics.contains(name),
            "strict C did not name the {name} boundary:\n{diagnostics}"
        );
    }
    for case in [
        "shape_rasterizer_slot_refuses_a_velocity_writer",
        "shape_rasterizer_free_refuses_a_runner",
    ] {
        assert!(
            diagnostics.contains(&format!("In function '{case}'")),
            "strict C accepted {case}:\n{diagnostics}"
        );
    }
}

#[test]
fn format_registries_are_distinct_opaque_c_types() {
    let Some(diagnostics) = z_strict_c_rejects("format_registry_must_not_compile.c") else {
        return;
    };
    for name in ["FlightTilemapRegistry", "FlightTilesetRegistry"] {
        assert!(
            diagnostics.contains(name),
            "strict C did not name the {name} boundary:\n{diagnostics}"
        );
    }
    // Every case is rejected on its own, including a registry result of the other entry type.
    for case in [
        "tilemap_lookup_refuses_a_tileset_registry",
        "tileset_lookup_refuses_a_tilemap_registry",
        "tilemap_free_refuses_a_tileset_registry",
        "tilemap_registry_refuses_a_tileset_result",
    ] {
        assert!(
            diagnostics.contains(&format!("In function '{case}'")),
            "strict C accepted {case}:\n{diagnostics}"
        );
    }
}

#[test]
fn node_interaction_state_handles_are_distinct_opaque_c_types() {
    let Some(diagnostics) = z_strict_c_rejects("node_interaction_state_must_not_compile.c") else {
        return;
    };
    for name in [
        "FlightNodeInteractionState",
        "FlightNodeInteractionStateRef",
    ] {
        assert!(
            diagnostics.contains(name),
            "strict C did not name the {name} boundary:\n{diagnostics}"
        );
    }
    // Every case is rejected on its own, including a state cell returned where a record is expected.
    for case in [
        "record_reader_refuses_a_state_cell",
        "cell_free_refuses_a_record",
        "record_free_refuses_a_state_cell",
        "record_refuses_a_state_cell_result",
    ] {
        assert!(
            diagnostics.contains(&format!("In function '{case}'")),
            "strict C accepted {case}:\n{diagnostics}"
        );
    }
}

#[test]
fn c_consumer_links_static_library_and_runs() {
    if let Some(output) = z_compile_link_and_run("consumer.c", "consumer", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi C consumer: ok"
        );
    }
}

#[test]
fn sanitizer_probe_proves_a_live_flight_node_leak_is_detected() {
    if let Some(output) = z_compile_link_and_run("consumer.c", "consumer-leak-probe", true, true) {
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "LeakSanitizer accepted a deliberately leaked FlightNode"
        );
        assert!(
            diagnostics.contains("LeakSanitizer") && diagnostics.contains("detected memory leaks"),
            "deliberate FlightNode leak did not produce a live LeakSanitizer report:\n{diagnostics}"
        );
    }
}

#[test]
fn color_scale_bias_operations_and_aliasing_run_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("color_scale_bias.c", "color_scale_bias", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi color scale bias: ok"
        );
    }
}

#[test]
fn focus_manager_sets_moves_clears_and_reads_back_focus_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("focus_manager.c", "focus_manager", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi focus manager: ok"
        );
    }
}

#[test]
fn pointer_event_data_is_created_mutated_and_freed_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("pointer_event_data.c", "pointer_event_data", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi pointer event data: ok"
        );
    }
}

#[test]
fn flow_state_handles_drive_a_flow_stack_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("flow_state.c", "flow_state", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi flow state: ok"
        );
    }
}

#[test]
fn particle_collider_lists_clamp_and_reflect_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("particle_colliders.c", "particle_colliders", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi particle colliders: ok"
        );
    }
}

// easePiecewise from C through an EasingSegment record list: two distinct weighted segments each
// interpolate their own slice of [0,1], unweighted segments split it evenly, and NULL, empty and
// non-positive-weight inputs return NULL instead of reaching the SDK's throwing preconditions.
#[test]
fn easing_piecewise_interpolates_distinct_segments_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("easing_piecewise.c", "easing_piecewise", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi easing piecewise: ok"
        );
    }
}

// Diagnostics reported from C are delivered to the caller's list in order and read back through
// the SDK formatter; every report takes its detail map, even when the sink is NULL or it is refused.
#[test]
fn import_diagnostics_reported_from_c_are_delivered_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "import_diagnostic_delivery.c",
        "import_diagnostic_delivery",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi import diagnostic delivery: ok"
        );
    }
}

// A hit area set from C decides the SDK's hit tests: a local Rect follows the node's transform, a
// replacement and the Bounds arm take effect, clearing or disabling stops hits, and the node takes
// every area it is handed.
#[test]
fn node_hit_areas_set_from_c_decide_hit_tests_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("node_hit_area.c", "node_hit_area", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi node hit area: ok"
        );
    }
}

// A bitmap font format registered from C under a vendor kind is the one the registry dispatches to,
// with a C page resolver supplying the declared page, and the dispatched font's missing glyphs reach
// a missing-glyph guard installed from C during layout.
#[test]
fn bitmap_font_formats_dispatch_and_missing_glyphs_reach_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "bitmap_font_dispatch.c",
        "bitmap_font_dispatch",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi bitmap font dispatch: ok"
        );
    }
}

// Markup tags and class styles registered from C change the SDK's parsed output: a custom tag,
// replacement of a standard tag, refused registrations, and a class-style map authored from C that
// the registry reads live, until a second map replaces it.
#[test]
fn markup_registrations_from_c_change_parsed_output_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("markup_registration.c", "markup_registration", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi markup registration: ok"
        );
    }
}

// Selection rectangles over a RichText laid out with a C measure follow its advances and lines,
// through both the rich-text and text-input queries, and grapheme segmentation keeps combining,
// ZWJ and flag clusters whole at UTF-16 offsets.
#[test]
fn text_selection_geometry_and_grapheme_clusters_reach_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "text_selection_graphemes.c",
        "text_selection_graphemes",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text selection graphemes: ok"
        );
    }
}

// Word and sentence boundaries from C at UTF-16 offsets: accented and apostrophe words stay whole,
// an emoji is a two-unit non-word segment, a decimal point does not end a sentence, and an
// unterminated tail is its own sentence.
#[test]
fn word_and_sentence_boundaries_reach_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "text_words_sentences.c",
        "text_words_sentences",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text words sentences: ok"
        );
    }
}

// Spatial indexing notices formatted by the SDK for each notice kind, and delivered to a guard built
// from a C callback both when C reports one and when a real index operation does.
#[test]
fn spatial_indexing_notices_are_formatted_and_delivered_to_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "spatial_indexing_notices.c",
        "spatial_indexing_notices",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spatial indexing notices: ok"
        );
    }
}

#[test]
fn shape_command_buffer_round_trips_through_a_shape_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "shape_command_buffer.c",
        "shape_command_buffer",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi shape command buffer: ok"
        );
    }
}

// A real shape's commands mapped from C through a nine-slice mapper built from C functions, into
// another list and in place, and each geometry command's end position read back.
#[test]
fn shape_commands_map_through_scale9_and_report_their_ends_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "shape_scale9_commands.c",
        "shape_scale9_commands",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi shape scale9 commands: ok"
        );
    }
}

// Image resource values from C: failures built from error and null causes, a compressed resource
// sized by its C container, and same-origin checks across scheme, host, port and relative URLs.
#[test]
fn deflate_member_decode_and_failure_categories_reach_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("deflate_member.c", "deflate_member", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi deflate member: ok"
        );
    }
}

#[test]
fn image_resource_values_and_origins_reach_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "image_resource_values.c",
        "image_resource_values",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi image resource values: ok"
        );
    }
}

// Accelerator modifiers from C: canonical parsing, CommandOrControl resolved and every modifier
// labelled per explicit platform, and an absent platform capability reading as Unknown.
#[test]
fn accelerator_modifiers_map_per_platform_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "accelerator_modifiers.c",
        "accelerator_modifiers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi accelerator modifiers: ok"
        );
    }
}

// Each wrapper whose enum declares its own default refuses a NULL argument with that default from
// C, the value its header contract names: Unknown for the platform readers and user-agent parsers,
// Raster for a NULL bitmap font.
#[test]
fn enum_refusals_return_the_declared_default_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "enum_refusal_defaults.c",
        "enum_refusal_defaults",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi enum refusal defaults: ok"
        );
    }
}

// createSkeleton2D from C: authored bones copied into a caller-owned bone list the skeleton takes,
// found by name, composed into world matrices through their parent links, copied in so a later
// edit to the caller's bone does not reach the rig, cloned, disposed, freed, and validated when a
// child precedes its parent.
#[test]
fn skeleton2d_authored_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("skeleton2d_authored.c", "skeleton2d_authored", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton2d authored: ok"
        );
    }
}

// parseSpineColor, parseSpineDrawOrderTimeline and parseDragonBonesBoneTransform from C over their
// one T = serde_json::Value instantiation each: packed colors and their white fallback, draw order
// rows with an unknown-slot key dropped and reported, and both DragonBones transform forms.
#[test]
fn skeleton_parser_helpers_parse_json_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "skeleton_parser_helpers.c",
        "skeleton_parser_helpers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton parser helpers: ok"
        );
    }
}

// The Spine JSON draw order timeline reader from C: an imported animation lends its draw order
// timeline, which samples to the authored draw positions at several times and copies past the
// import; animations without draw order, NULL animations and unregistered readers lend NULL.
#[test]
fn spine_draw_order_timeline_lends_authored_orders_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "spine_draw_order_timeline.c",
        "spine_draw_order_timeline",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spine draw order timeline: ok"
        );
    }
}

// The Spine JSON deform, event, ik, path and transform timeline readers from C: each is a stub
// whose only importer output is a "<kind>-timeline-unsupported" diagnostic counting its group, so
// registering one alone turns only its kind from unregistered to unsupported with its own count.
#[test]
fn spine_json_stub_timeline_readers_report_their_groups_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "spine_json_stub_timeline_readers.c",
        "spine_json_stub_timeline_readers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spine json stub timeline readers: ok"
        );
    }
}

// The Spine JSON slots and skins section readers and the slot timeline reader from C through the
// actual importer: the slot timeline yields a color channel only once the slots reader resolves its
// slot, and the skins reader imports the authored skins by name.
#[test]
fn spine_json_slot_and_skin_readers_shape_the_import_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "spine_json_slot_skin_readers.c",
        "spine_json_slot_skin_readers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spine json slot skin readers: ok"
        );
    }
}

// registerDragonBonesSectionHandler and registerDragonBonesTimelineHandler from C with the SDK's
// typed readers and the actual DragonBones importer: from an empty registry, the bones section
// reader brings in the bones, the animations reader the animation with its bone timeline reported
// unregistered and no channel, and the bone timeline reader a clip sampling the rotate frames.
#[test]
fn dragon_bones_handler_registrations_shape_the_import_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "dragon_bones_handlers.c",
        "dragon_bones_handlers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi dragon bones handlers: ok"
        );
    }
}

// registerSpineJsonSectionHandler and registerSpineJsonTimelineHandler from C with the SDK's typed
// readers and the actual Spine importer: from an empty registry, the bones section reader brings in
// the bones, the animations reader the animation with its bone timeline reported unregistered, and
// the bone timeline reader a clip that lasts 1 second and samples the authored rotation keys.
#[test]
fn spine_json_handler_registrations_shape_the_import_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("spine_json_handlers.c", "spine_json_handlers", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spine json handlers: ok"
        );
    }
}

// A Spine JSON import from C lends its skeleton: world transforms computed through the writable
// lend show the onlyTranslation bone placed but not turned or scaled by its parent while its
// Normal sibling inherits everything, and a clone of the lent rig outlives the import.
#[test]
fn spine_import_lends_a_rig_with_authored_inheritance_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("spine_import_rig.c", "spine_import_rig", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spine import rig: ok"
        );
    }
}

// TransformInherit2D from C: the TRANSFORM_MODE_2D presets and a mode C authors flag by flag,
// copied into a child bone, give the child distinct world matrices under a turned, scaled parent;
// the mode crosses by copy both ways.
#[test]
fn transform_inherit_2d_modes_shape_an_authored_rig_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "transform_inherit_2d.c",
        "transform_inherit_2d",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi transform inherit 2d: ok"
        );
    }
}

// dispatchTextInputKeyDown and dispatchSelectableRichTextKeyDown from C through the SDK managers:
// a focused editable rich text deletes, moves its caret, pastes, selects all and copies to the
// caller; a focused selectable rich text selects all and copies; blurred managers ignore keys, and
// every copy context is released once per dispatch.
#[test]
fn text_input_key_dispatch_edits_and_selects_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "text_input_key_dispatch.c",
        "text_input_key_dispatch",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text input key dispatch: ok"
        );
    }
}

// applyTilemapImportOptions and Tilemap and QuadBatch material_data from C: options carrying copies
// of the built-in TMJ and TSJ descriptors make a registry without them import a real TMJ map, and an
// authored ColorScaleBias moved into a shared material-data handle round-trips through both nodes'
// snapshot lists by checked typed readback, outliving the caller's handle and the node it came
// from. Other node kinds are refused, NULL clears a field, and options are always taken.
#[test]
fn tilemap_import_options_and_material_data_round_trip_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "tilemap_material_data.c",
        "tilemap_material_data",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi tilemap material data: ok"
        );
    }
}

// createSkin2D from C: counts and influences copied from caller arrays, moved into the shared
// handle skinning reads, and skinned over an authored rig with a rigid and a blended vertex, deform
// offsets and an ignored wrong-length deform. NULL, unaddressable or inconsistently packed streams
// make no skin, a skin the field setters broke does not move into the skinning handle, and skinning
// refuses influences naming no bone and output too short for its points.
#[test]
fn skin2d_deforms_authored_points_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("skin2d_deform.c", "skin2d_deform", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skin2d deform: ok"
        );
    }
}

// measureDebugSpan from C over its one C instantiation, T = i32: the work runs once between the
// clock's open and close samples and its result is written; an active debug session reports one
// Debug entry stamped at the close, and the JSON console sink the session installed prints its
// measured elapsedMs (17.25 - 10.0) on stdout. Disabled sessions and refused inputs report nothing.
#[test]
fn debug_span_times_and_reports_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("debug_span.c", "debug_span", true, false) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let reports: Vec<&str> = stdout
            .lines()
            .filter(|line| line.contains("\"elapsedMs\""))
            .collect();
        assert_eq!(reports.len(), 1, "{stdout}");
        assert!(reports[0].contains("\"elapsedMs\":7.25"), "{stdout}");
        assert!(reports[0].contains("\"label\":\"compute\""), "{stdout}");
        assert_eq!(
            stdout.trim().lines().last(),
            Some("flight-ffi debug span: ok")
        );
    }
}

// The GUI generic controller family from C over its one C instantiation, GuiControllerRuntime<()>
// on 2D nodes: create and dispose, position, scale, visibility and visual properties read back
// from the node, a hit area held until disposal, and pointer, keyboard, focus and click-signal
// connections released once on disposal. Events come from the SDK's GUI emitters.
#[test]
fn gui_controller_operates_on_nodes_and_disposes_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("gui_controller.c", "gui_controller", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi gui controller: ok"
        );
    }
}

// allocateEntity and cloneEntity from C through their AnimationTrack instantiations (create and
// clone track), with clone independence both ways, and the entity runtime guards driven from C:
// mode, reporter replacement and single release, and the explain diagnostics. No C-reachable path
// reports a runtime write, so the guarded-entity outcome itself stays uncredited.
#[test]
fn entity_allocation_clone_and_guards_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("entity_allocation.c", "entity_allocation", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi entity allocation: ok"
        );
    }
}

// The entity binding group from C over its one C instantiation, a FlightNode entity carrying a
// FlightEntityBinding: attach, has, get and detach across node kinds and handle aliases,
// replacement, release when the last reference goes, and NULL refusals. A binding of another native
// type on a node (getEntityBindingAs refusing a wrong downcast) is not reachable from C and stays
// Rust-proven.
#[test]
fn entity_binding_lifecycle_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("entity_binding.c", "entity_binding", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi entity binding: ok"
        );
    }
}

// The binding calls take typed FlightNode and FlightEntityBinding handles, so strict C refuses a
// handle of the wrong kind at compile time: the probe compiles cleanly, and each wrong-kind case
// fails on an incompatible pointer type.
#[test]
fn entity_binding_refuses_wrong_kind_handles_in_strict_c() {
    let work_dir = Path::new(env!("OUT_DIR")).join("flight-ffi-c-entity-binding-wrong-kind");
    fs::create_dir_all(&work_dir).unwrap();
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(&work_dir)
        .get_compiler();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("c_consumer")
        .join("entity_binding_wrong_kind.c");
    let strict = [
        "-std=c11",
        "-Wall",
        "-Wextra",
        "-Wpedantic",
        "-Werror",
        "-fsyntax-only",
    ];
    let mut compile = compiler.to_command();
    compile
        .args(strict)
        .arg(format!("-I{}", env!("OUT_DIR")))
        .arg(&source);
    run(
        &mut compile,
        "compile the entity binding probe with the right handles",
    );
    for case in 1..=3 {
        let mut wrong = compiler.to_command();
        wrong
            .args(strict)
            .arg(format!("-DWRONG_KIND={case}"))
            .arg(format!("-I{}", env!("OUT_DIR")))
            .arg(&source);
        let output = wrong.output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "wrong-kind case {case} compiled");
        assert!(
            stderr.contains("incompatible pointer type"),
            "wrong-kind case {case} failed for another reason: {stderr}"
        );
    }
}

// createOrdinalTable and getOrdinalTableEntry from C over their one C instantiation, the JSON
// ordinal table: valid lookups return owned copies, and a missing slot, an out-of-range ordinal or a
// NULL table reads as missing. This proves OrdinalTable<serde_json::Value> only.
#[test]
fn json_ordinal_table_looks_up_ordinals_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("json_ordinal_table.c", "json_ordinal_table", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi json ordinal table: ok"
        );
    }
}

// The JSON preference calls in a build with no preferences host: each refuses with 0, writes no out
// pointer and leaves the borrowed JSON value with the caller. The round trip and fallbacks over the
// real native preferences provider are proven in sdl_services.c.
#[test]
fn storage_json_refuses_without_preferences_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "storage_json_refusals.c",
        "storage_json_refusals",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi storage json refusals: ok"
        );
    }
}

// Collider shapes cloned from C: a box and a sphere authored field by field clone into shapes that
// outlive their source and that ray casts hit exactly where the authored geometry puts them. A
// triangle mesh and a heightfield shared into collider shapes clone deeply: an edit through the
// caller's handle moves the source shape but not the clone, which still answers after every source
// is freed.
#[test]
fn collider_shape_clone_keeps_geometry_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "collider_shape_clone.c",
        "collider_shape_clone",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi collider shape clone: ok"
        );
    }
}

// Particle and spritesheet format registries from C: registered kinds are listed in order, and a
// vendor kind registered from C dispatches real Starling PEX and TexturePacker text until it is
// unregistered.
#[test]
fn particle_and_spritesheet_formats_dispatch_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "particle_spritesheet_formats.c",
        "particle_spritesheet_formats",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi particle spritesheet formats: ok"
        );
    }
}

#[test]
fn particle_force_lists_accelerate_and_drag_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("particle_forces.c", "particle_forces", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi particle forces: ok"
        );
    }
}

// Opaque records a consumer reads as one contiguous array cross through a caller-owned record list:
// two Vector3 points built from C bound one AABB through the list's data and length.
#[test]
fn record_slice_lists_pass_several_opaque_records_to_one_consumer_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("record_slice_lists.c", "record_slice_lists", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi record slice lists: ok"
        );
    }
}

#[test]
fn particle_object_pool_copies_simulates_and_releases_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("particle_objects.c", "particle_objects", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi particle objects: ok"
        );
    }
}

// Real indexed geometry from both mesh geometry constructors, which consume their options on
// every call, and the attribute inputs they refuse instead of panicking across the boundary.
#[test]
fn mesh_geometry_options_copy_scalar_lists_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "mesh_geometry_options.c",
        "mesh_geometry_options",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi mesh geometry options: ok"
        );
    }
}

#[test]
fn meshgeometry_carriers_build_query_group_and_blend_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "meshgeometry_carriers.c",
        "meshgeometry_carriers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi meshgeometry carriers: ok"
        );
    }
}

#[test]
fn light_probe_grid_constructs_and_samples_known_coefficients_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("light_probe_grid.c", "light_probe_grid", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi light probe grid: ok"
        );
    }
}

#[test]
fn bitmap_enum_carriers_drive_live_pixel_operations_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "bitmap_enum_carriers.c",
        "bitmap_enum_carriers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi bitmap enum carriers: ok"
        );
    }
}

#[test]
fn scene2d_resource_callbacks_load_and_resolve_a_local_fixture_under_sanitizers() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/c_consumer/scene2d_resource_fixture.scene");
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::Default,
        "scene2d_resource_carriers.c",
        "scene2d_resource_carriers",
        true,
        false,
        &[&fixture],
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi scene2d resource carriers: ok"
        );
    }
}

#[test]
fn scene_document_field_schema_callbacks_validate_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "scene_document_field_carriers.c",
        "scene_document_field_carriers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi scene document field carriers: ok"
        );
    }
}

// A text-authored document's resource dependencies, refused until a registry built from C names
// every resource kind and then borrowed from the document itself, and its scenes selected by
// default and by index with each refusal reason, including NULL and out-of-range inputs.
#[test]
fn scene_document_borrowed_returns_validate_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "scene_document_selection_carriers.c",
        "scene_document_selection_carriers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi scene document selection carriers: ok"
        );
    }
}

#[test]
fn textureatlas_typed_documents_validate_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "textureatlas_typed_documents.c",
        "textureatlas_typed_documents",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi texture-atlas typed documents: ok"
        );
    }
}

#[cfg(feature = "native")]
#[test]
fn render_options_fragments_merge_and_release_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::Native,
        "render_options_carriers.c",
        "render_options_carriers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi render options carriers: ok"
        );
    }
}

#[test]
fn mesh_materials_owner_unlocks_all_mesh_factories_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "mesh_materials_owner.c",
        "mesh_materials_owner",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi mesh materials owner: ok"
        );
    }
}

#[test]
fn gltf_importers_take_json_text_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("gltf_json_source.c", "gltf_json_source", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi glTF JSON source: ok"
        );
    }
}

#[test]
fn import_diagnostic_detail_maps_cross_as_consumed_owned_handles_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "import_diagnostic_detail_map.c",
        "import_diagnostic_detail_map",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi import diagnostic detail map: ok"
        );
    }
}

#[test]
fn mixed_value_handle_unions_reference_caller_handles_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "mixed_value_handle_unions.c",
        "mixed_value_handle_unions",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi mixed value/handle unions: ok"
        );
    }
}

#[test]
fn notification_subscriptions_settle_on_their_shared_handle_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "notification_subscriptions.c",
        "notification_subscriptions",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi notification subscriptions: ok"
        );
    }
}

#[test]
fn stl_counts_cross_as_i64_with_a_none_sentinel_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("stl_counts.c", "stl_counts", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi STL counts: ok"
        );
    }
}

#[test]
fn obj_material_library_lends_mutable_materials_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "obj_material_library.c",
        "obj_material_library",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi OBJ material library: ok"
        );
    }
}

#[test]
fn starling_spritesheet_result_lends_mutates_serializes_and_releases_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "starling_spritesheet.c",
        "starling_spritesheet",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi Starling spritesheet: ok"
        );
    }
}

#[test]
fn layout_tree_resolves_and_explains_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("layout_tree.c", "layout_tree", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi layout tree: ok"
        );
    }
}

#[test]
fn input_signals_owner_and_retained_field_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("input_signals.c", "input_signals", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi input signals: ok"
        );
    }
}

#[test]
fn log_state_owned_signals_deliver_borrowed_entries_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("log_signals.c", "log_signals", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi log signals: ok"
        );
    }
}

#[test]
fn log_payloads_sinks_and_entries_cross_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("log_values.c", "log_values", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi log values: ok"
        );
    }
}

#[test]
fn function_values_cross_as_owned_alias_boxes_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("function_values.c", "function_values", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi function values: ok"
        );
    }
}

#[test]
fn global_shortcut_outcome_carrier_and_signal_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "global_shortcut_signal.c",
        "global_shortcut_signal",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi global shortcut signal: ok"
        );
    }
}

#[test]
fn midi_port_carriers_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("midi_port.c", "midi_port", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi MIDI port carriers: ok"
        );
    }
}

#[test]
fn text_input_controller_string_signals_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "text_input_controller_signal.c",
        "text_input_controller_signal",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text input controller signal: ok"
        );
    }
}

#[test]
fn gui_dialog_nested_entry_signals_run_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("gui_dialog_signal.c", "gui_dialog_signal", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi gui dialog signal: ok"
        );
    }
}

#[test]
fn tree_view_controller_item_signals_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "tree_view_controller_signal.c",
        "tree_view_controller_signal",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi tree view controller signal: ok"
        );
    }
}

#[test]
fn constant_values_cross_as_owned_copies_lent_statics_lists_and_shared_handles_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "constant_value_projection.c",
        "constant_value_projection",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi constant value projection: ok"
        );
    }
}

#[test]
fn format_kind_map_instantiations_derive_c_owned_registries_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "format_kind_map_instantiation.c",
        "format_kind_map_instantiation",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi format kind map instantiation: ok"
        );
    }
}

#[test]
fn number_random_instantiations_select_from_c_owned_arrays_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "number_random_instantiation.c",
        "number_random_instantiation",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi number random instantiation: ok"
        );
    }
}

#[test]
fn command_history_runs_through_command_handles_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("command_history.c", "command_history", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi command history: ok"
        );
    }
}

#[test]
fn entity_runtime_follows_the_node_across_handles_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("entity_node_seam.c", "entity_node_seam", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi entity node seam: ok"
        );
    }
}

#[test]
fn interactive_state_bindings_apply_c_authored_states_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "node_interactive_state_binding.c",
        "node_interactive_state_binding",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi node interactive state binding: ok"
        );
    }
}

#[test]
fn skeleton2d_attachments_compute_world_points_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "skeleton2d_attachments.c",
        "skeleton2d_attachments",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton2d attachments: ok"
        );
    }
}

#[test]
fn file_log_sink_owns_a_c_transport_and_destroys_it_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("file_log_sink.c", "file_log_sink", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi file log sink: ok"
        );
    }
}

#[test]
fn diagnostic_lists_fill_tagged_lists_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("diagnostic_lists.c", "diagnostic_lists", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi diagnostic lists: ok"
        );
    }
}

#[test]
fn guard_callbacks_isolate_states_and_threads_and_release_once_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("guard_callbacks.c", "guard_callbacks", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi guard callbacks: ok"
        );
    }
}

#[test]
fn clipboard_write_items_are_listed_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "clipboard_write_items.c",
        "clipboard_write_items",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi clipboard write items: ok"
        );
    }
}

#[test]
fn color_lut_bake_runs_c_transforms_in_order_and_releases_once_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("color_lut_bake.c", "color_lut_bake", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi color lut bake: ok"
        );
    }
}

#[test]
fn color_tweens_interpolate_channels_and_staggers_keep_their_timing_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("tween_color_stagger.c", "tween_color_stagger", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi tween color stagger: ok"
        );
    }
}

#[test]
fn node_2d_tweens_move_position_and_scale_through_their_lifecycle_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("node_2d_tween.c", "node_2d_tween", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi node 2d tween: ok"
        );
    }
}

#[test]
fn node_trait_groups_initialize_c_built_records_and_options_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("node_trait_groups.c", "node_trait_groups", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi node trait groups: ok"
        );
    }
}

#[test]
fn frame_scripts_run_on_their_frame_and_release_once_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("frame_scripts.c", "frame_scripts", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi frame scripts: ok"
        );
    }
}

#[test]
fn guard_clocks_are_retained_and_released_once_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("guard_clocks.c", "guard_clocks", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi guard clocks: ok"
        );
    }
}

#[test]
fn bitmap_composite_writes_real_pixels_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("bitmap_composite.c", "bitmap_composite", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi bitmap composite: ok"
        );
    }
}

#[test]
fn text_font_inputs_read_woff_and_retain_guard_clocks_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("text_font_inputs.c", "text_font_inputs", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text font inputs: ok"
        );
    }
}

#[test]
fn text_itemize_fills_a_tagged_item_list_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("text_itemize.c", "text_itemize", true, false) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            stdout.trim().lines().last(),
            Some("flight-ffi text itemize: ok"),
            "{stdout}"
        );
    }
}

#[test]
fn interaction_dispatch_layer_and_hit_description_run_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "interaction_dispatch.c",
        "interaction_dispatch",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi interaction dispatch: ok"
        );
    }
}

#[test]
fn spritesheet_and_selection_records_build_validate_and_select_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "spritesheet_selection_records.c",
        "spritesheet_selection_records",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spritesheet selection records: ok"
        );
    }
}

#[test]
fn token_substitution_resolves_substitutes_and_explains_from_c_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("token_substitution.c", "token_substitution", true, false)
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            stdout.trim().lines().last(),
            Some("flight-ffi token substitution: ok"),
            "{stdout}"
        );
    }
}

#[test]
fn adjustment_runs_push_shares_and_bake_a_color_lut_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("adjustment_runs.c", "adjustment_runs", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi adjustment runs: ok"
        );
    }
}

#[test]
fn node_fit_and_color_adjustments_run_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "node_fit_adjustments.c",
        "node_fit_adjustments",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi node fit adjustments: ok"
        );
    }
}

#[test]
fn physics3d_collider_lifecycle_runs_through_the_shared_handle_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "physics3d_collider_lifecycle.c",
        "physics3d_collider_lifecycle",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi physics3d collider lifecycle: ok"
        );
    }
}

#[test]
fn share_records_build_content_and_files_for_the_core_checks_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("share_records.c", "share_records", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi share records: ok"
        );
    }
}

#[test]
fn skeleton2d_binary_helpers_read_string_tables_and_sample_segment_easings_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "skeleton2d_binary_helpers.c",
        "skeleton2d_binary_helpers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton2d binary helpers: ok"
        );
    }
}

#[test]
fn skeleton2d_formats_take_c_callbacks_and_draw_order_shares_lists_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("skeleton2d_formats.c", "skeleton2d_formats", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton2d formats: ok"
        );
    }
}

#[test]
fn skeleton2d_rig_records_find_bones_and_slots_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "skeleton2d_rig_records.c",
        "skeleton2d_rig_records",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton2d rig records: ok"
        );
    }
}

#[test]
fn skeleton2d_solvers_take_c_callbacks_and_published_constraints_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("skeleton2d_solvers.c", "skeleton2d_solvers", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton2d solvers: ok"
        );
    }
}

#[test]
fn skeleton3d_joint_cloner_takes_a_c_callback_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "skeleton3d_joint_cloner.c",
        "skeleton3d_joint_cloner",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi skeleton3d joint cloner: ok"
        );
    }
}

#[test]
fn enum_payload_readers_read_back_c_built_values_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "enum_payload_readers.c",
        "enum_payload_readers",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi enum payload readers: ok"
        );
    }
}

#[test]
fn timer_tween_instantiations_drive_a_c_owned_timer_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "timer_tween_instantiation.c",
        "timer_tween_instantiation",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi timer tween instantiation: ok"
        );
    }
}

#[test]
fn gizmo_shared_camera_and_selection_outlive_early_caller_release_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "gizmo_camera_identity.c",
        "gizmo_camera_identity",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi gizmo camera identity: ok"
        );
    }
}

#[test]
fn selection_node_collection_signals_run_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("selection_signal.c", "selection_signal", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi selection signal: ok"
        );
    }
}

#[test]
fn quad_batch_unit_scalar_and_tuple_signals_run_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("quad_batch_signal.c", "quad_batch_signal", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi quad batch signal: ok"
        );
    }
}

#[test]
fn tilemap_borrowed_owner_signals_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("tilemap_signal.c", "tilemap_signal", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi tilemap signal: ok"
        );
    }
}

#[test]
fn command_history_optional_signal_field_runs_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "command_history_signal.c",
        "command_history_signal",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi command history signal: ok"
        );
    }
}

#[test]
fn hit_test_registration_runs_on_real_nodes_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "hit_test_registration.c",
        "hit_test_registration",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi hit test registration: ok"
        );
    }
}

#[test]
fn text_format_fields_and_registry_handles_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("text_format.c", "text_format", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text format: ok"
        );
    }
}

#[test]
fn text_measure_callback_drives_layout_and_releases_once_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "text_measure_function.c",
        "text_measure_function",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text measure function: ok"
        );
    }
}

#[test]
fn audio_streams_are_authored_and_refused_without_a_host_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("audio_stream.c", "audio_stream", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi audio stream: ok"
        );
    }
}

#[test]
fn text_wrap_breaks_an_overlong_word_at_glyph_boundaries_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("text_wrap.c", "text_wrap", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi text wrap: ok"
        );
    }
}

#[test]
fn gltf_draco_decoder_and_mesh_carriers_run_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("gltf_draco_decoder.c", "gltf_draco_decoder", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi gltf draco decoder: ok"
        );
    }
}

// A plain Vec<T> handle is filled by a consumer, read, appended to and released from C, and a
// handle of another family is refused by the consumer and by every accessor without being read.
#[test]
fn vec_handles_fill_read_and_refuse_other_families_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("vec_handle.c", "vec_handle", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi vec handle: ok"
        );
    }
}

#[test]
fn particle_curve_handles_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("particle_curve.c", "particle_curve", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi particle curve: ok"
        );
    }
}

#[test]
fn cff_dict_result_runs_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("cff_dict.c", "cff_dict", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi CFF dict: ok"
        );
    }
}

#[test]
fn morph_shape_shared_path_morph_runs_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("morph_shape.c", "morph_shape", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi morph shape: ok"
        );
    }
}

#[test]
fn morph_shape_paint_endpoints_run_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("morph_shape_paint.c", "morph_shape_paint", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi morph shape paint: ok"
        );
    }
}

#[test]
fn shape_command_snapshots_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "shape_command_snapshot.c",
        "shape_command_snapshot",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi shape command snapshot: ok"
        );
    }
}

#[test]
fn scale9_shape_grid_copies_run_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("scale9_shape_grid.c", "scale9_shape_grid", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi scale9 shape grid: ok"
        );
    }
}

#[test]
fn interaction_signal_rejection_links_static_library_and_runs() {
    if let Some(stdout) = z_compile_link_and_run(
        "interaction_signal_rejection.c",
        "interaction_signal_rejection",
        false,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&stdout.stdout).trim(),
            "flight-ffi interaction rejection: ok"
        );
    }
}

#[test]
fn node_signal_connect_emit_disconnect_runs_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("node_signal.c", "node_signal", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi node signal: ok"
        );
    }
}

#[test]
fn generic_signal_compositions_run_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "signal_generic_operations.c",
        "signal_generic_operations",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi signal generic operations: ok"
        );
    }
}

#[test]
fn erased_signal_payload_relay_is_type_checked_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("erased_signal_relay.c", "erased_signal_relay", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi erased signal relay: ok"
        );
    }
}

#[cfg(feature = "glsl-to-wgsl")]
#[test]
fn glsl_to_wgsl_translates_and_explains_from_c() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::GlslToWgsl,
        "glsl_to_wgsl.c",
        "glsl_to_wgsl",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "glsl translation ok"
        );
    }
}

#[cfg(feature = "host-headless")]
#[test]
fn headless_host_section_links_and_runs_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "headless_host.c",
        "headless_host",
        true,
        false,
    ) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.trim(), "flight-ffi headless host: ok");
    }
}

// A real caller-owned screen target is moved into its shared capture handle, borrowed as the
// generic render target for exactly one submitted frame, and read back through the async C
// wrapper after its creating host has gone away. Read-back before submission must reject.
#[cfg(feature = "host-headless")]
#[test]
fn wgpu_screen_capture_reads_a_submitted_owned_target_from_c() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "wgpu_screen_capture.c",
        "wgpu_screen_capture",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi WGPU screen capture: ok"
        );
    }
}

#[cfg(feature = "host-headless")]
#[test]
fn wgpu_device_reads_before_render_state_creation_from_c() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "wgpu_device_reads.c",
        "wgpu_device_reads",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi WGPU device reads: ok"
        );
    }
}

// Each N2 caller-drawing state is drawn from strict C through caller resources on the headless
// host and checked at pixels only that state decides: every 8- and 16-bit vertex family decodes
// into one quad's colour, and separate color and alpha blending reads the draw's blend constant.
#[cfg(feature = "host-headless")]
#[test]
fn wgpu_custom_draw_state_draws_each_caller_state_from_c() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "wgpu_custom_draw_state.c",
        "wgpu_custom_draw_state",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi WGPU custom draw state: ok"
        );
    }
}

// A TriangleBatch with a CustomShaderMaterial C built and published draws through the composed WGPU
// batch program on the headless host: its named stream and uniform reach the hook, the vertex hook
// cannot move the quad, and a key with no registered source draws nothing.
#[cfg(feature = "host-headless")]
#[test]
fn wgpu_custom_shader_triangle_batch_draws_stream_and_uniform_from_c() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "custom_shader_batch_render.c",
        "custom_shader_batch_render",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi WGPU custom shader batch: ok"
        );
    }
}

// A TriangleBatch drawn by the opt-in WGPU renderer between two SVG-imported shapes on the headless
// host lands in draw order with known pixels: its translucent quad composites over its opaque one,
// and each quad's two triangles meet with neither a gap nor a doubled blend along their diagonal.
#[cfg(feature = "host-headless")]
#[test]
fn wgpu_triangle_batch_draws_in_order_between_built_in_nodes_from_c() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "triangle_batch_render.c",
        "triangle_batch_render",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi WGPU triangle batch: ok"
        );
    }
}

// The bundled native build: one library and one header serve every service section. Each service's
// strict-C program is compiled with every section's guard defined at once, SDL included, linked
// against the single native library, and run against the same fixtures as its own feature.
#[cfg(feature = "native")]
#[test]
fn native_library_serves_every_service_section_under_sanitizers() {
    let server = net_loopback::start();
    let url = format!("http://{}", server.address);
    let image = image_codecs_fixtures::write();
    let audio = audio_codecs_fixtures::write();
    let text = text_fixture::write();
    let glyphs = text.glyph_count.to_string();
    let advance = text.advance_width.to_string();
    let programs: [(&str, &str, Vec<&Path>); 4] = [
        (
            "net_host.c",
            "flight-ffi net host: ok",
            vec![Path::new(&url)],
        ),
        (
            "image_codecs_host.c",
            "flight-ffi image codecs host: ok",
            vec![
                image.png.as_path(),
                image.jpeg.as_path(),
                image.jpeg_pixels.as_path(),
            ],
        ),
        (
            "audio_codecs_host.c",
            "flight-ffi audio codecs host: ok",
            vec![
                audio.wav.as_path(),
                audio.ogg.as_path(),
                audio.wav_samples.as_path(),
                audio.ogg_samples.as_path(),
            ],
        ),
        (
            "text_host.c",
            "flight-ffi text host: ok",
            vec![text.font.as_path(), Path::new(&glyphs), Path::new(&advance)],
        ),
    ];
    for (source, expected, args) in programs {
        let stem = format!("native-{}", source.trim_end_matches(".c"));
        let Some(output) =
            z_compile_link_and_run_with_args(Library::Native, source, &stem, true, false, &args)
        else {
            return;
        };
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            expected,
            "{source}"
        );
    }
}

// Native URL font loads from strict C: the net host's font URL fetch beside the text host's
// byte-only loader, in one library with both sections, against a loopback server serving the
// generated font. An owned FontUrl list falls back past a 404 and a body that is not a font, in
// order, and never fetches past the source that loads; a missing fetch, a refused loader and a
// destroyed net host send nothing.
#[cfg(all(feature = "host-net", feature = "host-text"))]
#[test]
fn net_and_text_host_sections_load_font_urls_through_the_net_host_fetch_under_sanitizers() {
    let text = text_fixture::write();
    let server = net_loopback::start_with_font(std::fs::read(&text.font).unwrap());
    let url = format!("http://{}", server.address);
    let glyphs = text.glyph_count.to_string();
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostNetText,
        "font_url_fetch.c",
        "font_url_fetch",
        true,
        false,
        &[Path::new(&url), Path::new(&glyphs)],
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi font URL fetch: ok"
        );
        assert_eq!(
            server.paths(),
            [
                "/font.ttf",
                "/missing.woff2",
                "/bytes",
                "/font.ttf",
                "/missing.woff2",
                "/bytes"
            ]
        );
    }
}

#[cfg(feature = "native")]
#[test]
fn wgpu_image_host_reads_exact_pixels_through_strict_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::Native,
        "wgpu_image_readback.c",
        "wgpu_image_readback",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi WGPU image readback: ok"
        );
    }
}

// WAV and Ogg Vorbis decode from strict C through the SDK's own audio loader, on the decode group an
// audio codecs host lends. The fixtures are generated here and decoded by the Rust host for the
// expected samples.
#[cfg(feature = "host-audio-codecs")]
#[test]
fn audio_codecs_host_section_decodes_through_the_lent_group_under_sanitizers() {
    let fixtures = audio_codecs_fixtures::write();
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostAudioCodecs,
        "audio_codecs_host.c",
        "audio_codecs_host",
        true,
        false,
        &[
            fixtures.wav.as_path(),
            fixtures.ogg.as_path(),
            fixtures.wav_samples.as_path(),
            fixtures.ogg_samples.as_path(),
        ],
    ) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.trim(), "flight-ffi audio codecs host: ok");
    }
}

// The OpenAL host section from strict C: failure paths and the environment reverb descriptor always,
// and, when FLIGHT_FFI_TEST_OPENAL_REAL=1 says OpenAL Soft is installed (a null output backend is
// enough), a stream played through a reverb bus on the real engine.
#[cfg(feature = "host-openal")]
#[test]
fn openal_host_section_plays_through_the_lent_capabilities_under_sanitizers() {
    let real = env::var("FLIGHT_FFI_TEST_OPENAL_REAL").is_ok_and(|value| value == "1");
    let args: &[&Path] = if real { &[Path::new("real")] } else { &[] };
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostOpenAl,
        "openal_host.c",
        "openal_host",
        true,
        false,
        args,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi openal host: ok"
        );
    }
}

// The Media Foundation section and the video owners' stream-codec creators, from strict C. Off
// Windows Media Foundation never loads, so every Media Foundation creator returns NULL with the
// platform named, while the video owners still take an empty or all-NULL registration list.
// On Windows the same program checks the loaded path instead.
#[cfg(all(
    feature = "host-media-foundation",
    feature = "host-video-gl",
    feature = "host-video-wgpu"
))]
#[test]
fn media_foundation_section_reports_its_platform_and_feeds_the_video_owners_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostMediaFoundation,
        "media_foundation_host.c",
        "media_foundation_host",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi media foundation host: ok"
        );
    }
}

#[cfg(all(
    feature = "host-audiotoolbox",
    feature = "host-gstreamer",
    feature = "host-mediacodec",
    feature = "host-videotoolbox",
    feature = "host-video-gl",
    feature = "host-video-wgpu"
))]
#[test]
fn platform_codec_sections_report_their_platforms_and_feed_the_video_owners_under_sanitizers() {
    let directory = std::env::var_os("FLIGHT_VIDEO_VECTORS_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/fixtures/video-vectors"),
        PathBuf::from,
    );
    let adts = directory.join("sfx.adts");
    let m4a = directory.join("sfx.m4a");
    let required = std::env::var("FLIGHT_GSTREAMER_AAC_TEST").as_deref() == Ok("1");
    let fixtures = [adts.as_path(), m4a.as_path()];
    let args: &[&Path] = if required { &fixtures } else { &[] };
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostPlatformCodecs,
        "platform_codecs_host.c",
        "platform_codecs_host",
        true,
        false,
        args,
    ) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with("flight-ffi platform codecs host: ok"),
            "{stdout}"
        );
    } else {
        assert!(!required, "the requested GStreamer AAC C proof did not run");
    }
}

// Candidate URLs and reference lists cross as handle arrays, and an external reference resolves
// through a C fetch whose completion the caller settles after the fetch returned.
#[cfg(feature = "host-audio-codecs")]
#[test]
fn audio_resources_select_find_and_resolve_through_a_c_fetch_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostAudioCodecs,
        "audio_resources.c",
        "audio_resources",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi audio resources: ok"
        );
    }
}

// A font loaded from bytes through a text host from strict C, shaped through the SDK's own
// flight_shape_text_run on the shaper that host lends, against the Rust API's shaping of the same
// generated font; font resources loaded from bytes, a name, a URL and a two-source FontUrl list
// through the lent loader, and font readiness.
#[cfg(feature = "host-text")]
#[test]
fn text_host_section_loads_and_shapes_through_the_lent_shaper_under_sanitizers() {
    let fixture = text_fixture::write();
    let glyphs = fixture.glyph_count.to_string();
    let advance = fixture.advance_width.to_string();
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostText,
        "text_host.c",
        "text_host",
        true,
        false,
        &[
            fixture.font.as_path(),
            Path::new(&glyphs),
            Path::new(&advance),
        ],
    ) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.trim(), "flight-ffi text host: ok");
    }
}

// PNG and JPEG decode and PNG encode from strict C through the SDK's own image consumers, on the
// capability groups an image codecs host lends. The fixtures are generated and encoded here.
#[cfg(feature = "host-image-codecs")]
#[test]
fn image_codecs_host_section_decodes_and_encodes_through_lent_capabilities_under_sanitizers() {
    let fixtures = image_codecs_fixtures::write();
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostImageCodecs,
        "image_codecs_host.c",
        "image_codecs_host",
        true,
        false,
        &[
            fixtures.png.as_path(),
            fixtures.jpeg.as_path(),
            fixtures.jpeg_pixels.as_path(),
        ],
    ) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.trim(), "flight-ffi image codecs host: ok");
    }
}

#[test]
fn amf_values_build_round_trip_and_explain_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("amf.c", "amf", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi amf: ok"
        );
    }
}

#[test]
fn print_jobs_dispatch_to_explicit_c_hosts_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("print_job.c", "print_job", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi print job: ok"
        );
    }
}

#[test]
fn net_cookies_match_and_round_trip_headers_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run("net_cookies.c", "net_cookies", true, false) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi net cookies: ok"
        );
    }
}

// Real HTTP GETs from strict C through the SDK's own net consumers, on the capability a net host
// lends, against a server this test starts on loopback. No external network is used.
#[cfg(feature = "host-net")]
#[test]
fn net_host_section_fetches_from_a_loopback_server_under_sanitizers() {
    let server = net_loopback::start();
    let url = format!("http://{}", server.address);
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostNet,
        "net_host.c",
        "net_host",
        true,
        false,
        &[Path::new(&url)],
    ) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.trim(), "flight-ffi net host: ok");
        assert_eq!(
            server.paths(),
            [
                "/text", "/bytes", "/text", "/bytes", "/missing", "/text", "/missing"
            ],
            "the destroyed and forged capabilities, the refused reachability probe and the destroyed host's probe must not reach the server"
        );
    }
}

#[cfg(feature = "host-net")]
#[test]
fn net_host_section_keeps_separate_set_cookie_fields_across_redirects() {
    let server = net_loopback::start();
    let url = format!("http://{}", server.address);
    if let Some(output) = z_compile_link_and_run_with_args(
        Library::HostNet,
        "net_host.c",
        "net_host_cookie_transport",
        true,
        false,
        &[Path::new("--cookies"), Path::new(&url)],
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi net cookie transport: ok"
        );
        assert_eq!(server.paths(), ["/cookie-start", "/area/cookie-echo"]);
    }
}

#[cfg(feature = "host-net")]
#[path = "../../flight-host-net/tests/support_tls.rs"]
mod socket_tls_loopback;

#[cfg(feature = "host-net")]
#[test]
fn net_host_section_authenticates_tls_and_transfers_bytes_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostNet,
        "net_host.c",
        "net_host_tls",
        true,
        false,
        |_| Vec::new(),
    ) else {
        return;
    };
    let directory = consumer.executable.parent().unwrap();
    let root = directory.join("test-root.der");
    fs::write(&root, socket_tls_loopback::TLS_ROOT).unwrap();
    let server = socket_tls_loopback::start_tls_echo(2);
    let output = run(
        consumer
            .command()
            .arg("--tls")
            .arg(server.port.to_string())
            .arg(&root),
        "run the strict C TLS loopback fixture",
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi TLS socket: ok"
    );
    assert_eq!(server.worker.join().unwrap(), 1);
}

// The native platform host from strict C: its lent capability feeds the SDK's platform readers with
// the compile-time target and, on Linux, the running kernel release, and the platform it names
// drives accelerator resolution. A destroyed, NULL or forged host or capability reads as Unknown.
#[cfg(feature = "host-platform-native")]
#[test]
fn platform_native_host_reports_the_running_platform_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostPlatformNative,
        "platform_native_host.c",
        "platform_native_host",
        true,
        false,
        |_| vec!["-DFLIGHT_HOST_PLATFORM_NATIVE=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi native platform host: ok"
    );
}

// The std-only native shell host from strict C: argument-vector spawning, cwd/environment, all
// three pipes, nonzero exit, termination, missing executables, and retired-token refusal.
#[cfg(feature = "host-shell")]
#[test]
fn native_shell_process_round_trips_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostShell,
        "native_shell_process.c",
        "native_shell_process",
        true,
        false,
        |_| vec!["-DFLIGHT_HOST_SHELL=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi native shell process: ok"
    );
}

// The native software canvas host from strict C: its lent capability creates surfaces through the
// canvas surface routes, a fresh surface reads back transparent, and a destroyed, NULL, forged or
// other host refuses without writing. Reads from another thread are serialized, not refused.
#[cfg(feature = "host-canvas")]
#[test]
fn native_canvas_host_lends_surfaces_and_reads_them_back_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostCanvas,
        "native_canvas_host.c",
        "native_canvas_host",
        true,
        false,
        |_| vec!["-DFLIGHT_HOST_CANVAS=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi native canvas host: ok"
    );
}

// A strict-C scene drawn through the canvas renderer into a native canvas surface reads back its
// known pixels, a clip and a visibility change reach the next frame, and the lent capability is
// never reclaimed as a box.
#[cfg(feature = "host-canvas")]
#[test]
fn native_canvas_scene_renders_through_the_canvas_renderer_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostCanvas,
        "native_canvas_scene.c",
        "native_canvas_scene",
        true,
        false,
        |_| vec!["-DFLIGHT_HOST_CANVAS=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi native canvas scene: ok"
    );
}

#[cfg(feature = "host-winit")]
#[test]
fn winit_alone_lays_out_and_draws_rich_text_into_caller_pixels() {
    let text = text_fixture::write();
    let Some(consumer) = z_compile_and_link(
        Library::HostWinit,
        "native_canvas_rich_text.c",
        "winit_rich_text_pixels",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_WINIT=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().arg(&text.font).output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi winit rich text pixels: ok"
    );
}

// A caller-owned native Canvas surface renders rich text through the public scene path from strict C:
// two runs of "AA" read back in their own formatted colours.
#[cfg(all(feature = "host-canvas", feature = "host-text"))]
#[test]
fn native_canvas_surface_draws_rich_text_through_the_public_scene_path_under_sanitizers() {
    let text = text_fixture::write();
    let Some(consumer) = z_compile_and_link(
        Library::HostCanvasText,
        "native_canvas_rich_text.c",
        "native_canvas_rich_text",
        true,
        false,
        |_| {
            return vec![
                "-DFLIGHT_HOST_CANVAS=1".to_string(),
                "-DFLIGHT_HOST_TEXT=1".to_string(),
            ];
        },
    ) else {
        return;
    };
    let output = consumer.command().arg(&text.font).output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi native canvas rich text: ok"
    );
}

// A canvas host created over a live text host draws a text label in the generated font through the
// canvas renderer from strict C: the glyph's pixels read back in the label's color, and once the
// text host is disposed the canvas host keeps drawing but text draws nothing.
#[cfg(all(feature = "host-canvas", feature = "host-text"))]
#[test]
fn native_canvas_host_draws_text_through_a_text_host_under_sanitizers() {
    let text = text_fixture::write();
    let Some(consumer) = z_compile_and_link(
        Library::HostCanvasText,
        "native_canvas_text.c",
        "native_canvas_text",
        true,
        false,
        |_| {
            return vec![
                "-DFLIGHT_HOST_CANVAS=1".to_string(),
                "-DFLIGHT_HOST_TEXT=1".to_string(),
            ];
        },
    ) else {
        return;
    };
    let output = consumer.command().arg(&text.font).output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi native canvas text: ok"
    );
}

// A rich text node and a gradient-filled shape drawn on the headless WGPU host from strict C:
// both rasterize into native canvas surfaces, the WGPU canvas image host lends them to the renderer
// as live external images, and the frame reads back the glyph in its colour and the gradient's two
// ends. A destroyed canvas image host refuses its capability, and the renderer keeps drawing what
// it already uploaded.
#[cfg(all(
    feature = "host-canvas-wgpu",
    feature = "host-headless",
    feature = "host-text"
))]
#[test]
fn headless_wgpu_draws_rich_text_and_gradients_through_the_canvas_image_host_under_sanitizers() {
    let text = text_fixture::write();
    let Some(consumer) = z_compile_and_link(
        Library::HostCanvasWgpu,
        "headless_canvas_wgpu.c",
        "headless_canvas_wgpu",
        true,
        false,
        |_| {
            return [
                "-DFLIGHT_HOST_CANVAS=1",
                "-DFLIGHT_HOST_CANVAS_WGPU=1",
                "-DFLIGHT_HOST_IMAGE_WGPU=1",
                "-DFLIGHT_HOST_TEXT=1",
            ]
            .map(str::to_string)
            .to_vec();
        },
    ) else {
        return;
    };
    let output = consumer.command().arg(&text.font).output().unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi headless canvas wgpu: ok"
    );
}

// The child process reads and checks the two real Unix stream endpoints used from strict C.
#[cfg(all(unix, feature = "host-ipc-unix"))]
#[test]
fn unix_ipc_host_preserves_target_identity_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostIpcUnix,
        "ipc_unix_host.c",
        "ipc_unix_host",
        true,
        false,
        |_| vec!["-DFLIGHT_HOST_IPC_UNIX=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().output().unwrap();
    assert!(
        output.status.success(),
        "Unix IPC C consumer failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi Unix IPC host: ok"
    );
}

#[cfg(all(unix, feature = "host-ipc-unix"))]
#[test]
fn unix_ipc_receive_dispatches_real_stream_messages_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostIpcUnix,
        "ipc_unix_receive.c",
        "ipc_unix_receive",
        true,
        false,
        |_| vec!["-DFLIGHT_HOST_IPC_UNIX=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().output().unwrap();
    assert!(
        output.status.success(),
        "Unix IPC receive C consumer failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi Unix IPC receive: ok"
    );
}

#[cfg(all(unix, feature = "host-ipc-unix"))]
#[test]
fn unix_ipc_invoke_correlates_real_stream_replies_under_sanitizers() {
    let Some(consumer) = z_compile_and_link(
        Library::HostIpcUnix,
        "ipc_unix_invoke.c",
        "ipc_unix_invoke",
        true,
        false,
        |_| vec!["-DFLIGHT_HOST_IPC_UNIX=1".to_string()],
    ) else {
        return;
    };
    let output = consumer.command().output().unwrap();
    assert!(
        output.status.success(),
        "Unix IPC invoke C consumer failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi Unix IPC invoke: ok"
    );
}

// The WGPU image owner from strict C: one glTF texture resolves and one gets a real HTTP failure.
// Resolver-scoped failure guards isolate their retained C clocks and logs, then release both
// contexts exactly once. Every owner is torn down before the successful immutable source is first
// uploaded by a headless WGPU render; a stale capability is refused before another request leaves.
#[cfg(all(
    feature = "host-headless",
    feature = "host-image-codecs",
    feature = "host-image-wgpu",
    feature = "host-net",
    feature = "host-sdl-services"
))]
#[test]
fn wgpu_image_host_loads_signals_survives_shutdown_and_renders_from_strict_c() {
    let png = image_codecs_fixtures::solid_png();
    let server = wgpu_image_scene3d_loopback::start(png);
    let url = format!("http://{}", server.address);
    let Some(consumer) = z_compile_and_link(
        Library::HostImageWgpuScene3d,
        "wgpu_image_host_scene3d.c",
        "wgpu_image_host_scene3d",
        true,
        false,
        |_| Vec::new(),
    ) else {
        return;
    };
    let root = consumer
        .executable
        .parent()
        .unwrap()
        .join(format!("wgpu-image-scene3d-storage-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let result = consumer
        .command()
        .arg(&url)
        .arg(root.canonicalize().unwrap())
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEODRIVER", "dummy")
        .output()
        .unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert!(
        result.status.success(),
        "WGPU image Scene3D C consumer failed:\n{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "flight-ffi WGPU image Scene3D: ok"
    );
    assert_eq!(
        server.paths(),
        [
            "/scene.gltf",
            "/missing/scene.gltf",
            "/pattern.png",
            "/missing/pattern.png"
        ],
        "the image host must isolate success and failure and refuse the stale loan before another request"
    );
}

// The bounded Y4M owner from strict C: a tiny authored frame loads from both a data URL and the
// portable Blob API, a foreign owner cannot attach it, the six VideoTexture roots feed the generic
// texture carrier and a real headless WGPU render, Blob revocation and host shutdown clear their
// retained owners, then repeated resource and owner teardown leaves retained handles inert.
#[cfg(all(feature = "host-headless", feature = "host-video-wgpu"))]
#[test]
fn wgpu_video_host_loads_isolates_releases_and_renders_from_strict_c() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostVideoWgpu,
        "wgpu_video_host.c",
        "wgpu_video_host",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi WGPU video: ok"
        );
    }
}

// Render objects outliving their host, under the sanitizers: a pass open on a non-empty scene
// across the destroy, and states drawing on other threads while it happens.
#[cfg(feature = "host-headless")]
#[test]
fn headless_teardown_outlives_its_host_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "headless_teardown.c",
        "headless_teardown",
        true,
        false,
    ) {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.trim(), "flight-ffi headless teardown: ok");
    }
}

#[cfg(feature = "host-headless")]
#[test]
fn headless_host_sanitizer_probe_detects_a_leaked_adapter_name() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::HostHeadless,
        "headless_host.c",
        "headless_host-leak-probe",
        true,
        true,
    ) {
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "LeakSanitizer accepted a deliberately leaked adapter name"
        );
        assert!(
            diagnostics.contains("LeakSanitizer") && diagnostics.contains("detected memory leaks"),
            "deliberate adapter name leak did not produce a live LeakSanitizer report:\n{diagnostics}"
        );
    }
}

// A headless consumer runs on the software Vulkan driver alone, so its frames do not depend on which
// other drivers the machine has installed; a consumer without the host section is left unpinned.
#[test]
fn headless_consumers_run_pinned_to_the_software_vulkan_driver() {
    let icd = PathBuf::from("/usr/share/vulkan/icd.d/lvp_icd.json");
    let pinned = CConsumer {
        executable: PathBuf::from("headless-consumer"),
        sanitizer_runtimes: None,
        software_vulkan_icd: Some(icd.clone()),
    }
    .command();
    let unpinned = CConsumer {
        executable: PathBuf::from("consumer"),
        sanitizer_runtimes: None,
        software_vulkan_icd: None,
    }
    .command();
    for variable in ["VK_DRIVER_FILES", "VK_ICD_FILENAMES"] {
        let value = pinned
            .get_envs()
            .find(|(name, _)| *name == variable)
            .and_then(|(_, value)| value);
        assert_eq!(value, Some(icd.as_os_str()), "{variable}");
        assert!(
            unpinned.get_envs().all(|(name, _)| name != variable),
            "{variable}"
        );
    }
}

// The host section's declarations exist only for a consumer that defines the guard macro: the
// same header compiled without it must leave every host name free.
#[cfg(feature = "host-headless")]
#[test]
fn headless_host_section_stays_hidden_without_its_guard_macro() {
    let header = fs::read_to_string(Path::new(env!("OUT_DIR")).join("flight_ffi.h")).unwrap();
    assert!(header.contains(
        "#ifdef FLIGHT_HOST_HEADLESS\ntypedef struct FlightHeadlessHost FlightHeadlessHost;\n"
    ));
    let work_dir = Path::new(env!("OUT_DIR")).join("flight-ffi-c-host-section-guard");
    fs::create_dir_all(&work_dir).unwrap();
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(&work_dir)
        .get_compiler();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("c_consumer")
        .join("host_section_guard.c");
    let mut compile = compiler.to_command();
    compile
        .args([
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
            "-fsyntax-only",
        ])
        .arg(format!("-I{}", env!("OUT_DIR")))
        .arg(&source);
    run(
        &mut compile,
        "compile the guard probe without FLIGHT_HOST_HEADLESS",
    );
    let mut guarded = compiler.to_command();
    guarded
        .args(["-std=c11", "-fsyntax-only", "-DFLIGHT_HOST_HEADLESS"])
        .arg(format!("-I{}", env!("OUT_DIR")))
        .arg(&source);
    assert!(
        !guarded.output().unwrap().status.success(),
        "the guard probe compiled with FLIGHT_HOST_HEADLESS defined"
    );
}

// The same scene, rendered once by the strict C program through the generated externs on the
// device and target the headless host lends and once through the Rust API on a Rust-created
// headless host, reads back identically within HEADLESS_RENDER_TOLERANCE per channel. The scene's
// known fills are checked on the Rust frame first, and a perturbed copy must be rejected, so the
// comparison cannot pass on two blank or two wrong frames.
#[cfg(feature = "host-headless")]
#[test]
fn headless_render_from_c_matches_the_same_scene_rendered_through_rust() {
    let work_dir = Path::new(env!("OUT_DIR")).join("flight-ffi-c-headless-render-scene");
    fs::create_dir_all(&work_dir).unwrap();
    let scene = work_dir.join("scene.svg");
    let pixels = work_dir.join("c-frame.rgba");
    fs::write(&scene, HEADLESS_RENDER_SVG).unwrap();
    let _ = fs::remove_file(&pixels);
    let Some(output) = z_compile_link_and_run_with_args(
        Library::HostHeadless,
        "headless_render.c",
        "headless_render",
        true,
        false,
        &[&scene, &pixels],
    ) else {
        return;
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "flight-ffi headless render: ok");
    let from_c = fs::read(&pixels).unwrap();
    let from_rust = headless_render::render_reference_scene(HEADLESS_RENDER_SVG)
        .expect("the C program found an adapter, so the Rust reference must too");
    let size = (headless_render::WIDTH * headless_render::HEIGHT * 4) as usize;
    assert_eq!((from_c.len(), from_rust.len()), (size, size));

    for (x, y, rgba) in headless_render::KNOWN_PIXELS {
        assert_eq!(
            headless_render::pixel(&from_rust, x, y),
            rgba,
            "the Rust reference misses the scene's known fill at ({x}, {y})"
        );
    }
    let mut perturbed = from_rust.clone();
    perturbed[size / 2] ^= 0x40;
    assert_eq!(
        headless_render::count_mismatches(&from_rust, &perturbed, HEADLESS_RENDER_TOLERANCE),
        1,
        "the comparison does not see a one-pixel difference"
    );
    let mismatches =
        headless_render::count_mismatches(&from_rust, &from_c, HEADLESS_RENDER_TOLERANCE);
    assert_eq!(
        mismatches, 0,
        "{mismatches} pixels differ beyond {HEADLESS_RENDER_TOLERANCE} per channel between the C and Rust frames"
    );
}

#[cfg(feature = "host-headless")]
#[test]
fn headless_render_sanitizer_probe_detects_a_leaked_node() {
    let work_dir = Path::new(env!("OUT_DIR")).join("flight-ffi-c-headless-render-leak");
    fs::create_dir_all(&work_dir).unwrap();
    let scene = work_dir.join("scene.svg");
    let pixels = work_dir.join("c-frame.rgba");
    fs::write(&scene, HEADLESS_RENDER_SVG).unwrap();
    let Some(output) = z_compile_link_and_run_with_args(
        Library::HostHeadless,
        "headless_render.c",
        "headless_render-leak-probe",
        true,
        true,
        &[&scene, &pixels],
    ) else {
        return;
    };
    let diagnostics = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "LeakSanitizer accepted a deliberately leaked node"
    );
    assert!(
        diagnostics.contains("LeakSanitizer") && diagnostics.contains("detected memory leaks"),
        "deliberate node leak did not produce a live LeakSanitizer report:\n{diagnostics}"
    );
}

// Built-in renderers bound from C to a node's standard kind and to a caller's own kind: the
// custom kind draws only once it is bound, and foreign, forged and NULL handles are refused.
#[test]
fn renderer_binding_draws_a_custom_kind_with_a_built_in_renderer_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "renderer_binding.c",
        "renderer_binding",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi renderer binding: ok"
        );
    }
}

// The binding program leaks its custom-kind scene root under `FLIGHT_FFI_DELIBERATE_LEAK`. The program
// runs on a joined worker thread, so no stale copy of the root's address survives on a live stack for
// LeakSanitizer's conservative scan to mistake for a reference. Each run must complete the
// program's own checks and then fail only through LeakSanitizer's leak report, never through a
// sanitizer that could not start; runs under environments of different sizes shift the stack, so
// the detection cannot depend on one layout.
#[test]
fn renderer_binding_sanitizer_probe_detects_a_leaked_scene_root() {
    let Some(consumer) = z_compile_and_link(
        Library::StandInWgpuHost,
        "renderer_binding.c",
        "renderer_binding-leak-probe",
        true,
        true,
        |_| Vec::new(),
    ) else {
        return;
    };
    for padding in [0, 1, 17, 64, 255] {
        let output = consumer
            .command()
            .env("FLIGHT_FFI_PROBE_PADDING", "x".repeat(padding))
            .output()
            .unwrap();
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi renderer binding: ok",
            "the leak probe did not complete its own checks (padding {padding}):\n{diagnostics}"
        );
        assert!(
            !diagnostics.contains("LeakSanitizer has encountered a fatal error")
                && !diagnostics.contains("ERROR: AddressSanitizer"),
            "the sanitizer failed for a reason other than the leak (padding {padding}):\n{diagnostics}"
        );
        assert_eq!(
            output.status.code(),
            Some(SANITIZER_EXIT_CODE),
            "LeakSanitizer accepted a deliberately leaked scene root (padding {padding}):\n{diagnostics}"
        );
        assert!(
            diagnostics.contains("ERROR: LeakSanitizer: detected memory leaks")
                && diagnostics.contains("Direct leak of"),
            "deliberate scene root leak did not produce a live LeakSanitizer report:\n{diagnostics}"
        );
    }
}

// Every producer of every family offered by a cast to every built-in consumer and to the owned free,
// in C and through the generated HashLink primitives: only the consumer's own family is accepted and
// nothing is freed.
#[test]
fn renderer_census_refuses_every_producer_of_another_family_under_sanitizers() {
    for (stem, through_hashlink) in [
        ("renderer_census", false),
        ("renderer_census-hashlink", true),
    ] {
        let Some(consumer) = z_compile_and_link(
            Library::StandInWgpuHost,
            "renderer_census.c",
            stem,
            true,
            false,
            |work_dir| z_write_census_includes(work_dir, through_hashlink),
        ) else {
            return;
        };
        let output = run(&mut consumer.command(), "run the renderer census");
        let lane = if through_hashlink { "hashlink" } else { "c" };
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            format!(
                "flight-ffi renderer census ({lane}): ok {}",
                z_builtin_renderer_producers().len()
            )
        );
    }
}

// Strict C refuses, without a cast, every producer's handle where another family's is expected, and
// every borrowed handle, the mesh lookup's included, where the owned free expects an owned copy;
// a handle of the consumer's own family compiles.
#[test]
fn builtin_renderer_handles_of_another_family_do_not_compile() {
    if env!("FLIGHT_FFI_TARGET") != env!("FLIGHT_FFI_HOST") {
        return;
    }
    let work_dir = Path::new(env!("OUT_DIR")).join("flight-ffi-builtin-family-negative");
    fs::create_dir_all(&work_dir).unwrap();
    let mut sources: Vec<(String, String)> = Vec::new();
    let mut families = std::collections::BTreeSet::new();
    for (family, producer) in z_builtin_renderer_producers() {
        if families.insert(family.clone()) {
            sources.push((family, format!("{producer}()")));
        }
    }
    assert_eq!(sources.len(), 7);
    sources.push((
        "FlightBuiltinWgpuMeshMaterialRenderer".to_string(),
        "flight_get_wgpu_mesh_material_renderer(state, \"probe\")".to_string(),
    ));
    let consumers = [
        (
            "FlightBuiltinWgpuNodeRenderer",
            "flight_register_wgpu_node_renderer(state, \"probe\", HANDLE);",
        ),
        (
            "FlightBuiltinWgpuNodeRenderer",
            "flight_register_wgpu_render_cache_node_renderer(state, HANDLE);",
        ),
        (
            "FlightBuiltinGlNodeRenderer",
            "flight_register_gl_node_renderer(state, \"probe\", HANDLE);",
        ),
        (
            "FlightBuiltinWgpuMeshMaterialRenderer",
            "flight_register_wgpu_mesh_material_renderer(state, \"probe\", HANDLE);",
        ),
        (
            "FlightBuiltinWgpuQuadMaterialRenderer",
            "flight_register_wgpu_quad_material_renderer(state, \"probe\", HANDLE);",
        ),
        (
            "FlightBuiltinWgpuRenderPreset",
            "flight_register_wgpu_render_preset(state, HANDLE);",
        ),
        (
            "an owned renderer copy",
            "flight_free_wgpu_quad_material_renderer(HANDLE);",
        ),
    ];
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(&work_dir)
        .get_compiler();
    let mut accepted = 0;
    for (index, (family, handle)) in sources.iter().enumerate() {
        for (consumer_index, (takes, call)) in consumers.iter().enumerate() {
            let source = work_dir.join(format!("handle_{index}_{consumer_index}.c"));
            fs::write(
                &source,
                format!(
                    "#include \"flight_ffi.h\"\nvoid probe(void *state);\nvoid probe(void *state) {{\n  (void)state;\n  {}\n}}\n",
                    call.replace("HANDLE", handle)
                ),
            )
            .unwrap();
            let mut compile = compiler.to_command();
            compile
                .args(["-std=c11", "-Wall", "-Wextra", "-Wpedantic", "-Werror"])
                .arg(format!("-I{}", env!("OUT_DIR")))
                .arg("-c")
                .arg(&source)
                .arg("-o")
                .arg(work_dir.join(format!("handle_{index}_{consumer_index}.o")));
            let compiled = compile.output().unwrap();
            let diagnostics = String::from_utf8_lossy(&compiled.stderr);
            if family == takes {
                assert!(
                    compiled.status.success(),
                    "{handle} was refused where its own family is taken:\n{diagnostics}"
                );
                accepted += 1;
            } else {
                assert!(
                    !compiled.status.success(),
                    "strict C accepted {handle} ({family}) where {takes} is taken"
                );
                assert!(
                    diagnostics.contains("incompatible-pointer-types")
                        || diagnostics.contains("discarded-qualifiers"),
                    "{handle} into {takes} failed for an unexpected reason:\n{diagnostics}"
                );
            }
        }
    }
    assert_eq!(accepted, 7);
}

#[test]
fn render_pass_bracket_links_static_library_and_runs() {
    if let Some(output) =
        z_compile_link_and_run("render_pass_bracket.c", "render_pass_bracket", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi render pass bracket: ok"
        );
    }
}

#[test]
fn render_pass_live_sequence_matches_the_native_reference_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "render_pass_live.c",
        "render_pass_live",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi render pass live: ok"
        );
    }
}

#[test]
fn render_pass_live_sanitizer_probe_detects_a_leaked_scene_root() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "render_pass_live.c",
        "render_pass_live-leak-probe",
        true,
        true,
    ) {
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "LeakSanitizer accepted a deliberately leaked scene root"
        );
        assert!(
            diagnostics.contains("LeakSanitizer") && diagnostics.contains("detected memory leaks"),
            "deliberate scene root leak did not produce a live LeakSanitizer report:\n{diagnostics}"
        );
    }
}

#[test]
fn render_pass_bracket_sanitizer_probe_detects_a_leaked_scene_source() {
    if let Some(output) = z_compile_link_and_run(
        "render_pass_bracket.c",
        "render_pass_bracket-leak-probe",
        true,
        true,
    ) {
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "LeakSanitizer accepted a deliberately leaked scene source"
        );
        assert!(
            diagnostics.contains("LeakSanitizer") && diagnostics.contains("detected memory leaks"),
            "deliberate scene source leak did not produce a live LeakSanitizer report:\n{diagnostics}"
        );
    }
}

// The render-state projection from strict C: wgpu instantiations of `S: RenderState` generics run
// on a live state, refuse NULL with their failure values and release owned returns through their
// paired frees.
#[test]
fn render_state_instantiations_run_on_a_live_wgpu_state_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "render_state_instantiation.c",
        "render_state_instantiation",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi render state instantiation: ok"
        );
    }
}

#[test]
fn scene3d_render_snapshots_stay_owned_and_refuse_a_borrowed_state_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "scene3d_render_snapshot.c",
        "scene3d_render_snapshot",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi scene3d render snapshot: ok"
        );
    }
}

#[test]
fn scene3d_pipeline_coverage_reads_its_kind_lists_on_a_live_state_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "scene3d_pipeline_coverage.c",
        "scene3d_pipeline_coverage",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi scene3d pipeline coverage: ok"
        );
    }
}

// Default struct constructors from strict C: an options struct is created at its default, filled
// field by field, consumed, and released by its own free before the result is used.
#[test]
fn default_struct_constructors_fill_and_release_options_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "default_struct_constructor.c",
        "default_struct_constructor",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi default struct constructor: ok"
        );
    }
}

// A 3D joint crosses as its concrete handle into its kind's add and as an upcast erased handle
// into remove, invalidate and break; the world matches by identity, and the erased handle keeps the
// joint alive after the concrete handle is freed.
#[test]
fn physics3d_joints_cross_as_concrete_and_upcast_handles_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "physics3d_joint_handle.c",
        "physics3d_joint_handle",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi physics3d joint handle: ok"
        );
    }
}

// A 2D joint crosses as its concrete factory handle and, through a per-kind upcast, as the erased
// handle add, remove and invalidate take; the world matches by identity, and the erased handle keeps
// the joint alive after the concrete handle is freed.
#[test]
fn physics2d_joints_cross_as_concrete_and_upcast_handles_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "physics2d_joint_handle.c",
        "physics2d_joint_handle",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi physics2d joint handle: ok"
        );
    }
}

// Spatial queries fill a caller-owned Vec<i32> handle: each query replaces the list with the
// matching ids, and another list family or NULL is refused without effect.
#[test]
fn spatial_queries_fill_caller_owned_id_lists_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("spatial_query_ids.c", "spatial_query_ids", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi spatial query ids: ok"
        );
    }
}

// Options structs with no derived default are built from their required fields with every optional
// field absent; strings are copied and values holding shared handles are cloned, so the options
// outlive the caller's inputs.
#[test]
fn options_field_constructors_copy_required_fields_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "options_field_constructor.c",
        "options_field_constructor",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi options field constructor: ok"
        );
    }
}

// The spritesheet and bitmap font format registries are created through their state seams, and a
// format kind crosses as C text that is refused when NULL or invalid UTF-8.
#[test]
fn format_registries_take_kinds_as_c_text_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "format_registry_seam.c",
        "format_registry_seam",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi format registry seam: ok"
        );
    }
}

// The SDK's own reachability options constructor crosses with its real signature: the url is
// copied and a NaN timeout is absent; every generated accessor reads and rewrites the result.
#[test]
fn connectivity_reachability_options_cross_through_the_sdk_constructor_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "connectivity_reachability_options.c",
        "connectivity_reachability_options",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi connectivity reachability options: ok"
        );
    }
}

// The tilemap and tileset registries are generic kind maps created through marked state seams;
// detection, lookup and unregistration take kinds as C text.
#[test]
fn tilemap_registries_open_through_generic_state_seams_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "tilemap_registry_seam.c",
        "tilemap_registry_seam",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi tilemap registry seam: ok"
        );
    }
}

// The asset descriptor's one C representation is its shared handle: accessors lock it and one free
// releases it.
#[test]
fn asset_descriptors_cross_as_one_shared_handle_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("asset_descriptor.c", "asset_descriptor", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi asset descriptor: ok"
        );
    }
}

// A statechart is authored in C from typed record constructors and list handles, finished as one
// shared chart, and run by an instance after the caller releases its chart handle.
#[test]
fn statecharts_are_authored_and_run_from_c_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "statechart_authoring.c",
        "statechart_authoring",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi statechart authoring: ok"
        );
    }
}

// A host capability bundle is built only from borrowed host capabilities; NULL ones are refused.
#[test]
fn resource_loader_context_refuses_missing_host_capabilities_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "resource_loader_context.c",
        "resource_loader_context",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi resource loader context: ok"
        );
    }
}

// A union is built in C from a concrete value through its variant constructor: the union owns a
// copy, so the value is freed first, and colliders built from it carry its size into physics.
#[test]
fn enum_variant_constructors_copy_concrete_values_into_owned_unions_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run(
        "enum_variant_constructor.c",
        "enum_variant_constructor",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi enum variant constructor: ok"
        );
    }
}

// The render view lowering from strict C: one call borrows state, target and viewport together,
// resizes to the device extent, refuses NULL parts, contains a backend panic, and retains nothing.
#[test]
fn render_view_resize_borrows_its_parts_for_one_call_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "render_view_resize.c",
        "render_view_resize",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi render view resize: ok"
        );
    }
}

// A host-issued Canvas capability creates surfaces through the caller-owned routing table. The
// table retains exact provenance, refuses foreign-thread mutation and cannot be freed while a
// route remains; the host's owned clone refuses new work after the issuing host is destroyed.
#[test]
fn canvas_host_surface_routes_preserve_host_and_creator_thread_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "canvas_host_surfaces.c",
        "canvas_host_surfaces",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi canvas host surfaces: ok"
        );
    }
}

// The private native drawable never crosses C: a real raster host produces one surface, the
// generated constructor clones that surface's private identity, and strict C observes the shared
// pixels and owner-controlled lifetime through the resulting surface.
#[test]
fn canvas_surface_native_handle_is_lent_from_a_real_host_surface_under_sanitizers() {
    if let Some(output) = z_compile_link_and_run_against(
        Library::StandInWgpuHost,
        "native_canvas_surface_handle.c",
        "native_canvas_surface_handle",
        true,
        false,
    ) {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi native canvas surface handle: ok"
        );
    }
}

// The node-trait dispatch from strict C: one wrapper per `T: ShapeNode` generic runs on a Shape,
// refuses other kinds and NULL, and refuses an aliased copy instead of deadlocking.
#[test]
fn shape_node_dispatch_runs_on_concrete_shapes_under_sanitizers() {
    if let Some(output) =
        z_compile_link_and_run("shape_node_dispatch.c", "shape_node_dispatch", true, false)
    {
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "flight-ffi shape node dispatch: ok"
        );
    }
}

#[test]
#[should_panic(expected = "refusing a nested Cargo build")]
fn ci_requires_every_used_static_library_to_be_prebuilt() {
    let _ = prebuilt_static_library_path_with(Library::StandInWgpuHost, |name| {
        return (name == "CI").then(|| OsString::from("true"));
    });
}

#[test]
fn prebuilt_static_library_paths_are_selected_by_variant() {
    let executable = env::current_exe().unwrap();
    let selected = prebuilt_static_library_path_with(Library::Default, |name| {
        assert_eq!(name, "FLIGHT_FFI_PREBUILT_DEFAULT");
        return Some(executable.clone().into_os_string());
    });
    assert_eq!(selected.as_deref(), Some(executable.as_path()));
    assert_eq!(
        prebuilt_static_library_path_with(Library::Default, |_| None),
        None
    );
    let selected = prebuilt_static_library_path_with(Library::StandInWgpuHost, |name| {
        assert_eq!(name, "FLIGHT_FFI_PREBUILT_STAND_IN_WGPU_HOST");
        return Some(executable.clone().into_os_string());
    });
    assert_eq!(selected.as_deref(), Some(executable.as_path()));
    let selected = prebuilt_static_library_path_with(Library::HostHeadless, |name| {
        assert_eq!(name, "FLIGHT_FFI_PREBUILT_HOST_HEADLESS");
        return Some(executable.clone().into_os_string());
    });
    assert_eq!(selected.as_deref(), Some(executable.as_path()));
}

#[test]
fn static_library_selection_filters_library_backed_c_tests() {
    assert!(static_library_is_selected_with(
        Library::HostHeadless,
        |_| None
    ));
    let selection = OsString::from("default, stand-in-wgpu-host");
    let get_environment = |name: &str| {
        assert_eq!(name, "FLIGHT_FFI_TEST_LIBRARIES");
        return Some(selection.clone());
    };
    assert!(static_library_is_selected_with(
        Library::Default,
        get_environment
    ));
    assert!(static_library_is_selected_with(
        Library::StandInWgpuHost,
        get_environment
    ));
    assert!(!static_library_is_selected_with(
        Library::HostHeadless,
        get_environment
    ));
    assert!(static_library_is_selected_with(
        Library::HostHeadless,
        |_| Some(OsString::from("host-headless"))
    ));
}

#[test]
#[should_panic(expected = "unknown flight-ffi test library")]
fn static_library_selection_rejects_unknown_variants() {
    let _ = static_library_is_selected_with(Library::Default, |name| {
        assert_eq!(name, "FLIGHT_FFI_TEST_LIBRARIES");
        return Some(OsString::from("missing"));
    });
}

#[test]
#[should_panic(expected = "unknown flight-ffi test library")]
fn static_library_selection_rejects_an_empty_variant() {
    let _ = static_library_is_selected_with(Library::Default, |name| {
        assert_eq!(name, "FLIGHT_FFI_TEST_LIBRARIES");
        return Some(OsString::new());
    });
}

// `cargo test` compiles the library only as a test harness, never as its declared `staticlib`, so
// a local run builds each required archive once with the outer Cargo and locates it through its
// artifact messages. CI supplies explicit prebuilt paths instead: nested Cargo processes serialize
// on the outer build's locks and turn every C consumer into another Cargo startup. The test only
// runs when the target is the host, so a host build matches the consumer's target. The stand-in and
// host builds add their feature's producers and keep their own target directories, so they never
// replace the default archive another consumer links. Test-only stand-in producers deliberately
// stay out of the public header and are declared by their C consumers, so those consumers compile
// against the test binary's default-feature header while linking the stand-in archive.
fn build_static_library(library: Library) -> PathBuf {
    static LIBRARIES: OnceLock<Mutex<HashMap<Library, PathBuf>>> = OnceLock::new();
    let mut libraries = LIBRARIES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap();
    if let Some(path) = libraries.get(&library) {
        return path.clone();
    }
    let path = prebuilt_static_library_path(library).unwrap_or_else(|| {
        return snapshot_static_library(library, &build_static_library_with_cargo(library));
    });
    libraries.insert(library, path.clone());
    return path;
}

// The default, SDL and winit builds share the outer target directory, so each later build
// rewrites the same uplifted `libflight_ffi.a`. The cache hands out a per-variant copy taken while
// the lock is held, so a cached path keeps naming the archive that variant built.
fn snapshot_static_library(library: Library, built: &Path) -> PathBuf {
    let profile_dir = Path::new(env!("OUT_DIR"))
        .ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent)
        .expect("OUT_DIR sits inside the profile's build directory");
    let directory = profile_dir
        .join("flight-ffi-archives")
        .join(format!("{library:?}"));
    fs::create_dir_all(&directory).unwrap();
    let snapshot = directory.join("libflight_ffi.a");
    fs::copy(built, &snapshot).unwrap();
    return snapshot;
}

fn build_static_library_with_cargo(library: Library) -> PathBuf {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command
        .args(["build", "--package", "flight-ffi", "--lib"])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(env!("CARGO_MANIFEST_DIR"));
    let isolated_build = match library {
        Library::Default => None,
        #[cfg(feature = "glsl-to-wgsl")]
        Library::GlslToWgsl => Some(("glsl-to-wgsl", "flight-ffi-glsl-to-wgsl")),
        Library::HostHeadless => Some(("host-headless", "flight-ffi-host-headless")),
        #[cfg(feature = "host-audio-codecs")]
        Library::HostAudioCodecs => Some(("host-audio-codecs", "flight-ffi-host-audio-codecs")),
        #[cfg(feature = "host-openal")]
        Library::HostOpenAl => Some(("host-openal", "flight-ffi-host-openal")),
        #[cfg(all(
            feature = "host-media-foundation",
            feature = "host-video-gl",
            feature = "host-video-wgpu"
        ))]
        Library::HostMediaFoundation => Some((
            "host-media-foundation,host-video-gl,host-video-wgpu",
            "flight-ffi-host-media-foundation",
        )),
        #[cfg(all(
            feature = "host-audiotoolbox",
            feature = "host-gstreamer",
            feature = "host-mediacodec",
            feature = "host-videotoolbox",
            feature = "host-video-gl",
            feature = "host-video-wgpu"
        ))]
        Library::HostPlatformCodecs => Some((
            "host-audiotoolbox,host-gstreamer,host-mediacodec,host-videotoolbox,host-video-gl,host-video-wgpu",
            "flight-ffi-host-platform-codecs",
        )),
        #[cfg(feature = "host-image-codecs")]
        Library::HostImageCodecs => Some(("host-image-codecs", "flight-ffi-host-image-codecs")),
        #[cfg(all(
            feature = "host-headless",
            feature = "host-image-codecs",
            feature = "host-image-wgpu",
            feature = "host-net",
            feature = "host-sdl-services"
        ))]
        Library::HostImageWgpuScene3d => Some((
            "host-headless,host-image-wgpu,host-net,host-sdl-services",
            "flight-ffi-host-image-wgpu-scene3d",
        )),
        #[cfg(all(feature = "host-headless", feature = "host-video-wgpu"))]
        Library::HostVideoWgpu => Some((
            "host-headless,host-video-wgpu",
            "flight-ffi-host-video-wgpu",
        )),
        #[cfg(all(feature = "host-sdl", feature = "host-video-gl"))]
        Library::HostVideoGl => Some(("host-sdl,host-video-gl", "flight-ffi-host-video-gl")),
        #[cfg(feature = "host-net")]
        Library::HostNet => Some(("host-net", "flight-ffi-host-net")),
        #[cfg(all(feature = "host-net", feature = "host-text"))]
        Library::HostNetText => Some(("host-net,host-text", "flight-ffi-host-net-text")),
        #[cfg(all(unix, feature = "host-ipc-unix"))]
        Library::HostIpcUnix => Some(("host-ipc-unix", "flight-ffi-host-ipc-unix")),
        #[cfg(feature = "host-canvas")]
        Library::HostCanvas => Some(("host-canvas", "flight-ffi-host-canvas")),
        #[cfg(all(feature = "host-canvas", feature = "host-text"))]
        Library::HostCanvasText => Some(("host-canvas,host-text", "flight-ffi-host-canvas-text")),
        #[cfg(all(
            feature = "host-canvas-gl",
            feature = "host-sdl",
            feature = "host-text"
        ))]
        Library::HostCanvasGl => Some((
            "host-canvas-gl,host-sdl,host-text",
            "flight-ffi-host-canvas-gl",
        )),
        #[cfg(all(
            feature = "host-canvas-wgpu",
            feature = "host-headless",
            feature = "host-text"
        ))]
        Library::HostCanvasWgpu => Some((
            "host-canvas-wgpu,host-headless,host-text",
            "flight-ffi-host-canvas-wgpu",
        )),
        #[cfg(feature = "host-platform-native")]
        Library::HostPlatformNative => {
            Some(("host-platform-native", "flight-ffi-host-platform-native"))
        }
        #[cfg(feature = "host-shell")]
        Library::HostShell => Some(("host-shell", "flight-ffi-host-shell")),
        Library::StandInWgpuHost => Some(("stand-in-wgpu-host", "flight-ffi-stand-in-wgpu-host")),
        #[cfg(feature = "host-sdl")]
        Library::HostSdl => {
            command.args(["--locked", "--features", "host-sdl"]);
            None
        }
        #[cfg(feature = "host-sdl-services")]
        Library::HostSdlServices => {
            command.args(["--locked", "--features", "host-sdl-services"]);
            None
        }
        #[cfg(feature = "host-text")]
        Library::HostText => Some(("host-text", "flight-ffi-host-text")),
        #[cfg(feature = "native")]
        Library::Native => Some(("native", "flight-ffi-native")),
        #[cfg(feature = "host-winit")]
        Library::HostWinit => {
            command.args([
                "--locked",
                "--no-default-features",
                "--features",
                "host-winit",
            ]);
            None
        }
        #[cfg(all(feature = "caller-wgpu", feature = "host-winit"))]
        Library::HostWinitCallerWgpu => Some((
            "caller-wgpu,host-winit",
            "flight-ffi-host-winit-caller-wgpu",
        )),
    };
    if let Some((feature, directory)) = isolated_build {
        let profile_dir = Path::new(env!("OUT_DIR"))
            .ancestors()
            .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
            .and_then(Path::parent)
            .expect("OUT_DIR sits inside the profile's build directory");
        let target_dir = profile_dir.join(directory);
        command
            .args(["--features", feature, "--target-dir"])
            .arg(target_dir);
    }
    if !cfg!(debug_assertions) {
        command.arg("--release");
    }
    let built = run(&mut command, "build the flight-ffi static library");
    let messages = String::from_utf8_lossy(&built.stdout);
    let library = messages
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .flat_map(|line| line.split('"'))
        .find(|token| token.ends_with("/libflight_ffi.a"))
        .map(PathBuf::from)
        .expect("Cargo reported no flight-ffi static library artifact");
    assert!(library.is_file(), "missing {}", library.display());
    return library;
}

fn prebuilt_static_library_path(library: Library) -> Option<PathBuf> {
    return prebuilt_static_library_path_with(library, |name| env::var_os(name));
}

fn prebuilt_static_library_path_with(
    library: Library,
    get_environment: impl Fn(&str) -> Option<OsString>,
) -> Option<PathBuf> {
    let variable = static_library_environment_variable(library);
    if let Some(path) = get_environment(&variable).map(PathBuf::from) {
        assert!(
            path.is_file(),
            "{variable} does not name a flight-ffi static library: {}",
            path.display()
        );
        return Some(path);
    }
    assert!(
        get_environment("CI").is_none(),
        "{variable} is required in CI; refusing a nested Cargo build"
    );
    return None;
}

fn static_library_environment_variable(library: Library) -> String {
    return format!(
        "FLIGHT_FFI_PREBUILT_{}",
        static_library_identifier(library)
            .replace('-', "_")
            .to_ascii_uppercase()
    );
}

fn static_library_is_selected(library: Library) -> bool {
    return static_library_is_selected_with(library, |name| env::var_os(name));
}

fn static_library_is_selected_with(
    library: Library,
    get_environment: impl Fn(&str) -> Option<OsString>,
) -> bool {
    let Some(selection) = get_environment("FLIGHT_FFI_TEST_LIBRARIES") else {
        return true;
    };
    let selection = selection
        .to_str()
        .expect("FLIGHT_FFI_TEST_LIBRARIES must be UTF-8");
    let selected: Vec<_> = selection.split(',').map(str::trim).collect();
    for identifier in &selected {
        assert!(
            static_library_identifier_is_available(identifier),
            "unknown flight-ffi test library in FLIGHT_FFI_TEST_LIBRARIES: {identifier:?}"
        );
    }
    return selected.contains(&static_library_identifier(library));
}

fn static_library_identifier(library: Library) -> &'static str {
    return match library {
        Library::Default => "default",
        #[cfg(feature = "glsl-to-wgsl")]
        Library::GlslToWgsl => "glsl-to-wgsl",
        #[cfg(feature = "host-audio-codecs")]
        Library::HostAudioCodecs => "host-audio-codecs",
        Library::HostHeadless => "host-headless",
        #[cfg(feature = "host-openal")]
        Library::HostOpenAl => "host-openal",
        #[cfg(all(
            feature = "host-media-foundation",
            feature = "host-video-gl",
            feature = "host-video-wgpu"
        ))]
        Library::HostMediaFoundation => "host-media-foundation",
        #[cfg(all(
            feature = "host-audiotoolbox",
            feature = "host-gstreamer",
            feature = "host-mediacodec",
            feature = "host-videotoolbox",
            feature = "host-video-gl",
            feature = "host-video-wgpu"
        ))]
        Library::HostPlatformCodecs => "host-platform-codecs",
        #[cfg(feature = "host-image-codecs")]
        Library::HostImageCodecs => "host-image-codecs",
        #[cfg(all(
            feature = "host-headless",
            feature = "host-image-codecs",
            feature = "host-image-wgpu",
            feature = "host-net",
            feature = "host-sdl-services"
        ))]
        Library::HostImageWgpuScene3d => "host-image-wgpu-scene3d",
        #[cfg(all(feature = "host-headless", feature = "host-video-wgpu"))]
        Library::HostVideoWgpu => "host-video-wgpu",
        #[cfg(all(feature = "host-sdl", feature = "host-video-gl"))]
        Library::HostVideoGl => "host-video-gl",
        #[cfg(feature = "host-net")]
        Library::HostNet => "host-net",
        #[cfg(all(feature = "host-net", feature = "host-text"))]
        Library::HostNetText => "host-net-text",
        #[cfg(all(unix, feature = "host-ipc-unix"))]
        Library::HostIpcUnix => "host-ipc-unix",
        #[cfg(feature = "host-canvas")]
        Library::HostCanvas => "host-canvas",
        #[cfg(all(feature = "host-canvas", feature = "host-text"))]
        Library::HostCanvasText => "host-canvas-text",
        #[cfg(all(
            feature = "host-canvas-gl",
            feature = "host-sdl",
            feature = "host-text"
        ))]
        Library::HostCanvasGl => "host-canvas-gl",
        #[cfg(all(
            feature = "host-canvas-wgpu",
            feature = "host-headless",
            feature = "host-text"
        ))]
        Library::HostCanvasWgpu => "host-canvas-wgpu",
        #[cfg(feature = "host-platform-native")]
        Library::HostPlatformNative => "host-platform-native",
        #[cfg(feature = "host-shell")]
        Library::HostShell => "host-shell",
        #[cfg(feature = "host-sdl")]
        Library::HostSdl => "host-sdl",
        #[cfg(feature = "host-sdl-services")]
        Library::HostSdlServices => "host-sdl-services",
        #[cfg(feature = "host-text")]
        Library::HostText => "host-text",
        #[cfg(feature = "native")]
        Library::Native => "native",
        #[cfg(feature = "host-winit")]
        Library::HostWinit => "host-winit",
        #[cfg(all(feature = "caller-wgpu", feature = "host-winit"))]
        Library::HostWinitCallerWgpu => "host-winit-caller-wgpu",
        Library::StandInWgpuHost => "stand-in-wgpu-host",
    };
}

fn static_library_identifier_is_available(identifier: &str) -> bool {
    return match identifier {
        "default" | "host-headless" | "stand-in-wgpu-host" => true,
        #[cfg(feature = "glsl-to-wgsl")]
        "glsl-to-wgsl" => true,
        #[cfg(feature = "host-audio-codecs")]
        "host-audio-codecs" => true,
        #[cfg(feature = "host-openal")]
        "host-openal" => true,
        #[cfg(feature = "host-image-codecs")]
        "host-image-codecs" => true,
        #[cfg(all(
            feature = "host-headless",
            feature = "host-image-codecs",
            feature = "host-image-wgpu",
            feature = "host-net",
            feature = "host-sdl-services"
        ))]
        "host-image-wgpu-scene3d" => true,
        #[cfg(all(feature = "host-headless", feature = "host-video-wgpu"))]
        "host-video-wgpu" => true,
        #[cfg(all(feature = "host-sdl", feature = "host-video-gl"))]
        "host-video-gl" => true,
        #[cfg(feature = "host-net")]
        "host-net" => true,
        #[cfg(all(feature = "host-net", feature = "host-text"))]
        "host-net-text" => true,
        #[cfg(all(unix, feature = "host-ipc-unix"))]
        "host-ipc-unix" => true,
        #[cfg(feature = "host-canvas")]
        "host-canvas" => true,
        #[cfg(all(feature = "host-canvas", feature = "host-text"))]
        "host-canvas-text" => true,
        #[cfg(all(
            feature = "host-canvas-gl",
            feature = "host-sdl",
            feature = "host-text"
        ))]
        "host-canvas-gl" => true,
        #[cfg(all(
            feature = "host-canvas-wgpu",
            feature = "host-headless",
            feature = "host-text"
        ))]
        "host-canvas-wgpu" => true,
        #[cfg(feature = "host-platform-native")]
        "host-platform-native" => true,
        #[cfg(feature = "host-shell")]
        "host-shell" => true,
        #[cfg(feature = "host-sdl")]
        "host-sdl" => true,
        #[cfg(feature = "host-sdl-services")]
        "host-sdl-services" => true,
        #[cfg(feature = "host-text")]
        "host-text" => true,
        #[cfg(feature = "native")]
        "native" => true,
        #[cfg(feature = "host-winit")]
        "host-winit" => true,
        _ => false,
    };
}

// Failures report the program and arguments only: `Command`'s `Debug` output also lists the
// environment the `cc` crate copies onto its compiler command.
fn run(command: &mut Command, purpose: &str) -> std::process::Output {
    let output = command.output().unwrap();
    let invocation: Vec<_> = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|part| part.to_string_lossy())
        .collect();
    assert!(
        output.status.success(),
        "failed to {purpose} (`{}`, {}):\n{}{}",
        invocation.join(" "),
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    return output;
}

// Compiles `tests/c_consumer/<source_name>` strictly as C against the generated header, links it
// with the static library, runs it, and returns its stdout; `None` when the target is not the host.
// Compiles one strict-C source that must not compile and returns the compiler's diagnostics, or
// None when the target cannot run on this host. An unexpected success or a failure for any reason
// other than an incompatible pointer type fails the test.
fn z_strict_c_rejects(source_name: &str) -> Option<String> {
    if env!("FLIGHT_FFI_TARGET") != env!("FLIGHT_FFI_HOST") {
        eprintln!(
            "skipping the flight-ffi strict-C negative {source_name}: it is built for {} and cannot run on host {}",
            env!("FLIGHT_FFI_TARGET"),
            env!("FLIGHT_FFI_HOST")
        );
        return None;
    }
    let stem = source_name.trim_end_matches(".c");
    let work_dir = Path::new(env!("OUT_DIR")).join(format!("flight-ffi-{stem}"));
    fs::create_dir_all(&work_dir).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("c_consumer")
        .join(source_name);
    let object = work_dir.join(format!("{stem}.o"));
    let _ = fs::remove_file(&object);
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(&work_dir)
        .get_compiler();
    let mut compile = compiler.to_command();
    compile
        .args([
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
            "-Werror=incompatible-pointer-types",
        ])
        .arg(format!("-I{}", env!("OUT_DIR")))
        .arg("-c")
        .arg(&source)
        .arg("-o")
        .arg(&object);
    let rejected = compile.output().unwrap();
    let diagnostics = String::from_utf8_lossy(&rejected.stderr).to_string();
    assert!(
        !rejected.status.success(),
        "strict C incorrectly accepted {source_name}"
    );
    assert!(
        diagnostics.contains("incompatible pointer type")
            || diagnostics.contains("incompatible-pointer-types"),
        "strict C rejected {source_name} for an unexpected reason:\n{diagnostics}"
    );
    return Some(diagnostics);
}

fn z_compile_link_and_run(
    source_name: &str,
    stem: &str,
    sanitizers: bool,
    deliberate_leak: bool,
) -> Option<std::process::Output> {
    return z_compile_link_and_run_against(
        Library::Default,
        source_name,
        stem,
        sanitizers,
        deliberate_leak,
    );
}

fn z_compile_link_and_run_against(
    library: Library,
    source_name: &str,
    stem: &str,
    sanitizers: bool,
    deliberate_leak: bool,
) -> Option<std::process::Output> {
    return z_compile_link_and_run_with_args(
        library,
        source_name,
        stem,
        sanitizers,
        deliberate_leak,
        &[],
    );
}

fn z_compile_link_and_run_with_args(
    library: Library,
    source_name: &str,
    stem: &str,
    sanitizers: bool,
    deliberate_leak: bool,
    args: &[&Path],
) -> Option<std::process::Output> {
    let consumer = z_compile_and_link(
        library,
        source_name,
        stem,
        sanitizers,
        deliberate_leak,
        |_| Vec::new(),
    )?;
    let mut command = consumer.command();
    command.args(args);
    let output = if deliberate_leak {
        command.output().unwrap()
    } else {
        run(&mut command, "run the C consumer")
    };
    // With the software driver pinned there is always an adapter, so a host program that found
    // none is a failure of the pin, never a skip.
    assert!(
        consumer.software_vulkan_icd.is_none()
            || !String::from_utf8_lossy(&output.stdout).contains("skipped"),
        "{stem} found no adapter through the pinned software Vulkan driver: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    return Some(output);
}

// Compiles and links one C consumer as `z_compile_link_and_run_with_args` does, with the extra
// compiler arguments `extra` returns for the work directory, and returns it unrun; `None` when the
// target is not the host, or when a headless consumer has no software Vulkan driver to pin.
fn z_compile_and_link(
    library: Library,
    source_name: &str,
    stem: &str,
    sanitizers: bool,
    deliberate_leak: bool,
    extra: impl FnOnce(&Path) -> Vec<String>,
) -> Option<CConsumer> {
    if !static_library_is_selected(library) {
        eprintln!(
            "skipping {stem}: {} is not selected by FLIGHT_FFI_TEST_LIBRARIES",
            static_library_identifier(library)
        );
        return None;
    }
    if env!("FLIGHT_FFI_TARGET") != env!("FLIGHT_FFI_HOST") {
        eprintln!(
            "skipping the flight-ffi C consumer: it is built for {} and cannot run on host {}",
            env!("FLIGHT_FFI_TARGET"),
            env!("FLIGHT_FFI_HOST")
        );
        return None;
    }

    // The native library carries every service section, so its consumers define every guard.
    #[cfg(feature = "native")]
    let native = library == Library::Native;
    #[cfg(not(feature = "native"))]
    let native = false;
    #[cfg(all(feature = "host-net", feature = "host-text"))]
    let text_section = matches!(library, Library::HostText | Library::HostNetText);
    #[cfg(all(feature = "host-text", not(feature = "host-net")))]
    let text_section = library == Library::HostText;
    #[cfg(not(feature = "host-text"))]
    let text_section = false;
    #[cfg(feature = "host-audio-codecs")]
    let audio_codecs_section = library == Library::HostAudioCodecs;
    #[cfg(not(feature = "host-audio-codecs"))]
    let audio_codecs_section = false;
    #[cfg(feature = "host-openal")]
    let openal_section = library == Library::HostOpenAl;
    #[cfg(not(feature = "host-openal"))]
    let openal_section = false;
    #[cfg(all(
        feature = "host-media-foundation",
        feature = "host-video-gl",
        feature = "host-video-wgpu"
    ))]
    let media_foundation_section = library == Library::HostMediaFoundation;
    #[cfg(not(all(
        feature = "host-media-foundation",
        feature = "host-video-gl",
        feature = "host-video-wgpu"
    )))]
    let media_foundation_section = false;
    #[cfg(all(
        feature = "host-audiotoolbox",
        feature = "host-gstreamer",
        feature = "host-mediacodec",
        feature = "host-videotoolbox",
        feature = "host-video-gl",
        feature = "host-video-wgpu"
    ))]
    let platform_codecs_section = library == Library::HostPlatformCodecs;
    #[cfg(not(all(
        feature = "host-audiotoolbox",
        feature = "host-gstreamer",
        feature = "host-mediacodec",
        feature = "host-videotoolbox",
        feature = "host-video-gl",
        feature = "host-video-wgpu"
    )))]
    let platform_codecs_section = false;
    #[cfg(feature = "host-image-codecs")]
    let image_codecs_section = library == Library::HostImageCodecs;
    #[cfg(not(feature = "host-image-codecs"))]
    let image_codecs_section = false;
    #[cfg(all(
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-image-wgpu",
        feature = "host-net",
        feature = "host-sdl-services"
    ))]
    let image_wgpu_scene3d = library == Library::HostImageWgpuScene3d;
    #[cfg(not(all(
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-image-wgpu",
        feature = "host-net",
        feature = "host-sdl-services"
    )))]
    let image_wgpu_scene3d = false;
    #[cfg(all(feature = "host-headless", feature = "host-video-wgpu"))]
    let video_wgpu = library == Library::HostVideoWgpu;
    #[cfg(not(all(feature = "host-headless", feature = "host-video-wgpu")))]
    let video_wgpu = false;
    #[cfg(all(feature = "host-sdl", feature = "host-video-gl"))]
    let video_gl = library == Library::HostVideoGl;
    #[cfg(not(all(feature = "host-sdl", feature = "host-video-gl")))]
    let video_gl = false;
    #[cfg(all(
        feature = "host-canvas-wgpu",
        feature = "host-headless",
        feature = "host-text"
    ))]
    let canvas_wgpu = library == Library::HostCanvasWgpu;
    #[cfg(not(all(
        feature = "host-canvas-wgpu",
        feature = "host-headless",
        feature = "host-text"
    )))]
    let canvas_wgpu = false;
    let host_section =
        library == Library::HostHeadless || image_wgpu_scene3d || video_wgpu || canvas_wgpu;
    #[cfg(all(feature = "host-net", feature = "host-text"))]
    let net_section = matches!(library, Library::HostNet | Library::HostNetText);
    #[cfg(all(feature = "host-net", not(feature = "host-text")))]
    let net_section = library == Library::HostNet;
    #[cfg(not(feature = "host-net"))]
    let net_section = false;
    // A machine may have several Vulkan drivers installed; the headless programs load exactly one,
    // Mesa's software driver, so their adapter and the sanitizers' view are the same everywhere.
    let software_vulkan_icd = if host_section {
        let Some(icd) = find_software_vulkan_icd() else {
            eprintln!(
                "SKIPPED {stem}: no Mesa lavapipe ICD (libvulkan_lvp) is installed; install mesa-vulkan-drivers to run it"
            );
            return None;
        };
        Some(icd)
    } else {
        None
    };
    let library = build_static_library(library);
    let work_dir = library
        .parent()
        .unwrap()
        .join(format!("flight-ffi-c-{stem}"));
    fs::create_dir_all(&work_dir).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("c_consumer")
        .join(source_name);
    let object = work_dir.join(format!("{stem}.o"));
    let link_stub = work_dir.join("link.rs");
    let executable = work_dir.join(format!("{stem}{}", env::consts::EXE_SUFFIX));
    let _ = fs::remove_file(&object);
    let _ = fs::remove_file(&executable);

    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(&work_dir)
        .get_compiler();
    let sanitizer_runtimes = sanitizers.then(|| {
        ["libasan.so", "libubsan.so"]
            .into_iter()
            .map(|runtime| {
                let mut locate = compiler.to_command();
                locate.arg(format!("-print-file-name={runtime}"));
                let located = run(&mut locate, "locate a sanitizer runtime");
                let path = String::from_utf8(located.stdout).unwrap();
                let path = path.trim();
                assert_ne!(path, runtime, "compiler did not locate {runtime}");
                assert!(Path::new(path).is_file(), "missing {path}");
                path.to_owned()
            })
            .collect::<Vec<_>>()
    });
    let mut compile = compiler.to_command();
    compile
        .args(["-std=c11", "-Wall", "-Wextra", "-Wpedantic", "-Werror"])
        .arg(format!("-I{}", env!("OUT_DIR")));
    if sanitizers {
        compile.args(["-fsanitize=address,undefined", "-fno-omit-frame-pointer"]);
    }
    if deliberate_leak {
        compile.arg("-DFLIGHT_FFI_DELIBERATE_LEAK=1");
    }
    if host_section {
        compile.arg("-DFLIGHT_HOST_HEADLESS");
    }
    if native {
        compile.args(["-DFLIGHT_HOST_SDL", "-DFLIGHT_HOST_SDL_SERVICES"]);
    } else if video_gl {
        compile.arg("-DFLIGHT_HOST_SDL");
    } else if image_wgpu_scene3d {
        compile.arg("-DFLIGHT_HOST_SDL_SERVICES");
    }
    if text_section || native {
        compile.arg("-DFLIGHT_HOST_TEXT");
    }
    if audio_codecs_section || native {
        compile.arg("-DFLIGHT_HOST_AUDIO_CODECS");
    }
    if openal_section {
        compile.arg("-DFLIGHT_HOST_OPENAL");
    }
    if media_foundation_section {
        compile.arg("-DFLIGHT_HOST_MEDIA_FOUNDATION");
        compile.arg("-DFLIGHT_HOST_VIDEO_GL");
        compile.arg("-DFLIGHT_HOST_VIDEO_WGPU");
    }
    if platform_codecs_section {
        compile.arg("-DFLIGHT_HOST_AUDIOTOOLBOX");
        compile.arg("-DFLIGHT_HOST_GSTREAMER");
        compile.arg("-DFLIGHT_HOST_MEDIACODEC");
        compile.arg("-DFLIGHT_HOST_VIDEOTOOLBOX");
        compile.arg("-DFLIGHT_HOST_VIDEO_GL");
        compile.arg("-DFLIGHT_HOST_VIDEO_WGPU");
    }
    if image_codecs_section || native {
        compile.arg("-DFLIGHT_HOST_IMAGE_CODECS");
    }
    if image_wgpu_scene3d || native {
        compile.arg("-DFLIGHT_HOST_IMAGE_WGPU");
    }
    if video_wgpu || native {
        compile.arg("-DFLIGHT_HOST_VIDEO_WGPU");
    }
    if video_gl || native {
        compile.arg("-DFLIGHT_HOST_VIDEO_GL");
    }
    if net_section || image_wgpu_scene3d || native {
        compile.arg("-DFLIGHT_HOST_NET");
    }
    if cfg!(unix) && native {
        compile.arg("-DFLIGHT_HOST_IPC_UNIX");
    }
    if native {
        compile.arg("-DFLIGHT_HOST_CANVAS");
    }
    if native {
        compile.arg("-DFLIGHT_HOST_PLATFORM_NATIVE");
    }
    if native {
        compile.arg("-DFLIGHT_HOST_SHELL");
    }
    compile.args(extra(&work_dir));
    compile.arg("-c").arg(&source).arg("-o").arg(&object);
    let compiled = run(&mut compile, "compile the C consumer");
    let diagnostics = String::from_utf8_lossy(&compiled.stderr);
    assert!(
        !diagnostics.contains("warning"),
        "C consumer compiled with warnings:\n{diagnostics}"
    );

    fs::write(&link_stub, "#![no_main]\n").unwrap();
    let mut link = Command::new(env!("FLIGHT_FFI_RUSTC"));
    link.args(["--edition=2024", "--crate-type=bin", "--target"])
        .arg(env!("FLIGHT_FFI_TARGET"))
        .arg(&link_stub)
        .arg("-C")
        .arg(format!("link-arg={}", object.display()))
        .arg("-C")
        .arg(format!("link-arg={}", library.display()))
        .arg("-o")
        .arg(&executable);
    if sanitizers {
        link.arg("-C")
            .arg("link-arg=-lasan")
            .arg("-C")
            .arg("link-arg=-lubsan");
    }
    run(&mut link, "link the C consumer");
    return Some(CConsumer {
        executable,
        sanitizer_runtimes,
        software_vulkan_icd,
    });
}

// A linked C consumer, run under the sanitizers it was compiled with and, for a headless consumer,
// on the one software Vulkan driver it is pinned to.
struct CConsumer {
    executable: PathBuf,
    sanitizer_runtimes: Option<Vec<String>>,
    software_vulkan_icd: Option<PathBuf>,
}

impl CConsumer {
    fn command(&self) -> Command {
        let mut command = Command::new(&self.executable);
        if let Some(icd) = &self.software_vulkan_icd {
            command.env("VK_DRIVER_FILES", icd);
            command.env("VK_ICD_FILENAMES", icd);
        }
        if let Some(sanitizer_runtimes) = &self.sanitizer_runtimes {
            command.env("LD_PRELOAD", sanitizer_runtimes.join(":"));
            command.env(
                "ASAN_OPTIONS",
                format!("detect_leaks=1:halt_on_error=1:exitcode={SANITIZER_EXIT_CODE}"),
            );
            command.env("UBSAN_OPTIONS", "halt_on_error=1:print_stacktrace=1");
        }
        return command;
    }
}

// Every borrowed built-in renderer producer the generated header declares, as (C type, producer).
fn z_builtin_renderer_producers() -> Vec<(String, String)> {
    let header = fs::read_to_string(Path::new(env!("OUT_DIR")).join("flight_ffi.h")).unwrap();
    let renderer_families = [
        "FlightBuiltinGlMeshMaterialRenderer",
        "FlightBuiltinGlNodeRenderer",
        "FlightBuiltinGlQuadMaterialRenderer",
        "FlightBuiltinWgpuMeshMaterialRenderer",
        "FlightBuiltinWgpuNodeRenderer",
        "FlightBuiltinWgpuQuadMaterialRenderer",
        "FlightBuiltinWgpuRenderPreset",
    ];
    return header
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("const FlightBuiltin")?;
            let (family, producer) = rest.strip_suffix("(void);")?.split_once(" * ")?;
            let family = format!("FlightBuiltin{family}");
            if !renderer_families.contains(&family.as_str()) {
                return None;
            }
            return Some((family, producer.to_string()));
        })
        .collect();
}

// Writes the census program's producer list and, for the HashLink lane, a stand-in for the HashLink
// header declaring only what the generated shim uses, so the shim compiles as strict C and its
// primitives run without the HashLink runtime. Returns the compiler arguments that select them.
fn z_write_census_includes(work_dir: &Path, through_hashlink: bool) -> Vec<String> {
    let include_dir = work_dir.join("include");
    fs::create_dir_all(&include_dir).unwrap();
    let producers = z_builtin_renderer_producers();
    assert!(
        !producers.is_empty(),
        "the header declares no built-in producer"
    );
    let mut list = String::from(
        "#ifndef FLIGHT_BUILTIN_RENDERER_PRODUCERS_H\n#define FLIGHT_BUILTIN_RENDERER_PRODUCERS_H\n#define FLIGHT_BUILTIN_RENDERER_PRODUCERS(X) \\\n",
    );
    for (family, producer) in &producers {
        list.push_str(&format!("  X({family}, {producer}) \\\n"));
    }
    list.push_str("\n#endif\n");
    fs::write(
        include_dir.join("flight_builtin_renderer_producers.h"),
        list,
    )
    .unwrap();
    let mut arguments = vec![format!("-I{}", include_dir.display())];
    if through_hashlink {
        fs::write(
            include_dir.join("hl.h"),
            "#ifndef FLIGHT_FFI_TEST_HL_H\n#define FLIGHT_FFI_TEST_HL_H\n#include <stdint.h>\ntypedef unsigned char vbyte;\ntypedef int64_t int64;\ntypedef struct varray {\n  void *t;\n  void *at;\n  int size;\n  int padding;\n} varray;\n#define HL_PRIM\n#define DEFINE_PRIM(t, name, args) extern int flight_ffi_test_hl_primitive\n#define hl_aptr(a, t) ((t *)(((varray *)(a)) + 1))\n#endif\n",
        )
        .unwrap();
        arguments.push("-DFLIGHT_FFI_THROUGH_HASHLINK=1".to_string());
    }
    return arguments;
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum Library {
    Default,
    #[cfg(feature = "glsl-to-wgsl")]
    GlslToWgsl,
    #[cfg(feature = "host-audio-codecs")]
    HostAudioCodecs,
    HostHeadless,
    #[cfg(feature = "host-openal")]
    HostOpenAl,
    #[cfg(all(
        feature = "host-media-foundation",
        feature = "host-video-gl",
        feature = "host-video-wgpu"
    ))]
    HostMediaFoundation,
    #[cfg(all(
        feature = "host-audiotoolbox",
        feature = "host-gstreamer",
        feature = "host-mediacodec",
        feature = "host-videotoolbox",
        feature = "host-video-gl",
        feature = "host-video-wgpu"
    ))]
    HostPlatformCodecs,
    #[cfg(feature = "host-image-codecs")]
    HostImageCodecs,
    #[cfg(all(
        feature = "host-headless",
        feature = "host-image-codecs",
        feature = "host-image-wgpu",
        feature = "host-net",
        feature = "host-sdl-services"
    ))]
    HostImageWgpuScene3d,
    #[cfg(all(feature = "host-headless", feature = "host-video-wgpu"))]
    HostVideoWgpu,
    #[cfg(all(feature = "host-sdl", feature = "host-video-gl"))]
    HostVideoGl,
    #[cfg(feature = "host-net")]
    HostNet,
    #[cfg(all(feature = "host-net", feature = "host-text"))]
    HostNetText,
    #[cfg(all(unix, feature = "host-ipc-unix"))]
    HostIpcUnix,
    #[cfg(feature = "host-canvas")]
    HostCanvas,
    #[cfg(all(feature = "host-canvas", feature = "host-text"))]
    HostCanvasText,
    #[cfg(all(
        feature = "host-canvas-gl",
        feature = "host-sdl",
        feature = "host-text"
    ))]
    HostCanvasGl,
    #[cfg(all(
        feature = "host-canvas-wgpu",
        feature = "host-headless",
        feature = "host-text"
    ))]
    HostCanvasWgpu,
    #[cfg(feature = "host-platform-native")]
    HostPlatformNative,
    #[cfg(feature = "host-shell")]
    HostShell,
    #[cfg(feature = "host-sdl")]
    HostSdl,
    #[cfg(feature = "host-sdl-services")]
    HostSdlServices,
    #[cfg(feature = "host-text")]
    HostText,
    #[cfg(feature = "native")]
    Native,
    #[cfg(feature = "host-winit")]
    HostWinit,
    #[cfg(all(feature = "caller-wgpu", feature = "host-winit"))]
    HostWinitCallerWgpu,
    StandInWgpuHost,
}

// The Rust half of the headless render comparison: the scene the C program builds, rendered
// through the Rust API on a Rust-created headless host, and the frame comparison.
#[cfg(feature = "host-headless")]
mod headless_render {
    use flight_sdk::Transform2DNode;

    pub const WIDTH: u32 = 48;
    pub const HEIGHT: u32 = 32;
    // The node offset the C program applies to the imported subtree.
    const OFFSET: (f64, f64) = (4.0, 2.0);

    // Interior pixels of each fill after the offset, and a corner the scene leaves untouched
    // (the target's zero-initialized contents, loaded by a pass with no clear).
    pub const KNOWN_PIXELS: [(u32, u32, [u8; 4]); 3] = [
        (12, 9, [255, 0, 0, 255]),
        (32, 18, [0, 255, 0, 255]),
        (0, 0, [0, 0, 0, 0]),
    ];

    pub fn count_mismatches(expected: &[u8], actual: &[u8], tolerance: u8) -> usize {
        return expected
            .chunks(4)
            .zip(actual.chunks(4))
            .filter(|(want, got)| {
                return want
                    .iter()
                    .zip(got.iter())
                    .any(|(want, got)| want.abs_diff(*got) > tolerance);
            })
            .count();
    }

    pub fn pixel(frame: &[u8], x: u32, y: u32) -> [u8; 4] {
        let offset = ((y * WIDTH + x) * 4) as usize;
        return frame[offset..offset + 4].try_into().unwrap();
    }

    // The C program's sequence through the Rust API: host, lent target, render state over the
    // host device, the same registrations, the SVG subtree under a display-object root at the same
    // offset, prepare, begin with no clear, draw, end, submit, and the host read-back.
    // flight-lint: allow(f64) the SDK's 2D node transform fields are f64
    pub fn render_reference_scene(svg: &str) -> Option<Vec<u8>> {
        let mut host = flight_host_headless::create_headless_host(None)?;
        let target =
            flight_host_headless::create_headless_host_render_target(&host, WIDTH, HEIGHT)?;
        let mut state = flight_sdk::render_wgpu::contract::create_wgpu_render_state(
            flight_host_headless::get_headless_host_wgpu_device(&host)?,
            None,
        );
        flight_sdk::scene2d_wgpu::contract::register_wgpu_standard_material(&mut state);
        flight_sdk::render_wgpu::contract::register_standard_wgpu_texture_resolvers(&mut state);
        flight_sdk::scene2d_wgpu::contract::register_wgpu_scene2d_render_preset(&mut state);
        let root: flight_sdk::NodeRef = flight_sdk::create_display_object();
        let shapes = flight_sdk::create_scene2d_from_svg_document(svg, None, None);
        {
            let mut guard = shapes.write().unwrap();
            *guard.transform2d_mut().x = OFFSET.0;
            *guard.transform2d_mut().y = OFFSET.1;
        }
        let shapes: flight_sdk::NodeRef = shapes;
        flight_sdk::add_node_child(&root, &shapes);
        let mut proxies = flight_sdk::RenderProxies2D::<flight_sdk::WgpuRenderState>::default();
        flight_sdk::prepare_scene_2d_render(&mut state, &mut proxies, &root);
        let mut pass =
            flight_sdk::render_wgpu::contract::begin_wgpu_render_pass(&mut state, &target, None);
        flight_sdk::scene2d_wgpu::contract::render_wgpu_scene2d(
            &mut pass,
            &mut proxies,
            &root,
            None,
        );
        flight_sdk::render_wgpu::contract::end_wgpu_render_pass(pass);
        flight_sdk::render_wgpu::contract::submit_wgpu_frame(&mut state);
        let flight_sdk::WgpuRenderTarget::Screen(screen) = &target else {
            panic!("a headless render target is a screen target");
        };
        let bitmap = flight_host_headless::create_bitmap_from_headless_screen_render_target(
            screen,
            Some(10_000),
        )
        .expect("the reference frame reads back");
        drop(state);
        drop(target);
        flight_host_headless::destroy_headless_host(&mut host);
        return Some(bitmap.data.into_vec());
    }
}

// Per-channel difference allowed between the C and Rust frames. Both run the same SDK pipeline on
// the same adapter, so they are expected to agree exactly; 1 absorbs a rounding-mode difference.
#[cfg(feature = "host-headless")]
const HEADLESS_RENDER_TOLERANCE: u8 = 1;

// Two solid opaque rectangles on whole pixels: their interiors are known exactly on any adapter.
#[cfg(feature = "host-headless")]
const HEADLESS_RENDER_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="32"><rect x="2" y="2" width="12" height="10" fill="#ff0000"/><rect x="20" y="8" width="16" height="14" fill="#00ff00"/></svg>"##;

// The installed Vulkan driver manifest of Mesa's software rasterizer, lavapipe: the one ICD whose
// library is libvulkan_lvp.
fn find_software_vulkan_icd() -> Option<PathBuf> {
    for dir in [
        "/usr/share/vulkan/icd.d",
        "/usr/local/share/vulkan/icd.d",
        "/etc/vulkan/icd.d",
    ] {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut manifests: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect();
        manifests.sort();
        for manifest in manifests {
            let Ok(text) = fs::read_to_string(&manifest) else {
                continue;
            };
            if text.contains("\"library_path\"") && text.contains("libvulkan_lvp") {
                return Some(manifest);
            }
        }
    }
    return None;
}

// The exit status a sanitizer reports a finding with: distinct from a consumer's own failure
// status (1), so a detected leak is never confused with a program that failed its checks.
const SANITIZER_EXIT_CODE: i32 = 23;

// The audio codecs consumer's fixtures: a generated stereo 16-bit WAV and a generated mono Ogg
// Vorbis stream, with the samples the Rust host decodes from each, channel after channel as
// little-endian f32, written to a fresh directory.
// The audio codecs crate's own byte generators: plain std code, so this test can include them.
#[cfg(feature = "host-audio-codecs")]
#[allow(dead_code)]
#[path = "../../flight-host-audio-codecs/tests/generated_media.rs"]
mod audio_generated_media;

#[cfg(feature = "host-audio-codecs")]
mod audio_codecs_fixtures {
    use std::path::PathBuf;

    use super::audio_generated_media as generated_media;

    pub struct Fixtures {
        pub wav: PathBuf,
        pub ogg: PathBuf,
        pub wav_samples: PathBuf,
        pub ogg_samples: PathBuf,
    }

    fn decoded_samples(bytes: &[u8], mime_type: &str) -> Vec<u8> {
        let host = flight_host_audio_codecs::create_audio_codecs_host(None)
            .expect("default options are valid");
        let buffer = flight_host_audio_codecs::decode_audio_with_audio_codecs_host(
            &host, bytes, mime_type, None,
        )
        .expect("the Rust host decodes the generated audio");
        let buffer = buffer.read().unwrap();
        let mut out = Vec::new();
        for channel in buffer.channels.iter() {
            for sample in channel.read().unwrap().iter() {
                out.extend_from_slice(&sample.to_le_bytes());
            }
        }
        return out;
    }

    pub fn write() -> Fixtures {
        let samples: Vec<i16> = (0..2 * 500)
            .map(|index: i32| (((index * 137) % 2001) - 1000) as i16 * 23)
            .collect();
        let wav = generated_media::encode_wav(
            1,
            2,
            44_100,
            16,
            &generated_media::interleave_i16(&samples),
            None,
        );
        let ogg =
            generated_media::encode_ogg_vorbis(&generated_media::create_vorbis_stream_shape(vec![
                generated_media::VorbisChannelContent::Tone { bin: 4, level: 200 },
            ]));
        let dir =
            std::env::temp_dir().join(format!("flight-ffi-audio-codecs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fixtures = Fixtures {
            wav: dir.join("pattern.wav"),
            ogg: dir.join("tone.ogg"),
            wav_samples: dir.join("pattern-wav.f32"),
            ogg_samples: dir.join("tone-ogg.f32"),
        };
        std::fs::write(&fixtures.wav_samples, decoded_samples(&wav, "audio/wav")).unwrap();
        std::fs::write(&fixtures.ogg_samples, decoded_samples(&ogg, "audio/ogg")).unwrap();
        std::fs::write(&fixtures.wav, &wav).unwrap();
        std::fs::write(&fixtures.ogg, &ogg).unwrap();
        return fixtures;
    }
}

// The text host consumer's fixture: a generated font whose 'A' is a 600-unit square glyph, and the
// glyph count and advance width the Rust API shapes "AAA" to at 20 px through a Rust text host.
#[cfg(feature = "host-text")]
mod text_fixture {
    use std::path::PathBuf;

    pub struct Fixture {
        pub font: PathBuf,
        pub glyph_count: usize,
        pub advance_width: f32,
    }

    pub fn write() -> Fixture {
        let font = flight_sdk::create_synthetic_font(Some(&flight_sdk::SyntheticFontOptions {
            advances: Some(vec![500.0, 600.0]),
            codepoints: Some(vec![(65.0, 1.0)]),
            glyphs: Some(vec![
                flight_sdk::empty_synthetic_glyph(),
                flight_sdk::square_synthetic_glyph(700.0),
            ]),
            units_per_em: Some(1_000.0),
            ..flight_sdk::SyntheticFontOptions::default()
        }));
        let host = flight_host_text::create_text_host(None);
        flight_host_text::load_font_bytes_with_text_host(&host, "Synthetic", &font, None)
            .expect("the Rust host loads the generated font");
        let shaper = flight_host_text::get_text_host_shaper_capabilities(&host)
            .shaper
            .clone()
            .expect("the host fills its shaper slot");
        let format = flight_sdk::TextFormat {
            font: Some("Synthetic".to_string()),
            size: Some(20.0),
            ..flight_sdk::TextFormat::default()
        };
        let run = flight_sdk::shape_text_run(&shaper, "AAA", &format, None)
            .expect("the Rust API shapes the generated font");
        let run = run.read().unwrap();
        let dir = std::env::temp_dir().join(format!("flight-ffi-text-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("synthetic.ttf");
        std::fs::write(&path, &font).unwrap();
        return Fixture {
            font: path,
            glyph_count: run.glyph_count,
            advance_width: run.advance_width,
        };
    }
}

// The image codecs consumer's fixtures: a generated RGBA pattern encoded as PNG and as JPEG by the
// Rust host, and the JPEG's pixels as the Rust host decodes them, written to a fresh directory.
#[cfg(feature = "host-image-codecs")]
mod image_codecs_fixtures {
    use std::path::PathBuf;

    // The pattern size and generator the C program checks against.
    const WIDTH: usize = 37;
    const HEIGHT: usize = 23;

    pub struct Fixtures {
        pub png: PathBuf,
        pub jpeg: PathBuf,
        pub jpeg_pixels: PathBuf,
    }

    pub fn write() -> Fixtures {
        let data: Vec<u8> = (0..WIDTH * HEIGHT * 4)
            .map(|index| {
                let (x, y) = ((index / 4) % WIDTH, (index / 4) / WIDTH);
                return match index % 4 {
                    0 => ((x * 7 + y * 3) & 255) as u8,
                    1 => ((x * 5) & 255) as u8,
                    2 => ((y * 11) & 255) as u8,
                    _ => (255 - (x + y) % 64) as u8,
                };
            })
            .collect();
        let image = flight_sdk::DecodedImage {
            data: data.into_boxed_slice(),
            height: HEIGHT,
            width: WIDTH,
        };
        let host = flight_host_image_codecs::create_image_codecs_host(None);
        let png = flight_host_image_codecs::encode_image_with_image_codecs_host(
            &host,
            &image,
            "image/png",
            None,
        )
        .expect("the Rust host encodes the pattern as PNG");
        let jpeg = flight_host_image_codecs::encode_image_with_image_codecs_host(
            &host,
            &image,
            "image/jpeg",
            None,
        )
        .expect("the Rust host encodes the pattern as JPEG");
        let decoded = flight_host_image_codecs::decode_image_with_image_codecs_host(
            &host,
            &jpeg,
            "image/jpeg",
            None,
        )
        .expect("the Rust host decodes its own JPEG");
        let dir =
            std::env::temp_dir().join(format!("flight-ffi-image-codecs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fixtures = Fixtures {
            png: dir.join("pattern.png"),
            jpeg: dir.join("pattern.jpg"),
            jpeg_pixels: dir.join("pattern-jpeg.rgba"),
        };
        std::fs::write(&fixtures.png, &png).unwrap();
        std::fs::write(&fixtures.jpeg, &jpeg).unwrap();
        std::fs::write(&fixtures.jpeg_pixels, &decoded.data).unwrap();
        return fixtures;
    }

    // Only the WGPU image host's strict-C scene test serves this image.
    #[cfg(all(
        feature = "host-headless",
        feature = "host-image-wgpu",
        feature = "host-net",
        feature = "host-sdl-services"
    ))]
    pub fn solid_png() -> Vec<u8> {
        let image = flight_sdk::DecodedImage {
            data: vec![37, 149, 223, 255]
                .into_iter()
                .cycle()
                .take(4 * 4 * 4)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            height: 4,
            width: 4,
        };
        let host = flight_host_image_codecs::create_image_codecs_host(None);
        return flight_host_image_codecs::encode_image_with_image_codecs_host(
            &host,
            &image,
            "image/png",
            None,
        )
        .expect("the Rust host encodes the solid PNG")
        .into_vec();
    }
}

#[cfg(all(
    feature = "host-headless",
    feature = "host-image-codecs",
    feature = "host-image-wgpu",
    feature = "host-net",
    feature = "host-sdl-services"
))]
mod wgpu_image_scene3d_loopback {
    use std::io::{BufRead, BufReader, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};

    pub struct LoopbackServer {
        pub address: SocketAddr,
        paths: Arc<Mutex<Vec<String>>>,
    }

    impl LoopbackServer {
        pub fn paths(&self) -> Vec<String> {
            return self.paths.lock().unwrap().clone();
        }
    }

    pub fn start(png: Vec<u8>) -> LoopbackServer {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let paths = Arc::new(Mutex::new(Vec::new()));
        let recorded = paths.clone();
        let gltf = gltf_document();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                serve(stream, &recorded, gltf.as_bytes(), &png);
            }
        });
        return LoopbackServer { address, paths };
    }

    fn base64(bytes: &[u8]) -> String {
        let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let word = ((chunk[0] as u32) << 16)
                | ((chunk.get(1).copied().unwrap_or(0) as u32) << 8)
                | chunk.get(2).copied().unwrap_or(0) as u32;
            out.push(alphabet[((word >> 18) & 63) as usize] as char);
            out.push(alphabet[((word >> 12) & 63) as usize] as char);
            out.push(if chunk.len() > 1 {
                alphabet[((word >> 6) & 63) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                alphabet[(word & 63) as usize] as char
            } else {
                '='
            });
        }
        return out;
    }

    fn gltf_document() -> String {
        let positions: Vec<u8> = [0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        return format!(
            concat!(
                r#"{{"asset":{{"version":"2.0"}},"buffers":[{{"byteLength":36,"uri":"data:application/octet-stream;base64,{}"}}],"#,
                r#""bufferViews":[{{"buffer":0,"byteLength":36,"target":34962}}],"#,
                r#""accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}}],"#,
                r#""images":[{{"uri":"pattern.png"}}],"textures":[{{"source":0}}],"#,
                r#""materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}}}}],"#,
                r#""meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"material":0}}]}}],"#,
                r#""nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}],"scene":0}}"#
            ),
            base64(&positions)
        );
    }

    fn serve(stream: TcpStream, paths: &Mutex<Vec<String>>, gltf: &[u8], png: &[u8]) {
        let mut reader = BufReader::new(stream);
        let mut request_line = String::new();
        if reader.read_line(&mut request_line).is_err() {
            return;
        }
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) if line == "\r\n" => break,
                Ok(_) => {}
            }
        }
        let path = request_line
            .split_whitespace()
            .nth(1)
            .unwrap_or_default()
            .to_string();
        paths.lock().unwrap().push(path.clone());
        let (status, content_type, body) = match path.as_str() {
            "/scene.gltf" | "/missing/scene.gltf" => ("200 OK", "model/gltf+json", gltf),
            "/pattern.png" => ("200 OK", "image/png", png),
            _ => ("404 Not Found", "text/plain", b"missing".as_slice()),
        };
        let mut stream = reader.into_inner();
        let head = format!(
            "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(body);
        let _ = stream.flush();
    }
}

// The loopback HTTP server the net host consumer fetches from: it serves a generated text payload
// and a generated binary payload, answers every other path 404, and records each request path in
// arrival order. Every response closes its connection.
#[cfg(feature = "host-net")]
mod net_loopback {
    use std::io::{BufRead, BufReader, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};

    // The payload lengths and generators the C program checks against.
    const TEXT_LENGTH: usize = 70001;
    const BYTES_LENGTH: usize = 65537;

    pub struct LoopbackServer {
        pub address: SocketAddr,
        paths: Arc<Mutex<Vec<String>>>,
    }

    impl LoopbackServer {
        pub fn paths(&self) -> Vec<String> {
            return self.paths.lock().unwrap().clone();
        }
    }

    pub fn start() -> LoopbackServer {
        return start_serving(None);
    }

    // Also serves `font` at /font.ttf, for the native URL font loads.
    #[cfg(feature = "host-text")]
    pub fn start_with_font(font: Vec<u8>) -> LoopbackServer {
        return start_serving(Some(Arc::new(font)));
    }

    fn start_serving(font: Option<Arc<Vec<u8>>>) -> LoopbackServer {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let paths = Arc::new(Mutex::new(Vec::new()));
        let recorded = paths.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                serve(stream, &recorded, font.as_deref());
            }
        });
        return LoopbackServer { address, paths };
    }

    fn serve(stream: TcpStream, paths: &Mutex<Vec<String>>, font: Option<&Vec<u8>>) {
        let mut reader = BufReader::new(stream);
        let mut request_line = String::new();
        if reader.read_line(&mut request_line).is_err() {
            return;
        }
        let mut cookie = String::new();
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) if line == "\r\n" => break,
                Ok(_) => {
                    if let Some((name, value)) = line.split_once(':') {
                        if name.eq_ignore_ascii_case("cookie") {
                            cookie = value.trim().to_string();
                        }
                    }
                }
            }
        }
        let path = request_line
            .split_whitespace()
            .nth(1)
            .unwrap_or_default()
            .to_string();
        paths.lock().unwrap().push(path.clone());
        if path == "/cookie-start" {
            let mut stream = reader.into_inner();
            let _ = stream.write_all(
                b"HTTP/1.1 302 Found\r\nlocation: /area/cookie-echo\r\nset-cookie: root=a; Expires=Tue, 02 Jan 2040 00:00:00 GMT; Path=/\r\nset-cookie: area=b; Path=/area\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
            );
            return;
        }
        let (status, content_type, body) = match path.as_str() {
            "/area/cookie-echo" => ("200 OK", "text/plain; charset=utf-8", cookie.into_bytes()),
            "/text" => (
                "200 OK",
                "text/plain; charset=utf-8",
                (0..TEXT_LENGTH)
                    .map(|index| b'a' + ((index * 7) % 26) as u8)
                    .collect::<Vec<u8>>(),
            ),
            "/bytes" => (
                "200 OK",
                "application/octet-stream",
                (0..BYTES_LENGTH)
                    .map(|index| (index * 31 + 7) as u8)
                    .collect(),
            ),
            "/font.ttf" if font.is_some() => ("200 OK", "font/ttf", font.unwrap().clone()),
            _ => ("404 Not Found", "text/plain", b"missing".to_vec()),
        };
        let mut stream = reader.into_inner();
        let head = format!(
            "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body);
        let _ = stream.flush();
    }
}
