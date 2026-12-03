//! `flight-ffi-gen`: writes the flight-ffi generated files — wrappers, header, census, residual
//! and reachability — for one feature set or every supported one, without compiling them.
//!
//! ```text
//! flight-ffi-gen --out <dir> [--features <a,b>] [--manifest-dir <dir>] [--update-signal-inventory]
//! flight-ffi-gen --all --out <dir> [--jobs <n>] [--manifest-dir <dir>]
//! ```
//!
//! `--features` takes flight-ffi feature names and expands them through its `[features]` table as
//! Cargo does, so `native` also enables each host it bundles. `--all` writes the default set to
//! `<dir>/default` and each declared feature alone to `<dir>/<feature>`, running `--jobs` sets
//! (default 4) at once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use flight_ffi_gen::{GenerateConfig, generate, get_cargo_feature_suffix};

// Every enabled feature: the named ones plus everything they enable, transitively, through
// flight-ffi's `[features]` table. `dep:` entries and `crate/feature` entries are dependency
// switches, not flight-ffi features.
fn expand_features(
    named: &[String],
    declared: &BTreeMap<String, Vec<String>>,
) -> Result<BTreeSet<String>, String> {
    let mut enabled = BTreeSet::new();
    let mut pending: Vec<String> = named.to_vec();
    while let Some(feature) = pending.pop() {
        let Some(enables) = declared.get(&feature) else {
            return Err(format!("flight-ffi declares no feature {feature}"));
        };
        if !enabled.insert(feature) {
            continue;
        }
        pending.extend(
            enables
                .iter()
                .filter(|entry| return !entry.starts_with("dep:") && !entry.contains('/'))
                .cloned(),
        );
    }
    return Ok(enabled);
}

// Runs each feature set in its own process, `jobs` at a time: the generator keeps process-wide
// scan state, so one process generates once, and each set writes only its own directory.
fn generate_all_feature_sets(
    out_dir: &Path,
    manifest_dir: &Path,
    declared: &BTreeMap<String, Vec<String>>,
    jobs: usize,
) -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!("flight-ffi-gen: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut pending: Vec<Option<&String>> = std::iter::once(None)
        .chain(declared.keys().map(Some))
        .collect();
    pending.reverse();
    let mut running: Vec<(String, std::process::Child)> = Vec::new();
    let mut failed = Vec::new();
    while !pending.is_empty() || !running.is_empty() {
        while running.len() < jobs.max(1)
            && let Some(feature) = pending.pop()
        {
            let name = feature.map_or("default", String::as_str).to_string();
            let mut command = Command::new(&exe);
            command
                .arg("--out")
                .arg(out_dir.join(&name))
                .arg("--manifest-dir")
                .arg(manifest_dir);
            if let Some(feature) = feature {
                command.arg("--features").arg(feature);
            }
            match command.spawn() {
                Ok(child) => running.push((name, child)),
                Err(_) => failed.push(name),
            }
        }
        // The oldest set finishes first often enough; waiting on it keeps the loop free of polling.
        let (name, mut child) = running.remove(0);
        match child.wait() {
            Ok(status) if status.success() => {}
            Ok(_) | Err(_) => failed.push(name),
        }
    }
    if failed.is_empty() {
        return ExitCode::SUCCESS;
    }
    failed.sort();
    eprintln!("flight-ffi-gen: failed feature sets: {}", failed.join(", "));
    return ExitCode::FAILURE;
}

