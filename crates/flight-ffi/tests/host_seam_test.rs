use std::collections::BTreeSet;
use std::path::Path;

#[allow(dead_code)]
#[path = "../host_seam.rs"]
pub(super) mod host_seam;

const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const STATS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_stats.txt"));

mod check_host_scan_membership {
    use super::*;

    #[test]
    fn accepts_exactly_the_public_functions_of_the_headless_crate() {
        let feature = headless_feature();
        let exports = headless_exports();
        assert_eq!(exports.len(), feature.lowerings.len());
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_audio_codecs_crate() {
        let feature = host_feature("host-audio-codecs");
        let mut exports = crate_exports("flight-host-audio-codecs");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("encode_audio_with_audio_codecs_host".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"encode_audio_with_audio_codecs_host\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_media_foundation_crate() {
        let feature = host_feature("host-media-foundation");
        let mut exports = crate_exports("flight-host-media-foundation-codecs");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("set_media_foundation_low_latency".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"set_media_foundation_low_latency\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_audiotoolbox_crate() {
        let feature = host_feature("host-audiotoolbox");
        let mut exports = crate_exports("flight-host-audiotoolbox-codecs");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("set_audiotoolbox_low_latency".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"set_audiotoolbox_low_latency\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_gstreamer_crate() {
        let feature = host_feature("host-gstreamer");
        let mut exports = crate_exports("flight-host-gstreamer-codecs");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("set_gstreamer_pipeline".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"set_gstreamer_pipeline\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_mediacodec_crate() {
        let feature = host_feature("host-mediacodec");
        let mut exports = crate_exports("flight-host-mediacodec-codecs");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("set_mediacodec_low_latency".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"set_mediacodec_low_latency\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_videotoolbox_crate() {
        let feature = host_feature("host-videotoolbox");
        let mut exports = crate_exports("flight-host-videotoolbox-codecs");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("set_videotoolbox_low_latency".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"set_videotoolbox_low_latency\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_openal_crate() {
        let feature = host_feature("host-openal");
        let mut exports = crate_exports("flight-media-openal");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("set_openal_listener_gain".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"set_openal_listener_gain\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_canvas_crate() {
        let feature = host_feature("host-canvas");
        let mut exports = crate_exports("flight-host-canvas");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.remove("read_native_canvas_surface_pixels");
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("missing [\"read_native_canvas_surface_pixels\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_image_codecs_crate() {
        let feature = host_feature("host-image-codecs");
        let mut exports = crate_exports("flight-host-image-codecs");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.remove("decode_image_with_image_codecs_host");
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("missing [\"decode_image_with_image_codecs_host\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_wgpu_image_crate() {
        let feature = host_feature("host-image-wgpu");
        let mut exports = crate_exports("flight-host-image-wgpu");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.remove("get_wgpu_image_host_provider");
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("missing [\"get_wgpu_image_host_provider\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_gl_canvas_crate() {
        let feature = host_feature("host-canvas-gl");
        let mut exports = crate_exports("flight-host-canvas-gl");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("get_gl_canvas_image_host_provider".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"get_gl_canvas_image_host_provider\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_wgpu_canvas_crate() {
        let feature = host_feature("host-canvas-wgpu");
        let mut exports = crate_exports("flight-host-canvas-wgpu");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.remove("is_wgpu_canvas_image_host_destroyed");
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("missing [\"is_wgpu_canvas_image_host_destroyed\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_wgpu_video_crate() {
        let feature = host_feature("host-video-wgpu");
        let mut exports = crate_exports("flight-host-video-wgpu");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.remove("get_wgpu_video_host_provider");
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("missing [\"get_wgpu_video_host_provider\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_gl_video_crate() {
        let feature = host_feature("host-video-gl");
        let mut exports = crate_exports("flight-host-video-gl");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.remove("get_gl_video_host_provider");
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("missing [\"get_gl_video_host_provider\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_text_crate() {
        let feature = host_feature("host-text");
        let mut exports = crate_exports("flight-host-text");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.remove("shape_text_with_text_host");
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("missing [\"shape_text_with_text_host\"]"),
            "{error}"
        );
    }

    #[test]
    fn accepts_exactly_the_public_functions_of_the_net_crate() {
        let feature = host_feature("host-net");
        let mut exports = crate_exports("flight-host-net");
        assert_eq!(
            host_seam::check_host_scan_membership(feature, &exports),
            Ok(())
        );
        exports.insert("send_net_host_request".to_string());
        let error = host_seam::check_host_scan_membership(feature, &exports).unwrap_err();
        assert!(
            error.contains("unaccounted [\"send_net_host_request\"]"),
            "{error}"
        );
    }

    #[test]
    fn rejects_an_unlowered_export_and_a_lowering_no_export_backs() {
        let feature = headless_feature();
        let mut gained = headless_exports();
        gained.insert("resize_headless_host_surface".to_string());
        let error = host_seam::check_host_scan_membership(feature, &gained).unwrap_err();
        assert!(
            error.contains("unlowered [\"resize_headless_host_surface\"]"),
            "{error}"
        );
        let mut lost = headless_exports();
        lost.remove("create_headless_host_render_target");
        let error = host_seam::check_host_scan_membership(feature, &lost).unwrap_err();
        assert!(
            error.contains("unbacked [\"create_headless_host_render_target\"]"),
            "{error}"
        );
    }
}

mod generate_host_sections {
    // The build scans every enabled host feature's crate and refuses to generate when its public
    // functions and the feature's lowerings differ.
    #[test]
    fn refuses_to_build_a_feature_whose_crate_drifted_from_its_lowerings() {
        let build = include_str!("../build.rs");
        let body = build
            .split_once("fn generate_host_sections(")
            .unwrap()
            .1
            .split_once("\n}\n")
            .unwrap()
            .0;
        let scan = body
            .find("host_seam::collect_host_exports(&sources)")
            .unwrap();
        let check = body
            .find("host_seam::check_host_scan_membership(feature, &exports)")
            .unwrap();
        let refuse = body.find("panic!(\"{error}\")").unwrap();
        let section = body
            .find("host_seam::generate_host_section(feature)")
            .unwrap();
        assert!(scan < check && check < refuse && refuse < section, "{body}");
    }
}

mod collect_host_exports {
    use super::*;

    #[test]
    fn reads_module_level_public_functions_only() {
        let exports = host_seam::collect_host_exports(&[
            "pub fn exported() {}\npub(crate) fn crate_only() {}\nfn private() {}\nmod nested { pub fn inner() {} }\n"
                .to_string(),
        ]);
        assert_eq!(exports, BTreeSet::from(["exported".to_string()]));
    }
}

mod generate_host_section {
    use super::*;

    #[test]
    fn tags_every_wrapper_with_the_section_and_emits_every_lowering() {
        let feature = headless_feature();
        let section = host_seam::generate_host_section(feature);
        let tag = format!("#[doc = \"flight-ffi section|{}\"]", feature.guard);
        let wrappers = section
            .output
            .matches("pub unsafe extern \"C\" fn ")
            .count();
        assert_eq!(section.output.matches(&tag).count(), wrappers);
        for (_, name) in feature.lowerings {
            assert!(section.surface.contains(&name.to_string()), "{name}");
            assert_eq!(
                section
                    .output
                    .matches(&format!("pub unsafe extern \"C\" fn {name}("))
                    .count(),
                1,
                "{name}"
            );
        }
        assert!(
            section
                .surface
                .iter()
                .all(|name| !name.starts_with("flight_free_"))
        );
        assert_eq!(section.report.len(), feature.lowerings.len());

        let gl = host_seam::generate_host_section(host_feature("gl"));
        for name in [
            "flight_create_caller_gl_context",
            "flight_destroy_caller_gl_context",
            "flight_create_gl_render_state",
        ] {
            assert!(gl.surface.iter().any(|surface| surface == name), "{name}");
        }
        assert!(!gl.surface.iter().any(|name| name.contains("_sdl_")));
        let create_caller = gl
            .output
            .split_once("pub unsafe extern \"C\" fn flight_create_caller_gl_context(")
            .and_then(|(_, rest)| rest.split_once("\n}\n"))
            .map(|(body, _)| body)
            .unwrap();
        assert!(create_caller.contains("Box::new(FfiCallerGlContextOwner"));
        assert!(create_caller.contains("ffi_tag_direct_handle("));
        assert!(!create_caller.contains("ffi_mint_registry_token("));
        assert!(!create_caller.contains("registry.hosts.insert("));
        assert!(gl.output.contains("struct FfiCallerGlObjectOwner"));
        let lend_caller_object = gl
            .output
            .split_once("fn ffi_lend_sdl_gl_object<")
            .and_then(|(_, rest)| rest.split_once("let Some(token) = ffi_mint_registry_token(tag)"))
            .map(|(body, _)| body)
            .unwrap();
        assert!(lend_caller_object.contains("Box::new(FfiCallerGlObjectOwner"));
        assert!(
            lend_caller_object
                .contains("ffi_tag_direct_handle(pointer, FFI_CALLER_GL_OBJECT_TOKEN_TAG)")
        );
        assert!(!lend_caller_object.contains("registry.objects.insert("));
        assert!(gl.output.contains("owner.callback_active.get()"));
        assert!(gl.output.contains("owner.scoped_pass.try_borrow"));

        let caller_wgpu = host_seam::generate_host_section(host_feature("caller-wgpu"));
        for name in [
            "flight_create_caller_wgpu_context",
            "flight_destroy_caller_wgpu_context",
            "flight_poll_caller_wgpu_context",
            "flight_rebind_caller_wgpu_surface",
            "flight_suspend_caller_wgpu_surface",
            "flight_get_caller_wgpu_capability",
            "flight_get_caller_wgpu_device",
            "flight_get_caller_wgpu_surface",
            "flight_get_caller_wgpu_surface_resize_capability",
        ] {
            assert!(
                caller_wgpu.surface.iter().any(|surface| surface == name),
                "{name}"
            );
        }
        assert!(
            caller_wgpu
                .output
                .contains("wgpu::SurfaceTargetUnsafe::RawHandle")
        );
        assert!(caller_wgpu.output.contains("poll_wgpu_window_host"));
        assert!(!caller_wgpu.output.contains("request_adapter("));
        assert!(!caller_wgpu.output.contains("create_surface_unsafe("));
        assert!(caller_wgpu.output.contains("ffi_tag_direct_handle(pointer"));
        assert!(!caller_wgpu.output.contains("thread_local!"));
        assert!(!caller_wgpu.output.contains("std::thread::spawn"));
        assert!(!caller_wgpu.output.contains("impl FfiCallerWgpu"));

        let native_loop = host_seam::generate_host_section(host_feature("native-loop"));
        for name in [
            "flight_pump_native_event_loop",
            "flight_request_native_event_loop_exit",
            "flight_request_native_window_exit",
            "flight_destroy_native_window",
            "flight_destroy_native_event_loop",
            "flight_get_native_window_input_source",
            "flight_get_native_window_gl_capability",
            "flight_get_native_window_surface",
        ] {
            assert!(
                native_loop.surface.iter().any(|surface| surface == name),
                "{name}"
            );
        }
        assert!(
            native_loop
                .output
                .contains("native_loop::pump_native_event_loop")
        );
        assert!(
            native_loop
                .output
                .contains("native_loop::destroy_native_event_loop")
        );
        assert!(
            native_loop
                .output
                .contains("Box::new(FfiNativeEventLoopOwner")
        );
        assert!(native_loop.output.contains("Box::new(FfiNativeWindowOwner"));
        assert!(native_loop.output.contains("ffi_tag_direct_handle("));
        assert!(!native_loop.output.contains("thread_local!"));
        assert!(!native_loop.output.contains("std::thread::spawn"));
        assert!(!native_loop.output.contains("static FFI_NATIVE"));
        assert!(!native_loop.output.contains("impl FfiNativeEventLoopOwner"));
        assert!(!native_loop.output.contains("impl FfiNativeWindowOwner"));

        let sdl = host_seam::generate_host_section(host_feature("host-sdl"));
        for name in [
            "flight_create_sdl_host",
            "flight_create_sdl_native_gl_window",
            "flight_create_sdl_native_window_from_options",
            "flight_set_sdl_host_options_render_backend",
            "flight_get_sdl_host_gamepad_rumble_capability",
            "flight_set_sdl_host_options_stencil",
        ] {
            assert!(sdl.surface.iter().any(|surface| surface == name), "{name}");
        }
        assert!(sdl.output.contains("attributes.stencil = Some(stencil)"));
        assert!(sdl.output.contains("SdlHostRenderBackend::Gl"));
        assert!(
            sdl.output
                .contains("ffi_create_sdl_native_window_from_options(event_loop, &options)")
        );
        let sdl_body = |name: &str| {
            sdl.output
                .split_once(&format!("fn {name}("))
                .and_then(|(_, rest)| rest.split_once("\n}\n"))
                .map(|(body, _)| body)
                .unwrap_or_else(|| panic!("missing generated SDL function body for {name}"))
        };
        let non_gl = sdl_body("ffi_create_sdl_non_gl_window");
        assert!(non_gl.contains("flight_create_sdl_native_event_loop()"));
        assert!(sdl.output.contains("native_loop::run_sdl_native_window("));
        assert!(!sdl.output.contains("std::thread::sleep("));
        assert!(non_gl.contains("ffi_create_sdl_native_window_from_options(event_loop, options)"));
        assert!(non_gl.contains("Box::new(FfiSdlWgpuCompatOwner"));
        assert!(!non_gl.contains("ffi_insert_sdl_window("));
        let wgpu = sdl_body("flight_create_sdl_native_wgpu_window_with_transparency");
        assert!(wgpu.contains("SdlHostRenderBackend::Wgpu"));
        assert!(wgpu.contains("options.transparent = transparent"));
        assert!(wgpu.contains("ffi_create_sdl_native_window_from_options(event_loop, &options)"));
        let legacy_gl = sdl_body("flight_create_sdl_host");
        assert!(legacy_gl.contains("ffi_create_sdl_host_with(None, options)"));
        assert!(!legacy_gl.contains("ffi_insert_sdl_window("));
        let shared_gl = sdl_body("flight_create_sdl_host_on_native_event_loop");
        assert!(
            shared_gl
                .contains("ffi_native_event_loop_accepts(event_loop, FfiNativeBackendKind::Sdl)")
        );
        assert!(shared_gl.contains("ffi_create_sdl_host_with(Some(event_loop), options)"));
        let host_with = sdl_body("ffi_create_sdl_host_with");
        assert!(
            host_with
                .contains("options.render_backend != flight_host_sdl::SdlHostRenderBackend::Gl")
        );
        assert!(host_with.contains("ffi_create_sdl_non_gl_window(shared_loop, &options)"));
        assert!(host_with.contains("ffi_create_sdl_gl_window(shared_loop, &options)"));
        assert!(host_with.contains("FfiGlContextOrigin::Sdl {"));
        assert!(!host_with.contains("ffi_insert_sdl_window("));
        assert!(sdl.output.contains(
            "fn flight_create_sdl_host(options: *const flight_host_sdl::SdlHostOptions) -> *mut FfiSdlGlHostHandle"
        ));
        assert!(!sdl.output.contains("FFI_SDL_WINDOW_CARRIER_TOKEN_TAG"));
        assert!(
            sdl.output
                .contains("if let Some(value) = ffi_resolve_native_window_carrier(handle)")
        );
        for name in [
            "flight_create_caller_gl_context",
            "flight_destroy_caller_gl_context",
            "flight_create_gl_render_state",
        ] {
            assert!(!sdl.surface.iter().any(|surface| surface == name), "{name}");
        }

        let winit = host_seam::generate_host_section(host_feature("host-winit"));
        assert!(!winit.output.contains("thread_local!"));
        assert!(
            winit
                .output
                .contains("flight_create_winit_native_event_loop()")
        );
        assert!(winit.output.contains("flight_create_winit_native_window("));
        for host in [&sdl, &winit] {
            assert!(
                host.output
                    .contains("flight_create_native_window_render_target(owner.window.get())")
            );
            assert!(
                !host
                    .output
                    .contains("flight_sdk::create_wgpu_screen_render_target(")
            );
        }
        assert!(
            native_loop
                .output
                .contains("get_sdl_host_render_target(&host)")
        );
        assert!(
            native_loop
                .output
                .contains("get_winit_host_render_target(&host)")
        );
        assert!(
            winit
                .output
                .contains("ffi_resolve_native_window_carrier(handle)")
        );
    }

    // Host handles and every carrier a host lends are registry tokens of their own family: the tag
    // is checked before any lookup, and nothing passed back is ever dereferenced.
    #[test]
    fn validates_every_handle_and_carrier_before_using_it() {
        let section = host_seam::generate_host_section(headless_feature()).output;
        assert!(section.contains("ffi_is_registry_token(token, FFI_HEADLESS_HOST_TOKEN_TAG)"));
        assert!(section.contains("if !ffi_is_registry_token(handle, tag) {"));
        assert!(section.contains("ffi_headless_hosts().lent.get(&handle).cloned()"));
        assert!(!section.contains("unsafe { &*surface"));
        assert!(!section.contains("unsafe { &*device"));
        assert!(!section.contains("unsafe { &*capability"));
        assert!(!section.contains("unsafe { &*host"));
        assert!(!section.contains("unsafe { &*target"));
        assert!(section.contains(
            "FFI_HEADLESS_HOSTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)"
        ));
        assert!(section.contains("std::ptr::without_provenance_mut(token)"));
        for (function, check) in [
            (
                "fn ffi_with_headless_host<R>(",
                "if !ffi_is_registry_token(token, FFI_HEADLESS_HOST_TOKEN_TAG) {\n        return None;\n    }",
            ),
            (
                "fn ffi_take_headless_host(",
                "if !ffi_is_registry_token(token, FFI_HEADLESS_HOST_TOKEN_TAG) {\n        return None;\n    }",
            ),
            (
                "fn ffi_resolve_headless_lent(",
                "if !ffi_is_registry_token(handle, tag) {\n        return None;\n    }",
            ),
        ] {
            let start = section
                .find(function)
                .unwrap_or_else(|| panic!("missing {function}"));
            let body = &section[start..start + section[start..].find("\n}").unwrap()];
            let family = body
                .find(check)
                .unwrap_or_else(|| panic!("{function} skips the family check"));
            let lookup = body.find("ffi_headless_hosts()").unwrap();
            assert!(
                family < lookup,
                "{function} looks up before checking the family"
            );
        }
    }
}

mod guard_lent_carrier_consumers {
    use super::*;

    const CONSUMER: &str = "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_probe_target(target: *const flight_sdk::WgpuRenderTarget) -> bool {\n    if target.is_null() {\n        return false;\n    }\n    return probe(unsafe { &*target });\n}\n";

    // A token-shaped argument resolves through a live host or fails before the body runs; any
    // other argument reaches the original body, null check and borrow unchanged.
    #[test]
    fn resolves_token_shaped_carriers_and_keeps_every_other_argument_on_its_own_path() {
        let (guarded, names) =
            host_seam::guard_lent_carrier_consumers(CONSUMER, &[headless_feature()]);
        assert_eq!(names, ["flight_probe_target"]);
        let resolve = guarded
            .find("let lent_target = if ffi_is_registry_token_shaped(target.addr()) { let Some(lent) = ffi_resolve_headless_lent_render_target(target) else { return false; }; Some(lent) } else { None };")
            .unwrap();
        let null_check = guarded.find("if target.is_null()").unwrap();
        assert!(resolve < null_check);
        assert!(guarded.contains(
            "return probe(match &lent_target { Some(lent) => lent, None => unsafe { &*target } });"
        ));
        assert!(guarded.contains(host_seam::LENT_CARRIER_CONTRACT));
    }

    #[test]
    fn leaves_host_wrappers_and_wrappers_without_carriers_unchanged() {
        let host = CONSUMER.replace("flight_probe_target", "flight_probe_headless_target");
        let plain = CONSUMER.replace("*const flight_sdk::WgpuRenderTarget", "*const u8");
        for source in [host, plain] {
            let (guarded, names) =
                host_seam::guard_lent_carrier_consumers(&source, &[headless_feature()]);
            assert_eq!(guarded, source);
            assert!(names.is_empty());
        }
    }
}

// Every host feature the build enables, whatever its section-specific tests cover: the census names
// each lowering, the header declares it once and the wrappers define it.
mod enabled_host_features {
    use super::*;

    #[test]
    fn census_declare_and_define_every_lowering() {
        for feature in host_seam::HOST_FEATURES {
            let headline = format!(
                "FFI host feature {}: {} crate functions lowered from {}\n",
                feature.feature,
                feature.lowerings.len(),
                feature.crate_dir
            );
            if !STATS.contains(&headline) {
                assert!(
                    !STATS.contains(&format!("FFI host feature {}:", feature.feature)),
                    "{headline}"
                );
                continue;
            }
            for (source, name) in feature.lowerings {
                assert!(
                    STATS.contains(&format!("  host: {} {name} <- {source}\n", feature.feature)),
                    "{name}"
                );
                assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
                assert!(
                    GENERATED.contains(&format!("pub unsafe extern \"C\" fn {name}(")),
                    "{name}"
                );
            }
        }
        if cfg!(feature = "gl") {
            assert!(HEADER.contains(
                "#if defined(FLIGHT_HOST_SDL) && !defined(FLIGHT_GL)\n#define FLIGHT_GL\n#endif"
            ));
            let gl = HEADER
                .split_once("#ifdef FLIGHT_GL\n")
                .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_GL */"))
                .map(|(section, _)| section)
                .expect("the header has one guarded GL context section");
            for declaration in [
                "FlightGlContext * flight_create_caller_gl_context(",
                "void flight_destroy_caller_gl_context(FlightGlContext * arg0);",
                "void * flight_create_gl_render_state(FlightGlContext * arg0, void * arg1);",
            ] {
                assert!(gl.contains(declaration), "{declaration}");
                assert_eq!(HEADER.matches(declaration).count(), 1, "{declaration}");
            }
            assert!(!gl.contains(" flight_create_sdl_host("));
        }
        if cfg!(feature = "host-sdl") {
            assert!(HEADER.contains("typedef FlightGlContext FlightSdlGlHost;"));
            let declaration = "bool flight_set_sdl_host_options_stencil(void * arg0, bool arg1);";
            assert!(HEADER.contains(declaration), "{declaration}");
            assert_eq!(HEADER.matches(declaration).count(), 1, "{declaration}");
        }
        if cfg!(any(feature = "host-sdl", feature = "host-winit")) {
            assert!(HEADER.contains(
                "#if (defined(FLIGHT_HOST_SDL) || defined(FLIGHT_HOST_WINIT)) && !defined(FLIGHT_NATIVE_LOOP)\n#define FLIGHT_NATIVE_LOOP\n#endif"
            ));
        }
        if cfg!(feature = "caller-wgpu") {
            let caller = HEADER
                .split_once("#ifdef FLIGHT_CALLER_WGPU\n")
                .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_CALLER_WGPU */"))
                .map(|(section, _)| section)
                .expect("the header has one guarded caller-WGPU section");
            for declaration in [
                "typedef struct FlightCallerWgpuOptions {",
                "FlightCallerWgpuContext * flight_create_caller_wgpu_context(const FlightNativeWindowDescriptor * arg0, const FlightCallerWgpuOptions * arg1, char * * arg2);",
                "bool flight_destroy_caller_wgpu_context(FlightCallerWgpuContext * arg0);",
                "bool flight_poll_caller_wgpu_context(FlightCallerWgpuContext * arg0);",
                "bool flight_suspend_caller_wgpu_surface(FlightCallerWgpuContext * arg0);",
                "bool flight_rebind_caller_wgpu_surface(FlightCallerWgpuContext * arg0, const FlightNativeWindowDescriptor * arg1, uint32_t arg2, uint32_t arg3);",
            ] {
                assert!(caller.contains(declaration), "{declaration}");
                assert_eq!(HEADER.matches(declaration).count(), 1, "{declaration}");
            }
            for contract in [
                "released with flight_free_string",
                "Starts no thread",
                "never resizes the caller's native window",
            ] {
                assert!(caller.contains(contract), "{contract}");
            }
        }
        if cfg!(any(feature = "caller-wgpu", feature = "native-loop")) {
            // The caller-WGPU section takes the record and the native-loop section lends it, so it is
            // declared once, outside either guard, before the first of them: a consumer of either
            // section sees it.
            let record = HEADER
                .find("typedef struct FlightNativeWindowDescriptor {")
                .expect("the header declares the native-window record");
            for guard in ["#ifdef FLIGHT_CALLER_WGPU\n", "#ifdef FLIGHT_NATIVE_LOOP\n"] {
                if let Some(section) = HEADER.find(guard) {
                    assert!(record < section, "the record precedes {guard}");
                }
            }
            for declaration in [
                "#define FLIGHT_NATIVE_WINDOW_XLIB 1u",
                "#define FLIGHT_NATIVE_WINDOW_XCB 2u",
                "#define FLIGHT_NATIVE_WINDOW_WAYLAND 3u",
                "#define FLIGHT_NATIVE_WINDOW_ANDROID 4u",
                "typedef struct FlightNativeWindowDescriptor {",
                "uintptr_t auxiliary; /* reserved in v1; must be zero */",
            ] {
                assert_eq!(HEADER.matches(declaration).count(), 1, "{declaration}");
            }
            for contract in [
                "larger future records are accepted and trailing bytes",
                "creating thread through",
                "Android uses a borrowed ANativeWindow pointer",
            ] {
                assert!(HEADER.contains(contract), "{contract}");
            }
        }
        if cfg!(feature = "native-loop") {
            let native_loop = HEADER
                .split_once("#ifdef FLIGHT_NATIVE_LOOP\n")
                .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_NATIVE_LOOP */"))
                .map(|(section, _)| section)
                .expect("the header has one guarded native-loop section");
            for declaration in [
                "typedef struct FlightNativeEventLoop FlightNativeEventLoop;",
                "uint32_t flight_pump_native_event_loop(",
                "bool flight_request_native_event_loop_exit(",
                "bool flight_request_native_window_exit(",
                "bool flight_destroy_native_window(",
                "bool flight_destroy_native_event_loop(",
                "flight_get_native_window_input_source(",
                "flight_get_native_window_surface(",
                "bool flight_get_native_window_descriptor(const FlightNativeWindow * arg0, FlightNativeWindowDescriptor * arg1);",
            ] {
                assert!(native_loop.contains(declaration), "{declaration}");
                assert_eq!(HEADER.matches(declaration).count(), 1, "{declaration}");
            }
            assert_eq!(
                HEADER
                    .matches("typedef struct FlightNativeWindow FlightNativeWindow;")
                    .count(),
                1
            );
            for contract in [
                "Pumps every open window",
                "borrowed: Flight keeps owning the window",
                "caller driven",
                "Starts no thread",
                "refused destroy leaves",
                "ordinary invalid C handle rules",
            ] {
                assert!(native_loop.contains(contract), "{contract}");
            }
        }
    }
}

#[cfg(not(any(
    feature = "caller-wgpu",
    feature = "gl",
    feature = "native-loop",
    feature = "host-audio-codecs",
    feature = "host-canvas",
    feature = "host-headless",
    feature = "host-image-codecs",
    feature = "host-image-wgpu",
    all(unix, feature = "host-ipc-unix"),
    feature = "host-media-foundation",
    feature = "host-net",
    feature = "host-openal",
    feature = "host-platform-native",
    feature = "host-shell",
    feature = "host-sdl",
    feature = "host-sdl-services",
    feature = "host-text",
    feature = "host-video-gl",
    feature = "host-video-wgpu",
    feature = "host-winit"
)))]
mod default_build_isolation {
    use super::*;

    const HL: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_hl.c"));

    #[test]
    fn leaves_every_artifact_free_of_the_host_section() {
        for (name, artifact) in [
            ("header", HEADER),
            ("HashLink shim", HL),
            ("generated Rust", GENERATED),
            ("stats", STATS),
        ] {
            assert!(!artifact.contains("headless"), "{name}");
            assert!(!artifact.contains("FLIGHT_HOST_"), "{name}");
            assert!(!artifact.contains("flight-ffi section|"), "{name}");
        }
    }
}

#[cfg(feature = "host-shell")]
mod shell_build_section {
    use super::*;

    #[test]
    fn spawn_returns_a_nullable_process_instead_of_an_sdk_result_record() {
        let signature = GENERATED
            .split_once("fn flight_spawn_shell_process(")
            .unwrap()
            .1
            .split_once('{')
            .unwrap()
            .0;
        assert!(
            signature.contains("-> *mut flight_sdk::ShellProcess"),
            "{signature}"
        );
    }

    #[test]
    fn records_every_lowering_and_omission_in_the_census() {
        let feature = host_feature("host-shell");
        assert!(STATS.contains(&format!(
            "FFI host feature host-shell: {} crate functions lowered from flight-host-shell\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-shell {name} <- {source}\n")),
                "{name}"
            );
        }
        assert!(STATS.contains("  host: host-shell omitted get_native_shell_host_capabilities: "));
    }

    #[test]
    fn wraps_the_process_surface_in_one_guarded_section() {
        let section = HEADER
            .split_once("#ifdef FLIGHT_HOST_SHELL\n")
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_SHELL */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded native shell section");
        for name in [
            "flight_create_native_shell_host",
            "flight_get_native_shell_host_process_capability",
            "flight_spawn_native_shell_process",
            "flight_write_native_shell_process_stdin",
            "flight_close_native_shell_process_stdin",
            "flight_read_native_shell_process_stdout",
            "flight_read_native_shell_process_stderr",
            "flight_terminate_native_shell_process",
            "flight_wait_native_shell_process_exit",
        ] {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(all(unix, feature = "host-ipc-unix"))]
#[test]
fn unix_ipc_producers_and_consumer_share_one_guarded_section() {
    let feature = host_feature("host-ipc-unix");
    let section = HEADER
        .split_once("#ifdef FLIGHT_HOST_IPC_UNIX\n")
        .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_IPC_UNIX */"))
        .map(|(section, _)| section)
        .expect("Unix IPC declarations are guarded together");
    for (_, name) in feature.lowerings {
        let declaration = format!(" {name}(");
        assert!(section.contains(&declaration), "{name}");
        assert_eq!(HEADER.matches(&declaration).count(), 1, "{name}");
    }
    assert!(section.contains("FlightUnixIpcTarget * flight_duplicate_unix_ipc_target("));
    assert!(section.contains("const FlightUnixIpcTarget *"));
    assert!(section.contains("call flight_free_unix_ipc_host when done"));
    assert!(section.contains("void flight_free_unix_ipc_host(FlightUnixIpcHost * arg0);"));
    let subscription_type =
        "typedef struct FlightUnixIpcMessageSubscription FlightUnixIpcMessageSubscription;";
    let typedef = section
        .find(subscription_type)
        .expect("Unix IPC subscription typedef");
    assert_eq!(HEADER.matches(subscription_type).count(), 1);
    for name in ["flight_on_unix_ipc_message", "flight_once_unix_ipc_message"] {
        let declaration = format!("FlightUnixIpcMessageSubscription * {name}(");
        let prototype = section.find(&declaration).expect(name);
        assert!(typedef < prototype, "{name}");
        assert_eq!(HEADER.matches(&declaration).count(), 1, "{name}");
    }
    assert!(section.contains(
        "void flight_free_unix_ipc_message_subscription(FlightUnixIpcMessageSubscription * arg0);"
    ));
    let send = "void flight_send_unix_ipc_message(const FlightUnixIpcTarget * arg0, const char * arg1, void * arg2);";
    assert!(section.contains(send));
    assert_eq!(HEADER.matches(send).count(), 1);
    for (handle, function) in [
        (
            "FlightUnixIpcInvokeRegistration",
            "flight_on_unix_ipc_invoke",
        ),
        (
            "FlightUnixIpcInvokeCompletion",
            "flight_complete_unix_ipc_invoke",
        ),
    ] {
        let declaration = format!("typedef struct {handle} {handle};");
        let typedef = section.find(&declaration).expect(handle);
        assert_eq!(HEADER.matches(&declaration).count(), 1);
        let prototype = section.find(&format!(" {function}(")).expect(function);
        assert!(typedef < prototype, "{function}");
    }
}

#[cfg(feature = "host-headless")]
mod headless_build_section {
    use super::*;

    const HL: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_hl.c"));

    #[test]
    fn wraps_every_host_declaration_in_one_guarded_section() {
        for artifact in [HEADER, HL] {
            assert_eq!(artifact.matches("#ifdef FLIGHT_HOST_HEADLESS\n").count(), 1);
            assert_eq!(
                artifact
                    .matches("#endif /* FLIGHT_HOST_HEADLESS */\n")
                    .count(),
                1
            );
            let open = artifact.find("#ifdef FLIGHT_HOST_HEADLESS\n").unwrap();
            let close = artifact
                .find("#endif /* FLIGHT_HOST_HEADLESS */\n")
                .unwrap();
            for (index, _) in artifact.match_indices("headless") {
                assert!(
                    open < index && index < close,
                    "a host name outside the section"
                );
            }
        }
        let open = HEADER.find("#ifdef FLIGHT_HOST_HEADLESS\n").unwrap();
        assert!(HEADER[open..].starts_with(
            "#ifdef FLIGHT_HOST_HEADLESS\ntypedef struct FlightHeadlessHost FlightHeadlessHost;\n"
        ));
        assert!(HEADER.contains("FlightHeadlessHost * flight_create_headless_host(void * arg0);"));
        assert!(HEADER.contains("void flight_destroy_headless_host(FlightHeadlessHost * arg0);"));
        let close = HEADER.find("#endif /* FLIGHT_HOST_HEADLESS */\n").unwrap();
        let declarations = HEADER[open..close]
            .lines()
            .filter(|line| !line.starts_with("/*") && line.ends_with(");"))
            .count();
        assert_eq!(
            GENERATED
                .matches("#[doc = \"flight-ffi section|FLIGHT_HOST_HEADLESS\"]")
                .count(),
            declarations
        );
        assert!(HEADER.contains(
            "/* Borrowed return; do not free; valid while the host is not destroyed. */\nvoid * flight_get_headless_host_wgpu_device(FlightHeadlessHost * arg0);"
        ));
    }

    #[test]
    fn guards_every_generated_consumer_of_a_lent_carrier() {
        let mut consumers: Vec<&str> = STATS
            .lines()
            .filter_map(|line| line.strip_prefix("  host lent carrier consumer: "))
            .filter(|name| {
                let signature = format!("pub unsafe extern \"C\" fn {name}(");
                let body = GENERATED.split_once(&signature).unwrap().1;
                body.split_once("\n}\n")
                    .unwrap()
                    .0
                    .contains("ffi_resolve_headless_lent_")
            })
            .collect();
        consumers.sort_unstable();
        assert_eq!(
            consumers,
            [
                #[cfg(feature = "gl")]
                "flight_attach_window_render_context",
                "flight_attach_window_render_state",
                "flight_begin_wgpu_render_pass",
                "flight_clear_wgpu_render_texture",
                #[cfg(feature = "gl")]
                "flight_create_gl_surface_from_native_handle",
                "flight_create_wgpu_acquisition",
                "flight_create_wgpu_device_state",
                "flight_create_wgpu_render_state",
                "flight_create_wgpu_screen_render_target",
                #[cfg(feature = "host-sdl")]
                "flight_create_wgpu_surface",
                #[cfg(any(feature = "host-sdl", feature = "host-winit"))]
                "flight_create_wgpu_surface_from_native_handle",
                #[cfg(any(feature = "host-sdl", feature = "host-winit"))]
                "flight_destroy_wgpu_surface",
                "flight_get_wgpu_device_downlevel_flags",
                "flight_get_wgpu_device_limits",
                "flight_release_wgpu_acquisition",
                "flight_resize_surface",
                "flight_set_canvas_text_raster",
                "flight_set_surface_display_size",
            ]
        );
        for name in consumers {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(body.contains("ffi_is_registry_token_shaped("), "{name}");
        }
    }

    #[test]
    fn records_every_lowering_in_the_census() {
        let feature = headless_feature();
        assert!(STATS.contains(&format!(
            "FFI host feature host-headless: {} crate functions lowered from flight-host-headless\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-headless {name} <- {source}\n")),
                "{name}"
            );
        }
    }
}

#[cfg(feature = "host-audio-codecs")]
mod audio_codecs_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_and_omission_in_the_census() {
        let feature = host_feature("host-audio-codecs");
        assert!(STATS.contains(&format!(
            "FFI host feature host-audio-codecs: {} crate functions lowered from flight-host-audio-codecs\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-audio-codecs {name} <- {source}\n")),
                "{name}"
            );
        }
        for omitted in [
            "decode_audio_with_audio_codecs_host",
            "get_audio_codecs_host_provider",
        ] {
            assert!(
                STATS.contains(&format!("  host: host-audio-codecs omitted {omitted}: ")),
                "{omitted}"
            );
        }
    }

    #[test]
    fn resolves_the_lent_handles_in_the_audio_consumers() {
        for (name, resolver) in [
            (
                "flight_load_audio_resource_from_bytes",
                "ffi_resolve_audio_codecs_lent_decode(audio_decode)",
            ),
            (
                "flight_can_play_audio_type",
                "ffi_resolve_audio_codecs_lent_codec(host_audio_codec)",
            ),
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(body.contains(resolver), "{name}");
        }
    }

    #[test]
    fn wraps_every_audio_codecs_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_AUDIO_CODECS\ntypedef struct FlightAudioCodecsHost FlightAudioCodecsHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_AUDIO_CODECS */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded audio codecs host section");
        for (_, name) in host_feature("host-audio-codecs").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-media-foundation")]
mod media_foundation_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_and_omission_in_the_census() {
        let feature = host_feature("host-media-foundation");
        assert!(STATS.contains(&format!(
            "FFI host feature host-media-foundation: {} crate functions lowered from flight-host-media-foundation-codecs\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!(
                    "  host: host-media-foundation {name} <- {source}\n"
                )),
                "{name}"
            );
        }
        for omitted in [
            "load_media_foundation_api",
            "register_media_foundation_video_packet_decoders",
        ] {
            assert!(
                STATS.contains(&format!(
                    "  host: host-media-foundation omitted {omitted}: "
                )),
                "{omitted}"
            );
        }
    }

    #[test]
    fn resolves_the_lent_handles_in_the_audio_consumers() {
        for (name, resolver) in [
            (
                "flight_load_audio_resource_from_bytes",
                "ffi_resolve_media_foundation_lent_decode(audio_decode)",
            ),
            (
                "flight_can_play_audio_type",
                "ffi_resolve_media_foundation_lent_codec(host_audio_codec)",
            ),
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(body.contains(resolver), "{name}");
        }
    }

    #[test]
    fn wraps_every_media_foundation_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_MEDIA_FOUNDATION\ntypedef struct FlightMediaFoundationAudioHost FlightMediaFoundationAudioHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_MEDIA_FOUNDATION */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded Media Foundation section");
        for (_, name) in host_feature("host-media-foundation").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(all(
    feature = "host-audiotoolbox",
    feature = "host-gstreamer",
    feature = "host-mediacodec",
    feature = "host-videotoolbox"
))]
mod platform_codecs_build_section {
    use super::*;

    const FEATURES: &[(&str, &str, &str)] = &[
        (
            "host-audiotoolbox",
            "flight-host-audiotoolbox-codecs",
            "FLIGHT_HOST_AUDIOTOOLBOX",
        ),
        (
            "host-gstreamer",
            "flight-host-gstreamer-codecs",
            "FLIGHT_HOST_GSTREAMER",
        ),
        (
            "host-mediacodec",
            "flight-host-mediacodec-codecs",
            "FLIGHT_HOST_MEDIACODEC",
        ),
        (
            "host-videotoolbox",
            "flight-host-videotoolbox-codecs",
            "FLIGHT_HOST_VIDEOTOOLBOX",
        ),
    ];

    #[test]
    fn records_every_lowering_in_the_census() {
        for (feature, crate_dir, _) in FEATURES {
            let lowerings = host_feature(feature).lowerings;
            assert!(
                STATS.contains(&format!(
                    "FFI host feature {feature}: {} crate functions lowered from {crate_dir}\n",
                    lowerings.len()
                )),
                "{feature}"
            );
            for (source, name) in lowerings {
                assert!(
                    STATS.contains(&format!("  host: {feature} {name} <- {source}\n")),
                    "{name}"
                );
            }
        }
    }

    // Each provider's declarations sit once, inside its own guard; a section that lends no host
    // object declares no handle type.
    #[test]
    fn wraps_each_provider_in_one_guarded_section() {
        for (feature, _, guard) in FEATURES {
            let section = HEADER
                .split_once(&format!("#ifdef {guard}\n"))
                .and_then(|(_, rest)| rest.split_once(&format!("#endif /* {guard} */")))
                .map(|(section, _)| section)
                .expect("the header has the provider's guarded section");
            let host = host_feature(feature);
            assert_eq!(
                section.contains("typedef struct"),
                !host.c_handle.is_empty(),
                "{guard}"
            );
            for (_, name) in host.lowerings {
                assert!(section.contains(&format!(" {name}(")), "{name}");
                assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
            }
        }
    }
}

#[cfg(feature = "host-openal")]
mod openal_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_in_the_census() {
        let feature = host_feature("host-openal");
        assert!(STATS.contains(&format!(
            "FFI host feature host-openal: {} crate functions lowered from flight-media-openal\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-openal {name} <- {source}\n")),
                "{name}"
            );
        }
    }

    #[test]
    fn resolves_the_lent_handles_in_the_audio_consumers() {
        for (name, resolver) in [
            (
                "flight_create_audio_device_handle",
                "ffi_resolve_openal_audio_device(host)",
            ),
            (
                "flight_create_audio_mixer",
                "ffi_resolve_openal_audio_mixer(host_audio_mixer)",
            ),
            (
                "flight_play_audio_stream",
                "ffi_resolve_openal_audio_stream(host_audio_stream)",
            ),
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(body.contains(resolver), "{name}");
        }
    }

    #[test]
    fn wraps_every_openal_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_OPENAL\ntypedef struct FlightOpenAlAudioHost FlightOpenAlAudioHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_OPENAL */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded OpenAL host section");
        for (_, name) in host_feature("host-openal").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-canvas")]
mod canvas_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_and_omission_in_the_census() {
        let feature = host_feature("host-canvas");
        assert!(STATS.contains(&format!(
            "FFI host feature host-canvas: {} crate functions lowered from flight-host-canvas\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-canvas {name} <- {source}\n")),
                "{name}"
            );
        }
        for omitted in [
            "create_native_canvas_image_source",
            "create_native_canvas_text_shaper",
            "get_native_canvas_host_capabilities",
        ] {
            assert!(
                STATS.contains(&format!("  host: host-canvas omitted {omitted}: ")),
                "{omitted}"
            );
        }
    }

    // A canvas host draws text through a text host's rasterizer only when that host is built too.
    #[test]
    fn creates_a_text_drawing_canvas_host_only_with_the_text_host() {
        let name = " flight_create_native_canvas_host_with_text_host(";
        assert_eq!(HEADER.contains(name), cfg!(feature = "host-text"));
    }

    #[test]
    fn resolves_the_lent_capability_in_the_canvas_surface_consumer() {
        let name = "flight_create_canvas_host_surface";
        let start = GENERATED
            .find(&format!("pub unsafe extern \"C\" fn {name}("))
            .unwrap();
        let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
        assert!(
            body.contains("ffi_resolve_native_canvas_lent_capability"),
            "{body}"
        );
    }

    #[test]
    fn wraps_every_canvas_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_CANVAS\ntypedef struct FlightNativeCanvasHost FlightNativeCanvasHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_CANVAS */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded canvas host section");
        for (_, name) in host_feature("host-canvas").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-canvas-wgpu")]
mod canvas_wgpu_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_in_the_census() {
        let feature = host_feature("host-canvas-wgpu");
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-canvas-wgpu {name} <- {source}\n")),
                "{name}"
            );
        }
    }

    #[test]
    fn resolves_the_lent_canvas_image_capability_in_the_sdk_image_consumers() {
        let name = "flight_create_image_resource_from_bitmap";
        let start = GENERATED
            .find(&format!("pub unsafe extern \"C\" fn {name}("))
            .unwrap();
        let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
        assert!(
            body.contains("ffi_resolve_wgpu_canvas_image_lent_capability"),
            "{body}"
        );
    }

    #[test]
    fn wraps_every_wgpu_canvas_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_CANVAS_WGPU\ntypedef struct FlightWgpuCanvasImageHost FlightWgpuCanvasImageHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_CANVAS_WGPU */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded WGPU canvas section");
        for (_, name) in host_feature("host-canvas-wgpu").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
        assert!(section.contains(" flight_set_wgpu_render_state_options_canvas_image_host("));
    }
}

#[cfg(feature = "host-image-codecs")]
mod image_codecs_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_and_omission_in_the_census() {
        let feature = host_feature("host-image-codecs");
        assert!(STATS.contains(&format!(
            "FFI host feature host-image-codecs: {} crate functions lowered from flight-host-image-codecs\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-image-codecs {name} <- {source}\n")),
                "{name}"
            );
        }
        for omitted in [
            "decode_image_with_image_codecs_host",
            "encode_image_with_image_codecs_host",
        ] {
            assert!(
                STATS.contains(&format!("  host: host-image-codecs omitted {omitted}: ")),
                "{omitted}"
            );
        }
    }

    #[test]
    fn resolves_the_lent_groups_in_the_image_decode_and_encode_consumers() {
        for (name, resolver) in [
            (
                "flight_decode_image",
                "ffi_resolve_image_codecs_lent_decode(image_decode)",
            ),
            (
                "flight_decode_image_premultiplied",
                "ffi_resolve_image_codecs_lent_decode(image_decode)",
            ),
            (
                "flight_encode_image",
                "ffi_resolve_image_codecs_lent_encode(image_encode)",
            ),
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(body.contains(resolver), "{name}");
        }
    }

    #[test]
    fn wraps_every_image_codecs_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_IMAGE_CODECS\ntypedef struct FlightImageCodecsHost FlightImageCodecsHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_IMAGE_CODECS */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded image codecs host section");
        for (_, name) in host_feature("host-image-codecs").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-image-wgpu")]
