//! The winit C consumer needs its own X11 server and an installed software adapter.

#[cfg(target_os = "linux")]
use super::{Library, find_software_vulkan_icd, run, z_compile_and_link};
#[cfg(target_os = "linux")]
use std::os::unix::fs::DirBuilderExt;
#[cfg(target_os = "linux")]
use std::path::Path;
#[cfg(target_os = "linux")]
use std::process::Command;

#[test]
fn winit_lent_carriers_make_the_window_sequence_reachable() {
    let graph = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
    for function in [
        "flight_create_winit_host",
        "flight_pump_winit_host",
        "flight_enable_winit_host_screen_copy",
        "flight_set_winit_host_cursor",
        "flight_request_window_attention",
        "flight_attach_window_visibility",
        "flight_attach_window_drop_file",
        "flight_attach_window_focus",
        "flight_lock_app_input_pointer",
        "flight_exit_app_input_pointer_lock",
        "flight_attach_window_state",
        "flight_set_window_icon_pixels",
        "flight_get_screen_display_modes",
        "flight_set_window_exclusive_fullscreen",
        "flight_set_input_text_candidate_rectangle",
        "flight_set_input_cursor_position",
        "flight_request_app_window_fullscreen",
        "flight_exit_app_window_fullscreen",
        "flight_start_app_loop",
        "flight_get_app_locale",
        "flight_get_app_preferred_system_languages",
        "flight_get_app_system_locale",
        "flight_get_winit_host_power_capabilities",
        "flight_get_winit_host_power_keep_awake_capability",
        "flight_is_power_keep_awake_active",
        "flight_open_shell_external_url",
        "flight_attach_gamepad_input",
        "flight_attach_pointer_input",
        "flight_create_wgpu_surface_from_native_handle",
        "flight_destroy_wgpu_surface",
        "flight_create_wgpu_render_state",
        "flight_create_wgpu_screen_render_target",
        "flight_begin_wgpu_render_pass",
        "flight_render_wgpu_scene2d",
        "flight_end_wgpu_render_pass",
        "flight_submit_wgpu_frame",
    ] {
        assert!(
            graph.lines().any(|line| {
                let fields: Vec<_> = line.split('|').collect();
                matches!(fields.as_slice(), ["function", name, _, "reachable", "-"] if *name == function)
            }),
            "{function} is not reachable with host-winit",
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn winit_window_consumer_compiles_as_strict_c() {
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(env!("OUT_DIR"))
        .get_compiler();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c_consumer/winit_window.c");
    run(
        compiler
            .to_command()
            .args([
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Wpedantic",
                "-Werror",
                "-DFLIGHT_HOST_WINIT=1",
                "-fsyntax-only",
                "-I",
                env!("OUT_DIR"),
            ])
            .arg(source),
        "compile the winit C consumer against the generated header",
    );
}

#[cfg(target_os = "linux")]
#[test]
fn wgpu_reference_consumer_compiles_as_strict_c() {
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
                "-DFLIGHT_HOST_WINIT=1",
                "-fsyntax-only",
                "-I",
                env!("OUT_DIR"),
            ])
            .arg(source),
        "compile the wgpu reference C program against the generated header",
    );
}

#[cfg(target_os = "linux")]
#[test]
fn wgpu_window_presents_and_delivers_input_through_c() {
    run_winit_window_consumer(false);
}

#[cfg(target_os = "linux")]
#[test]
fn wgpu_window_runs_the_blocking_loop_through_c() {
    run_winit_window_consumer(true);
}

