//! The SDL GL C consumer needs its own X11 server and a software GL driver.

#[cfg(all(target_os = "linux", feature = "host-headless"))]
use super::z_compile_link_and_run_with_args;
#[cfg(target_os = "linux")]
use super::{Library, run, z_compile_and_link};
#[cfg(target_os = "linux")]
use std::os::unix::fs::DirBuilderExt;
#[cfg(target_os = "linux")]
use std::path::Path;
#[cfg(target_os = "linux")]
use std::process::Command;

#[test]
fn sdl_gl_host_section_makes_the_render_sequence_reachable() {
    let generated = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
    let uv_signature = generated
        .lines()
        .find(|line| line.contains("fn flight_explain_gl_mesh_geometry_uv_sets("))
        .expect("SDL GL UV diagnostic is emitted");
    assert!(
        uv_signature.contains("requested_uv_sets_ptr: *const u32, requested_uv_sets_len: usize"),
        "{uv_signature}",
    );

    let color_space_setter = generated
        .split("fn flight_set_gl_screen_render_target_color_space(")
        .nth(1)
        .and_then(|rest| return rest.split("\n}\n").next())
        .expect("lent GL render target enum setter is emitted");
    assert!(
        color_space_setter.contains("ffi_resolve_sdl_gl_screen_render_target(ptr)")
            && color_space_setter.contains("unsafe { &mut *ffi_gl_ptr }"),
        "{color_space_setter}",
    );

    let header = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
    assert!(header.contains(
        "void * flight_explain_gl_mesh_geometry_uv_sets(void * arg0, const uint32_t * arg1, size_t arg2);"
    ));
    assert!(header.contains(
        "bool flight_with_gl_render_state(void * arg0, bool (*arg1)(void *), void * arg2);"
    ));
    assert!(header.contains(
        "bool flight_with_gl_render_textures(void * arg0, void * arg1, void * arg2, bool (*arg3)(void *, void *), void * arg4);"
    ));
    assert!(header.contains(
        "bool flight_render_into_gl_render_texture(void * arg0, void * arg1, void (*arg2)(void *, void *), void * arg3, void * arg4);"
    ));

    let with_state = generated
        .split("fn flight_with_gl_render_state(")
        .nth(1)
        .and_then(|rest| return rest.split("\n}\n").next())
        .expect("the SDL GL state bracket wrapper is emitted");
    assert!(with_state.contains("FfiSdlGlCallbackScope::enter(host)"));
    assert!(with_state.contains("flight_sdk::with_gl_render_state("));

    let with_textures = generated
        .split("fn flight_with_gl_render_textures(")
        .nth(1)
        .and_then(|rest| return rest.split("\n}\n").next())
        .expect("the SDL GL render-texture pool bracket wrapper is emitted");
    assert!(with_textures.contains("FfiSdlGlCallbackScope::enter(state_host)"));
    assert!(with_textures.contains("flight_sdk::with_gl_render_textures("));
    assert!(with_textures.contains("FfiGlRenderTextureLeaseList"));

    let render_into = generated
        .split("fn flight_render_into_gl_render_texture(")
        .nth(1)
        .and_then(|rest| return rest.split("\n}\n").next())
        .expect("the scoped GL render-texture wrapper is emitted");
    assert!(render_into.contains("FfiSdlGlScopedPassScope::enter("));
    assert!(render_into.contains("flight_sdk::render_into_gl_render_texture("));
    let scene2d = generated
        .split("fn flight_render_gl_scene2d(")
        .nth(1)
        .and_then(|rest| return rest.split("\n}\n").next())
        .expect("the GL scene2d draw wrapper is emitted");
    assert!(scene2d.contains("ffi_resolve_sdl_gl_render_call(state, _pass)"));
    let scene3d = generated
        .split("fn flight_render_gl_scene3d(")
        .nth(1)
        .and_then(|rest| return rest.split("\n}\n").next())
        .expect("the GL scene3d draw wrapper is emitted");
    assert!(scene3d.contains("ffi_resolve_sdl_gl_render_call(state, pass)"));

    let graph = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
    for function in [
        "flight_create_sdl_host",
        "flight_get_sdl_host_canvas_capability",
        "flight_create_canvas_host_surfaces",
        "flight_create_canvas_host_surface",
        "flight_get_canvas_host_surface",
        "flight_destroy_canvas_host_surface",
        "flight_get_sdl_host_gl_capability",
        "flight_make_sdl_host_gl_context_current",
        "flight_attach_window_render_context",
        "flight_create_gl_surface",
        "flight_create_gl_surface_from_native_handle",
        "flight_create_wgpu_surface_from_native_handle",
        "flight_destroy_gl_surface",
        "flight_destroy_wgpu_surface",
        "flight_open_shell_external_url",
        "flight_gl_render_infrastructure",
        "flight_create_gl_render_state",
        "flight_with_gl_render_state",
        "flight_with_gl_render_textures",
        "flight_render_into_gl_render_texture",
        "flight_explain_gl_mesh_geometry_uv_sets",
        "flight_explain_gl_scene2d_coverage",
        "flight_explain_gl_scene3d_coverage",
        "flight_register_gl_node_renderer",
        "flight_get_gl_shape_renderer",
        "flight_create_gl_screen_render_target",
        "flight_create_gl_cube_render_target",
        "flight_begin_gl_cube_render_face",
        "flight_end_gl_cube_render_face",
        "flight_begin_gl_effect_pass",
        "flight_end_gl_effect_pass",
        "flight_end_gl_effect_pass_to_target",
        "flight_get_gl_environment_capture_texture",
        "flight_resolve_gl_texture",
        "flight_create_external_gl_texture",
        "flight_register_gl_blend_effect_backdrop",
        "flight_set_gl_effect_velocity_texture",
        "flight_destroy_gl_cube_render_target",
        "flight_clear_gl_render_target",
        "flight_clear_gl_render_target_attachments",
        "flight_prepare_gl_scene_2d_render",
        "flight_begin_gl_render_pass",
        "flight_render_gl_scene2d",
        "flight_end_gl_render_pass",
        "flight_create_canvas_surface_from_native_handle",
        "flight_destroy_canvas_surface",
        "flight_read_sdl_host_canvas_surface_pixels",
        "flight_read_sdl_host_gl_pixels",
        "flight_present_sdl_host_gl",
        "flight_destroy_sdl_host",
        "flight_attach_sdl_host_pointer_input",
        "flight_detach_sdl_host_pointer_input",
        "flight_bitmap_as_texture_source",
        "flight_set_sprite_texture",
    ] {
        assert!(
            graph.lines().any(|line| {
                let fields: Vec<_> = line.split('|').collect();
                matches!(fields.as_slice(), ["function", name, _, "reachable", "-"] if *name == function)
            }),
            "{function} is not reachable with host-sdl",
        );
    }
    assert!(graph.contains(
        "produce|flight_create_gl_surface|Box<flight_sdk::Ref<flight_sdk::GlSurface>>\n"
    ));
}

