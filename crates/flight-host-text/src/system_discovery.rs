use std::fs;
use std::path::{Path, PathBuf};

use crate::opentype_backend::{self, BackendLimits, SystemFontNameMatch};

pub(crate) enum DiscoveryFailure {
    LimitExceeded,
    NotFound,
}

#[cfg(test)]
#[test]
fn children_are_popped_in_lexical_order() {
    let mut pending = Vec::new();
    push_sorted_children(
        &mut pending,
        vec![PathBuf::from("c"), PathBuf::from("a"), PathBuf::from("b")],
    );
    assert_eq!(pending.pop(), Some(PathBuf::from("a")));
    assert_eq!(pending.pop(), Some(PathBuf::from("b")));
    assert_eq!(pending.pop(), Some(PathBuf::from("c")));
}

/// Every font file under `directories` whose family names `family`, in lexical path order, so a
/// family's bold and italic faces load beside its regular one. When no family has that name, the
/// files whose full face name it is, so "DejaVu Sans Bold" finds that one styled face. A limit
/// reached after some files matched returns those files; reached before any matched, it fails.
pub(crate) fn find_font_bytes(
    directories: &[String],
    family: &str,
    max_files: usize,
    max_bytes: usize,
    backend_limits: BackendLimits,
) -> Result<Vec<Box<[u8]>>, DiscoveryFailure> {
    if directories.len() > max_files {
        return Err(DiscoveryFailure::LimitExceeded);
    }
    let mut pending = Vec::new();
    push_sorted_children(
        &mut pending,
        directories.iter().map(PathBuf::from).collect(),
    );
    let mut found: Vec<Box<[u8]>> = Vec::new();
    let mut full_named: Vec<Box<[u8]>> = Vec::new();
    let limit_exceeded = |found: Vec<Box<[u8]>>,
                          full_named: Vec<Box<[u8]>>|
     -> Result<Vec<Box<[u8]>>, DiscoveryFailure> {
        return get_discovered_font_bytes(found, full_named).ok_or(DiscoveryFailure::LimitExceeded);
    };
    let mut visited = 0_usize;
    while let Some(path) = pending.pop() {
        visited = visited.saturating_add(1);
        if visited > max_files {
            return limit_exceeded(found, full_named);
        }
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            let Ok(entries) = fs::read_dir(&path) else {
                continue;
            };
            let remaining = max_files
                .saturating_sub(visited)
                .saturating_sub(pending.len());
            let mut children = Vec::new();
            for entry in entries
                .filter_map(Result::ok)
                .take(remaining.saturating_add(1))
            {
                children.push(entry.path());
            }
            if children.len() > remaining {
                return limit_exceeded(found, full_named);
            }
            push_sorted_children(&mut pending, children);
            continue;
        }
        if !is_font_path(&path) {
            continue;
        }
        if metadata.len() > max_bytes as u64 {
            return limit_exceeded(found, full_named);
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        match opentype_backend::match_system_font_name(&bytes, 0, family, backend_limits) {
            Some(SystemFontNameMatch::Family) => found.push(bytes.into_boxed_slice()),
            Some(SystemFontNameMatch::FullName) => full_named.push(bytes.into_boxed_slice()),
            None => {}
        }
    }
    return get_discovered_font_bytes(found, full_named).ok_or(DiscoveryFailure::NotFound);
}

// A family's files win over a face whose full name happens to equal the request, since a
// family's regular face is commonly full-named after the family itself.
fn get_discovered_font_bytes(
    family: Vec<Box<[u8]>>,
    full_named: Vec<Box<[u8]>>,
) -> Option<Vec<Box<[u8]>>> {
    if !family.is_empty() {
        return Some(family);
    }
    if !full_named.is_empty() {
        return Some(full_named);
    }
    return None;
}

fn is_font_path(path: &Path) -> bool {
    return path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "otf" | "ttc" | "ttf" | "woff"
            )
        });
}

fn push_sorted_children(pending: &mut Vec<PathBuf>, mut children: Vec<PathBuf>) {
    children.sort();
    children.reverse();
    pending.extend(children);
}
