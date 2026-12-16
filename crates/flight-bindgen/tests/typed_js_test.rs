// The Haxe JavaScript externs generated from the typed TypeScript API: which packages they cover, where
// they are written, how they are typed and gated, and that a Haxe program built on them alone renders.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

// Packages with no crate that a Haxe JavaScript program uses, and the packages in
// `CRATES_WITHOUT_JAVASCRIPT`.
const GENERATED: &[&str] = &[
    "@flighthq/effects-canvas",
    "@flighthq/host-capacitor",
    "@flighthq/host-electron",
    "@flighthq/host-tauri",
    "@flighthq/host-web",
    "@flighthq/media-web",
    "@flighthq/render",
    "@flighthq/scene2d-canvas",
    "@flighthq/scene2d-dom",
];

// Packages whose crate the Rust scan writes no JavaScript module for, so the typed externs are their
// only JavaScript surface: `render` is generic over the backend, and `scene2d-canvas` and
// `effects-canvas` are target-native renderers over the host Canvas 2D trait object.
const CRATES_WITHOUT_JAVASCRIPT: &[&str] = &[
    "@flighthq/effects-canvas",
    "@flighthq/render",
    "@flighthq/scene2d-canvas",
];

// Packages with no crate that run beside an app at build or test time, never inside one, and the
// TypeScript class layer, which a Haxe program has no use for over the functional surface.
const EXCLUDED: &[&str] = &[
    "@flighthq/oop",
    "@flighthq/tool-capture",
    "@flighthq/tool-manifest",
    "@flighthq/tool-pipeline",
    "@flighthq/tool-registry",
    "@flighthq/vite-plugin-manifest",
];

const MODULES: &[(&str, &str)] = &[
    ("@flighthq/effects-canvas", "EffectsCanvas"),
    ("@flighthq/host-capacitor", "HostCapacitor"),
    ("@flighthq/host-electron", "HostElectron"),
    ("@flighthq/host-tauri", "HostTauri"),
    ("@flighthq/host-web", "HostWeb"),
    ("@flighthq/media-web", "MediaWeb"),
    ("@flighthq/render", "Render"),
    ("@flighthq/scene2d-canvas", "Scene2dCanvas"),
    ("@flighthq/scene2d-dom", "Scene2dDom"),
];

fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf();
}

fn typed_api() -> serde_json::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("typescript_api.json");
    return serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
}

fn generate(target: &str, name: &str) -> PathBuf {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&out);
    let output = Command::new(env!("CARGO_BIN_EXE_flight-bindgen"))
        .args(["--target", target, "--out"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "flight-bindgen --target {target} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    return out;
}

fn js_output() -> &'static Path {
    static OUT: OnceLock<PathBuf> = OnceLock::new();
    return OUT.get_or_init(|| generate("haxe-js", "typed-js-a"));
}

fn read(path: &Path) -> String {
    return fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}

fn files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn visit(dir: &Path, root: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(&path, root, out);
            } else {
                let key = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(key, fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, root, &mut out);
    return out;
}

fn package_names(api: &serde_json::Value, key: &str) -> BTreeSet<String> {
    return api[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap().to_string())
        .collect();
}

// Typed modules whose `flight.<Name>` facade is the hand-written host seam rather than a typed one.
const COMPATIBILITY_MODULES: &[&str] = &["HostCapacitor", "HostElectron", "HostTauri", "HostWeb"];

// Typed declarations named like a Rust enum, whose `flight.<Name>` facade the Rust-derived output writes
// for every target. The Rust enums are integers; the TypeScript types are strings.
const WITHHELD_FACADES: &[&str] = &["RenderTargetColorSpace"];

