use std::collections::BTreeSet;

const BUILD: &str = include_str!("../build.rs");
const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const STATS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_stats.txt"));
const ROOT_RESIDUAL: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));

fn constant_block(name: &str) -> &'static str {
    let start = BUILD.find(name).unwrap_or_else(|| panic!("missing {name}"));
    let rest = &BUILD[start..];
    let end = rest.find("\n];").expect("constant terminator") + 3;
    &rest[..end]
}

fn wrapper(name: &str) -> &'static str {
    GENERATED
        .split_once(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("missing generated wrapper {name}"))
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap()
}

#[test]
fn scan_membership_is_literal_and_excludes_gl_backends() {
    let scan = constant_block("const SCAN_CRATES:");
    for crate_name in [
        "flight-effects-wgpu",
        "flight-render-wgpu",
        "flight-scene2d-wgpu",
        "flight-scene3d-wgpu",
    ] {
        assert_eq!(scan.matches(&format!("\"{crate_name}\"")).count(), 1);
    }
    for crate_name in ["flight-render-gl", "flight-scene2d-gl"] {
        assert!(!scan.contains(&format!("\"{crate_name}\"")));
    }
}

#[test]
fn backend_policy_partition_is_named_reasoned_and_closed() {
    // Backend policy skips are recorded, not accepted: the root census lists each one as an
    // actionable residual row under its skip category.
    assert!(STATS.contains("FFI root census: "));
    assert!(!STATS.contains("FFI public skip partition"));
    let backend_skips = STATS
        .lines()
        .filter_map(|line| line.strip_prefix("  public skip: "))
        .filter(|line| {
            [
                "backend_behavior_policy_skip(",
                "bracket_policy_skip(",
                "native_layout_policy_skip(",
                "nested_bracket_policy_skip(",
                "scoped_callback_policy_skip(",
                "trait_carrier_policy_skip(",
            ]
            .iter()
            .any(|category| line.contains(category))
        })
        .collect::<Vec<_>>();
    // The host-sdl build's GL backend scan adds 66 backend policy rows. A ceiling: lowering a
    // backend policy skip passes without editing it.
    let host_sdl_backend_skips = if cfg!(feature = "host-sdl") { 66 } else { 0 };
    assert!(
        backend_skips.len() <= 62 + host_sdl_backend_skips,
        "backend policy skips rose to {}",
        backend_skips.len()
    );
    assert!(
        backend_skips.iter().all(|line| line.contains(": ")),
        "every backend-specific policy row carries a code-facing reason"
    );

    for (symbol, source) in [
        (
            "flight_create_external_wgpu_texture",
            "flight-render-wgpu\tcreateExternalWgpuTexture\t",
        ),
        (
            "flight_create_wgpu_texture_render_target",
            "flight-render-wgpu\tcreateWgpuTextureRenderTarget\t",
        ),
        (
            "flight_render_into_wgpu_render_texture",
            "flight-render-wgpu\trenderIntoWgpuRenderTexture\t",
        ),
        (
            "flight_with_wgpu_frame_borrow",
            "flight-render-wgpu\twithWgpuFrameBorrow\t",
        ),
        (
            "flight_with_wgpu_render_textures",
            "flight-render-wgpu\twithWgpuRenderTextures\t",
        ),
        (
            "flight_set_wgpu_effect_velocity_texture",
            "flight-effects-wgpu\tsetWgpuEffectVelocityTexture\t",
        ),
        (
            "flight_begin_wgpu_effect_pass",
            "flight-effects-wgpu\tbeginWgpuEffectPass\t",
        ),
        (
            "flight_end_wgpu_effect_pass",
            "flight-effects-wgpu\tendWgpuEffectPass\t",
        ),
        (
            "flight_end_wgpu_effect_pass_to_target",
            "flight-effects-wgpu\tendWgpuEffectPassToTarget\t",
        ),
    ] {
        assert_eq!(GENERATED.matches(&format!("fn {symbol}(")).count(), 1);
        assert_eq!(HEADER.matches(&format!(" {symbol}(")).count(), 1);
        assert!(!ROOT_RESIDUAL.contains(source), "{source} remains residual");
    }
    for symbol in [
        "flight_create_wgpu_texture_handle",
        "flight_free_wgpu_texture_handle",
    ] {
        assert_eq!(GENERATED.matches(&format!("fn {symbol}(")).count(), 1);
        assert_eq!(HEADER.matches(&format!(" {symbol}(")).count(), 1);
    }
    for fragment in [
        "ffi_is_registry_token(token, FFI_WGPU_NATIVE_TEXTURE_TOKEN_TAG)",
        "if !ffi_is_wgpu_texture_on_state(&texture, state)",
        "ffi_claim_wgpu_render_state(state, true)",
        "kind: FfiWgpuRenderPassKind::Effect",
        "parent: outer_call.token",
        "call.entry.context != pipeline as *mut flight_sdk::WgpuEffectState as usize",
        "kind: FfiWgpuRenderPassKind::Scoped",
        "callback_claim = ffi_close_scoped_wgpu_render_pass(token)",
        "if outer_call.entry.kind == FfiWgpuRenderPassKind::Scoped",
        "FfiWgpuScopedStateScope::enter(borrower_state.addr())",
        "FfiWgpuRenderTexturePoolScope::enter(pool.addr())",
        "ffi_claim_wgpu_render_texture_pool(pool)",
        "flight_sdk::with_wgpu_render_textures(",
        "FfiWgpuRenderTextureLeaseList",
        "ffi_is_wgpu_scoped_state(state.addr())",
        "callback_clean = false",
    ] {
        assert!(GENERATED.contains(fragment), "missing {fragment}");
    }
    assert!(HEADER.contains("synchronously on the callback thread"));
    assert!(HEADER.contains("must not send, share or retain the token"));
    assert!(HEADER.contains("Only the callback thread may re-enter borrower"));
    assert!(HEADER.contains("A leaked pass is closed and makes this call return false"));
    assert!(HEADER.contains(
        "bool flight_with_wgpu_render_textures(void * arg0, void * arg1, void * arg2, bool (*arg3)(void *, void *), void * arg4);"
    ));
    for prototype in [
        "void * flight_create_wgpu_render_texture_descriptor_list(void);",
        "bool flight_append_wgpu_render_texture_descriptor_list(void * arg0, void * arg1);",
        "void flight_free_wgpu_render_texture_descriptor_list(void * arg0);",
        "void flight_free_wgpu_render_texture_lease_list(void * arg0);",
        "void * flight_get_wgpu_render_texture_lease_list_item(void * arg0, size_t arg1);",
        "size_t flight_get_wgpu_render_texture_lease_list_len(void * arg0);",
    ] {
        assert_eq!(HEADER.matches(prototype).count(), 1, "{prototype}");
    }
    assert!(HEADER.contains("Only the callback thread may synchronously re-enter state and pool"));
    assert!(HEADER.contains("Pool destruction and free, state submit, teardown and free"));
    assert_eq!(
        GENERATED
            .matches("return entered.then(|| Self(address));")
            .count(),
        2
    );
}