#[cfg(target_os = "linux")]
#[test]
fn sdl_gl_reference_consumer_compiles_as_strict_c() {
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(env!("OUT_DIR"))
        .get_compiler();
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c_consumer/reference_renderer.c");
    run(
        compiler
            .to_command()
            .args([
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Wpedantic",
                "-Werror",
                "-DFLIGHT_HOST_SDL=1",
                "-fsyntax-only",
                "-I",
                env!("OUT_DIR"),
            ])
            .arg(source),
        "compile the SDL GL reference C program against the generated header",
    );
}

#[cfg(target_os = "linux")]
#[test]
fn sdl_gl_render_consumer_compiles_as_strict_c() {
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(env!("OUT_DIR"))
        .get_compiler();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c_consumer/sdl_gl_render.c");
    let mut command = compiler.to_command();
    command.args([
        "-std=c11",
        "-Wall",
        "-Wextra",
        "-Wpedantic",
        "-Werror",
        "-DFLIGHT_HOST_SDL=1",
        "-fsyntax-only",
        "-I",
        env!("OUT_DIR"),
    ]);
    #[cfg(feature = "native")]
    command.arg("-DFLIGHT_HOST_IMAGE_WGPU=1");
    command.arg(source);
    run(
        &mut command,
        "compile the SDL GL C consumer against the generated header",
    );
}

// The Canvas surface carrier must originate from the production SDL host, remain confined to the
// creator thread, and refuse retained routes after that host is destroyed. This proof deliberately
// needs no pointer automation or screen capture, so a missing desktop helper cannot turn it into a
// skip.
#[cfg(target_os = "linux")]
#[test]
fn sdl_canvas_host_lends_live_surface_routes_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL Canvas C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_canvas_host.c",
        "sdl_canvas_host",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("canvas-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    let output = command
        .output()
        .expect("run the strict-C SDL Canvas consumer under Xvfb");
    std::fs::remove_dir_all(&display_dir).unwrap();
    assert!(
        output.status.success(),
        "SDL Canvas C host proof failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL Canvas host: ok")
    );
}