// Every file the typed externs own: each module and type, beside its `flight.<Name>` facade.
fn typed_files(api: &serde_json::Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (_, module) in MODULES {
        out.insert(format!("flight/_js/_fn/{module}.hx"));
        if !COMPATIBILITY_MODULES.contains(module) {
            out.insert(format!("flight/{module}.hx"));
        }
    }
    let rust_types = rust_derived_types();
    // A typed type keeps a JavaScript-only facade unless the Rust-derived output already writes one,
    // which is then left as written (or wrapped per target): any facade at that path without the
    // JavaScript-only marker is Rust-derived.
    let packages = api["packages"].as_array().unwrap();
    for package in packages.iter().chain(api["supporting"].as_array().unwrap()) {
        for ty in package["types"].as_array().unwrap() {
            let name = ty["name"].as_str().unwrap();
            if !rust_types.contains(name) {
                out.insert(format!("flight/_js/{name}.hx"));
                let facade = js_output().join(format!("flight/{name}.hx"));
                let rust_facade =
                    facade.exists() && !read(&facade).contains("is JavaScript-only: @flighthq/");
                if !rust_facade {
                    out.insert(format!("flight/{name}.hx"));
                }
            }
        }
    }
    return out;
}

// The types the Rust-derived JavaScript externs define: each is `abstract <Name>(Dynamic)`.
fn rust_derived_types() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (path, bytes) in files(js_output()) {
        let Some(name) = path
            .strip_prefix("flight/_js/")
            .and_then(|rest| rest.strip_suffix(".hx"))
        else {
            continue;
        };
        if !name.contains('/')
            && String::from_utf8_lossy(&bytes).contains(&format!("abstract {name}(Dynamic)"))
        {
            out.insert(name.to_string());
        }
    }
    return out;
}

mod package_inventory {
    use super::*;

    // The public packages with no crate behind them, read from `packages/` and `crates/` directly.
    fn packages_without_a_crate() -> BTreeSet<String> {
        let root = repository_root();
        let mut out = BTreeSet::new();
        for entry in fs::read_dir(root.join("packages")).unwrap() {
            let dir = entry.unwrap().path();
            let manifest = dir.join("package.json");
            if !manifest.is_file() || !dir.join("src").join("index.ts").is_file() {
                continue;
            }
            let json: serde_json::Value = serde_json::from_str(&read(&manifest)).unwrap();
            let Some(name) = json["name"].as_str() else {
                continue;
            };
            if !name.starts_with("@flighthq/") || name == "@flighthq/sdk" || name.ends_with("-wasm")
            {
                continue;
            }
            let dir_name = dir.file_name().unwrap().to_string_lossy().to_string();
            if !root
                .join("crates")
                .join(format!("flight-{dir_name}"))
                .is_dir()
            {
                out.insert(name.to_string());
            }
        }
        return out;
    }

    #[test]
    fn generates_every_package_without_a_crate_except_the_named_tooling() {
        let api = typed_api();
        let generated = package_names(&api, "packages");
        let excluded = package_names(&api, "excluded");
        assert_eq!(generated, GENERATED.iter().map(|s| s.to_string()).collect());
        assert_eq!(excluded, EXCLUDED.iter().map(|s| s.to_string()).collect());
        let without_crate = packages_without_a_crate();
        let classified: BTreeSet<String> = generated.union(&excluded).cloned().collect();
        let mut expected = without_crate.clone();
        for package in CRATES_WITHOUT_JAVASCRIPT {
            assert!(!without_crate.contains(*package), "{package} has a crate");
            expected.insert(package.to_string());
        }
        assert_eq!(classified, expected);
        for entry in api["excluded"].as_array().unwrap() {
            assert!(entry["reason"].as_str().unwrap().len() > 20, "{entry}");
        }
    }

    // `render` has a crate, but the Rust scan writes no JavaScript module for it: the typed externs
    // are its only JavaScript surface, and `registerNodeRenderer` lives there.
    #[test]
    fn covers_render_only_because_the_rust_scan_gives_it_no_javascript_module() {
        assert!(
            repository_root()
                .join("crates")
                .join("flight-render")
                .is_dir()
        );
        let requiring: Vec<String> = files(js_output())
            .into_iter()
            .filter(|(path, bytes)| {
                path.starts_with("flight/_js/")
                    && String::from_utf8_lossy(bytes).contains("@:jsRequire(\"@flighthq/render\")")
            })
            .map(|(path, _)| path)
            .collect();
        assert_eq!(requiring, ["flight/_js/_fn/Render.hx"]);
    }

