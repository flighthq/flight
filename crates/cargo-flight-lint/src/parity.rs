//! Rust/TypeScript parity: every crate paired with its TS package and compared by `conform`,
//! plus the crates and packages with no counterpart. A difference is either declared by design,
//! with a reason, or backlog. Declarations come from the conform markers in the crate sources
//! (`allow(conform-*)`, `conform-skip`) and from `parity-declarations.txt`, which holds the rules
//! for whole categories and the crates and packages that have no counterpart by design.
//!
//! The ratchet compares against a base revision instead of a committed baseline: it analyzes the
//! base's sources with this same code and fails only on undeclared differences whose identity the
//! base did not have. Closing a difference therefore never edits a baseline.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use crate::conform::{Difference, DifferenceKind, compare_crate, ts_src_for};
use crate::model::{LINT_CRATE, display_path};

/// The declarations file, relative to the workspace root.
pub const DECLARATIONS_PATH: &str = "crates/cargo-flight-lint/parity-declarations.txt";

/// Whether a package's committed generated TypeScript matches a fresh generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Freshness {
    /// The package has no `generate:check` script.
    NotGenerated,
    /// Freshness was not checked in this run.
    Unchecked,
    Current,
    /// Generation succeeded but differs from what is committed.
    Stale,
    /// Generation itself failed; the first error line.
    Failing(String),
}

/// What a declaration applies to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclarationTarget {
    /// A crate with no TS package by design.
    Crate(String),
    /// A package with no crate by design.
    Package(String),
    /// Every difference of `kind` in crates matching `crate_glob` whose name matches `name_glob`.
    Rule {
        kind: DifferenceKind,
        crate_glob: String,
        name_glob: String,
    },
}

pub struct Declaration {
    pub target: DeclarationTarget,
    pub reason: String,
    pub line: usize,
}

/// A crate and its TS package, compared.
pub struct Pair {
    pub crate_name: String,
    pub package: String,
    pub rust_functions: usize,
    pub ts_functions: usize,
    pub differences: Vec<Difference>,
    pub generated: Freshness,
}

/// A crate or package with no counterpart.
pub struct Unpaired {
    /// `crate` or `package`.
    pub side: &'static str,
    pub name: String,
    pub declared: Option<String>,
    pub generated: Freshness,
}

pub struct Analysis {
    pub pairs: Vec<Pair>,
    pub unpaired: Vec<Unpaired>,
    /// Declarations that matched nothing, by line.
    pub unused_declarations: Vec<usize>,
}

/// An undeclared difference the base revision did not have.
pub struct NewDifference {
    pub identity: String,
    pub location: String,
    pub message: String,
}

/// Pairs every crate under `<root>/crates` with its package under `<root>/<ts_dir>`, compares
/// each pair, and applies `declarations`. `root` empty means the current directory.
pub fn analyze(root: &Path, ts_dir: &Path, declarations: &[Declaration]) -> Analysis {
    let ts_root = root.join(ts_dir);
    let mut used: HashSet<usize> = HashSet::new();
    let mut pairs = Vec::new();
    let mut unpaired = Vec::new();
    let mut paired_packages: HashSet<String> = HashSet::new();
    for crate_name in crate_names(root) {
        let Some(ts_src) = ts_src_for(&ts_root, &crate_name, false) else {
            unpaired.push(Unpaired {
                side: "crate",
                declared: declared_unpaired(declarations, &mut used, true, &crate_name),
                name: crate_name,
                generated: Freshness::NotGenerated,
            });
            continue;
        };
        let package = package_of(&ts_root, &ts_src);
        paired_packages.insert(package.clone());
        let comparison = compare_crate(root, &crate_name, &ts_src);
        let mut differences = comparison.differences;
        for d in &mut differences {
            if d.declared.is_none() {
                d.declared = declared_by_rule(declarations, &mut used, &crate_name, d);
            }
        }
        pairs.push(Pair {
            generated: generated_default(&ts_root.join(&package)),
            crate_name,
            package,
            rust_functions: comparison.rust_functions,
            ts_functions: comparison.ts_functions,
            differences,
        });
    }
    for package in package_names(&ts_root) {
        if paired_packages.contains(&package) {
            continue;
        }
        unpaired.push(Unpaired {
            side: "package",
            declared: declared_unpaired(declarations, &mut used, false, &package),
            generated: generated_default(&ts_root.join(&package)),
            name: package,
        });
    }
    let unused_declarations = declarations
        .iter()
        .map(|d| d.line)
        .filter(|line| !used.contains(line))
        .collect();
    return Analysis {
        pairs,
        unpaired,
        unused_declarations,
    };
}