#[test]
fn renderer_registrations_are_non_generic_generated_externs() {
    let scene2d = [
        "flight_register_wgpu_standard_material",
        "flight_register_wgpu_scene2d_render_preset",
    ];
    let scene3d = [
        "flight_register_wgpu_blinn_phong_material",
        "flight_register_wgpu_custom_shader_material",
        "flight_register_wgpu_depth_material",
        "flight_register_wgpu_emissive_material",
        "flight_register_wgpu_lambert_material",
        "flight_register_wgpu_matcap_material",
        "flight_register_wgpu_normal_material",
        "flight_register_wgpu_phong_material",
        "flight_register_wgpu_shaded_material",
        "flight_register_wgpu_specular_glossiness_pbr_material",
        "flight_register_wgpu_standard_pbr_material",
        "flight_register_wgpu_toon_material",
        "flight_register_wgpu_unlit_material",
        "flight_register_wgpu_vertex_color_material",
        "flight_register_wgpu_wireframe_material",
        "flight_register_wgpu_scene3d_render_preset",
    ];
    let expected = scene2d.into_iter().chain(scene3d).collect::<BTreeSet<_>>();
    assert_eq!(expected.len(), 18);
    for symbol in expected {
        assert_eq!(GENERATED.matches(&format!("fn {symbol}(")).count(), 1);
        assert_eq!(HEADER.matches(&format!(" {symbol}(")).count(), 1);
    }
}

#[test]
fn ref_only_wgpu_borrows_rely_on_guard_auto_deref() {
    let expected = [
        (
            "flight_explain_wgpu_effect_application",
            "&guard_source, guard_dest.as_deref().unwrap_or(&guard_source)",
        ),
        (
            "flight_destroy_wgpu_render_texture",
            "&guard_render_texture",
        ),
        (
            "flight_explain_wgpu_render_texture",
            "&guard_render_texture",
        ),
        (
            "flight_is_wgpu_render_texture_ready",
            "&guard_render_texture",
        ),
    ];
    for (name, fragment) in expected {
        let body = wrapper(name);
        assert!(body.contains(fragment), "{name} lacks {fragment}");
        assert!(
            !body.contains("&*guard_") && !body.contains("&mut *guard_"),
            "{name} restored an explicit dereference that guard auto-deref supplies"
        );
    }
}

#[test]
fn every_ref_only_guard_call_avoids_an_explicit_deref() {
    let mut checked = 0;
    for body in GENERATED.split("#[unsafe(no_mangle)]") {
        for line in body.lines() {
            let Some(rest) = line.trim().strip_prefix("let arc_") else {
                continue;
            };
            if !line.contains("as *const flight_sdk::Ref<") {
                continue;
            }
            let Some((clean, _)) = rest.split_once(" = ") else {
                continue;
            };
            if !body.contains(&format!("guard_{clean}")) {
                continue;
            }
            checked += 1;
            assert!(
                !body.contains(&format!("&*guard_{clean}"))
                    && !body.contains(&format!("&mut *guard_{clean}")),
                "the {clean} Ref guard restored an explicit dereference"
            );
        }
    }
    assert!(
        checked > 100,
        "ref-only guard census became vacuous: {checked}"
    );
}
