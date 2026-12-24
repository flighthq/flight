#[test]
fn sdl_dependency_is_owned_only_by_the_sdl_host() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates_dir = manifest_dir.parent().unwrap();
    let mut owners = std::fs::read_dir(crates_dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let manifest = entry.path().join("Cargo.toml");
            let source = std::fs::read_to_string(manifest).ok()?;
            source
                .lines()
                .any(|line| line.trim_start().starts_with("sdl3 ="))
                .then(|| entry.file_name().to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>();
    owners.sort();
    assert_eq!(owners, ["flight-host-sdl"]);

    let lock = std::fs::read_to_string(crates_dir.parent().unwrap().join("Cargo.lock")).unwrap();
    let package = |name: &str| {
        lock.split("[[package]]")
            .find(|entry| entry.contains(&format!("name = \"{name}\"")))
            .unwrap()
    };
    assert!(package("flight-host-sdl").contains("\"sdl3\""));
    assert!(!package("flight-host-winit").contains("\"sdl3\""));
}