// flight-lint: allow(hidden-state) the clock only times the run for its report; it never reaches
// the generated files.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out_dir: Option<PathBuf> = None;
    let mut manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../flight-ffi");
    let mut features: Vec<String> = Vec::new();
    let mut all = false;
    // Each generation holds the parsed SDK, about 1.5 GB, so `--all` runs a few sets at a time.
    let mut jobs = 4;
    let mut update_signal_inventory = false;
    let mut index = 0;
    while index < args.len() {
        let value = args.get(index + 1);
        match (args[index].as_str(), value) {
            ("--out", Some(value)) => {
                out_dir = Some(PathBuf::from(value));
                index += 1;
            }
            ("--manifest-dir", Some(value)) => {
                manifest_dir = PathBuf::from(value);
                index += 1;
            }
            ("--features", Some(value)) => {
                features.extend(
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|feature| return !feature.is_empty())
                        .map(str::to_string),
                );
                index += 1;
            }
            ("--jobs", Some(value)) => {
                let Ok(value) = value.parse() else {
                    eprintln!("flight-ffi-gen: --jobs takes a number, not {value}");
                    return ExitCode::from(2);
                };
                jobs = value;
                index += 1;
            }
            ("--all", _) => all = true,
            ("--update-signal-inventory", _) => update_signal_inventory = true,
            (arg, _) => {
                eprintln!("flight-ffi-gen: unexpected argument {arg}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }
    let Some(out_dir) = out_dir else {
        eprintln!("flight-ffi-gen: --out <dir> is required");
        return ExitCode::from(2);
    };
    let manifest_dir = match manifest_dir.canonicalize() {
        Ok(dir) => dir,
        Err(error) => {
            eprintln!(
                "flight-ffi-gen: manifest dir {}: {error}",
                manifest_dir.display()
            );
            return ExitCode::from(2);
        }
    };
    let declared = match read_declared_features(&manifest_dir) {
        Ok(declared) => declared,
        Err(error) => {
            eprintln!("flight-ffi-gen: {error}");
            return ExitCode::from(2);
        }
    };
    if all {
        return generate_all_feature_sets(&out_dir, &manifest_dir, &declared, jobs);
    }
    let enabled = match expand_features(&features, &declared) {
        Ok(enabled) => enabled,
        Err(error) => {
            eprintln!("flight-ffi-gen: {error}");
            return ExitCode::from(2);
        }
    };
    if let Err(error) = std::fs::create_dir_all(&out_dir) {
        eprintln!("flight-ffi-gen: {}: {error}", out_dir.display());
        return ExitCode::FAILURE;
    }
    let started = Instant::now();
    generate(GenerateConfig {
        manifest_dir,
        out_dir: out_dir.clone(),
        features: enabled
            .iter()
            .map(|feature| return get_cargo_feature_suffix(feature))
            .collect(),
        cargo_directives: false,
        update_signal_inventory,
    });
    eprintln!(
        "flight-ffi-gen: [{}] -> {} in {:.1}s",
        enabled.iter().cloned().collect::<Vec<_>>().join(","),
        out_dir.display(),
        started.elapsed().as_secs_f64()
    );
    return ExitCode::SUCCESS;
}

// flight-ffi's `[features]` table: each feature name and the entries it enables.
fn read_declared_features(manifest_dir: &Path) -> Result<BTreeMap<String, Vec<String>>, String> {
    let path = manifest_dir.join("Cargo.toml");
    let manifest = std::fs::read_to_string(&path)
        .map_err(|error| return format!("{}: {error}", path.display()))?;
    let mut in_features = false;
    let mut table = String::new();
    for line in manifest.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') && !line.starts_with("[\"") {
            in_features = line == "[features]";
            continue;
        }
        if in_features {
            table.push_str(line);
            table.push(' ');
        }
    }
    let mut declared = BTreeMap::new();
    let mut rest = table.as_str();
    while let Some((name, after)) = rest.split_once('=') {
        let Some(open) = after.find('[') else {
            return Err(format!("{}: unreadable [features] table", path.display()));
        };
        let Some(close) = after.find(']') else {
            return Err(format!("{}: unreadable [features] table", path.display()));
        };
        let enables = after[open + 1..close]
            .split(',')
            .map(|entry| return entry.trim().trim_matches('"').to_string())
            .filter(|entry| return !entry.is_empty())
            .collect();
        declared.insert(name.trim().to_string(), enables);
        rest = &after[close + 1..];
    }
    return Ok(declared);
}
