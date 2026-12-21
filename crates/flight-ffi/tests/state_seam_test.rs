//! Exported Rust-only D5 constructors use the same owned state-seam lowering without making the
//! constructor part of the TypeScript public perimeter.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn motion_path_direction_uses_its_signed_numeric_union_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");

    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_set_motion_path_direction(mp: *mut flight_sdk::MotionPath, direction: i8) {\n    let direction = match direction {\n        1 => flight_sdk::MotionPathDirection::Forward,\n        -1 => flight_sdk::MotionPathDirection::Backward,\n        _ => panic!(\"direction must be 1 or -1, got {}\", direction),\n    };\n    flight_sdk::set_motion_path_direction(unsafe { &mut *mp }, direction);\n}"
    ));
    assert!(header.contains("void flight_set_motion_path_direction(void * arg0, int8_t arg1);"));
    assert!(shim.contains(
        "HL_PRIM void HL_NAME(flight_set_motion_path_direction)(vbyte * arg0, int arg1) { flight_set_motion_path_direction((void *)arg0, (int8_t)arg1); }\nDEFINE_PRIM(_VOID, flight_set_motion_path_direction, _BYTES _I32);"
    ));
    assert!(graph.contains(
        "function|flight_set_motion_path_direction|surface|reachable|-\nconsume|flight_set_motion_path_direction|Box<flight_sdk::MotionPath>\n"
    ));
    assert!(!graph.contains(
        "consume|flight_set_motion_path_direction|*const flight_sdk::MotionPathDirection\n"
    ));
}

#[test]
fn root_exported_effect_padding_constructor_owns_the_borrowed_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_effect_padding\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_effect_padding() -> *mut flight_sdk::EffectPadding {\n    return Box::into_raw(Box::new(flight_sdk::create_effect_padding()));\n}"
    ));
    assert!(header.contains(
        "/* Caller owns the return value; call flight_free_effect_padding when done. */\nvoid * flight_create_effect_padding(void);"
    ));
    assert!(header.contains("void flight_free_effect_padding(void * arg0);"));
    assert!(graph.contains("function|flight_create_effect_padding|surface|reachable|-\n"));
    assert!(
        graph.contains("produce|flight_create_effect_padding|Box<flight_sdk::EffectPadding>\n")
    );
}

#[test]
fn canvas_host_surface_table_preserves_host_provenance_and_unlocks_its_lifecycle() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_canvas_host_surfaces\n"));
    assert!(wrappers.contains("const FFI_CANVAS_HOST_SURFACES_TOKEN_TAG: usize = 97;"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_canvas_host_surfaces() -> *mut flight_sdk::CanvasHostSurfaces {\n    let Some(token) = ffi_mint_registry_token(FFI_CANVAS_HOST_SURFACES_TOKEN_TAG)"
    ));
    assert!(
        wrappers
            .contains("if registry.get(&token).is_some_and(|surfaces| surfaces.hosts.is_empty())")
    );
    assert!(header.contains(
        "Caller owns the return value; call flight_free_canvas_host_surfaces when done."
    ));
    assert!(header.contains(
        "void * flight_create_canvas_host_surface(void * arg0, void * arg1, double arg2, double arg3);"
    ));
    assert!(graph.contains(
        "produce|flight_create_canvas_host_surface|Box<flight_sdk::Ref<flight_sdk::CanvasSurface>>\n"
    ));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_canvas_surface_from_native_handle(capability: *const flight_sdk::HostCanvasCapability, handle: *const flight_sdk::Ref<flight_sdk::CanvasSurface>, options: *const flight_sdk::CanvasRenderingContext2DSettings)"
    ));
    assert!(wrappers.contains(
        "let Some(ffi_native_handle) = flight_sdk::get_surface_handle(&*ffi_surface_guard_handle)"
    ));
    assert!(wrappers.contains("drop(ffi_surface_guard_handle);"));
    assert!(header.contains(
        "The handle parameter is a borrowed CanvasSurface carrier. The wrapper clones its private NativeSurfaceHandle for the new surface; the caller retains the source surface and must keep its host-owned drawable alive while either surface is used. NULL is refused."
    ));
    assert!(header.contains(
        "void * flight_create_canvas_surface_from_native_handle(void * arg0, void * arg1, void * arg2);"
    ));
    assert!(graph.contains(
        "optional|flight_create_canvas_surface_from_native_handle|Box<flight_sdk::Ref<flight_sdk::CanvasSurface>>\n"
    ));

    for (package, operation, function) in [
        (
            "render",
            "createCanvasHostSurface",
            "flight_create_canvas_host_surface",
        ),
        (
            "render",
            "destroyCanvasHostSurface",
            "flight_destroy_canvas_host_surface",
        ),
        (
            "render",
            "getCanvasHostSurface",
            "flight_get_canvas_host_surface",
        ),
        (
            "surface",
            "destroyCanvasSurface",
            "flight_destroy_canvas_surface",
        ),
        (
            "surface",
            "createCanvasSurfaceFromNativeHandle",
            "flight_create_canvas_surface_from_native_handle",
        ),
    ] {
        // The SDL window host and the native canvas host lend a HostCanvasCapability, so with
        // either linked the canvas host surface lifecycle is reachable; without one, it stays tied
        // to a host-issued capability.
        let classification = if cfg!(any(feature = "host-canvas", feature = "host-sdl")) {
            format!("function|{function}|surface|reachable|-\n")
        } else {
            format!("function|{function}|surface|policy-exempt|host_capability\n")
        };
        assert!(
            graph.contains(&classification),
            "{function} must be reachable exactly when a host lends a canvas capability"
        );
        assert!(
            census
                .lines()
                .any(|line| line == format!("{package}\t{operation}\tgenerated\t")),
            "{package}.{operation} remains outside the generated root"
        );
        assert!(
            !residual
                .lines()
                .any(|line| line.starts_with(&format!("{package}\t{operation}\t"))),
            "{package}.{operation} remains in the residual"
        );
    }
}

#[test]
fn app_login_item_like_carrier_unlocks_partial_login_settings() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_app_login_item_like\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_app_login_item_like() -> *mut flight_sdk::AppLoginItemLike {\n    return Box::into_raw(Box::new(flight_sdk::app::contract::create_app_login_item_like()));\n}"
    ));
    assert!(
        header.contains(
            "Caller owns the return value; call flight_free_app_login_item_like when done."
        )
    );
    assert!(graph.contains(
        "function|flight_create_app_login_item_like|surface|reachable|-\nproduce|flight_create_app_login_item_like|Box<flight_sdk::AppLoginItemLike>\n"
    ));

    for operation in ["clear", "get", "has", "set"] {
        for field in ["open_as_hidden", "open_at_login", "path"] {
            let name = format!("flight_{operation}_app_login_item_like_{field}");
            assert!(
                graph.contains(&format!("function|{name}|surface|reachable|-\n")),
                "login item settings accessor remains unreachable: {name}"
            );
            assert!(
                !reachability
                    .lines()
                    .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
                "login item settings accessor remains in the unreachable baseline: {name}"
            );
        }
    }

    assert!(graph.contains(
        "function|flight_set_app_login_item|surface|policy-exempt|host_capability\nconsume|flight_set_app_login_item|*const flight_sdk::HostAppLoginItemCapability\nconsume|flight_set_app_login_item|Box<flight_sdk::AppLoginItemLike>\n"
    ));
    assert!(
        !reachability
            .lines()
            .any(|line| line.starts_with("unreachable|flight_set_app_login_item|"))
    );
    assert!(
        census
            .lines()
            .any(|line| line == "app\tsetAppLoginItem\tgenerated\t")
    );
    assert!(!wrappers.contains("app_login_item_like_args"));
    assert!(!header.contains("app_login_item_like_args"));
    assert!(!reachability.contains("flight_sdk::AppLoginItemLike"));
}

#[test]
fn locale_input_carrier_unlocks_the_intl_root() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_locale_input\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_locale_input(locale: *const std::ffi::c_char) -> *mut flight_sdk::LocaleInput {\n    let Some(ffi_text_locale) = (unsafe { ffi_c_str(locale) }) else { return std::ptr::null_mut(); };\n    return Box::into_raw(Box::new(flight_sdk::create_locale_input(ffi_text_locale)));\n}"
    ));
    assert!(header.contains(
        "/* Caller owns the return value; call flight_free_locale_input when done. */\nvoid * flight_create_locale_input(const char * arg0);"
    ));
    assert!(graph.contains(
        "function|flight_create_locale_input|surface|reachable|-\nproduce|flight_create_locale_input|Box<flight_sdk::LocaleInput>\n"
    ));

    for export in [
        "compareStrings",
        "formatCompactNumber",
        "formatCurrency",
        "formatDate",
        "formatDateTime",
        "formatList",
        "formatNumber",
        "formatPercent",
        "formatRelativeTime",
        "formatTime",
        "formatUnit",
        "selectOrdinalCategory",
        "selectPluralCategory",
        "sortStrings",
    ] {
        let row = format!("intl\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Intl root row was not unlocked by the LocaleInput carrier: {export}"
        );
    }
    assert!(
        !residual.lines().any(|line| line.starts_with("intl\t")),
        "the LocaleInput carrier must leave no Intl root residual"
    );
    assert!(
        !reachability.contains("*const flight_sdk::LocaleInput"),
        "the LocaleInput carrier must remove its blocking edge from the unreachable baseline"
    );
}