/// Checks every generated package's freshness with its own `generate:check` script, `jobs` at
/// a time, from the current directory. Unpaired packages are checked too.
pub fn check_generated(analysis: &mut Analysis, ts_dir: &Path, jobs: usize) {
    let mut targets: Vec<String> = Vec::new();
    for p in &analysis.pairs {
        if p.generated == Freshness::Unchecked {
            targets.push(p.package.clone());
        }
    }
    for u in &analysis.unpaired {
        if u.side == "package" && u.generated == Freshness::Unchecked {
            targets.push(u.name.clone());
        }
    }
    let results = run_generate_checks(ts_dir, &targets, jobs);
    for p in &mut analysis.pairs {
        if let Some(g) = results.get(&p.package) {
            p.generated = g.clone();
        }
    }
    for u in &mut analysis.unpaired {
        if u.side == "package"
            && let Some(g) = results.get(&u.name)
        {
            u.generated = g.clone();
        }
    }
}

/// Every checked generated package that is not current, by name, with its state: stale output
/// or a generator failure.
pub fn not_current_packages(analysis: &Analysis) -> Vec<(String, Freshness)> {
    let mut out: Vec<(String, Freshness)> = analysis
        .pairs
        .iter()
        .map(|p| (p.package.clone(), p.generated.clone()))
        .chain(
            analysis
                .unpaired
                .iter()
                .filter(|u| u.side == "package")
                .map(|u| (u.name.clone(), u.generated.clone())),
        )
        .filter(|(_, g)| matches!(g, Freshness::Stale | Freshness::Failing(_)))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    return out;
}

/// One line per package from `not_current_packages`.
pub fn print_not_current(packages: &[(String, Freshness)]) {
    for (name, state) in packages {
        eprintln!("{}: {}", name, generated_text(state));
    }
}

/// Every difference's identity, declared or not, including unpaired crates and packages.
pub fn difference_identities(analysis: &Analysis) -> HashSet<String> {
    let mut out = HashSet::new();
    for p in &analysis.pairs {
        for d in &p.differences {
            out.insert(identity(&p.crate_name, d));
        }
    }
    for u in &analysis.unpaired {
        out.insert(unpaired_identity(u));
    }
    return out;
}

/// The identity of a difference: what differs, never where in the file it sits, so moving or
/// reformatting a function keeps it. A signature identity carries both parameter lists, so a
/// function that diverges differently is a new difference.
pub fn identity(crate_name: &str, d: &Difference) -> String {
    let name = match d.kind {
        DifferenceKind::MissingRust => crate::conform::normalize(&d.name),
        _ => d.name.clone(),
    };
    return format!(
        "{}\t{}\t{}\t{}",
        kind_name(d.kind),
        crate_name,
        name,
        d.detail
    )
    .trim_end()
    .to_string();
}

pub fn kind_name(kind: DifferenceKind) -> &'static str {
    return match kind {
        DifferenceKind::MissingTs => "missing-ts",
        DifferenceKind::MissingRust => "missing-rust",
        DifferenceKind::Signature => "signature",
        DifferenceKind::Array => "array",
    };
}

/// Reads the declarations file. A malformed line or a declaration without a reason is an error.
pub fn parse_declarations(text: &str) -> Result<Vec<Declaration>, String> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let content = raw.trim();
        if content.is_empty() || content.starts_with('#') {
            continue;
        }
        let Some((head, reason)) = content.split_once('|') else {
            return Err(format!(
                "line {}: expected `<declaration> | <reason>`",
                line
            ));
        };
        let reason = reason.trim().to_string();
        if reason.is_empty() {
            return Err(format!("line {}: a declaration needs a reason", line));
        }
        let words: Vec<&str> = head.split_whitespace().collect();
        let target = match words.as_slice() {
            ["crate", name] => DeclarationTarget::Crate(name.to_string()),
            ["package", name] => DeclarationTarget::Package(name.to_string()),
            ["rule", kind, crate_glob, name_glob] => DeclarationTarget::Rule {
                kind: parse_kind(kind).ok_or_else(|| {
                    format!(
                        "line {}: unknown kind `{}` (missing-ts, missing-rust, signature, array)",
                        line, kind
                    )
                })?,
                crate_glob: crate_glob.to_string(),
                name_glob: name_glob.to_string(),
            },
            _ => {
                return Err(format!(
                    "line {}: expected `crate <name>`, `package <name>` or `rule <kind> <crate-glob> <name-glob>`",
                    line
                ));
            }
        };
        out.push(Declaration {
            target,
            reason,
            line,
        });
    }
    return Ok(out);
}