mod image_wgpu_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_and_provider_omission_in_the_census() {
        let feature = host_feature("host-image-wgpu");
        assert!(STATS.contains(&format!(
            "FFI host feature host-image-wgpu: {} crate functions lowered from flight-host-image-wgpu\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-image-wgpu {name} <- {source}\n")),
                "{name}"
            );
        }
        assert!(STATS.contains(
            "  host: host-image-wgpu omitted get_wgpu_image_host_provider: provider identity is compared inside Rust; C has no provider carrier\n"
        ));
    }

    #[test]
    fn resolves_the_lent_capability_and_resolver_in_image_consumers() {
        for (name, resolver) in [
            (
                "flight_capture_bitmap_from_image_resource",
                "ffi_resolve_wgpu_image_lent_readback(host_bitmap_readback)",
            ),
            (
                "flight_create_image_resource_from_bitmap",
                "ffi_resolve_wgpu_image_lent_capability(host_image)",
            ),
            (
                "flight_load_image_resource_from_url",
                "ffi_resolve_wgpu_image_lent_capability(host_image)",
            ),
            (
                "flight_create_built_in_scene3d_resource_resolver",
                "ffi_resolve_wgpu_image_lent_capability(host_image)",
            ),
            (
                "flight_create_scene3d_resource_resolver_context",
                "ffi_resolve_wgpu_image_lent_resolver(image_resolver)",
            ),
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(body.contains(resolver), "{name}");
        }
    }

    #[test]
    fn wraps_every_image_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_IMAGE_WGPU\ntypedef struct FlightWgpuImageHost FlightWgpuImageHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_IMAGE_WGPU */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded WGPU image host section");
        for (_, name) in host_feature("host-image-wgpu").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-video-wgpu")]