    // Each value of each package's public lane is bound under its JavaScript name.
    #[test]
    fn binds_every_public_value_of_every_package() {
        let api = typed_api();
        let public: serde_json::Value =
            serde_json::from_str(&read(&js_output().join("flight/esm/exports.json"))).unwrap();
        for package in api["packages"].as_array().unwrap() {
            let name = package["name"].as_str().unwrap();
            let entry = public
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["specifier"] == name)
                .unwrap();
            let names: BTreeSet<_> = entry["values"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value["name"].as_str().unwrap())
                .collect();
            let module = MODULES.iter().find(|(pkg, _)| *pkg == name).unwrap().1;
            let text = read(&js_output().join(format!("flight/_js/_fn/{module}.hx")));
            assert!(text.contains(&format!("@:jsRequire(\"{name}\")")));
            let values: Vec<_> = package["values"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|value| names.contains(value["name"].as_str().unwrap()))
                .collect();
            assert!(!values.is_empty(), "{name}");
            for value in &values {
                let native = value["name"].as_str().unwrap();
                assert!(
                    text.contains(&format!("\t@:native(\"{native}\")\n\tpublic static ")),
                    "{name} {native}"
                );
            }
            assert_eq!(
                text.matches("\t@:native(").count(),
                values.len(),
                "{name} binds a value its public lane does not export"
            );
        }
    }
}

mod output {
    use super::*;

    #[test]
    fn is_byte_identical_across_two_generations() {
        let second = generate("haxe-js", "typed-js-b");
        assert!(files(js_output()) == files(&second));
    }

    // The typed externs write exactly their own files, all inside the JavaScript backend and its facades,
    // and never a file the Rust-derived externs write.
    #[test]
    fn writes_only_its_own_files_beside_the_rust_derived_externs() {
        let api = typed_api();
        let owned = typed_files(&api);
        let all = files(js_output());
        for path in &owned {
            assert!(all.contains_key(path), "{path} was not written");
        }
        let mut typed_marked = BTreeSet::new();
        for (path, bytes) in &all {
            // The ESM externs and the hand-written host facades require their packages too, but
            // the typed externs do not own them.
            let is_compatibility_module = COMPATIBILITY_MODULES
                .iter()
                .any(|module| *path == format!("flight/{module}.hx"));
            if path.starts_with("flight/esm/") || is_compatibility_module {
                continue;
            }
            let text = String::from_utf8_lossy(bytes);
            let jsonly = text.contains("is JavaScript-only:");
            let requires_typed = GENERATED
                .iter()
                .any(|pkg| text.contains(&format!("@:jsRequire(\"{pkg}\")")));
            if jsonly || requires_typed {
                typed_marked.insert(path.clone());
            }
        }
        let owned_facades_and_modules: BTreeSet<String> = owned
            .iter()
            .filter(|path| {
                path.starts_with("flight/_js/_fn/")
                    || (!path.starts_with("flight/_js/") && path.starts_with("flight/"))
            })
            .cloned()
            .collect();
        assert_eq!(typed_marked, owned_facades_and_modules);
        let rust_types = rust_derived_types();
        for package in api["packages"].as_array().unwrap() {
            for ty in package["types"].as_array().unwrap() {
                let name = ty["name"].as_str().unwrap();
                let text = read(&js_output().join(format!("flight/_js/{name}.hx")));
                if rust_types.contains(name) {
                    assert!(
                        text.contains(&format!("abstract {name}(Dynamic)")),
                        "{name}"
                    );
                } else {
                    assert!(
                        text.contains(&format!("typedef {name}"))
                            || text.contains(&format!("enum abstract {name}(")),
                        "{name}"
                    );
                }
            }
        }
    }

    // The Rust-derived facades the typed externs would collide with are left exactly as the Rust-derived
    // output writes them, while the typed externs use their own JavaScript declaration.
    #[test]
    fn withholds_exactly_the_facades_rust_enums_already_write() {
        for name in WITHHELD_FACADES {
            let facade = read(&js_output().join(format!("flight/{name}.hx")));
            // JavaScript selects the typed string enum; every other target keeps the Rust facade.
            let (js, native) = facade.split_once("#else\n").unwrap();
            assert!(
                js.contains(&format!("typedef {name} = flight._js.{name};")),
                "{name}"
            );
            assert!(
                native.contains(&format!("abstract {name}(Int) from Int to Int {{")),
                "{name}"
            );
            let declaration = read(&js_output().join(format!("flight/_js/{name}.hx")));
            assert!(
                declaration.contains(&format!("enum abstract {name}(String) to String {{")),
                "{name}"
            );
        }
        let api = typed_api();
        let rust_types = rust_derived_types();
        for package in api["packages"].as_array().unwrap() {
            for ty in package["types"].as_array().unwrap() {
                let name = ty["name"].as_str().unwrap();
                if rust_types.contains(name) || WITHHELD_FACADES.contains(&name) {
                    continue;
                }
                let facade = read(&js_output().join(format!("flight/{name}.hx")));
                // A refined Rust type keeps its per-target facade; every other typed type is JS-only.
                assert!(
                    facade.contains("is JavaScript-only:")
                        || facade.contains(&format!("typedef {name} = flight._hl.{name};")),
                    "{name}"
                );
            }
        }
    }

