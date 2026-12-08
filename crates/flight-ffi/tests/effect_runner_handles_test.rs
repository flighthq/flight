#![cfg(feature = "host-sdl")]

use std::path::Path;

#[allow(dead_code)]
#[path = "../effect_runner_handles.rs"]
mod effect_runner_handles;

use effect_runner_handles::{collect_builtin_gl_effects, type_owned_gl_effect_runner};

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));
const SDL_GL_RENDER_SOURCE: &str = include_str!("c_consumer/sdl_gl_render.c");
const STATS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_stats.txt"));

fn inventory() -> Vec<effect_runner_handles::BuiltinGlEffect> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("flight-effects-gl")
        .join("src");
    let mut paths: Vec<_> = std::fs::read_dir(source)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .collect();
    paths.sort();
    let sources = paths
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect::<Vec<_>>();
    collect_builtin_gl_effects(&sources)
}

#[test]
fn inventories_every_fixed_kind_gl_effect_registration() {
    let effects = inventory();
    assert_eq!(effects.len(), 47);
    assert_eq!(
        effects
            .iter()
            .filter_map(|effect| effect.resolver.as_deref())
            .collect::<Vec<_>>(),
        [
            "is_gl_bitmap_displacement_effect_resolvable",
            "is_gl_custom_shader_effect_resolvable",
        ]
    );
    assert!(effects.iter().any(|effect| {
        effect.kind == "BlurEffect"
            && effect.runner == "gl_blur_effect_runner"
            && effect.register == "register_gl_blur_effect"
            && effect.resolver.is_none()
    }));
}

#[test]
fn lends_typed_borrowed_runner_and_resolver_handles() {
    let effects = inventory();
    assert!(
        HEADER.contains("typedef struct FlightBuiltinGlEffectRunner FlightBuiltinGlEffectRunner;")
    );
    assert!(
        HEADER.contains(
            "typedef struct FlightBuiltinGlEffectResolver FlightBuiltinGlEffectResolver;"
        )
    );
    assert!(
        STATS.contains("FFI built-in GL effect handles: 47 runners, 2 resolvers, 49 producers")
    );
    for effect in effects {
        let producer = format!("flight_get_{}", effect.runner);
        assert!(GENERATED.contains(&format!(
            "pub unsafe extern \"C\" fn {producer}() -> *const FfiBuiltinGlEffectRunner"
        )));
        assert!(HEADER.contains(&format!(
            "const FlightBuiltinGlEffectRunner * {producer}(void);"
        )));
        assert!(!GENERATED.contains(&format!("fn flight_free_{}(", effect.runner)));
    }
    for resolver in [
        "is_gl_bitmap_displacement_effect_resolvable",
        "is_gl_custom_shader_effect_resolvable",
    ] {
        assert!(HEADER.contains(&format!(
            "const FlightBuiltinGlEffectResolver * flight_get_{resolver}(void);"
        )));
        assert!(!GENERATED.contains(&format!("fn flight_free_{resolver}(")));
    }
}

// A built-in runner's borrowed producer is its root-lane value's C counterpart, so the scan neither
// wraps nor skips the runner function itself.
#[test]
fn each_builtin_runner_counts_as_generated_through_its_producer() {
    let effects = inventory();
    // Every `gl<Kind>EffectRunner` value; `getGlEffectRunner` and `hasGlEffectRunner` are lookups.
    let generated_runners = ROOT_CENSUS
        .lines()
        .filter(|line| {
            let mut columns = line.split('\t');
            return columns.next() == Some("effects-gl")
                && columns.next().is_some_and(|export| {
                    return export.starts_with("gl") && export.ends_with("EffectRunner");
                })
                && columns.next() == Some("generated");
        })
        .count();
    assert_eq!(generated_runners, effects.len());
    for effect in &effects {
        assert!(
            !STATS.contains(&format!("public skip: {}:", effect.runner)),
            "{} is lowered by its producer, not skipped",
            effect.runner
        );
        assert!(!GENERATED.contains(&format!("fn flight_{}(", effect.runner)));
    }
    assert!(!STATS.contains("SDK-owned effect hook receives a private borrow-scoped context"));
}