// Attaches app windows to the SDL host's own window on a private X11 server: only the host's
// handle attaches, a host-owned attachment survives its app window's close, and closing a
// Flight-owned attachment closes the native window.
#[cfg(target_os = "linux")]
#[test]
fn sdl_window_attach_binds_only_the_host_window_through_strict_c() {
    for tool in ["xvfb-run", "timeout", "xdotool"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL window attach C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_window_attach.c",
        "sdl_window_attach",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "window-attach-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .expect("run the strict-C SDL window attach consumer under Xvfb");
    std::fs::remove_dir_all(&display_dir).unwrap();
    assert!(
        output.status.success(),
        "SDL window attach C proof failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL window attach: ok")
    );
}

// Drives a real SDL window on a private X11 server: the C program resizes it, requests fullscreen
// and leaves it, and locks and releases the pointer, each settled from SDL's own window state. The
// fullscreen proof checks that the outcome and the window's size agree, whichever the display chose,
// so it holds with or without a window manager. It runs once on a bare server and once more under
// openbox when that window manager is installed, which also proves maximize and minimize.
#[cfg(target_os = "linux")]
#[test]
fn sdl_window_controls_resize_fullscreen_and_lock_the_pointer_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL window controls C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_window_controls.c",
        "sdl_window_controls",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    run_sdl_window_controls(&executable, false);
    if Command::new("openbox").arg("--version").output().is_ok() {
        run_sdl_window_controls(&executable, true);
    } else {
        eprintln!("SKIP SDL window controls under a window manager: openbox is unavailable");
    }
}

#[cfg(target_os = "linux")]
fn run_sdl_window_controls(executable: &Path, window_manager: bool) {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "window-controls-x11-{}-{window_manager}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let mut command = Command::new("timeout");
    command.args([
        "-k",
        "5s",
        "60s",
        "xvfb-run",
        "-a",
        "-s",
        "-screen 0 1280x720x24",
    ]);
    if window_manager {
        // The window manager must own the display before the window maps.
        command
            .args([
                "sh",
                "-c",
                "openbox & sleep 1; exec \"$0\" --window-manager",
            ])
            .arg(executable);
    } else {
        command.arg(executable);
    }
    let output = command
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .expect("run the strict-C SDL window controls consumer under Xvfb");
    std::fs::remove_dir_all(&display_dir).unwrap();
    assert!(
        output.status.success(),
        "SDL window controls C proof failed (window manager: {window_manager}, {}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL window controls: ok")
    );
}

// Opens the window on a private X11 server and renders through Mesa's software GL driver, so the
// frames the C program checks are the same everywhere.
#[cfg(target_os = "linux")]
#[test]
fn gl_window_renders_by_kind_and_presents_through_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_render.c",
        "sdl_gl_render",
        false,
        false,
        |_| {
            let mut args = vec!["-DFLIGHT_HOST_SDL=1".to_string()];
            #[cfg(feature = "native")]
            args.push("-DFLIGHT_HOST_IMAGE_WGPU=1".to_string());
            args
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-n",
            "244",
            "-e",
            "/dev/stderr",
            "-s",
            "-screen 0 1280x900x24 -nolisten tcp -fbdir .",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    let output = command.output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL C window failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi sdl gl render: ok")
    );
}

// A C caller builds its own GL objects through Flight, records an indexed, scissored, textured
// quad on an explicit custom draw inside a Flight pass, and reads back the replayed frame from a
// private X11 server with Mesa's software GL driver.
#[cfg(target_os = "linux")]
#[test]
fn gl_compressed_texture_is_explained_written_and_sampled_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL compressed texture C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_compressed_texture.c",
        "sdl_gl_compressed_texture",
        false,
        false,
        |_| return vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "compressed-texture-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL compressed texture C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // Mesa's software driver reports BC1 or ASTC, so a skip is a failure of the environment pin.
    let stdout = String::from_utf8_lossy(&output.stdout);
    let last = stdout.lines().last().unwrap_or_default();
    assert!(
        last.starts_with("flight-ffi sdl gl compressed texture: ok"),
        "unexpected last line: {last}"
    );
}