mod video_wgpu_build_section {
    use super::*;

    const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
    const ROOT_RESIDUAL: &str =
        include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));

    #[test]
    fn records_every_lowering_and_provider_omission_in_the_census() {
        let feature = host_feature("host-video-wgpu");
        assert!(STATS.contains(&format!(
            "FFI host feature host-video-wgpu: {} crate functions lowered from flight-host-video-wgpu\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-video-wgpu {name} <- {source}\n")),
                "{name}"
            );
        }
        assert!(STATS.contains(
            "  host: host-video-wgpu omitted get_wgpu_video_host_provider: provider identity is compared inside Rust; C has no provider carrier\n"
        ));
    }

    #[test]
    fn resolves_the_lent_capability_in_every_video_texture_consumer() {
        for name in [
            "flight_advance_video_texture__texture",
            "flight_create_video_texture",
            "flight_get_video_texture_height__texture",
            "flight_get_video_texture_width__texture",
            "flight_is_video_texture_frame_ready__texture",
            "flight_set_video_texture_source__texture2_d",
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(
                body.contains("ffi_resolve_wgpu_video_lent_capability(host_video)"),
                "{name}"
            );
        }
    }

    #[test]
    fn concrete_texture2_d_handle_has_an_explicit_generic_texture_bridge() {
        let bridge = GENERATED
            .split_once("fn flight_texture2_d_ref_into_texture_ref(")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(bridge.contains("Box::from_raw(texture)"));
        assert!(bridge.contains("flight_sdk::Texture::Texture2D(texture)"));
        assert!(HEADER.contains("flight_texture2_d_ref_into_texture_ref"));

        for row in [
            "function|flight_texture2_d_ref_into_texture_ref|support|reachable|-",
            "consume|flight_texture2_d_ref_into_texture_ref|Box<flight_sdk::Ref<flight_sdk::Texture2D>>",
            "produce|flight_texture2_d_ref_into_texture_ref|Box<flight_sdk::Ref<flight_sdk::Texture>>",
        ] {
            assert!(GRAPH.lines().any(|actual| actual == row), "missing {row}");
        }
    }

    #[test]
    fn blob_producer_unlocks_the_portable_loader_with_existing_arc_ownership() {
        for row in [
            "function|flight_create_wgpu_video_blob_from_bytes|surface|reachable|-",
            "produce|flight_create_wgpu_video_blob_from_bytes|Box<std::sync::Arc<flight_sdk::Blob>>",
            "function|flight_load_video_resource_from_blob|surface|reachable|-",
            "consume|flight_load_video_resource_from_blob|Box<std::sync::Arc<flight_sdk::Blob>>",
        ] {
            assert!(GRAPH.lines().any(|actual| actual == row), "missing {row}");
        }
        let start = GENERATED
            .find("pub unsafe extern \"C\" fn flight_load_video_resource_from_blob(")
            .unwrap();
        let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
        assert!(body.contains("ffi_resolve_wgpu_video_lent_capability(host_video)"));
        assert!(body.contains("blob as *const std::sync::Arc<flight_sdk::Blob>"));
        assert!(
            !ROOT_RESIDUAL
                .lines()
                .any(|row| row == "video\tloadVideoResourceFromBlob\tunreachable_carrier")
        );

        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_VIDEO_WGPU\ntypedef struct FlightWgpuVideoHost FlightWgpuVideoHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_VIDEO_WGPU */"))
            .map(|(section, _)| section)
            .unwrap();
        assert!(section.contains(" flight_create_wgpu_video_blob_from_bytes("));
        assert!(section.contains(" flight_free_wgpu_video_blob("));
    }

    #[test]
    fn wraps_every_video_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_VIDEO_WGPU\ntypedef struct FlightWgpuVideoHost FlightWgpuVideoHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_VIDEO_WGPU */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded WGPU video host section");
        for (_, name) in host_feature("host-video-wgpu").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-video-gl")]
