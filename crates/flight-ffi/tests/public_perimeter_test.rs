//! Pins the public-lane perimeter build.rs applies to generic carriers: the TypeScript export graph
//! reader against focused module fixtures and the checked-in package roots, and the disposer
//! allowlist.

#[path = "../public_perimeter.rs"]
mod public_perimeter;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use public_perimeter::{
    BITMAP_NATIVE_OWNERS, GL_SATISFIED_NATIVE_CARRIER_FNS,
    HOST_IMAGE_WGPU_SATISFIED_NATIVE_CARRIER_FNS, HOST_SDL_SATISFIED_NATIVE_CARRIER_FNS,
    HOST_WINIT_SATISFIED_NATIVE_CARRIER_FNS, MESHGEOMETRY_NATIVE_OWNERS,
    NATIVE_CARRIER_BLOCKED_FNS, NATIVE_OWNER_MOVES, SURFACE_NATIVE_OWNERS, TEXTURE_NATIVE_OWNERS,
    collect_ts_external_reexports, collect_ts_module_exports, get_export_key,
    get_native_export_name, is_disposer_function,
};

mod collect_ts_external_reexports {
    use super::*;

    #[test]
    fn reads_only_named_values_promoted_from_the_requested_contract() {
        let root = create_fixture(
            "external_reexports",
            &[(
                "index.ts",
                "export { initializeFontResource, initializeGlyphRasterizerBackendFromGlyphOutlineSource as initializeGlyphBackend, type FontResource, default as defaultFont } from '@flighthq/font/contract';\nexport { initializeOther } from '@flighthq/other/contract';\nexport * from '@flighthq/font/contract';\n",
            )],
        );
        assert_eq!(
            collect_ts_external_reexports(&root.join("index.ts"), "@flighthq/font/contract"),
            names(&[
                "initializeFontResource",
                "initializeGlyphRasterizerBackendFromGlyphOutlineSource",
            ])
        );
    }
}

mod collect_ts_module_exports {
    use super::*;

    #[test]
    fn retains_exports_after_comparisons_in_loop_bodies() {
        let root = create_fixture(
            "loop_comparison",
            &[(
                "index.ts",
                "export function closest(modes) { for (const mode of modes) { if (mode.width <= 0 || mode.height <= 0) continue; } }\nexport function current() {}\nexport function list() {}",
            )],
        );
        assert_eq!(read_names(&root), names(&["closest", "current", "list"]));
    }

    #[test]
    fn follows_relative_star_chains_through_every_module_form() {
        let root = create_fixture(
            "star_chains",
            &[
                (
                    "index.ts",
                    "export * from './first.ts';\nexport * from './second';\nexport * from './nested';\nexport * from './view.tsx';\nexport * from './widget';\n",
                ),
                ("first.ts", "export function firstValue() {}\n"),
                ("second.ts", "export * from './third.js';\n"),
                ("third.ts", "export const thirdValue = 1;\n"),
                ("nested/index.ts", "export class NestedValue {}\n"),
                ("view.tsx", "export function viewValue() {}\n"),
                ("widget.tsx", "export function widgetValue() {}\n"),
            ],
        );
        assert_eq!(
            read_names(&root),
            names(&[
                "NestedValue",
                "firstValue",
                "thirdValue",
                "viewValue",
                "widgetValue"
            ])
        );
    }

    #[test]
    fn ignores_comments_strings_and_module_paths_as_identifiers() {
        let root = create_fixture(
            "comments_and_paths",
            &[
                (
                    "index.ts",
                    "// export function ghostLine() {}\n/* export { ghostBlock } */\nconst label = 'export function ghostString';\nconst flag = settings.export;\nexport * from './getMissingModule.ts';\nexport { realValue } from './realValue.ts';\n",
                ),
                ("realValue.ts", "export function realValue() {}\n"),
            ],
        );
        assert_eq!(read_names(&root), names(&["realValue"]));
    }