#[test]
fn marked_bitmap_convolution_options_unlock_the_complete_options_family() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_bitmap_convolution_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_bitmap_convolution_options() -> *mut flight_sdk::BitmapConvolutionOptions {\n    return Box::into_raw(Box::new(flight_sdk::create_bitmap_convolution_options()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_bitmap_convolution_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_bitmap_convolution_options|surface|reachable|-\nproduce|flight_create_bitmap_convolution_options|Box<flight_sdk::BitmapConvolutionOptions>\n"
    ));

    for name in [
        "flight_clear_bitmap_convolution_options_bias",
        "flight_clear_bitmap_convolution_options_divisor",
        "flight_clear_bitmap_convolution_options_edge",
        "flight_clear_bitmap_convolution_options_preserve_alpha",
        "flight_convolve_bitmap",
        "flight_get_bitmap_convolution_options_bias",
        "flight_get_bitmap_convolution_options_divisor",
        "flight_get_bitmap_convolution_options_edge",
        "flight_get_bitmap_convolution_options_matrix",
        "flight_get_bitmap_convolution_options_matrix_x",
        "flight_get_bitmap_convolution_options_matrix_y",
        "flight_get_bitmap_convolution_options_preserve_alpha",
        "flight_has_bitmap_convolution_options_bias",
        "flight_has_bitmap_convolution_options_divisor",
        "flight_has_bitmap_convolution_options_edge",
        "flight_has_bitmap_convolution_options_preserve_alpha",
        "flight_set_bitmap_convolution_options_bias",
        "flight_set_bitmap_convolution_options_divisor",
        "flight_set_bitmap_convolution_options_edge",
        "flight_set_bitmap_convolution_options_matrix",
        "flight_set_bitmap_convolution_options_matrix_x",
        "flight_set_bitmap_convolution_options_matrix_y",
        "flight_set_bitmap_convolution_options_preserve_alpha",
    ] {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "convolution wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "convolution wrapper remains in the unreachable baseline: {name}"
        );
    }

    assert!(
        census
            .lines()
            .any(|line| line == "bitmap\tconvolveBitmap\tgenerated\t")
    );
    assert!(!reachability.contains("flight_sdk::BitmapConvolutionOptions"));
}

#[test]
fn marked_bitmap_bevel_options_unlock_the_complete_options_family() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_bitmap_bevel_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_bitmap_bevel_options() -> *mut flight_sdk::BitmapBevelOptions {\n    return Box::into_raw(Box::new(flight_sdk::create_bitmap_bevel_options()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_bitmap_bevel_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_bitmap_bevel_options|surface|reachable|-\nproduce|flight_create_bitmap_bevel_options|Box<flight_sdk::BitmapBevelOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "bevel wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "bevel wrapper remains in the unreachable baseline: {name}"
        );
    };
    assert_reachable("flight_bevel_bitmap");
    for operation in ["clear", "get", "has", "set"] {
        for field in [
            "angle",
            "distance",
            "highlight_color",
            "intensity",
            "passes",
            "radius_x",
            "radius_y",
            "shadow_color",
            "type_",
        ] {
            assert_reachable(&format!("flight_{operation}_bitmap_bevel_options_{field}"));
        }
    }

    assert!(
        census
            .lines()
            .any(|line| line == "bitmap\tbevelBitmap\tgenerated\t")
    );
    assert!(!reachability.contains("flight_sdk::BitmapBevelOptions"));
}

#[test]
fn marked_bitmap_gradient_bevel_options_unlock_the_complete_options_family() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_bitmap_gradient_bevel_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_bitmap_gradient_bevel_options() -> *mut flight_sdk::BitmapGradientBevelOptions {\n    return Box::into_raw(Box::new(flight_sdk::create_bitmap_gradient_bevel_options()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_bitmap_gradient_bevel_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_bitmap_gradient_bevel_options|surface|reachable|-\nproduce|flight_create_bitmap_gradient_bevel_options|Box<flight_sdk::BitmapGradientBevelOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "gradient bevel wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "gradient bevel wrapper remains in the unreachable baseline: {name}"
        );
    };
    assert_reachable("flight_gradient_bevel_bitmap");
    for operation in ["clear", "get", "has", "set"] {
        for field in [
            "angle",
            "distance",
            "intensity",
            "passes",
            "radius_x",
            "radius_y",
            "type_",
        ] {
            assert_reachable(&format!(
                "flight_{operation}_bitmap_gradient_bevel_options_{field}"
            ));
        }
    }

    assert!(
        census
            .lines()
            .any(|line| line == "bitmap\tgradientBevelBitmap\tgenerated\t")
    );
    assert!(!reachability.contains("flight_sdk::BitmapGradientBevelOptions"));
}

#[test]
fn marked_bitmap_displacement_options_share_the_map_and_unlock_the_complete_family() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_bitmap_displacement_map_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_bitmap_displacement_map_options(map: *const flight_sdk::BitmapRegion) -> *mut flight_sdk::BitmapDisplacementMapOptions {\n    if map.is_null() { return std::ptr::null_mut(); }\n    return Box::into_raw(Box::new(flight_sdk::create_bitmap_displacement_map_options(unsafe { &*map })));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_bitmap_displacement_map_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_bitmap_displacement_map_options|surface|reachable|-\nconsume|flight_create_bitmap_displacement_map_options|Box<flight_sdk::BitmapRegion>\nproduce|flight_create_bitmap_displacement_map_options|Box<flight_sdk::BitmapDisplacementMapOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "displacement wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "displacement wrapper remains in the unreachable baseline: {name}"
        );
    };
    assert_reachable("flight_displace_bitmap");
    for operation in ["clear", "get", "has", "set"] {
        for field in [
            "component_x",
            "component_y",
            "edge_mode",
            "fill_color",
            "mode",
            "scale_x",
            "scale_y",
        ] {
            assert_reachable(&format!(
                "flight_{operation}_bitmap_displacement_map_options_{field}"
            ));
        }
    }

    assert!(
        census
            .lines()
            .any(|line| line == "bitmap\tdisplaceBitmap\tgenerated\t")
    );
    assert!(!reachability.contains("flight_sdk::BitmapDisplacementMapOptions"));
}

#[test]
fn marked_bitmap_box_blur_options_unlock_the_complete_options_family() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_bitmap_box_blur_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_bitmap_box_blur_options() -> *mut flight_sdk::BitmapBoxBlurOptions {\n    return Box::into_raw(Box::new(flight_sdk::create_bitmap_box_blur_options()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_bitmap_box_blur_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_bitmap_box_blur_options|surface|reachable|-\nproduce|flight_create_bitmap_box_blur_options|Box<flight_sdk::BitmapBoxBlurOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "box blur wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "box blur wrapper remains in the unreachable baseline: {name}"
        );
    };
    assert_reachable("flight_box_blur_bitmap");
    for operation in ["clear", "get", "has", "set"] {
        for field in ["passes", "radius_x", "radius_y"] {
            assert_reachable(&format!(
                "flight_{operation}_bitmap_box_blur_options_{field}"
            ));
        }
    }

    assert!(
        census
            .lines()
            .any(|line| line == "bitmap\tboxBlurBitmap\tgenerated\t")
    );
    assert!(!reachability.contains("flight_sdk::BitmapBoxBlurOptions"));
}

#[test]
fn marked_grid_slice_options_unlock_texture_atlas_and_spritesheet_grid_creation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_grid_slice_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_grid_slice_options() -> *mut flight_sdk::GridSliceOptions {\n    return Box::into_raw(Box::new(flight_sdk::create_grid_slice_options()));\n}"
    ));
    assert!(
        header.contains(
            "Caller owns the return value; call flight_free_grid_slice_options when done."
        )
    );
    assert!(graph.contains(
        "function|flight_create_grid_slice_options|surface|reachable|-\nproduce|flight_create_grid_slice_options|Box<flight_sdk::GridSliceOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "grid slice wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "grid slice wrapper remains in the unreachable baseline: {name}"
        );
    };
    for name in [
        "flight_create_spritesheet_from_grid",
        "flight_create_texture_atlas_from_grid",
    ] {
        assert_reachable(name);
    }
    for operation in ["get", "set"] {
        for field in [
            "columns",
            "image_file",
            "image_height",
            "image_width",
            "rows",
        ] {
            assert_reachable(&format!("flight_{operation}_grid_slice_options_{field}"));
        }
    }
    for operation in ["clear", "get", "has", "set"] {
        for field in [
            "frame_height",
            "frame_width",
            "margin_x",
            "margin_y",
            "name_prefix",
            "spacing_x",
            "spacing_y",
        ] {
            assert_reachable(&format!("flight_{operation}_grid_slice_options_{field}"));
        }
    }

    for row in [
        "spritesheet\tcreateSpritesheetFromGrid\tgenerated\t",
        "textureatlas\tcreateTextureAtlasFromGrid\tgenerated\t",
    ] {
        assert!(census.lines().any(|line| line == row));
    }
    assert!(!reachability.contains("flight_sdk::GridSliceOptions"));
}

#[test]
fn marked_texture_atlas_region_options_unlock_the_partial_region_setter() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_texture_atlas_region_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_texture_atlas_region_options() -> *mut flight_sdk::TextureAtlasRegionOptions {\n    return Box::into_raw(Box::new(flight_sdk::create_texture_atlas_region_options()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_texture_atlas_region_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_texture_atlas_region_options|surface|reachable|-\nproduce|flight_create_texture_atlas_region_options|Box<flight_sdk::TextureAtlasRegionOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "texture atlas region options wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "texture atlas region options wrapper remains in the unreachable baseline: {name}"
        );
    };
    assert_reachable("flight_set_texture_atlas_region");
    for operation in ["clear", "get", "has", "set"] {
        for field in [
            "height",
            "id",
            "name",
            "original_height",
            "original_width",
            "page_name",
            "pivot_x",
            "pivot_y",
            "source_x",
            "source_y",
            "trimmed",
            "width",
            "x",
            "y",
        ] {
            assert_reachable(&format!(
                "flight_{operation}_texture_atlas_region_options_{field}"
            ));
        }
    }

    assert!(
        census
            .lines()
            .any(|line| line == "textureatlas\tsetTextureAtlasRegion\tgenerated\t")
    );
    assert!(!reachability.contains("flight_sdk::TextureAtlasRegionOptions"));
}