// The GL velocity writers cross as owned function values of their own opaque C type, as the WGPU
// writers do: each producer boxes the SDK function, the registrar copies it, and the free releases
// the box. Their root-lane values and the registrar are reachable from C.
#[test]
fn gl_velocity_writers_cross_as_typed_owned_function_values() {
    assert!(HEADER.contains("typedef struct FlightGlVelocityWriter FlightGlVelocityWriter;"));
    for line in [
        "FlightGlVelocityWriter * flight_gl_node2d_velocity_writer(void);",
        "FlightGlVelocityWriter * flight_gl_particle_emitter2d_velocity_writer(void);",
        "void flight_register_gl_velocity_writer(void * arg0, const char * arg1, const FlightGlVelocityWriter * arg2);",
        "void flight_free_gl_velocity_writer(FlightGlVelocityWriter * arg0);",
    ] {
        assert!(HEADER.contains(line), "header lacks `{line}`");
    }
    for export in [
        "glNode2DVelocityWriter",
        "glParticleEmitter2DVelocityWriter",
        "registerGlVelocityWriter",
    ] {
        assert!(ROOT_CENSUS.contains(&format!("scene2d-gl\t{export}\tgenerated\t")));
    }
    assert!(GRAPH.contains("function|flight_register_gl_velocity_writer|surface|reachable|-"));
    assert!(!STATS.contains("velocity hook receives a private borrow-scoped context"));
}