#[cfg(target_os = "linux")]
#[test]
fn wgpu_reference_renders_and_activates_through_c() {
    for tool in ["xvfb-run", "xdotool", "xwd", "convert", "timeout"] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP wgpu reference C program: {tool} is unavailable");
            return;
        }
    }
    let Some(icd) = find_software_vulkan_icd() else {
        eprintln!("SKIP wgpu reference C program: Mesa lavapipe is unavailable");
        return;
    };
    let Some(consumer) = z_compile_and_link(
        Library::HostWinit,
        "reference_renderer.c",
        "reference_renderer_wgpu",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_WINIT=1".to_string()],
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
    let initial = display_dir.join("c-wgpu-initial.rgba");
    let final_frame = display_dir.join("c-wgpu-final.rgba");
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "5s",
            "60s",
            "xvfb-run",
            "-a",
            "-n",
            "245",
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
        .env("TMPDIR", &display_dir)
        .env("VK_DRIVER_FILES", &icd)
        .env("VK_ICD_FILENAMES", &icd)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    let output = command.output().expect("run the wgpu C reference program");
    assert!(
        output.status.success(),
        "wgpu C reference failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi C reference wgpu: ok")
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

#[cfg(target_os = "linux")]
fn run_winit_window_consumer(blocking: bool) {
    let tools: &[&str] = if blocking {
        &["xvfb-run", "timeout"]
    } else {
        &["xvfb-run", "xdotool", "xwd", "convert", "timeout"]
    };
    for tool in tools {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP wgpu window C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(icd) = find_software_vulkan_icd() else {
        eprintln!("SKIP wgpu window C consumer: Mesa lavapipe is unavailable");
        return;
    };
    let Some(consumer) = z_compile_and_link(
        Library::HostWinit,
        "winit_window.c",
        "winit_window",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_WINIT=1".to_string()],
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
            "243",
            "-e",
            "/dev/stderr",
            "-s",
            "-screen 0 1280x900x24 -nolisten tcp -fbdir .",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("FLIGHT_FFI_PRIVATE_X11", "1")
        .env("LANGUAGE", "fr_CA:fr")
        .env("LC_ALL", "en_US.UTF-8")
        .env("TMPDIR", &display_dir)
        .env("VK_DRIVER_FILES", &icd)
        .env("VK_ICD_FILENAMES", &icd)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("FLIGHT_FFI_WINIT_BLOCKING");
    if blocking {
        command.env("FLIGHT_FFI_WINIT_BLOCKING", "1");
    }
    let output = command.output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and strict C consumer");
    assert!(
        output.status.success(),
        "wgpu C window failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    let expected = if blocking {
        "flight-ffi wgpu window blocking run: ok"
    } else {
        "flight-ffi wgpu window: ok"
    };
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some(expected)
    );
}

// Two winit windows share one caller-owned native event loop: a real window-manager close request
// ends only the window it names, and the other keeps rendering until it closes too.
#[cfg(target_os = "linux")]
#[test]
fn winit_windows_share_one_native_event_loop_through_strict_c() {
    run_native_loop_consumer("winit_shared_loop", "flight-ffi winit shared loop: ok");
}

// A winit native window draws and presents through the canonical render target it lends to C.
#[cfg(target_os = "linux")]
#[test]
fn winit_native_window_renders_through_its_render_target_from_strict_c() {
    run_native_loop_consumer(
        "winit_native_window_render",
        "flight-ffi winit native render: ok",
    );
}

// Runs one strict-C native-loop consumer on a private X11 server with Mesa lavapipe. The timeout
// bounds a hung frame acquisition so it fails instead of stalling the suite.
#[cfg(target_os = "linux")]
fn run_native_loop_consumer(name: &str, expected: &str) {
    run_native_loop_consumer_with(
        Library::HostWinit,
        &["-DFLIGHT_HOST_WINIT=1"],
        name,
        expected,
    );
}

// A winit window lends its raw platform handles through a v1 descriptor that the X server confirms
// and that round-trips into a caller-WGPU presenter drawing a known colour.
#[cfg(all(target_os = "linux", feature = "caller-wgpu"))]
#[test]
fn winit_native_window_lends_its_raw_handles_to_caller_wgpu_from_strict_c() {
    run_native_loop_consumer_with(
        Library::HostWinitCallerWgpu,
        &["-DFLIGHT_CALLER_WGPU=1", "-DFLIGHT_HOST_WINIT=1"],
        "native_window_descriptor",
        "flight-ffi native window descriptor: ok",
    );
}

#[cfg(target_os = "linux")]
fn run_native_loop_consumer_with(library: Library, defines: &[&str], name: &str, expected: &str) {
    for tool in [
        "xvfb-run", "xdotool", "xwd", "convert", "python3", "timeout",
    ] {
        if Command::new(tool).arg("--help").output().is_err() {
            eprintln!("SKIP {name} C consumer: {tool} is unavailable");
            return;
        }
    }
    let Some(icd) = find_software_vulkan_icd() else {
        eprintln!("SKIP {name} C consumer: Mesa lavapipe is unavailable");
        return;
    };
    let Some(consumer) =
        z_compile_and_link(library, &format!("{name}.c"), name, false, false, |_| {
            defines.iter().map(|define| define.to_string()).collect()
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
    let close_script = display_dir.join("close_window.py");
    std::fs::write(&close_script, X11_CLOSE_REQUEST).unwrap();
    let output = Command::new("timeout")
        .args([
            "-k",
            "5s",
            "90s",
            "xvfb-run",
            "-a",
            "-s",
            "-screen 0 1280x720x24 -nolisten tcp",
        ])
        .arg(&executable)
        .current_dir(&display_dir)
        .env("FLIGHT_FFI_X11_CLOSE", &close_script)
        .env("TMPDIR", &display_dir)
        .env("VK_DRIVER_FILES", &icd)
        .env("VK_ICD_FILENAMES", &icd)
        .env("XDG_RUNTIME_DIR", &display_dir)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output();
    std::fs::remove_dir_all(&display_dir).unwrap();
    let output = output.expect("start private X11 and the strict-C native-loop consumer");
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

// Sends WM_PROTOCOLS / WM_DELETE_WINDOW to the one X11 window titled argv[1].
#[cfg(target_os = "linux")]
const X11_CLOSE_REQUEST: &str = r#"
import ctypes, subprocess, sys
found = subprocess.run(["xdotool", "search", "--name", "^" + sys.argv[1] + "$"],
                       capture_output=True, text=True, check=True).stdout.split()
assert len(found) == 1, found
x11 = ctypes.cdll.LoadLibrary("libX11.so.6")
x11.XOpenDisplay.restype = ctypes.c_void_p
x11.XInternAtom.restype = ctypes.c_ulong
x11.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
x11.XFlush.argtypes = [ctypes.c_void_p]
x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
class ClientMessage(ctypes.Structure):
    _fields_ = [("type", ctypes.c_int), ("serial", ctypes.c_ulong), ("send_event", ctypes.c_int),
                ("display", ctypes.c_void_p), ("window", ctypes.c_ulong),
                ("message_type", ctypes.c_ulong), ("format", ctypes.c_int),
                ("data", ctypes.c_long * 5)]
class XEvent(ctypes.Union):
    _fields_ = [("xclient", ClientMessage), ("pad", ctypes.c_long * 24)]
x11.XSendEvent.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_long,
                           ctypes.POINTER(XEvent)]
display = x11.XOpenDisplay(None)
window = int(found[0])
event = XEvent()
event.xclient.type = 33
event.xclient.window = window
event.xclient.message_type = x11.XInternAtom(display, b"WM_PROTOCOLS", 0)
event.xclient.format = 32
event.xclient.data[0] = x11.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
assert x11.XSendEvent(display, window, 0, 0, ctypes.byref(event)) != 0
x11.XFlush(display)
x11.XCloseDisplay(display)
"#;

#[cfg(target_os = "linux")]
#[test]
fn winit_window_without_renderer_from_strict_c() {
    run_native_loop_consumer("native_no_renderer", "flight-ffi no renderer: ok");
}

#[cfg(target_os = "linux")]
#[test]
fn winit_loop_wait_defers_second_window_input_from_strict_c() {
    if Command::new("xdotool").arg("--help").output().is_err() {
        eprintln!("SKIP shared loop wait because xdotool is unavailable");
        return;
    }
    run_native_loop_consumer("native_loop_wait", "flight-ffi native wait: ok");
}
