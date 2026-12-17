use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use flight_ffi_gen::{GenerateConfig, get_cargo_feature_suffix};

#[path = "entity_typed_coverage_census_test.rs"]
mod flight_ffi_entity_typed_coverage_census_test;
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
    std::fs::create_dir_all(&out_dir).unwrap_or_else(|error| {
        panic!(
            "create generated test output {}: {error}",
            out_dir.display()
        )
    });
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../flight-ffi")
        .canonicalize()
        .expect("canonical flight-ffi manifest directory");
    flight_ffi_gen::generate(GenerateConfig {
        manifest_dir,
        out_dir: out_dir.clone(),
        features: enabled_features()
            .into_iter()
            .map(get_cargo_feature_suffix)
            .collect(),
        cargo_directives: false,
        update_signal_inventory: false,
    });
    let generated = GENERATED_FILES
        .iter()
        .map(|name| {
            let content = std::fs::read_to_string(out_dir.join(name))
                .unwrap_or_else(|error| panic!("read generated {name}: {error}"));
            return ((*name).to_string(), content);
        })
        .collect();
    std::fs::remove_dir_all(&out_dir).unwrap_or_else(|error| {
        panic!(
            "remove generated test output {}: {error}",
            out_dir.display()
        )
    });
    return generated;
}

fn enabled_features() -> Vec<&'static str> {
    let mut features = Vec::new();
    if cfg!(feature = "caller-wgpu") {
        features.push("caller-wgpu");
    }
    if cfg!(feature = "gl") {
        features.push("gl");
    }
    if cfg!(feature = "glsl-to-wgsl") {
        features.push("glsl-to-wgsl");
    }
    if cfg!(feature = "native-loop") {
        features.push("native-loop");
    }
    if cfg!(feature = "host-audio-codecs") {
        features.push("host-audio-codecs");
    }
    if cfg!(feature = "host-canvas") {
        features.push("host-canvas");
    }
    if cfg!(feature = "host-canvas-gl") {
        features.push("host-canvas-gl");
    }
    if cfg!(feature = "host-canvas-wgpu") {
        features.push("host-canvas-wgpu");
    }
    if cfg!(feature = "host-headless") {
        features.push("host-headless");
    }
    if cfg!(feature = "host-image-codecs") {
        features.push("host-image-codecs");
    }
    if cfg!(feature = "host-image-wgpu") {
        features.push("host-image-wgpu");
    }
    if cfg!(all(unix, feature = "host-ipc-unix")) {
        features.push("host-ipc-unix");
    }
    if cfg!(feature = "host-media-foundation") {
        features.push("host-media-foundation");
    }
    if cfg!(feature = "host-audiotoolbox") {
        features.push("host-audiotoolbox");
    }
    if cfg!(feature = "host-gstreamer") {
        features.push("host-gstreamer");
    }
    if cfg!(feature = "host-mediacodec") {
        features.push("host-mediacodec");
    }
    if cfg!(feature = "host-videotoolbox") {
        features.push("host-videotoolbox");
    }
    if cfg!(feature = "host-net") {
        features.push("host-net");
    }
    if cfg!(feature = "host-openal") {
        features.push("host-openal");
    }
    if cfg!(feature = "host-platform-native") {
        features.push("host-platform-native");
    }
    if cfg!(feature = "host-shell") {
        features.push("host-shell");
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
    if cfg!(feature = "host-video-gl") {
        features.push("host-video-gl");
    }
    if cfg!(feature = "host-video-wgpu") {
        features.push("host-video-wgpu");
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
