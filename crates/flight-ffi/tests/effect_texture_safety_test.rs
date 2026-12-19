//! Effect-texture applications lock their three canonical texture handles as one alias group.

const WRAPPERS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));
const RESIDUAL: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));

fn wrapper(symbol: &str) -> &'static str {
    let marker = format!("fn {symbol}(");
    return WRAPPERS
        .split(&marker)
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .unwrap_or_else(|| panic!("missing {symbol}"));
}

#[test]
fn custom_shader_effect_bindings_cross_the_native_surface() {
    for name in [
        "create_wgpu_custom_shader_effect_bindings",
        "register_wgpu_custom_shader_effect",
        "register_wgpu_custom_shader_source",
        "set_custom_shader_effect_uniform_number",
        "set_custom_shader_effect_uniform_numbers",
        "set_wgpu_custom_shader_effect_bitmap_binding",
        "set_wgpu_custom_shader_effect_uniform_binding",
    ] {
        let symbol = format!("flight_{name}");
        assert!(HEADER.contains(&format!("{symbol}(")));
        assert!(wrapper(&symbol).contains(&format!("flight_sdk::{name}(")));
    }
    assert!(HEADER.contains("flight_free_wgpu_custom_shader_effect_bindings("));
    assert!(
        wrapper("flight_register_wgpu_custom_shader_source")
            .contains("ffi_claim_wgpu_render_state(state, true)")
    );
}

#[test]
fn glsl_translation_crosses_the_native_surface_only_with_the_feature() {
    for name in [
        "explain_glsl_to_wgsl",
        "explain_wgpu_custom_shader_gl_source",
        "get_wgpu_custom_shader_gl_bindings",
        "register_wgpu_custom_shader_gl_source",
        "register_wgpu_custom_shader_glsl_source",
        "translate_glsl_to_wgsl",
    ] {
        let symbol = format!("flight_{name}");
        assert_eq!(
            HEADER.contains(&format!("{symbol}(")),
            cfg!(feature = "glsl-to-wgsl")
        );
        if cfg!(feature = "glsl-to-wgsl") {
            assert!(wrapper(&symbol).contains(&format!("flight_sdk::{name}(")));
        }
    }
}

#[test]
fn wgpu_effect_textures_claim_state_and_refuse_mutable_aliases() {
    let body = wrapper("flight_apply_wgpu_effects_to_render_texture");
    let claim = body
        .find("ffi_claim_wgpu_render_state(state, true)")
        .unwrap();
    let group = body
        .find("ffi_lock_ref_group(&[arc_source, arc_dest, arc_scratch], &[false, true, true])")
        .unwrap();
    let call = body
        .find("flight_sdk::apply_wgpu_effects_to_render_texture(")
        .unwrap();
    assert!(claim < group && group < call);
    assert!(body.contains("let mut guard_dest = ffi_group_source.take_write(1);"));
    assert!(body.contains("let mut guard_scratch = ffi_group_source.take_write(2);"));
    assert!(body.contains("ffi_group_source.read(0)"));

    assert!(HEADER.contains(
        "bool flight_apply_wgpu_effects_to_render_texture(void * arg0, void * arg1, void * arg2, void * arg3, void * arg4, const void * const * arg5, size_t arg6);"
    ));
    let graph_row = if cfg!(any(
        feature = "host-headless",
        feature = "host-sdl",
        feature = "host-winit"
    )) {
        "function|flight_apply_wgpu_effects_to_render_texture|surface|reachable|-"
    } else {
        "function|flight_apply_wgpu_effects_to_render_texture|surface|policy-exempt|provisional_wgpu_host"
    };
    assert!(GRAPH.lines().any(|actual| actual == graph_row));
    assert!(CENSUS.contains("effects-wgpu\tapplyWgpuEffectsToRenderTexture\tgenerated\t\n"));
    assert!(!RESIDUAL.contains("applyWgpuEffectsToRenderTexture"));
}

#[test]
fn wgpu_effect_resolvability_borrows_the_existing_effect_ref_carrier() {
    for symbol in [
        "flight_is_wgpu_bitmap_displacement_effect_resolvable",
        "flight_is_wgpu_effect_resolvable",
    ] {
        let body = wrapper(symbol);
        let claim = body
            .find("ffi_claim_wgpu_render_state(state, true)")
            .unwrap();
        let null = body.find("if effect.is_null()").unwrap();
        let borrow = body.find("effect as *const flight_sdk::EffectRef").unwrap();
        let call = body.find("flight_sdk::is_wgpu_").unwrap();
        assert!(claim < null && null < borrow && borrow < call, "{symbol}");
        assert!(HEADER.contains(&format!("bool {symbol}(void * arg0, void * arg1);")));
    }
    assert!(
        HEADER
            .contains("bool flight_set_bitmap_displacement_effect_map(void * arg0, void * arg1);")
    );
    assert!(GRAPH.contains(
        "function|flight_set_bitmap_displacement_effect_map|support|reachable|-\nconsume|flight_set_bitmap_displacement_effect_map|Box<flight_sdk::Ref<flight_sdk::BitmapDisplacementEffect>>\nconsume|flight_set_bitmap_displacement_effect_map|Box<flight_sdk::Ref<flight_sdk::Texture2D>>"
    ));
    for root in [
        "effects-wgpu\tisWgpuBitmapDisplacementEffectResolvable\tgenerated\t",
        "effects-wgpu\tisWgpuEffectResolvable\tgenerated\t",
    ] {
        assert!(CENSUS.lines().any(|line| line == root), "missing {root}");
        assert!(!RESIDUAL.contains(root.split('\t').nth(1).unwrap()));
    }
}