#[test]
fn gl_custom_draw_batch_draws_every_range_with_its_dynamic_offset_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL custom draw batch C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_custom_draw_batch.c",
        "sdl_gl_custom_draw_batch",
        false,
        false,
        |_| return vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "custom-draw-batch-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL custom draw batch C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi sdl gl custom draw batch: ok")
    );
}

#[test]
fn gl_custom_draw_records_and_replays_caller_objects_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL custom draw C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_custom_draw.c",
        "sdl_gl_custom_draw",
        false,
        false,
        |_| return vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "custom-draw-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL custom draw C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi sdl gl custom draw: ok")
    );
}

#[test]
fn gl_custom_sampler_addresses_each_axis_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL custom sampler C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_custom_sampler.c",
        "sdl_gl_custom_sampler",
        false,
        false,
        |_| return vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "custom-sampler-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL custom sampler C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi sdl gl custom sampler: ok")
    );
}

#[test]
fn gl_custom_render_target_draws_into_caller_textures_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL custom render target C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_custom_render_target.c",
        "sdl_gl_custom_render_target",
        false,
        false,
        |_| return vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "custom-render-target-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL custom render target C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi sdl gl custom render target: ok")
    );
}

#[test]
fn gl_texture_readback_and_copy_round_trip_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL texture readback C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_texture_readback.c",
        "sdl_gl_texture_readback",
        false,
        false,
        |_| return vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "texture-readback-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL texture readback C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi sdl gl texture readback: ok")
    );
}

// One strict C scene drawn by the caller on GL and on wgpu: Flight content before and after the
// caller draw, the caller's buffers, texture, sampler, uniform and scissor in between. Each build
// checks its own frame at known pixels; the two frames must then agree pixel for pixel within the
// parity tolerance. The wgpu build includes the header's headless section, so the test needs a build
// that generates both hosts.
#[cfg(all(target_os = "linux", feature = "host-headless"))]
#[test]
fn custom_draw_matches_on_gl_and_wgpu_through_strict_c() {
    const WIDTH: usize = 48;
    const HEIGHT: usize = 32;
    const TOLERANCE: u8 = 2;
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP custom draw parity C consumer: {tool} is unavailable");
            return;
        }
    }
    let work_dir = Path::new(env!("OUT_DIR")).join("flight-ffi-c-custom-draw-parity");
    std::fs::create_dir_all(&work_dir).unwrap();
    let wgpu_frame = work_dir.join("wgpu.rgba");
    let gl_frame = work_dir.join("gl.rgba");
    let _ = std::fs::remove_file(&wgpu_frame);
    let _ = std::fs::remove_file(&gl_frame);

    let Some(output) = z_compile_link_and_run_with_args(
        Library::HostHeadless,
        "custom_draw_parity.c",
        "custom_draw_parity_wgpu",
        false,
        false,
        &[&wgpu_frame],
    ) else {
        return;
    };
    assert!(
        output.status.success(),
        "wgpu custom draw parity C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi custom draw parity: ok"
    );

    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "custom_draw_parity.c",
        "custom_draw_parity_gl",
        false,
        false,
        |_| {
            return vec![
                "-DFLIGHT_HOST_SDL=1".to_string(),
                "-DFLIGHT_PARITY_GL=1".to_string(),
            ];
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "custom-draw-parity-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .arg(&gl_frame)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "GL custom draw parity C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi custom draw parity: ok")
    );

    let gl = std::fs::read(&gl_frame).unwrap();
    let wgpu = std::fs::read(&wgpu_frame).unwrap();
    assert_eq!(
        (gl.len(), wgpu.len()),
        (WIDTH * HEIGHT * 4, WIDTH * HEIGHT * 4)
    );
    let mismatches = (0..WIDTH * HEIGHT)
        .filter(|&index| {
            let (a, b) = (
                &gl[index * 4..index * 4 + 3],
                &wgpu[index * 4..index * 4 + 3],
            );
            return a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > TOLERANCE);
        })
        .map(|index| {
            return format!(
                "({}, {}) gl {:?} wgpu {:?}",
                index % WIDTH,
                index / WIDTH,
                &gl[index * 4..index * 4 + 3],
                &wgpu[index * 4..index * 4 + 3]
            );
        })
        .collect::<Vec<_>>();
    assert!(
        mismatches.is_empty(),
        "{} pixels differ beyond {TOLERANCE}: {:?}",
        mismatches.len(),
        &mismatches[..mismatches.len().min(12)]
    );
}