/// Undeclared differences at `root` whose identity `base` did not have. `base` holds every
/// difference of the base revision, declared or not: removing a declaration turns an existing
/// difference back into backlog, not into a new one.
pub fn new_differences(analysis: &Analysis, base: &HashSet<String>) -> Vec<NewDifference> {
    let mut out = Vec::new();
    for p in &analysis.pairs {
        for d in &p.differences {
            if d.declared.is_some() {
                continue;
            }
            let id = identity(&p.crate_name, d);
            if base.contains(&id) {
                continue;
            }
            out.push(NewDifference {
                identity: id,
                location: if d.line == 0 {
                    display_path(&d.file)
                } else {
                    format!("{}:{}", display_path(&d.file), d.line)
                },
                message: format!("[{}] {}", d.kind.rule(), d.message),
            });
        }
    }
    for u in &analysis.unpaired {
        if u.declared.is_some() {
            continue;
        }
        let id = unpaired_identity(u);
        if base.contains(&id) {
            continue;
        }
        out.push(NewDifference {
            identity: id,
            location: if u.side == "crate" {
                format!("crates/{}", u.name)
            } else {
                u.name.clone()
            },
            message: format!(
                "{} `{}` has no {} counterpart",
                u.side,
                u.name,
                if u.side == "crate" { "TS" } else { "Rust" }
            ),
        });
    }
    out.sort_by(|a, b| a.identity.cmp(&b.identity));
    return out;
}

/// Prints the full difference list of one pair, or of one unpaired crate or package.
pub fn print_detail(analysis: &Analysis, name: &str) -> bool {
    let bare = name.strip_prefix("flight-").unwrap_or(name);
    for p in &analysis.pairs {
        if p.crate_name != name && p.package != bare {
            continue;
        }
        println!(
            "{} <-> {}: {} Rust, {} TS public functions; generated: {}",
            p.crate_name,
            p.package,
            p.rust_functions,
            p.ts_functions,
            generated_text(&p.generated)
        );
        let mut sorted: Vec<&Difference> = p.differences.iter().collect();
        sorted.sort_by(|a, b| {
            (a.declared.is_some(), a.kind, &a.name).cmp(&(b.declared.is_some(), b.kind, &b.name))
        });
        for d in sorted {
            let status = match &d.declared {
                Some(reason) => format!("declared: {}", reason),
                None => String::from("BACKLOG"),
            };
            let location = if d.line == 0 {
                display_path(&d.file)
            } else {
                format!("{}:{}", display_path(&d.file), d.line)
            };
            let detail = if d.detail.is_empty() {
                String::new()
            } else {
                format!(" {}", d.detail)
            };
            println!(
                "  {:<12} {}{}  [{}]  {}",
                kind_name(d.kind),
                d.name,
                detail,
                location,
                status
            );
        }
        return true;
    }
    for u in &analysis.unpaired {
        if u.name == name || u.name == bare {
            println!(
                "{} {}: no counterpart; {}; generated: {}",
                u.side,
                u.name,
                match &u.declared {
                    Some(reason) => format!("declared: {}", reason),
                    None => String::from("BACKLOG (undeclared)"),
                },
                generated_text(&u.generated)
            );
            return true;
        }
    }
    return false;
}

/// Declared reasons across every pair, most used first, with how many differences each covers.
pub fn print_reasons(analysis: &Analysis) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for p in &analysis.pairs {
        for d in &p.differences {
            if let Some(reason) = &d.declared {
                *counts.entry(reason.clone()).or_default() += 1;
            }
        }
    }
    for u in &analysis.unpaired {
        if let Some(reason) = &u.declared {
            *counts.entry(reason.clone()).or_default() += 1;
        }
    }
    let mut sorted: Vec<(String, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (reason, count) in sorted {
        println!("{:>6}  {}", count, reason);
    }
}