mod video_gl_build_section {
    use super::*;

    const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));

    #[test]
    fn records_every_lowering_and_provider_omission_in_the_census() {
        let feature = host_feature("host-video-gl");
        assert!(STATS.contains(&format!(
            "FFI host feature host-video-gl: {} crate functions lowered from flight-host-video-gl\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-video-gl {name} <- {source}\n")),
                "{name}"
            );
        }
        assert!(STATS.contains(
            "  host: host-video-gl omitted get_gl_video_host_provider: provider identity is compared inside Rust; C has no provider carrier\n"
        ));
    }

    #[test]
    fn resolves_the_lent_capability_in_video_texture_consumers() {
        for name in [
            "flight_advance_video_texture__texture",
            "flight_create_video_texture",
            "flight_get_video_texture_height__texture",
            "flight_get_video_texture_width__texture",
            "flight_is_video_texture_frame_ready__texture",
            "flight_set_video_texture_source__texture2_d",
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(
                body.contains("ffi_resolve_gl_video_lent_capability(host_video)"),
                "{name}"
            );
        }
    }

    #[test]
    fn blob_producer_and_time_selector_use_owned_resource_shapes() {
        for row in [
            "function|flight_create_gl_video_blob_from_bytes|surface|reachable|-",
            "produce|flight_create_gl_video_blob_from_bytes|Box<std::sync::Arc<flight_sdk::Blob>>",
            "function|flight_load_video_resource_from_blob|surface|reachable|-",
            "consume|flight_load_video_resource_from_blob|Box<std::sync::Arc<flight_sdk::Blob>>",
            "function|flight_set_gl_video_host_current_time|surface|reachable|-",
            "consume|flight_set_gl_video_host_current_time|Box<flight_sdk::VideoResource>",
        ] {
            assert!(GRAPH.lines().any(|actual| actual == row), "missing {row}");
        }
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_VIDEO_GL\ntypedef struct FlightGlVideoHost FlightGlVideoHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_VIDEO_GL */"))
            .map(|(section, _)| section)
            .unwrap();
        assert!(section.contains(" flight_create_gl_video_blob_from_bytes("));
        assert!(section.contains(" flight_free_gl_video_blob("));
        assert!(section.contains(" flight_set_gl_video_host_current_time("));
    }

    #[test]
    fn wraps_every_gl_video_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once(
                "#ifdef FLIGHT_HOST_VIDEO_GL\ntypedef struct FlightGlVideoHost FlightGlVideoHost;\n",
            )
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_VIDEO_GL */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded GL video host section");
        for (_, name) in host_feature("host-video-gl").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-net")]
