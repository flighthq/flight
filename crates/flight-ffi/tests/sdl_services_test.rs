//! Strict-C tests for the SDL service owner, using SDL's dummy audio and video drivers.

use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{Library, run, z_compile_and_link};

#[test]
fn sdl_services_consumer_compiles_as_strict_c() {
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(env!("OUT_DIR"))
        .get_compiler();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c_consumer/sdl_services.c");
    run(
        compiler
            .to_command()
            .args([
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Wpedantic",
                "-Werror",
                "-DFLIGHT_HOST_SDL_SERVICES=1",
                "-fsyntax-only",
                "-I",
                env!("OUT_DIR"),
            ])
            .arg(source),
        "compile the SDL services consumer against the generated header",
    );
}

#[test]
fn sdl_services_consumer_preserves_clipboard_completion_and_lifetimes() {
    let Some(consumer) = z_compile_and_link(
        Library::HostSdlServices,
        "sdl_services.c",
        "sdl_services",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_SDL_SERVICES=1".to_string()],
    ) else {
        return;
    };
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = consumer.executable.parent().unwrap().join(format!(
        "sdl-service-storage-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    let result = Command::new(&consumer.executable)
        .arg(root.canonicalize().unwrap())
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEODRIVER", "dummy")
        .output();
    std::fs::remove_dir_all(root).unwrap();
    let result = result.unwrap();
    assert!(
        result.status.success(),
        "SDL services C consumer failed: {}",
        String::from_utf8_lossy(&result.stderr),
    );
}

#[test]
fn sdl_services_lend_spawn_to_a_c_byte_loader_that_reaches_resident_through_the_pump() {
    let Some(consumer) = z_compile_and_link(
        Library::HostSdlServices,
        "sdl_services_asset_loader.c",
        "sdl_services_asset_loader",
        false,
        false,
        |_| vec!["-DFLIGHT_HOST_SDL_SERVICES=1".to_string()],
    ) else {
        return;
    };
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = consumer.executable.parent().unwrap().join(format!(
        "sdl-service-assets-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    let result = Command::new(&consumer.executable)
        .arg(root.canonicalize().unwrap())
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEODRIVER", "dummy")
        .output();
    std::fs::remove_dir_all(root).unwrap();
    let result = result.unwrap();
    assert!(
        result.status.success(),
        "SDL services asset loader C consumer failed: {}",
        String::from_utf8_lossy(&result.stderr),
    );
}
