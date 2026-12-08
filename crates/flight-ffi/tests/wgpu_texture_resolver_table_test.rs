const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const HEADLESS_RENDER_SOURCE: &str = include_str!("c_consumer/headless_render.c");
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn projected_standard_wgpu_texture_resolvers_drive_observable_strict_c_dispatch() {
    for line in [
        "size_t flight_get_standard_wgpu_texture_resolvers_len(void);",
        "char * flight_get_standard_wgpu_texture_resolvers_key_at(size_t arg0);",
        "void * flight_get_standard_wgpu_texture_resolvers_value_at(size_t arg0);",
        "void flight_register_wgpu_texture_resolver(void * arg0, const char * arg1, void * arg2);",
        "void * flight_resolve_wgpu_texture__texture(void * arg0, void * arg1, int32_t arg2, int32_t arg3);",
    ] {
        assert!(HEADER.contains(line), "header lacks `{line}`");
    }

    let projection = GENERATED
        .split_once("fn flight_get_standard_wgpu_texture_resolvers_value_at(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    for operation in [
        "STANDARD_WGPU_TEXTURE_RESOLVERS.key_order.get(index)",
        "STANDARD_WGPU_TEXTURE_RESOLVERS.entries.get_key_value(kind)",
        "let value: &'static flight_sdk::WgpuTextureResolver = &(*entry.1)",
    ] {
        assert!(
            projection.contains(operation),
            "table projection lacks `{operation}`"
        );
    }

    let registration = GENERATED
        .split_once("fn flight_register_wgpu_texture_resolver(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(registration.contains("*(resolver as *const flight_sdk::WgpuTextureResolver)"));
    assert!(registration.contains("flight_sdk::register_wgpu_texture_resolver("));

    for proof in [
        "flight_get_standard_wgpu_texture_resolvers_len() == 3",
        "flight_get_bitmap_texture_source_kind()",
        "flight_get_image_texture_source_kind()",
        "flight_get_render_target_texture_source_kind()",
        "flight_register_wgpu_texture_resolver(state, kind, resolver)",
        "flight_resolve_wgpu_texture__texture(state, texture, -1, -1)",
        "flight_get_wgpu_texture_entry_mip_level_count(first) == 1",
        "second_version > first_version",
        "flight_is_wgpu_bitmap_displacement_effect_resolvable(",
        "flight_get_wgpu_render_texture_explanation_width(effect_dest_explanation) == 8",
        "skipped (no adapter)",
    ] {
        assert!(
            HEADLESS_RENDER_SOURCE.contains(proof),
            "strict-C proof lacks `{proof}`"
        );
    }
    assert!(!HEADLESS_RENDER_SOURCE.contains("flight_register_standard_wgpu_texture_resolvers"));
    assert!(ROOT_CENSUS.contains("render-wgpu\tstandardWgpuTextureResolvers\tgenerated\t"));
}