#[test]
fn marked_message_dialog_options_unlock_the_dialog_family() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_message_dialog_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_message_dialog_options() -> *mut flight_sdk::MessageDialogOptions {\n    return Box::into_raw(Box::new(flight_sdk::create_message_dialog_options()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_message_dialog_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_message_dialog_options|surface|reachable|-\nproduce|flight_create_message_dialog_options|Box<flight_sdk::MessageDialogOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "message dialog options wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "message dialog options wrapper remains in the unreachable baseline: {name}"
        );
    };
    for name in [
        "flight_show_confirm_dialog",
        "flight_show_error_dialog",
        "flight_show_info_dialog",
        "flight_show_message_dialog",
        "flight_show_warning_dialog",
    ] {
        assert!(
            [
                format!("function|{name}|surface|reachable|-"),
                format!("function|{name}|surface|policy-exempt|host_capability"),
            ]
            .iter()
            .any(|row| graph.lines().any(|line| line == row)),
            "message dialog root has no reachable or host-capability classification: {name}"
        );
        for carrier in [
            "*const flight_sdk::HostMessageDialogCapability",
            "Box<flight_sdk::MessageDialogOptions>",
        ] {
            assert!(
                graph
                    .lines()
                    .any(|line| line == format!("consume|{name}|{carrier}")),
                "message dialog root does not consume {carrier}: {name}"
            );
        }
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "message dialog root remains in the unreachable baseline: {name}"
        );
    }
    for operation in ["get", "set"] {
        assert_reachable(&format!(
            "flight_{operation}_message_dialog_options_message"
        ));
    }
    for operation in ["clear", "get", "has", "set"] {
        for field in [
            "cancel_id",
            "checkbox_checked",
            "checkbox_label",
            "default_id",
            "detail",
            "kind",
            "title",
        ] {
            assert_reachable(&format!(
                "flight_{operation}_message_dialog_options_{field}"
            ));
        }
    }

    for export in [
        "showConfirmDialog",
        "showErrorDialog",
        "showInfoDialog",
        "showMessageDialog",
        "showWarningDialog",
    ] {
        assert!(
            census
                .lines()
                .any(|line| line == format!("dialog\t{export}\tgenerated\t")),
            "dialog root remains residual: {export}"
        );
    }
    assert!(!reachability.contains("flight_sdk::MessageDialogOptions"));
}
#[test]
fn prompt_dialog_options_carrier_unlocks_the_prompt_root() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_prompt_dialog_options\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_prompt_dialog_options() -> *mut flight_sdk::PromptDialogOptions {\n    return Box::into_raw(Box::new(flight_sdk::dialog::contract::create_prompt_dialog_options()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_prompt_dialog_options when done."
    ));
    assert!(graph.contains(
        "function|flight_create_prompt_dialog_options|surface|reachable|-\nproduce|flight_create_prompt_dialog_options|Box<flight_sdk::PromptDialogOptions>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "prompt dialog options wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "prompt dialog options wrapper remains in the unreachable baseline: {name}"
        );
    };
    for operation in ["get", "set"] {
        assert_reachable(&format!("flight_{operation}_prompt_dialog_options_message"));
    }
    for operation in ["clear", "get", "has", "set"] {
        for field in ["default_value", "placeholder", "title"] {
            assert_reachable(&format!("flight_{operation}_prompt_dialog_options_{field}"));
        }
    }

    assert!(graph.contains(
        "function|flight_show_prompt_dialog|surface|policy-exempt|host_capability\nconsume|flight_show_prompt_dialog|*const flight_sdk::HostPromptDialogCapability\nconsume|flight_show_prompt_dialog|Box<flight_sdk::PromptDialogOptions>\n"
    ));
    assert!(
        !reachability
            .lines()
            .any(|line| line.starts_with("unreachable|flight_show_prompt_dialog|"))
    );
    assert!(
        census
            .lines()
            .any(|line| line == "dialog\tshowPromptDialog\tgenerated\t")
    );
    assert!(!reachability.contains("flight_sdk::PromptDialogOptions"));
}

#[test]
fn notification_request_carrier_unlocks_delivery_and_scheduling() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_notification_request\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_notification_request() -> *mut flight_sdk::NotificationRequest {\n    return Box::into_raw(Box::new(flight_sdk::notification::contract::create_notification_request()));\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_notification_request when done."
    ));
    assert!(graph.contains(
        "function|flight_create_notification_request|surface|reachable|-\nproduce|flight_create_notification_request|Box<flight_sdk::NotificationRequest>\n"
    ));

    let assert_reachable = |name: &str| {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "notification request wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "notification request wrapper remains in the unreachable baseline: {name}"
        );
    };
    for operation in ["get", "set"] {
        assert_reachable(&format!("flight_{operation}_notification_request_title"));
    }
    for operation in ["clear", "get", "has", "set"] {
        for field in [
            "badge",
            "body",
            "dir",
            "icon",
            "id",
            "image",
            "lang",
            "renotify",
            "require_interaction",
            "silent",
            "tag",
            "timestamp",
            "vibrate",
        ] {
            assert_reachable(&format!("flight_{operation}_notification_request_{field}"));
        }
    }

    for name in ["flight_schedule_notification", "flight_show_notification"] {
        assert!(
            graph.contains(&format!(
                "function|{name}|surface|policy-exempt|host_capability\n"
            )),
            "notification root is not generated through its host capability: {name}"
        );
        assert!(
            graph.contains(&format!(
                "consume|{name}|Box<flight_sdk::NotificationRequest>\n"
            )),
            "notification root does not consume the produced request: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "notification root remains in the unreachable baseline: {name}"
        );
    }
    for operation in ["clear", "get", "has", "set"] {
        let name = format!("flight_{operation}_notification_schedule_outcome_precision");
        assert!(
            graph.contains(&format!(
                "function|{name}|surface|policy-exempt|host_capability\n"
            )),
            "schedule outcome accessor is not generated: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "schedule outcome accessor remains in the unreachable baseline: {name}"
        );
    }

    for export in ["scheduleNotification", "showNotification"] {
        assert!(
            census
                .lines()
                .any(|line| line == format!("notification\t{export}\tgenerated\t")),
            "notification root remains residual: {export}"
        );
    }
    assert!(!reachability.contains("flight_sdk::NotificationRequest"));
    assert!(!reachability.contains("flight_sdk::NotificationScheduleOutcome"));
}