// One GLSL ES 3.00 custom effect source registered unchanged on GL and on wgpu from strict C, with
// wgpu reflecting its uniform and bitmap layout from the source. The GL build checks every pixel of
// its result against the expected values; the wgpu build checks the reflected layout through the
// bindings accessors and that the same source and uniforms apply and publish a result. Strict C
// cannot read a wgpu effect render texture back, so the real-adapter headless test
// `wgpu_custom_shader_gl_source_test.rs` holds the wgpu pixels to the same expected values. Both
// builds link the native library: the SDL GL host, the headless host and the translator.
#[cfg(all(target_os = "linux", feature = "native"))]
#[test]
fn custom_shader_gl_source_runs_on_gl_and_wgpu_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP custom shader GL source parity C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(output) = z_compile_link_and_run_with_args(
        Library::Native,
        "custom_shader_gl_source_parity.c",
        "custom_shader_gl_source_parity_wgpu",
        false,
        false,
        &[],
    ) else {
        return;
    };
    assert!(
        output.status.success(),
        "wgpu custom shader GL source parity C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "flight-ffi custom shader gl source parity: ok"
    );

    let Some(consumer) = z_compile_and_link(
        Library::Native,
        "custom_shader_gl_source_parity.c",
        "custom_shader_gl_source_parity_gl",
        false,
        false,
        |_| {
            return vec!["-DFLIGHT_PARITY_GL=1".to_string()];
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "custom-shader-gl-source-parity-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "GL custom shader GL source parity C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi custom shader gl source parity: ok")
    );
}

// A gradient fill with no shape rasterizer registered draws nothing; a strict C caller can explain it
// from the command stream beforehand and read the recorded miss and its one Warn entry afterwards.
#[test]
fn gl_shape_fill_without_a_rasterizer_is_explained_and_warned_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL shape fill miss C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_gl_shape_fill_miss.c",
        "sdl_gl_shape_fill_miss",
        false,
        false,
        |_| return vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "shape-fill-miss-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "SDL GL shape fill miss C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    // A private X11 server with Mesa's software driver always offers a GL window, so a skip is a
    // failure of the environment pin, never a pass.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi gl shape fill miss: ok")
    );
}

// The stencil a C caller requests on SDL host options must reach the real window: with it a
// circular vector clip realizes on the default framebuffer, and without it the same host reports
// the missing attachment and suppresses the clipped subtree.
#[cfg(target_os = "linux")]
#[test]
fn sdl_gl_host_creates_the_stencil_c_options_request_through_strict_c() {
    // Mesa's software driver on a private X11 server always offers a stencil-capable GL visual,
    // so a skip is an environment failure, never a pass.
    run_strict_c_sdl_consumer_under_xvfb(
        "sdl_gl_stencil_host",
        "flight-ffi SDL GL stencil host: ok",
    );
}

// Two SDL GL hosts on one caller-owned native event loop each receive only their own window
// events; one closes and is destroyed while the other keeps pumping and presenting known pixels,
// and the loop outlives both windows.
#[cfg(target_os = "linux")]
#[test]
fn sdl_gl_hosts_share_one_native_event_loop_through_strict_c() {
    run_strict_c_sdl_consumer_under_xvfb("sdl_gl_shared_loop", "flight-ffi SDL shared loop: ok");
}

// A raster shape on a half-pixel translation lands on whole display pixels with crisp edges, drawn
// through the canvas shape rasterizer and the GL canvas image host, and its caller-chosen raster scale
// reaches it through the generated accessors.
#[cfg(all(
    target_os = "linux",
    feature = "host-canvas-gl",
    feature = "host-sdl",
    feature = "host-text"
))]
#[test]
fn gl_raster_shape_lands_on_whole_pixels_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL raster shape C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(consumer) = z_compile_and_link(
        Library::HostCanvasGl,
        "sdl_gl_raster_shape.c",
        "sdl_gl_raster_shape",
        false,
        false,
        |_| {
            return [
                "-DFLIGHT_HOST_CANVAS=1",
                "-DFLIGHT_HOST_CANVAS_GL=1",
                "-DFLIGHT_HOST_IMAGE_WGPU=1",
                "-DFLIGHT_HOST_SDL=1",
                "-DFLIGHT_HOST_TEXT=1",
            ]
            .map(str::to_string)
            .to_vec();
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("raster-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and the strict-C GL raster shape consumer");
    assert!(
        output.status.success(),
        "GL raster shape C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi gl raster shape: ok")
    );
}

