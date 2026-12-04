//! A required borrowed handle that crosses as `void *` (a generic instance such as a `KindMap`
//! registry, a borrowed `Vec`, or a caller-retained shared `Ref`) is refused when NULL before the
//! cast is dereferenced.

use std::fs;
use std::path::Path;

#[test]
fn every_borrowed_registry_and_vec_cast_is_refused_when_null() {
    let wrappers = fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_generated.rs")).unwrap();
    let marker = "pub unsafe extern \"C\" fn ";
    let mut checked = 0;
    for (start, _) in wrappers.match_indices(marker) {
        let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
        for cast in ["unsafe { &*(", "unsafe { &mut *("] {
            for (at, _) in body.match_indices(cast) {
                let rest = &body[at + cast.len()..];
                let Some((param, target)) = rest.split_once(" as ") else {
                    continue;
                };
                let borrowed = target.starts_with("*const flight_sdk::KindMap<")
                    || target.starts_with("*mut flight_sdk::KindMap<")
                    || target.starts_with("*const Vec<")
                    || target.starts_with("*mut Vec<");
                if !borrowed || !param.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let guard = format!("if {param}.is_null() {{");
                assert!(
                    body[..at].contains(&guard),
                    "{param} is dereferenced without a NULL refusal:\n{body}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "no borrowed registry or Vec cast was found");
}

#[test]
fn every_cloned_simple_ref_cast_is_refused_when_null() {
    let wrappers = fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_generated.rs")).unwrap();
    let marker = "pub unsafe extern \"C\" fn ";
    let cast = "unsafe { (*(";
    let mut checked = 0;
    for (start, _) in wrappers.match_indices(marker) {
        let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
        for (at, _) in body.match_indices(cast) {
            let rest = &body[at + cast.len()..];
            let Some((param, target)) = rest.split_once(" as ") else {
                continue;
            };
            let Some(inner) = target.strip_prefix("*const flight_sdk::Ref<flight_sdk::") else {
                continue;
            };
            let Some((inner, _)) = inner.split_once('>') else {
                continue;
            };
            if inner.contains('<')
                || inner.contains("::")
                || !param.chars().all(|c| c.is_alphanumeric() || c == '_')
            {
                continue;
            }
            let guard = format!("if {param}.is_null() {{");
            assert!(
                body[..at].contains(&guard),
                "{param} is cloned through a Ref pointer without a NULL refusal:\n{body}"
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no cloned simple Ref cast was found");
}