    #[test]
    fn ignores_regex_literals_without_hiding_later_exports_or_division() {
        let root = create_fixture(
            "regex_literals",
            &[(
                "index.ts",
                "const attrs = /(\\w+)\\s*=\\s*\"([^\"]*)\"/g;\nconst tag = /<Tag([^/]*)\\/?>/g;\nconst class = /[\\/\"]+/;\nconst quotient = numerator / denominator / scale;\nexport function afterRegex() {}\nexport const afterDivision = quotient;\n",
            )],
        );
        assert_eq!(read_names(&root), names(&["afterDivision", "afterRegex"]));
    }

    #[test]
    fn reads_every_declared_value_and_skips_type_and_default_exports() {
        let root = create_fixture(
            "declarations",
            &[(
                "index.ts",
                "export function plainFunction() {}\nexport async function asyncFunction() {}\nexport function* generatorFunction() {}\nexport declare function declaredFunction(): void;\nexport const first = 1, second = (a: number, b: number) => a < b, third: Map<string, number> = new Map();\nexport let variable = 2;\nexport const presets = { a: { on: true } } satisfies Record<string, Preset>, after = 3;\nexport const cast = value as Map<string, Preset>;\nexport const { left, right: renamed, nested: [deep] } = pair;\nexport const enum ConstKind { A }\nexport enum Kind { B }\nexport class Shape {}\nexport interface ShapeLike {}\nexport type ShapeAlias = Shape;\nexport type { HiddenType } from './types.ts';\nexport default function defaultFunction() {}\n",
            )],
        );
        assert_eq!(
            read_names(&root),
            names(&[
                "ConstKind",
                "Kind",
                "Shape",
                "after",
                "asyncFunction",
                "cast",
                "declaredFunction",
                "deep",
                "first",
                "generatorFunction",
                "left",
                "plainFunction",
                "presets",
                "renamed",
                "second",
                "third",
                "variable",
            ])
        );
    }

    #[test]
    fn applies_relative_aliases_only_to_real_value_exports() {
        let root = create_fixture(
            "relative_aliases",
            &[
                (
                    "index.ts",
                    "import { inner as importedInner, type InnerType } from './inner.ts';\nimport type { innerToo } from './inner.ts';\nimport { createBlob } from './inner';\nconst local = 1;\nexport { local as publicName, undeclared, importedInner as reexported, InnerType, innerToo };\nexport { inner as outer, InnerType as visibleType, missing as ghost, default as defaulted, type inner as typedInner } from './inner.ts';\nexport * as innerNamespace from './inner.ts';\nexport { createBlob };\n",
                ),
                (
                    "inner.ts",
                    "export function inner() {}\nexport function innerToo() {}\nexport type InnerType = number;\nexport default function defaultInner() {}\n",
                ),
            ],
        );
        // `innerToo` is re-exported through `import type`, so it is a type export here.
        assert_eq!(
            read_names(&root),
            names(&["innerNamespace", "outer", "publicName", "reexported"])
        );
        let (_, files) = collect_ts_module_exports(&root.join("index.ts"));
        assert!(files.iter().any(|file| file.ends_with("inner.ts")));
    }

    #[test]
    fn ignores_every_name_from_another_package() {
        // Each external name normalizes to a real Rust function key, so a leak would authorize it.
        let root = create_fixture(
            "external_sources",
            &[(
                "index.ts",
                "import { getArrayBufferStorage } from '@flighthq/buffer';\nimport * as rive from '@flighthq/scene2d-formats';\nexport { getArrayBufferStorage, rive };\nexport { createBlob, other as collectRiveCoreTypeCounts } from '@flighthq/buffer/contract';\nexport * as revealScene3DResourcesOnResolve from '@flighthq/scene3d-resources';\nexport * from '@flighthq/importdiagnostics';\n",
            )],
        );
        let exports = read_names(&root);
        assert!(exports.is_empty(), "{exports:?}");
        let keys: BTreeSet<String> = exports.iter().map(|name| get_export_key(name)).collect();
        for rust_name in [
            "get_array_buffer_storage",
            "create_blob",
            "collect_rive_core_type_counts",
            "reveal_scene3d_resources_on_resolve",
        ] {
            assert!(!keys.contains(&get_export_key(rust_name)));
        }
    }