    // A same-named Rust-derived declaration is reused only when it has the TypeScript shape; otherwise
    // the JavaScript declaration carries every TypeScript field and keeps its semantics, and the string
    // enums keep the Rust facade's variant spelling so cross-target source compiles on both.
    #[test]
    fn keeps_every_typescript_field_where_the_rust_shape_differs() {
        let descriptor = read(&js_output().join("flight/_js/RenderTargetDescriptor.hx"));
        for field in [
            "width",
            "height",
            "format",
            "colorAttachments",
            "colorFormats",
            "sampleCount",
            "depth",
            "colorSpace",
        ] {
            assert!(descriptor.contains(&format!("{field}:")), "{field}");
        }
        assert!(descriptor.starts_with("package flight._js;\n\ntypedef RenderTargetDescriptor"));
        let list = read(&js_output().join("flight/_js/Scene3DRenderList.hx"));
        assert!(list.contains("typedef Scene3DRenderList"));
        assert!(list.matches(':').count() >= 6, "{list}");
        let catalog = read(&js_output().join("flight/_js/SceneCoverageCatalog.hx"));
        assert!(
            catalog.contains(
                "typedef SceneCoverageCatalog = haxe.ds.ReadOnlyArray<flight._js.CatalogEntry>;"
            ),
            "{catalog}"
        );
        // The narrowed Rust public lane no longer exports this descriptor, so the typed output
        // owns its JavaScript-only facade.
        let facade = read(&js_output().join("flight/RenderTargetDescriptor.hx"));
        assert!(
            facade.contains("typedef RenderTargetDescriptor = flight._js.RenderTargetDescriptor;")
        );
        let format = read(&js_output().join("flight/_js/RenderTargetFormat.hx"));
        assert!(format.contains("\tvar Rgba16f = \"rgba16f\";"), "{format}");
    }

    // A native build never sees the typed externs: the hl and cpp generators write none of their names.
    #[test]
    fn leaves_the_native_targets_without_any_typed_module() {
        for target in ["haxe-hl", "haxe-cpp"] {
            let out = generate(target, &format!("typed-native-{target}"));
            for (path, bytes) in files(&out) {
                let text = String::from_utf8_lossy(&bytes);
                for pkg in GENERATED.iter().filter(|pkg| **pkg != "@flighthq/render") {
                    assert!(!text.contains(pkg), "{target} {path} names {pkg}");
                }
                for (_, module) in MODULES {
                    assert_ne!(path, format!("flight/{module}.hx"), "{target}");
                }
            }
        }
    }
}

mod target_gating {
    use super::*;

    #[test]
    fn makes_every_facade_javascript_only_and_names_no_native_symbol() {
        let api = typed_api();
        for path in typed_files(&api) {
            let text = read(&js_output().join(&path));
            for native in ["flight._hl", "flight._cpp", "@:hlNative", "cpp.", "hl."] {
                assert!(!text.contains(native), "{path} names {native}");
            }
            if path.starts_with("flight/_js/") {
                continue;
            }
            assert!(
                text.starts_with("package flight;\n\n#if (js && flight_esm)\n"),
                "{path}"
            );
            assert!(text.contains("#elseif js\n\n#error \""), "{path}");
            assert!(text.contains("is JavaScript-only: @flighthq/"), "{path}");
            assert!(text.ends_with("#end\n"), "{path}");
        }
    }
}

mod js_only_facades {
    use super::*;