mod net_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_and_omission_in_the_census() {
        let feature = host_feature("host-net");
        assert!(STATS.contains(&format!(
            "FFI host feature host-net: {} crate functions lowered from flight-host-net\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-net {name} <- {source}\n")),
                "{name}"
            );
        }
        for omitted in ["get_net_host_capabilities", "get_net_host_provider"] {
            assert!(
                STATS.contains(&format!("  host: host-net omitted {omitted}: ")),
                "{omitted}"
            );
        }
    }

    #[test]
    fn resolves_the_lent_capability_in_every_net_consumer() {
        for name in [
            "flight_load_bytes",
            "flight_load_text",
            "flight_send_net_request",
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(
                body.contains("ffi_resolve_net_lent_capability(host_net)"),
                "{name}"
            );
        }
    }

    #[test]
    fn wraps_every_net_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once("#ifdef FLIGHT_HOST_NET\ntypedef struct FlightNetHost FlightNetHost;\n")
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_NET */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded net host section");
        for (_, name) in host_feature("host-net").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

#[cfg(feature = "host-text")]
mod text_build_section {
    use super::*;

    #[test]
    fn records_every_lowering_and_omission_in_the_census() {
        let feature = host_feature("host-text");
        assert!(STATS.contains(&format!(
            "FFI host feature host-text: {} crate functions lowered from flight-host-text\n",
            feature.lowerings.len()
        )));
        for (source, name) in feature.lowerings {
            assert!(
                STATS.contains(&format!("  host: host-text {name} <- {source}\n")),
                "{name}"
            );
        }
        for omitted in [
            "explain_text_host_rasterize",
            "get_text_host_font_variation_axes",
            "get_text_host_glyph_capabilities",
            "measure_font_with_text_host",
            "rasterize_glyph_with_text_host",
            "shape_text_with_text_host",
        ] {
            assert!(
                STATS.contains(&format!("  host: host-text omitted {omitted}: ")),
                "{omitted}"
            );
        }
    }