    #[test]
    fn stops_at_cycles() {
        let root = create_fixture(
            "cycles",
            &[
                (
                    "index.ts",
                    "export * from './a.ts';\nexport { fromB as aliasB } from './b.ts';\n",
                ),
                (
                    "a.ts",
                    "export * from './b.ts';\nexport function fromA() {}\n",
                ),
                (
                    "b.ts",
                    "export * from './a.ts';\nexport * from './index.ts';\nexport function fromB() {}\n",
                ),
            ],
        );
        let (exports, files) = collect_ts_module_exports(&root.join("index.ts"));
        assert_eq!(exports, names(&["aliasB", "fromA", "fromB"]));
        assert_eq!(files.len(), 3);
    }

    #[test]
    fn reads_the_checked_in_package_roots() {
        let packages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages");
        assert_eq!(
            collect_ts_external_reexports(
                &packages.join("sdk/src/index.ts"),
                "@flighthq/font/contract"
            ),
            names(&[
                "_loadFontFaceFromBytes",
                "_loadFontFaceFromUrl",
                "_loadFontFaceFromUrls",
                "_loadFontFacesFromName",
                "initializeFontResource",
                "initializeGlyphRasterizerBackendFromGlyphOutlineSource",
                "initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource",
            ])
        );
        let scene2d_formats = read_keys(&packages.join("scene2d-formats/src/index.ts"));
        // Public through `export * from './riveCoreTypeCensus.ts'`.
        assert!(scene2d_formats.contains(&get_export_key("collect_rive_core_type_counts")));
        assert!(scene2d_formats.contains(&get_export_key("collect_svg_counts")));
        let buffer = read_keys(&packages.join("buffer/src/index.ts"));
        assert!(buffer.contains(&get_export_key("create_byte_reader")));
        assert!(!buffer.contains(&get_export_key("get_array_buffer_storage")));
        assert!(!buffer.contains(&get_export_key("create_blob")));
        let scene3d_resources = read_keys(&packages.join("scene3d-resources/src/index.ts"));
        assert!(scene3d_resources.contains(&get_export_key("reveal_scene3d_resources_on_resolve")));
        let skeleton2d_formats = read_keys(&packages.join("skeleton2d-formats/src/index.ts"));
        assert!(skeleton2d_formats.contains(&get_export_key("create_spine_binary_reader")));
        assert!(skeleton2d_formats.contains(&get_export_key("skip_spine_binary_curve_tag")));
        assert!(!skeleton2d_formats.contains(&get_export_key("report_spine_binary_crumb")));
        let spritesheet_formats = read_keys(&packages.join("spritesheet-formats/src/index.ts"));
        assert!(spritesheet_formats.contains(&get_export_key("parse_starling_spritesheet")));
        assert!(
            spritesheet_formats.contains(&get_export_key("parse_starling_spritesheet_document"))
        );
    }

    fn read_keys(index: &Path) -> BTreeSet<String> {
        let (exports, _) = collect_ts_module_exports(index);
        return exports.iter().map(|name| get_export_key(name)).collect();
    }
}

mod get_export_key {
    use super::*;

    #[test]
    fn matches_snake_case_to_camel_case_across_acronyms_and_digits() {
        assert_eq!(
            get_export_key("reveal_scene3d_resources_on_resolve"),
            get_export_key("revealScene3DResourcesOnResolve")
        );
        assert_eq!(
            get_export_key("get_u64_count"),
            get_export_key("getU64Count")
        );
        assert_ne!(get_export_key("get_blob"), get_export_key("getBlobs"));
    }
}

mod get_native_export_name {
    use super::*;

    #[test]
    fn names_the_native_factory_or_closure_form_and_passes_every_other_export_through() {
        assert_eq!(
            get_native_export_name("particles-formats", "pixiParticleFormat"),
            "get_pixi_particle_format"
        );
        assert_eq!(
            get_native_export_name("layout", "enableLayoutGuards"),
            "enable_layout_guards_with"
        );
        // A name is renamed only under the package that owns the rename.
        assert_eq!(
            get_native_export_name("layout", "pixiParticleFormat"),
            "pixiParticleFormat"
        );
        assert_eq!(
            get_native_export_name("entity", "enableLayoutGuards"),
            "enableLayoutGuards"
        );
        assert_eq!(
            get_native_export_name("bitmap", "getBitmapWidth"),
            "getBitmapWidth"
        );
    }
}

