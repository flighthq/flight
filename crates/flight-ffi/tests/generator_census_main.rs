use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "opaque_handle_census_test.rs"]
mod flight_ffi_opaque_handle_census_test;
#[path = "reachability_census_test.rs"]
mod flight_ffi_reachability_census_test;
#[path = "residual_skip_census_test.rs"]
mod flight_ffi_residual_skip_census_test;
#[path = "root_census_test.rs"]
mod flight_ffi_root_census_test;

const GENERATED_FILES: &[&str] = &[
    "ffi_generated.rs",
    "ffi_reachability_baseline.tsv",
    "ffi_reachability_graph.tsv",
    "ffi_root_census.tsv",
    "ffi_root_census_residual.tsv",
    "ffi_stats.txt",
    "flight_ffi.h",
];

fn generated(name: &str) -> &'static str {
    static GENERATED: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    return GENERATED
        .get_or_init(generate)
        .get(name)
        .unwrap_or_else(|| panic!("generator test requested unknown output {name}"));
}

fn generate() -> BTreeMap<String, String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before Unix epoch")
        .as_nanos();
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "flight-ffi-gen-census-{}-{nonce}",
        std::process::id()
    ));
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../flight-ffi");
    let mut command = Command::new(env!("CARGO_BIN_EXE_flight-ffi-gen"));
    command
        .arg("--out")
        .arg(&out_dir)
        .arg("--manifest-dir")
        .arg(manifest_dir);
    let features = enabled_features();
    if !features.is_empty() {
        command.arg("--features").arg(features.join(","));
    }
    let output = command.output().expect("run flight-ffi-gen");
    assert!(
        output.status.success(),
        "flight-ffi-gen failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let generated = GENERATED_FILES
        .iter()
        .map(|name| {
            let content = std::fs::read_to_string(out_dir.join(name))
                .unwrap_or_else(|error| panic!("read generated {name}: {error}"));
            return ((*name).to_string(), content);
        })
        .collect();
    std::fs::remove_dir_all(&out_dir)
        .unwrap_or_else(|error| panic!("remove generated test output {}: {error}", out_dir.display()));
    return generated;
}

fn enabled_features() -> Vec<&'static str> {
    let mut features = Vec::new();
    if cfg!(feature = "host-audio-codecs") {
        features.push("host-audio-codecs");
    }
    if cfg!(feature = "host-headless") {
        features.push("host-headless");
    }
    if cfg!(feature = "host-image-codecs") {
        features.push("host-image-codecs");
    }
    if cfg!(feature = "host-net") {
        features.push("host-net");
    }
    if cfg!(feature = "host-sdl") {
        features.push("host-sdl");
    }
    if cfg!(feature = "host-sdl-services") {
        features.push("host-sdl-services");
    }
    if cfg!(feature = "host-text") {
        features.push("host-text");
    }
    if cfg!(feature = "host-winit") {
        features.push("host-winit");
    }
    if cfg!(feature = "native") {
        features.push("native");
    }
    if cfg!(feature = "stand-in-wgpu-host") {
        features.push("stand-in-wgpu-host");
    }
    return features;
}