    // Every JavaScript-only facade is listed for native includes to leave out, and nothing else is.
    #[test]
    fn lists_exactly_the_facades_whose_native_branch_is_an_error() {
        let out = js_output();
        let listed: BTreeSet<String> = read(&out.join("flight-js-only-facades.txt"))
            .lines()
            .map(str::to_string)
            .collect();
        let guarded: BTreeSet<String> = fs::read_dir(out.join("flight"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "hx"))
            .filter(|path| read(path).contains("is JavaScript-only: @flighthq/"))
            .map(|path| format!("flight.{}", path.file_stem().unwrap().to_string_lossy()))
            .collect();
        assert!(!listed.is_empty());
        assert_eq!(listed, guarded);
    }
}

mod typing {
    use super::*;

    fn module(name: &str) -> String {
        return read(&js_output().join(format!("flight/_js/_fn/{name}.hx")));
    }

    fn declaration(text: &str, native: &str) -> String {
        let marker = format!("\t@:native(\"{native}\")\n");
        let start = text.find(&marker).unwrap_or_else(|| panic!("{native}")) + marker.len();
        return text[start..].lines().next().unwrap().trim().to_string();
    }

    // The kind-taking registrar takes a string kind and a renderer constant, and the backends lend their
    // renderers as constants of the renderer type.
    #[test]
    fn types_the_kind_taking_registrar_and_the_renderer_constants() {
        assert_eq!(
            declaration(&module("Render"), "registerNodeRenderer"),
            "public static function registerNodeRenderer(state:flight._js.RenderState, kind:String, renderer:flight._js.NodeRenderer):Void;"
        );
        for (module_name, constant) in [
            ("Scene2dDom", "domNativeTextRenderer"),
            ("Scene2dDom", "domShapeRenderer"),
            ("Scene2dCanvas", "canvasShapeRenderer"),
            ("Scene2dCanvas", "canvasSpriteRenderer"),
        ] {
            assert_eq!(
                declaration(&module(module_name), constant),
                format!("public static final {constant}:flight._js.Scene2DRenderer;")
            );
        }
        // No backend has a per-renderer registrar: every `register<Backend>...Renderer` takes a kind.
        for module_name in ["Scene2dCanvas", "Scene2dDom", "EffectsCanvas"] {
            for line in module(module_name).lines() {
                let Some(rest) = line.trim().strip_prefix("public static function register") else {
                    continue;
                };
                if rest.split('(').next().unwrap().ends_with("Renderer") {
                    assert!(line.contains("kind:"), "{module_name}: {line}");
                }
            }
        }
    }

    // Optional parameters stay optional; a value or null is `Null<T>`; a callback is a typed function;
    // a promise is `js.lib.Promise`.
    #[test]
    fn maps_optional_nullable_callback_and_promise_shapes() {
        assert_eq!(
            declaration(&module("Scene2dCanvas"), "createCanvasRenderState"),
            "public static function createCanvasRenderState(?options:flight._js.CanvasRenderStateOptions):flight._js.CanvasRenderState;"
        );
        assert_eq!(
            declaration(&module("Scene2dDom"), "renderDomScene2D"),
            "public static function renderDomScene2D(state:flight._js.DomRenderState, source:flight._js.Node2D, ?renderTransform:Null<flight._js.Matrix>):Void;"
        );
        let node_renderer = read(&js_output().join("flight/_js/NodeRenderer.hx"));
        assert!(node_renderer.contains(
            "\tvar submit:(state:flight._js.RenderState, node:flight._js.RenderProxy) -> Void;"
        ));
        let promises = module("HostWeb")
            .lines()
            .filter(|line| line.contains("js.lib.Promise<"))
            .count();
        assert!(promises > 0);
    }

    // A type another package owns is referenced, not declared again: a Rust-derived type by its
    // Rust-derived name, a typed one by its owner's declaration.
    #[test]
    fn references_types_across_packages_without_declaring_them_twice() {
        assert!(
            declaration(&module("Scene2dCanvas"), "createCanvasElement")
                .starts_with("public static function createCanvasElement(canvasHost:flight._js.HostCanvasCapability,")
        );
        assert!(
            read(&js_output().join("flight/_js/WebHost.hx"))
                .contains("final info:flight._js.HostPlatformCapability;")
        );
        let api = typed_api();
        let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for package in api["packages"].as_array().unwrap() {
            for ty in package["types"].as_array().unwrap() {
                owners
                    .entry(ty["name"].as_str().unwrap().to_string())
                    .or_default()
                    .push(package["name"].as_str().unwrap().to_string());
            }
        }
        for (name, packages) in owners {
            assert_eq!(packages.len(), 1, "{name} declared by {packages:?}");
        }
    }