#[test]
fn marked_glyph_atlas_options_unlock_the_atlas_and_downstream_glyph_families() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_glyph_atlas_options\n"));
    // The wrapper's behaviour, right-kind and wrong-kind rasterizers, is proven at run time by
    // glyph_atlas_options_take_a_rasterizer_and_refuse_other_kinds; here it only has to exist.
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_glyph_atlas_options(rasterizer_backend: *const flight_sdk::HostGlyphRasterizerCapability) -> *mut flight_sdk::GlyphAtlasOptions {"
    ));
    assert!(
        header.contains(
            "Caller owns the return value; call flight_free_glyph_atlas_options when done."
        )
    );
    assert!(graph.contains(
        "function|flight_create_glyph_atlas_options|surface|reachable|-\nconsume|flight_create_glyph_atlas_options|Box<flight_sdk::HostGlyphRasterizerCapability>\nproduce|flight_create_glyph_atlas_options|Box<flight_sdk::GlyphAtlasOptions>\n"
    ));

    for name in [
        "flight_clear_glyph_atlas_dirty",
        "flight_clear_glyph_atlas_options_font_style",
        "flight_clear_glyph_atlas_options_font_weight",
        "flight_clear_glyph_atlas_options_max_area",
        "flight_clear_glyph_atlas_options_max_bytes",
        "flight_clear_glyph_atlas_options_max_glyphs",
        "flight_clear_glyph_atlas_options_padding",
        "flight_create_bitmap_font_from_glyph_atlas",
        "flight_create_glyph_atlas",
        "flight_create_glyph_source_from_bitmap_font",
        "flight_create_glyph_source_from_glyph_atlas",
        "flight_disable_glyph_atlas_guards",
        "flight_dispose_glyph_atlas",
        "flight_explain_bitmap_font_glyph",
        "flight_explain_bitmap_text_missing_glyphs",
        "flight_explain_glyph_atlas_entry",
        "flight_format_bitmap_font_fnt",
        "flight_get_bitmap_font_encoding",
        "flight_get_bitmap_font_glyph",
        "flight_get_bitmap_font_glyph_order",
        "flight_get_bitmap_font_kerning",
        "flight_get_bitmap_font_kerning_order",
        "flight_get_bitmap_font_metrics",
        "flight_get_bitmap_font_page",
        "flight_get_bitmap_font_pages",
        "flight_get_bitmap_text_missing_glyphs_missing_codepoints",
        "flight_get_bitmap_text_missing_glyphs_total_codepoints",
        "flight_get_glyph_atlas_bitmap",
        "flight_get_glyph_atlas_dirty_region",
        "flight_get_glyph_atlas_entry",
        "flight_get_glyph_atlas_entry_explanation_glyph_height",
        "flight_get_glyph_atlas_entry_explanation_glyph_width",
        "flight_get_glyph_atlas_entry_explanation_renderable",
        "flight_get_glyph_atlas_entry_explanation_usable_height",
        "flight_get_glyph_atlas_entry_explanation_usable_width",
        "flight_get_glyph_atlas_kerning",
        "flight_get_glyph_atlas_layout_version",
        "flight_get_glyph_atlas_metrics",
        "flight_get_glyph_atlas_options_font_family",
        "flight_get_glyph_atlas_options_font_size",
        "flight_get_glyph_atlas_options_font_style",
        "flight_get_glyph_atlas_options_font_weight",
        "flight_get_glyph_atlas_options_height",
        "flight_get_glyph_atlas_options_max_area",
        "flight_get_glyph_atlas_options_max_bytes",
        "flight_get_glyph_atlas_options_max_glyphs",
        "flight_get_glyph_atlas_options_padding",
        "flight_get_glyph_atlas_options_width",
        "flight_has_bitmap_font_glyph",
        "flight_has_glyph_atlas_options_font_style",
        "flight_has_glyph_atlas_options_font_weight",
        "flight_has_glyph_atlas_options_max_area",
        "flight_has_glyph_atlas_options_max_bytes",
        "flight_has_glyph_atlas_options_max_glyphs",
        "flight_has_glyph_atlas_options_padding",
        "flight_set_bitmap_font_glyph_order",
        "flight_set_bitmap_font_kerning_order",
        "flight_set_bitmap_text_missing_glyphs_missing_codepoints",
        "flight_set_bitmap_text_missing_glyphs_total_codepoints",
        "flight_set_glyph_atlas_entry_explanation_glyph_height",
        "flight_set_glyph_atlas_entry_explanation_glyph_width",
        "flight_set_glyph_atlas_entry_explanation_renderable",
        "flight_set_glyph_atlas_entry_explanation_usable_height",
        "flight_set_glyph_atlas_entry_explanation_usable_width",
        "flight_set_glyph_atlas_options_font_family",
        "flight_set_glyph_atlas_options_font_size",
        "flight_set_glyph_atlas_options_font_style",
        "flight_set_glyph_atlas_options_font_weight",
        "flight_set_glyph_atlas_options_height",
        "flight_set_glyph_atlas_options_max_area",
        "flight_set_glyph_atlas_options_max_bytes",
        "flight_set_glyph_atlas_options_max_glyphs",
        "flight_set_glyph_atlas_options_padding",
        "flight_set_glyph_atlas_options_width",
        "flight_summarize_bitmap_font",
    ] {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "glyph-atlas-seeded wrapper remains unreachable: {name}"
        );
        assert!(
            !reachability
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{name}|"))),
            "glyph-atlas-seeded wrapper remains in the unreachable baseline: {name}"
        );
    }

    for export in [
        "clearGlyphAtlasDirty",
        "createGlyphAtlas",
        "createGlyphSourceFromGlyphAtlas",
        "disableGlyphAtlasGuards",
        "disposeGlyphAtlas",
        "enableGlyphAtlasGuards",
        "explainGlyphAtlasEntry",
        "getGlyphAtlasBitmap",
        "getGlyphAtlasDirtyRegion",
        "getGlyphAtlasEntry",
        "getGlyphAtlasKerning",
        "getGlyphAtlasLayoutVersion",
        "getGlyphAtlasMetrics",
    ] {
        assert!(
            census
                .lines()
                .any(|line| line == format!("glyphatlas\t{export}\tgenerated\t"))
        );
    }
    assert!(!reachability.contains("flight_sdk::GlyphAtlasOptions"));
}

#[test]
fn marked_parameterized_gui_producers_unlock_their_controller_families() {
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    for (name, carrier) in [
        (
            "flight_create_button_controller_options",
            "ButtonControllerOptions",
        ),
        (
            "flight_create_progress_bar_controller_options",
            "ProgressBarControllerOptions",
        ),
        (
            "flight_create_scroll_bar_controller_options",
            "ScrollBarControllerOptions",
        ),
        (
            "flight_create_scroll_view_controller_options",
            "ScrollViewControllerOptions",
        ),
        (
            "flight_create_slider_controller_options",
            "SliderControllerOptions",
        ),
        (
            "flight_create_split_pane_controller_options",
            "SplitPaneControllerOptions",
        ),
        (
            "flight_create_toggle_controller_options",
            "ToggleControllerOptions",
        ),
        (
            "flight_create_tooltip_controller_options",
            "TooltipControllerOptions",
        ),
        (
            "flight_create_window_controller_options",
            "WindowControllerOptions",
        ),
    ] {
        assert!(
            stats.contains(&format!("  state seam: {name}\n")),
            "missing explicit state seam: {name}"
        );
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "unreachable explicit state seam: {name}"
        );
        assert!(
            graph.contains(&format!("produce|{name}|Box<flight_sdk::{carrier}>\n")),
            "missing producer edge for {name}"
        );
    }

    for export in [
        "createButtonController",
        "disposeButtonController",
        "getButtonControllerSignals",
        "isButtonControllerDisabled",
        "setButtonControllerDisabled",
        "createProgressBarController",
        "disposeProgressBarController",
        "getProgressBarControllerValue",
        "setProgressBarControllerValue",
        "createScrollBarController",
        "disposeScrollBarController",
        "getScrollBarControllerSignals",
        "getScrollBarControllerValue",
        "setScrollBarControllerValue",
        "createScrollViewController",
        "disposeScrollViewController",
        "getScrollViewControllerSignals",
        "getScrollViewControllerX",
        "getScrollViewControllerY",
        "setScrollViewControllerPosition",
        "createSliderController",
        "disposeSliderController",
        "getSliderControllerSignals",
        "getSliderControllerValue",
        "setSliderControllerValue",
        "createSplitPaneController",
        "disposeSplitPaneController",
        "getSplitPaneControllerPosition",
        "getSplitPaneControllerSignals",
        "setSplitPaneControllerPosition",
        "createToggleController",
        "disposeToggleController",
        "getToggleControllerSignals",
        "isToggleControllerChecked",
        "setToggleControllerChecked",
        "createTooltipController",
        "disposeTooltipController",
        "hideTooltipController",
        "showTooltipController",
        "createWindowController",
        "disposeWindowController",
        "getWindowControllerSignals",
        "setWindowControllerPosition",
        "setWindowControllerSize",
    ] {
        let row = format!("gui\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "GUI root row was not removed from the residual: {export}"
        );
    }
}

#[test]
fn marked_flow_guard_state_preserves_shared_handle_ownership() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_flow_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_flow_guard_state() -> *mut std::ffi::c_void {\n    let arc = flight_sdk::create_flow_guard_state();\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_flow_guard_state_ref when done."
    ));
    assert!(header.contains("void flight_free_flow_guard_state_ref(void * arg0);"));
    assert!(graph.contains(
        "function|flight_create_flow_guard_state|surface|reachable|-\nproduce|flight_create_flow_guard_state|Box<flight_sdk::Ref<flight_sdk::FlowGuardState>>\n"
    ));
    assert!(wrappers.contains(
        "flight_sdk::disable_flow_guards(unsafe { (*(state as *const flight_sdk::Ref<flight_sdk::FlowGuardState>)).clone() });"
    ));
    assert!(wrappers.contains(
        "flight_sdk::enable_flow_guards(unsafe { (*(state as *const flight_sdk::Ref<flight_sdk::FlowGuardState>)).clone() }, unsafe { (*(log_state as *const flight_sdk::Ref<flight_sdk::LogState>)).clone() }"
    ));

    for export in ["disableFlowGuards", "enableFlowGuards"] {
        let row = format!("flow\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Flow guard-state root row was not removed: {export}"
        );
    }
    // The guard-state seam never produces FlowState: only the dedicated empty-state producer does,
    // and that producer is what makes push and replace reachable.
    let flow_state_producers: Vec<_> = graph
        .lines()
        .filter(|line| {
            line.starts_with("produce|")
                && line.ends_with("|Box<flight_sdk::Ref<flight_sdk::FlowState>>")
        })
        .collect();
    assert_eq!(
        flow_state_producers,
        ["produce|flight_create_empty_flow_state_ref|Box<flight_sdk::Ref<flight_sdk::FlowState>>"],
        "the guard-state seam must not claim the FlowState carrier"
    );
    for export in ["pushFlowState", "replaceFlowState"] {
        let row = format!("flow\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "FlowState root row was not removed: {export}"
        );
    }
}

#[test]
fn debug_state_uses_one_shared_handle_representation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let reachability = generated("ffi_reachability_baseline.tsv");
    let dual_produced = generated("ffi_dual_produced_types.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_debug_state() -> *mut std::ffi::c_void {\n    let arc = flight_sdk::create_debug_state();\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(
        header
            .contains("Caller owns the return value; call flight_free_debug_state_ref when done.")
    );
    assert!(header.contains("void flight_free_debug_state_ref(void * arg0);"));
    assert!(graph.contains(
        "function|flight_create_debug_state|surface|reachable|-\nproduce|flight_create_debug_state|Box<flight_sdk::Ref<flight_sdk::DebugState>>\n"
    ));
    assert!(!graph.contains("produce|flight_create_debug_state|Box<flight_sdk::DebugState>\n"));
    assert!(!dual_produced.contains("DebugState"));

    for export in [
        "beginDebugSpan",
        "disableDebug",
        "enableDebug",
        "isDebugEnabled",
        "markDebugFrame",
        "unregisterDebugSubsystem",
    ] {
        let row = format!("debug\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Debug root row was not unlocked by the shared state carrier: {export}"
        );
    }

    // The hooks are caller data (every field optional, a TypeScript literal), so the default struct
    // constructor makes them; registration then needs only the shared state carrier.
    assert!(
        census
            .lines()
            .any(|line| line == "debug\tregisterDebugSubsystem\tgenerated\t")
    );
    assert!(graph.contains(
        "function|flight_register_debug_subsystem|surface|reachable|-\nconsume|flight_register_debug_subsystem|Box<flight_sdk::DebugSubsystemHooks>\nconsume|flight_register_debug_subsystem|Box<flight_sdk::Ref<flight_sdk::DebugState>>\n"
    ));
    assert!(graph.contains(
        "produce|flight_create_debug_subsystem_hooks|Box<flight_sdk::DebugSubsystemHooks>\n"
    ));
    assert!(!reachability.contains("|flight_register_debug_subsystem|"));
    assert!(!reachability.contains("*const flight_sdk::Ref<flight_sdk::DebugState>"));
}