mod is_disposer_function {
    use super::*;

    #[test]
    fn requires_an_allowlisted_name_and_exact_retained_callback_approval() {
        let mappable = ["&Ref<Scene3DResourceResolver>", "&Scene3D", "&TweenManager"];
        assert!(is_disposer_function(
            "reveal_scene3d_resources_on_resolve",
            &mappable
        ));
        assert!(is_disposer_function(
            "connect_input_to_interaction",
            &["&InteractionInputSource", "Ref<InteractionManager>", "f32"]
        ));
        assert!(is_disposer_function(
            "enable_scene3d_resource_failure_guards",
            &[
                "&Ref<Scene3DResourceResolver>",
                "&LogStateRef",
                "Arc<dyn Fn() -> f64 + Send + Sync>"
            ]
        ));
        // A disposer-shaped return with mappable parameters is not enough on its own.
        assert!(!is_disposer_function("start_fake_watch", &mappable));
        assert!(!is_disposer_function(
            "reveal_scene3d_resources_on_resolve",
            &["&Scene3D", "Arc<dyn Fn() -> f64 + Send + Sync>"]
        ));
        assert!(!is_disposer_function(
            "enable_scene3d_resource_failure_guards",
            &[
                "&Ref<Scene3DResourceResolver>",
                "Arc<dyn Fn(f64) + Send + Sync>"
            ]
        ));
        assert!(!is_disposer_function(
            "connect_signal_at_frame_rate",
            &[
                "&Signal<FrameTick>",
                "f64",
                "Arc<dyn Fn(f64) + Send + Sync>"
            ]
        ));
    }
}

mod native_carrier_blocked_fns {
    use super::*;

    // A host-satisfied function stays in the blocked inventory, so every build without that host
    // still waits for a real producer.
    #[test]
    fn keeps_every_host_satisfied_function_blocked() {
        let blocked: BTreeSet<&str> = NATIVE_CARRIER_BLOCKED_FNS
            .iter()
            .map(|&(function, _)| function)
            .collect();
        assert_eq!(blocked.len(), NATIVE_CARRIER_BLOCKED_FNS.len());
        for satisfied in [
            HOST_IMAGE_WGPU_SATISFIED_NATIVE_CARRIER_FNS,
            GL_SATISFIED_NATIVE_CARRIER_FNS,
            HOST_SDL_SATISFIED_NATIVE_CARRIER_FNS,
            HOST_WINIT_SATISFIED_NATIVE_CARRIER_FNS,
        ] {
            for function in satisfied {
                assert!(blocked.contains(function), "{function} is not blocked");
            }
        }
    }
}

mod native_owner_moves {
    use super::*;

    #[test]
    fn moves_each_owner_table_once_and_each_export_to_one_owner() {
        let packages: Vec<&str> = NATIVE_OWNER_MOVES
            .iter()
            .map(|&(package, _)| package)
            .collect();
        assert_eq!(packages, ["bitmap", "meshgeometry", "surface", "texture"]);
        for (moves, table) in NATIVE_OWNER_MOVES.iter().zip([
            BITMAP_NATIVE_OWNERS,
            MESHGEOMETRY_NATIVE_OWNERS,
            SURFACE_NATIVE_OWNERS,
            TEXTURE_NATIVE_OWNERS,
        ]) {
            assert!(std::ptr::eq(moves.1, table), "{}", moves.0);
            let exports: BTreeSet<String> = table
                .iter()
                .map(|&(export, _)| get_export_key(export))
                .collect();
            assert_eq!(exports.len(), table.len(), "{}", moves.0);
            assert!(table.iter().all(|&(_, owner)| owner.starts_with("flight-")));
        }
    }
}

fn create_fixture(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("public_perimeter")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    return root;
}

fn names(values: &[&str]) -> BTreeSet<String> {
    return values.iter().map(|value| value.to_string()).collect();
}

fn read_names(root: &Path) -> BTreeSet<String> {
    let (exports, _) = collect_ts_module_exports(&root.join("index.ts"));
    return exports;
}