    #[test]
    fn resolves_the_lent_capabilities_in_the_text_consumers() {
        for (name, resolver) in [
            (
                "flight_shape_text_run",
                "ffi_resolve_text_lent_shaper(host_text_shaper)",
            ),
            (
                "flight_get_font_metrics",
                "ffi_resolve_text_lent_shaper(host_text_shaper)",
            ),
            ("flight_is_font_loaded", "ffi_resolve_text_lent_loader("),
        ] {
            let start = GENERATED
                .find(&format!("pub unsafe extern \"C\" fn {name}("))
                .unwrap();
            let body = &GENERATED[start..start + GENERATED[start..].find("\n}\n").unwrap()];
            assert!(body.contains(resolver), "{name}");
        }
    }

    #[test]
    fn wraps_every_text_host_declaration_in_one_guarded_section() {
        let section = HEADER
            .split_once("#ifdef FLIGHT_HOST_TEXT\ntypedef struct FlightTextHost FlightTextHost;\n")
            .and_then(|(_, rest)| rest.split_once("#endif /* FLIGHT_HOST_TEXT */"))
            .map(|(section, _)| section)
            .expect("the header has one guarded text host section");
        for (_, name) in host_feature("host-text").lowerings {
            assert!(section.contains(&format!(" {name}(")), "{name}");
            assert_eq!(HEADER.matches(&format!(" {name}(")).count(), 1, "{name}");
        }
    }
}

fn crate_exports(crate_dir: &str) -> BTreeSet<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(crate_dir)
        .join("src");
    let mut sources = Vec::new();
    for entry in std::fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            sources.push(std::fs::read_to_string(path).unwrap());
        }
    }
    return host_seam::collect_host_exports(&sources);
}

fn headless_exports() -> BTreeSet<String> {
    return crate_exports("flight-host-headless");
}

fn headless_feature() -> &'static host_seam::HostFeature {
    return host_feature("host-headless");
}

fn host_feature(name: &str) -> &'static host_seam::HostFeature {
    return host_seam::HOST_FEATURES
        .iter()
        .find(|feature| feature.feature == name)
        .unwrap();
}