// An SDL window lends its raw platform handles as a v1 descriptor the X server confirms, and a
// destroyed window lends nothing while its loop is still live.
#[cfg(target_os = "linux")]
#[test]
fn sdl_native_window_lends_its_raw_handles_through_strict_c() {
    run_strict_c_sdl_consumer_under_xvfb(
        "sdl_native_window_descriptor",
        "flight-ffi SDL native window descriptor: ok",
    );
}

// Compiles tests/c_consumer/<name>.c as strict C against the SDL host library and runs it on a
// private X11 server with Mesa's software GL, requiring `expected` as its last line.
#[cfg(target_os = "linux")]
fn run_strict_c_sdl_consumer_under_xvfb(name: &str, expected: &str) {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP {name} C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) =
        z_compile_and_link(library, &format!("{name}.c"), name, false, false, |_| {
            vec!["-DFLIGHT_HOST_SDL=1".to_string()]
        })
    else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("{name}-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            // A consumer can close its last SDL connection and immediately open another.
            // Keep Xvfb from resetting the display between those two host lifetimes.
            "-screen 0 1280x720x24 -nolisten tcp -noreset",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and the strict-C SDL consumer");
    assert!(
        output.status.success(),
        "{name} C consumer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some(expected)
    );
}

// A TriangleBatch drawn by the opt-in GL renderer between two SVG-imported shapes, in Mesa's
// software GL on a private X11 server, lands in draw order with the same known pixels the headless
// WGPU leg checks: its translucent quad composites over its opaque one, and each quad's two
// triangles meet with neither a gap nor a doubled blend along their diagonal.
// The GL leg of the custom-shader batch proof: a CustomShaderMaterial C built and published draws
// through the composed GLSL batch program with its stream and uniform, the vertex hook cannot move
// the quad, and a key with no registered source draws nothing.
#[cfg(target_os = "linux")]
#[test]
fn gl_custom_shader_triangle_batch_draws_stream_and_uniform_through_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL custom shader batch C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "custom_shader_batch_render.c",
        "sdl_gl_custom_shader_batch_render",
        false,
        false,
        |_| {
            return vec!["-DFLIGHT_HOST_SDL=1".to_string()];
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable.parent().unwrap().join(format!(
        "custom-batch-x11-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-n",
            "250",
            "-e",
            "/dev/stderr",
            "-s",
            "-screen 0 1280x900x24 -nolisten tcp -fbdir .",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    let output = command.output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C custom shader batch consumer");
    assert!(
        output.status.success(),
        "SDL GL custom shader batch C proof failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi GL custom shader batch: ok")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn gl_triangle_batch_draws_in_order_between_built_in_nodes_through_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL triangle batch C consumer: {tool} is unavailable");
            return;
        }
    }
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "triangle_batch_render.c",
        "sdl_gl_triangle_batch_render",
        false,
        false,
        |_| {
            return vec!["-DFLIGHT_HOST_SDL=1".to_string()];
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("triangles-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-n",
            "247",
            "-e",
            "/dev/stderr",
            "-s",
            "-screen 0 1280x900x24 -nolisten tcp -fbdir .",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    let output = command.output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C triangle batch consumer");
    assert!(
        output.status.success(),
        "SDL GL triangle batch C proof failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi GL triangle batch: ok")
    );
}

// The surface lifecycle itself needs no pointer automation or frame capture. A real SDL window and
// Mesa's software GL/Vulkan drivers prove both native-handle factories and the WGPU destroy path.
#[cfg(target_os = "linux")]
#[test]
fn sdl_native_surface_lifecycle_runs_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL native surface C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(icd) = super::find_software_vulkan_icd() else {
        eprintln!("SKIP SDL native surface C consumer: Mesa lavapipe is unavailable");
        return;
    };
    let Some(consumer) = z_compile_and_link(
        Library::HostSdl,
        "sdl_native_surface_lifecycle.c",
        "sdl_native_surface_lifecycle",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("surface-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "90s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("VK_DRIVER_FILES", icd)
        .env("WGPU_BACKEND", "vulkan")
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .expect("run the strict-C SDL native surface consumer under Xvfb");
    std::fs::remove_dir_all(&display_dir).unwrap();
    assert!(
        output.status.success(),
        "SDL native surface C proof failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL native surface lifecycle: ok")
    );
}

// The live video source visits two frames through the real SDL GL resolver, then its retained
// external-image handle refuses access after resource and owner teardown. The C object and final
// executable both run with address and undefined-behavior sanitizers.
#[cfg(all(target_os = "linux", feature = "host-sdl", feature = "host-video-gl"))]
#[test]
fn gl_video_renders_two_frames_then_refuses_released_storage_under_sanitizers() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL video C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(consumer) = z_compile_and_link(
        Library::HostVideoGl,
        "sdl_gl_video_host.c",
        "sdl_gl_video_host",
        true,
        false,
        |_| Vec::new(),
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("video-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-n",
            "248",
            "-e",
            "/dev/stderr",
            "-s",
            "-screen 0 1280x900x24 -nolisten tcp -fbdir .",
        ])
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_SHUTDOWN_DBUS_ON_QUIT", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    if let Some(runtimes) = &consumer.sanitizer_runtimes {
        // SDL's dynamically loaded D-Bus/X11 stack retains process-global bookkeeping. Keep
        // ASan's access checks enabled for the released video storage without treating that
        // third-party shutdown allocation as a failure.
        command
            .arg("env")
            .arg(format!("LD_PRELOAD={}", runtimes.join(":")))
            .arg("ASAN_OPTIONS=detect_leaks=0:halt_on_error=1:exitcode=86")
            .arg("UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1");
    }
    command.arg(&executable);
    let output = command.output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C GL video consumer");
    assert!(
        output.status.success(),
        "SDL GL video C proof failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL GL video: ok")
    );
}