#[test]
fn gl_velocity_writers_dispatch_from_real_motion_in_strict_c() {
    for producer in [
        "flight_gl_node2d_velocity_writer()",
        "flight_gl_particle_emitter2d_velocity_writer()",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(producer),
            "strict-C proof lacks `{producer}`"
        );
    }
    for operation in [
        "flight_contribute_transform_velocity(field, root)",
        "flight_set_node2d_x(root, 2.0)",
        "flight_set_particle_emitter_2d_particle_velocity(emitter, horizontal_particle, 1.0f, 0.0f)",
        "flight_set_particle_emitter_2d_particle_velocity(emitter, vertical_particle, 0.0f, 1.0f)",
        "flight_register_gl_velocity_writer(state, kind, writer)",
        "flight_register_gl_velocity_writer(state, particle_kind, particle_writer)",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(operation),
            "strict-C proof lacks `{operation}`"
        );
    }
    for observation in [
        "pixel_matches(frame, 12, 9, UINT32_C(0xff0000ff))",
        "pixel_matches(frame, 22, 10, UINT32_C(0xff0000ff))",
        "pixel_matches(frame, 38, 20, UINT32_C(0x00ff00ff))",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

// Strict C can choose a format supported by the live context, build one complete compressed level,
// and drive the registered uploader while the host wrapper retains temporary GL texture ownership.
#[test]
fn gl_compressed_texture_upload_dispatches_from_strict_c() {
    for line in [
        "void flight_register_gl_compressed_texture_upload(void * arg0, bool arg1);",
        "bool flight_configure_texture_container_single_2d_level(",
        "size_t flight_select_gl_compressed_texture_format(",
        "bool flight_upload_gl_compressed_image(",
    ] {
        assert!(HEADER.contains(line), "header lacks `{line}`");
    }
    let selection = GENERATED
        .split_once("fn flight_select_gl_compressed_texture_format(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(selection.contains("ffi_resolve_sdl_gl_render_state(state)"));
    assert!(selection.contains("get_gl_compressed_texture_format(&state.gl, format)"));
    let upload = GENERATED
        .split_once("fn flight_upload_gl_compressed_image(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    for operation in [
        "ffi_resolve_sdl_gl_render_state(state)",
        "gl_registries.compressed_texture_upload",
        "get_parameter_texture(gl, glow::TEXTURE_BINDING_2D)",
        "create_texture(gl)",
        "upload(",
        "get_error(gl)",
        "active_texture(gl, unit)",
        "bind_texture(gl, glow::TEXTURE_2D, binding)",
        "delete_texture(gl, texture)",
    ] {
        assert!(upload.contains(operation), "upload lacks `{operation}`");
    }
    assert!(ROOT_CENSUS.contains("render-gl\tregisterGlCompressedTextureUpload\tgenerated\t"));
    assert!(!STATS.contains("unit placeholder with no C meaning"));
}

// These effects share the same runner context contract: strict C supplies two live, distinct
// rgba16f targets and an EffectRef, while the wrapper owns the native intermediate pool and restores
// all GL state around the registered backend call. The live SDL consumer checks effect-specific
// destination pixels for both single-pass and pooled multi-pass runners.
#[test]
fn compatible_gl_effect_runners_dispatch_with_observable_strict_c_output() {
    assert!(HEADER.contains(
        "bool flight_apply_registered_gl_effect(void * arg0, const char * arg1, void * arg2, void * arg3, void * arg4);"
    ));
    let dispatch = GENERATED
        .split_once("fn flight_apply_registered_gl_effect(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    for operation in [
        "ffi_resolve_sdl_gl_render_state(state)",
        "ffi_resolve_sdl_gl_texture_render_target(source)",
        "ffi_resolve_sdl_gl_texture_render_target(destination)",
        "get_gl_effect_runner(state, kind)",
        "create_gl_texture_render_target_pool()",
        "with_gl_render_state(state, |state|",
        "GlEffectContext",
        "runner(&mut context, &*effect)",
        "destroy_gl_texture_render_target_pool(&mut pool)",
    ] {
        assert!(dispatch.contains(operation), "dispatch lacks `{operation}`");
    }
    for runner in [
        "glBloomEffectRunner",
        "glBlurEffectRunner",
        "glPosterizeEffectRunner",
        "glVignetteEffectRunner",
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
    }
}

#[test]
fn next_color_only_gl_effect_runner_batch_has_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glDitherEffectRunner", "dither"),
        ("glScanlinesEffectRunner", "scanlines"),
        ("glToneMapEffectRunner", "tone_map"),
        ("glWhiteBalanceEffectRunner", "white_balance"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "balanced[0] > balanced_source[0] + 40",
        "tone_mapped[0] + 80 < tone_map_source[0]",
        "abs((int)dither_low[0] - (int)dither_high[0]) > 200",
        "abs((int)scanline_dark[0] - (int)scanline_light[0]) > 150",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn spatial_stylization_gl_effect_runner_batch_has_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glCrtEffectRunner", "crt"),
        ("glFilmGrainEffectRunner", "film_grain"),
        ("glHalftoneEffectRunner", "halftone"),
        ("glPixelateEffectRunner", "pixelate"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "gl_effect_red_range(grain_pixels) > 150",
        "gl_effect_red_range(pixelated) > 50",
        "near_channel(pixelated_block_start[0], pixelated_block_end[0])",
        "gl_effect_red_range(halftone_pixels) > 100",
        "gl_effect_red_range(crt_pixels) > 200",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn sampled_and_filtered_gl_effect_runner_batch_has_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glChromaticAberrationEffectRunner", "chromatic_aberration"),
        ("glLensDistortionEffectRunner", "lens_distortion"),
        ("glMedianEffectRunner", "median"),
        ("glSharpenEffectRunner", "sharpen"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "gl_effect_chromatic_pixels(chromatic_pixels, 30) > 32",
        "gl_effect_changed_red_pixels(grain_pixels, distorted_pixels, 30) > 20",
        "gl_effect_changed_red_pixels(grain_pixels, median_pixels, 30) > 20",
        "gl_effect_changed_red_pixels(grain_pixels, sharpened_pixels, 30) > 20",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn edge_and_neighborhood_gl_effect_runner_batch_has_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glGlitchEffectRunner", "glitch"),
        ("glKuwaharaEffectRunner", "kuwahara"),
        ("glOutlineEffectRunner", "outline"),
        ("glSketchEffectRunner", "sketch"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "gl_effect_chromatic_pixels(outline_pixels, 80) > 32",
        "gl_effect_changed_red_pixels(grain_pixels, kuwahara_pixels, 30) > 24",
        "gl_effect_red_range(sketch_pixels) > 60",
        "gl_effect_changed_red_pixels(grain_pixels, sketch_pixels, 30) > 48",
        "gl_effect_chromatic_pixels(glitch_pixels, 30) > 16",
        "gl_effect_changed_red_pixels(grain_pixels, glitch_pixels, 30) > 32",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn blur_and_scatter_gl_effect_runner_batch_has_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glDirectionalBlurEffectRunner", "directional_blur"),
        ("glGodRaysEffectRunner", "god_rays"),
        ("glRadialBlurEffectRunner", "radial_blur"),
        ("glTiltShiftEffectRunner", "tilt_shift"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "gl_effect_changed_red_pixels(grain_pixels, directional_blur_pixels, 30) > 24",
        "gl_effect_changed_red_pixels(grain_pixels, radial_blur_pixels, 30) > 24",
        "gl_effect_changed_red_pixels(grain_pixels, tilt_shift_pixels, 30) > 16",
        "gl_effect_brightened_red_pixels(grain_pixels, god_rays_pixels, 30) > 24",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn convolution_antialiasing_and_bevel_gl_effect_runner_batch_has_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glBevelEffectRunner", "bevel"),
        ("glConvolutionEffectRunner", "convolution"),
        ("glFxaaEffectRunner", "fxaa"),
        ("glSmaaEffectRunner", "smaa"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "gl_effect_changed_red_pixels(grain_pixels, convolution_pixels, 30) > 24",
        "gl_effect_changed_red_pixels(grain_pixels, fxaa_pixels, 10) > 8",
        "gl_effect_changed_red_pixels(grain_pixels, smaa_pixels, 10) > 16",
        "gl_effect_chromatic_pixels(bevel_pixels, 80) > 16",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn alpha_mask_shadow_and_glow_gl_effect_runners_have_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glCustomShaderEffectRunner", "custom_shader"),
        ("glDropShadowEffectRunner", "drop_shadow"),
        ("glGradientBevelEffectRunner", "gradient_bevel"),
        ("glGradientGlowEffectRunner", "gradient_glow"),
        ("glInnerGlowEffectRunner", "inner_glow"),
        ("glInnerShadowEffectRunner", "inner_shadow"),
        ("glOuterGlowEffectRunner", "outer_glow"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "custom_shader_center[0] > 240",
        "custom_shader_corner[3] < 10",
        "custom_shader_mask, drop_shadow_pixels, false, 1",
        "custom_shader_mask, gradient_bevel_pixels, 0",
        "custom_shader_mask, gradient_glow_pixels, false,",
        "custom_shader_mask, inner_glow_pixels, true, 1",
        "custom_shader_mask, inner_shadow_pixels, true, 0",
        "custom_shader_mask, outer_glow_pixels, false, 2",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn remaining_color_context_gl_effect_runners_have_independent_pixel_proofs() {
    for (runner, c_name) in [
        ("glBitmapDisplacementEffectRunner", "bitmap_displacement"),
        ("glBokehDepthOfFieldEffectRunner", "bokeh_depth_of_field"),
        ("glCameraMotionBlurEffectRunner", "camera_motion_blur"),
        ("glContactShadowsEffectRunner", "contact_shadows"),
        ("glDisplacementEffectRunner", "displacement"),
        ("glLensDirtEffectRunner", "lens_dirt"),
        ("glLensFlareEffectRunner", "lens_flare"),
        ("glScreenSpaceFogEffectRunner", "screen_space_fog"),
        ("glSsaoEffectRunner", "ssao"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "custom_shader_mask, bitmap_displacement_pixels, 100",
        "custom_shader_mask, bokeh_pixels, false, 0, 8",
        "custom_shader_mask, camera_motion_blur_pixels,",
        "custom_shader_mask, contact_shadow_pixels, 40",
        "custom_shader_mask, displacement_pixels, 80",
        "custom_shader_mask, lens_dirt_pixels, 8",
        "custom_shader_mask, lens_flare_pixels, 16",
        "custom_shader_mask, screen_space_fog_pixels, 1",
        "custom_shader_mask, ssao_pixels, 40",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

#[test]
fn attachment_dependent_gl_effect_runners_have_independent_pixel_proofs() {
    for line in [
        "void * flight_get_gl_texture_render_target_texture(void * arg0);",
        "bool flight_apply_registered_gl_effect_with_attachments(void * arg0, const char * arg1, void * arg2, void * arg3, void * arg4, void * arg5, void * arg6);",
    ] {
        assert!(HEADER.contains(line), "header lacks `{line}`");
    }
    let texture_access = GENERATED
        .split_once("fn flight_get_gl_texture_render_target_texture(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    for operation in [
        "ffi_resolve_sdl_gl_texture_render_target(target)",
        "FfiSdlGlNativeTexture { texture, owner: target_token }",
        "ffi_lend_sdl_gl_object(host, FFI_SDL_GL_NATIVE_TEXTURE_TOKEN_TAG, value)",
    ] {
        assert!(
            texture_access.contains(operation),
            "texture access lacks `{operation}`"
        );
    }
    let dispatch = GENERATED
        .split_once("fn flight_apply_registered_gl_effect_with_attachments(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    for operation in [
        "ffi_resolve_sdl_gl_native_texture(scene_depth_texture)",
        "ffi_resolve_sdl_gl_native_texture(scene_velocity_texture)",
        "scene_depth_texture,",
        "scene_velocity_texture,",
        "GlEffectContext",
        "runner(&mut context, &*effect)",
        "destroy_gl_texture_render_target_pool(&mut pool)",
    ] {
        assert!(dispatch.contains(operation), "dispatch lacks `{operation}`");
    }
    for (runner, c_name) in [
        ("glBlendEffectRunner", "blend"),
        ("glCompositeEffectRunner", "composite"),
        ("glMotionBlurEffectRunner", "motion_blur"),
    ] {
        assert!(ROOT_CENSUS.contains(&format!("effects-gl\t{runner}\tgenerated\t")));
        assert!(SDL_GL_RENDER_SOURCE.contains(&format!("flight_get_gl_{c_name}_effect_runner()")));
    }
    for observation in [
        "blend_center[1] > blend_center[0] + 40",
        "blend_corner[0] > 40",
        "composite_center[0] > 40",
        "composite_corner[3] < 10",
        "motion_without_velocity, 20) == 0",
        "custom_shader_mask, motion_blur_pixels, false, 0,",
        "custom_shader_mask, motion_blur_pixels, 20",
    ] {
        assert!(
            SDL_GL_RENDER_SOURCE.contains(observation),
            "strict-C proof lacks `{observation}`"
        );
    }
}

// A GL state's shape rasterizer crosses as its own handle: the getter hands out an owned clone, the
// registrar clones the caller's handle, and NULL removes the registered rasterizer.
#[test]
fn gl_shape_rasterizer_crosses_as_a_typed_shared_handle() {
    for line in [
        "typedef struct FlightGlShapeRasterizer FlightGlShapeRasterizer;",
        "FlightGlShapeRasterizer * flight_create_gl_shape_rasterizer(",
        "FlightGlShapeRasterizer * flight_get_gl_shape_rasterizer(void * arg0);",
        "void flight_register_gl_shape_rasterizer(void * arg0, const FlightGlShapeRasterizer * arg1 /* cloned; caller retains its handle */);",
        "void flight_free_gl_shape_rasterizer(FlightGlShapeRasterizer * arg0);",
        "FlightWgpuShapeRasterizer * flight_create_wgpu_shape_rasterizer(",
    ] {
        assert!(HEADER.contains(line), "header lacks `{line}`");
    }
    #[cfg(feature = "native")]
    for line in [
        "bool flight_set_gl_render_state_options_hosts(",
        "bool flight_set_wgpu_render_state_options_hosts(",
    ] {
        assert!(HEADER.contains(line), "header lacks `{line}`");
    }
    for backend in ["gl", "wgpu"] {
        let constructor = GENERATED
            .split_once(&format!("fn flight_create_{backend}_shape_rasterizer("))
            .unwrap()
            .1
            .split_once("\n}\n")
            .unwrap()
            .0;
        assert!(constructor.contains("FfiSignalCallbackRelease"));
        assert!(constructor.contains("commands.len()"));
        assert!(constructor.contains("context.handle.fill_rect("));
    }
    #[cfg(feature = "native")]
    {
        let gl_hosts = GENERATED
            .split_once("fn flight_set_gl_render_state_options_hosts(")
            .unwrap()
            .1
            .split_once("\n}\n")
            .unwrap()
            .0;
        assert!(gl_hosts.contains("ffi_resolve_sdl_window_carrier(canvas_host)"));
        assert!(gl_hosts.contains("ffi_resolve_wgpu_image_lent_capability(image_host)"));
    }
    for export in ["getGlShapeRasterizer", "registerGlShapeRasterizer"] {
        assert!(ROOT_CENSUS.contains(&format!("scene2d-gl\t{export}\tgenerated\t")));
    }
    assert!(!STATS.contains("backend_behavior_policy_skip("));
}

#[test]
fn kind_registrar_resolves_handles_and_is_reachable_from_c() {
    assert!(HEADER.contains(
        "void flight_register_gl_effect(void * arg0, const char * arg1, const FlightBuiltinGlEffectRunner * arg2, const FlightBuiltinGlEffectResolver * arg3);"
    ));
    let wrapper = GENERATED
        .split_once("pub unsafe extern \"C\" fn flight_register_gl_effect(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    let state = wrapper
        .find("ffi_resolve_sdl_gl_render_state(state)")
        .unwrap();
    let kind = wrapper.find("ffi_c_str(kind)").unwrap();
    let runner = wrapper
        .find("let Some(ffi_runner) = ffi_resolve_builtin_gl_effect_runner(runner)")
        .unwrap();
    let resolver = wrapper
        .find("ffi_resolve_builtin_gl_effect_resolver(is_resolvable)")
        .unwrap();
    let register = wrapper.find("flight_sdk::register_gl_effect(").unwrap();
    assert!(state < kind && kind < runner && runner < resolver && resolver < register);
    assert!(!wrapper.contains("unsafe { *runner }"));
    assert!(!wrapper.contains("*const flight_sdk::GlEffectResolver"));
    assert!(wrapper.contains("if runner.is_null() { return; }"));
    assert!(wrapper.contains("ffi_text_kind, ffi_runner, is_resolvable"));

    assert!(GRAPH.contains(
        "function|flight_register_gl_effect|surface|reachable|-\nconsume|flight_register_gl_effect|Box<FfiBuiltinGlEffectRunner>\nconsume|flight_register_gl_effect|Box<flight_sdk::GlRenderState>\noptional|flight_register_gl_effect|Box<FfiBuiltinGlEffectResolver>"
    ));
    assert!(ROOT_CENSUS.contains("effects-gl\tregisterGlEffect\tgenerated\t"));
}

#[test]
fn state_lookup_remains_an_owned_copy_with_its_matching_release() {
    let lookup = GENERATED
        .split_once("pub unsafe extern \"C\" fn flight_get_gl_effect_runner(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(lookup.contains("-> *mut FfiGlEffectRunner"));
    assert!(lookup.contains("Some(v) => Box::into_raw(Box::new(v)).cast()"));
    assert!(GENERATED.contains(
        "pub unsafe extern \"C\" fn flight_free_gl_effect_runner(ptr: *mut FfiGlEffectRunner)"
    ));
    assert!(GENERATED.contains("drop(Box::from_raw(ptr.cast::<flight_sdk::GlEffectRunner>()))"));
    assert!(HEADER.contains("typedef struct FlightGlEffectRunner FlightGlEffectRunner;"));
    assert!(HEADER.contains(
        "FlightGlEffectRunner * flight_get_gl_effect_runner(void * arg0, const char * arg1);"
    ));
    assert!(HEADER.contains("void flight_free_gl_effect_runner(FlightGlEffectRunner * arg0);"));
    assert!(!HEADER.contains("void flight_free_gl_effect_runner(void * arg0);"));
}

#[test]
fn owned_lookup_retyping_is_scoped_to_the_state_lookup_wrapper() {
    let ownership = "#[doc = \"flight-ffi ownership|owned-return|flight_free_gl_effect_runner|flight_sdk::GlEffectRunner\"]";
    let unrelated = "pub unsafe extern \"C\" fn flight_clone_gl_effect_runner(value: *const flight_sdk::GlEffectRunner) -> *mut flight_sdk::GlEffectRunner";
    let lookup = "pub unsafe extern \"C\" fn flight_get_gl_effect_runner(state: *const flight_sdk::GlRenderState, kind: *const std::ffi::c_char) -> *mut flight_sdk::GlEffectRunner";
    let source = format!(
        "{ownership}\n#[unsafe(no_mangle)]\n{unrelated} {{\n    unimplemented!()\n}}\n{ownership}\n#[unsafe(no_mangle)]\n{lookup} {{\n    match value {{\n        Some(v) => Box::into_raw(Box::new(v)),\n        None => std::ptr::null_mut(),\n    }}\n}}\n"
    );

    let typed = type_owned_gl_effect_runner(&source);

    assert!(typed.contains(&format!("{ownership}\n#[unsafe(no_mangle)]\n{unrelated}")));
    assert_eq!(typed.matches(ownership).count(), 1);
    assert_eq!(
        typed
            .matches(
                "flight-ffi ownership|owned-return|flight_free_gl_effect_runner|FfiGlEffectRunner"
            )
            .count(),
        1
    );
    assert!(typed.contains("flight_get_gl_effect_runner(state: *const flight_sdk::GlRenderState, kind: *const std::ffi::c_char) -> *mut FfiGlEffectRunner"));
    assert!(typed.contains("Some(v) => Box::into_raw(Box::new(v)).cast(),"));
}