    // No generated field, parameter or function name is a bare Haxe keyword.
    #[test]
    fn escapes_keywords_in_every_generated_name() {
        let keywords = [
            "abstract",
            "break",
            "callback",
            "case",
            "cast",
            "catch",
            "class",
            "continue",
            "default",
            "do",
            "dynamic",
            "else",
            "enum",
            "extends",
            "extern",
            "false",
            "final",
            "for",
            "function",
            "if",
            "implements",
            "import",
            "in",
            "inline",
            "interface",
            "macro",
            "new",
            "null",
            "operator",
            "overload",
            "override",
            "package",
            "private",
            "public",
            "return",
            "static",
            "switch",
            "this",
            "throw",
            "true",
            "try",
            "typedef",
            "untyped",
            "using",
            "var",
            "while",
        ];
        let api = typed_api();
        for path in typed_files(&api) {
            let text = read(&js_output().join(&path));
            for keyword in keywords {
                for pattern in [
                    format!("({keyword}:"),
                    format!(", {keyword}:"),
                    format!("?{keyword}:"),
                    format!(" var {keyword}:"),
                    format!(" final {keyword}:"),
                    format!("function {keyword}("),
                ] {
                    assert!(!text.contains(&pattern), "{path}: {pattern}");
                }
            }
        }
    }
}

// Compiles and runs `tests/haxe_js/WebHostDomRender.hx` against freshly generated externs only, with
// Haxe from FLIGHT_HAXE (the `haxe` executable; its `std` sits beside it) and the repository's Node
// toolchain. Without FLIGHT_HAXE it is not run: the test is ignored, never passed.
#[test]
#[ignore = "needs the Haxe toolchain: FLIGHT_HAXE=<path to haxe> cargo test -p flight-bindgen -- --ignored"]
fn a_haxe_program_on_generated_externs_renders_through_the_dom() {
    let haxe =
        PathBuf::from(std::env::var("FLIGHT_HAXE").expect("FLIGHT_HAXE names the haxe executable"));
    let program_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("haxe_js");
    let sources: Vec<String> = fs::read_dir(&program_dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
        .filter(|name| name.ends_with(".hx"))
        .collect();
    assert_eq!(
        sources,
        ["WebHostDomRender.hx"],
        "only the program is on its classpath"
    );
    let generated = generate("haxe-js", "typed-js-program");
    let output_js = Path::new(env!("CARGO_TARGET_TMPDIR")).join("typed-js-program.js");
    let compiled = Command::new(&haxe)
        .env("HAXE_STD_PATH", haxe.parent().unwrap().join("std"))
        .arg("-cp")
        .arg(&generated)
        .arg("-cp")
        .arg(&program_dir)
        .args([
            "-main",
            "WebHostDomRender",
            "-D",
            "flight_esm",
            "-D",
            "js-es=6",
            "-js",
        ])
        .arg(&output_js)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "haxe:\n{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let root = repository_root();
    let ran = Command::new("node")
        .arg(program_dir.join("run.mjs"))
        .arg(&output_js)
        .arg(&root)
        .current_dir(&root)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&ran.stdout);
    assert!(
        ran.status.success(),
        "node:\n{stdout}\n{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let line = stdout
        .lines()
        .find_map(|line| line.strip_prefix("FLIGHT_RESULT "))
        .unwrap_or_else(|| panic!("no result in:\n{stdout}"));
    let result: serde_json::Value = serde_json::from_str(line).unwrap();
    assert_eq!(result["platform"], "web");
    assert_eq!(result["rootKind"], "DisplayObject");
    assert_eq!(result["labelKind"], "NativeText");
    // Before its kind is bound the label draws nothing; after, exactly its element with its text.
    assert_eq!(result["unbound"]["prepared"], true);
    assert_eq!(result["unbound"]["text"], "");
    assert_eq!(result["unbound"]["elements"], 0);
    assert_eq!(result["bound"]["text"], "Hello from Haxe");
    assert_eq!(result["bound"]["elements"], 1);
}