#[test]
fn marked_ref_returning_socket_guard_preserves_shared_handle_ownership() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_socket_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_socket_guard_state() -> *mut std::ffi::c_void {\n    let arc = flight_sdk::create_socket_guard_state();\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(header.contains(
        "Caller owns the return value; call flight_free_socket_guard_state_ref when done."
    ));
    assert!(header.contains("void flight_free_socket_guard_state_ref(void * arg0);"));
    assert!(graph.contains(
        "function|flight_create_socket_guard_state|surface|reachable|-\nproduce|flight_create_socket_guard_state|Box<flight_sdk::Ref<flight_sdk::SocketGuardState>>\n"
    ));

    for export in ["areSocketGuardsEnabled", "disableSocketGuards"] {
        let row = format!("socket\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "socket root row was not removed from the residual: {export}"
        );
    }
}

#[test]
fn marked_ref_returning_scene2d_resource_guard_seeds_its_public_state() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_scene2d_resource_failure_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_scene2d_resource_failure_guard_state() -> *mut std::ffi::c_void {\n    let arc = flight_sdk::create_scene2d_resource_failure_guard_state();\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_scene2d_resource_failure_guard_state|surface|reachable|-\nproduce|flight_create_scene2d_resource_failure_guard_state|Box<flight_sdk::Ref<flight_sdk::Scene2DResourceFailureGuardState>>\n"
    ));

    for export in [
        "areScene2DResourceFailureGuardsEnabled",
        "createScene2DDocumentFromBytes",
        "disableScene2DResourceFailureGuards",
        "loadScene2DAudioResources",
    ] {
        let row = format!("scene2d-resources\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Scene2D resource root row was not removed from the residual: {export}"
        );
    }
}

#[test]
fn marked_ref_returning_camera_guard_seeds_its_public_state() {
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_camera_guard_state\n"));
    assert!(graph.contains(
        "function|flight_create_camera_guard_state|surface|reachable|-\nproduce|flight_create_camera_guard_state|Box<flight_sdk::Ref<flight_sdk::CameraGuardState>>\n"
    ));

    for (package, export) in [
        ("camera", "areCameraGuardsEnabled"),
        ("camera", "disableCameraGuards"),
        ("camera", "getCamera2DVisibleBounds"),
        ("camera", "setCamera3DViewMatrix4FromMatrix4"),
        ("camera-controls", "updateCamera2DFollow"),
        (
            "scene-document",
            "createFlightDocumentScene3DMaterializationFromText",
        ),
    ] {
        let row = format!("{package}\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "camera guard root row was not removed from the residual: {package}.{export}"
        );
    }
}

#[test]
fn marked_bitmap_font_guard_alias_seeds_its_shared_handle() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_bitmap_font_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_bitmap_font_guard_state() -> *mut flight_sdk::BitmapFontGuardStateRef {\n    return Box::into_raw(Box::new(flight_sdk::create_bitmap_font_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_bitmap_font_guard_state|surface|reachable|-\nproduce|flight_create_bitmap_font_guard_state|Box<flight_sdk::BitmapFontGuardStateRef>\n"
    ));

    for (package, export) in [
        ("bitmapfont", "disableBitmapFontGuards"),
        ("bitmapfont-formats", "parseBitmapFontBinary"),
        ("bitmapfont-formats", "parseBitmapFontFnt"),
        ("bitmapfont-formats", "parseBitmapFontJson"),
        ("bitmapfont-formats", "parseBitmapFontXml"),
    ] {
        let row = format!("{package}\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "BitmapFont guard root row was not removed from the residual: {package}.{export}"
        );
    }
}

#[test]
fn marked_physics3d_guard_state_seeds_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_physics_3d_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_physics_3d_guard_state() -> *mut flight_sdk::Physics3DGuardState {\n    return Box::into_raw(Box::new(flight_sdk::create_physics_3d_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_physics_3d_guard_state|surface|reachable|-\nproduce|flight_create_physics_3d_guard_state|Box<flight_sdk::Physics3DGuardState>\n"
    ));
    for export in ["arePhysics3DGuardsEnabled", "disablePhysics3DGuards"] {
        let row = format!("physics3d\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Physics3D guard root row was not removed from the residual: {export}"
        );
    }
}

#[test]
fn marked_physics2d_guard_state_seeds_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_physics2d_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_physics2d_guard_state() -> *mut flight_sdk::Physics2DGuardState {\n    return Box::into_raw(Box::new(flight_sdk::create_physics2d_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_physics2d_guard_state|surface|reachable|-\nproduce|flight_create_physics2d_guard_state|Box<flight_sdk::Physics2DGuardState>\n"
    ));
    for export in [
        "arePhysics2DGuardsEnabled",
        "disablePhysics2DGuards",
        "enablePhysics2DGuards",
    ] {
        let row = format!("physics2d\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Physics2D guard root row was not removed from the residual: {export}"
        );
    }
}

#[test]
fn marked_skeleton2d_guard_state_seeds_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_skeleton_2d_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_skeleton_2d_guard_state() -> *mut flight_sdk::skeleton2d::contract::Skeleton2DGuardState {\n    return Box::into_raw(Box::new(flight_sdk::create_skeleton_2d_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_skeleton_2d_guard_state|surface|reachable|-\nproduce|flight_create_skeleton_2d_guard_state|Box<flight_sdk::skeleton2d::contract::Skeleton2DGuardState>\n"
    ));
    for export in ["disableSkeleton2DGuards", "enableSkeleton2DGuards"] {
        let row = format!("skeleton2d\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Skeleton2D guard root row was not removed from the residual: {export}"
        );
    }
}

#[test]
fn marked_scene3d_guard_state_seeds_its_shared_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_scene3d_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_scene3d_guard_state() -> *mut flight_sdk::Scene3DGuardStateRef {\n    return Box::into_raw(Box::new(flight_sdk::create_scene3d_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_scene3d_guard_state|surface|reachable|-\nproduce|flight_create_scene3d_guard_state|Box<flight_sdk::Scene3DGuardStateRef>\n"
    ));
    for export in [
        "areScene3DGuardsEnabled",
        "disableScene3DGuards",
        "orientBillboardToCamera",
        "orientScene3DBillboardsToCamera",
    ] {
        let row = format!("scene3d\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Scene3D guard root row was not removed from the residual: {export}"
        );
    }
    assert!(
        census
            .lines()
            .any(|line| line == "scene3d\tenableScene3DGuards\tgenerated\t")
    );
}

#[test]
fn marked_skeleton3d_guard_state_seeds_its_shared_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_skeleton3d_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_skeleton3d_guard_state() -> *mut std::ffi::c_void {\n    let arc = flight_sdk::create_skeleton3d_guard_state();\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_skeleton3d_guard_state|surface|reachable|-\nproduce|flight_create_skeleton3d_guard_state|Box<flight_sdk::Ref<flight_sdk::Skeleton3DGuardState>>\n"
    ));
    for export in [
        "areSkeleton3DGuardsEnabled",
        "disableSkeleton3DGuards",
        "enableSkeleton3DGuards",
    ] {
        let row = format!("skeleton3d\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Skeleton3D guard root row was not removed from the residual: {export}"
        );
    }
    let guard_products: Vec<_> = graph
        .lines()
        .filter(|line| line.starts_with("produce|flight_create_skeleton3d_guard_state|"))
        .collect();
    assert_eq!(
        guard_products,
        [
            "produce|flight_create_skeleton3d_guard_state|Box<flight_sdk::Ref<flight_sdk::Skeleton3DGuardState>>"
        ],
        "the guard-state seam must produce only the shared Skeleton3D guard-state carrier"
    );
}

#[test]
fn marked_swf_guard_state_seeds_its_shared_alias_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_swf_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_swf_guard_state() -> *mut flight_sdk::swf::contract::SwfGuardStateRef {\n    return Box::into_raw(Box::new(flight_sdk::create_swf_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_swf_guard_state|surface|reachable|-\nproduce|flight_create_swf_guard_state|Box<flight_sdk::swf::contract::SwfGuardStateRef>\n"
    ));
    for export in ["areSwfGuardsEnabled", "disableSwfGuards", "enableSwfGuards"] {
        let row = format!("swf\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "SWF guard root row was not removed from the residual: {export}"
        );
    }
    let guard_products: Vec<_> = graph
        .lines()
        .filter(|line| line.starts_with("produce|flight_create_swf_guard_state|"))
        .collect();
    assert_eq!(
        guard_products,
        ["produce|flight_create_swf_guard_state|Box<flight_sdk::swf::contract::SwfGuardStateRef>"],
        "the guard-state seam must produce only the shared SWF guard-state carrier"
    );
}