#[test]
fn custom_shader_bitmap_inputs_have_a_named_c_setter() {
    let body = wrapper("flight_set_custom_shader_effect_bitmap_input");
    let effect_null = body.find("if out.is_null()").unwrap();
    let name = body.find("ffi_c_str(name)").unwrap();
    let bitmap_null = body.find("if bitmap.is_null()").unwrap();
    let call = body
        .find("flight_sdk::set_custom_shader_effect_bitmap_input(")
        .unwrap();
    assert!(effect_null < name && name < bitmap_null && bitmap_null < call);
    assert!(HEADER.contains(
        "void flight_set_custom_shader_effect_bitmap_input(void * arg0, const char * arg1, void * arg2);"
    ));
    assert!(GRAPH.contains(
        "function|flight_set_custom_shader_effect_bitmap_input|surface|reachable|-\nconsume|flight_set_custom_shader_effect_bitmap_input|Box<flight_sdk::Ref<flight_sdk::Bitmap>>\nconsume|flight_set_custom_shader_effect_bitmap_input|Box<flight_sdk::Ref<flight_sdk::CustomShaderEffect>>"
    ));
    assert!(CENSUS.contains("effects\tsetCustomShaderEffectBitmapInput\tgenerated\t\n"));
    assert!(!RESIDUAL.contains("setCustomShaderEffectBitmapInput"));
}

#[test]
fn wgpu_clear_support_uses_one_live_pool_lease_and_a_real_render_pass() {
    let body = wrapper("flight_clear_wgpu_render_texture");
    assert!(body.contains("ffi_claim_wgpu_render_state(state, true)"));
    assert!(body.contains("Arc::ptr_eq(&device.handle, &state.device.handle)"));
    assert!(body.contains("Arc::ptr_eq(&owner.handle, &state.device.handle)"));
    assert!(body.contains("Arc::ptr_eq(lease, render_texture)"));
    assert!(body.contains("flight_sdk::render_into_wgpu_render_texture("));
    assert!(body.contains("color: Some([0.0, 0.0, 0.0, 0.0])"));
    assert!(HEADER.contains(
        "bool flight_clear_wgpu_render_texture(void * arg0, void * arg1, void * arg2, void * arg3);"
    ));
}

#[cfg(feature = "host-sdl")]
#[test]
fn gl_effect_textures_resolve_host_tokens_before_one_three_texture_lock_group() {
    for (symbol, tail, texture_names) in [
        (
            "flight_apply_blur_effect_to_gl_render_textures",
            "flight_sdk::apply_blur_effect_to_gl_render_textures(",
            "ffi_lock_ref_group(&[arc_source, arc_dest, arc_temp], &[false, true, true])",
        ),
        (
            "flight_apply_gaussian_blur_to_gl_render_textures",
            "flight_sdk::apply_gaussian_blur_to_gl_render_textures(",
            "ffi_lock_ref_group(&[arc_source, arc_dest, arc_temp], &[false, true, true])",
        ),
        (
            "flight_apply_gl_effects_to_render_texture",
            "flight_sdk::apply_gl_effects_to_render_texture(",
            "ffi_lock_ref_group(&[arc_source, arc_dest, arc_scratch], &[false, true, true])",
        ),
    ] {
        let body = wrapper(symbol);
        let state = body.find("ffi_resolve_sdl_gl_render_state(state)").unwrap();
        let group = body.find(texture_names).unwrap();
        let call = body.find(tail).unwrap();
        assert!(state < group && group < call, "{symbol}");
        assert!(body.contains("ffi_group_source.read(0)"), "{symbol}");
    }

    let chain = wrapper("flight_apply_gl_effects_to_render_texture");
    assert!(chain.contains("ffi_resolve_sdl_gl_render_texture_pool(pool)"));
    for root in [
        "effects-gl\tapplyBlurEffectToGlRenderTextures\tgenerated\t",
        "effects-gl\tapplyGaussianBlurToGlRenderTextures\tgenerated\t",
        "effects-gl\tapplyGlEffectsToRenderTexture\tgenerated\t",
    ] {
        assert!(CENSUS.lines().any(|line| line == root), "missing {root}");
        let residual_root = root.trim_end_matches("generated\t");
        assert!(!RESIDUAL.contains(residual_root), "residual {root}");
    }
}

#[cfg(feature = "host-sdl")]
#[test]
fn gl_effect_resolvability_resolves_the_host_state_before_borrowing_effect() {
    for symbol in [
        "flight_is_gl_bitmap_displacement_effect_resolvable",
        "flight_is_gl_custom_shader_effect_resolvable",
        "flight_is_gl_effect_resolvable",
    ] {
        let body = wrapper(symbol);
        let state = body.find("ffi_resolve_sdl_gl_render_state(state)").unwrap();
        let null = body.find("if effect.is_null()").unwrap();
        let borrow = body.find("effect as *const flight_sdk::EffectRef").unwrap();
        let call = body.find("flight_sdk::is_gl_").unwrap();
        assert!(state < null && null < borrow && borrow < call, "{symbol}");
        assert!(HEADER.contains(&format!("bool {symbol}(void * arg0, void * arg1);")));
    }
    for root in [
        "effects-gl\tisGlBitmapDisplacementEffectResolvable\tgenerated\t",
        "effects-gl\tisGlCustomShaderEffectResolvable\tgenerated\t",
        "effects-gl\tisGlEffectResolvable\tgenerated\t",
    ] {
        assert!(CENSUS.lines().any(|line| line == root), "missing {root}");
        assert!(!RESIDUAL.contains(root.split('\t').nth(1).unwrap()));
    }
}