// A rich text node and a gradient-filled shape drawn on the SDL GL host from strict C: both
// rasterize into native canvas surfaces, the GL canvas image host lends them to the renderer as live
// external images, and the default framebuffer reads back the glyph in its colour and the
// gradient's two ends.
#[cfg(all(
    target_os = "linux",
    feature = "host-canvas-gl",
    feature = "host-sdl",
    feature = "host-text"
))]
#[test]
fn gl_draws_rich_text_and_gradients_through_the_canvas_image_host_under_sanitizers() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL canvas C consumer: {tool} is unavailable");
            return;
        }
    }
    let text = super::text_fixture::write();
    let Some(consumer) = z_compile_and_link(
        Library::HostCanvasGl,
        "sdl_gl_canvas.c",
        "sdl_gl_canvas",
        true,
        false,
        |_| {
            return [
                "-DFLIGHT_HOST_CANVAS=1",
                "-DFLIGHT_HOST_CANVAS_GL=1",
                "-DFLIGHT_HOST_IMAGE_WGPU=1",
                "-DFLIGHT_HOST_SDL=1",
                "-DFLIGHT_HOST_TEXT=1",
            ]
            .map(str::to_string)
            .to_vec();
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("canvas-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-n",
            "249",
            "-e",
            "/dev/stderr",
            "-s",
            "-screen 0 1280x900x24 -nolisten tcp -fbdir .",
        ])
        .current_dir(&display_dir)
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_SHUTDOWN_DBUS_ON_QUIT", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    if let Some(runtimes) = &consumer.sanitizer_runtimes {
        // SDL's dynamically loaded D-Bus/X11 stack retains process-global bookkeeping, so leak
        // detection stays off while ASan's access checks stay on.
        command
            .arg("env")
            .arg(format!("LD_PRELOAD={}", runtimes.join(":")))
            .arg("ASAN_OPTIONS=detect_leaks=0:halt_on_error=1:exitcode=86")
            .arg("UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1");
    }
    command.arg(&executable).arg(&text.font);
    let output = command.output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C GL canvas consumer");
    assert!(
        output.status.success(),
        "SDL GL canvas C proof failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL GL canvas: ok")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn sdl_gl_reference_renders_and_activates_through_c() {
    for tool in ["xvfb-run", "xdotool", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL GL reference C program: {tool} is unavailable");
            return;
        }
    }
    let Some(consumer) = z_compile_and_link(
        Library::HostSdl,
        "reference_renderer.c",
        "reference_renderer_sdl_gl",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_SDL=1".to_string()],
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let display_dir = executable
        .parent()
        .unwrap()
        .join(format!("reference-x11-{}-{timestamp}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&display_dir)
        .unwrap();
    let initial = display_dir.join("c-sdl-gl-initial.rgba");
    let final_frame = display_dir.join("c-sdl-gl-final.rgba");
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-n",
            "246",
            "-e",
            "/dev/stderr",
            "-s",
            "-screen 0 1280x900x24 -nolisten tcp -fbdir .",
        ])
        .arg(&executable)
        .arg(&initial)
        .arg(&final_frame)
        .current_dir(&display_dir)
        .env("FLIGHT_FFI_PRIVATE_X11", "1")
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("TMPDIR", &display_dir)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    let output = command
        .output()
        .expect("run the SDL GL C reference program");
    assert!(
        output.status.success(),
        "SDL GL C reference failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi C reference SDL GL: ok")
    );
    let initial_bytes = std::fs::read(&initial).unwrap();
    let final_bytes = std::fs::read(&final_frame).unwrap();
    assert_eq!(initial_bytes.len(), 480 * 320 * 4);
    assert_eq!(final_bytes.len(), initial_bytes.len());
    assert_ne!(
        initial_bytes, final_bytes,
        "pointer activation changed no pixels"
    );
    std::fs::remove_dir_all(&display_dir).unwrap();
}