#[test]
fn marked_texture_atlas_guard_state_seeds_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_texture_atlas_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_texture_atlas_guard_state() -> *mut flight_sdk::TextureAtlasGuardState {\n    return Box::into_raw(Box::new(flight_sdk::create_texture_atlas_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_texture_atlas_guard_state|surface|reachable|-\nproduce|flight_create_texture_atlas_guard_state|Box<flight_sdk::TextureAtlasGuardState>\n"
    ));
    for export in [
        "areTextureAtlasGuardsEnabled",
        "disableTextureAtlasGuards",
        "enableTextureAtlasGuards",
    ] {
        let row = format!("textureatlas\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "TextureAtlas guard root row was not removed from the residual: {export}"
        );
    }
    assert!(
        !graph.contains(
            "produce|flight_create_texture_atlas_guard_state|Box<flight_sdk::GridSliceOptions>\n"
        ),
        "the guard-state seam must not produce grid-construction options"
    );
}

#[test]
fn marked_contract_only_shape_state_seeds_its_shared_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_shape_bounds_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_shape_bounds_state() -> *mut std::ffi::c_void {\n    let arc = flight_sdk::shape::contract::create_shape_bounds_state();\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_shape_bounds_state|surface|reachable|-\nproduce|flight_create_shape_bounds_state|Box<flight_sdk::Ref<flight_sdk::ShapeBoundsState>>\n"
    ));
    for export in [
        "areShapeBoundsGuardsEnabled",
        "clearShapeBoundsCommands",
        "disableShapeBoundsGuards",
        "enableShapeBoundsGuards",
        "getShapeBoundsCommand",
        "getShapeBoundsCommandRegistryRevision",
        "registerDefaultShapeBoundsCommands",
        "unregisterShapeBoundsCommand",
    ] {
        let row = format!("shape\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Shape bounds-state root row was not removed from the residual: {export}"
        );
    }
    // Registration is reachable only through the record constructor: an optional command lookup
    // returns what an earlier registration supplied, so it never seeds ShapeBoundsCommand.
    assert!(
        !graph.contains("produce|flight_get_shape_bounds_command|"),
        "an optional command return must not seed ShapeBoundsCommand input ownership"
    );
    assert!(graph.contains(
        "produce|flight_create_shape_bounds_command|Box<flight_sdk::ShapeBoundsCommand>\n"
    ));
    assert!(
        census
            .lines()
            .any(|line| line == "shape\tregisterShapeBoundsCommand\tgenerated\t"),
        "the ShapeBoundsCommand constructor must make registration reachable"
    );
}

#[test]
fn marked_bitmap_text_guard_state_seeds_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_bitmap_text_guard_state\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_bitmap_text_guard_state() -> *mut flight_sdk::BitmapTextGuardState {\n    return Box::into_raw(Box::new(flight_sdk::create_bitmap_text_guard_state()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_bitmap_text_guard_state|surface|reachable|-\nproduce|flight_create_bitmap_text_guard_state|Box<flight_sdk::BitmapTextGuardState>\n"
    ));
    for export in [
        "disableBitmapTextGuards",
        "enableBitmapTextGuards",
        "refreshBitmapTextGlyphLayout",
        "updateBitmapText",
    ] {
        let row = format!("bitmaptext\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "BitmapText guard root row was not removed from the residual: {export}"
        );
    }
    assert!(
        !graph.contains(
            "produce|flight_create_bitmap_text_guard_state|Box<flight_sdk::Ref<flight_sdk::GlyphSource>>\n"
        ),
        "the guard-state seam must not produce a GlyphSource"
    );
}

#[test]
fn marked_text_shaper_pool_seeds_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_shaped_run_pool\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_shaped_run_pool() -> *mut flight_sdk::ShapedRunPool {\n    return Box::into_raw(Box::new(flight_sdk::textshaper::contract::create_shaped_run_pool()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_shaped_run_pool|surface|reachable|-\nproduce|flight_create_shaped_run_pool|Box<flight_sdk::ShapedRunPool>\n"
    ));
    for export in [
        "acquireShapedRun",
        "disableTextShaperGuards",
        "enableTextShaperGuards",
        "releaseShapedRun",
    ] {
        let row = format!("textshaper\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "TextShaper pool root row was not removed from the residual: {export}"
        );
    }
    // The pool seam owns no TextItem arrays: itemization fills the caller's own tagged TextItem
    // list, which the pool constructor never produces or mentions.
    assert!(
        census
            .lines()
            .any(|line| line == "textshaper\titemizeText\tgenerated\t"),
        "itemizeText reaches C through its own tagged TextItem list"
    );
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_itemize_text(out: *mut FfiVecHandle<flight_sdk::TextItem>,"
    ));
    let pool = wrappers
        .split("pub unsafe extern \"C\" fn flight_create_shaped_run_pool(")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .expect("the shaped-run pool constructor is generated");
    assert!(
        !pool.contains("TextItem"),
        "the shaped-run pool seam must not claim ownership of TextItem arrays"
    );
}

#[test]
fn marked_spritesheet_player_pool_seeds_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_spritesheet_player_pool\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_spritesheet_player_pool() -> *mut flight_sdk::SpritesheetPlayerPool {\n    return Box::into_raw(Box::new(flight_sdk::create_spritesheet_player_pool()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_spritesheet_player_pool|surface|reachable|-\nproduce|flight_create_spritesheet_player_pool|Box<flight_sdk::SpritesheetPlayerPool>\n"
    ));
    for export in ["acquireSpritesheetPlayer", "releaseSpritesheetPlayer"] {
        let row = format!("spritesheet\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Spritesheet player-pool root row was not removed from the residual: {export}"
        );
    }
    assert!(
        !graph.contains(
            "produce|flight_create_spritesheet_player_pool|Box<flight_sdk::GridSliceOptions>\n"
        ),
        "the player-pool seam must not produce grid-construction options"
    );
}

#[test]
fn marked_status_bar_style_stacks_seeds_only_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_status_bar_style_stacks\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_status_bar_style_stacks() -> *mut flight_sdk::StatusBarStyleStacks {\n    return Box::into_raw(Box::new(flight_sdk::create_status_bar_style_stacks()));\n}"
    ));
    assert!(graph.contains(
        "function|flight_create_status_bar_style_stacks|surface|reachable|-\nproduce|flight_create_status_bar_style_stacks|Box<flight_sdk::StatusBarStyleStacks>\n"
    ));
    assert!(
        census
            .lines()
            .any(|line| line == "statusbar\tclearStatusBarStyleStack\tgenerated\t"),
        "the status-bar style-stack root row was not removed from the residual"
    );
    // The stack seam produces only the stacks; the style entry is caller data (every field
    // optional, a TypeScript literal) made by its own default constructor, and push hands back the
    // integer handle has and pop take.
    assert!(!graph.contains(
        "produce|flight_create_status_bar_style_stacks|Box<flight_sdk::StatusBarStyleEntry>"
    ));
    assert!(graph.contains(
        "produce|flight_create_status_bar_style_entry|Box<flight_sdk::StatusBarStyleEntry>\n"
    ));
    for export in [
        "hasStatusBarStyleEntry",
        "popStatusBarStyleEntry",
        "pushStatusBarStyleEntry",
    ] {
        let row = format!("statusbar\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "the style-entry constructor did not unlock the stack operation: {export}"
        );
    }
}

#[test]
fn marked_collision_shape_producers_unlock_3d_queries_without_the_mixed_union() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    for (name, carrier) in [
        ("flight_create_collision_convex3d", "CollisionConvex3D"),
        (
            "flight_create_collision_shape3d_from_aabb",
            "CollisionShape3D",
        ),
        (
            "flight_create_collision_shape3d_from_box",
            "CollisionShape3D",
        ),
        (
            "flight_create_collision_shape3d_from_capsule",
            "CollisionShape3D",
        ),
        (
            "flight_create_collision_shape3d_from_cone",
            "CollisionShape3D",
        ),
        (
            "flight_create_collision_shape3d_from_convex",
            "CollisionShape3D",
        ),
        (
            "flight_create_collision_shape3d_from_cylinder",
            "CollisionShape3D",
        ),
        (
            "flight_create_collision_shape3d_from_sphere",
            "CollisionShape3D",
        ),
    ] {
        assert!(
            stats.contains(&format!("  state seam: {name}\n")),
            "missing explicit collision producer: {name}"
        );
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "unreachable explicit collision producer: {name}"
        );
        assert!(
            graph.contains(&format!("produce|{name}|Box<flight_sdk::{carrier}>\n")),
            "missing collision producer edge: {name}"
        );
    }
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_collision_convex3d() -> *mut flight_sdk::CollisionConvex3D {\n    return Box::into_raw(Box::new(flight_sdk::create_collision_convex3d()));\n}"
    ));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_collision_shape3d_from_sphere(shape: *const flight_sdk::CollisionSphere3D) -> *mut flight_sdk::CollisionShape3D {\n    if shape.is_null() { return std::ptr::null_mut(); }\n    return Box::into_raw(Box::new(flight_sdk::create_collision_shape3d_from_sphere(unsafe { &*shape })));\n}"
    ));

    for export in [
        "collideCollisionHeightfield3D",
        "collideCollisionTriangleMesh3D",
        "collideContactManifold3D",
        "explainCollisionTest3D",
        "getCollisionShapeContainsPoint3D",
        "getCollisionShapeValidationStatus3D",
        "queryCollisionAabbFace3D",
        "queryCollisionBoxFace3D",
        "queryCollisionCapsuleFace3D",
        "queryCollisionConvexFace3D",
        "raycastCollisionShape3D",
        "supportCollisionConvex3D",
        "sweepCollisionHeightfield3D",
        "sweepCollisionShape3D",
        "sweepCollisionTriangleMesh3D",
        "testCollision3D",
        "testCollisionSupport3D",
        "testCollisionSupportOverlap3D",
        "writeCollisionDistance3D",
    ] {
        let row = format!("collision\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Collision3D root row was not removed from the residual: {export}"
        );
    }
    for (module, export) in [
        ("physics3d", "queryPhysics3DShapeCast"),
        ("physics3d-abi", "queryPhysics3DAbiShapeCast"),
    ] {
        let row = format!("{module}\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "cross-crate CollisionShape3D root row was not removed: {module}/{export}"
        );
    }
    for (module, export) in [
        ("collision", "cloneCollisionColliderShape3D"),
        ("physics3d", "createPhysics3DCollider"),
    ] {
        // The collider union's built-in arm has its own variant constructor, so the clone and the
        // collider are produced from a C-built union rather than claimed by the built-in producers.
        let row = format!("{module}\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "the built-in collider union arm must generate {module}/{export}"
        );
    }
}

