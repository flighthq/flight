//! The winit C consumer needs its own X11 server and an installed software adapter.

use super::{Library, find_software_vulkan_icd, run, z_compile_and_link};
use std::process::Command;

#[test]
fn wgpu_window_presents_and_delivers_input_through_c() {
    for tool in ["xvfb-run", "xdotool", "xwd", "convert", "timeout"] {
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
    let mut command = Command::new("timeout");
    command
        .args(["60s", "xvfb-run", "-a", "-s", "-screen 0 1280x900x24"])
        .arg(&consumer.executable)
        .env("FLIGHT_FFI_PRIVATE_X11", "1")
        .env("VK_DRIVER_FILES", &icd)
        .env("VK_ICD_FILENAMES", &icd)
        .env_remove("WAYLAND_DISPLAY");
    let output = run(&mut command, "present a wgpu window from strict C");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().last(),
        Some("flight-ffi wgpu window: ok")
    );
}