/// One line per pair, then the unpaired crates and packages, then the summary line.
pub fn print_report(analysis: &Analysis) {
    println!(
        "Rust/TypeScript parity. Difference columns are `backlog (declared)`; backlog is undeclared."
    );
    println!(
        "{:<36} {:<24} {:>5} {:>5}  {:<13} {:<13} {:<13} {:<11} generated",
        "crate", "package", "rust", "ts", "missing-ts", "missing-rust", "signature", "array"
    );
    let mut totals = [(0usize, 0usize); 4];
    let mut declared_total = 0;
    for p in &analysis.pairs {
        let mut counts = [(0usize, 0usize); 4];
        for d in &p.differences {
            let slot = &mut counts[kind_index(d.kind)];
            if d.declared.is_some() {
                slot.1 += 1;
                declared_total += 1;
            } else {
                slot.0 += 1;
            }
        }
        for k in 0..4 {
            totals[k].0 += counts[k].0;
            totals[k].1 += counts[k].1;
        }
        let cell = |c: (usize, usize)| format!("{} ({})", c.0, c.1);
        println!(
            "{:<36} {:<24} {:>5} {:>5}  {:<13} {:<13} {:<13} {:<11} {}",
            p.crate_name,
            p.package,
            p.rust_functions,
            p.ts_functions,
            cell(counts[0]),
            cell(counts[1]),
            cell(counts[2]),
            cell(counts[3]),
            generated_text(&p.generated)
        );
    }
    println!();
    let mut unpaired_counts = [(0usize, 0usize); 2];
    for u in &analysis.unpaired {
        let slot = &mut unpaired_counts[usize::from(u.side == "package")];
        let status = match &u.declared {
            Some(reason) => {
                slot.1 += 1;
                format!("declared: {}", reason)
            }
            None => {
                slot.0 += 1;
                String::from("BACKLOG (undeclared)")
            }
        };
        let generated = match &u.generated {
            Freshness::NotGenerated => String::new(),
            g => format!(" [generated: {}]", generated_text(g)),
        };
        println!(
            "{} {} has no {} counterpart: {}{}",
            u.side,
            u.name,
            if u.side == "crate" { "TS" } else { "Rust" },
            status,
            generated
        );
    }
    let mut generated = BTreeMap::<&str, usize>::new();
    for g in analysis
        .pairs
        .iter()
        .map(|p| &p.generated)
        .chain(analysis.unpaired.iter().map(|u| &u.generated))
    {
        let key = match g {
            Freshness::NotGenerated => continue,
            Freshness::Unchecked => "unchecked",
            Freshness::Current => "current",
            Freshness::Stale => "stale",
            Freshness::Failing(_) => "failing",
        };
        *generated.entry(key).or_default() += 1;
    }
    let backlog: usize = totals.iter().map(|t| t.0).sum();
    println!();
    println!(
        "summary: {} pairs; backlog {} (missing-ts {}, missing-rust {}, signature {}, array {}); declared {}; crates without TS: {} declared, {} backlog; packages without Rust: {} declared, {} backlog; generated packages: {}",
        analysis.pairs.len(),
        backlog,
        totals[0].0,
        totals[1].0,
        totals[2].0,
        totals[3].0,
        declared_total,
        unpaired_counts[0].1,
        unpaired_counts[0].0,
        unpaired_counts[1].1,
        unpaired_counts[1].0,
        generated
            .iter()
            .map(|(k, v)| format!("{} {}", v, k))
            .collect::<Vec<_>>()
            .join(", ")
    );
    if !analysis.unused_declarations.is_empty() {
        println!(
            "unused declarations in {} at line(s) {}: they match nothing and can be removed",
            DECLARATIONS_PATH,
            analysis
                .unused_declarations
                .iter()
                .map(|l| l.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

/// Every undeclared difference, one per line: the backlog.
pub fn print_undeclared(analysis: &Analysis) {
    for p in &analysis.pairs {
        for d in &p.differences {
            if d.declared.is_none() {
                println!("{}", identity(&p.crate_name, d));
            }
        }
    }
    for u in &analysis.unpaired {
        if u.declared.is_none() {
            println!("{}", unpaired_identity(u));
        }
    }
}

/// Extracts the sources the analysis reads at `revision` into `dir`, via `git archive`.
pub fn extract_revision(
    repo: &Path,
    revision: &str,
    ts_dir: &Path,
    dir: &Path,
) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
    let ts = display_path(ts_dir);
    let mut archive = Command::new("git")
        .arg("-C")
        .arg(repo_dir(repo))
        .args(["archive", "--format=tar", revision, "--"])
        .arg(":(glob)crates/*/Cargo.toml")
        .arg(":(glob)crates/*/src/**")
        .arg(format!(":(glob){}/*/package.json", ts))
        .arg(format!(":(glob){}/*/src/**", ts))
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git archive: {}", e))?;
    let stdout = archive.stdout.take().expect("piped stdout");
    let status = Command::new("tar")
        .arg("-x")
        .arg("-C")
        .arg(dir)
        .stdin(stdout)
        .status()
        .map_err(|e| format!("tar: {}", e))?;
    let archived = archive.wait().map_err(|e| format!("git archive: {}", e))?;
    if !archived.success() || !status.success() {
        return Err(format!(
            "could not extract {} into {}",
            revision,
            dir.display()
        ));
    }
    return Ok(());
}

/// `git merge-base HEAD <revision>` in `repo`.
pub fn merge_base(repo: &Path, revision: &str) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_dir(repo))
        .args(["merge-base", "HEAD", revision])
        .output()
        .map_err(|e| format!("git merge-base: {}", e))?;
    if !output.status.success() {
        return Err(format!(
            "git merge-base HEAD {}: {}",
            revision,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    return Ok(String::from_utf8_lossy(&output.stdout).trim().to_string());
}

fn crate_names(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join("crates"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().join("Cargo.toml").is_file())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n != LINT_CRATE)
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    return names;
}

fn declared_by_rule(
    declarations: &[Declaration],
    used: &mut HashSet<usize>,
    crate_name: &str,
    d: &Difference,
) -> Option<String> {
    for decl in declarations {
        if let DeclarationTarget::Rule {
            kind,
            crate_glob,
            name_glob,
        } = &decl.target
            && *kind == d.kind
            && glob_matches(crate_glob, crate_name)
            && glob_matches(name_glob, &d.name)
        {
            used.insert(decl.line);
            return Some(decl.reason.clone());
        }
    }
    return None;
}

fn declared_unpaired(
    declarations: &[Declaration],
    used: &mut HashSet<usize>,
    is_crate: bool,
    name: &str,
) -> Option<String> {
    for decl in declarations {
        let matches = match &decl.target {
            DeclarationTarget::Crate(c) => is_crate && c == name,
            DeclarationTarget::Package(p) => !is_crate && p == name,
            DeclarationTarget::Rule { .. } => false,
        };
        if matches {
            used.insert(decl.line);
            return Some(decl.reason.clone());
        }
    }
    return None;
}

fn generated_default(package_dir: &Path) -> Freshness {
    let manifest = fs::read_to_string(package_dir.join("package.json")).unwrap_or_default();
    if manifest.contains("\"generate:check\"") {
        return Freshness::Unchecked;
    }
    return Freshness::NotGenerated;
}

fn generated_text(g: &Freshness) -> String {
    return match g {
        Freshness::NotGenerated => String::from("-"),
        Freshness::Unchecked => String::from("unchecked"),
        Freshness::Current => String::from("current"),
        Freshness::Stale => String::from("STALE"),
        Freshness::Failing(message) => format!("FAILING: {}", message),
    };
}

/// `*` matches any run of characters; everything else matches itself.
pub fn glob_matches(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == text;
    }
    let mut rest = text;
    let last = parts.len() - 1;
    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            let Some(r) = rest.strip_prefix(part) else {
                return false;
            };
            rest = r;
        } else if i == last {
            return rest.ends_with(part);
        } else {
            let Some(pos) = rest.find(part) else {
                return false;
            };
            rest = &rest[pos + part.len()..];
        }
    }
    return true;
}

