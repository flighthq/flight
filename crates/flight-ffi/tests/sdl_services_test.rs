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
    // Use configured names with spaces so guessing $HOME/Desktop or Documents cannot pass.
    #[cfg(target_os = "linux")]
    std::fs::write(
        root.join("user-dirs.dirs"),
        "XDG_DESKTOP_DIR=\"/tmp/Flight Work Area\"\nXDG_DOCUMENTS_DIR=\"/tmp/Flight My Files\"\n",
    )
    .unwrap();
    let result = Command::new(&consumer.executable)
        .arg(root.canonicalize().unwrap())
        .env("XDG_CONFIG_HOME", &root)
        .env("SDL_PREFERRED_LOCALES", "fr_CA,en_US")
        .env("SDL_AUDIO_DRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEO_DRIVER", "dummy")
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
fn sdl_service_gamepad_rumble_consumer_compiles_as_strict_c() {
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(env!("OUT_DIR"))
        .get_compiler();
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c_consumer/sdl_services_gamepad.c");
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
        "compile the SDL gamepad rumble consumer against the generated header",
    );
}

// C reaches the service's rumble through its lent capability token and the stock input functions; a
// virtual gamepad's rumble callback records the exact motor values SDL received.
#[test]
fn sdl_service_gamepad_rumble_reaches_a_virtual_pad_from_c() {
    let Some(consumer) = z_compile_and_link(
        Library::HostSdlServices,
        "sdl_services_gamepad.c",
        "sdl_services_gamepad",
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
        "sdl-gamepad-storage-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    let result = Command::new(&consumer.executable)
        .arg(root.canonicalize().unwrap())
        .env("SDL_AUDIO_DRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEO_DRIVER", "dummy")
        .env("SDL_VIDEODRIVER", "dummy")
        .output();
    std::fs::remove_dir_all(root).unwrap();
    let result = result.unwrap();
    assert!(
        result.status.success(),
        "SDL gamepad rumble C consumer failed: {}",
        String::from_utf8_lossy(&result.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "flight-ffi sdl gamepad rumble: ok"
    );
}

#[test]
fn sdl_service_power_consumer_compiles_as_strict_c() {
    let compiler = cc::Build::new()
        .cargo_metadata(false)
        .target(env!("FLIGHT_FFI_TARGET"))
        .host(env!("FLIGHT_FFI_HOST"))
        .opt_level(0)
        .debug(false)
        .out_dir(env!("OUT_DIR"))
        .get_compiler();
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c_consumer/sdl_services_power.c");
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
        "compile the SDL service keep-awake consumer against the generated header",
    );
}

// C reaches windowless keep-awake through the service's lent token and the stock power functions;
// two coexisting service owners each keep their own hold on SDL's process-wide screen-saver switch.
#[test]
fn sdl_service_power_keep_awake_holds_per_owner_from_c() {
    let Some(consumer) = z_compile_and_link(
        Library::HostSdlServices,
        "sdl_services_power.c",
        "sdl_services_power",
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
        "sdl-power-storage-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    let mut command = Command::new(&consumer.executable);
    command
        .arg(root.canonicalize().unwrap())
        .env("SDL_AUDIO_DRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEO_DRIVER", "dummy")
        .env("SDL_VIDEODRIVER", "dummy")
        .env_remove("SDL_VIDEO_ALLOW_SCREENSAVER");
    let default = command.output();
    let suspended = command.env("SDL_VIDEO_ALLOW_SCREENSAVER", "0").output();
    std::fs::remove_dir_all(root).unwrap();
    for (case, result) in [("default", default), ("suspended", suspended)] {
        let result = result.unwrap();
        assert!(
            result.status.success(),
            "SDL service keep-awake C consumer failed ({case}): {}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr),
        );
        assert_eq!(
            String::from_utf8_lossy(&result.stdout).trim(),
            "flight-ffi sdl service keep-awake: ok"
        );
    }
}

// The open-file dialog runs through SDL's zenity driver. A `zenity` script first on PATH stands in for
// the user: it reports a zenity version and prints the chosen file's absolute path, exactly the
// output the real program gives SDL. The handle C reads back is the one the SDL host built from it.
#[test]
fn sdl_open_file_dialog_hands_c_a_host_issued_file_handle() {
    let Some(consumer) = z_compile_and_link(
        Library::HostSdlServices,
        "sdl_file_dialog_host.c",
        "sdl_file_dialog_host",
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
        "sdl-file-dialog-{}-{timestamp}",
        std::process::id()
    ));
    let storage = root.join("storage");
    let bin = root.join("bin");
    std::fs::create_dir_all(&storage).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    let picked = root.canonicalize().unwrap().join("picked file.txt");
    std::fs::write(&picked, "chosen through the host").unwrap();
    let zenity = bin.join("zenity");
    std::fs::write(
        &zenity,
        r#"#!/bin/sh
if [ "$1" = --version ]; then echo 3.44.0; exit 0; fi
mode=open
while [ "$#" -gt 0 ]; do
    case "$1" in
        --directory) mode=directory ;;
        --save) mode=save ;;
        --title) shift; title=$1 ;;
        --filename) shift; location=$1 ;;
    esac
    shift
done
case "$mode:$title:$location" in
    "open:Read files:$FLIGHT_START"|"save:Write file:$FLIGHT_START/new file.txt") echo "$FLIGHT_PICKED_FILE" ;;
    "directory:Pick folder:$FLIGHT_START/") echo "$FLIGHT_START" ;;
    *) exit 2 ;;
esac
"#,
    )
    .unwrap();
    let mut permissions = std::fs::metadata(&zenity).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    std::fs::set_permissions(&zenity, permissions).unwrap();
    let path = format!(
        "{}:{}",
        bin.canonicalize().unwrap().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let result = Command::new(&consumer.executable)
        .arg(storage.canonicalize().unwrap())
        .arg(&picked)
        .env("SDL_AUDIO_DRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEO_DRIVER", "dummy")
        .env("SDL_VIDEODRIVER", "dummy")
        .env("SDL_FILE_DIALOG_DRIVER", "zenity")
        .env("FLIGHT_PICKED_FILE", &picked)
        .env("FLIGHT_START", storage.canonicalize().unwrap())
        .env("PATH", path)
        .output();
    std::fs::remove_dir_all(root).unwrap();
    let result = result.unwrap();
    assert!(
        result.status.success(),
        "SDL file dialog C consumer failed: {}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "flight-ffi SDL file dialog host: ok"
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
        .env("SDL_AUDIO_DRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEO_DRIVER", "dummy")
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

#[test]
fn sdl_services_asset_library_registers_a_c_manifest_of_descriptor_copies() {
    let Some(consumer) = z_compile_and_link(
        Library::HostSdlServices,
        "sdl_services_asset_manifest.c",
        "sdl_services_asset_manifest",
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
        "sdl-service-manifest-{}-{timestamp}",
        std::process::id()
    ));
    std::fs::create_dir(&root).unwrap();
    let result = Command::new(&consumer.executable)
        .arg(root.canonicalize().unwrap())
        .env("SDL_AUDIO_DRIVER", "dummy")
        .env("SDL_AUDIODRIVER", "dummy")
        .env("SDL_VIDEO_DRIVER", "dummy")
        .env("SDL_VIDEODRIVER", "dummy")
        .output();
    std::fs::remove_dir_all(root).unwrap();
    let result = result.unwrap();
    assert!(
        result.status.success(),
        "SDL services asset manifest C consumer failed: {}",
        String::from_utf8_lossy(&result.stderr),
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "flight-ffi SDL asset manifest: ok"
    );
}