#[cfg(all(target_os = "linux", feature = "native"))]
#[test]
fn sdl_wgpu_shape_rasterizer_dispatches_through_strict_c() {
    for tool in ["xvfb-run", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL WGPU shape rasterizer C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(icd) = super::find_software_vulkan_icd() else {
        eprintln!("SKIP SDL WGPU shape rasterizer C consumer: Mesa lavapipe is unavailable");
        return;
    };
    let Some(consumer) = z_compile_and_link(
        Library::Native,
        "sdl_wgpu_window.c",
        "sdl_wgpu_shape_rasterizer",
        false,
        false,
        |_| {
            vec![
                "-DFLIGHT_HOST_SDL=1".to_string(),
                "-DFLIGHT_HOST_IMAGE_WGPU=1".to_string(),
                "-DFLIGHT_TEST_SHAPE_ONLY=1".to_string(),
            ]
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24",
        ])
        .arg(executable)
        .env("VK_DRIVER_FILES", icd)
        .env("WGPU_BACKEND", "vulkan")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("SDL_PREFERRED_LOCALES", "fr_CA,en_US")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .expect("run the strict-C SDL WGPU shape rasterizer consumer under Xvfb");
    assert!(
        output.status.success(),
        "SDL WGPU C shape rasterizer failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL WGPU shape rasterizer: ok")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn sdl_wgpu_window_renders_and_receives_pointer_through_c() {
    for tool in ["xvfb-run", "xdotool", "xwd", "convert", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP SDL WGPU C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(icd) = super::find_software_vulkan_icd() else {
        eprintln!("SKIP SDL WGPU C consumer: Mesa lavapipe is unavailable");
        return;
    };
    #[cfg(feature = "native")]
    let library = Library::Native;
    #[cfg(not(feature = "native"))]
    let library = Library::HostSdl;
    let Some(consumer) = z_compile_and_link(
        library,
        "sdl_wgpu_window.c",
        "sdl_wgpu_window",
        false,
        false,
        |_| {
            let mut args = vec!["-DFLIGHT_HOST_SDL=1".to_string()];
            #[cfg(feature = "native")]
            args.push("-DFLIGHT_HOST_IMAGE_WGPU=1".to_string());
            args
        },
    ) else {
        return;
    };
    let executable = consumer.executable.canonicalize().unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24",
        ])
        .arg(executable)
        .env("VK_DRIVER_FILES", icd)
        .env("WGPU_BACKEND", "vulkan")
        .env("SDL_VIDEO_DRIVER", "x11")
        .env("SDL_PREFERRED_LOCALES", "fr_CA,en_US")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .expect("run the strict-C SDL WGPU consumer under Xvfb");
    assert!(
        output.status.success(),
        "SDL WGPU C window failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi SDL WGPU window: ok")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn sdl_window_without_renderer_from_strict_c() {
    if Command::new("xdotool").arg("--help").output().is_err() {
        eprintln!("SKIP no-renderer input check because xdotool is unavailable");
        return;
    }
    run_strict_c_sdl_consumer_under_xvfb("native_no_renderer", "flight-ffi no renderer: ok");
}

#[cfg(target_os = "linux")]
#[test]
fn sdl_loop_wait_defers_second_window_input_from_strict_c() {
    if Command::new("xdotool").arg("--help").output().is_err() {
        eprintln!("SKIP shared loop wait because xdotool is unavailable");
        return;
    }
    run_strict_c_sdl_consumer_under_xvfb("native_loop_wait", "flight-ffi native wait: ok");
}