fn kind_index(kind: DifferenceKind) -> usize {
    return match kind {
        DifferenceKind::MissingTs => 0,
        DifferenceKind::MissingRust => 1,
        DifferenceKind::Signature => 2,
        DifferenceKind::Array => 3,
    };
}

fn package_names(ts_root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(ts_root)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().join("package.json").is_file())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    return names;
}

// The package directory name a TS source path belongs to: the first component under `ts_root`.
fn package_of(ts_root: &Path, ts_src: &Path) -> String {
    return ts_src
        .strip_prefix(ts_root)
        .ok()
        .and_then(|rel| rel.components().next())
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .unwrap_or_default();
}

fn parse_kind(text: &str) -> Option<DifferenceKind> {
    return match text {
        "missing-ts" => Some(DifferenceKind::MissingTs),
        "missing-rust" => Some(DifferenceKind::MissingRust),
        "signature" => Some(DifferenceKind::Signature),
        "array" => Some(DifferenceKind::Array),
        _ => None,
    };
}

fn repo_dir(repo: &Path) -> PathBuf {
    if repo.as_os_str().is_empty() {
        return PathBuf::from(".");
    }
    return repo.to_owned();
}

fn run_generate_checks(
    ts_dir: &Path,
    packages: &[String],
    jobs: usize,
) -> BTreeMap<String, Freshness> {
    // Build the compiler once so parallel checks do not queue on Cargo's build lock.
    let _ = Command::new("cargo")
        .args(["build", "--quiet", "--package", "flight-compiler"])
        .status();
    let queue = Mutex::new(packages.to_vec());
    let results = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs.max(1) {
            scope.spawn(|| {
                loop {
                    let Some(package) = queue.lock().unwrap().pop() else {
                        return;
                    };
                    let state = generate_check(ts_dir, &package);
                    eprint!(".");
                    let _ = std::io::stderr().flush();
                    results.lock().unwrap().insert(package, state);
                }
            });
        }
    });
    eprintln!();
    return results.into_inner().unwrap();
}