#[test]
fn marked_tiled_authoring_producers_unlock_map_and_tileset_accessors() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    for (name, carrier) in [
        ("flight_create_tiled_map", "TiledMap"),
        ("flight_create_tiled_tileset", "TiledTileset"),
    ] {
        assert!(
            stats.contains(&format!("  state seam: {name}\n")),
            "missing explicit Tiled producer: {name}"
        );
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "unreachable explicit Tiled producer: {name}"
        );
        assert!(
            graph.contains(&format!("produce|{name}|Box<flight_sdk::{carrier}>\n")),
            "missing Tiled producer edge: {name}"
        );
    }
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_tiled_map() -> *mut flight_sdk::TiledMap {\n    return Box::into_raw(Box::new(flight_sdk::create_tiled_map()));\n}"
    ));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_tiled_tileset() -> *mut flight_sdk::TiledTileset {\n    return Box::into_raw(Box::new(flight_sdk::create_tiled_tileset()));\n}"
    ));

    for export in [
        "formatTiledTileset",
        "formatTiledTilesetJson",
        "formatTiledTmj",
        "formatTiledTmx",
        "getTiledMapHeight",
        "getTiledMapInfinite",
        "getTiledMapOptionalBackgroundColor",
        "getTiledMapOptionalHexSideLength",
        "getTiledMapOptionalStaggerAxis",
        "getTiledMapOptionalStaggerIndex",
        "getTiledMapOptionalTiledVersion",
        "getTiledMapOrientation",
        "getTiledMapRenderOrder",
        "getTiledMapTileHeight",
        "getTiledMapTileWidth",
        "getTiledMapVersion",
        "getTiledMapWidth",
        "getTiledTilesetColumns",
        "getTiledTilesetImageHeight",
        "getTiledTilesetImageWidth",
        "getTiledTilesetMargin",
        "getTiledTilesetName",
        "getTiledTilesetObjectAlignment",
        "getTiledTilesetOptionalImage",
        "getTiledTilesetRefFirstGid",
        "getTiledTilesetRefForGid",
        "getTiledTilesetRefOptionalSource",
        "getTiledTilesetRefOptionalTileset",
        "getTiledTilesetSpacing",
        "getTiledTilesetTileCount",
        "getTiledTilesetTileHeight",
        "getTiledTilesetTileOffsetX",
        "getTiledTilesetTileOffsetY",
        "getTiledTilesetTileWidth",
    ] {
        let row = format!("tilemap-formats\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "Tiled root row was not removed from the residual: {export}"
        );
    }
    // The format registry chain closes only through the registries' own marked state seams; the
    // authoring producers never produce a registry.
    for name in [
        "flight_create_default_tilemap_registry",
        "flight_create_default_tileset_registry",
    ] {
        assert!(
            stats.contains(&format!("  state seam: {name}\n")),
            "missing marked registry seam: {name}"
        );
    }
    for (name, _) in [
        ("flight_create_tiled_map", "TiledMap"),
        ("flight_create_tiled_tileset", "TiledTileset"),
    ] {
        assert!(
            !graph.contains(&format!("produce|{name}|Box<flight_sdk::KindMap<")),
            "authoring producers must not claim the format registry chain: {name}"
        );
    }
    assert!(graph.contains(
        "produce|flight_create_default_tilemap_registry|Box<flight_sdk::KindMap<flight_sdk::TilemapFormatEntry>>\n"
    ));
    for export in [
        "detectTilemapFormat",
        "getTilemapFormatKinds",
        "getTilesetFormatKinds",
        "parseTilemap",
        "parseTileset",
    ] {
        let row = format!("tilemap-formats\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "the registry seam must close the format registry chain: {export}"
        );
    }
}

#[test]
fn marked_text_bounds_spec_seeds_only_its_owned_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_text_bounds_spec\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_text_bounds_spec(auto_size: u32, height: f32, width: f32) -> *mut flight_sdk::TextBoundsSpec {"
    ));
    assert!(wrappers.contains(
        "flight_sdk::textlayout::contract::create_text_bounds_spec(auto_size_enum, height, width)"
    ));
    assert!(header.contains(
        "/* Caller owns the return value; call flight_free_text_bounds_spec when done. */\nvoid * flight_create_text_bounds_spec(uint32_t arg0, float arg1, float arg2);"
    ));
    assert!(graph.contains(
        "function|flight_create_text_bounds_spec|surface|reachable|-\nproduce|flight_create_text_bounds_spec|Box<flight_sdk::TextBoundsSpec>\n"
    ));

    for name in [
        "flight_clear_text_bounds_spec_word_wrap",
        "flight_compute_text_bounds_height",
        "flight_compute_text_bounds_offset_x",
        "flight_compute_text_bounds_rectangle",
        "flight_compute_text_bounds_width",
        "flight_get_text_bounds_spec_height",
        "flight_get_text_bounds_spec_width",
        "flight_get_text_bounds_spec_word_wrap",
        "flight_has_text_bounds_spec_word_wrap",
        "flight_set_text_bounds_spec_height",
        "flight_set_text_bounds_spec_width",
        "flight_set_text_bounds_spec_word_wrap",
    ] {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "TextBoundsSpec surface remains unreachable: {name}"
        );
    }
    for export in [
        "computeTextBoundsHeight",
        "computeTextBoundsOffsetX",
        "computeTextBoundsRectangle",
        "computeTextBoundsWidth",
    ] {
        let row = format!("textlayout\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "TextBoundsSpec root row was not removed from the residual: {export}"
        );
    }
    // The retained callback constructor independently seeds TextMeasureFunction, which a real
    // RichText consumes to produce TextLayoutParams. Those producers, rather than this bounds
    // seam, make the layout computation and truncation query reachable.
    assert!(graph.contains(
        "function|flight_create_text_measure_function|surface|reachable|-\nproduce|flight_create_text_measure_function|Box<flight_sdk::TextMeasureFunction>\n"
    ));
    assert!(graph.contains(
        "function|flight_build_rich_text_layout_params|surface|reachable|-\nconsume|flight_build_rich_text_layout_params|Box<FlightNode>\nconsume|flight_build_rich_text_layout_params|Box<flight_sdk::TextMeasureFunction>\nproduce|flight_build_rich_text_layout_params|Box<flight_sdk::TextLayoutParams>\n"
    ));
    for export in ["computeTextLayout", "isTextLayoutTruncated"] {
        let row = format!("textlayout\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "text-measure producer did not claim its layout root: {export}"
        );
    }
    let row = "textlayout\tgetRichTextSelectionRectangles\tgenerated\t";
    assert!(
        census.lines().any(|line| line == row),
        "the declared selection-rectangle list carrier must claim its own root"
    );
}

