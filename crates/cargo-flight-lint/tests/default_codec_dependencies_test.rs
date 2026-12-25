use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

const CODEC_HOSTS: [&str; 2] = ["flight-host-audio-codecs", "flight-host-video-codecs"];

const WORKSPACE_CRATES: &[&str] = &[
    "flight-audio",
    "flight-buffer",
    "flight-entity",
    "flight-host",
    "flight-host-audio-codecs",
    "flight-host-video-codecs",
    "flight-log",
    "flight-net",
    "flight-resource",
    "flight-signals",
    "flight-stream",
    "flight-video-codec",
];

// This list covers the existing default codec hosts and their normal and build dependencies.
// Review additions and version changes before adding them here. rav1d is pinned with assembly off:
// its `cc` and `nasm-rs` build edges then compile and assemble nothing, which was verified by
// building with failing C compiler and assembler stand-ins on Linux, macOS, Windows and Android
// targets, and its runtime links no shared library beyond the platform C runtime.
const REGISTRY_PACKAGES: &[&str] = &[
    "arrayvec v0.7.9",
    "assert_matches v1.5.0",
    "atomig v0.4.3",
    "atomig-macro v0.4.0",
    "bitflags v2.13.2",
    "bitstream-io v4.10.0",
    "byteorder v1.5.1",
    "cc v1.13.0",
    "cfg-if v1.0.5",
    "find-msvc-tools v0.1.17",
    "flac-codec v1.3.3",
    "futures v0.3.34",
    "futures-channel v0.3.34",
    "futures-core v0.3.34",
    "futures-executor v0.3.34",
    "futures-io v0.3.34",
    "futures-macro v0.3.34",
    "futures-sink v0.3.34",
    "futures-task v0.3.34",
    "futures-util v0.3.34",
    "getrandom v0.4.4",
    "heck v0.5.0",
    "hound v3.5.1",
    "jobserver v0.1.35",
    "lewton v0.10.2",
    "libc v0.2.191",
    "lock_api v0.4.14",
    "log v0.4.35",
    "matroska-demuxer v0.8.2",
    "md5 v0.8.1",
    "memchr v2.8.4",
    "nanomp3 v0.2.0",
    "nanomp3-core v0.2.0",
    "nasm-rs v0.3.2",
    "no_std_io2 v0.9.4",
    "ogg v0.8.0",
    "opus-pure v0.2.6",
    "parking_lot v0.12.5",
    "parking_lot_core v0.9.12",
    "paste v1.0.15",
    "pin-project-lite v0.2.19",
    "proc-macro2 v1.0.107",
    "quote v1.0.47",
    "r-efi v7.2.0",
    "rav1d v1.1.0",
    "raw-cpuid v11.6.0",
    "redox_syscall v0.5.18",
    "rustversion v1.0.23",
    "scopeguard v1.2.0",
    "shlex v2.0.1",
    "slab v0.4.12",
    "smallvec v1.16.6",
    "strum v0.26.3",
    "strum_macros v0.26.4",
    "syn v2.0.119",
    "syn v3.0.10",
    "tinyvec v1.13.3",
    "to_method v1.1.0",
    "unicode-ident v1.0.27",
    "vp8-decoder v0.1.3",
    "vp9dec v0.2.0",
    "windows-link v0.2.1",
    "zerocopy v0.7.35",
    "zerocopy-derive v0.7.35",
];

fn is_allowed(workspace_crates: &Path, package: &str) -> bool {
    let package = package.strip_suffix(" (proc-macro)").unwrap_or(package);
    if REGISTRY_PACKAGES.contains(&package) {
        return true;
    }
    let Some((id, directory)) = package.split_once(" (") else {
        return false;
    };
    let Some(directory) = directory.strip_suffix(')') else {
        return false;
    };
    let Some((name, _)) = id.split_once(' ') else {
        return false;
    };
    return WORKSPACE_CRATES.contains(&name)
        && fs::canonicalize(directory)
            .ok()
            .zip(fs::canonicalize(workspace_crates.join(name)).ok())
            .is_some_and(|(actual, expected)| actual == expected);
}

#[test]
fn default_codec_hosts_use_only_reviewed_dependencies() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace_crates = directory.parent().expect("the crate lives in crates/");
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(directory)
        // `--target all` resolves every platform's dependencies, which needs each one's manifest. A
        // build fetches only the building platform's packages, so this cannot run offline.
        // The repeat marker is matched as plain text below, so colour forced by the caller's environment
        // (as CI sets it) must not reach this output.
        .args([
            "tree",
            "--color",
            "never",
            "--locked",
            "--target",
            "all",
            "--edges",
            "normal,build",
            "--prefix",
            "none",
            "--format",
            "{p}",
        ])
        .args(CODEC_HOSTS.into_iter().flat_map(|host| ["--package", host]))
        .output()
        .expect("run cargo tree for the default codec hosts");
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr),
    );

    let tree = String::from_utf8(output.stdout).expect("cargo tree prints UTF-8");
    let packages: BTreeSet<_> = tree
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.strip_suffix(" (*)").unwrap_or(line))
        .collect();
    for host in CODEC_HOSTS {
        assert!(
            packages
                .iter()
                .any(|package| package.starts_with(&format!("{host} v"))),
            "cargo tree did not include {host}",
        );
    }
    let unexpected: Vec<_> = packages
        .into_iter()
        .filter(|package| !is_allowed(workspace_crates, package))
        .collect();
    assert!(
        unexpected.is_empty(),
        "unreviewed default codec dependencies: {unexpected:?}"
    );
}