fn generate_check(ts_dir: &Path, package: &str) -> Freshness {
    let output = Command::new("npm")
        .args(["run", "-s", "generate:check", "--workspace"])
        .arg(ts_dir.join(package))
        .output();
    let Ok(output) = output else {
        return Freshness::Failing(String::from("could not run npm"));
    };
    if output.status.success() {
        return Freshness::Current;
    }
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if text.contains("generated output is stale") || text.contains(" is stale") {
        return Freshness::Stale;
    }
    let first = text
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("Error:") || l.starts_with("error:"))
        .unwrap_or("generation failed")
        .chars()
        .take(160)
        .collect();
    return Freshness::Failing(first);
}

fn unpaired_identity(u: &Unpaired) -> String {
    return format!("unpaired-{}\t{}", u.side, u.name);
}

#[cfg(test)]
mod tests {
    use super::*;

    // A throwaway workspace with one crate and its package, committed as the base revision.
    struct Workspace {
        root: PathBuf,
    }

    impl Workspace {
        fn new(name: &str) -> Workspace {
            let root =
                std::env::temp_dir().join(format!("flight-parity-{}-{}", name, std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            let w = Workspace { root };
            w.git(&["init", "-q"]);
            w.git(&["config", "user.email", "parity@test"]);
            w.git(&["config", "user.name", "parity"]);
            w.git(&["config", "commit.gpgsign", "false"]);
            w.write(
                "crates/flight-demo/Cargo.toml",
                "[package]\nname = \"flight-demo\"\n",
            );
            w.write("packages/demo/package.json", "{}\n");
            return w;
        }

        fn analyze(&self, declarations: &str) -> Analysis {
            let declarations = parse_declarations(declarations).unwrap();
            return analyze(&self.root, Path::new("packages"), &declarations);
        }

        fn commit(&self) -> String {
            self.git(&["add", "-A"]);
            self.git(&["commit", "-q", "-m", "c"]);
            return self.git(&["rev-parse", "HEAD"]);
        }

        fn git(&self, args: &[&str]) -> String {
            let out = Command::new("git")
                .arg("-C")
                .arg(&self.root)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {:?}: {:?}", args, out);
            return String::from_utf8_lossy(&out.stdout).trim().to_string();
        }

        // The undeclared differences HEAD adds over the merge base with `base`, as the ratchet
        // computes them: the base analyzed from a `git archive` of its sources.
        fn ratchet(&self, base: &str, declarations: &str) -> Vec<String> {
            let merge = merge_base(&self.root, base).unwrap();
            let dir = self.root.with_extension("base");
            let _ = fs::remove_dir_all(&dir);
            extract_revision(&self.root, &merge, Path::new("packages"), &dir).unwrap();
            let base_analysis = analyze(&dir, Path::new("packages"), &[]);
            fs::remove_dir_all(&dir).unwrap();
            let head = self.analyze(declarations);
            return new_differences(&head, &difference_identities(&base_analysis))
                .into_iter()
                .map(|n| n.identity)
                .collect();
        }

        fn write(&self, path: &str, text: &str) {
            let p = self.root.join(path);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
    }

    impl Drop for Workspace {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    const RUST_BASE: &str =
        "pub fn get_demo_width(demo: &Demo) -> f64 { return 0.0; }\npub fn old_gap() {}\n";
    const TS_BASE: &str = "export function getDemoWidth(demo: Demo): number { return 0; }\nexport function oldTsGap(): void {}\n";

    fn base_workspace(name: &str) -> (Workspace, String) {
        let w = Workspace::new(name);
        w.write("crates/flight-demo/src/lib.rs", RUST_BASE);
        w.write("packages/demo/src/index.ts", TS_BASE);
        let base = w.commit();
        return (w, base);
    }

    #[test]
    fn analysis_pairs_counts_and_declares() {
        let (w, _) = base_workspace("analysis");
        w.write("crates/flight-native/Cargo.toml", "[package]\n");
        w.write(
            "packages/web/package.json",
            "{\"scripts\":{\"generate:check\":\"x\"}}\n",
        );
        let a = w.analyze(
            "crate flight-native | a native host\nrule missing-ts flight-* old_* | legacy helpers\npackage nothing | unused\n",
        );
        assert_eq!(a.pairs.len(), 1);
        let p = &a.pairs[0];
        assert_eq!((p.rust_functions, p.ts_functions), (2, 2));
        let kinds: Vec<(&str, &str, bool)> = p
            .differences
            .iter()
            .map(|d| (kind_name(d.kind), d.name.as_str(), d.declared.is_some()))
            .collect();
        assert_eq!(
            kinds,
            vec![
                ("missing-rust", "oldTsGap", false),
                ("missing-ts", "old_gap", true)
            ]
        );
        let unpaired: Vec<(&str, &str, bool)> = a
            .unpaired
            .iter()
            .map(|u| (u.side, u.name.as_str(), u.declared.is_some()))
            .collect();
        assert_eq!(
            unpaired,
            vec![("crate", "flight-native", true), ("package", "web", false)]
        );
        assert_eq!(a.unpaired[1].generated, Freshness::Unchecked);
        assert_eq!(a.unused_declarations, vec![3]);
    }

    #[test]
    fn closing_a_gap_needs_no_baseline_change() {
        let (w, base) = base_workspace("closing");
        w.write(
            "packages/demo/src/index.ts",
            &format!("{}export function oldGap(): void {{}}\n", TS_BASE),
        );
        w.write(
            "crates/flight-demo/src/lib.rs",
            &format!("{}pub fn old_ts_gap() {{}}\n", RUST_BASE),
        );
        assert!(w.ratchet(&base, "").is_empty());
        assert!(w.analyze("").pairs[0].differences.is_empty());
        // Only the sources changed: there is no baseline for the commit to touch.
        w.git(&["add", "-A"]);
        let changed = w.git(&["diff", "--cached", "--name-only"]);
        let files: Vec<&str> = changed.lines().collect();
        assert_eq!(
            files,
            vec![
                "crates/flight-demo/src/lib.rs",
                "packages/demo/src/index.ts"
            ]
        );
    }

    #[test]
    fn declared_new_differences_pass() {
        let (w, base) = base_workspace("declared");
        w.write(
            "crates/flight-demo/src/lib.rs",
            &format!(
                "{}// flight-lint: allow(conform-extra) native only\npub fn native_only() {{}}\npub fn demo_to_str() {{}}\n",
                RUST_BASE
            ),
        );
        w.write("crates/flight-host/Cargo.toml", "[package]\n");
        let declarations =
            "rule missing-ts * *_to_str | enum string helper\ncrate flight-host | native host\n";
        assert!(w.ratchet(&base, declarations).is_empty());
        assert_eq!(
            w.ratchet(&base, ""),
            vec![
                "missing-ts\tflight-demo\tdemo_to_str".to_string(),
                "unpaired-crate\tflight-host".to_string(),
            ]
        );
    }

    #[test]
    fn declarations_parse_and_refuse_missing_reasons() {
        let d = parse_declarations(
            "# comment\n\ncrate flight-ffi | the C layer\nrule signature flight-* get_* | out first\n",
        )
        .unwrap();
        assert_eq!(d.len(), 2);
        assert_eq!(
            d[0].target,
            DeclarationTarget::Crate("flight-ffi".to_string())
        );
        assert_eq!(d[0].line, 3);
        assert_eq!(
            d[1].target,
            DeclarationTarget::Rule {
                kind: DifferenceKind::Signature,
                crate_glob: "flight-*".to_string(),
                name_glob: "get_*".to_string(),
            }
        );
        assert!(parse_declarations("crate flight-ffi |   \n").is_err());
        assert!(parse_declarations("crate flight-ffi\n").is_err());
        assert!(parse_declarations("rule sideways * * | x\n").is_err());
    }

    #[test]
    fn freshness_lists_stale_and_failing_packages() {
        let pair = |package: &str, generated: Freshness| Pair {
            crate_name: format!("flight-{}", package),
            package: package.to_string(),
            rust_functions: 0,
            ts_functions: 0,
            differences: Vec::new(),
            generated,
        };
        let analysis = Analysis {
            pairs: vec![
                pair("stale", Freshness::Stale),
                pair("current", Freshness::Current),
                pair("failing", Freshness::Failing(String::from("error: x"))),
                pair("plain", Freshness::NotGenerated),
                pair("skipped", Freshness::Unchecked),
            ],
            unpaired: vec![Unpaired {
                side: "package",
                name: String::from("classes"),
                declared: None,
                generated: Freshness::Stale,
            }],
            unused_declarations: Vec::new(),
        };
        let names: Vec<String> = not_current_packages(&analysis)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(names, vec!["classes", "failing", "stale"]);
    }

    #[test]
    fn globs_match_wildcards() {
        assert!(glob_matches("*", "anything"));
        assert!(glob_matches("flight-*-wasm", "flight-bitmap-wasm"));
        assert!(!glob_matches("flight-*-wasm", "flight-bitmap"));
        assert!(glob_matches("*_to_str", "blend_mode_to_str"));
        assert!(glob_matches("get_*_count*", "get_signal_count_total"));
        assert!(glob_matches("exact", "exact"));
        assert!(!glob_matches("exact", "exactly"));
    }

    #[test]
    fn moving_a_function_between_files_is_not_new() {
        let (w, base) = base_workspace("moving");
        w.write(
            "crates/flight-demo/src/lib.rs",
            "pub mod more;\npub fn get_demo_width(demo: &Demo) -> f64 { return 0.0; }\n",
        );
        w.write(
            "crates/flight-demo/src/more.rs",
            "\n\npub fn old_gap() {}\n",
        );
        assert!(w.ratchet(&base, "").is_empty());
    }

    #[test]
    fn new_differences_fail_and_old_ones_pass() {
        let (w, base) = base_workspace("new");
        assert!(w.ratchet(&base, "").is_empty());
        w.write(
            "crates/flight-demo/src/lib.rs",
            "pub fn get_demo_width(out: &mut f64, demo: &Demo) {}\npub fn old_gap() {}\npub fn new_gap() {}\n",
        );
        w.write(
            "packages/demo/src/index.ts",
            &format!("{}export function newTsGap(): void {{}}\n", TS_BASE),
        );
        assert_eq!(
            w.ratchet(&base, ""),
            vec![
                "missing-rust\tflight-demo\tnewtsgap".to_string(),
                "missing-ts\tflight-demo\tnew_gap".to_string(),
                "signature\tflight-demo\tget_demo_width\trust(out, demo) ts(demo)".to_string(),
            ]
        );
        // The ratchet measures from the merge base, so committing does not hide the new gaps.
        w.commit();
        assert_eq!(w.ratchet(&base, "").len(), 3);
    }
}