#[test]
fn marked_gui_controller_options_seed_exactly_their_controller_families() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    for seam in [
        "flight_create_combo_box_controller_options",
        "flight_create_list_controller_options",
        "flight_create_radio_group_controller_options",
        "flight_create_tab_bar_controller_options",
        "flight_create_text_input_controller_options",
        "flight_create_tree_view_controller_options",
    ] {
        assert!(
            stats.contains(&format!("  state seam: {seam}\n")),
            "missing GUI options state seam: {seam}"
        );
        assert!(
            graph.contains(&format!("function|{seam}|surface|reachable|-\n")),
            "GUI options producer remains unreachable: {seam}"
        );
    }
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_combo_box_controller_options(button: *mut flight_sdk::ButtonController, list: *mut flight_sdk::ListController) -> *mut flight_sdk::ComboBoxControllerOptions {"
    ));
    assert!(header.contains(
        "void * flight_create_combo_box_controller_options(void * arg0 /* ownership transferred; do not use or free after call */, void * arg1 /* ownership transferred; do not use or free after call */);"
    ));
    assert!(graph.contains(
        "consume|flight_create_combo_box_controller_options|Box<flight_sdk::ButtonController>\nconsume|flight_create_combo_box_controller_options|Box<flight_sdk::ListController>\nproduce|flight_create_combo_box_controller_options|Box<flight_sdk::ComboBoxControllerOptions>\n"
    ));

    for name in [
        "flight_blur_text_input_controller",
        "flight_clear_combo_box_controller_options_open",
        "flight_clear_list_controller_options_selectable",
        "flight_clear_list_controller_options_selected_index",
        "flight_clear_radio_group_controller_options_selected_index",
        "flight_clear_tab_bar_controller_options_selected_index",
        "flight_create_combo_box_controller",
        "flight_create_combo_box_controller_options",
        "flight_create_list_controller",
        "flight_create_list_controller_options",
        "flight_create_radio_group_controller",
        "flight_create_radio_group_controller_options",
        "flight_create_tab_bar_controller",
        "flight_create_tab_bar_controller_options",
        "flight_create_text_input_controller",
        "flight_create_text_input_controller_options",
        "flight_create_tree_view_controller",
        "flight_create_tree_view_controller_options",
        "flight_dispatch_text_input_controller_key_down",
        "flight_dispatch_text_input_controller_text",
        "flight_dispose_combo_box_controller",
        "flight_dispose_list_controller",
        "flight_dispose_radio_group_controller",
        "flight_dispose_tab_bar_controller",
        "flight_dispose_text_input_controller",
        "flight_dispose_tree_view_controller",
        "flight_focus_text_input_controller",
        "flight_get_combo_box_controller_options_open",
        "flight_get_combo_box_controller_signals",
        "flight_get_list_controller_options_selectable",
        "flight_get_list_controller_options_selected_index",
        "flight_get_list_controller_selected_index",
        "flight_get_list_controller_signals",
        "flight_get_radio_group_controller_options_selected_index",
        "flight_get_radio_group_controller_selected_index",
        "flight_get_radio_group_controller_signals",
        "flight_get_tab_bar_controller_options_selected_index",
        "flight_get_tab_bar_controller_selected_index",
        "flight_get_tab_bar_controller_signals",
        "flight_get_text_input_controller_signals",
        "flight_get_tree_view_controller_selected_item",
        "flight_get_tree_view_controller_signals",
        "flight_has_combo_box_controller_options_open",
        "flight_has_list_controller_options_selectable",
        "flight_has_list_controller_options_selected_index",
        "flight_has_radio_group_controller_options_selected_index",
        "flight_has_tab_bar_controller_options_selected_index",
        "flight_is_combo_box_controller_open",
        "flight_set_combo_box_controller_open",
        "flight_set_combo_box_controller_options_open",
        "flight_set_list_controller_options_selectable",
        "flight_set_list_controller_options_selected_index",
        "flight_set_list_controller_selected_index",
        "flight_set_list_controller_visible",
        "flight_set_radio_group_controller_options_selected_index",
        "flight_set_radio_group_controller_selected_index",
        "flight_set_tab_bar_controller_options_selected_index",
        "flight_set_tab_bar_controller_selected_index",
        "flight_set_tree_view_controller_selected_item",
    ] {
        assert!(
            graph.contains(&format!("function|{name}|surface|reachable|-\n")),
            "GUI controller surface remains unreachable: {name}"
        );
    }

    for export in [
        "blurTextInputController",
        "createComboBoxController",
        "createListController",
        "createRadioGroupController",
        "createTabBarController",
        "createTextInputController",
        "createTreeViewController",
        "dispatchTextInputControllerKeyDown",
        "dispatchTextInputControllerText",
        "disposeComboBoxController",
        "disposeListController",
        "disposeRadioGroupController",
        "disposeTabBarController",
        "disposeTextInputController",
        "disposeTreeViewController",
        "focusTextInputController",
        "getComboBoxControllerSignals",
        "getListControllerSelectedIndex",
        "getListControllerSignals",
        "getRadioGroupControllerSelectedIndex",
        "getRadioGroupControllerSignals",
        "getTabBarControllerSelectedIndex",
        "getTabBarControllerSignals",
        "getTextInputControllerSignals",
        "getTreeViewControllerSelectedItem",
        "getTreeViewControllerSignals",
        "isComboBoxControllerOpen",
        "setComboBoxControllerOpen",
        "setListControllerSelectedIndex",
        "setListControllerVisible",
        "setRadioGroupControllerSelectedIndex",
        "setTabBarControllerSelectedIndex",
        "setTreeViewControllerSelectedItem",
    ] {
        let row = format!("gui\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "GUI root row was not removed from the residual: {export}"
        );
    }

    // Signal lowering independently seeds the exact entry and close-result carriers that the
    // dialog roots consume. Its C proof enqueues and closes a dialog with these handles, so both
    // roots are reachable without any GUI controller-options seam.
    assert!(graph.contains(
        "function|flight_create_gui_dialog_close_result|support|reachable|-\nproduce|flight_create_gui_dialog_close_result|Box<flight_sdk::Ref<flight_sdk::GuiDialogCloseResult>>\n"
    ));
    assert!(graph.contains(
        "consume|flight_close_gui_dialog|Box<flight_sdk::Ref<flight_sdk::GuiDialogCloseResult>>\n"
    ));
    assert!(graph.contains(
        "function|flight_create_gui_dialog_entry|support|reachable|-\nconsume|flight_create_gui_dialog_entry|Box<FlightNode>\nproduce|flight_create_gui_dialog_entry|Box<flight_sdk::Ref<flight_sdk::GuiDialogEntry>>\n"
    ));
    assert!(graph.contains(
        "consume|flight_enqueue_gui_dialog|Box<flight_sdk::Ref<flight_sdk::GuiDialogEntry>>\n"
    ));
    for export in ["closeGuiDialog", "enqueueGuiDialog"] {
        let row = format!("gui\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "signal producer did not claim its dialog root: {export}"
        );
    }
    // Signal lowering also supplies a nullable-child TreeView item root. The item producer and
    // controller-options seam jointly close the controller operations that take both carriers;
    // the strict-C proof builds a two-level tree and exercises all three operations.
    assert!(graph.contains(
        "function|flight_create_tree_view_controller_item|support|reachable|-\nconsume|flight_create_tree_view_controller_item|Box<FlightNode>\noptional|flight_create_tree_view_controller_item|Box<flight_sdk::Ref<flight_sdk::TreeViewControllerItem>>\nproduce|flight_create_tree_view_controller_item|Box<flight_sdk::Ref<flight_sdk::TreeViewControllerItem>>\n"
    ));
    for export in [
        "isTreeViewControllerItemExpanded",
        "setTreeViewControllerItemExpanded",
        "toggleTreeViewControllerItem",
    ] {
        let row = format!("gui\t{export}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == row),
            "tree item producer did not join the controller-options seam: {export}"
        );
    }
}

#[test]
fn marked_shared_render_cache_promotes_only_the_owned_cache_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_shared_render_cache\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_shared_render_cache(cache: *mut flight_sdk::RenderCache) -> *mut std::ffi::c_void {\n    let ffi_owned_cache = if cache.is_null() { None } else { Some(*unsafe { Box::from_raw(cache) }) };\n    let Some(ffi_owned_cache) = ffi_owned_cache else { return std::ptr::null_mut(); };\n    let arc = flight_sdk::create_shared_render_cache(ffi_owned_cache);\n    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;\n}"
    ));
    assert!(header.contains(
        "/* Caller owns the return value; call flight_free_render_cache_ref when done. */\nvoid * flight_create_shared_render_cache(void * arg0 /* ownership transferred; do not use or free after call */);"
    ));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_use_wgpu_render_cache(state: *mut flight_sdk::WgpuRenderState, source: *const FlightNode, cache: *const std::ffi::c_void) -> *mut std::ffi::c_void {"
    ));
    assert!(wrappers.contains(
        "let arc = flight_sdk::use_render_cache::<flight_sdk::WgpuRenderState>(unsafe { &mut *state }, &node_source, unsafe { (*(cache as *const flight_sdk::Ref<flight_sdk::RenderCache>)).clone() });"
    ));
    assert!(header.contains(
        "/* Caller owns the return value; call flight_free_wgpu_render_state_render_proxy_adapter_ref when done. */\nvoid * flight_use_wgpu_render_cache(void * arg0, const FlightNode * arg1, void * arg2 /* cloned; caller retains its handle */);"
    ));
    assert!(
        header
            .contains("void flight_free_wgpu_render_state_render_proxy_adapter_ref(void * arg0);")
    );
    assert!(graph.contains(
        "function|flight_create_shared_render_cache|surface|reachable|-\nconsume|flight_create_shared_render_cache|Box<flight_sdk::RenderCache>\nproduce|flight_create_shared_render_cache|Box<flight_sdk::Ref<flight_sdk::RenderCache>>\n"
    ));
    let refresh_classification = if cfg!(any(
        feature = "host-headless",
        feature = "host-sdl",
        feature = "host-winit"
    )) {
        "function|flight_refresh_wgpu_render_cache|surface|reachable|-\n"
    } else {
        "function|flight_refresh_wgpu_render_cache|surface|policy-exempt|provisional_wgpu_host\n"
    };
    assert!(graph.contains(refresh_classification));
    assert!(graph.contains(
        "consume|flight_refresh_wgpu_render_cache|Box<flight_sdk::Ref<flight_sdk::RenderCache>>\n"
    ));
    assert!(graph.contains(
        "consume|flight_use_wgpu_render_cache|Box<flight_sdk::Ref<flight_sdk::RenderCache>>\nconsume|flight_use_wgpu_render_cache|Box<flight_sdk::WgpuRenderState>\nproduce|flight_use_wgpu_render_cache|Box<flight_sdk::Ref<flight_sdk::RenderProxyAdapter<flight_sdk::WgpuRenderState>>>\n"
    ));
    assert!(graph.contains(
        "consume|flight_free_wgpu_render_state_render_proxy_adapter_ref|Box<flight_sdk::Ref<flight_sdk::RenderProxyAdapter<flight_sdk::WgpuRenderState>>>\n"
    ));
    assert!(
        census
            .lines()
            .any(|line| line == "scene2d-wgpu\trefreshWgpuRenderCache\tgenerated\t")
    );
    assert!(
        census
            .lines()
            .any(|line| line == "render\tuseRenderCache\tgenerated\t")
    );
}
