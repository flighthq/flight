mod callback_alias;
mod bitmapfont_format_handles;
mod claim_guard;
mod effect_runner_handles;
mod entity_node_seam;
mod function_values;
mod host_seam;
mod native_bindings;
mod out_alias;
mod public_perimeter;
mod reachability;
mod registry_carrier;
mod registry_tokens;
mod render_pass_bracket;
mod renderer_handles;
mod root_census;
mod signal_identity;
mod signal_lowering;
mod skeleton3d_joint_cloner;
mod signal_ref_connect;
mod spritesheet_format_handles;
mod textureatlas_format_handles;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use quote::ToTokens;

// `#[repr(u32)]` unit enums by name, each with its owning crate and variants in declaration order.
// A name two crates both define is not known: an enum's identity is its owning crate plus name, so
// a same-named enum elsewhere can never stand in for it.
static KNOWN_ENUMS: OnceLock<BTreeMap<String, KnownEnum>> = OnceLock::new();
// Fieldless `#[repr(u8)]` unit enums by name. They cross only as struct-field accessors, read by
// value as their u32 discriminant and written through the same validated conversion as known enums;
// function parameters and returns of these types keep their existing (unlowered) treatment.
static FIELD_ENUMS: OnceLock<BTreeMap<String, KnownEnum>> = OnceLock::new();
// Field-enum accessors, held back from their struct's output so they join the C surface only when
// the struct itself is reachable (like record-list element accessors).
static FIELD_ENUM_ACCESSORS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
// Each ownership-skipped function's owned inputs that no generated function produces, so the
// residual row names the carrier it waits on.
static OWNERSHIP_BLOCKERS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
// Enums whose variants are each a unit or carry one unnamed payload, by name, with each variant and
// its payload type in declaration order. A name two crates both define is left out, as for
// `KNOWN_ENUMS`.
static PAYLOAD_ENUMS: OnceLock<BTreeMap<String, Vec<(String, Option<String>)>>> = OnceLock::new();

// `pub type X = <scalar>;` aliases (`StatusBarStyleEntryHandle = i32`) by name: a handle or id
// spelled as an alias crosses C by value as its scalar, never boxed. A family kind alias
// (`SpritesheetFormatKind = Kind`) resolves to `Kind`, so it crosses as the kind's text. A name any
// scanned crate also gives a struct, an enum or a second alias is left out, so resolution never
// guesses.
static SCALAR_ALIASES: OnceLock<BTreeMap<String, String>> = OnceLock::new();

#[derive(Debug)]
struct KnownEnum {
    owner: String,
    variants: Vec<String>,
}

fn known_enum_name(ty: &str) -> Option<String> {
    fn resolve(ty: &str, depth: usize) -> Option<String> {
        if depth > 8 {
            return None;
        }
        if KNOWN_ENUMS
            .get()
            .is_some_and(|enums| enums.contains_key(ty))
        {
            return Some(ty.to_string());
        }
        let definitions = TYPE_DEFINITIONS.get()?.get(ty)?;
        let mut names = definitions.iter().map(|(_, definition)| match definition {
            TypeDefinition::Alias(target) => resolve(target, depth + 1),
            TypeDefinition::Nominal { .. } | TypeDefinition::GenericAlias => None,
        });
        let first = names.next()??;
        names
            .all(|name| name.as_ref() == Some(&first))
            .then_some(first)
    }

    resolve(ty, 0)
}

fn is_known_enum(ty: &str) -> bool {
    known_enum_name(ty).is_some()
}

fn is_field_enum(ty: &str) -> bool {
    FIELD_ENUMS
        .get()
        .is_some_and(|enums| enums.contains_key(ty))
}

fn get_field_enum_conversion(ty: &str, value: &str) -> String {
    let known = &FIELD_ENUMS.get().unwrap()[ty];
    let qualified = qualify_type(ty);
    let variants: Vec<String> = known
        .variants
        .iter()
        .map(|variant| format!("{qualified}::{variant}"))
        .collect();
    format!("ffi_enum_from_u32!({value}, [{}])", variants.join(", "))
}

// `ffi_enum_from_u32!(value, [Enum::A, Enum::B])` over every variant of the known enum `ty`.
fn get_enum_conversion(ty: &str, value: &str) -> String {
    let known_name = known_enum_name(ty).unwrap();
    let known = &KNOWN_ENUMS.get().unwrap()[&known_name];
    let qualified = qualify_type(ty);
    let variants: Vec<String> = known
        .variants
        .iter()
        .map(|variant| format!("{qualified}::{variant}"))
        .collect();
    format!("ffi_enum_from_u32!({value}, [{}])", variants.join(", "))
}

// A Rust binding name for a parameter, without the raw-identifier prefix (`r#type` -> `type`).
fn get_binding_name(name: &str) -> String {
    name.trim_start_matches("r#")
        .trim_start_matches('_')
        .to_string()
}

// The callback aliases a parameter may be spelled with and still lower as a C callback: each is
// resolved from its one source definition to its `Arc<dyn Fn(..)>` target. The list is policy, not
// discovery: the scanned crates define about three hundred callback aliases, most of them host
// capability or registry handler shapes that other policies keep out of the C surface, so each one
// is admitted by name. IpcInvokeHandler (returns a future) and IpcMessageListener (takes
// `&[AnySlot]`) are absent because their payloads have no C lowering yet, aliased or not.
const LOWERED_CALLBACK_ALIASES: &[&str] = &[
    "AnyInteractionSignalSlot",
    "FileWatchListener",
    "HitTestFunction",
    "HitTestPreciseFunction",
    "InputRepeatCallback",
    "LogPredicate",
    "SignalSlot",
];

// The checked definitions of `LOWERED_CALLBACK_ALIASES`; set once after scanning.
static CALLBACK_ALIASES: OnceLock<BTreeMap<String, callback_alias::CallbackAlias>> =
    OnceLock::new();

// Every public callable alias by canonical signature; set once after scanning. A skipped public
// function whose signature names exactly one of them crosses as that alias's value.
static FUNCTION_VALUE_ALIASES: OnceLock<
    BTreeMap<String, Vec<function_values::FunctionValueAlias>>,
> = OnceLock::new();

// Every named type's definitions, from source, for by-value ownership; each is flagged with whether
// its crate root re-exports it by name, which picks the SDK's meaning when two crates share a name.
// Type names that some scanned crate's root re-exports, and type names reachable only through one
// crate's contract module, keyed to that module. A signature type that is contract-only must be
// named through `flight_sdk::<module>::contract`, since the SDK root glob never sees it.
static ROOT_TYPE_NAMES: OnceLock<BTreeSet<String>> = OnceLock::new();
static CONTRACT_ONLY_TYPE_MODULES: OnceLock<BTreeMap<String, String>> = OnceLock::new();

fn collect_type_lanes(crates_dir: &Path) -> (BTreeSet<String>, BTreeMap<String, String>) {
    let mut root = BTreeSet::new();
    let mut contract: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for dir_name in SCAN_CRATES {
        let src_dir = crates_dir.join(dir_name).join("src");
        let lib = src_dir.join("lib.rs");
        if !lib.exists() {
            continue;
        }
        root.extend(root_census::collect_module_exports(&src_dir, &lib).types);
        let contract_path = src_dir.join("contract.rs");
        if contract_path.exists() {
            let module = package_module_name(&src_dir);
            for name in root_census::collect_module_exports(&src_dir, &contract_path).types {
                contract.entry(name).or_default().insert(module.clone());
            }
        }
    }
    let contract_only = contract
        .into_iter()
        .filter(|(name, modules)| !root.contains(name) && modules.len() == 1)
        .map(|(name, modules)| (name, modules.into_iter().next().unwrap()))
        .collect();
    return (root, contract_only);
}

// SDK types every definition of which derives `Clone` (or `Copy`): an out-parameter wrapper can
// snapshot an aliased input of such a type before the call.
fn collect_result_aliases(crates_dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for dir_name in SCAN_CRATES {
        let src_dir = crates_dir.join(dir_name).join("src");
        if !src_dir.exists() {
            continue;
        }
        for path in collect_rust_source_files(&src_dir) {
            let Ok(content) = root_census::read_source_text(&path) else {
                continue;
            };
            let Ok(file) = root_census::parse_rust_source(&content) else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Type(alias) = item else {
                    continue;
                };
                if !matches!(alias.vis, syn::Visibility::Public(_))
                    || !alias.generics.params.is_empty()
                {
                    continue;
                }
                let target = normalize_token_type(&alias.ty.to_token_stream().to_string());
                if target.starts_with("Result<") && target.ends_with("FlightError>") {
                    out.insert(alias.ident.to_string(), target);
                }
            }
        }
    }
    return out;
}

fn collect_clone_types(crates_dir: &Path) -> BTreeSet<String> {
    return collect_derive_types(crates_dir, &["Clone", "Copy"]);
}

// SDK types every definition of which derives one of `derives`.
fn collect_derive_types(crates_dir: &Path, derives: &[&str]) -> BTreeSet<String> {
    let mut verdicts: BTreeMap<String, bool> = BTreeMap::new();
    for dir_name in SCAN_CRATES {
        let Ok(entries) = fs::read_dir(crates_dir.join(dir_name).join("src")) else {
            continue;
        };
        let mut paths: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| root_census::is_library_path(path))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(file) = root_census::parse_rust_source(
                &root_census::read_source_text(&path).unwrap_or_default(),
            ) else {
                continue;
            };
            for item in &file.items {
                let (ident, attrs) = match &item {
                    syn::Item::Struct(value) => (&value.ident, &value.attrs),
                    syn::Item::Enum(value) => (&value.ident, &value.attrs),
                    _ => continue,
                };
                let clone = attrs.iter().any(|attribute| {
                    attribute.path().is_ident("derive")
                        && attribute
                            .to_token_stream()
                            .to_string()
                            .split(|c: char| !c.is_alphanumeric())
                            .any(|word| derives.contains(&word))
                });
                let verdict = verdicts.entry(ident.to_string()).or_insert(true);
                *verdict &= clone;
            }
        }
    }
    return verdicts
        .into_iter()
        .filter_map(|(name, clone)| clone.then_some(name))
        .collect();
}

static CLONE_TYPES: OnceLock<BTreeSet<String>> = OnceLock::new();
// Scanned crates' `pub type X = Result<T, FlightError>;` aliases: an `async fn` returning `X`
// settles fallibly with `T`, so its rejection reaches C as the completion error string.
static RESULT_ALIASES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
// Plain records: public structs whose every field is public and a scalar or `String`, by name, with
// their fields in declaration order. C can build one from parallel field arrays.
static RECORD_TYPES: OnceLock<BTreeMap<String, Vec<(String, String)>>> = OnceLock::new();

fn collect_record_types(crates_dir: &Path) -> BTreeMap<String, Vec<(String, String)>> {
    let mut records: BTreeMap<String, Option<Vec<(String, String)>>> = BTreeMap::new();
    for dir_name in SCAN_CRATES {
        let Ok(entries) = fs::read_dir(crates_dir.join(dir_name).join("src")) else {
            continue;
        };
        let mut paths: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| root_census::is_library_path(path))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(file) = root_census::parse_rust_source(
                &root_census::read_source_text(&path).unwrap_or_default(),
            ) else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Struct(value) = item else {
                    continue;
                };
                if !matches!(value.vis, syn::Visibility::Public(_)) {
                    continue;
                }
                let mut fields = Vec::new();
                let mut plain = !value.fields.is_empty();
                for field in &value.fields {
                    let ty = field.ty.to_token_stream().to_string().replace(' ', "");
                    match &field.ident {
                        Some(ident)
                            if matches!(field.vis, syn::Visibility::Public(_))
                                && (is_scalar(&ty) || ty == "String") =>
                        {
                            fields.push((ident.to_string(), ty));
                        }
                        _ => plain = false,
                    }
                }
                let entry = records.entry(value.ident.to_string()).or_insert(None);
                // A name two crates define is not a record: its identity is ambiguous.
                *entry = if entry.is_none() && plain {
                    Some(fields)
                } else {
                    None
                };
            }
        }
    }
    return records
        .into_iter()
        .filter_map(|(name, fields)| Some((name, fields?)))
        .collect();
}

static TYPE_DEFINITIONS: OnceLock<BTreeMap<String, Vec<(bool, TypeDefinition)>>> = OnceLock::new();

// Exact Rust types C can hold as an owned box because some generated wrapper produces that box.
// The set is discovered to a fixed point before emission: a consumer can depend on a producer, but
// a cycle of consumers can never invent its own initial handle.
static PRODUCIBLE_TYPES: OnceLock<Mutex<BTreeSet<String>>> = OnceLock::new();
// Owned unions whose only producers are their generated variant constructors, which are emitted
// after the scanned wrappers. They seed the producer fixed point, and generation asserts that a
// variant constructor for each one was emitted.
const VARIANT_PRODUCED_TYPES: &[&str] = &["flight_sdk::LogDataOrProvider"];
// Options records taken by value whose only producer is their generated field constructor, which
// is emitted after the scanned wrappers. They seed the fixed point the same way, and generation
// asserts that each constructor was emitted.
const OPTIONS_PRODUCED_TYPES: &[&str] = &[
    "flight_sdk::MeshGeometryFromAttributesOptions",
    "flight_sdk::MeshGeometryOptions",
    "flight_sdk::TilemapImportOptions",
];
// Signal owners C only holds as a shared `Ref` handle; set once before the signal inventory report.
static REF_OWNED_SIGNAL_OWNERS: OnceLock<BTreeSet<String>> = OnceLock::new();
// The one generation this process runs; set first by `generate`.
static GENERATE_CONFIG: OnceLock<GenerateConfig> = OnceLock::new();

// Node kinds are discovered from the SDK's implementation macros before any ABI lowering. This
// keeps every concrete node producer on the one FlightNode carrier without a hand-maintained list
// that can silently miss a newly exported node kind.
static NODE_TYPES: OnceLock<BTreeMap<String, NodeKind>> = OnceLock::new();

// The field views of the opaque dyn traits C upcasts to (`Physics3DJoint::fields`); set before
// the per-crate field accessors so a view's struct gets handle accessors instead of raw ones.
static DYN_FIELD_VIEWS: OnceLock<Vec<DynFieldView>> = OnceLock::new();

// A borrowed T can use a Ref<T> handle only when T has no owned-value producer. Dual-produced
// types deliberately retain their historical raw-pointer borrowing ABI in this item and are
// reported with the exact generated functions that borrow them.
static BORROW_PRODUCTION: OnceLock<BorrowProduction> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodeKind {
    Node,
    Node2D,
    Node3D,
}

#[derive(Default)]
struct BorrowProduction {
    // Every scanned public SDK function, lowered or not: a generated accessor never takes a name an
    // SDK function owns, so a binding derived from that function cannot meet a different wrapper.
    function_names: BTreeSet<String>,
    ref_producers: BTreeMap<String, BTreeSet<String>>,
    // The Ref producers whose return is nullable cannot seed a required shared handle by
    // themselves, just as nullable owned-value producers cannot seed an owned carrier.
    optional_ref_producers: BTreeMap<String, BTreeSet<String>>,
    owned_producers: BTreeMap<String, BTreeSet<String>>,
    // The owned producers whose return is `Option<T>`: a nullable return cannot establish that C
    // obtains the value, so the reachability graph never seeds from one, and neither does the seam rule.
    optional_owned_producers: BTreeMap<String, BTreeSet<String>>,
    borrowers: BTreeMap<String, BTreeSet<String>>,
    // Functions that borrow the shared handle itself (`&Ref<T>`), rather than locking that handle
    // and borrowing its pointee as `&T`.
    ref_borrowers: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Clone, Debug, PartialEq)]
enum TypeDefinition {
    // A struct or enum and whether its derive list includes `Copy`.
    Nominal { copy: bool },
    // A non-generic `pub type` alias and its target.
    Alias(String),
    // A generic alias, whose by-value ownership the generator does not reason about.
    GenericAlias,
}

// How a by-value parameter of a named type crosses the C ABI (agents/ffi-public-lane.md).
#[derive(Clone, Copy, Debug, PartialEq)]
enum OwnedParam {
    // `Copy`: read from the caller's pointer; the caller keeps its value.
    Copied,
    // A `Ref`/`Arc` handle: cloned from the caller's borrowed handle; the caller keeps its handle.
    Cloned,
    // Non-`Copy`: the caller's FFI-owned box is consumed and must not be used again.
    Transferred,
}

const QUALIFIER: &str = "flight_sdk";

// The GL backend crates, scanned only with the `host-sdl` feature: a C caller reaches a GL render
// state only through a host that owns a current GL context, so the default library, header and
// HashLink shim carry none of them.
const GL_SCAN_CRATES: &[&str] = &[
    "flight-effects-gl",
    "flight-render-gl",
    "flight-scene2d-gl",
    "flight-scene3d-gl",
];

const SCAN_CRATES: &[&str] = &[
    "flight-abc",
    "flight-accessibility",
    "flight-adjustments",
    "flight-animation",
    "flight-app",
    "flight-assets",
    "flight-audio",
    "flight-binpack",
    "flight-bitmap",
    "flight-bitmapfont",
    "flight-bitmapfont-formats",
    "flight-bitmaptext",
    "flight-buffer",
    "flight-camera",
    "flight-camera-controls",
    "flight-capture",
    "flight-clip",
    "flight-clipboard",
    "flight-clock",
    "flight-collision",
    "flight-color",
    "flight-command",
    "flight-compression",
    "flight-connectivity",
    "flight-debug",
    "flight-device",
    "flight-dialog",
    "flight-easing",
    "flight-effects",
    "flight-effects-wgpu",
    "flight-encoding",
    "flight-entity",
    "flight-filesystem",
    "flight-flow",
    "flight-font",
    "flight-font-formats",
    "flight-geolocation",
    "flight-geometry",
    "flight-gizmo",
    "flight-glyphatlas",
    "flight-gui",
    "flight-haptics",
    "flight-host",
    "flight-image",
    "flight-image-codec",
    "flight-importdiagnostics",
    "flight-input",
    "flight-interaction",
    "flight-intl",
    "flight-ipc",
    "flight-keyboard",
    "flight-layout",
    "flight-lifecycle",
    "flight-lighting",
    "flight-loader",
    "flight-log",
    "flight-materials",
    "flight-math",
    "flight-media",
    "flight-mediasession",
    "flight-menu",
    "flight-meshgeometry",
    "flight-midi",
    "flight-motionpath",
    "flight-movieclip",
    "flight-net",
    "flight-node",
    "flight-notification",
    "flight-particleemitter",
    "flight-particles",
    "flight-particles-formats",
    "flight-path",
    "flight-path-boolean",
    "flight-path-formats",
    "flight-permissions",
    "flight-physics2d",
    "flight-physics2d-abi",
    "flight-physics3d",
    "flight-physics3d-abi",
    "flight-picking",
    "flight-platform",
    "flight-power",
    "flight-preferences",
    "flight-protocol",
    "flight-quadbatch",
    "flight-regexp",
    "flight-registry",
    "flight-render",
    "flight-render-wgpu",
    "flight-requirement",
    "flight-requirement-catalog",
    "flight-requirement-codegen",
    "flight-resource",
    "flight-scene-document",
    "flight-scene2d",
    "flight-scene2d-formats",
    "flight-scene2d-resources",
    "flight-scene2d-wgpu",
    "flight-scene3d",
    "flight-scene3d-formats",
    "flight-scene3d-resources",
    "flight-scene3d-wgpu",
    "flight-screen",
    "flight-selection",
    "flight-sensors",
    "flight-shading",
    "flight-shape",
    "flight-shape-formats",
    "flight-share",
    "flight-shell",
    "flight-shortcut",
    "flight-signals",
    "flight-skeleton2d",
    "flight-skeleton2d-formats",
    "flight-skeleton3d",
    "flight-snapshot",
    "flight-socket",
    "flight-spatial",
    "flight-spring",
    "flight-spritesheet",
    "flight-spritesheet-formats",
    "flight-statechart",
    "flight-statusbar",
    "flight-stream",
    "flight-surface",
    "flight-swf",
    "flight-text",
    "flight-text-markup",
    "flight-textbidi",
    "flight-textformat",
    "flight-textinput",
    "flight-textlayout",
    "flight-textsegment",
    "flight-textshaper",
    "flight-texture",
    "flight-texture-formats",
    "flight-textureatlas",
    "flight-textureatlas-formats",
    "flight-tilemap",
    "flight-tilemap-formats",
    "flight-timeline",
    "flight-tokens",
    "flight-tray",
    "flight-tween",
    "flight-updater",
    "flight-useragent",
    "flight-velocity",
    "flight-video",
    "flight-xml",
];

const DYN_OPAQUE_TRAITS: &[(&str, &str)] = &[
    ("Node", "NodeRef"),
    ("Node2D", "Node2DRef"),
    ("Node3D", "Node3DRef"),
    ("Effect", "EffectRef"),
    ("Surface", "SurfaceRef"),
    ("TextureSource", "TextureSourceRef"),
    ("Physics2DJoint", "Physics2DJointRef"),
    ("Physics3DJoint", "Physics3DJointRef"),
];

const DYN_MONO_TRAITS: &[(&str, &[&str])] = &[
    (
        "Material",
        &[
            "Material2DFields",
            "Material3DFields",
            "MaterialFields",
            "ShadedMaterial",
            "StandardMaterial",
        ],
    ),
    ("Material3D", &["Material3DFields"]),
    ("TextureVariant", &["Texture"]),
    ("TextureUvTransform", &["Texture"]),
    (
        "Adjustment",
        &[
            "BrightnessContrastAdjustment",
            "ChannelMixerAdjustment",
            "ColorBlindSimulationAdjustment",
            "ColorGradeAdjustment",
            "ColorMatrixAdjustment",
            "ColorScaleBiasAdjustment",
            "ExposureAdjustment",
            "GrayscaleAdjustment",
            "HueSaturationAdjustment",
            "InvertAdjustment",
            "LiftGammaGainAdjustment",
            "LookupTableGradeAdjustment",
            "SepiaAdjustment",
            "TintAdjustment",
        ],
    ),
    (
        "Modifier",
        &[
            "AnimatedNormalModifier",
            "DissolveModifier",
            "EmissiveModifier",
            "EnvReflectModifier",
            "FogModifier",
            "RimModifier",
            "ToonModifier",
            "VertexDisplaceModifier",
        ],
    ),
    (
        "Light",
        &[
            "AmbientLight",
            "DirectionalLight",
            "Environment",
            "HemisphereLight",
        ],
    ),
    ("PunctualLight", &["PointLight", "SpotLight"]),
    (
        "PhotometricLightLike",
        &["AmbientLight", "DirectionalLight", "HemisphereLight"],
    ),
    (
        "Skeleton2DConstraint",
        &[
            "Skeleton2DIkConstraint",
            "Skeleton2DPathConstraint",
            "Skeleton2DTransformConstraint",
        ],
    ),
    (
        "Physics2DJoint",
        &[
            "Physics2DDistanceJoint",
            "Physics2DGearJoint",
            "Physics2DMouseJoint",
            "Physics2DPrismaticJoint",
            "Physics2DPulleyJoint",
            "Physics2DRevoluteJoint",
            "Physics2DRopeJoint",
            "Physics2DWeldJoint",
            "Physics2DWheelJoint",
        ],
    ),
    (
        "Physics3DJoint",
        &[
            "Physics3DBallAndSocketJoint",
            "Physics3DConeTwistJoint",
            "Physics3DDistanceJoint",
            "Physics3DFixedJoint",
            "Physics3DGeneric6DofJoint",
            "Physics3DHingeJoint",
            "Physics3DSliderJoint",
        ],
    ),
];

// Provider future aliases (`Pin<Box<dyn Future<Output = ...> + Send>>`) that cross the ABI as a
// completion callback. `true` marks an alias whose output is `Result<T, FlightError>`; the callback
// receives `T` and a null error, or the empty carrier and an owned error string.
const ASYNC_FUTURE_ALIASES: &[(&str, bool)] = &[
    ("AppProviderFuture", true),
    ("DialogProviderFuture", true),
    ("FileSystemProviderFuture", true),
    ("TrayFuture", false),
    ("VideoProviderFuture", true),
];

// Behavior-bearing values with established Arc or borrowed-slice carriers. The outer carrier owns
// the lifetime contract; bare callback/guard wrappers remain excluded below.
const EXTENSION_POINT_TYPES: &[&str] = &[
    "GlyphOutlineSource",
    "RiveCoreObjectHandler",
    "SpritesheetFormatEntry",
    "StorageMigration",
    "TextureAtlasFormatEntry",
];
const OPAQUE_FALLBACK_EXCLUDED_TYPES: &[&str] = &[
    "BitmapTextMissingGlyphGuard",
    "FileDialogHandleOperations",
    "LayoutResolver",
    "TextInputCopyCallback",
];
// Plain Clone data handles whose visible producer is borrowed. These cross by cloning from a
// caller-retained pointer, never by reconstructing ownership with Box::from_raw.
const CALLER_RETAINED_CLONE_TYPES: &[&str] = &["ParticleFormatCodec"];
const SAFETY_POLICY_SKIP_FNS: &[&str] = &[
    // The three RenderTexture borrows must be proven pairwise distinct or grouped under one lock;
    // the current ABI only arbitrates two same-allocation borrows.
    "apply_blur_effect_to_gl_render_textures",
    "apply_gaussian_blur_to_gl_render_textures",
    "apply_gl_effects_to_render_texture",
    "apply_wgpu_effects_to_render_texture",
    "enable_clip_guards",
    "enable_statechart_guards",
    // The capability contains a host-supplied Arc<dyn Fn>; C cannot construct it soundly.
    "get_connectivity_online",
];
// GL backend sources outside the generated surface, scanned only with the `host-sdl` feature.
// Each decision is literal, like the WGPU list below: a GL function the host section lowers over
// its tokens is named here as such, so it cannot also be emitted as an ordinary scanned wrapper.
const GL_BACKEND_POLICY_SKIP_FNS: &[(&str, &str, &str)] = &[
    (
        "begin_gl_render_pass",
        "bracket_policy_skip",
        "emitted by the SDL GL host section's pass bracket",
    ),
    (
        "begin_gl_cube_render_face",
        "nested_bracket_policy_skip",
        "cube face pass nests inside a caller-owned cube target outside the host bracket",
    ),
    (
        "begin_gl_effect_pass",
        "nested_bracket_policy_skip",
        "nested effect pass borrows a caller-owned render pass",
    ),
    (
        "clear_gl_render_target",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "clear_gl_render_target_attachments",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "create_external_gl_texture",
        "native_layout_policy_skip",
        "consumes native GL texture ownership",
    ),
    (
        "create_gl_cube_render_target",
        "host_seam_policy_skip",
        "the SDL GL host section lends this target through its render state's host",
    ),
    (
        "create_gl_render_state",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "create_gl_render_view_resources",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "create_gl_render_texture_pool",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "create_gl_screen_render_target",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "end_gl_cube_render_face",
        "nested_bracket_policy_skip",
        "cube face pass nests inside a caller-owned cube target outside the host bracket",
    ),
    (
        "end_gl_effect_pass",
        "nested_bracket_policy_skip",
        "nested effect pass borrows a caller-owned render pass",
    ),
    (
        "end_gl_render_pass",
        "bracket_policy_skip",
        "emitted by the SDL GL host section's pass bracket",
    ),
    (
        "get_gl_environment_capture_texture",
        "native_layout_policy_skip",
        "returns a native GL texture name",
    ),
    (
        "get_gl_current_render_pass",
        "host_seam_policy_skip",
        "the SDL GL host section borrows the state's registered open-pass token instead of lending a copy",
    ),
    (
        "get_gl_quad_material_renderer",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "get_gl_shape_rasterizer",
        "backend_behavior_policy_skip",
        "optional SDK callback has no declared C ownership contract",
    ),
    (
        "gl_bevel_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_bitmap_displacement_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_blend_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_bloom_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_blur_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_bokeh_depth_of_field_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_camera_motion_blur_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_chromatic_aberration_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_composite_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_contact_shadows_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_convolution_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_crt_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_custom_shader_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_directional_blur_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_displacement_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_dither_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_drop_shadow_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_film_grain_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_fxaa_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_glitch_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_god_rays_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_gradient_bevel_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_gradient_glow_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_halftone_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_inner_glow_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_inner_shadow_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_kuwahara_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_lens_dirt_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_lens_distortion_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_lens_flare_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_median_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_motion_blur_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_node2d_velocity_writer",
        "backend_behavior_policy_skip",
        "SDK-owned velocity hook receives a private borrow-scoped context",
    ),
    (
        "gl_outer_glow_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_outline_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_particle_emitter2d_velocity_writer",
        "backend_behavior_policy_skip",
        "SDK-owned velocity hook receives a private borrow-scoped context",
    ),
    (
        "gl_pixelate_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_posterize_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_radial_blur_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_scanlines_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_screen_space_fog_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_sharpen_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_sketch_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_smaa_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_ssao_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_tilt_shift_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_tone_map_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_vignette_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "gl_white_balance_effect_runner",
        "backend_behavior_policy_skip",
        "SDK-owned effect hook receives a private borrow-scoped context",
    ),
    (
        "is_gl_bitmap_displacement_effect_resolvable",
        "trait_carrier_policy_skip",
        "borrowed dyn Effect has no declared FFI trait carrier",
    ),
    (
        "is_gl_custom_shader_effect_resolvable",
        "trait_carrier_policy_skip",
        "borrowed dyn Effect has no declared FFI trait carrier",
    ),
    (
        "is_gl_effect_resolvable",
        "trait_carrier_policy_skip",
        "borrowed dyn Effect has no declared FFI trait carrier",
    ),
    (
        "present_gl_render_target",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "register_gl_blend_effect_backdrop",
        "native_layout_policy_skip",
        "consumes a native GL texture name",
    ),
    (
        "register_gl_compressed_texture_upload",
        "backend_behavior_policy_skip",
        "toggles an SDK-internal upload hook through a unit placeholder with no C meaning",
    ),
    (
        "register_gl_shape_rasterizer",
        "backend_behavior_policy_skip",
        "optional rasterizer callback has no declared C teardown contract",
    ),
    (
        "register_gl_quad_material_renderer",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "render_gl_scene3d",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "resolve_gl_quad_material_renderer",
        "host_seam_policy_skip",
        "the SDL GL host section lowers it over host-issued tokens",
    ),
    (
        "resolve_gl_texture",
        "native_layout_policy_skip",
        "returns a native GL texture name",
    ),
    (
        "set_gl_effect_velocity_texture",
        "native_layout_policy_skip",
        "consumes an optional native GL texture name",
    ),
];
// WGPU backend sources outside the declared render sequence. Each decision is literal so a new
// backend export fails the public-skip census instead of inheriting a pattern-based exemption.
const WGPU_BACKEND_POLICY_SKIP_FNS: &[(&str, &str, &str)] = &[
    (
        "begin_wgpu_effect_pass",
        "nested_bracket_policy_skip",
        "nested effect pass borrows a caller-owned render pass",
    ),
    (
        "begin_wgpu_render_pass",
        "bracket_policy_skip",
        "emitted by the borrow-erased bracket table",
    ),
    (
        "create_external_wgpu_texture",
        "native_layout_policy_skip",
        "consumes native wgpu Texture ownership",
    ),
    (
        "create_wgpu_texture_render_target",
        "native_layout_policy_skip",
        "native wgpu TextureFormat has no declared C layout",
    ),
    (
        "end_wgpu_effect_pass",
        "nested_bracket_policy_skip",
        "nested effect pass consumes a caller-owned render-pass borrow",
    ),
    (
        "end_wgpu_render_pass",
        "bracket_policy_skip",
        "emitted by the borrow-erased bracket table",
    ),
    (
        "get_wgpu_shape_rasterizer",
        "backend_behavior_policy_skip",
        "optional SDK callback has no declared C ownership contract",
    ),
    (
        "is_wgpu_bitmap_displacement_effect_resolvable",
        "trait_carrier_policy_skip",
        "borrowed dyn Effect has no declared FFI trait carrier",
    ),
    (
        "is_wgpu_effect_resolvable",
        "trait_carrier_policy_skip",
        "borrowed dyn Effect has no declared FFI trait carrier",
    ),
    (
        "register_wgpu_shape_rasterizer",
        "backend_behavior_policy_skip",
        "optional rasterizer callback has no declared C teardown contract",
    ),
    (
        "render_into_wgpu_render_texture",
        "scoped_callback_policy_skip",
        "scoped FnOnce borrows a render pass without a C callback contract",
    ),
    (
        "render_wgpu_environment_skybox",
        "bracket_policy_skip",
        "emitted by the borrow-erased bracket table",
    ),
    (
        "render_wgpu_scene2d",
        "bracket_policy_skip",
        "emitted by the borrow-erased bracket table",
    ),
    (
        "render_wgpu_scene3d",
        "bracket_policy_skip",
        "emitted by the borrow-erased bracket table",
    ),
    (
        "set_wgpu_effect_velocity_texture",
        "native_layout_policy_skip",
        "consumes optional native wgpu Texture ownership",
    ),
];
// Public extension points whose behavior values cannot be authored by C or HashLink. The plural
// bulk registration functions are deliberately not here: they consume no caller behavior and
// install only SDK-owned handlers.
const EXTENSION_POLICY_SKIP_FNS: &[&str] = &[
    "allocate_glyph_rasterizer_backend_from_glyph_outline_source",
    "init_bounds_rectangle_runtime_trait",
    "init_transform2d_runtime_trait",
    "initialize_glyph_rasterizer_backend_from_glyph_outline_source",
    "lerp_effect",
    "migrate_storage",
    "register_dragon_bones_section_handler",
    "register_dragon_bones_timeline_handler",
    "register_log_serializer",
    "register_rive_core_object_handler",
    "register_skeleton_2d_json_analyzer",
    "register_spine_json_section_handler",
    "register_spine_json_timeline_handler",
    "register_spine_skeleton_binary_parser",
];
// These public functions install or retain caller-authored behavior objects. Their surrounding
// data handles do not turn those callbacks, provider operations or function pointers into plain
// data, so a generic opaque fallback would erase the lifetime and teardown contract.
const BEHAVIOR_POLICY_SKIP_FNS: &[&str] = &[
    "create_file_dialog_handle",
    "dispatch_selectable_rich_text_key_down",
    "dispatch_text_input_key_down",
    "register_layout_resolver",
    "set_bitmap_text_missing_glyph_guard",
];
// This opt-in diagnostic guard retains a caller-supplied live clock and returns guard teardown.
// It is an extension boundary, unlike the immediate consumption callbacks Task M lowers below.
const GUARD_POLICY_SKIP_FNS: &[&str] = &["enable_scene3d_resource_failure_guards"];
// Marks a C pointer parameter that lowers a Rust `Option`; reachability reads it, the header does not.
const NULLABLE_PARAM_DOC_PREFIX: &str = "flight-ffi nullable|";
// SDK types C only ever receives as a shared `Ref` handle (their factory returns one) but whose
// functions borrow the value. Their `&T`/`&mut T` parameters lower to that handle, read- or
// write-locked for the call, as the SDK's own retained connectors lock it. Listed explicitly: the
// same gap exists for other Ref-produced types and is a separate ABI decision.
const REF_LOCKED_PARAM_TYPES: &[&str] = &["InteractionManager"];
// The header contract every `flight_connect_<payload>_signal` carries.
const ASYNC_UNIT_COMPLETION_CONTRACT: &str = "complete_fn runs exactly once: complete_fn(complete_ctx, true, NULL) when the operation fulfils, or complete_fn(complete_ctx, false, error) when it rejects, refuses an argument, panics or is dropped before it settles (a host that discards a pending operation), where error is a caller-owned string released with flight_free_string. A NULL complete_fn starts nothing. A dropped completion runs on whichever thread releases the operation, which may be inside host teardown, so complete_fn should not call back into that host; an operation its host keeps pending forever never completes.";
const ASYNC_OUT_COMPLETION_CONTRACT: &str = "out is a record the caller owns, such as one from its flight_create_* constructor; the call lends it to the operation and never frees it. A call refused before it starts (a NULL or invalid argument) completes with complete_fn(complete_ctx, NULL, error) without touching out. Once started, complete_fn runs exactly once with out itself as its value: written, with a NULL error, when the operation fulfils; as the operation left it, with an error, when it rejects, panics or is dropped before it settles (a host that discards a pending operation). error is a caller-owned string released with flight_free_string. Do not use or free out until complete_fn runs. A NULL complete_fn starts nothing and leaves out untouched. A dropped completion runs on whichever thread releases the operation, which may be inside host teardown, so complete_fn should not call back into that host; an operation its host keeps pending forever never completes.";
const FILTER_LOG_SINK_CONTRACT: &str = "Returns an owned sink that forwards an entry to target only when predicate_fn(predicate_ctx, entry) returns true. predicate_fn runs synchronously on each thread that logs to a state this sink is installed on, directly or inside another sink, with no log state lock held; entry is borrowed for that call only. Calls from different threads may overlap, so predicate_fn and predicate_ctx must be thread-safe. NULL target or predicate_fn returns NULL without calling predicate_release. Otherwise predicate_release(predicate_ctx) (nullable) runs exactly once, with no log state lock held, on whichever thread drops the last clone of the returned sink: the last flight_free_log_sink, a state replacing or clearing it, a state's last handle being freed, or an emit that finishes after the sink was replaced. No predicate call runs after it; freeing the returned handle only releases that handle's clone.";
const SIGNAL_CONNECT_CONTRACT: &str = "Connects callback_fn(callback_ctx, payload) to signal and returns an owned connection; NULL signal or callback_fn returns NULL without connecting and without calling release_fn. Callbacks run synchronously on the thread that emits the signal; borrowed payload pointers and handles are valid only during the call. release_fn (nullable) receives callback_ctx exactly once, with no signal or scope lock held, when the slot is torn down: flight_free_signal_connection (which disconnects), flight_disconnect_signal_connection, a once connection firing, disconnecting scope, clearing the signal, or dropping the last handle to the signal. The callback never runs after release_fn; a call already running on another thread finishes first, and the connection reports disconnected as soon as it is torn down. release_fn may call back into the signal. Higher priority runs first and equal priorities keep connect order; once disconnects after the first call; scope may be NULL.";
// Item C: the decision for every `Signal<T>` payload on the public perimeter. `connect` emits one
// `flight_connect_<payload>_signal` wrapper whose callback argument follows Task M's lowering
// rules (unit, scalar, checked enum as u32, `&PlainStruct` and `&Ref<T>` as borrowed handles);
// `skip:<reason>` names a payload the callback contract cannot carry. The build fails when the
// inventory holds a payload with no entry here or an entry names a payload that no longer exists,
// so a new public payload is never silently omitted.
const SIGNAL_PAYLOAD_POLICIES: &[(&str, &str)] = &[
    ("()", "connect"),
    (
        "(Notification, String)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(Notification, String, String)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(Ref<TreeViewControllerItem>, bool)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(RenderRegistryTable, Kind)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(String, Unknown)",
        "skip:dynamic `Unknown` payload has no C representation",
    ),
    (
        "(String, Unknown, usize)",
        "skip:dynamic `Unknown` payload has no C representation",
    ),
    (
        "(String, usize, f64)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(Unknown, String)",
        "skip:dynamic `Unknown` payload has no C representation",
    ),
    (
        "(f64, f64)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(i32, i32, i16)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(i32, i32, i32)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(i32, i32, i32, i32)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    (
        "(usize, i32)",
        "skip:tuple payload has no Task M callback carrier",
    ),
    ("AmbientLightReading", "connect"),
    ("AnimationClipEvent", "connect"),
    ("AppLifecycleState", "connect"),
    (
        "AppLifecycleStateBag",
        "skip:dynamic `Unknown` payload has no C representation",
    ),
    ("AppMemoryPressure", "connect"),
    ("ConnectivityConnectionType", "connect"),
    ("ConnectivityStatus", "connect"),
    ("FocusEventData", "connect"),
    ("FrameTick", "connect"),
    ("InputGamepadAxisData", "connect"),
    ("InputGamepadButtonData", "connect"),
    ("InputGamepadConnectData", "connect"),
    ("InputKeyboardData", "connect"),
    ("InputPointerData", "connect"),
    ("InputTextData", "connect"),
    ("InstancedMeshInstanceRemoved", "connect"),
    ("KeyboardEventData", "connect"),
    ("LogEntry", "connect"),
    ("MediaSessionActionDetails", "connect"),
    ("MidiInputMessage", "connect"),
    ("MidiPort", "connect"),
    ("MotionReading", "connect"),
    (
        "NodeRef",
        "skip:node payload waits for Item B's FlightNode carrier",
    ),
    ("Notification", "connect"),
    (
        "Option<HostTextShaperCapability>",
        "skip:host capability construction is withdrawn from the alpha ABI (Task S)",
    ),
    (
        "Option<NodeRef>",
        "skip:node payload waits for Item B's FlightNode carrier",
    ),
    (
        "Option<Ref<GuiDialogEntry>>",
        "skip:optional handle payload has no Task M callback carrier",
    ),
    (
        "Option<Ref<TreeViewControllerItem>>",
        "skip:optional handle payload has no Task M callback carrier",
    ),
    ("OrientationReading", "connect"),
    ("ParticleDeathEvent", "connect"),
    ("ParticleSpawnEvent", "connect"),
    ("PointerEventData", "connect"),
    ("PowerStatus", "connect"),
    ("PowerThermalState", "connect"),
    ("PressureReading", "connect"),
    ("ProximityReading", "connect"),
    ("QuaternionReading", "connect"),
    ("Ref<AssetLoadProgress>", "connect"),
    ("Ref<GuiDialogCloseResult>", "connect"),
    ("Ref<LoadProgress>", "connect"),
    ("Ref<NetProgress>", "connect"),
    ("Ref<Scene3DDocumentLoadProgress>", "connect"),
    ("Ref<ShareResult>", "connect"),
    ("Ref<TreeViewControllerItem>", "connect"),
    (
        "ResourceLoadReports",
        "skip:collection payload has no Task M callback carrier",
    ),
    ("RotationRateReading", "connect"),
    ("Scene2DAudioResourceLoadProgress", "connect"),
    ("Scene2DDocumentFetchProgress", "connect"),
    ("Scene2DImageResourceLoadProgress", "connect"),
    ("Scene3DResourceEvent", "connect"),
    ("Scene3DResourceLoadProgress", "connect"),
    ("ScreenChangeEvent", "connect"),
    ("ScreenInfo", "connect"),
    ("ScreenPermissionState", "connect"),
    ("SocketCloseInfo", "connect"),
    ("SocketMessage", "connect"),
    ("StatusBarInfo", "connect"),
    ("StorageChange", "connect"),
    (
        "String",
        "skip:string payload has no Task M borrowed-string callback carrier",
    ),
    ("TextFieldChangeEvent", "connect"),
    ("TextFieldLinkEvent", "connect"),
    ("TextFieldScrollEvent", "connect"),
    ("TimelineFrameEvent", "connect"),
    ("TrayBalloonEvent", "connect"),
    ("TrayDropEvent", "connect"),
    ("TrayInteractionEvent", "connect"),
    ("TrayMenuSelectionEvent", "connect"),
    (
        "Unknown",
        "skip:dynamic `Unknown` payload has no C representation",
    ),
    (
        "Vec<NodeRef>",
        "skip:node payload waits for Item B's FlightNode carrier",
    ),
    (
        "Vec<String>",
        "skip:collection payload has no Task M callback carrier",
    ),
    (
        "WgpuDeviceLostInfo",
        "skip:Rust-owned String field has no borrowed C struct layout",
    ),
    ("bool", "connect"),
    ("f32", "connect"),
    ("f64", "connect"),
    ("i32", "connect"),
    ("usize", "connect"),
];
// These APIs need a complete typed ownership family before they can cross the ABI: the plain
// Vec<T> handle family carries value elements, so a Vec<LogSink> of shared sinks has no handle yet.
const OWNERSHIP_POLICY_SKIP_FNS: &[&str] = &["create_fanout_log_sink"];
// The SDK compatibility barrel deliberately promotes these leading-underscore font helpers for
// SDK assembly. They remain internal async host plumbing rather than caller-facing ABI. Inventory
// them as source decisions so the barrel cannot silently enlarge or bypass the public perimeter.
const SDK_INTERNAL_CONTRACT_EXPORT_FNS: &[&str] = &[
    "_load_font_face_from_bytes",
    "_load_font_face_from_url",
    "_load_font_face_from_urls",
    "_load_font_faces_from_name",
];

// The literal backend policy decision for `name`: WGPU always, GL when the `host-sdl` feature
// scans the GL crates.
fn get_backend_policy_skip(
    name: &str,
) -> Option<&'static (&'static str, &'static str, &'static str)> {
    return get_backend_policy_skip_fns()
        .into_iter()
        .find(|(function, _, _)| *function == name);
}

fn get_backend_policy_skip_fns() -> Vec<&'static (&'static str, &'static str, &'static str)> {
    let mut decisions: Vec<_> = WGPU_BACKEND_POLICY_SKIP_FNS.iter().collect();
    if is_cargo_feature_enabled("CARGO_FEATURE_HOST_SDL") {
        decisions.extend(GL_BACKEND_POLICY_SKIP_FNS.iter());
    }
    return decisions;
}

fn explicit_skip_category(name: &str) -> Option<&'static str> {
    if let Some((_, category, _)) = get_backend_policy_skip(name) {
        return Some(category);
    }
    if blocked_native_carrier(name).is_some() {
        return Some("host_seam_policy_skip");
    }
    if SAFETY_POLICY_SKIP_FNS.contains(&name) || GUARD_POLICY_SKIP_FNS.contains(&name) {
        return Some("safety_policy_skip");
    }
    if EXTENSION_POLICY_SKIP_FNS.contains(&name) || BEHAVIOR_POLICY_SKIP_FNS.contains(&name) {
        return Some("extension_policy_skip");
    }
    if OWNERSHIP_POLICY_SKIP_FNS.contains(&name) {
        return Some("ownership_policy_skip");
    }
    if SDK_INTERNAL_CONTRACT_EXPORT_FNS.contains(&name) {
        return Some("sdk_internal_contract_export");
    }
    None
}

fn blocked_native_carrier(name: &str) -> Option<&'static str> {
    return public_perimeter::NATIVE_CARRIER_BLOCKED_FNS
        .iter()
        .find_map(|&(function, carrier)| (function == name).then_some(carrier));
}
// Public-function `#[repr(u32)]` unit enums that their crate roots do not re-export, as (enum, SDK
// module). They cross as `u32`, so naming them through the crate's contract module exposes only the
// discriminant, never a contract-lane handle.
const CONTRACT_LANE_ENUMS: &[(&str, &str)] = &[
    ("SpreadMethod", "shape"),
    ("SpritesheetParseDiagnosticSeverity", "spritesheet"),
];
// Public package functions can mention contract-lane types that their package root intentionally
// does not re-export. The SDK mirrors every package as a module, so these types remain nameable
// without widening the SDK root lane.
const CONTRACT_LANE_TYPES: &[(&str, &str)] = &[
    ("AdjustmentRef", "node"),
    ("Attachment2DRef", "skeleton2d"),
    ("AttachmentSkin2D", "skeleton2d"),
    ("BidiClassKernel", "textbidi"),
    ("BidiClassKernelExplanation", "textbidi"),
    ("BidiDirection", "textbidi"),
    ("BidiRun", "textbidi"),
    ("Bone2D", "skeleton2d"),
    ("BoundingBoxAttachment2D", "skeleton2d"),
    ("ClippingAttachment2D", "skeleton2d"),
    ("HitTestContext", "interaction"),
    ("MarkupTagHandler", "text_markup"),
    ("MarkupTagRegistry", "text_markup"),
    ("MeshAttachment2D", "skeleton2d"),
    ("NodeInteractionStateRef", "interaction"),
    ("PathAttachment2D", "skeleton2d"),
    ("PathMeshPool", "path"),
    ("PathMorphBuildResult", "path"),
    ("PointAttachment2D", "skeleton2d"),
    ("RegionAttachment2D", "skeleton2d"),
    ("ShapeBoundsCommandHandler", "shape"),
    ("ShapeGeometryEnd", "shape"),
    ("ShapeJsonFormatOptions", "shape_formats"),
    ("ShapeJsonParseOptions", "shape_formats"),
    ("Skeleton2DClippingAttachmentSlotRange", "skeleton2d"),
    ("Skeleton2DCoercedInterpolation", "skeleton2d"),
    ("Skeleton2DConstraintSolver", "skeleton2d"),
    ("Skeleton2DGuardState", "skeleton2d"),
    ("Slot2D", "skeleton2d"),
    ("StrokePathGeometry", "path"),
    ("SwfAdjustmentRef", "swf"),
    ("SwfGuardStateRef", "swf"),
    ("SwfReader", "swf"),
    ("TextLayoutContext", "text"),
    ("TextLayoutMeasureState", "textlayout"),
    ("TextMarkupExplanation", "text_markup"),
    ("TextMarkupGuardState", "text_markup"),
];

// Explicit instantiations of generic functions at a concrete carrier C already owns: backend render
// states (Item E1), the timer tween `create_tween_timer` returns, and the default tilemap and
// tileset format registries, and number lists. Nothing here is inferred:
// a generic function absent from this table stays outside the scanner, and each entry must name a
// public generic signature whose type parameters are exactly the ones it binds. The output name is
// explicit so a lifecycle pair reads as one (`prepare`/`destroy`) and never collides with an
// existing backend function.
struct DeclaredInstantiation {
    crate_dir: &'static str,
    function: &'static str,
    ffi_name: &'static str,
    type_args: &'static [(&'static str, &'static str)],
}

const DECLARED_INSTANTIATIONS: &[DeclaredInstantiation] = &[
    DeclaredInstantiation {
        crate_dir: "flight-render",
        function: "prepare_scene_2d_render",
        ffi_name: "flight_prepare_wgpu_scene_2d_render",
        type_args: &[("S", "WgpuRenderState")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-render",
        function: "register_node_renderer",
        ffi_name: "flight_register_gl_node_renderer",
        type_args: &[("S", "GlRenderState")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-render",
        function: "register_node_renderer",
        ffi_name: "flight_register_wgpu_node_renderer",
        type_args: &[("S", "WgpuRenderState")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-render",
        function: "destroy_render_state",
        ffi_name: "flight_destroy_wgpu_scene_2d_render",
        type_args: &[("S", "WgpuRenderState")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "complete_tween",
        ffi_name: "flight_complete_timer_tween",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "get_tween_progress",
        ffi_name: "flight_get_timer_tween_progress",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "pause_tween",
        ffi_name: "flight_pause_timer_tween",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "restart_tween",
        ffi_name: "flight_restart_timer_tween",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "resume_tween",
        ffi_name: "flight_resume_timer_tween",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "seek_tween",
        ffi_name: "flight_seek_timer_tween",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "set_tween_progress",
        ffi_name: "flight_set_timer_tween_progress",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-tween",
        function: "stop_tween",
        ffi_name: "flight_stop_timer_tween",
        type_args: &[("T", "TimerTarget")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-render",
        function: "explain_scene_3d_pipeline_coverage",
        ffi_name: "flight_explain_wgpu_scene_3d_pipeline_coverage",
        type_args: &[("S", "WgpuRenderState"), ("T", "WgpuMaterialRenderer")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-math",
        function: "pick",
        ffi_name: "flight_pick_number",
        type_args: &[("T", "f64")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-math",
        function: "shuffle",
        ffi_name: "flight_shuffle_numbers",
        type_args: &[("T", "f64")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-math",
        function: "shuffle_in_place",
        ffi_name: "flight_shuffle_numbers_in_place",
        type_args: &[("T", "f64")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-registry",
        function: "concat_kind_map",
        ffi_name: "flight_concat_tilemap_format_kind_map",
        type_args: &[("T", "TilemapFormatEntry")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-registry",
        function: "get_kind_map_keys",
        ffi_name: "flight_get_tilemap_format_kind_map_keys",
        type_args: &[("T", "TilemapFormatEntry")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-registry",
        function: "without_kind_map_entry",
        ffi_name: "flight_without_tilemap_format_kind_map_entry",
        type_args: &[("T", "TilemapFormatEntry")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-registry",
        function: "concat_kind_map",
        ffi_name: "flight_concat_tileset_format_kind_map",
        type_args: &[("T", "TilesetFormatEntry")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-registry",
        function: "get_kind_map_keys",
        ffi_name: "flight_get_tileset_format_kind_map_keys",
        type_args: &[("T", "TilesetFormatEntry")],
    },
    DeclaredInstantiation {
        crate_dir: "flight-registry",
        function: "without_kind_map_entry",
        ffi_name: "flight_without_tileset_format_kind_map_entry",
        type_args: &[("T", "TilesetFormatEntry")],
    },
];

// Opaque carriers for generic containers, one per instantiation. A carrier is created from the
// container's `Default` (the containers have no constructor function) and released by its paired
// free; the instantiated functions above borrow it.
struct DeclaredCarrier {
    container: &'static str,
    type_args: &'static [&'static str],
    create_name: &'static str,
    free_name: &'static str,
}

const DECLARED_CARRIERS: &[DeclaredCarrier] = &[DeclaredCarrier {
    container: "RenderProxies2D",
    type_args: &["WgpuRenderState"],
    create_name: "flight_create_wgpu_scene_2d_render_proxies",
    free_name: "flight_free_wgpu_scene_2d_render_proxies",
}];

// One generic function bound to concrete types: a DECLARED_INSTANTIATIONS row (`declared`, which
// must lower) or a render-state projection derived by `collect_render_state_instantiations`.
struct Instantiation {
    crate_dir: String,
    function: String,
    ffi_name: String,
    type_args: Vec<(String, String)>,
    declared: bool,
}

// Every concrete render state that crosses the C ABI as a handle, with the backend token its
// instantiations carry after their verb (`register_blur_effect_padding_resolver` ->
// `flight_register_wgpu_blur_effect_padding_resolver`). GL states exist only as SDL GL host tokens,
// so GL instantiations are emitted only where that host resolves them (`get_render_state_backends`).
const RENDER_STATE_BACKENDS: &[(&str, &str)] =
    &[("gl", "GlRenderState"), ("wgpu", "WgpuRenderState")];

// A render-state generic whose return borrows the state it mutates (`&'a mut S` -> `&'a T`). The
// borrow would dangle at the next call on that state, so it crosses as an owned snapshot instead:
// the instantiated wrapper returns what `glue` returns: the function run under the wrapper's state
// claim, its borrowed value copied out and boxed (NULL if the SDK panics), which C releases through
// the record's free. The snapshot
// record is in READ_ONLY_RECORDS, so C reads it but can never desynchronize its counts and lists.
struct SnapshotReturn {
    function: &'static str,
    borrowed_return: &'static str,
    owned_return: &'static str,
    glue: &'static str,
    // Owned-copy readers of the snapshot's record fields, emitted with the glue.
    symbols: &'static [&'static str],
    glue_source: &'static str,
}

const SNAPSHOT_RETURNS: &[SnapshotReturn] = &[SnapshotReturn {
    function: "prepare_scene_3d_render",
    borrowed_return: "-> &'a Scene3DRenderList",
    owned_return: "-> Scene3DRenderList",
    glue: "ffi_snapshot_prepare_scene_3d_render",
    symbols: &[
        "flight_get_scene3_drender_list_lights",
        "flight_get_scene3_drender_list_view_projection",
    ],
    glue_source: r#"fn ffi_copy_scene_3d_light_block(source: &flight_sdk::Scene3DLightBlock) -> flight_sdk::Scene3DLightBlock {
    return flight_sdk::Scene3DLightBlock {
        ambient_count: source.ambient_count,
        data: source.data.clone(),
        directional_count: source.directional_count,
        hemisphere_count: source.hemisphere_count,
        point_count: source.point_count,
        spot_count: source.spot_count,
        version: source.version,
    };
}
// Runs the prepare under the caller's state claim and copies the visible prefix of the reused list.
// A panic inside the SDK (a poisoned lock, say) returns NULL instead of unwinding into C.
fn ffi_snapshot_prepare_scene_3d_render<S: flight_sdk::RenderState>(state: &mut S, scene: &flight_sdk::NodeRef, camera: &flight_sdk::Camera3D, lights: &flight_sdk::Scene3DLightsLike, viewport_aspect: Option<f64>) -> *mut flight_sdk::Scene3DRenderList {
    let snapshot = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let list = flight_sdk::prepare_scene_3d_render(state, scene, camera, lights, viewport_aspect);
        return flight_sdk::Scene3DRenderList {
            instanced_mesh_count: list.instanced_mesh_count,
            lights: ffi_copy_scene_3d_light_block(&list.lights),
            mesh_count: list.mesh_count,
            view_projection: list.view_projection.clone(),
            visible_instanced_meshes: list.visible_instanced_meshes[..list.instanced_mesh_count].to_vec(),
            visible_meshes: list.visible_meshes[..list.mesh_count].to_vec(),
        };
    }));
    return match snapshot {
        Ok(snapshot) => Box::into_raw(Box::new(snapshot)),
        Err(_) => std::ptr::null_mut(),
    };
}
#[doc = "flight-ffi contract|Returns a copy of the snapshot's packed light block, or NULL for a NULL list."]
#[doc = "flight-ffi ownership|owned-return|flight_free_scene3_dlight_block|flight_sdk::Scene3DLightBlock"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_scene3_drender_list_lights(list: *const flight_sdk::Scene3DRenderList) -> *mut flight_sdk::Scene3DLightBlock {
    if list.is_null() { return std::ptr::null_mut(); }
    return Box::into_raw(Box::new(ffi_copy_scene_3d_light_block(&unsafe { &*list }.lights)));
}
#[doc = "flight-ffi contract|Returns a copy of the snapshot's view-projection matrix, or NULL for a NULL list."]
#[doc = "flight-ffi ownership|owned-return|flight_free_matrix4|flight_sdk::Matrix4"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_scene3_drender_list_view_projection(list: *const flight_sdk::Scene3DRenderList) -> *mut flight_sdk::Matrix4 {
    if list.is_null() { return std::ptr::null_mut(); }
    return Box::into_raw(Box::new(unsafe { &*list }.view_projection.clone()));
}
"#,
}];

// Records C may read but never write: every field accessor path emits only readers for them.
const READ_ONLY_RECORDS: &[&str] = &["Scene3DRenderList"];

// Whether `name` would write a field of a READ_ONLY_RECORDS record: anything but a `get`, `has` or
// `is` reader, and any reader that lends a mutable borrow.
fn is_read_only_writer(struct_name: &str, name: &str) -> bool {
    if !READ_ONLY_RECORDS.contains(&struct_name) {
        return false;
    }
    let reader = ["flight_get_", "flight_has_", "flight_is_"]
        .iter()
        .any(|prefix| name.starts_with(prefix));
    return !reader || name.ends_with("_mut");
}

fn get_snapshot_return(function: &str) -> Option<&'static SnapshotReturn> {
    return SNAPSHOT_RETURNS.iter().find(|entry| entry.function == function);
}

fn get_render_state_backends() -> Vec<(&'static str, &'static str)> {
    let host_sdl = is_cargo_feature_enabled("CARGO_FEATURE_HOST_SDL");
    return RENDER_STATE_BACKENDS
        .iter()
        .copied()
        .filter(|(token, _)| return host_sdl || *token != "gl")
        .collect();
}

// Projects every TypeScript-public function whose only generic is one `RenderState`-bounded type
// parameter onto each RENDER_STATE_BACKENDS state. Functions the declared table already names keep
// their explicit symbols; a derived symbol that collides is a build error.
fn collect_render_state_instantiations(crates_dir: &Path) -> Vec<Instantiation> {
    let mut out = Vec::new();
    for crate_dir in get_scan_crates() {
        let src_dir = crates_dir.join(crate_dir).join("src");
        let mut files: Vec<_> = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "rs")
                    && root_census::is_library_path(path)
            })
            .collect();
        files.sort();
        let ts_exports = collect_ts_exports(&src_dir);
        for path in files {
            let content = root_census::read_source_text(&path).unwrap();
            for sig in collect_pub_fn_signatures(&content) {
                let Some(after_fn) = sig.trim().strip_prefix("pub fn ") else {
                    continue;
                };
                let Some(generics_start) = after_fn.find('<') else {
                    continue;
                };
                let Some(params_start) = after_fn.find('(') else {
                    continue;
                };
                if generics_start > params_start {
                    continue;
                }
                let function = &after_fn[..generics_start];
                let generics_end = after_fn[..params_start].rfind('>').unwrap();
                let mut generics = after_fn[generics_start + 1..generics_end].trim();
                // A leading state lifetime is allowed only where the borrowed return crosses as a
                // snapshot; any other borrowed return would outlive the wrapper's state claim.
                if let Some((lifetime, rest)) = generics.split_once(',')
                    && lifetime.trim().starts_with('\'')
                    && get_snapshot_return(&after_fn[..generics_start]).is_some()
                {
                    generics = rest.trim();
                }
                let Some((param, bound)) = generics.split_once(':') else {
                    continue;
                };
                if generics.contains(',') || bound.trim() != "RenderState" {
                    continue;
                }
                if !ts_exports
                    .public
                    .contains(&public_perimeter::get_export_key(function))
                {
                    continue;
                }
                if DECLARED_INSTANTIATIONS
                    .iter()
                    .any(|entry| entry.crate_dir == crate_dir && entry.function == function)
                {
                    continue;
                }
                let (verb, rest) = function.split_once('_').unwrap_or((function, ""));
                for (token, state) in get_render_state_backends() {
                    let ffi_name = if rest.is_empty() {
                        format!("flight_{verb}_{token}")
                    } else {
                        format!("flight_{verb}_{token}_{rest}")
                    };
                    out.push(Instantiation {
                        crate_dir: crate_dir.to_string(),
                        function: function.to_string(),
                        ffi_name,
                        type_args: vec![(param.trim().to_string(), state.to_string())],
                        declared: false,
                    });
                }
            }
        }
    }
    return out;
}

// A TypeScript-public function generic over one node trait (`T: ShapeNode + 'static`) whose only use
// of `T` is a single `&Ref<T>` / `&mut Ref<T>` node parameter. It crosses as one wrapper over a
// FlightNode that dispatches on the node's concrete type to every implementer of the trait.
struct NodeTraitDispatch {
    crate_dir: String,
    function: String,
    ffi_name: String,
    param: String,
    type_param: String,
    trait_name: String,
    implementers: Vec<String>,
}

// Every concrete type implementing `trait_name` across the scanned crates, through a direct
// `impl Trait for X` or a `macro_rules!` whose body expands to `impl Trait for $t` and is invoked
// with `X`. Sorted, so dispatch order is stable.
fn collect_trait_implementers(crates_dir: &Path, trait_name: &str) -> Vec<String> {
    let mut files = Vec::new();
    for crate_dir in get_scan_crates() {
        let src_dir = crates_dir.join(crate_dir).join("src");
        let mut paths: Vec<_> = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "rs")
                    && root_census::is_library_path(path)
            })
            .collect();
        paths.sort();
        files.extend(paths);
    }
    let parsed: Vec<&syn::File> = files
        .iter()
        .filter_map(|path| {
            root_census::parse_rust_source(&root_census::read_source_text(path).unwrap()).ok()
        })
        .collect();
    let mut implementers = BTreeSet::new();
    let mut macros = BTreeSet::new();
    // Token text is spaced (`impl $crate :: contract :: Effect for $t`); compare it unspaced so a
    // path-qualified trait matches as well as a bare one.
    let bare = format!("impl{trait_name}for$");
    let qualified = format!("::{trait_name}for$");
    for file in &parsed {
        for item in &file.items {
            match item {
                syn::Item::Impl(item) => {
                    let Some((_, path, _)) = &item.trait_ else {
                        continue;
                    };
                    if path.segments.last().is_none_or(|s| s.ident != trait_name) {
                        continue;
                    }
                    if let syn::Type::Path(ty) = item.self_ty.as_ref()
                        && let Some(last) = ty.path.segments.last()
                    {
                        implementers.insert(last.ident.to_string());
                    }
                }
                syn::Item::Macro(item) if item.ident.is_some() => {
                    let body = item.mac.tokens.to_string().replace(' ', "");
                    if body.contains(&bare) || body.contains(&qualified) {
                        macros.insert(item.ident.as_ref().unwrap().to_string());
                    }
                }
                _ => {}
            }
        }
    }
    for file in &parsed {
        for item in &file.items {
            let syn::Item::Macro(item) = item else {
                continue;
            };
            if item.ident.is_some()
                || item
                    .mac
                    .path
                    .segments
                    .last()
                    .is_none_or(|s| !macros.contains(&s.ident.to_string()))
            {
                continue;
            }
            let tokens = item.mac.tokens.to_string();
            let name: String = tokens
                .trim()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                implementers.insert(name);
            }
        }
    }
    return implementers.into_iter().collect();
}

// A generic function whose only type parameter is bounded by one trait and appears exactly once,
// as the referent of a single `&Ref<T>` or `&mut Ref<T>` parameter.
struct TraitBoundRefGeneric {
    function: String,
    type_param: String,
    trait_name: String,
    param: String,
}

fn parse_trait_bound_ref_generic(sig: &str) -> Option<TraitBoundRefGeneric> {
    let after_fn = sig.trim().strip_prefix("pub fn ")?;
    let (generics_start, params_start) = (after_fn.find('<')?, after_fn.find('(')?);
    if generics_start > params_start {
        return None;
    }
    let function = &after_fn[..generics_start];
    let generics_end = after_fn[..params_start].rfind('>').unwrap();
    let generics = after_fn[generics_start + 1..generics_end].trim();
    let (param_ty, bound) = generics.split_once(':')?;
    if generics.contains(',') {
        return None;
    }
    let param_ty = param_ty.trim();
    let bound = bound.trim();
    let trait_name = bound.strip_suffix("+ 'static").unwrap_or(bound).trim();
    if !trait_name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let rest = &after_fn[params_start..];
    let marked = replace_type_parameter(rest, param_ty, "\u{1}");
    if marked.matches('\u{1}').count() != 1 {
        return None;
    }
    let func = parse_fn_signature(&format!("pub fn {function}{rest}"))?;
    let carrier: Vec<&String> = func
        .params
        .iter()
        .filter(|param| {
            let ty = param.ty.replace(' ', "");
            return ty == format!("&Ref<{param_ty}>") || ty == format!("&mutRef<{param_ty}>");
        })
        .map(|param| &param.name)
        .collect();
    let [param] = carrier.as_slice() else {
        return None;
    };
    return Some(TraitBoundRefGeneric {
        function: function.to_string(),
        type_param: param_ty.to_string(),
        trait_name: trait_name.to_string(),
        param: param.to_string(),
    });
}

// Projects every TypeScript-public generic bounded by a DYN_UPCAST_TRAITS trait, whose type
// parameter is the referent of its one `&Ref<T>` parameter, onto each scanned implementer:
// `flight_<function>_<implementer>` takes that implementer's own handle. A generic needs `T: Sized`,
// so the erased alias handle cannot stand in; the concrete handle a factory returned is the input.
fn collect_dyn_upcast_instantiations(crates_dir: &Path) -> Vec<Instantiation> {
    let mut implementers_by_trait: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut out = Vec::new();
    for crate_dir in get_scan_crates() {
        let src_dir = crates_dir.join(crate_dir).join("src");
        let mut files: Vec<_> = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "rs")
                    && root_census::is_library_path(path)
            })
            .collect();
        files.sort();
        let ts_exports = collect_ts_exports(&src_dir);
        for path in files {
            let content = root_census::read_source_text(&path).unwrap();
            for sig in collect_pub_fn_signatures(&content) {
                let Some(generic) = parse_trait_bound_ref_generic(&sig) else {
                    continue;
                };
                if !DYN_UPCAST_TRAITS.contains(&generic.trait_name.as_str())
                    || !ts_exports
                        .public
                        .contains(&public_perimeter::get_export_key(&generic.function))
                {
                    continue;
                }
                let implementers = implementers_by_trait
                    .entry(generic.trait_name.clone())
                    .or_insert_with(|| collect_trait_implementers(crates_dir, &generic.trait_name))
                    .clone();
                for implementer in implementers {
                    out.push(Instantiation {
                        crate_dir: crate_dir.to_string(),
                        function: generic.function.clone(),
                        ffi_name: format!(
                            "flight_{}_{}",
                            generic.function,
                            type_name_snake_case(&implementer)
                        ),
                        type_args: vec![(generic.type_param.clone(), implementer)],
                        declared: false,
                    });
                }
            }
        }
    }
    return out;
}

// Finds every NodeTraitDispatch candidate across the scanned crates. A trait qualifies only when
// each of its implementers is a node type the FFI can select from a FlightNode; anything else stays
// a generic_function census row.
fn collect_node_trait_dispatches(crates_dir: &Path) -> Vec<NodeTraitDispatch> {
    let mut implementers_by_trait: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut out = Vec::new();
    for crate_dir in get_scan_crates() {
        let src_dir = crates_dir.join(crate_dir).join("src");
        let mut files: Vec<_> = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "rs")
                    && root_census::is_library_path(path)
            })
            .collect();
        files.sort();
        let ts_exports = collect_ts_exports(&src_dir);
        for path in files {
            let content = root_census::read_source_text(&path).unwrap();
            for sig in collect_pub_fn_signatures(&content) {
                let Some(generic) = parse_trait_bound_ref_generic(&sig) else {
                    continue;
                };
                if !ts_exports
                    .public
                    .contains(&public_perimeter::get_export_key(&generic.function))
                {
                    continue;
                }
                let TraitBoundRefGeneric {
                    function,
                    type_param: param_ty,
                    trait_name,
                    param,
                } = generic;
                let (function, param_ty, trait_name, param) = (
                    function.as_str(),
                    param_ty.as_str(),
                    trait_name.as_str(),
                    &param,
                );
                let implementers = implementers_by_trait
                    .entry(trait_name.to_string())
                    .or_insert_with(|| collect_trait_implementers(crates_dir, trait_name))
                    .clone();
                if implementers.is_empty()
                    || !implementers.iter().all(|name| {
                        return node_return_spec(name).is_some_and(|spec| spec.concrete.is_some());
                    })
                {
                    continue;
                }
                out.push(NodeTraitDispatch {
                    crate_dir: crate_dir.to_string(),
                    function: function.to_string(),
                    ffi_name: format!("flight_{function}"),
                    param: param.to_string(),
                    type_param: param_ty.to_string(),
                    trait_name: trait_name.to_string(),
                    implementers,
                });
            }
        }
    }
    return out;
}

// Rewrites a wrapper instantiated at the first implementer so its concrete-node selection becomes a
// dispatch over every implementer: the statements after the selection run once per matching type,
// and a node of any other type takes the selection's own failure path.
fn dispatch_node_trait_wrapper(wrapper: &str, dispatch: &NodeTraitDispatch) -> String {
    let clean = get_binding_name(&dispatch.param);
    let selection = format!(
        "    let Some(node_{clean}) = ffi_node_concrete::<flight_sdk::{}>(ffi_node_{clean}) else ",
        dispatch.implementers[0]
    );
    let lines: Vec<&str> = wrapper.lines().collect();
    let positions: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with(&selection))
        .map(|(index, _)| index)
        .collect();
    let [at] = positions.as_slice() else {
        panic!(
            "{} must select its {} node exactly once",
            dispatch.ffi_name, dispatch.trait_name
        );
    };
    let failure = lines[*at][selection.len()..]
        .strip_suffix(';')
        .unwrap_or_else(|| panic!("{} selection must end its statement", dispatch.ffi_name));
    let close = lines.len() - 1;
    assert_eq!(
        lines[close], "}",
        "{} must end its wrapper body",
        dispatch.ffi_name
    );
    // A `&dyn Node` input is read under its lock for the whole call, so the same node as the
    // dispatched one would be locked for writing while read-locked; that alias is refused first.
    let mut aliased = false;
    let mut body = Vec::new();
    for line in &lines[at + 1..close] {
        if let Some(rest) = line.strip_prefix("    let guard_")
            && let Some((input, tail)) = rest.split_once(" = arc_")
            && tail.starts_with(&format!("{input}.read()"))
        {
            aliased = true;
            body.push(format!(
                "        if std::ptr::addr_eq(std::sync::Arc::as_ptr(&arc_{input}), std::sync::Arc::as_ptr(&node_{clean})) {failure}"
            ));
        }
        body.push(format!("    {line}"));
    }
    let mut out: Vec<String> = Vec::new();
    if aliased {
        out.push(format!(
            "#[doc = \"flight-ffi contract|A node input that is the same node as {} is refused without writing anything.\"]",
            dispatch.param
        ));
    }
    out.extend(lines[..*at].iter().map(|line| line.to_string()));
    for (index, implementer) in dispatch.implementers.iter().enumerate() {
        let lead = if index == 0 {
            "    if"
        } else {
            "    } else if"
        };
        out.push(format!(
            "{lead} let Some(node_{clean}) = ffi_node_concrete::<flight_sdk::{implementer}>(ffi_node_{clean}) {{"
        ));
        out.extend(body.iter().cloned());
    }
    out.push(format!("    }} else {failure}"));
    out.push("}".to_string());
    return out.join("\n");
}

// Opaque dyn traits whose `Ref<dyn Trait>` handles a C caller builds from concrete handles. Each
// scanned implementer gets one upcast, `flight_upcast_<implementer>`, returning an owned alias handle
// released by the alias's own free; consumers take arrays of those handles.
const DYN_UPCAST_TRAITS: &[&str] = &["Effect", "Physics2DJoint", "Physics3DJoint"];

// Emits every DYN_UPCAST_TRAITS upcast and registers the alias carrier for its paired free.
fn generate_dyn_upcasts(
    crates_dir: &Path,
    seen_names: &mut BTreeSet<String>,
    boxed_types: &mut BTreeSet<String>,
) -> DeclaredOutput {
    let mut output = String::new();
    let mut report = Vec::new();
    for trait_name in DYN_UPCAST_TRAITS {
        let (_, alias) = DYN_OPAQUE_TRAITS
            .iter()
            .find(|(known, _)| known == trait_name)
            .unwrap_or_else(|| panic!("{trait_name} must be an opaque dyn trait to upcast"));
        let qualified_alias = qualify_type(alias);
        let free = format!("flight_free_{}", boxed_free_suffix(&qualified_alias));
        boxed_types.insert(qualified_alias.clone());
        let implementers = collect_trait_implementers(crates_dir, trait_name);
        assert!(
            !implementers.is_empty(),
            "{trait_name} must have scanned implementers to upcast"
        );
        for implementer in &implementers {
            let name = format!("flight_upcast_{}", type_name_snake_case(implementer));
            let concrete = format!("flight_sdk::Ref<{}>", qualify_type(implementer));
            assert!(
                seen_names.insert(name.clone()),
                "{name} collides with an existing FFI symbol"
            );
            writeln!(
                output,
                "#[doc = \"flight-ffi contract|Returns a new {alias} handle sharing the {implementer} the handle names; the caller keeps and still frees its own handle. NULL returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified_alias}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}(handle: *const {concrete}) -> *mut {qualified_alias} {{\n    if handle.is_null() {{\n        return std::ptr::null_mut();\n    }}\n    let shared: {qualified_alias} = unsafe {{ &*handle }}.clone();\n    return Box::into_raw(Box::new(shared));\n}}"
            )
            .unwrap();
        }
        report.push(format!(
            "{trait_name}: {} upcasts to {alias}, released by {free}",
            implementers.len()
        ));
    }
    return DeclaredOutput {
        output,
        report,
        generated: Vec::new(),
        boxed_types: BTreeSet::new(),
    };
}

// View fields C reads but does not write. A joint's body indices are its world keys: adding the
// joint canonicalizes their order (swapping the anchors to match) and rebuilds the collision
// suppression cache from them, so a later raw write would leave both stale.
const DYN_FIELD_VIEW_READ_ONLY_FIELDS: &[(&str, &str)] = &[
    ("Physics2DJoint", "body_a"),
    ("Physics2DJoint", "body_b"),
    ("Physics3DJoint", "body_a"),
    ("Physics3DJoint", "body_b"),
];

// Runtime objects whose state is package-private (the entity/runtime model in AGENTS.md): each is
// the opaque runtime half of an entity or a runtime tier, no C producer reaches it in any feature
// set, and no caller outside the generator names its fields, so its fields get no raw accessors.
const PACKAGE_PRIVATE_RUNTIME_STATE: &[&str] = &[
    "BitmapTextRuntime",
    "EntityRuntime",
    "GlContextRuntime",
    "GlRenderStateRuntime",
    "GlyphAtlasRuntime",
    "HasAppearanceRuntime",
    "HasTransform2DRuntime",
    "HasTransform3DRuntime",
    "InstancedMeshCullRuntime",
    "NodeInteractiveStateBindingRuntime",
    "NodeRuntime",
    "QuadBatchRuntime",
    "SocketRuntime",
    "SpriteRuntime",
    "WgpuDeviceRuntime",
    "WgpuRenderStateRuntime",
];

// One field view of an opaque dyn trait: `fn {view}(&self) -> &{fields_struct}` paired with
// `fn {view}_mut(&mut self) -> &mut {fields_struct}`, read through the trait's `{alias}` handle.
struct DynFieldView {
    trait_name: String,
    alias: String,
    view: String,
    fields_struct: String,
    crate_dir: String,
}

// Every DYN_UPCAST_TRAITS trait whose definition declares a field view pair. C holds these values
// only as the trait's shared handle, so the view's fields cross under that handle's lock, the
// shape node fields take (agents/ffi-usability.md §2c).
fn collect_dyn_field_views(crates_dir: &Path) -> Vec<DynFieldView> {
    let mut out = Vec::new();
    for trait_name in DYN_UPCAST_TRAITS {
        let (_, alias) = DYN_OPAQUE_TRAITS
            .iter()
            .find(|(known, _)| known == trait_name)
            .unwrap_or_else(|| panic!("{trait_name} must be an opaque dyn trait to upcast"));
        for crate_dir in get_scan_crates() {
            let src_dir = crates_dir.join(crate_dir).join("src");
            for path in collect_rust_source_files(&src_dir) {
                if !root_census::is_library_path(&path) {
                    continue;
                }
                let Ok(content) = root_census::read_source_text(&path) else {
                    continue;
                };
                if !content.contains(&format!("trait {trait_name}")) {
                    continue;
                }
                let Ok(file) = root_census::parse_rust_source(&content) else {
                    continue;
                };
                for item in &file.items {
                    let syn::Item::Trait(item) = item else {
                        continue;
                    };
                    if item.ident != trait_name {
                        continue;
                    }
                    let views = collect_trait_field_views(item);
                    for (view, fields_struct) in views {
                        out.push(DynFieldView {
                            trait_name: trait_name.to_string(),
                            alias: alias.to_string(),
                            view,
                            fields_struct,
                            crate_dir: crate_dir.to_string(),
                        });
                    }
                }
            }
        }
    }
    return out;
}

// The `(view, struct)` pairs a trait declares as `fn view(&self) -> &S` with a matching
// `fn view_mut(&mut self) -> &mut S`.
fn collect_trait_field_views(item: &syn::ItemTrait) -> Vec<(String, String)> {
    let returns = |method: &syn::TraitItemFn, mutable: bool| -> Option<String> {
        let receiver = method.sig.receiver()?;
        if receiver.reference.is_none() || receiver.mutability.is_some() != mutable {
            return None;
        }
        if method.sig.inputs.len() != 1 {
            return None;
        }
        let syn::ReturnType::Type(_, ty) = &method.sig.output else {
            return None;
        };
        let syn::Type::Reference(reference) = ty.as_ref() else {
            return None;
        };
        if reference.mutability.is_some() != mutable {
            return None;
        }
        let syn::Type::Path(path) = reference.elem.as_ref() else {
            return None;
        };
        let segment = path.path.segments.last()?;
        return segment
            .arguments
            .is_empty()
            .then(|| segment.ident.to_string());
    };
    let methods: Vec<&syn::TraitItemFn> = item
        .items
        .iter()
        .filter_map(|member| match member {
            syn::TraitItem::Fn(method) => Some(method),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for method in &methods {
        let Some(fields_struct) = returns(method, false) else {
            continue;
        };
        let view = method.sig.ident.to_string();
        let paired = methods.iter().any(|other| {
            other.sig.ident == format!("{view}_mut")
                && returns(other, true).as_deref() == Some(fields_struct.as_str())
        });
        if paired {
            out.push((view, fields_struct));
        }
    }
    return out;
}

// Every public named field of the struct `name` a crate's library declares, with its normalized
// type and no eligibility filter.
fn collect_struct_public_fields(src_dir: &Path, name: &str) -> Vec<StructField> {
    for path in collect_rust_source_files(src_dir) {
        if !root_census::is_library_path(&path) {
            continue;
        }
        let Ok(content) = root_census::read_source_text(&path) else {
            continue;
        };
        let Ok(file) = root_census::parse_rust_source(&content) else {
            continue;
        };
        for item in &file.items {
            let syn::Item::Struct(value) = item else {
                continue;
            };
            if value.ident != name {
                continue;
            }
            let syn::Fields::Named(named) = &value.fields else {
                return Vec::new();
            };
            return named
                .named
                .iter()
                .filter(|field| matches!(field.vis, syn::Visibility::Public(_)))
                .filter_map(|field| {
                    return Some(StructField {
                        name: field.ident.as_ref()?.to_string(),
                        ty: normalize_token_type(&field.ty.to_token_stream().to_string()),
                    });
                })
                .collect();
        }
    }
    return Vec::new();
}

// Lock-scoped field accessors for every dyn field view: `flight_get_physics_3d_joint_body_a` reads
// `fields().body_a` under the handle's read lock, and its setter writes `fields_mut()` under the
// write lock. Setters mirror the field write and invalidate nothing, as node fields do.
fn generate_dyn_field_view_accessors(
    crates_dir: &Path,
    seen_names: &mut BTreeSet<String>,
) -> DeclaredOutput {
    let mut output = String::new();
    let mut report = Vec::new();
    for view in DYN_FIELD_VIEWS.get().unwrap() {
        let src_dir = crates_dir.join(&view.crate_dir).join("src");
        let Some(parsed) = collect_pub_structs(&src_dir)
            .into_iter()
            .find(|parsed| parsed.name == view.fields_struct)
        else {
            panic!(
                "{}::{} returns {}, which {} does not export",
                view.trait_name, view.view, view.fields_struct, view.crate_dir
            );
        };
        let stem = type_name_snake_case(&view.trait_name);
        let alias = qualify_type(&view.alias);
        let trait_path = qualify_type(&view.trait_name);
        let mut emitted = 0;
        for field in parsed.fields.iter().filter(|field| is_scalar(&field.ty)) {
            let ty = &field.ty;
            let getter = format!("flight_get_{stem}_{}", field.name);
            let setter = format!("flight_set_{stem}_{}", field.name);
            let read_only = DYN_FIELD_VIEW_READ_ONLY_FIELDS
                .contains(&(view.trait_name.as_str(), field.name.as_str()));
            assert!(
                seen_names.insert(getter.clone()),
                "{getter} collides with an existing FFI symbol"
            );
            assert!(
                read_only || seen_names.insert(setter.clone()),
                "{setter} collides with an existing FFI symbol"
            );
            writeln!(
                output,
                "#[doc = \"flight-ffi contract|Reads {trait_name}.{view}().{field} through the handle's read lock. NULL returns the field type's default value (0, 0.0, or false).\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(handle: *const {alias}) -> {ty} {{\n    if handle.is_null() {{\n        return Default::default();\n    }}\n    let guard = unsafe {{ &*handle }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    return {trait_path}::{view}(&*guard).{field};\n}}",
                trait_name = view.trait_name,
                view = view.view,
                field = field.name,
            )
            .unwrap();
            emitted += 1;
            if read_only {
                continue;
            }
            writeln!(
                output,
                "#[doc = \"flight-ffi contract|Writes {trait_name}.{view}().{field} through the handle's write lock and returns the value written; nothing is invalidated. NULL writes nothing and returns the field type's default value.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(handle: *const {alias}, value: {ty}) -> {ty} {{\n    if handle.is_null() {{\n        return Default::default();\n    }}\n    let mut guard = unsafe {{ &*handle }}.write().unwrap_or_else(std::sync::PoisonError::into_inner);\n    {trait_path}::{view}_mut(&mut *guard).{field} = value;\n    return value;\n}}",
                trait_name = view.trait_name,
                view = view.view,
                field = field.name,
            )
            .unwrap();
            emitted += 1;
        }
        // Text fields read as an owned copy. They are not written from C: a view's text names the
        // value's kind, which its concrete type fixes.
        // The struct field scan drops `Kind` (identity text), so text fields are read off the
        // struct definition itself.
        for field in collect_struct_public_fields(&src_dir, &view.fields_struct)
            .into_iter()
            .filter(|field| is_text_field_type(&field.ty) || field.ty == "Kind")
        {
            let getter = format!("flight_get_{stem}_{}", field.name);
            assert!(
                seen_names.insert(getter.clone()),
                "{getter} collides with an existing FFI symbol"
            );
            writeln!(
                output,
                "#[doc = \"flight-ffi contract|Copies {trait_name}.{view}().{field} through the handle's read lock into a new UTF-8 string the caller frees with flight_free_string. NULL returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(handle: *const {alias}) -> *mut std::ffi::c_char {{\n    if handle.is_null() {{\n        return std::ptr::null_mut();\n    }}\n    let guard = unsafe {{ &*handle }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    return std::ffi::CString::new({trait_path}::{view}(&*guard).{field}.as_str()).unwrap_or_default().into_raw();\n}}",
                trait_name = view.trait_name,
                view = view.view,
                field = field.name,
            )
            .unwrap();
            emitted += 1;
        }
        report.push(format!(
            "{}::{}: {emitted} accessors on {} through {}",
            view.trait_name, view.view, view.fields_struct, view.alias
        ));
    }
    return DeclaredOutput {
        output,
        report,
        generated: Vec::new(),
        boxed_types: BTreeSet::new(),
    };
}

// A record's list of records: `pub {field}: Vec<{element}>` or `Option<Vec<{element}>>` on a
// raw-record carrier `{record}`, where the element is itself a raw record.
struct RecordListField {
    record: String,
    field: String,
    element: String,
    optional: bool,
}

// Every record list field a C caller can walk. Both sides must cross as raw records: a value C only
// holds inside a `Ref` never lends a pointer out of its lock, node data crosses through FlightNode,
// a dyn field view crosses through its trait handle, and `*Runtime` state is package-private.
fn collect_record_list_fields(crates_dir: &Path) -> (Vec<RecordListField>, Vec<String>) {
    let mut records = BTreeMap::new();
    for crate_dir in get_scan_crates() {
        let src_dir = crates_dir.join(crate_dir).join("src");
        let lib_path = src_dir.join("lib.rs");
        if !lib_path.exists() {
            continue;
        }
        let exported = collect_exported_type_names(&lib_path, &src_dir);
        for path in collect_rust_source_files(&src_dir) {
            if !root_census::is_library_path(&path) {
                continue;
            }
            let Ok(content) = root_census::read_source_text(&path) else {
                continue;
            };
            let Ok(file) = root_census::parse_rust_source(&content) else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Struct(value) = item else {
                    continue;
                };
                let name = value.ident.to_string();
                if matches!(value.vis, syn::Visibility::Public(_))
                    && value.generics.params.is_empty()
                    && exported.contains(&name)
                {
                    records.insert(name, (crate_dir, value));
                }
            }
        }
    }
    let views: BTreeSet<&str> = DYN_FIELD_VIEWS
        .get()
        .unwrap()
        .iter()
        .map(|view| view.fields_struct.as_str())
        .collect();
    // GL records cross only through the SDL GL host section, which lends them per call.
    let is_raw_record = |name: &str| -> bool {
        return records
            .get(name)
            .is_some_and(|(crate_dir, _)| !GL_SCAN_CRATES.contains(crate_dir))
            && !name.ends_with("Runtime")
            && !views.contains(name)
            && !is_ref_only_borrow_type(name)
            && !NODE_TYPES.get().unwrap().contains_key(name)
            && !matches!(
                name,
                "NodeFields"
                    | "Node2DFields"
                    | "Node3DFields"
                    | "NativeTextData"
                    | "RichTextData"
                    | "TextLabelData"
                    | "BitmapTextData"
                    | "QuadBatchData"
                    | "ShapeData"
                    | "MorphShapeData"
                    | "Scale9ShapeData"
            );
    };
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    for (record, (_, value)) in &records {
        if !is_raw_record(record) {
            continue;
        }
        let syn::Fields::Named(named) = &value.fields else {
            continue;
        };
        for field in &named.named {
            if !matches!(field.vis, syn::Visibility::Public(_)) {
                continue;
            }
            let Some(ident) = &field.ident else {
                continue;
            };
            let ty = normalize_token_type(&field.ty.to_token_stream().to_string());
            let (inner, optional) = match ty
                .strip_prefix("Option<")
                .and_then(|rest| rest.strip_suffix('>'))
            {
                Some(inner) => (inner.to_string(), true),
                None => (ty.clone(), false),
            };
            let Some(element) = inner
                .strip_prefix("Vec<")
                .and_then(|rest| rest.strip_suffix('>'))
            else {
                continue;
            };
            if !element.chars().all(|c| c.is_alphanumeric() || c == '_') {
                if is_raw_record(element.rsplit("::").next().unwrap_or(element)) {
                    skipped.push(format!(
                        "{record}.{ident}: skipped, the path-qualified element {element} is not resolved"
                    ));
                }
                continue;
            }
            if !is_raw_record(element) {
                continue;
            }
            out.push(RecordListField {
                record: record.clone(),
                field: ident.to_string(),
                element: element.to_string(),
                optional,
            });
        }
    }
    return (out, skipped);
}

// Walks every record list field: `flight_get_<record>_<field>_len` counts the elements, and
// `_at` / `_at_mut` lend the element at an index as the raw record its own field accessors take.
// The element stays owned by the list, valid until the record is freed or any call takes it
// mutably, since such a call may rewrite the list. Each accessor is returned as its own
// `(name, code)` item so `render_record_list_element_accessors` can keep only reachable ones.
fn generate_record_list_element_accessors(
    crates_dir: &Path,
    seen_names: &mut BTreeSet<String>,
) -> (Vec<(String, String)>, Vec<String>) {
    let mut items = Vec::new();
    let (lists, mut report) = collect_record_list_fields(crates_dir);
    for list in lists {
        let snake = to_snake_case(&list.record);
        let record = qualify_type(&list.record);
        let element = qualify_type(&list.element);
        let field = list.field.trim_start_matches("r#");
        let raw = &list.field;
        // Only the Vec header is borrowed: a slice over the buffer would invalidate the elements
        // C already holds, so the element pointer is offset from the buffer's base.
        let (read, write) = if list.optional {
            (
                format!(
                    "let Some(list) = unsafe {{ &(*ptr).{raw} }}.as_ref() else {{ return std::ptr::null(); }};"
                ),
                format!(
                    "let Some(list) = unsafe {{ &mut (*ptr).{raw} }}.as_mut() else {{ return std::ptr::null_mut(); }};"
                ),
            )
        } else {
            (
                format!("let list = unsafe {{ &(*ptr).{raw} }};"),
                format!("let list = unsafe {{ &mut (*ptr).{raw} }};"),
            )
        };
        let count = if list.optional {
            format!("unsafe {{ &(*ptr).{raw} }}.as_ref().map_or(0, Vec::len)")
        } else {
            format!("unsafe {{ &(*ptr).{raw} }}.len()")
        };
        let len = format!("flight_get_{snake}_{field}_len");
        let at = format!("flight_get_{snake}_{field}_at");
        let at_mut = format!("flight_get_{snake}_{field}_at_mut");
        if seen_names.contains(&len) || seen_names.contains(&at) || seen_names.contains(&at_mut) {
            report.push(format!(
                "{}.{field}: skipped, an SDK symbol already owns a name",
                list.record
            ));
            continue;
        }
        seen_names.insert(len.clone());
        seen_names.insert(at.clone());
        seen_names.insert(at_mut.clone());
        items.push((
            len.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Returns the number of {field} elements of the record; NULL returns 0.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {len}(ptr: *const {record}) -> usize {{\n    if ptr.is_null() {{\n        return 0;\n    }}\n    return {count};\n}}"
            ),
        ));
        items.push((
            at.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Lends the {field} element at index, for reading with its own accessors. NULL or an index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|borrowed|the record remains alive and no call takes it mutably\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {at}(ptr: *const {record}, index: usize) -> *const {element} {{\n    if ptr.is_null() {{\n        return std::ptr::null();\n    }}\n    {read}\n    if index >= list.len() {{\n        return std::ptr::null();\n    }}\n    return unsafe {{ list.as_ptr().add(index) }};\n}}"
            ),
        ));
        items.push((
            at_mut.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Lends the {field} element at index for writing with its own accessors. NULL or an index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|borrowed|the record remains alive and no call takes it mutably\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {at_mut}(ptr: *mut {record}, index: usize) -> *mut {element} {{\n    if ptr.is_null() {{\n        return std::ptr::null_mut();\n    }}\n    {write}\n    if index >= list.len() {{\n        return std::ptr::null_mut();\n    }}\n    return unsafe {{ list.as_mut_ptr().add(index) }};\n}}"
            ),
        ));
        report.push(format!("{}.{field}: {}", list.record, list.element));
    }
    return (items, report);
}

// Inline records whose writes feed state their owner derives and caches: the call that refreshes
// it, named in the setter's contract so the caller knows the invalidation is theirs.
const SHARED_EMBEDDED_INVALIDATORS: &[(&str, &str, &str)] = &[
    (
        "ClipRegion",
        "rect",
        "flight_invalidate_clip_region bumps the region version",
    ),
    (
        "Physics2DCollider",
        "material",
        "flight_invalidate_physics2d_collider recomputes the body mass data",
    ),
];

// A record held inline by a value C holds only as its shared `Ref` handle: the record's scalar
// fields cross through the parent's handle under its lock, as
// `flight_get_<parent>_<field>_<inner>` and `flight_set_...`, since no pointer may leave the lock.
// Node kinds, dyn field views, runtime state and the GL crates are left to their own paths.
fn generate_shared_embedded_record_accessors(
    crates_dir: &Path,
    seen_names: &mut BTreeSet<String>,
) -> (Vec<(String, String)>, Vec<String>) {
    let views: BTreeSet<&str> = DYN_FIELD_VIEWS
        .get()
        .unwrap()
        .iter()
        .map(|view| view.fields_struct.as_str())
        .collect();
    let mut items = Vec::new();
    let mut report = Vec::new();
    for crate_dir in get_scan_crates() {
        if GL_SCAN_CRATES.contains(&crate_dir) {
            continue;
        }
        let src_dir = crates_dir.join(crate_dir).join("src");
        for parent in collect_pub_structs(&src_dir) {
            // Node kinds cross as FlightNode, whose node views and node data have their own
            // accessors.
            if !is_ref_only_borrow_type(&parent.name)
                || parent.name.ends_with("Runtime")
                || NODE_TYPES.get().unwrap().contains_key(&parent.name)
            {
                continue;
            }
            for field in collect_struct_public_fields(&src_dir, &parent.name) {
                let inner = field.ty.as_str();
                if !inner.chars().all(|c| c.is_alphanumeric() || c == '_')
                    || views.contains(inner)
                    || inner.ends_with("Runtime")
                    || is_scalar(inner)
                    || is_known_enum(inner)
                {
                    continue;
                }
                let inner_fields: Vec<StructField> = get_scan_crates()
                    .into_iter()
                    .filter(|dir| !GL_SCAN_CRATES.contains(dir))
                    .map(|dir| {
                        return collect_struct_public_fields(
                            &crates_dir.join(dir).join("src"),
                            inner,
                        );
                    })
                    .find(|fields| !fields.is_empty())
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|inner_field| is_scalar(&inner_field.ty))
                    .collect();
                if inner_fields.is_empty() {
                    continue;
                }
                let snake = to_snake_case(&parent.name);
                let qualified = qualify_type(&parent.name);
                let outer = field.name.trim_start_matches("r#");
                let mut emitted = 0;
                for inner_field in &inner_fields {
                    let ty = &inner_field.ty;
                    let name = inner_field.name.trim_start_matches("r#");
                    let getter = format!("flight_get_{snake}_{outer}_{name}");
                    let setter = format!("flight_set_{snake}_{outer}_{name}");
                    if seen_names.contains(&getter) || seen_names.contains(&setter) {
                        report.push(format!(
                            "{}.{outer}.{name}: skipped, an SDK symbol already owns a name",
                            parent.name
                        ));
                        continue;
                    }
                    seen_names.insert(getter.clone());
                    seen_names.insert(setter.clone());
                    let (outer_raw, inner_raw) = (&field.name, &inner_field.name);
                    let follow_up = SHARED_EMBEDDED_INVALIDATORS
                        .iter()
                        .find(|(owner, owned, _)| {
                            return *owner == parent.name && *owned == outer;
                        })
                        .map_or(String::new(), |(_, _, call)| {
                            return format!(
                                " State derived from {outer} stays stale until {call}."
                            );
                        });
                    items.push((
                        getter.clone(),
                        format!(
                            "#[doc = \"flight-ffi contract|Reads {outer}.{name} through the handle's read lock. NULL returns the field type's default value (0, 0.0, or false).\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(ptr: *const std::ffi::c_void) -> {ty} {{\n    if ptr.is_null() {{\n        return Default::default();\n    }}\n    let value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    return value.{outer_raw}.{inner_raw};\n}}"
                        ),
                    ));
                    items.push((
                        setter.clone(),
                        format!(
                            "#[doc = \"flight-ffi contract|Writes {outer}.{name} through the handle's write lock and returns the value written; nothing is invalidated.{follow_up} NULL writes nothing and returns the field type's default value.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(ptr: *mut std::ffi::c_void, value: {ty}) -> {ty} {{\n    if ptr.is_null() {{\n        return Default::default();\n    }}\n    unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner).{outer_raw}.{inner_raw} = value;\n    return value;\n}}"
                        ),
                    ));
                    emitted += 2;
                }
                if emitted > 0 {
                    report.push(format!(
                        "{}.{outer}: {emitted} accessors on the inline {inner}",
                        parent.name
                    ));
                }
            }
        }
    }
    return (items, report);
}

// The record list accessors as emitted source: every item, or with `reachable` only the items
// that set names. An accessor whose record C cannot reach would only add an unreachable row.
// The deferred accessors whose emitted text a later pass rewrote, for the invariant's message.
fn get_changed_accessor_names<'a>(output: &str, items: &'a [(String, String)]) -> Vec<&'a str> {
    return items
        .iter()
        .filter(|(_, code)| !output.contains(code.as_str()))
        .map(|(name, _)| name.as_str())
        .collect();
}

fn render_record_list_element_accessors(
    items: &[(String, String)],
    reachable: Option<&BTreeSet<String>>,
) -> String {
    let mut output = String::new();
    for (name, code) in items {
        if reachable.is_none_or(|names| names.contains(name)) {
            output.push_str(code);
            output.push('\n');
        }
    }
    return output;
}

const RENDER_VIEW_RESIZE_CONTRACT: &str = "Resizes target to the device extent of the logical size at device_pixel_ratio when that extent changed, then writes the extent and ratio to viewport and the ratio to state, and returns true. state, target and viewport stay caller-owned and are borrowed together for this call only; no view outlives it. Returns false without writing for NULL arguments or a state another call holds. A Rust panic inside the backend resize, such as an extent over the device limit, is contained and returns false.";

// A C caller holds a render view as its three parts, so `create_render_view` and
// `resize_render_view` cross together: for every TypeScript-public backend seam
// `resize_<backend>_<x>_render_target(&State, &mut Target, width, height, ..)` whose state is a
// RENDER_STATE_BACKENDS state and whose target implements `RenderViewTarget`, one stateless
// `flight_resize_<backend>_<x>_render_view` builds the view for the call and resizes it through
// that seam. Trailing `Option` parameters take their default (`None`).
fn generate_render_view_resizes(
    crates_dir: &Path,
    seen_names: &mut BTreeSet<String>,
) -> DeclaredOutput {
    let mut output = String::new();
    let mut report = Vec::new();
    let mut generated = Vec::new();
    let targets = collect_trait_implementers(crates_dir, "RenderViewTarget");
    for crate_dir in get_scan_crates() {
        let src_dir = crates_dir.join(crate_dir).join("src");
        let mut files: Vec<_> = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "rs")
                    && root_census::is_library_path(path)
            })
            .collect();
        files.sort();
        let ts_exports = collect_ts_exports(&src_dir);
        for path in files {
            let content = root_census::read_source_text(&path).unwrap();
            for sig in collect_pub_fn_signatures(&content) {
                let Some(func) = parse_fn_signature(&sig) else {
                    continue;
                };
                let Some(stem) = func
                    .name
                    .strip_prefix("resize_")
                    .and_then(|rest| rest.strip_suffix("_render_target"))
                else {
                    continue;
                };
                if !ts_exports
                    .public
                    .contains(&public_perimeter::get_export_key(&func.name))
                {
                    continue;
                }
                let types: Vec<String> =
                    func.params.iter().map(|p| p.ty.replace(' ', "")).collect();
                if types.len() < 4 || types[2] != "f64" || types[3] != "f64" {
                    continue;
                }
                let Some((token, state)) = get_render_state_backends()
                    .into_iter()
                    .find(|(_, state)| types[0] == format!("&{state}"))
                else {
                    continue;
                };
                let Some(target) = types[1].strip_prefix("&mut") else {
                    continue;
                };
                if !targets.iter().any(|known| known == target)
                    || !stem.starts_with(&format!("{token}_"))
                    || !types[4..].iter().all(|ty| ty.starts_with("Option<"))
                {
                    continue;
                }
                let fallible = match func.ret.as_deref().map(str::trim) {
                    None => false,
                    Some(ret) if ret.starts_with("Result<()") => true,
                    Some(_) => continue,
                };
                let name = format!("flight_resize_{stem}_render_view");
                assert!(
                    seen_names.insert(name.clone()),
                    "{name} collides with an existing FFI symbol"
                );
                let state_ty = qualify_type(state);
                let target_ty = qualify_type(target);
                let viewport_ty = qualify_type("Viewport");
                let defaults = ", None".repeat(types.len() - 4);
                let seam = if fallible {
                    format!(
                        "return {QUALIFIER}::{}(&*view_state, view_target, width, height{defaults}).map_err(|_| ());",
                        func.name
                    )
                } else {
                    format!(
                        "{QUALIFIER}::{}(&*view_state, view_target, width, height{defaults});\n            return Ok::<(), ()>(());",
                        func.name
                    )
                };
                writeln!(
                    output,
                    "#[doc = \"flight-ffi contract|{RENDER_VIEW_RESIZE_CONTRACT}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}(state: *mut {state_ty}, target: *mut {target_ty}, viewport: *mut {viewport_ty}, logical_width: f64, logical_height: f64, device_pixel_ratio: f64) -> bool {{\n    if state.is_null() || target.is_null() || viewport.is_null() {{\n        return false;\n    }}\n    let render_state = unsafe {{ &mut *state }};\n    let render_target = unsafe {{ &mut *target }};\n    let render_viewport = unsafe {{ &mut *viewport }};\n    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n        let mut view = {QUALIFIER}::create_render_view::<{state_ty}, {target_ty}>(render_state, render_target, render_viewport);\n        return {QUALIFIER}::resize_render_view(&mut view, logical_width, logical_height, device_pixel_ratio, |view_state, view_target, width, height| {{\n            {seam}\n        }})\n        .is_ok();\n    }}))\n    .unwrap_or(false);\n}}"
                )
                .unwrap();
                report.push(format!(
                    "{name} = flight-render::resize_render_view<{state}, {target}> through {crate_dir}::{}",
                    func.name
                ));
                for function in ["create_render_view", "resize_render_view"] {
                    generated.push((format!("flight-render|{function}"), name.clone()));
                }
            }
        }
    }
    return DeclaredOutput {
        output,
        report,
        generated,
        boxed_types: BTreeSet::new(),
    };
}

// Whether a signature fragment names `flight_sdk::<name>` as a whole type name.
fn mentions_sdk_type(text: &str, name: &str) -> bool {
    let needle = format!("flight_sdk::{name}");
    return text.match_indices(&needle).any(|(index, _)| {
        return !text[index + needle.len()..]
            .starts_with(|c: char| c.is_alphanumeric() || c == '_');
    });
}

// Every scanned enum whose variants each wrap exactly one value (unit variants allowed, at least one
// wrapping), keyed by name, with each variant's payload type (None for a unit variant).
fn collect_single_value_enums(
    crates_dir: &Path,
) -> BTreeMap<String, Vec<(String, Option<String>)>> {
    let mut out = BTreeMap::new();
    for crate_dir in get_scan_crates() {
        let Ok(entries) = fs::read_dir(crates_dir.join(crate_dir).join("src")) else {
            continue;
        };
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| root_census::is_library_path(path))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(file) = root_census::parse_rust_source(
                &root_census::read_source_text(&path).unwrap_or_default(),
            ) else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Enum(item) = item else {
                    continue;
                };
                if !matches!(item.vis, syn::Visibility::Public(_))
                    || !item.generics.params.is_empty()
                {
                    continue;
                }
                let mut variants = Vec::new();
                let mut lowerable = true;
                for variant in &item.variants {
                    match &variant.fields {
                        syn::Fields::Unit => variants.push((variant.ident.to_string(), None)),
                        syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                            let ty = fields.unnamed[0]
                                .ty
                                .to_token_stream()
                                .to_string()
                                .replace(' ', "");
                            variants.push((variant.ident.to_string(), Some(ty)));
                        }
                        _ => lowerable = false,
                    }
                }
                if lowerable && variants.iter().any(|(_, payload)| payload.is_some()) {
                    out.entry(item.ident.to_string()).or_insert(variants);
                }
            }
        }
    }
    return out;
}

// One owned constructor per variant of every single-value enum a wrapper takes by pointer. A scalar
// payload crosses by value, a `String` as a C string, and a `Clone` struct or enum as a borrowed
// pointer that is cloned; a unit variant takes nothing. Other payloads (shared handles,
// collections) are reported and not lowered.
fn generate_enum_variant_constructors(
    crates_dir: &Path,
    pointer_types: &BTreeSet<String>,
    seen_names: &mut BTreeSet<String>,
    boxed_types: &mut BTreeSet<String>,
) -> DeclaredOutput {
    let enums = collect_single_value_enums(crates_dir);
    let clone_types = collect_derive_types(crates_dir, &["Clone"]);
    let mut output = String::new();
    let mut report = Vec::new();
    for (name, variants) in &enums {
        if !pointer_types.contains(name) || CANONICAL_REF_CARRIERS.contains(&name.as_str()) {
            continue;
        }
        // A union with a shared-handle arm is a mixed value/handle carrier: whatever reads it back
        // can hand C an entity handle outside the claim and registry guards, so no value arm may
        // be the union's first producer until its handle arms are lowered with those guards.
        if let Some((variant, Some(ty))) = variants
            .iter()
            .find(|(_, payload)| payload.as_deref().is_some_and(|ty| ty.starts_with("Ref<")))
        {
            report.push(format!(
                "not lowered: {name}: mixed value/handle union ({variant}({ty}))"
            ));
            continue;
        }
        let qualified = qualify_type(name);
        let free = format!("flight_free_{}", boxed_free_suffix(&qualified));
        let mut emitted = 0;
        for (variant, payload) in variants {
            let ffi_name = format!(
                "flight_create_{}_from_{}",
                type_name_snake_case(name),
                type_name_snake_case(variant)
            );
            let (params, read, value, contract) = match payload.as_deref() {
                None => (
                    String::new(),
                    String::new(),
                    format!("{qualified}::{variant}"),
                    format!("Creates the {variant} {name}."),
                ),
                Some(ty) if is_scalar(ty) => (
                    format!("value: {ty}"),
                    String::new(),
                    format!("{qualified}::{variant}(value)"),
                    format!("Creates a {variant} {name} holding value."),
                ),
                Some("String") => (
                    "value: *const std::ffi::c_char".to_string(),
                    "    let Some(text) = (unsafe { ffi_c_str(value) }) else { return std::ptr::null_mut(); };\n".to_string(),
                    format!("{qualified}::{variant}(text.to_string())"),
                    format!("Creates a {variant} {name} holding a copy of the text. NULL or invalid UTF-8 returns NULL."),
                ),
                Some(ty) if clone_types.contains(ty) && !CANONICAL_REF_CARRIERS.contains(&ty) => {
                    let payload_ty = qualify_type(ty);
                    (
                        format!("value: *const {payload_ty}"),
                        "    if value.is_null() {\n        return std::ptr::null_mut();\n    }\n".to_string(),
                        format!("{qualified}::{variant}(unsafe {{ &*value }}.clone())"),
                        format!("Creates a {variant} {name} holding a copy of the {ty}; the caller keeps and still frees its own value. NULL returns NULL."),
                    )
                }
                Some(ty) => {
                    report.push(format!("not lowered: {name}::{variant}({ty})"));
                    continue;
                }
            };
            if !seen_names.insert(ffi_name.clone()) {
                report.push(format!(
                    "not lowered: {name}::{variant}: {ffi_name} already exists"
                ));
                continue;
            }
            writeln!(
                output,
                "#[doc = \"flight-ffi contract|{contract}\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}({params}) -> *mut {qualified} {{\n{read}    let out: {qualified} = {value};\n    return Box::into_raw(Box::new(out));\n}}"
            )
            .unwrap();
            report.push(format!("variant constructor: {ffi_name}"));
            emitted += 1;
        }
        if emitted > 0 {
            boxed_types.insert(qualified);
        }
    }
    return DeclaredOutput {
        output,
        report,
        generated: Vec::new(),
        boxed_types: BTreeSet::new(),
    };
}

// Records whose text-list fields (`Vec<String>` or a `String` alias such as `Kind`) C reads through
// a length and an indexed owned copy of each entry.
const TEXT_LIST_FIELD_RECORDS: &[&str] = &["Scene3DPipelineCoverageExplanation"];

fn is_text_list_field(ty: &str) -> bool {
    let resolved = strip_crate_paths(&resolve_type_alias(ty.trim()));
    let Some(element) = resolved
        .strip_prefix("Vec<")
        .and_then(|rest| rest.strip_suffix('>'))
    else {
        return false;
    };
    return strip_crate_paths(&resolve_type_alias(element.trim())) == "String";
}

// `{field}_len` counts the entries and `{field}_at` returns an owned copy of one, freed with
// `flight_free_string`; a NULL record reads 0 and NULL, as does an index past the end.
fn generate_text_list_field_readers(snake: &str, qualified: &str, field: &str) -> Vec<(String, String)> {
    let len = format!("flight_get_{snake}_{field}_len");
    let at = format!("flight_get_{snake}_{field}_at");
    let owned = ownership_doc("owned-return", "flight_free_string", "std::ffi::c_char");
    return vec![
        (
            len.clone(),
            format!(
                "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {len}(ptr: *const {qualified}) -> usize {{\n    if ptr.is_null() {{ return 0; }}\n    return unsafe {{ &*ptr }}.{field}.len();\n}}"
            ),
        ),
        (
            at.clone(),
            format!(
                "{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {at}(ptr: *const {qualified}, index: usize) -> *mut std::ffi::c_char {{\n    if ptr.is_null() {{ return std::ptr::null_mut(); }}\n    match unsafe {{ &*ptr }}.{field}.get(index) {{\n        Some(value) => std::ffi::CString::new(value.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}\n}}"
            ),
        ),
    ];
}

// `Clone` records C builds field by field and stores in an optional field of another record by
// copy (the per-phase overrides of a document's interactive states).
const OPTIONAL_RECORD_FIELD_TYPES: &[&str] = &["FlightDocumentInteractiveState"];

// A parameter typed as the required pick of a host capability (TS
// `Required<Pick<Capability, 'field'>>`) takes the capability itself, as the TypeScript call does:
// the wrapper reads the capability (a host's lent token resolves through the lent-carrier guard,
// which runs after this rewrite), refuses one whose optional field is absent, and builds the
// required shape from it.
struct RequiredCapabilityPick {
    function: &'static str,
    param: &'static str,
    required: &'static str,
    capability: &'static str,
    field: &'static str,
}

const REQUIRED_CAPABILITY_PICKS: &[RequiredCapabilityPick] = &[RequiredCapabilityPick {
    function: "flight_attach_clipboard_watch",
    param: "host_clipboard_change",
    required: "HostClipboardChangeSubscriber",
    capability: "HostClipboardChangeCapability",
    field: "subscribe",
}];

// Replaces the generic lowering of `clone_skeleton3d_joint_hierarchy`, whose cloner parameter is an
// Arc closure C cannot build, with the callback wrapper in `skeleton3d_joint_cloner`.
fn apply_skeleton3d_joint_cloner(output: &str) -> String {
    let generated = format!("#[unsafe(no_mangle)]\n{}", skeleton3d_joint_cloner::GENERATED);
    let Some(start) = output.find(&generated) else {
        assert!(
            !output.contains("fn flight_clone_skeleton3d_joint_hierarchy("),
            "flight_clone_skeleton3d_joint_hierarchy changed shape; update skeleton3d_joint_cloner"
        );
        return output.to_string();
    };
    // The owned-return ownership doc above the attribute stays as emitted; the erased cloner's
    // parameter doc no longer describes any parameter.
    let before = &output[..start];
    let param_doc = before
        .rfind(skeleton3d_joint_cloner::GENERATED_PARAM_DOC)
        .filter(|at| before[*at..].lines().count() <= 2)
        .expect("the erased cloner parameter doc precedes the wrapper");
    return format!(
        "{}{}{}{}",
        &before[..param_doc],
        &before[param_doc + skeleton3d_joint_cloner::GENERATED_PARAM_DOC.len()..],
        skeleton3d_joint_cloner::REPLACEMENT,
        &output[start + generated.len()..]
    );
}

fn apply_required_capability_picks(output: &str) -> String {
    let mut output = output.to_string();
    for pick in REQUIRED_CAPABILITY_PICKS {
        let required_param = format!("{}: *const flight_sdk::{}", pick.param, pick.required);
        let header = format!("pub unsafe extern \"C\" fn {}(", pick.function);
        let start = output
            .find(&header)
            .unwrap_or_else(|| panic!("{} must be generated to take its capability", pick.function));
        let end = start + output[start..].find("\n}\n").expect("wrapper body ends") + 3;
        let wrapper = &output[start..end];
        let borrow = format!("unsafe {{ &*{} }}", pick.param);
        assert!(
            wrapper.lines().next().unwrap().contains(&required_param)
                && wrapper.matches(&borrow).count() == 1,
            "{} changed shape: it must take {} and borrow it once",
            pick.function,
            pick.required
        );
        let rewritten = wrapper
            .replacen(
                &required_param,
                &format!("{}: *const flight_sdk::{}", pick.param, pick.capability),
                1,
            )
            .replacen(
                &borrow,
                &format!(
                    "&{{ let Some({field}) = ({borrow}).{field}.clone() else {{ return; }}; flight_sdk::{required} {{ {field} }} }}",
                    field = pick.field,
                    required = pick.required,
                ),
                1,
            );
        output = format!("{}{}{}", &output[..start], rewritten, &output[end..]);
    }
    return output;
}

// Entities whose owning package keeps a live host subscription in their binding slot. Freeing one
// that is still attached would leave the host delivering into its signal, so the free runs the
// owner's dispose first, which detaches the subscription; disposing an unattached one is a no-op.
const DISPOSE_ON_FREE: &[(&str, &str)] = &[
    ("ClipboardWatch", "dispose_clipboard_watch"),
    ("MenuHighlight", "dispose_menu_highlight"),
    ("MenuSelect", "dispose_menu_select"),
];

fn apply_dispose_on_free(output: &str) -> String {
    let mut output = output.to_string();
    for (ty, dispose) in DISPOSE_ON_FREE {
        let free = format!(
            "pub unsafe extern \"C\" fn flight_free_{}(ptr: *mut flight_sdk::{ty}) {{\n    if !ptr.is_null() {{\n        unsafe {{ drop(Box::from_raw(ptr)); }}\n    }}\n}}",
            boxed_free_suffix(&qualify_type(ty))
        );
        if !output.contains(&free) {
            // The type has no C carrier in this feature set.
            continue;
        }
        let attributed = format!("#[unsafe(no_mangle)]\n{free}");
        assert_eq!(output.matches(&attributed).count(), 1, "{ty} has one free");
        let contract = format!(
            "#[doc = \"flight-ffi contract|Disposes the {ty} first, so a still-attached one stops its host subscription before it is released; NULL is ignored.\"]\n"
        );
        output = output.replacen(
            &attributed,
            &(contract + &attributed).replacen(
                "        unsafe { drop(Box::from_raw(ptr)); }",
                &format!(
                    "        unsafe {{ flight_sdk::{dispose}(&mut *ptr); }}\n        unsafe {{ drop(Box::from_raw(ptr)); }}"
                ),
                1,
            ),
            1,
        );
    }
    return output;
}

// Caller-authored records that a `*Runtime` also keeps a copy of. Each is an input the caller fills
// and passes by reference (the document's interactive states and the interaction flags, both copied
// into the interaction binding's runtime), so it keeps its generated default even though a runtime
// embeds it.
const CALLER_DATA_RUNTIME_FIELD_TYPES: &[&str] =
    &["FlightDocumentInteractiveStates", "NodeInteractiveStateFlags"];

// Every struct a scanned `*Runtime` struct embeds by value as a field: package-private substate
// its owner fills during an update pass, never caller data, so it gets no generated default.
// CALLER_DATA_RUNTIME_FIELD_TYPES are the exceptions.
fn collect_runtime_field_types(crates_dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for crate_dir in get_scan_crates() {
        let Ok(entries) = fs::read_dir(crates_dir.join(crate_dir).join("src")) else {
            continue;
        };
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(file) =
                root_census::parse_rust_source(&root_census::read_source_text(&path).unwrap())
            else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Struct(item) = item else {
                    continue;
                };
                if !item.ident.to_string().ends_with("Runtime") {
                    continue;
                }
                for field in &item.fields {
                    let syn::Type::Path(ty) = &field.ty else {
                        continue;
                    };
                    if let Some(segment) = ty.path.segments.last()
                        && segment.arguments.is_empty()
                    {
                        out.insert(segment.ident.to_string());
                    }
                }
            }
        }
    }
    return out;
}

// A host-supplied capability value (`HostSpawnCapability`): C borrows one from its host, never
// constructs it.
fn is_host_capability_type(ty: &str) -> bool {
    return is_host_supplied_type(ty)
        && ty.ends_with("Capability")
        && ty.chars().all(|c| c.is_alphanumeric() || c == '_');
}

// A `Host*` value is supplied by a host backend, never built by a C caller: host capability
// construction is withdrawn from the alpha ABI (Task S), so no generated constructor names one.
fn is_host_supplied_type(ty: &str) -> bool {
    return ty.starts_with("Host") && ty[4..].starts_with(char::is_uppercase);
}

// Every scanned type with a hand-written, non-generic `impl Default for X`.
fn collect_manual_default_types(crates_dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for crate_dir in get_scan_crates() {
        let Ok(entries) = fs::read_dir(crates_dir.join(crate_dir).join("src")) else {
            continue;
        };
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| root_census::is_library_path(path))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(file) = root_census::parse_rust_source(
                &root_census::read_source_text(&path).unwrap_or_default(),
            ) else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Impl(item) = item else {
                    continue;
                };
                let Some((_, trait_path, _)) = &item.trait_ else {
                    continue;
                };
                if !item.generics.params.is_empty()
                    || !trait_path
                        .segments
                        .last()
                        .is_some_and(|s| s.ident == "Default")
                {
                    continue;
                }
                if let syn::Type::Path(ty) = &*item.self_ty
                    && let Some(segment) = ty.path.segments.last()
                    && segment.arguments.is_empty()
                {
                    out.insert(segment.ident.to_string());
                }
            }
        }
    }
    return out;
}

// Every scanned non-generic struct with named fields, by name: its fields in declaration order with
// types as compact text, or None when any field is private. A name defined twice maps to None.
fn collect_plain_struct_fields(
    crates_dir: &Path,
) -> BTreeMap<String, Option<Vec<(String, String)>>> {
    let mut out: BTreeMap<String, Option<Vec<(String, String)>>> = BTreeMap::new();
    for crate_dir in get_scan_crates() {
        let Ok(entries) = fs::read_dir(crates_dir.join(crate_dir).join("src")) else {
            continue;
        };
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| root_census::is_library_path(path))
            .collect();
        paths.sort();
        for path in paths {
            let Ok(file) = root_census::parse_rust_source(
                &root_census::read_source_text(&path).unwrap_or_default(),
            ) else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Struct(item) = item else {
                    continue;
                };
                let name = item.ident.to_string();
                let syn::Fields::Named(named) = &item.fields else {
                    out.insert(name, None);
                    continue;
                };
                let fields = (item.generics.params.is_empty()
                    && named
                        .named
                        .iter()
                        .all(|field| matches!(field.vis, syn::Visibility::Public(_))))
                .then(|| {
                    return named
                        .named
                        .iter()
                        .map(|field| {
                            return (
                                field.ident.as_ref().unwrap().to_string(),
                                field.ty.to_token_stream().to_string().replace(' ', ""),
                            );
                        })
                        .collect();
                });
                let fields = if out.contains_key(&name) {
                    None
                } else {
                    fields
                };
                out.insert(name, fields);
            }
        }
    }
    return out;
}

// Every scanned struct with an `EntityRuntimeSlot` field: an entity, built only by its own
// `create*` under the allocate-initialize model, never by a generated default.
fn collect_entity_types(crates_dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for crate_dir in get_scan_crates() {
        let Ok(entries) = fs::read_dir(crates_dir.join(crate_dir).join("src")) else {
            continue;
        };
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
            .collect();
        paths.sort();
        for path in paths {
            let content = root_census::read_source_text(&path).unwrap();
            // A struct names its slot field's type, so a file without the name holds no entity.
            if !content.contains("EntityRuntimeSlot") {
                continue;
            }
            let Ok(file) = root_census::parse_rust_source(&content) else {
                continue;
            };
            for item in &file.items {
                let syn::Item::Struct(item) = item else {
                    continue;
                };
                let is_entity = item.fields.iter().any(|field| {
                    let syn::Type::Path(ty) = &field.ty else {
                        return false;
                    };
                    return ty
                        .path
                        .segments
                        .last()
                        .is_some_and(|segment| segment.ident == "EntityRuntimeSlot");
                });
                if is_entity {
                    out.insert(item.ident.to_string());
                }
            }
        }
    }
    return out;
}

fn collect_node_types(crates_dir: &Path) -> BTreeMap<String, NodeKind> {
    fn insert(out: &mut BTreeMap<String, NodeKind>, name: String, kind: NodeKind) {
        match out.insert(name.clone(), kind) {
            Some(previous) if previous != kind => {
                panic!("node type {name} was classified as both {previous:?} and {kind:?}")
            }
            _ => {}
        }
    }

    fn simple_type_name(ty: &syn::Type) -> Option<String> {
        let syn::Type::Path(path) = ty else {
            return None;
        };
        return path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string());
    }

    fn first_macro_type(mac: &syn::Macro) -> Option<String> {
        let tokens = mac.tokens.to_string();
        let name: String = tokens
            .chars()
            .skip_while(|character| character.is_whitespace())
            .take_while(|character| character.is_alphanumeric() || *character == '_')
            .collect();
        return (!name.is_empty()).then_some(name);
    }

    fn visit_items(items: &[syn::Item], out: &mut BTreeMap<String, NodeKind>) {
        for item in items {
            match item {
                syn::Item::Macro(item) => {
                    let Some(name) = item
                        .mac
                        .path
                        .segments
                        .last()
                        .map(|part| part.ident.to_string())
                    else {
                        continue;
                    };
                    let kind = match name.as_str() {
                        "impl_node2d" | "impl_shape_node2d" => Some(NodeKind::Node2D),
                        "impl_node3d" => Some(NodeKind::Node3D),
                        _ => None,
                    };
                    if let Some(kind) = kind
                        && let Some(ty) = first_macro_type(&item.mac)
                    {
                        insert(out, ty, kind);
                    }
                }
                syn::Item::Impl(item) => {
                    let is_node = item
                        .trait_
                        .as_ref()
                        .and_then(|(_, path, _)| path.segments.last())
                        .is_some_and(|segment| segment.ident == "Node");
                    if is_node && let Some(ty) = simple_type_name(&item.self_ty) {
                        out.entry(ty).or_insert(NodeKind::Node);
                    }
                }
                syn::Item::Mod(item) => {
                    if let Some((_, items)) = &item.content {
                        visit_items(items, out);
                    }
                }
                _ => {}
            }
        }
    }

    let mut out = BTreeMap::new();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        let Ok(entries) = fs::read_dir(src_dir) else {
            continue;
        };
        let mut entries: Vec<_> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let content = root_census::read_source_text(entry.path()).unwrap();
            if let Ok(file) = root_census::parse_rust_source(&content) {
                visit_items(&file.items, &mut out);
            }
        }
    }
    return out;
}

fn simple_ref_inner(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let value = resolved
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
        .unwrap_or(&resolved)
        .trim();
    let inner = value.strip_prefix("Ref<")?.strip_suffix('>')?.trim();
    (!inner.contains('<') && !inner.contains("dyn ") && !inner.contains("::"))
        .then(|| inner.to_string())
}

fn simple_owned_return(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let value = resolved
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
        .unwrap_or(&resolved)
        .trim();
    if value.starts_with("Ref<") || value.starts_with("Arc<") {
        return None;
    }
    let value = value
        .strip_prefix("Box<")
        .and_then(|rest| rest.strip_suffix('>'))
        .unwrap_or(value)
        .trim();
    if value.is_empty()
        || value.contains('<')
        || value.contains("::")
        || value.starts_with('&')
        || value.starts_with('[')
        || value.starts_with('(')
        || is_scalar(value)
        || is_known_enum(value)
        || value == "String"
    {
        return None;
    }
    return Some(value.to_string());
}

fn simple_borrowed_type(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let inner = resolved
        .strip_prefix("&mut ")
        .or_else(|| resolved.strip_prefix('&'))?
        .trim();
    if inner.is_empty()
        || inner.contains('<')
        || inner.contains("::")
        || inner.starts_with('[')
        || inner.starts_with("dyn ")
        || is_scalar(inner)
        || is_known_enum(inner)
        || inner == "str"
    {
        return None;
    }
    return Some(inner.to_string());
}

// A single-level instance of a scanned generic (`KindMap<TilemapFormatEntry>`): both names plain
// identifiers. Only an explicitly marked state seam may return one, so automatic discovery stays
// limited to plain types.
fn simple_generic_instance(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let (name, rest) = resolved.split_once('<')?;
    let arg = rest.strip_suffix('>')?.trim();
    let plain = |text: &str| {
        return !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_');
    };
    let name = name.trim();
    if !plain(name)
        || !plain(arg)
        || matches!(
            name,
            "Option" | "Box" | "Ref" | "Arc" | "Vec" | "RwLock" | "Mutex"
        )
        || is_scalar(arg)
    {
        return None;
    }
    return Some(format!("{name}<{arg}>"));
}

fn simple_borrowed_generic_instance(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let inner = resolved
        .strip_prefix("&mut ")
        .or_else(|| resolved.strip_prefix('&'))?;
    return simple_generic_instance(inner);
}

// The plain record element of a borrowed `&[T]` list parameter.
fn simple_borrowed_slice_element(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let element = resolved.strip_prefix("&[")?.strip_suffix(']')?.trim();
    return simple_borrowed_type(&format!("&{element}"));
}

fn simple_borrowed_ref_inner(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let inner = resolved
        .strip_prefix("&mut ")
        .or_else(|| resolved.strip_prefix('&'))?
        .trim();
    return simple_ref_inner(inner);
}

fn collect_borrow_production(crates_dir: &Path) -> BorrowProduction {
    let mut out = BorrowProduction::default();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if !src_dir.exists() {
            continue;
        }
        for function in collect_pub_fns(&src_dir) {
            out.function_names.insert(function.name.clone());
            // An explicitly marked state seam borrows the records its list parameters take, though
            // it has no TypeScript export; only those borrows count, never its return.
            if function.root_state_seam && explicit_skip_category(&function.name).is_none() {
                for parameter in &function.params {
                    if let Some(element) = simple_borrowed_slice_element(&parameter.ty) {
                        out.borrowers
                            .entry(element)
                            .or_default()
                            .insert(function.name.clone());
                    }
                }
            }
            if function.lacks_public_export || explicit_skip_category(&function.name).is_some() {
                continue;
            }
            if let Some(ret) = &function.ret {
                if let Some(ty) = simple_ref_inner(ret) {
                    if strip_crate_paths(&resolve_type_alias(ret.trim())).starts_with("Option<") {
                        out.optional_ref_producers
                            .entry(ty.clone())
                            .or_default()
                            .insert(function.name.clone());
                    }
                    out.ref_producers
                        .entry(ty)
                        .or_default()
                        .insert(function.name.clone());
                } else if let Some(ty) = simple_owned_return(ret) {
                    if strip_crate_paths(&resolve_type_alias(ret.trim())).starts_with("Option<") {
                        out.optional_owned_producers
                            .entry(ty.clone())
                            .or_default()
                            .insert(function.name.clone());
                    }
                    out.owned_producers
                        .entry(ty)
                        .or_default()
                        .insert(function.name.clone());
                }
            }
            for parameter in &function.params {
                if let Some(ty) = simple_borrowed_ref_inner(&parameter.ty) {
                    out.ref_borrowers
                        .entry(ty)
                        .or_default()
                        .insert(function.name.clone());
                } else if let Some(ty) = simple_borrowed_type(&parameter.ty)
                    .or_else(|| simple_borrowed_generic_instance(&parameter.ty))
                {
                    out.borrowers
                        .entry(ty)
                        .or_default()
                        .insert(function.name.clone());
                }
            }
        }
    }
    return out;
}

// `create_X() -> X` with no parameters, where public functions borrow `X` and no public function
// produces it, or only as a nullable `Option<X>` return the reachability graph does not seed from. TypeScript keeps such state in its module; Rust makes it an explicit value, and C
// needs the one constructor to call the public functions at all.
fn is_state_seam_constructor(func: &ParsedFn) -> bool {
    if !func.name.starts_with("create_") || !func.params.is_empty() {
        return false;
    }
    let Some(ty) = func.ret.as_deref().and_then(simple_owned_return) else {
        return false;
    };
    return is_unseeded_borrowed_state(&ty);
}

// An explicit marker may opt in a crate-root or contract-only constructor, so unlike automatic
// state-seam discovery it may name the required parameters C must supply. Its owned return still
// has to be state public functions borrow and no non-null public producer can already seed. A
// shared `Ref<T>` return follows the same rule against public `&Ref<T>` borrowers and keeps the
// SDK's shared-handle ownership intact.
fn is_marked_state_seam_constructor(func: &ParsedFn) -> bool {
    if func.is_async || !func.name.starts_with("create_") {
        return false;
    }
    let Some(ret) = func.ret.as_deref() else {
        return false;
    };
    if strip_crate_paths(&resolve_type_alias(ret.trim())).starts_with("Option<") {
        return false;
    }
    if let Some(ty) = simple_owned_return(ret).or_else(|| simple_generic_instance(ret)) {
        return is_unseeded_borrowed_state(&ty);
    }
    let Some(ty) = simple_ref_inner(ret) else {
        return false;
    };
    return is_unseeded_borrowed_ref_state(&ty);
}

fn is_unseeded_borrowed_state(ty: &str) -> bool {
    let Some(inventory) = BORROW_PRODUCTION.get() else {
        return false;
    };
    return inventory.borrowers.contains_key(ty)
        && !inventory.ref_producers.contains_key(ty)
        && has_no_nonoptional_producer(
            &inventory.owned_producers,
            &inventory.optional_owned_producers,
            ty,
        );
}

fn is_unseeded_borrowed_ref_state(ty: &str) -> bool {
    let Some(inventory) = BORROW_PRODUCTION.get() else {
        return false;
    };
    return inventory.ref_borrowers.contains_key(ty)
        && has_no_nonoptional_producer(
            &inventory.ref_producers,
            &inventory.optional_ref_producers,
            ty,
        );
}

fn has_no_nonoptional_producer(
    producers: &BTreeMap<String, BTreeSet<String>>,
    optional_producers: &BTreeMap<String, BTreeSet<String>>,
    ty: &str,
) -> bool {
    return producers.get(ty).is_none_or(|all| {
        return optional_producers
            .get(ty)
            .is_some_and(|optional| all.is_subset(optional));
    });
}

// The free names of canonical carriers that first crossed C as owned boxes. The carrier became one
// shared handle, and these names stay as aliases of its `_ref` free so existing C, HL and Haxe
// callers keep linking; callers must still rebuild, since the handle's representation changed.
const CANONICAL_FREE_ALIASES: &[(&str, &str)] = &[
    ("Camera2D", "flight_free_camera2_d"),
    ("SelectionState", "flight_free_selection_state"),
];

// Types C holds only as one shared `Ref` handle: every producer returns that handle (an owned value
// is wrapped into a fresh one), every borrower locks it, a by-value consumer clones the value under
// a read lock, and its one free releases one handle. TextFormat additionally validates every handle
// against a registry of issued tokens.
const CANONICAL_REF_CARRIERS: &[&str] = &[
    "AnimationClip",
    "AssetDescriptor",
    "Bitmap",
    "Camera2D",
    "GlobalShortcut",
    "LogState",
    "MidiAccess",
    "MidiInputPort",
    "MidiOutputPort",
    "NetRequest",
    "NetResponse",
    "Path",
    "PathMorph",
    "Scene3DDocument",
    "SelectionState",
    "StatechartRaw",
    "TextFormat",
    "TextLayoutResult",
    "Texture",
    "Texture2D",
    "XmlElement",
];

// Plain caller-supplied descriptors with required fields need a producer just like options do.
// Keep this list explicit: admitting a descriptor proves its exact field representation and owned
// lifecycle rather than constructing every public record opportunistically.
const REQUIRED_FIELD_STRUCT_CARRIERS: &[&str] = &["StorageNamespace"];

fn is_canonical_ref_carrier(ty: &str) -> bool {
    return CANONICAL_REF_CARRIERS.contains(&ty.trim());
}

// `T` -> `Ref<T>` and `Option<T>` -> `Option<Ref<T>>` for a canonical carrier `T`.
fn normalize_canonical_return(mut func: ParsedFn) -> ParsedFn {
    let Some(ret) = func.ret.clone() else {
        return func;
    };
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ret.trim())));
    let (inner, optional) = match resolved
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        Some(inner) => (inner.trim().to_string(), true),
        None => (resolved.trim().to_string(), false),
    };
    if !is_canonical_ref_carrier(&inner) {
        return func;
    }
    func.ret = Some(if optional {
        format!("Option<Ref<{inner}>>")
    } else {
        format!("Ref<{inner}>")
    });
    func.canonical_wrap = Some(optional);
    return func;
}

// A slice, array or vector whose elements are canonical carriers by value or by plain reference:
// C would hand over raw elements, so the collection has no lowering until it takes handles.
fn canonical_element_collection(ty: &str) -> bool {
    let inner = ty
        .strip_prefix("&mut [")
        .or_else(|| ty.strip_prefix("&["))
        .or_else(|| ty.strip_prefix('['))
        .and_then(|rest| rest.strip_suffix(']'))
        .map(|rest| rest.split(';').next().unwrap_or(rest))
        .or_else(|| {
            ty.strip_prefix("Vec<")
                .or_else(|| ty.strip_prefix("&Vec<"))
                .or_else(|| ty.strip_prefix("&mut Vec<"))
                .and_then(|rest| rest.strip_suffix('>'))
        });
    let Some(inner) = inner else {
        return false;
    };
    let inner = inner.trim();
    let inner = inner
        .strip_prefix("&mut ")
        .or_else(|| inner.strip_prefix('&'))
        .unwrap_or(inner)
        .trim();
    return is_canonical_ref_carrier(inner);
}

fn wrap_canonical_call(func: &ParsedFn, call: String) -> String {
    return match func.canonical_wrap {
        None => call,
        Some(false) => format!("std::sync::Arc::new(std::sync::RwLock::new({call}))"),
        Some(true) => {
            format!("({call}).map(|value| std::sync::Arc::new(std::sync::RwLock::new(value)))")
        }
    };
}

fn is_ref_only_borrow_type(ty: &str) -> bool {
    if is_canonical_ref_carrier(ty) {
        return true;
    }
    let Some(inventory) = BORROW_PRODUCTION.get() else {
        return false;
    };
    return inventory.ref_producers.contains_key(ty) && !inventory.owned_producers.contains_key(ty);
}

fn generate_dual_produced_report(inventory: &BorrowProduction) -> String {
    let mut out = String::from(
        "type\tref_producers\towned_producers\taffected_borrowers\tborrower_functions\n",
    );
    for ty in inventory
        .ref_producers
        .keys()
        .filter(|ty| inventory.owned_producers.contains_key(*ty))
    {
        let ref_count = inventory.ref_producers[ty].len();
        let owned_count = inventory.owned_producers[ty].len();
        let borrowers = inventory.borrowers.get(ty).cloned().unwrap_or_default();
        write!(out, "{ty}\t{ref_count}\t{owned_count}\t{}", borrowers.len()).unwrap();
        if !borrowers.is_empty() {
            write!(
                out,
                "\t{}",
                borrowers.into_iter().collect::<Vec<_>>().join(",")
            )
            .unwrap();
        }
        out.push('\n');
    }
    return out;
}

// The crates whose public functions are scanned, in name order: the standard list, plus the GL
// backend crates when the `host-sdl` feature links a host that can make a GL context current.
fn get_scan_crates() -> Vec<&'static str> {
    let mut crates = SCAN_CRATES.to_vec();
    if is_cargo_feature_enabled("CARGO_FEATURE_HOST_SDL") {
        crates.extend_from_slice(GL_SCAN_CRATES);
        crates.sort_unstable();
    }
    return crates;
}

/// One generation run: the flight-ffi manifest directory whose sibling crates are scanned, the
/// directory every emitted file is written to, and the enabled flight-ffi features by their
/// `CARGO_FEATURE_*` suffix (`HOST_SDL` for `host-sdl`).
pub struct GenerateConfig {
    pub manifest_dir: PathBuf,
    pub out_dir: PathBuf,
    pub features: BTreeSet<String>,
    // Cargo build-script directives are printed only when Cargo runs the generator.
    pub cargo_directives: bool,
    // Rewrite the committed signal inventory instead of checking it.
    pub update_signal_inventory: bool,
}

/// Generates from the environment Cargo gives the flight-ffi build script.
pub fn generate_from_cargo_env() {
    // The C consumer test builds and links its executable with the same target and rustc Cargo
    // builds this crate with.
    println!(
        "cargo::rustc-env=FLIGHT_FFI_TARGET={}",
        env::var("TARGET").unwrap()
    );
    println!(
        "cargo::rustc-env=FLIGHT_FFI_HOST={}",
        env::var("HOST").unwrap()
    );
    println!(
        "cargo::rustc-env=FLIGHT_FFI_RUSTC={}",
        env::var("RUSTC").unwrap()
    );
    let features = env::vars_os()
        .filter_map(|(key, _)| {
            return key
                .to_str()?
                .strip_prefix("CARGO_FEATURE_")
                .map(str::to_string);
        })
        .collect();
    generate(GenerateConfig {
        manifest_dir: PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()),
        out_dir: PathBuf::from(env::var("OUT_DIR").unwrap()),
        features,
        cargo_directives: true,
        update_signal_inventory: env::var("FLIGHT_FFI_UPDATE_SIGNAL_INVENTORY")
            .is_ok_and(|value| value == "1"),
    });
}

/// The `CARGO_FEATURE_*` suffix of a flight-ffi feature name (`host-sdl` -> `HOST_SDL`).
pub fn get_cargo_feature_suffix(feature: &str) -> String {
    return feature.to_ascii_uppercase().replace('-', "_");
}

/// Writes every generated file for one feature set into `config.out_dir`. The generator keeps
/// process-wide scan state, so one process runs at most one generation.
pub fn generate(config: GenerateConfig) {
    assert!(
        GENERATE_CONFIG.set(config).is_ok(),
        "one process runs at most one flight-ffi generation"
    );
    let config = GENERATE_CONFIG.get().unwrap();
    let manifest_dir = config.manifest_dir.clone();
    let crates_dir = manifest_dir.parent().unwrap();
    let out_dir = config.out_dir.clone();

    let mut all_output = String::from("use flight_sdk;\n\n");
    all_output.push_str(generate_checked_slice_support());
    all_output.push_str(FFI_C_STR_SUPPORT);
    all_output.push_str(FFI_REF_GROUP_SUPPORT);
    all_output.push_str(generate_node_handle_support());
    all_output.push_str(generate_shape_bounds_context_support());
    all_output.push_str(generate_owned_byte_reader_support());
    let mut boxed_types: BTreeSet<String> = BTreeSet::new();
    boxed_types.insert("FlightNode".to_string());
    boxed_types.insert("FlightNodeArray".to_string());
    let mut vec_ref_handle_specs: BTreeSet<VecRefHandleSpec> = BTreeSet::new();
    let mut vec_handle_specs: BTreeSet<VecHandleSpec> = BTreeSet::new();
    let mut seen_names: BTreeSet<String> = BTreeSet::new();
    let mut stats_total_fns = 0usize;
    let mut stats_public_fns = 0usize;
    let mut stats_non_public_fns = 0usize;
    let mut stats_generated_sources = 0usize;
    let mut stats_generated_wrappers = 0usize;
    let mut stats_constant_values = 0usize;
    let mut stats_type_values = 0usize;
    let mut stats_type_value_reports = String::new();
    let mut pending_constants = Vec::new();
    let mut stats_sdk_contract_decisions = BTreeMap::new();
    let mut stats_public_skips = BTreeMap::new();
    let mut census_decisions = root_census::Decisions::default();
    let mut state_seam_constructors = Vec::new();
    let mut canonical_constructors = Vec::new();
    let mut stats_skipped: std::collections::BTreeMap<String, usize> =
        std::collections::BTreeMap::new();

    let mut enum_definitions: BTreeMap<String, Vec<KnownEnum>> = BTreeMap::new();
    let mut field_enum_definitions: BTreeMap<String, Vec<KnownEnum>> = BTreeMap::new();
    let mut type_definitions = BTreeMap::new();
    let mut callback_definitions = BTreeMap::new();
    let mut function_value_definitions = BTreeMap::new();
    let mut payload_definitions = BTreeMap::<String, Vec<Vec<(String, Option<String>)>>>::new();
    let mut scalar_alias_definitions = BTreeMap::<String, Vec<String>>::new();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if !src_dir.exists() {
            continue;
        }
        let lib_path = src_dir.join("lib.rs");
        let exported_types = if lib_path.exists() {
            collect_exported_type_names(&lib_path, &src_dir)
        } else {
            BTreeSet::new()
        };
        let mut entries: Vec<_> = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path().extension().is_some_and(|ext| ext == "rs")
                    && root_census::is_library_path(&e.path())
            })
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let fname = entry.file_name().to_string_lossy().to_string();
            if fname == "contract.rs" || fname == "lib.rs" {
                continue;
            }
            let content = root_census::read_source_text(entry.path()).unwrap();
            parse_simple_enums(&content, dir_name, "#[repr(u32)]", &mut enum_definitions);
            parse_simple_enums(
                &content,
                dir_name,
                "#[repr(u8)]",
                &mut field_enum_definitions,
            );
            parse_type_definitions(&content, &exported_types, &mut type_definitions);
            let file = root_census::parse_rust_source(&content).unwrap_or_else(|error| {
                panic!("failed to parse {}: {error}", entry.path().display())
            });
            callback_alias::collect_callback_aliases(&file, dir_name, &mut callback_definitions);
            function_values::collect_function_value_aliases(&file, &mut function_value_definitions);
            collect_payload_enums(&file, &mut payload_definitions);
            collect_scalar_alias_definitions(&file, &mut scalar_alias_definitions);
        }
    }
    let _ = SCALAR_ALIASES.set(
        scalar_alias_definitions
            .into_iter()
            .filter_map(|(name, mut definitions)| {
                (definitions.len() == 1 && (is_scalar(&definitions[0]) || definitions[0] == "Kind"))
                    .then(|| (name, definitions.remove(0)))
            })
            .collect(),
    );
    let callback_aliases =
        callback_alias::check_callback_aliases(&callback_definitions, LOWERED_CALLBACK_ALIASES)
            .unwrap_or_else(|error| panic!("{error}"));
    let _ = CALLBACK_ALIASES.set(callback_aliases);
    let _ = FUNCTION_VALUE_ALIASES.set(function_value_definitions);
    let _ = PAYLOAD_ENUMS.set(
        payload_definitions
            .into_iter()
            .filter_map(|(name, mut definitions)| {
                (definitions.len() == 1).then(|| (name, definitions.remove(0)))
            })
            .collect(),
    );
    let known_enums: BTreeMap<String, KnownEnum> = enum_definitions
        .into_iter()
        .filter_map(|(name, mut definitions)| {
            (definitions.len() == 1).then(|| (name, definitions.remove(0)))
        })
        .collect();
    for (name, module) in CONTRACT_LANE_ENUMS {
        let owner = known_enums.get(*name).map(|known| known.owner.as_str());
        assert_eq!(
            owner.map(|owner| owner.trim_start_matches("flight-").replace('-', "_")),
            Some(module.to_string()),
            "{name} must stay a #[repr(u32)] unit enum owned by the {module} crate"
        );
    }
    let field_enums: BTreeMap<String, KnownEnum> = field_enum_definitions
        .into_iter()
        .filter(|(name, _)| !known_enums.contains_key(name))
        .filter_map(|(name, mut definitions)| {
            (definitions.len() == 1).then(|| (name, definitions.remove(0)))
        })
        .collect();
    let _ = FIELD_ENUMS.set(field_enums);
    let _ = KNOWN_ENUMS.set(known_enums);
    let _ = TYPE_DEFINITIONS.set(type_definitions);
    let _ = CLONE_TYPES.set(collect_clone_types(crates_dir));
    let _ = RESULT_ALIASES.set(collect_result_aliases(crates_dir));
    let _ = RECORD_TYPES.set(collect_record_types(crates_dir));
    let (root_type_names, contract_only_type_modules) = collect_type_lanes(crates_dir);
    let _ = ROOT_TYPE_NAMES.set(root_type_names);
    let _ = CONTRACT_ONLY_TYPE_MODULES.set(contract_only_type_modules);
    let _ = NODE_TYPES.set(collect_node_types(crates_dir));
    let borrow_production = collect_borrow_production(crates_dir);
    let dual_report = generate_dual_produced_report(&borrow_production);
    fs::write(out_dir.join("ffi_dual_produced_types.tsv"), &dual_report).unwrap();
    // A carrier crosses C in one representation: a type with both shared-`Ref` and owned public
    // producers fails generation until it is canonical or its shared producer has a value seam.
    let dual_types: Vec<&str> = dual_report
        .lines()
        .skip(1)
        .filter_map(|line| line.split('\t').next())
        .collect();
    assert!(
        dual_types.is_empty(),
        "carriers produced both as Ref and by value: {}",
        dual_types.join(", ")
    );
    let _ = BORROW_PRODUCTION.set(borrow_production);

    let mut host_capability_inventory = Vec::new();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if src_dir.exists() {
            host_capability_inventory.extend(collect_host_capability_inventory(
                dir_name, &src_dir, crates_dir,
            ));
        }
    }
    host_capability_inventory
        .sort_by(|a, b| (&a.owner, &a.name, &a.source).cmp(&(&b.owner, &b.name, &b.source)));
    fs::write(
        out_dir.join("host_capability_inventory.txt"),
        generate_host_capability_inventory_report(&host_capability_inventory),
    )
    .unwrap();

    let defined_type_names = collect_crate_defined_type_names(crates_dir);
    let mut signal_inventory = Vec::new();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if src_dir.exists() {
            signal_inventory.extend(collect_signal_inventory(
                dir_name,
                &src_dir,
                crates_dir,
                &defined_type_names,
            ));
        }
    }
    signal_inventory.sort_by(|a, b| {
        (&a.owner, &a.source, &a.item, &a.payload).cmp(&(&b.owner, &b.source, &b.item, &b.payload))
    });
    let _ = REF_OWNED_SIGNAL_OWNERS.set(collect_ref_owned_signal_owners(crates_dir));
    let signal_inventory_report = generate_signal_inventory_report(&signal_inventory);
    fs::write(
        out_dir.join("signal_inventory.txt"),
        &signal_inventory_report,
    )
    .unwrap();
    check_signal_inventory(&signal_inventory, &signal_inventory_report);

    // Discover owned producers to a fixed point. A wrapper is eligible to produce a handle only
    // after every owned handle it consumes is already producible; consequently a consumer cycle
    // cannot bootstrap an otherwise unconstructible C handle. Policy exclusions run inside the
    // normal generators and therefore cannot become producers through this pre-pass.
    let _ = DYN_FIELD_VIEWS.set(collect_dyn_field_views(crates_dir));
    let _ = PRODUCIBLE_TYPES.set(Mutex::new(
        VARIANT_PRODUCED_TYPES
            .iter()
            .chain(OPTIONS_PRODUCED_TYPES)
            .map(|ty| ty.to_string())
            .collect(),
    ));
    loop {
        let mut discovered = BTreeSet::new();
        for dir_name in get_scan_crates() {
            let src_dir = crates_dir.join(dir_name).join("src");
            if !src_dir.exists() {
                continue;
            }
            for func in get_scanned_pub_fns(&src_dir).iter() {
                let generated = if has_mono_dyn_param(&func) {
                    !generate_mono_wrappers(&func).is_empty()
                        || get_function_value_producer_type(&func).is_some()
                } else {
                    generate_ffi_wrapper(&func).is_some()
                };
                if generated {
                    discovered.extend(owned_producer_types(&func));
                }
            }
        }
        let mut producible = PRODUCIBLE_TYPES.get().unwrap().lock().unwrap();
        let previous_len = producible.len();
        producible.extend(discovered);
        if producible.len() == previous_len {
            break;
        }
    }

    let mut actual_produced_types: BTreeSet<String> = VARIANT_PRODUCED_TYPES
        .iter()
        .chain(OPTIONS_PRODUCED_TYPES)
        .map(|ty| ty.to_string())
        .collect();
    let mut actual_consumed_types = BTreeSet::new();
    // Every scanned public SDK function, lowered or skipped: a generated constructor never takes a
    // name an SDK function already owns, so a binding derived from that function's own signature
    // cannot meet a different wrapper under the same symbol.
    let mut scanned_fn_names = BTreeSet::new();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if !src_dir.exists() {
            continue;
        }
        emit_cargo_directive(&format!("rerun-if-changed={}", src_dir.display()));

        let fns = get_scanned_pub_fns(&src_dir);
        scanned_fn_names.extend(fns.iter().map(|func| func.name.clone()));
        let structs = collect_pub_structs(&src_dir);

        let mut crate_output = String::new();
        let mut crate_used = false;
        for func in fns.iter() {
            stats_total_fns += 1;
            assert!(
                !takes_shape_command_argument_cursor(func)
                    || func.lacks_public_export
                    || get_function_value_alias(func).is_some(),
                "{} takes a ShapeCommandArgumentCursor, so it must cross only as a handler value",
                func.name
            );
            if func.lacks_public_export {
                stats_non_public_fns += 1;
            } else {
                stats_public_fns += 1;
            }
            if has_mono_dyn_param(func) {
                let mut wrappers = generate_mono_wrappers(func);
                if wrappers.is_empty()
                    && let Some(alias) = get_function_value_alias(func)
                {
                    let (wrapper, boxed_ty) = generate_function_value_wrapper(func, alias);
                    wrappers.push((format!("flight_{}", func.name), wrapper, boxed_ty));
                }
                if wrappers.is_empty() {
                    let skip_reason = categorize_skip(func);
                    if !func.lacks_public_export {
                        stats_public_skips.insert(func.name.clone(), skip_reason.clone());
                    }
                    if func.sdk_contract_export {
                        stats_sdk_contract_decisions
                            .insert(func.name.clone(), format!("skipped: {skip_reason}"));
                    }
                    census_decisions
                        .skipped
                        .insert(format!("{dir_name}|{}", func.name), skip_reason.clone());
                    *stats_skipped.entry(skip_reason).or_insert(0) += 1;
                } else {
                    let mut emitted = false;
                    let mut emitted_wrappers = 0usize;
                    let mut emitted_names = BTreeSet::new();
                    for (ffi_name, wrapper, boxed_ty) in wrappers {
                        if !seen_names.contains(&ffi_name) {
                            writeln!(crate_output, "{wrapper}").unwrap();
                            emitted_names.insert(ffi_name.clone());
                            seen_names.insert(ffi_name);
                            crate_used = true;
                            emitted = true;
                            emitted_wrappers += 1;
                            stats_generated_wrappers += 1;
                            if let Some(ty) = boxed_ty.filter(|ty| needs_generic_boxed_free(ty)) {
                                boxed_types.insert(ty);
                            }
                        }
                    }
                    if emitted {
                        actual_produced_types.extend(owned_producer_types(func));
                        actual_consumed_types.extend(owned_consumed_types(func));
                        stats_generated_sources += 1;
                        census_decisions
                            .generated
                            .insert(format!("{dir_name}|{}", func.name), emitted_names);
                        if func.sdk_contract_export {
                            stats_sdk_contract_decisions.insert(
                                func.name.clone(),
                                format!("generated: {emitted_wrappers} wrapper(s)"),
                            );
                        }
                        collect_vec_ref_handle_specs(func, &mut vec_ref_handle_specs);
                        collect_vec_handle_specs(func, &mut vec_handle_specs);
                    } else {
                        let skip_reason = format!("duplicate_ffi_symbol({})", func.name);
                        if !func.lacks_public_export {
                            stats_public_skips.insert(func.name.clone(), skip_reason.clone());
                        }
                        if func.sdk_contract_export {
                            stats_sdk_contract_decisions
                                .insert(func.name.clone(), format!("skipped: {skip_reason}"));
                        }
                        census_decisions
                            .skipped
                            .insert(format!("{dir_name}|{}", func.name), skip_reason.clone());
                        *stats_skipped.entry(skip_reason).or_insert(0) += 1;
                    }
                }
            } else {
                let ffi_name = format!("flight_{}", func.name);
                if seen_names.contains(&ffi_name) {
                    let skip_reason = format!("duplicate_ffi_symbol({})", func.name);
                    if !func.lacks_public_export {
                        stats_public_skips.insert(func.name.clone(), skip_reason.clone());
                    }
                    if func.sdk_contract_export {
                        stats_sdk_contract_decisions
                            .insert(func.name.clone(), format!("skipped: {skip_reason}"));
                    }
                    census_decisions
                        .skipped
                        .insert(format!("{dir_name}|{}", func.name), skip_reason.clone());
                    *stats_skipped.entry(skip_reason).or_insert(0) += 1;
                    continue;
                }
                if let Some((wrapper, boxed_ty)) = generate_ffi_wrapper(func) {
                    writeln!(crate_output, "{wrapper}").unwrap();
                    seen_names.insert(ffi_name.clone());
                    crate_used = true;
                    collect_vec_ref_handle_specs(func, &mut vec_ref_handle_specs);
                    collect_vec_handle_specs(func, &mut vec_handle_specs);
                    actual_produced_types.extend(owned_producer_types(func));
                    actual_consumed_types.extend(owned_consumed_types(func));
                    stats_generated_sources += 1;
                    stats_generated_wrappers += 1;
                    if func.state_seam {
                        state_seam_constructors.push(ffi_name.clone());
                    }
                    census_decisions.generated.insert(
                        format!("{dir_name}|{}", func.name),
                        BTreeSet::from([ffi_name]),
                    );
                    if func.sdk_contract_export {
                        stats_sdk_contract_decisions
                            .insert(func.name.clone(), "generated: 1 wrapper(s)".to_string());
                    }
                    if let Some(ty) = boxed_ty.filter(|ty| needs_generic_boxed_free(ty)) {
                        boxed_types.insert(ty);
                    }
                } else {
                    let skip_reason = categorize_skip(func);
                    if !func.lacks_public_export {
                        stats_public_skips.insert(func.name.clone(), skip_reason.clone());
                    }
                    if func.sdk_contract_export {
                        stats_sdk_contract_decisions
                            .insert(func.name.clone(), format!("skipped: {skip_reason}"));
                    }
                    census_decisions
                        .skipped
                        .insert(format!("{dir_name}|{}", func.name), skip_reason.clone());
                    *stats_skipped.entry(skip_reason).or_insert(0) += 1;
                }
            }
        }
        for s in &structs {
            let accessors = generate_field_accessors(&s.name, &s.fields, &mut seen_names);
            if !accessors.is_empty() {
                crate_output.push_str(&accessors);
                crate_used = true;
            }
        }
        // Constants project after every wrapper has claimed its name, so a function always keeps
        // its own symbol and a constant yields to it.
        pending_constants.extend(
            collect_constant_values(&src_dir)
                .into_iter()
                .map(|constant| (dir_name, constant)),
        );
        if crate_used {
            writeln!(all_output, "// {dir_name}").unwrap();
            all_output.push_str(&crate_output);
            writeln!(all_output).unwrap();
        }
    }

    let declared = generate_declared_instantiations(crates_dir, &mut seen_names);
    writeln!(all_output, "// declared instantiations").unwrap();
    all_output.push_str(&declared.output);
    writeln!(all_output).unwrap();
    boxed_types.extend(declared.boxed_types.iter().cloned());
    let upcasts = generate_dyn_upcasts(crates_dir, &mut seen_names, &mut boxed_types);
    writeln!(all_output, "// dyn upcasts").unwrap();
    all_output.push_str(&upcasts.output);
    writeln!(all_output).unwrap();
    let field_views = generate_dyn_field_view_accessors(crates_dir, &mut seen_names);
    writeln!(all_output, "// dyn field views").unwrap();
    all_output.push_str(&field_views.output);
    writeln!(all_output).unwrap();
    let (mut record_list_items, mut record_list_report) =
        generate_record_list_element_accessors(crates_dir, &mut seen_names);
    let (embedded_items, embedded_report) =
        generate_shared_embedded_record_accessors(crates_dir, &mut seen_names);
    record_list_items.extend(embedded_items);
    record_list_report.extend(embedded_report);
    // Every candidate joins the output so the reachability solve below sees chains through lists;
    // the unreachable ones are withheld before anything is written.
    let mut record_list_candidates = render_record_list_element_accessors(&record_list_items, None);
    writeln!(all_output, "// record list elements").unwrap();
    all_output.push_str(&record_list_candidates);
    writeln!(all_output).unwrap();
    let mut field_enum_items = std::mem::take(&mut *FIELD_ENUM_ACCESSORS.lock().unwrap());
    let mut field_enum_candidates = render_record_list_element_accessors(&field_enum_items, None);
    writeln!(all_output, "// field enum accessors").unwrap();
    all_output.push_str(&field_enum_candidates);
    writeln!(all_output).unwrap();
    let render_views = generate_render_view_resizes(crates_dir, &mut seen_names);
    writeln!(all_output, "// render view resizes").unwrap();
    all_output.push_str(&render_views.output);
    writeln!(all_output).unwrap();

    // Built-in renderers and presets cross as borrowed handles: one producer per static, and every
    // wrapper that consumes one resolves it against its own family first.
    let builtin_renderers = collect_builtin_renderer_statics(crates_dir);
    let renderer_handles = renderer_handles::generate_renderer_handles(&builtin_renderers);
    for name in &renderer_handles.surface {
        assert!(
            seen_names.insert(name.clone()),
            "{name} collides with an existing FFI symbol"
        );
    }
    // A built-in's producer is its root-lane value's C counterpart.
    for builtin in &builtin_renderers {
        census_decisions.generated.insert(
            format!("{}|{}", builtin.crate_dir, builtin.name),
            BTreeSet::from([builtin.producer()]),
        );
    }
    writeln!(all_output, "// built-in renderer handles").unwrap();
    all_output.push_str(&renderer_handles.output);
    writeln!(all_output).unwrap();
    let (guarded_materials, guarded_material_registrars) =
        renderer_handles::guard_builtin_material_registrars(&all_output);
    all_output = guarded_materials;
    let (guarded_lookups, guarded_material_lookups) =
        renderer_handles::guard_builtin_material_lookups(&all_output);
    all_output = guarded_lookups;

    // Rust effect runners and resolvers borrow backend-local contexts and do not have a C ABI.
    // Under the SDL GL feature, lend each built-in function through its own typed borrowed handle
    // and make the kind-taking registrar accept only handles from that complete inventory.
    let gl_effect_handles = is_cargo_feature_enabled("CARGO_FEATURE_HOST_SDL").then(|| {
        let sources: Vec<String> =
            collect_rust_source_files(&crates_dir.join("flight-effects-gl").join("src"))
                .iter()
                .map(|path| root_census::read_source_text(path).unwrap())
                .collect();
        let effects = effect_runner_handles::collect_builtin_gl_effects(&sources);
        let handles = effect_runner_handles::generate_gl_effect_runner_handles(&effects);
        for name in &handles.producers {
            assert!(
                seen_names.insert(name.clone()),
                "{name} collides with an existing FFI symbol"
            );
        }
        writeln!(all_output, "// built-in GL effect runner handles").unwrap();
        all_output.push_str(&handles.output);
        writeln!(all_output).unwrap();
        all_output = effect_runner_handles::guard_gl_effect_registrar(&all_output);
        all_output = effect_runner_handles::type_owned_gl_effect_runner(&all_output);
        return (effects, handles);
    });

    // Every wrapper outside the bracket that takes a bracket's state claims it per call and is
    // refused while that state's pass is open.
    let mut bracket_state_wrappers = Vec::new();
    for bracket in render_pass_bracket::BORROW_ERASED_BRACKETS {
        let (guarded, names) =
            render_pass_bracket::guard_bracket_state_wrappers(&all_output, bracket);
        all_output = guarded;
        for teardown in bracket.teardowns {
            assert!(
                names.iter().any(|name| name == teardown),
                "bracket teardown {teardown} must name a generated state wrapper with no return value"
            );
        }
        bracket_state_wrappers.extend(names);
    }
    // A canonical carrier that derives `Default` and has no generated `create_*` gets a default
    // constructor returning its one shared handle, so C can make one to fill field by field.
    let default_types = collect_derive_types(crates_dir, &["Default"]);
    writeln!(all_output, "// canonical carrier constructors").unwrap();
    for carrier in CANONICAL_REF_CARRIERS {
        let snake = to_snake_case(carrier);
        let name = format!("flight_create_{snake}");
        // The SDK names its own constructor from the type's word form (`create_camera_2d`), which
        // can differ from the generated snake (`camera2_d`); either means one already exists.
        let sdk_name = format!("flight_create_{}", type_name_snake_case(carrier));
        if !default_types.contains(*carrier)
            || seen_names.contains(&sdk_name)
            || !seen_names.insert(name.clone())
        {
            continue;
        }
        let qualified = qualify_type(carrier);
        let (contract, value) = match *carrier {
            "MidiAccess" => (
                "Creates an unbound MidiAccess carrier. Provider-dependent operations report operation-failed. Live MIDI access still comes only from an accepted host request outcome.".to_string(),
                "Default::default()",
            ),
            "MidiInputPort" => (
                "Creates an unbound MidiInputPort metadata carrier with empty strings and absent optional fields. Use it for metadata and signal payloads; provider-dependent operations report operation-failed. Live MIDI I/O handles still come only from provider outcomes.".to_string(),
                "{ let mut value: flight_sdk::MidiInputPort = Default::default(); value.type_ = flight_sdk::MidiPortType::Input; value }",
            ),
            "MidiOutputPort" => (
                "Creates an unbound MidiOutputPort metadata carrier with empty strings and absent optional fields. Use it for metadata and signal payloads; provider-dependent operations report operation-failed. Live MIDI I/O handles still come only from provider outcomes.".to_string(),
                "{ let mut value: flight_sdk::MidiOutputPort = Default::default(); value.type_ = flight_sdk::MidiPortType::Output; value }",
            ),
            _ => (
                format!("Creates a {carrier} with every field at its default (every optional field absent) and returns its one shared handle."),
                "Default::default()",
            ),
        };
        writeln!(
            all_output,
            "#[doc = \"flight-ffi contract|{contract}\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_{snake}_ref|flight_sdk::Ref<{qualified}>\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}() -> *mut std::ffi::c_void {{\n    let value: {qualified} = {value};\n    return Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(value)))) as *mut std::ffi::c_void;\n}}"
        )
        .unwrap();
        // The constructor's handle is released by the carrier's one `_ref` free.
        boxed_types.insert(format!("flight_sdk::Ref<{qualified}>"));
        canonical_constructors.push(name);
    }
    let (aliased, alias_guarded) =
        out_alias::guard_out_parameter_aliases(&all_output, CLONE_TYPES.get().unwrap());
    all_output = aliased;
    writeln!(all_output, "// registry tokens").unwrap();
    all_output.push_str(&registry_tokens::generate_registry_token_support());
    let brackets = generate_borrow_erased_brackets(crates_dir, &mut seen_names);
    writeln!(all_output, "// borrow-erased brackets").unwrap();
    all_output.push_str(&brackets.output);
    writeln!(all_output).unwrap();

    // A constant reads as `flight_get_<name>`, or `flight_get_<name>_constant` where a wrapper
    // already owns that symbol (NODE3D_KIND beside a node's kind accessor, say).
    writeln!(all_output, "// constant values").unwrap();
    let mut constant_boxed_types = BTreeSet::new();
    // Their bodies are emitted once every owned carrier is known, below.
    let mut deferred_constants = Vec::new();
    for (dir_name, constant) in pending_constants {
        // A shared closure crosses only as a caller-owned copy of a carrier C can already release;
        // a borrowed pointer to one would be a value C can neither call nor pass anywhere.
        if let ConstantShape::List(ListElement::Callable(ty)) = &constant.shape
            && !boxed_types.contains(ty)
        {
            continue;
        }
        // A function value crosses only as an alias some generated function holds or takes; the
        // value then also supplies the alias's free.
        if let ConstantShape::FunctionValue(alias) = &constant.shape {
            let qualified = qualify_type(&alias.name);
            if !boxed_types.contains(&qualified)
                && !all_output.contains(&format!(": *const {qualified})"))
                && !all_output.contains(&format!(": *const {qualified},"))
            {
                continue;
            }
            constant_boxed_types.insert(qualified);
        }
        // A function is invoked only on records C can own, so every call stays reachable.
        if let ConstantShape::List(ListElement::Call(params)) = &constant.shape
            && params.iter().any(|param| !boxed_types.contains(&param.ty))
        {
            continue;
        }
        // A built-in renderer static already crosses as its family's borrowed handle.
        if census_decisions
            .generated
            .contains_key(&format!("{dir_name}|{}", constant.name))
        {
            continue;
        }
        let base = format!("flight_get_{}", constant.name.to_lowercase());
        let ffi_name = if get_constant_value_symbols(&constant, &base)
            .iter()
            .any(|symbol| seen_names.contains(symbol))
        {
            format!("{base}_constant")
        } else {
            base
        };
        let symbols = get_constant_value_symbols(&constant, &ffi_name);
        for symbol in &symbols {
            assert!(
                seen_names.insert(symbol.clone()),
                "constant {} projects to {symbol}, which collides with an existing FFI symbol",
                constant.name
            );
        }
        constant_boxed_types.extend(get_constant_value_boxed_types(&constant));
        stats_constant_values += 1;
        census_decisions.generated.insert(
            format!("{dir_name}|{}", constant.name),
            symbols.into_iter().collect(),
        );
        deferred_constants.push((constant, ffi_name));
    }
    writeln!(all_output).unwrap();

    // Type values: a TypeScript-public `#[repr(u32)]` or `#[repr(u8)]` unit enum, which TypeScript
    // exports as a value namespace, reads as one accessor per variant returning its discriminant.
    writeln!(all_output, "// type value variants").unwrap();
    let scanned = get_scan_crates();
    let mut ts_public_by_crate: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let enum_tables = [
        (KNOWN_ENUMS.get().unwrap(), "u32"),
        (FIELD_ENUMS.get().unwrap(), "u8"),
    ];
    for (enums, repr) in enum_tables {
        for (name, known) in enums {
            if !scanned.contains(&known.owner.as_str()) {
                continue;
            }
            let public = ts_public_by_crate
                .entry(known.owner.clone())
                .or_insert_with(|| {
                    collect_ts_exports(&crates_dir.join(&known.owner).join("src")).public
                });
            if !public.contains(&public_perimeter::get_export_key(name)) {
                continue;
            }
            let key = format!("{}|{name}", known.owner);
            if census_decisions.generated.contains_key(&key) {
                continue;
            }
            let symbols: Vec<(String, &String)> = known
                .variants
                .iter()
                .map(|variant| {
                    let symbol = format!(
                        "flight_get_{}_{}",
                        to_snake_case(name),
                        to_snake_case(variant)
                    );
                    return (symbol, variant);
                })
                .collect();
            if symbols.is_empty()
                || symbols
                    .iter()
                    .any(|(symbol, _)| seen_names.contains(symbol))
            {
                writeln!(
                    stats_type_value_reports,
                    "  type value {name}: a variant accessor collides"
                )
                .unwrap();
                continue;
            }
            let qualified = qualify_type(name);
            for (symbol, variant) in &symbols {
                seen_names.insert(symbol.clone());
                writeln!(
                    all_output,
                    "#[doc = \"flight-ffi contract|Returns the {name}.{variant} discriminant.\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {symbol}() -> {repr} {{\n    return {qualified}::{variant} as {repr};\n}}"
                )
                .unwrap();
            }
            stats_type_values += 1;
            census_decisions
                .generated
                .insert(key, symbols.into_iter().map(|(symbol, _)| symbol).collect());
        }
    }
    writeln!(all_output).unwrap();

    all_output = apply_required_capability_picks(&all_output);
    all_output = apply_skeleton3d_joint_cloner(&all_output);
    // Each enabled host feature scans its crate exactly and lowers it into a guarded section that
    // is appended last, so the header can wrap it whole. A disabled feature contributes nothing.
    let host_sections = generate_host_sections(crates_dir);
    // A host feature's lent carriers are handles, never pointers: every SDK wrapper that takes one
    // resolves it against the live host before use.
    let mut lent_carrier_consumers = Vec::new();
    if !host_sections.is_empty() {
        let features: Vec<_> = host_sections.iter().map(|(feature, _)| *feature).collect();
        let (guarded, names) = host_seam::guard_lent_carrier_consumers(&all_output, &features);
        all_output = guarded;
        lent_carrier_consumers.extend(names);
    }
    // A host whose objects cross as its own tokens rewrites their consumers itself.
    for guard in host_sections
        .iter()
        .filter_map(|(feature, _)| feature.guard_consumers)
    {
        let (guarded, names) = guard(&all_output);
        all_output = guarded;
        lent_carrier_consumers.extend(names);
    }
    // These registries clone one Arc entry handle each. Keep those inputs typed in generated Rust
    // so the reachability solve connects their dedicated producers, registrars and destructors; the
    // C header still projects each generic pointer as void *.
    all_output = bitmapfont_format_handles::type_entry_arc_handles(&all_output);
    all_output = spritesheet_format_handles::type_entry_arc_handles(&all_output);
    all_output = textureatlas_format_handles::type_entry_arc_handles(&all_output);
    // The deferred accessors already in the output went through the host rewrites above; their
    // recorded text follows, so reachability filtering below withholds exactly what was emitted.
    if !host_sections.is_empty() {
        let features: Vec<_> = host_sections.iter().map(|(feature, _)| *feature).collect();
        let guards: Vec<_> = host_sections
            .iter()
            .filter_map(|(feature, _)| feature.guard_consumers)
            .collect();
        let rewrite = |code: &str| -> String {
            let (mut out, _) =
                host_seam::guard_lent_carrier_consumers(&format!("\n{code}\n"), &features);
            for guard in &guards {
                out = guard(&out).0;
            }
            return out
                .strip_prefix('\n')
                .and_then(|out| out.strip_suffix('\n'))
                .expect("a host rewrite keeps the accessor's surrounding lines")
                .to_string();
        };
        for (_, code) in record_list_items
            .iter_mut()
            .chain(field_enum_items.iter_mut())
        {
            *code = rewrite(code);
        }
        record_list_candidates = render_record_list_element_accessors(&record_list_items, None);
        field_enum_candidates = render_record_list_element_accessors(&field_enum_items, None);
    }

    let missing_producers: Vec<_> = actual_consumed_types
        .difference(&actual_produced_types)
        .cloned()
        .collect();
    assert!(
        missing_producers.is_empty(),
        "generated wrappers consume owned handles without a generated producer: {missing_producers:?}"
    );

    for (names, category) in [
        (BEHAVIOR_POLICY_SKIP_FNS, "extension_policy_skip"),
        (GUARD_POLICY_SKIP_FNS, "safety_policy_skip"),
    ] {
        let unique: BTreeSet<_> = names.iter().copied().collect();
        assert_eq!(unique.len(), names.len(), "duplicate {category} entry");
        for name in names {
            assert_eq!(
                stats_public_skips.get(*name).map(String::as_str),
                Some(format!("{category}({name})").as_str()),
                "{name} must remain an exact public {category} decision"
            );
        }
    }
    let mut wgpu_policy_names = BTreeSet::new();
    for (name, category, reason) in get_backend_policy_skip_fns() {
        assert!(
            wgpu_policy_names.insert(*name),
            "duplicate backend policy entry"
        );
        assert!(
            !reason.trim().is_empty(),
            "{name} needs a WGPU policy reason"
        );
        assert_eq!(
            stats_public_skips.get(*name).map(String::as_str),
            Some(format!("{category}({name}: {reason})").as_str()),
            "{name} must remain an exact public {category} decision"
        );
    }
    for bracket in render_pass_bracket::BORROW_ERASED_BRACKETS {
        for (function, ffi_name) in [
            (bracket.begin, bracket.ffi_begin),
            (bracket.end, bracket.ffi_end),
        ] {
            census_decisions.generated.insert(
                format!("{}|{function}", bracket.crate_dir),
                BTreeSet::from([ffi_name.to_string()]),
            );
        }
        for consumer in bracket.consumers {
            census_decisions.generated.insert(
                format!("{}|{}", consumer.crate_dir, consumer.function),
                BTreeSet::from([consumer.ffi_name.to_string()]),
            );
        }
    }
    for (key, ffi_name) in declared.generated.iter().chain(&render_views.generated) {
        census_decisions
            .generated
            .entry(key.clone())
            .or_default()
            .insert(ffi_name.clone());
    }
    let stats_skipped_total: usize = stats_skipped.values().sum();
    let stats_monomorphized_extras = stats_generated_wrappers
        .checked_sub(stats_generated_sources)
        .expect("every generated source must emit at least one wrapper");
    assert_eq!(
        stats_total_fns,
        stats_generated_sources + stats_skipped_total,
        "every scanned source function must have exactly one generated-or-skipped decision"
    );
    assert_eq!(
        stats_generated_wrappers,
        stats_generated_sources + stats_monomorphized_extras,
        "wrapper totals must separate generated sources from monomorphized extras"
    );
    let mut stats_file = String::new();
    writeln!(stats_file, "FFI source decisions: {stats_total_fns} total, {stats_generated_sources} generated, {stats_skipped_total} skipped").unwrap();
    writeln!(stats_file, "FFI emitted wrappers: {stats_generated_wrappers} total, {stats_generated_sources} generated sources, {stats_monomorphized_extras} monomorphized extras").unwrap();
    writeln!(
        stats_file,
        "FFI public census: {stats_public_fns} TypeScript-public, {stats_non_public_fns} non-public"
    )
    .unwrap();
    writeln!(
        stats_file,
        "FFI constant values: {stats_constant_values} projected"
    )
    .unwrap();
    writeln!(
        stats_file,
        "FFI type values: {stats_type_values} enum namespaces projected"
    )
    .unwrap();
    stats_file.push_str(&stats_type_value_reports);
    writeln!(
        stats_file,
        "FFI public skip decisions: {} total",
        stats_public_skips.len()
    )
    .unwrap();
    writeln!(
        stats_file,
        "FFI declared instantiations: {} table wrappers, {} derived wrappers, {} carriers",
        DECLARED_INSTANTIATIONS.len(),
        declared.generated.len() - DECLARED_INSTANTIATIONS.len(),
        DECLARED_CARRIERS.len()
    )
    .unwrap();
    for line in &declared.report {
        writeln!(stats_file, "  declared: {line}").unwrap();
    }
    for line in &upcasts.report {
        writeln!(stats_file, "FFI dyn upcasts: {line}").unwrap();
    }
    for line in &render_views.report {
        writeln!(stats_file, "FFI render view resize: {line}").unwrap();
    }
    for line in &field_views.report {
        writeln!(stats_file, "FFI dyn field view: {line}").unwrap();
    }

    writeln!(
        stats_file,
        "FFI borrow-erased brackets: {} brackets, {} consumers",
        render_pass_bracket::BORROW_ERASED_BRACKETS.len(),
        render_pass_bracket::BORROW_ERASED_BRACKETS
            .iter()
            .map(|bracket| bracket.consumers.len())
            .sum::<usize>()
    )
    .unwrap();
    for name in &bracket_state_wrappers {
        writeln!(stats_file, "  bracket state claim: {name}").unwrap();
    }
    writeln!(
        stats_file,
        "FFI claim-guarded carriers: {}",
        claim_guard::CLAIM_GUARDED_CARRIERS.join(", ")
    )
    .unwrap();
    for name in &canonical_constructors {
        writeln!(stats_file, "  canonical constructor: {name}").unwrap();
    }
    writeln!(
        stats_file,
        "FFI state seam constructors: {}",
        state_seam_constructors.len()
    )
    .unwrap();
    for name in &state_seam_constructors {
        writeln!(stats_file, "  state seam: {name}").unwrap();
    }
    writeln!(
        stats_file,
        "FFI out-parameter alias guards: {} wrappers",
        alias_guarded.len()
    )
    .unwrap();
    for name in &alias_guarded {
        writeln!(stats_file, "  alias guard: {name}").unwrap();
    }
    for line in &brackets.report {
        writeln!(stats_file, "  bracket: {line}").unwrap();
    }
    for (feature, section) in &host_sections {
        writeln!(
            stats_file,
            "FFI host feature {}: {} crate functions lowered from {}",
            feature.feature,
            feature.lowerings.len(),
            feature.crate_dir
        )
        .unwrap();
        for line in &section.report {
            writeln!(stats_file, "  host: {line}").unwrap();
        }
    }
    for name in &lent_carrier_consumers {
        writeln!(stats_file, "  host lent carrier consumer: {name}").unwrap();
    }
    writeln!(
        stats_file,
        "FFI built-in renderer handles: {} statics, {} producers",
        builtin_renderers.len(),
        builtin_renderers.len()
    )
    .unwrap();
    for line in &renderer_handles.report {
        writeln!(stats_file, "  renderer handle: {line}").unwrap();
    }
    for name in &guarded_material_registrars {
        writeln!(stats_file, "  renderer handle consumer: {name}").unwrap();
    }
    for name in &guarded_material_lookups {
        writeln!(stats_file, "  renderer kind lookup: {name}").unwrap();
    }
    if let Some((effects, handles)) = &gl_effect_handles {
        writeln!(
            stats_file,
            "FFI built-in GL effect handles: {} runners, {} resolvers, {} producers",
            effects.len(),
            effects
                .iter()
                .filter_map(|effect| effect.resolver.as_ref())
                .collect::<BTreeSet<_>>()
                .len(),
            handles.producers.len()
        )
        .unwrap();
        for line in &handles.report {
            writeln!(stats_file, "  GL effect handle: {line}").unwrap();
        }
    }
    let mut sorted_skips: Vec<_> = stats_skipped.iter().collect();
    sorted_skips.sort_by(|a, b| b.1.cmp(a.1));
    for (reason, count) in &sorted_skips {
        writeln!(stats_file, "  skip: {count:>4} {reason}").unwrap();
    }
    for (name, decision) in stats_sdk_contract_decisions {
        writeln!(stats_file, "  SDK contract decision: {name} {decision}").unwrap();
    }
    for (name, reason) in &stats_public_skips {
        writeln!(stats_file, "  public skip: {name}: {reason}").unwrap();
    }
    for (name, blockers) in OWNERSHIP_BLOCKERS.lock().unwrap().iter() {
        if stats_public_skips.contains_key(name) {
            writeln!(
                stats_file,
                "  ownership blocker: {name}: needs a producer of {blockers}"
            )
            .unwrap();
        }
    }
    fs::write(out_dir.join("ffi_stats.txt"), &stats_file).unwrap();

    validate_required_vec_ref_handle_specs(&vec_ref_handle_specs);
    all_output.push_str(&generate_vec_ref_handle_support(&vec_ref_handle_specs));
    all_output.push_str(&generate_audio_channel_ref_accessor_support(
        &vec_ref_handle_specs,
    ));
    all_output.push_str(&generate_tray_icon_ref_accessor_support(
        &vec_ref_handle_specs,
    ));
    all_output.push_str(generate_tray_animation_state_support());
    all_output.push_str(generate_video_resource_ref_support());
    all_output.push_str(generate_video_channel_outcome_support());
    all_output.push_str(generate_global_shortcut_carrier_support());
    assert!(
        seen_names.insert("flight_create_null_unknown".to_string()),
        "flight_create_null_unknown collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::Unknown".to_string());
    all_output.push_str(generate_audio_resource_failure_carrier_support());
    assert!(
        seen_names.insert("flight_create_named_external_audio_resource_reference".to_string()),
        "flight_create_named_external_audio_resource_reference collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::AudioResourceReference".to_string());
    all_output.push_str(generate_audio_resource_reference_carrier_support());
    assert!(
        seen_names.insert("flight_share_light_probe".to_string()),
        "flight_share_light_probe collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::Ref<flight_sdk::LightProbe>".to_string());
    all_output.push_str(generate_lighting_carrier_support());
    assert!(
        seen_names.insert("flight_create_invalid_cell_size_spatial_indexing_notice".to_string()),
        "flight_create_invalid_cell_size_spatial_indexing_notice collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::SpatialIndexingNotice".to_string());
    all_output.push_str(generate_spatial_carrier_support());
    assert!(
        seen_names.insert("flight_create_empty_flight_document_scene".to_string()),
        "flight_create_empty_flight_document_scene collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::FlightDocumentScene".to_string());
    all_output.push_str(generate_token_scene_carrier_support());
    assert!(
        seen_names.insert("flight_get_create_global_shortcut_outcome_shortcut".to_string()),
        "flight_get_create_global_shortcut_outcome_shortcut collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::Ref<flight_sdk::GlobalShortcut>".to_string());
    all_output.push_str(generate_midi_carrier_support());
    for name in [
        "flight_get_midi_access_input_ports_result_get",
        "flight_get_midi_access_output_ports_result_get",
        "flight_create_midi_port_from_input",
        "flight_create_midi_port_from_output",
    ] {
        assert!(
            seen_names.insert(name.to_string()),
            "{name} collides with an existing FFI symbol"
        );
    }
    boxed_types.insert("flight_sdk::Ref<flight_sdk::MidiAccess>".to_string());
    boxed_types.insert("flight_sdk::MidiPort".to_string());
    all_output.push_str(generate_array_buffer_view_support());
    all_output.push_str(generate_font_formats_carrier_support());
    assert!(
        seen_names.insert("flight_clone_bm_font_text_format_entry".to_string()),
        "flight_clone_bm_font_text_format_entry collides with an existing FFI symbol"
    );
    boxed_types.insert("std::sync::Arc<flight_sdk::BitmapFontFormatEntry>".to_string());
    all_output.push_str(generate_bitmapfont_formats_carrier_support());
    assert!(
        seen_names.insert("flight_clone_bold_markup_tag_handler".to_string()),
        "flight_clone_bold_markup_tag_handler collides with an existing FFI symbol"
    );
    assert!(
        seen_names.insert("flight_create_bold_markup_class_styles".to_string()),
        "flight_create_bold_markup_class_styles collides with an existing FFI symbol"
    );
    boxed_types
        .insert("flight_sdk::text_markup::contract::MarkupTagHandler".to_string());
    boxed_types.insert(
        "flight_sdk::Ref<flight_sdk::Record<flight_sdk::TextFormat>>".to_string(),
    );
    all_output.push_str(generate_text_markup_carrier_support());
    all_output = guard_text_markup_class_styles_registrar(&all_output);
    assert!(
        seen_names.insert("flight_clone_aseprite_texture_atlas_format_entry".to_string()),
        "flight_clone_aseprite_texture_atlas_format_entry collides with an existing FFI symbol"
    );
    all_output.push_str(generate_textureatlas_formats_carrier_support());
    assert!(
        seen_names.insert("flight_clone_texture_packer_spritesheet_format_entry".to_string()),
        "flight_clone_texture_packer_spritesheet_format_entry collides with an existing FFI symbol"
    );
    all_output.push_str(generate_spritesheet_formats_carrier_support());
    all_output.push_str(generate_scene2d_formats_carrier_support());
    all_output.push_str(generate_scene_document_carrier_support());
    all_output.push_str(generate_movieclip_carrier_support());
    all_output.push_str(generate_path_morph_carrier_support());
    all_output.push_str(generate_flow_state_carrier_support());
    all_output.push_str(generate_particle_object_support());
    assert!(
        seen_names.insert("flight_create_particle_object".to_string()),
        "flight_create_particle_object collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::ParticleObject".to_string());
    all_output.push_str(generate_shape_bounds_command_support());
    assert!(
        seen_names.insert("flight_create_shape_bounds_command".to_string()),
        "flight_create_shape_bounds_command collides with an existing FFI symbol"
    );
    boxed_types.insert("flight_sdk::ShapeBoundsCommand".to_string());
    all_output.push_str(generate_log_data_record_support());
    for name in [
        "flight_create_log_data_from_record",
        "flight_insert_log_data_record_value",
    ] {
        assert!(
            seen_names.insert(name.to_string()),
            "{name} collides with an existing FFI symbol"
        );
    }
    boxed_types.insert("flight_sdk::LogData".to_string());
    all_output.push_str(generate_particle_force_support());
    for name in [
        "flight_create_particle_force_from_drag_force",
        "flight_create_particle_force_from_turbulence_force",
        "flight_create_particle_force_from_wind_force",
    ] {
        assert!(
            seen_names.insert(name.to_string()),
            "{name} collides with an existing FFI symbol"
        );
    }
    boxed_types.insert("flight_sdk::ParticleForce".to_string());
    all_output.push_str(generate_particle_collider_support());
    for name in [
        "flight_create_particle_collider_from_circle_collider",
        "flight_create_particle_collider_from_plane_collider",
        "flight_create_particle_collider_from_rectangle_collider",
        "flight_create_particle_collider_from_sphere_collider",
    ] {
        assert!(
            seen_names.insert(name.to_string()),
            "{name} collides with an existing FFI symbol"
        );
    }
    boxed_types.insert("flight_sdk::ParticleCollider".to_string());
    all_output.push_str(generate_layout_tree_support());
    for name in [
        "flight_add_layout_tree_node",
        "flight_create_layout_node",
        "flight_create_layout_tree",
    ] {
        assert!(
            seen_names.insert(name.to_string()),
            "{name} collides with an existing FFI symbol"
        );
    }
    boxed_types.insert("flight_sdk::LayoutNode".to_string());
    boxed_types.insert("flight_sdk::LayoutTree".to_string());
    assert!(
        seen_names.insert("flight_create_empty_flow_state_ref".to_string()),
        "flight_create_empty_flow_state_ref collides with an existing FFI symbol"
    );
    all_output.push_str(generate_morph_shape_endpoint_support());
    all_output.push_str(generate_animation_clip_carrier_support());
    all_output.push_str(generate_animation_player_ref_support());
    all_output.push_str(generate_asset_byte_loader_support());
    all_output.push_str(generate_animation_blend_tree_ref_support());
    all_output.push_str(generate_animation_state_machine_carrier_support());
    all_output.push_str(generate_animation_track_carrier_support());
    all_output.push_str(generate_collada_carrier_support());
    all_output.push_str(generate_gltf_draco_registry_support());
    all_output.push_str(generate_gltf_handler_ref_support());
    all_output.push_str(generate_scene3d_parser_handler_ref_support());
    all_output.push_str(generate_scene3d_mutable_record_support());
    all_output.push_str(generate_mesh_family_carrier_support());
    all_output.push_str(generate_scene_coverage_catalog_support());
    all_output.push_str(generate_md5_joint_support());
    all_output.push_str(&generate_pbr_extension_ref_support());
    all_output.push_str(generate_obj_material_library_accessor_support());
    all_output.push_str(generate_awd2_parse_options_support());
    all_output.push_str(generate_awd2_properties_read_accessor_support());
    all_output.push_str(generate_three_ds_chunk_dispatch_support());
    all_output.push_str(generate_swf_parse_options_support());
    all_output.push_str(generate_swf_reader_support());
    all_output.push_str(generate_swf_glyph_outline_source_map_support());
    all_output.push_str(generate_swf_jpeg_alpha_payload_support());
    all_output.push_str(generate_skeleton2d_carrier_support());
    all_output.push_str(generate_skeleton3d_joint_list_support());
    all_output.push_str(generate_skeleton2d_animation_registry_support());
    all_output.push_str(generate_skeleton2d_constraint_carrier_support());
    all_output.push_str(generate_skeleton2d_point_attachment_carrier_support());
    validate_required_vec_handle_specs(&vec_handle_specs);
    all_output.push_str(&generate_vec_handle_support(&vec_handle_specs));
    assert!(
        !vec_handle_specs.is_empty(),
        "the text list family shares FfiVecHandle<T>, which no other family emitted"
    );
    for symbol in TEXT_VEC_HANDLE_SYMBOLS {
        assert!(
            seen_names.insert(symbol.to_string()),
            "{symbol} collides with an existing FFI symbol"
        );
    }
    all_output.push_str(&generate_text_vec_handle_support());
    all_output.push_str(generate_requirement_list_support());
    all_output.push_str(generate_empty_requirement_catalog_support());
    all_output.push_str(generate_requirement_catalog_entry_support());
    all_output.push_str(generate_requirement_catalog_entry_list_support());
    all_output.push_str(&generate_import_diagnostic_list_support());
    all_output.push_str(generate_import_diagnostic_append_support());
    all_output.push_str(generate_capture_baseline_provenance_support());
    all_output.push_str(generate_scene_coverage_registration_support());
    all_output.push_str(generate_render_target_clear_support());
    all_output.push_str(generate_texture_container_support());
    all_output.push_str(generate_bitmap_texture_source_support());
    all_output.push_str(generate_accessibility_node_support());
    all_output.push_str(generate_audio_device_handle_support());
    all_output.push_str(&generate_typed_array_ref_support());
    all_output.push_str(&generate_registered_handle_support());
    all_output.push_str(generate_disposer_support());
    all_output.push_str(generate_signal_connection_support());
    assert!(
        seen_names.insert("flight_create_text_measure_function".to_string()),
        "flight_create_text_measure_function collides with an existing FFI symbol"
    );
    all_output.push_str(generate_text_measure_function_support());
    let signal_lowering_enum_variants = collect_signal_lowering_enum_variants();
    let signal_lowering_context = SignalLoweringContext {
        ref_owned_owners: REF_OWNED_SIGNAL_OWNERS.get().unwrap(),
        enum_variants: &signal_lowering_enum_variants,
    };
    let signal_lowering = generate_signal_lowering(
        &signal_inventory,
        &signal_lowering_context,
    );
    for (function, wrappers) in &signal_lowering.generic_compositions {
        census_decisions
            .generated
            .entry(format!("flight-signals|{function}"))
            .or_default()
            .extend(wrappers.iter().cloned());
    }
    all_output.push_str(&signal_lowering.code);
    boxed_types.extend(REGISTERED_HANDLE_REFS.iter().map(|ty| ty.to_string()));
    all_output.push_str(generate_storage_set_items_result_support());
    // A plain struct a wrapper reads or fills through a raw pointer is one C must be able to make:
    // TypeScript passes it as a literal, so every such type that derives `Default` and has no
    // constructor gets `flight_create_<type>` returning an owned default, released by its boxed
    // free. Canonical carriers keep their shared-handle constructor above, entities are built only
    // by their own `create*`, and package-private `*Runtime` state and the substate a `*Runtime`
    // embeds are never built by a caller.
    let mut pointer_types = BTreeSet::new();
    for line in all_output.lines() {
        let Some(signature) = line.strip_prefix("pub unsafe extern \"C\" fn ") else {
            continue;
        };
        for marker in ["*const flight_sdk::", "*mut flight_sdk::"] {
            for (index, _) in signature.match_indices(marker) {
                let name: String = signature[index + marker.len()..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                let rest = &signature[index + marker.len() + name.len()..];
                if !name.is_empty() && !rest.starts_with('<') && !rest.starts_with("::") {
                    pointer_types.insert(name);
                }
            }
        }
    }
    // A TypeScript union of concrete values is a Rust enum whose variants each wrap one value: a
    // TypeScript caller passes the concrete value where the union is expected, so every such enum
    // a wrapper takes by pointer gets one `flight_create_<enum>_from_<variant>` per lowerable
    // variant, returning an owned enum released by the enum's boxed free. A struct or enum payload
    // is cloned from a borrowed pointer, so the caller keeps and still frees its own value.
    writeln!(all_output, "// enum variant constructors").unwrap();
    let variant_constructors = generate_enum_variant_constructors(
        crates_dir,
        &pointer_types,
        &mut seen_names,
        &mut boxed_types,
    );
    all_output.push_str(&variant_constructors.output);
    for ty in VARIANT_PRODUCED_TYPES {
        assert!(
            variant_constructors
                .report
                .iter()
                .any(|line| line.starts_with(&format!(
                    "variant constructor: flight_create_{}_from_",
                    boxed_free_suffix(ty)
                ))),
            "{ty} seeds the producer fixed point but no variant constructor produces it"
        );
    }
    writeln!(
        stats_file,
        "FFI enum variant constructors: {}",
        variant_constructors
            .report
            .iter()
            .filter(|line| line.starts_with("variant constructor: "))
            .count()
    )
    .unwrap();
    for line in &variant_constructors.report {
        writeln!(stats_file, "  {line}").unwrap();
    }
    for line in variant_constructors.output.lines() {
        let Some(signature) = line.strip_prefix("pub unsafe extern \"C\" fn ") else {
            continue;
        };
        if let Some(index) = signature.find("value: *const flight_sdk::") {
            let name: String = signature[index + "value: *const flight_sdk::".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            pointer_types.insert(name);
        }
    }
    let mut constructed_types = BTreeSet::new();
    for line in all_output.lines() {
        let Some(signature) = line.strip_prefix("pub unsafe extern \"C\" fn flight_create_") else {
            continue;
        };
        if let Some((params, returned)) = signature.rsplit_once(") -> *mut flight_sdk::") {
            let name = returned.trim_end_matches(" {").trim();
            // A create that consumes the type itself (`create_x_world_shape(local: &X)`) is not
            // a way to make one.
            if !mentions_sdk_type(params, name)
                && name.chars().all(|c| c.is_alphanumeric() || c == '_')
            {
                constructed_types.insert(name.to_string());
            }
        }
    }
    writeln!(all_output, "// default struct constructors").unwrap();
    let entity_types = collect_entity_types(crates_dir);
    let runtime_field_types = collect_runtime_field_types(crates_dir);
    let mut default_constructors = Vec::new();
    for ty in &pointer_types {
        if !default_types.contains(ty.as_str())
            || CANONICAL_REF_CARRIERS.contains(&ty.as_str())
            || entity_types.contains(ty.as_str())
            || constructed_types.contains(ty.as_str())
            || ty.ends_with("Runtime")
            || (runtime_field_types.contains(ty.as_str())
                && !CALLER_DATA_RUNTIME_FIELD_TYPES.contains(&ty.as_str()))
            || is_host_supplied_type(ty)
        {
            continue;
        }
        let name = format!("flight_create_{}", type_name_snake_case(ty));
        if all_output.contains(&format!(" fn {name}(")) || !seen_names.insert(name.clone()) {
            continue;
        }
        let qualified = qualify_type(ty);
        let free = format!("flight_free_{}", boxed_free_suffix(&qualified));
        writeln!(
            all_output,
            "#[doc = \"flight-ffi contract|Creates a {ty} with every field at its default (every optional field absent), the value a TypeScript caller writes as an empty literal; fill it field by field.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}() -> *mut {qualified} {{\n    let value: {qualified} = Default::default();\n    return Box::into_raw(Box::new(value));\n}}"
        )
        .unwrap();
        boxed_types.insert(qualified);
        default_constructors.push(name);
    }
    writeln!(
        stats_file,
        "FFI default struct constructors: {}",
        default_constructors.len()
    )
    .unwrap();
    for name in &default_constructors {
        writeln!(stats_file, "  default constructor: {name}").unwrap();
    }

    // Options structs without a derived default, plus explicitly approved caller-supplied plain
    // descriptors. One with a hand-written `impl Default` is created from it. Otherwise one
    // constructor takes every required field in declaration order and starts every `Option` field
    // absent, as the TypeScript literal that names only required fields; the optional fields are
    // then set through their accessors. A required field is admitted only when fully representable:
    // a scalar by value, a `String` as a C string, a shared `Ref<T>` handle C can already own
    // (cloned, so the options share the caller's entity and outlive the caller's handle), or a
    // `Clone` value C can already own (copied). Any other required field leaves the struct
    // unconstructed and reported. A host capability bundle (a struct whose every field is a
    // `Host*Capability`, such as a loader context) is built the same way: each capability is a
    // borrowed host-supplied handle the bundle clones, exactly as a wrapper parameter takes one.
    writeln!(all_output, "// options field constructors").unwrap();
    let plain_struct_fields = collect_plain_struct_fields(crates_dir);
    let manual_default_types = collect_manual_default_types(crates_dir);
    let clone_types = collect_derive_types(crates_dir, &["Clone"]);
    let mut options_constructors = Vec::new();
    let mut options_refusals = Vec::new();
    // Field constructors may borrow a host-lent capability, so they are guarded like every other
    // lent-carrier consumer before they join the output.
    let mut options_output = String::new();
    for ty in &pointer_types {
        let host_capability_bundle = plain_struct_fields
            .get(ty.as_str())
            .and_then(Option::as_ref)
            .is_some_and(|fields| {
                return !fields.is_empty()
                    && fields
                        .iter()
                        .all(|(_, field_ty)| is_host_capability_type(field_ty));
            });
        if !(ty.ends_with("Options")
            || host_capability_bundle
            || REQUIRED_FIELD_STRUCT_CARRIERS.contains(&ty.as_str()))
            || default_types.contains(ty.as_str())
            || CANONICAL_REF_CARRIERS.contains(&ty.as_str())
            || entity_types.contains(ty.as_str())
            || constructed_types.contains(ty.as_str())
            || is_host_supplied_type(ty)
        {
            continue;
        }
        let sdk_constructor = format!("create_{}", type_name_snake_case(ty));
        if scanned_fn_names.contains(&sdk_constructor) {
            options_refusals.push(format!(
                "{ty}: the SDK's own {sdk_constructor} is not lowered"
            ));
            continue;
        }
        if manual_default_types.contains(ty.as_str()) {
            let name = format!("flight_create_{}", type_name_snake_case(ty));
            if all_output.contains(&format!(" fn {name}(")) || !seen_names.insert(name.clone()) {
                continue;
            }
            let qualified = qualify_type(ty);
            let free = format!("flight_free_{}", boxed_free_suffix(&qualified));
            writeln!(
                all_output,
                "#[doc = \"flight-ffi contract|Creates a {ty} at its own default; fill it field by field.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}() -> *mut {qualified} {{\n    let value: {qualified} = Default::default();\n    return Box::into_raw(Box::new(value));\n}}"
            )
            .unwrap();
            boxed_types.insert(qualified);
            options_constructors.push(name);
            continue;
        }
        let Some(Some(fields)) = plain_struct_fields.get(ty.as_str()) else {
            options_refusals.push(format!("{ty}: generic, private or tuple fields"));
            continue;
        };
        let name = format!("flight_create_{}", type_name_snake_case(ty));
        if all_output.contains(&format!(" fn {name}(")) {
            continue;
        }
        let mut params = Vec::new();
        let mut reads = String::new();
        let mut inits = Vec::new();
        let mut refused = None;
        for (field, field_ty) in fields {
            let bare_field_ty = strip_crate_paths(field_ty);
            let ref_inner = bare_field_ty
                .strip_prefix("Ref<")
                .and_then(|rest| rest.strip_suffix('>'))
                .filter(|inner| inner.chars().all(|c| c.is_alphanumeric() || c == '_'));
            if field_ty.starts_with("Option<") {
                inits.push(format!("{field}: None"));
            } else if is_scalar(field_ty) {
                params.push(format!("{field}: {field_ty}"));
                inits.push(format!("{field}"));
            } else if field_ty == "String" {
                params.push(format!("{field}: *const std::ffi::c_char"));
                reads.push_str(&format!("    let Some({field}) = (unsafe {{ ffi_c_str({field}) }}) else {{ return std::ptr::null_mut(); }};\n"));
                inits.push(format!("{field}: {field}.to_string()"));
            } else if let Some((element, boxed)) = field_ty
                .strip_prefix("Vec<")
                .and_then(|rest| rest.strip_suffix('>'))
                .map(|element| (element, false))
                .or_else(|| {
                    field_ty
                        .strip_prefix("Box<[")
                        .and_then(|rest| rest.strip_suffix("]>"))
                        .map(|element| (element, true))
                })
                // A bool list would copy arbitrary C bytes into `bool`, which only 0 and 1 may hold.
                .filter(|(element, _)| is_scalar(element) && *element != "bool")
            {
                // A scalar list is a borrowed pointer and count the constructor copies; NULL with a
                // nonzero count is refused rather than read.
                params.push(format!("{field}_ptr: *const {element}, {field}_len: usize"));
                reads.push_str(&format!("    if {field}_ptr.is_null() && {field}_len != 0 {{ return std::ptr::null_mut(); }}\n    let {field} = unsafe {{ ffi_slice_from_raw_parts({field}_ptr, {field}_len) }}.to_vec();\n"));
                inits.push(if boxed {
                    format!("{field}: {field}.into_boxed_slice()")
                } else {
                    format!("{field}")
                });
            } else if is_host_capability_type(field_ty) {
                let capability = qualify_type(field_ty);
                params.push(format!("{field}: *const {capability}"));
                reads.push_str(&format!("    if {field}.is_null() {{ return std::ptr::null_mut(); }}\n    let {field}: {capability} = unsafe {{ &*{field} }}.clone();\n"));
                inits.push(format!("{field}"));
            } else if let Some(inner) = ref_inner
                && (CANONICAL_REF_CARRIERS.contains(&inner) || is_ref_only_borrow_type(inner))
                && all_output.contains(&format!("|flight_sdk::Ref<{}>\"]", qualify_type(inner)))
            {
                // A value C holds only as its shared handle crosses as an opaque pointer to its
                // Ref, which some generated producer already returns as an owned handle.
                let handle = format!("flight_sdk::Ref<{}>", qualify_type(inner));
                params.push(format!("{field}: *const std::ffi::c_void"));
                reads.push_str(&format!("    if {field}.is_null() {{ return std::ptr::null_mut(); }}\n    let {field}: {handle} = unsafe {{ &*({field} as *const {handle}) }}.clone();\n"));
                inits.push(format!("{field}"));
            } else if let Some(inner) = ref_inner
                && !CANONICAL_REF_CARRIERS.contains(&inner)
                && all_output.contains(&format!(
                    "-> *mut flight_sdk::Ref<{}> {{",
                    qualify_type(inner)
                ))
            {
                let handle = format!("flight_sdk::Ref<{}>", qualify_type(inner));
                params.push(format!("{field}: *const {handle}"));
                reads.push_str(&format!("    if {field}.is_null() {{ return std::ptr::null_mut(); }}\n    let {field}: {handle} = unsafe {{ &*{field} }}.clone();\n"));
                inits.push(format!("{field}"));
            } else if clone_types.contains(field_ty.as_str())
                && !CANONICAL_REF_CARRIERS.contains(&field_ty.as_str())
                && field_ty.chars().all(|c| c.is_alphanumeric() || c == '_')
                && all_output.contains(&format!("-> *mut {} {{", qualify_type(field_ty)))
            {
                let value_ty = qualify_type(field_ty);
                params.push(format!("{field}: *const {value_ty}"));
                reads.push_str(&format!("    if {field}.is_null() {{ return std::ptr::null_mut(); }}\n    let {field}: {value_ty} = unsafe {{ &*{field} }}.clone();\n"));
                inits.push(format!("{field}"));
            } else {
                refused = Some(format!("{ty}.{field} ({field_ty})"));
                break;
            }
        }
        if let Some(reason) = refused {
            options_refusals.push(reason);
            continue;
        }
        if !seen_names.insert(name.clone()) {
            continue;
        }
        let qualified = qualify_type(ty);
        let free = format!("flight_free_{}", boxed_free_suffix(&qualified));
        writeln!(
            options_output,
            "#[doc = \"flight-ffi contract|Creates a {ty} from its required fields with every optional field absent. Handle fields are borrowed: the options keep their own shared handle, so the caller keeps and still frees its handles. Value fields are copied. A NULL handle or value, or a NULL or invalid UTF-8 string, returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({}) -> *mut {qualified} {{\n{reads}    let value = {qualified} {{ {} }};\n    return Box::into_raw(Box::new(value));\n}}",
            params.join(", "),
            inits.join(", ")
        )
        .unwrap();
        boxed_types.insert(qualified);
        options_constructors.push(name);
    }
    if !host_sections.is_empty() {
        let features: Vec<_> = host_sections.iter().map(|(feature, _)| *feature).collect();
        let (guarded, names) = host_seam::guard_lent_carrier_consumers(&options_output, &features);
        options_output = guarded;
        lent_carrier_consumers.extend(names);
    }
    all_output.push_str(&options_output);
    writeln!(
        stats_file,
        "FFI options field constructors: {}",
        options_constructors.len()
    )
    .unwrap();
    for name in &options_constructors {
        writeln!(stats_file, "  options constructor: {name}").unwrap();
    }
    for ty in OPTIONS_PRODUCED_TYPES {
        let constructor = format!("flight_create_{}", boxed_free_suffix(ty));
        assert!(
            options_constructors.contains(&constructor),
            "{ty} seeds the producer fixed point but {constructor} was not emitted"
        );
    }
    for reason in &options_refusals {
        writeln!(stats_file, "  options constructor not lowered: {reason}").unwrap();
    }

    // `seen_names` is the exact generated SDK-wrapper surface (including field accessors). The
    // support functions appended below participate in the carrier graph, but are not themselves
    // census rows in the committed usability baseline.
    let mut reachability_surface = seen_names.clone();
    for (_, section) in &host_sections {
        reachability_surface.extend(section.surface.iter().cloned());
    }

    // A projected value's `Ref` handle shares the free of any support that already releases it.
    for qualified_ty in constant_boxed_types {
        let free = format!("fn flight_free_{}(", boxed_free_suffix(&qualified_ty));
        if !all_output.contains(&free) {
            boxed_types.insert(qualified_ty);
        }
    }
    // A record whose type is an owned carrier crosses as a caller-owned copy, never as a borrowed
    // static: C may free or mutate any value of an owned carrier, which a static must never see.
    // Host sections are appended later, so their frees are consulted here too.
    writeln!(all_output, "// constant value accessors").unwrap();
    let mut lent_constant_types = BTreeSet::new();
    for (constant, ffi_name) in &deferred_constants {
        let is_owned = |qualified: &str| {
            let free = format!("fn flight_free_{}(", boxed_free_suffix(qualified));
            return boxed_types.contains(qualified)
                || all_output.contains(&free)
                || host_sections
                    .iter()
                    .any(|(_, section)| section.output.contains(&free));
        };
        let accessor = generate_constant_value_accessor(constant, ffi_name, &is_owned);
        lent_constant_types.extend(get_lent_constant_types(&accessor));
        all_output.push_str(&accessor);
    }
    writeln!(all_output).unwrap();
    writeln!(all_output, "// free functions").unwrap();
    writeln!(
        all_output,
        "#[doc = \"flight-ffi contract|Releases a non-NULL owned string returned by flight-ffi. Pass each returned string exactly once; NULL is a no-op.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_free_string(ptr: *mut std::ffi::c_char) {{\n    if !ptr.is_null() {{\n        unsafe {{ drop(std::ffi::CString::from_raw(ptr)); }}\n    }}\n}}"
    )
    .unwrap();
    for qualified_ty in &boxed_types {
        let type_name = qualified_ty.rsplit("::").next().unwrap_or(qualified_ty);
        if type_name.starts_with('(') {
            continue;
        }
        // A boxed scalar fixed array is released by its element type and length, `[f32; 20]`
        // through `flight_free_f32_array_20`.
        let (snake, boxed_ty) = if type_name.starts_with('[') {
            let Some((element, length)) = type_name
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .and_then(|array| array.split_once(';'))
                .filter(|(element, _)| is_scalar(element.trim()))
            else {
                continue;
            };
            (
                format!("{}_array_{}", element.trim(), length.trim()),
                type_name.to_string(),
            )
        } else {
            (boxed_free_suffix(qualified_ty), qualified_ty.clone())
        };
        let contract = if boxed_ty == "FlightNode" {
            "#[doc = \"flight-ffi contract|Releases only this owned FlightNode handle and its shared reference. The node remains alive while its graph or another handle retains it. NULL is a no-op.\"]\n"
        } else if boxed_ty == "FlightNodeArray" {
            "#[doc = \"flight-ffi contract|Releases this owned FlightNodeArray and its stored shared references. Handles and graph references outside the array remain valid. NULL is a no-op.\"]\n"
        } else {
            ""
        };
        // A GL carrier the SDL GL host section lends is a token, never a box: its free releases
        // the registry entry on the host's thread.
        if let Some((_, _, tag, _)) = host_sections
            .iter()
            .any(|(feature, _)| return feature.feature == "host-sdl")
            .then(|| {
                return host_seam::SDL_GL_TOKEN_CARRIERS
                    .iter()
                    .find(|(carrier, _, _, _)| return *carrier == boxed_ty);
            })
            .flatten()
        {
            writeln!(
                all_output,
                "#[doc = \"flight-ffi contract|Releases this GL object through the SDL GL host that lent it, on that host's thread with its GL context current. NULL, forged, stale, other-family and other-thread handles are ignored.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_free_{snake}(ptr: *mut {boxed_ty}) {{\n    ffi_release_sdl_gl_object(ptr.addr(), {tag});\n}}"
            )
            .unwrap();
            continue;
        }
        writeln!(
            all_output,
            "{contract}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_free_{snake}(ptr: *mut {boxed_ty}) {{\n    if !ptr.is_null() {{\n        unsafe {{ drop(Box::from_raw(ptr)); }}\n    }}\n}}"
        )
        .unwrap();
    }
    // Canonical carriers that crossed C as owned boxes before they became shared handles keep their
    // old free names, which release the same one handle as the `_ref` free.
    for (carrier, alias) in CANONICAL_FREE_ALIASES {
        let handle = format!("flight_sdk::Ref<{}>", qualify_type(carrier));
        let free = format!("flight_free_{}", boxed_free_suffix(&handle));
        assert!(
            all_output.contains(&format!("pub unsafe extern \"C\" fn {free}(")),
            "{alias} aliases {free}, which the canonical {carrier} handle must have"
        );
        assert!(
            seen_names.insert(alias.to_string()),
            "{alias} collides with an existing FFI symbol"
        );
        writeln!(
            all_output,
            "#[doc = \"flight-ffi contract|Releases one {carrier} handle; the same release as {free}. {carrier} crosses as one shared handle, so a binary built against a header from before that change must be rebuilt.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {alias}(ptr: *mut {handle}) {{\n    unsafe {{ {free}(ptr) }};\n}}"
        )
        .unwrap();
    }

    for (_, section) in &host_sections {
        all_output.push_str(&section.output);
    }

    let (registered, registry_guarded) = registry_carrier::guard_registry_carriers(&all_output);
    all_output = registered;
    all_output.push_str(&registry_carrier::generate_support());
    for carrier in registry_carrier::REGISTRY_CARRIERS {
        all_output.push_str(&registry_tokens::family_tag_const(carrier.tag_const));
    }
    let raw_registry_reads = registry_carrier::find_raw_registry_reads(&all_output);
    assert!(
        raw_registry_reads.is_empty(),
        "registry carriers must be resolved through their registry: {raw_registry_reads:?}"
    );
    let (claimed, claim_guarded) = claim_guard::guard_claimed_carriers(&all_output);
    all_output = claimed;
    all_output.push_str(claim_guard::CLAIM_SUPPORT);
    // An owned renderer copy's free refuses every built-in's address, so a borrowed handle forced
    // through it is never released.
    let (guarded_frees, owned_renderer_frees) =
        renderer_handles::guard_owned_renderer_frees(&all_output);
    all_output = guarded_frees;
    assert!(
        !owned_renderer_frees.is_empty(),
        "no owned renderer free to guard: the built-in free guard is unreachable"
    );
    if gl_effect_handles.is_some() {
        all_output = effect_runner_handles::type_owned_gl_effect_runner_free(&all_output);
    }

    let caller_producible = collect_caller_producible_value_types(crates_dir);
    let reachability_aliases = collect_reachability_aliases();
    let reachability_callable_types =
        collect_reachability_callable_types(&plain_struct_fields, &reachability_aliases);
    let reachable_functions = reachability::get_reachable_functions(
        &all_output,
        &caller_producible,
        &reachability_aliases,
        &reachability_callable_types,
    );
    let record_list_kept =
        render_record_list_element_accessors(&record_list_items, Some(&reachable_functions));
    assert!(
        all_output.contains(&record_list_candidates),
        "record list accessors changed after emission; they cannot be filtered by reachability: {:?}",
        get_changed_accessor_names(&all_output, &record_list_items)
    );
    all_output = all_output.replacen(&record_list_candidates, &record_list_kept, 1);
    let field_enum_kept =
        render_record_list_element_accessors(&field_enum_items, Some(&reachable_functions));
    assert!(
        all_output.contains(&field_enum_candidates),
        "field enum accessors changed after emission; they cannot be filtered by reachability: {:?}",
        get_changed_accessor_names(&all_output, &field_enum_items)
    );
    all_output = all_output.replacen(&field_enum_candidates, &field_enum_kept, 1);
    for (name, _) in &field_enum_items {
        if !reachable_functions.contains(name) {
            reachability_surface.remove(name);
        }
    }
    for (name, _) in &record_list_items {
        if !reachable_functions.contains(name) {
            reachability_surface.remove(name);
        }
    }
    record_list_report.push(format!(
        "{} accessors kept, {} withheld because their record is unreachable",
        record_list_items
            .iter()
            .filter(|(name, _)| reachable_functions.contains(name))
            .count(),
        record_list_items
            .iter()
            .filter(|(name, _)| !reachable_functions.contains(name))
            .count()
    ));
    for line in &record_list_report {
        writeln!(stats_file, "FFI record list: {line}").unwrap();
    }
    all_output = apply_dispose_on_free(&all_output);
    fs::write(out_dir.join("ffi_generated.rs"), &all_output).unwrap();
    let mixed =
        root_census::find_mixed_canonical_representations(&all_output, CANONICAL_REF_CARRIERS);
    assert!(
        mixed.is_empty(),
        "canonical carriers must cross C only as their one Ref handle; these wrappers mix representations: {mixed:?}"
    );
    native_bindings::emit(
        &all_output,
        &out_dir,
        &caller_producible,
        &reachability_aliases,
        &reachability_callable_types,
        &reachability_surface,
    );
    // A lent static must never meet a free that accepts its pointer.
    for qualified in &lent_constant_types {
        let free = format!("fn flight_free_{}(", boxed_free_suffix(qualified));
        assert!(
            !all_output.contains(&free),
            "a public value lends a static {qualified}, which {free}..) would accept"
        );
    }
    write_host_surface_metadata(&out_dir, crates_dir, &host_sections);
    fs::write(out_dir.join("ffi_generated.rs"), all_output).unwrap();
    let reachability_baseline =
        root_census::read_source_text(out_dir.join("ffi_reachability_baseline.tsv")).unwrap();
    let unreachable_wrappers: BTreeSet<String> = reachability_baseline
        .lines()
        .filter_map(|line| line.strip_prefix("unreachable|"))
        .filter_map(|rest| rest.split('|').next())
        .map(str::to_string)
        .collect();
    let packages_dir = crates_dir.parent().unwrap().join("packages");
    let by_design_path = manifest_dir.join("tests/ffi_root_census_by_design.tsv");
    emit_cargo_directive(&format!("rerun-if-changed={}", by_design_path.display()));
    let by_design =
        root_census::parse_by_design(&root_census::read_source_text(&by_design_path).unwrap())
            .unwrap_or_else(|error| panic!("{error}"));
    // The SDL host section hand-lowers GL functions over host-owned tokens. Credit those
    // wrappers to the original Rust functions only if they appear in the feature's surface.
    if let Some((_, sdl)) = host_sections
        .iter()
        .find(|(feature, _)| feature.feature == "host-sdl")
    {
        let mut surface = BTreeMap::<_, Vec<_>>::new();
        for wrapper in &sdl.surface {
            let Some(name) = wrapper.strip_prefix("flight_") else {
                continue;
            };
            // Typed C overloads use a double-underscore suffix on the Rust export name.
            let name = name.split_once("__").map_or(name, |(name, _)| name);
            surface
                .entry(public_perimeter::get_export_key(name))
                .or_default()
                .push(wrapper);
        }
        for (source, reason) in &census_decisions.skipped {
            let Some((crate_dir, name)) = source.split_once('|') else {
                continue;
            };
            if GL_SCAN_CRATES.contains(&crate_dir)
                && (reason.starts_with("host_seam_policy_skip(")
                    || reason.starts_with("bracket_policy_skip("))
                && let Some(wrappers) = surface.get(&public_perimeter::get_export_key(name))
            {
                census_decisions
                    .generated
                    .entry(source.clone())
                    .or_default()
                    .extend(wrappers.iter().map(|wrapper| (**wrapper).clone()));
            }
        }
    }
    for (_, index) in root_census::get_package_index_paths(&packages_dir) {
        emit_cargo_directive(&format!("rerun-if-changed={}", index.display()));
    }
    let census_rows = root_census::classify(
        &packages_dir,
        crates_dir,
        &get_scan_crates(),
        &census_decisions,
        &unreachable_wrappers,
        &by_design,
    );
    let node_type_names: BTreeSet<String> = NODE_TYPES.get().unwrap().keys().cloned().collect();
    let node_data_fields =
        root_census::collect_node_data_fields(crates_dir, SCAN_CRATES, &node_type_names);
    let mut census_rows = census_rows;
    census_rows.extend(root_census::classify_node_data_fields(
        &node_data_fields,
        &reachability_surface,
        &unreachable_wrappers,
    ));
    census_rows.sort();
    for row in root_census::get_uncovered_by_design_rows(&census_rows, &by_design) {
        println!("cargo::warning=by-design row covers no ungenerated root value: {row}");
    }
    fs::write(
        out_dir.join("ffi_root_census.tsv"),
        root_census::render_census(&census_rows),
    )
    .unwrap();
    fs::write(
        out_dir.join("ffi_root_census_residual.tsv"),
        root_census::render_residual(&census_rows),
    )
    .unwrap();
    let (census_generated, census_by_design, census_actionable) =
        root_census::count_by_status(&census_rows);
    writeln!(
        stats_file,
        "FFI root census: {} TypeScript root values, {census_generated} generated, {census_by_design} by-design, {census_actionable} actionable",
        census_rows.len()
    )
    .unwrap();
    for name in &claim_guarded {
        writeln!(stats_file, "  claim guard: {name}").unwrap();
    }
    for name in &registry_guarded {
        writeln!(stats_file, "  registry carrier: {name}").unwrap();
    }
    fs::write(out_dir.join("ffi_stats.txt"), &stats_file).unwrap();

    let mut offsets_src = String::new();
    writeln!(offsets_src, "fn main() {{").unwrap();
    writeln!(offsets_src, "    let mut out = String::new();").unwrap();
    writeln!(offsets_src, "    out.push('{{');").unwrap();
    writeln!(offsets_src, "    out.push('\\n');").unwrap();
    let mut first_struct = true;
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if !src_dir.exists() {
            continue;
        }
        let structs = collect_pub_structs(&src_dir);
        for s in &structs {
            // Offsets describe scalar layout only; optional fields have no C layout.
            if !s.fields.iter().any(|field| is_scalar(&field.ty)) {
                continue;
            }
            let qualified = qualify_type(&s.name);
            if first_struct {
                first_struct = false;
            } else {
                writeln!(offsets_src, "    out.push_str(\",\\n\");").unwrap();
            }
            writeln!(
                offsets_src,
                "    out.push_str(\"  \\\"{name}\\\": {{\");",
                name = s.name
            )
            .unwrap();
            writeln!(
                offsets_src,
                "    out.push_str(&format!(\"\\\"_size\\\": {{}}\", std::mem::size_of::<{qualified}>()));"
            )
            .unwrap();
            for field in s.fields.iter().filter(|field| is_scalar(&field.ty)) {
                writeln!(
                    offsets_src,
                    "    out.push_str(&format!(\", \\\"{field_name}\\\": {{}}\", std::mem::offset_of!({qualified}, {field_name})));",
                    field_name = field.name
                )
                .unwrap();
            }
            writeln!(offsets_src, "    out.push('}}');").unwrap();
        }
    }
    writeln!(offsets_src, "    out.push('\\n');").unwrap();
    writeln!(offsets_src, "    out.push('}}');").unwrap();
    writeln!(offsets_src, "    print!(\"{{out}}\");").unwrap();
    writeln!(offsets_src, "}}").unwrap();
    fs::write(out_dir.join("offsets_generated.rs"), offsets_src).unwrap();
}

// Prints one Cargo build-script directive when Cargo runs the generator; a standalone run has no
// Cargo to read it.
fn emit_cargo_directive(directive: &str) {
    if GENERATE_CONFIG.get().unwrap().cargo_directives {
        println!("cargo::{directive}");
    }
}

// Whether this run has the flight-ffi feature behind `feature_env` (`CARGO_FEATURE_HOST_SDL`).
fn is_cargo_feature_enabled(feature_env: &str) -> bool {
    let suffix = feature_env.strip_prefix("CARGO_FEATURE_").unwrap();
    return GENERATE_CONFIG.get().unwrap().features.contains(suffix);
}

#[derive(Debug)]
struct ParsedFn {
    name: String,
    params: Vec<Param>,
    ret: Option<String>,
    // A `Result<T, String>` return is lowered to the sentinel this suffix produces from the call:
    // `Option<T>` (NULL on `Err`), or `bool` for `Result<(), String>`. Empty for every other return.
    ret_sentinel: &'static str,
    // Async functions are normally outside this synchronous generator. The SDK's four explicitly
    // internal font promotions are still parsed so they receive durable skip decisions.
    is_async: bool,
    // Explicitly promoted from the owning package's contract by the SDK barrel.
    sdk_contract_export: bool,
    sdk_contract_module: Option<String>,
    // Absent from the package's TypeScript `index.ts` export graph. Rust crate-root visibility is
    // discovery only and never authorizes a generated public ABI. Explicit SDK contract
    // promotions join the package root; named internal promotions remain non-public.
    lacks_public_export: bool,
    // A non-public zero-argument `create_*` that is the only producer of a carrier public
    // functions borrow: the explicit-state seam Rust adds where TypeScript keeps module state.
    state_seam: bool,
    // The source explicitly opts a crate-root Rust-only constructor into the state-seam ABI. A
    // root export is otherwise only discovery and cannot enlarge the public ABI by itself.
    root_state_seam: bool,
    // An owned canonical-carrier return rewritten to its `Ref` (`Some(optional)`): the call's value
    // is wrapped into a fresh shared handle, so C only ever holds the one carrier.
    canonical_wrap: Option<bool>,
    // A shared `Ref<T>` return of a plain carrier `T`, bound through the sibling `<name>_value`
    // constructor (this SDK path) that builds the same configured `T` by value: C owns that one
    // plain carrier and destroys it explicitly, so `T` never crosses as both a value and a `Ref`.
    value_seam: Option<String>,
}

#[derive(Default)]
struct TsExportPerimeter {
    public: BTreeSet<String>,
    internal: BTreeSet<String>,
    sdk_public: BTreeSet<String>,
}

#[derive(Debug)]
struct Param {
    name: String,
    ty: String,
}

#[derive(Debug)]
struct ParsedStruct {
    name: String,
    fields: Vec<StructField>,
}

#[derive(Debug)]
struct StructField {
    name: String,
    ty: String,
}

#[derive(Debug)]
struct HostCapabilityInventory {
    owner: String,
    source: PathBuf,
    name: String,
    public_reachable: bool,
    fields: Vec<HostCapabilityInventoryField>,
}

#[derive(Debug)]
struct HostCapabilityInventoryField {
    name: String,
    ty: String,
    callback: Option<HostCapabilityCallback>,
}

#[derive(Debug)]
struct HostCapabilityCallback {
    optional: bool,
    signature: String,
}

// One `Signal<T>` occurrence on the public perimeter (Item C): a pub field of a root-exported
// struct, or a parameter or return of a TS-public function. `declared` is the full type the signal
// is nested in (`Signal<T>`, `Ref<Signal<T>>`, `Option<Ref<Signal<T>>>`, a callback return, ...).
// Scanned facts signal lowering needs beyond its inventory entries.
struct SignalLoweringContext<'a> {
    // Owners C holds as a shared `Ref<T>`; any other owner is held as a raw `T`.
    ref_owned_owners: &'a BTreeSet<String>,
    // Known `#[repr(u32)]` enums by bare name, with fully qualified variant paths in order.
    enum_variants: &'a BTreeMap<String, Vec<String>>,
}

struct SignalInventoryEntry {
    owner: String,
    source: PathBuf,
    item: String,
    declared: String,
    payload: String,
    // The owning struct reaches the crate root only through `pub use <module>::*`.
    glob_export: bool,
    // The defining crate of every nominal type the payload names.
    identities: BTreeSet<signal_identity::PayloadIdentity>,
}

// These leaves were briefly emitted during Task S. Capability construction is withdrawn from the
// alpha ABI; the names remain only so the structural inventory records that decision explicitly.
const WITHDRAWN_HOST_CAPABILITY_PRIORITIES: &[&str] = &[
    "HostCanvasCapability",
    "HostDeviceCapability",
    "HostGlCapability",
    "HostInputIngressCapability",
    "HostLifecycleCapability",
    "HostScreenChangeCapability",
    "HostScreenDetailsCapability",
    "HostScreenPermissionChangeCapability",
    "HostScreenQueryCapability",
    "HostSurfaceDisplayCapability",
    "HostSurfaceResizeCapability",
    "HostTimerCapability",
    "HostWgpuCapability",
    "HostWindowAppearanceCapability",
    "HostWindowAttachCapability",
    "HostWindowAttentionCapability",
    "HostWindowContentProtectionCapability",
    "HostWindowFocusCapability",
    "HostWindowFullscreenCapability",
    "HostWindowGeometryCapability",
    "HostWindowHierarchyCapability",
    "HostWindowLifecycleCapability",
    "HostWindowProgressCapability",
    "HostWindowShadowCapability",
    "HostWindowShellCapability",
    "HostWindowSizeConstraintsCapability",
    "HostWindowStateCapability",
    "HostWindowVisibilityCapability",
    "HostWindowZOrderCapability",
];

/// A crate's public functions once every scan input they depend on is fixed: from the borrow
/// production census onward, `collect_pub_fns` returns the same list for a crate on every call, and
/// the signal, producer and wrapper passes each walk it.
fn get_scanned_pub_fns(src_dir: &Path) -> std::rc::Rc<Vec<ParsedFn>> {
    assert!(
        BORROW_PRODUCTION.get().is_some(),
        "public functions are shared only once borrow production is fixed"
    );
    return SCANNED_PUB_FNS.with(|cache| {
        if let Some(fns) = cache.borrow().get(src_dir) {
            return fns.clone();
        }
        let fns = std::rc::Rc::new(collect_pub_fns(src_dir));
        cache
            .borrow_mut()
            .insert(src_dir.to_path_buf(), fns.clone());
        return fns;
    });
}

fn collect_pub_fns(src_dir: &Path) -> Vec<ParsedFn> {
    let lib_path = src_dir.join("lib.rs");
    if !lib_path.exists() {
        return Vec::new();
    }

    let ts_exports = collect_ts_exports(src_dir);
    let discoverable_exports: BTreeSet<_> = ts_exports
        .public
        .union(&ts_exports.internal)
        .cloned()
        .collect();
    let exported_names = collect_exported_names(&lib_path, src_dir, &discoverable_exports);
    let contract_path = src_dir.join("contract.rs");
    let contract_names = if contract_path.exists() {
        root_census::collect_module_function_exports(src_dir, &contract_path)
    } else {
        BTreeSet::new()
    };
    if exported_names.is_empty()
        && ts_exports.sdk_public.is_empty()
        && ts_exports.internal.is_empty()
    {
        return Vec::new();
    }

    let mut fns = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(src_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| root_census::is_library_path(&e.path()))
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname == "contract.rs" || fname == "lib.rs" {
            continue;
        }
        let content = root_census::read_source_text(entry.path()).unwrap();
        let mut all_fns = Vec::new();
        parse_pub_fns(&content, &mut all_fns);
        let value_seams = find_value_seams(&all_fns);
        for mut f in all_fns {
            if let Some((value_name, ty)) = value_seams.get(&f.name) {
                let path = if exported_names.contains(value_name) {
                    format!("flight_sdk::{value_name}")
                } else {
                    format!(
                        "flight_sdk::{}::contract::{value_name}",
                        package_module_name(src_dir)
                    )
                };
                f.ret = Some(ty.clone());
                f.value_seam = Some(path);
            }
            let export_key = public_perimeter::get_export_key(&f.name);
            let internal_sdk_export = ts_exports.internal.contains(&export_key);
            let rust_only_state_seam = !f.is_async
                && !ts_exports.public.contains(&export_key)
                && (exported_names.contains(&f.name) || contract_names.contains(&f.name))
                && is_state_seam_constructor(&f);
            let marked_state_seam = f.root_state_seam
                && !ts_exports.public.contains(&export_key)
                && is_marked_state_seam_constructor(&f);
            let root_state_seam = exported_names.contains(&f.name) && marked_state_seam;
            let contract_state_seam = !exported_names.contains(&f.name)
                && contract_names.contains(&f.name)
                && (rust_only_state_seam || marked_state_seam);
            // A TypeScript-root function its crate root does not re-export is still public: the
            // SDK reaches it through the crate's contract module, which the census requires.
            let contract_only = !exported_names.contains(&f.name)
                && ts_exports.public.contains(&export_key)
                && contract_names.contains(&f.name);
            if exported_names.contains(&f.name)
                || ts_exports.sdk_public.contains(&export_key)
                || contract_only
                || internal_sdk_export
            {
                f.lacks_public_export =
                    internal_sdk_export || !ts_exports.public.contains(&export_key);
                f.state_seam = root_state_seam;
                f.sdk_contract_export = ts_exports.sdk_public.contains(&export_key);
                f.sdk_contract_module =
                    (f.sdk_contract_export || contract_only).then(|| package_module_name(src_dir));
                fns.push(f);
            } else if contract_state_seam {
                f.lacks_public_export = true;
                f.state_seam = true;
                f.sdk_contract_module =
                    (!exported_names.contains(&f.name)).then(|| package_module_name(src_dir));
                fns.push(f);
            }
        }
    }
    fns
}

// `name -> (name_value, T)` for each `pub fn name(..) -> Ref<T>` of a plain (non-canonical) carrier
// `T` whose sibling `pub fn name_value(..) -> T` takes the same parameters: the value constructor
// is the C binding, and the shared form stays Rust's.
fn find_value_seams(fns: &[ParsedFn]) -> BTreeMap<String, (String, String)> {
    let mut seams = BTreeMap::new();
    for shared in fns {
        let Some(ty) = shared.ret.as_deref().and_then(simple_ref_inner) else {
            continue;
        };
        if is_canonical_ref_carrier(&ty) {
            continue;
        }
        let value_name = format!("{}_value", shared.name);
        let Some(value) = fns.iter().find(|f| f.name == value_name) else {
            continue;
        };
        let value_ty = value.ret.as_deref().and_then(simple_owned_return);
        let same_params = value.params.len() == shared.params.len()
            && value
                .params
                .iter()
                .zip(&shared.params)
                .all(|(a, b)| a.name == b.name && a.ty == b.ty);
        assert!(
            value_ty.as_deref() == Some(ty.as_str()) && same_params,
            "value seam {value_name} must take {}'s parameters and return {ty} by value",
            shared.name
        );
        seams.insert(shared.name.clone(), (value_name, ty));
    }
    return seams;
}

fn package_module_name(src_dir: &Path) -> String {
    return src_dir
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .trim_start_matches("flight-")
        .replace('-', "_");
}

// Public values come from the package root plus deliberate named promotions from its SDK contract.
// The SDK's leading-underscore font helpers are tracked separately as internal decisions.
fn collect_ts_exports(src_dir: &Path) -> TsExportPerimeter {
    let crate_dir = src_dir.parent().unwrap();
    let crate_name = crate_dir.file_name().unwrap().to_string_lossy();
    let Some(package) = crate_name.strip_prefix("flight-") else {
        return TsExportPerimeter::default();
    };
    let packages_dir = crate_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("packages");
    let package_src = packages_dir.join(package).join("src");
    let (names, files) = public_perimeter::collect_ts_module_exports(&package_src.join("index.ts"));
    for file in files {
        emit_cargo_directive(&format!("rerun-if-changed={}", file.display()));
    }
    let mut perimeter = TsExportPerimeter::default();
    perimeter.public.extend(
        names
            .iter()
            .map(|name| public_perimeter::get_export_key(name)),
    );

    let sdk_index = packages_dir.join("sdk/src/index.ts");
    emit_cargo_directive(&format!("rerun-if-changed={}", sdk_index.display()));
    let contract_source = format!("@flighthq/{package}/contract");
    for name in public_perimeter::collect_ts_external_reexports(&sdk_index, &contract_source) {
        let key = public_perimeter::get_export_key(&name);
        if SDK_INTERNAL_CONTRACT_EXPORT_FNS
            .iter()
            .any(|internal| public_perimeter::get_export_key(internal) == key)
        {
            perimeter.internal.insert(key);
        } else {
            perimeter.public.insert(key.clone());
            perimeter.sdk_public.insert(key);
        }
    }
    for &(source, exports) in public_perimeter::NATIVE_OWNER_MOVES {
        let mut moved_exports = exports
            .iter()
            .filter(|&&(_, owner)| owner == crate_name.as_ref())
            .peekable();
        if moved_exports.peek().is_none() {
            continue;
        }
        let (root, files) = public_perimeter::collect_ts_module_exports(
            &packages_dir.join(source).join("src/index.ts"),
        );
        for file in files {
            emit_cargo_directive(&format!("rerun-if-changed={}", file.display()));
        }
        let promoted = public_perimeter::collect_ts_external_reexports(
            &sdk_index,
            &format!("@flighthq/{source}/contract"),
        );
        for &(name, _) in moved_exports {
            if root.contains(name) || promoted.contains(name) {
                perimeter
                    .public
                    .insert(public_perimeter::get_export_key(name));
            }
        }
    }
    if package == "particles-formats" {
        for &(name, native) in public_perimeter::PARTICLE_FORMAT_NATIVE_NAMES {
            if perimeter
                .public
                .contains(&public_perimeter::get_export_key(name))
            {
                perimeter
                    .public
                    .insert(public_perimeter::get_export_key(native));
            }
        }
    }
    return perimeter;
}

fn collect_exported_names(
    lib_path: &Path,
    src_dir: &Path,
    _ts_exports: &BTreeSet<String>,
) -> BTreeSet<String> {
    return root_census::collect_module_function_exports(src_dir, lib_path);
}

fn parse_pub_fns(content: &str, out: &mut Vec<ParsedFn>) {
    let mut root_state_seams = collect_root_state_seam_opt_ins(content);
    for sig in collect_pub_fn_signatures(content) {
        if let Some(mut parsed) = parse_fn_signature(&sig) {
            parsed.root_state_seam = root_state_seams.remove(&parsed.name);
            out.push(parsed);
        }
    }
    assert!(
        root_state_seams.is_empty(),
        "every `{ROOT_STATE_SEAM_MARKER}` directive must immediately precede a parsed top-level function: {}",
        root_state_seams.into_iter().collect::<Vec<_>>().join(", ")
    );
}

const ROOT_STATE_SEAM_MARKER: &str = "// flight-ffi: root-state-seam";

// Explicit source opt-ins for exported Rust-only state seams. The directive is deliberately
// adjacent to its function so admission cannot spread to unrelated `create_*` exports merely
// because their carriers happen to satisfy the same structural ownership test.
fn collect_root_state_seam_opt_ins(content: &str) -> BTreeSet<String> {
    let lines: Vec<&str> = content.lines().collect();
    let mut names = BTreeSet::new();
    for (index, line) in lines.iter().enumerate() {
        if line.trim() != ROOT_STATE_SEAM_MARKER {
            continue;
        }
        let declaration = lines
            .get(index + 1)
            .unwrap_or_else(|| panic!("`{ROOT_STATE_SEAM_MARKER}` must precede a function"))
            .trim();
        let after_pub_fn = declaration
            .strip_prefix("pub fn ")
            .or_else(|| declaration.strip_prefix("pub async fn "))
            .unwrap_or_else(|| {
                panic!("`{ROOT_STATE_SEAM_MARKER}` must immediately precede a public function")
            });
        let name_end = after_pub_fn
            .find(|c: char| c == '(' || c == '<')
            .expect("root state-seam function must have parameters");
        let name = after_pub_fn[..name_end].trim().to_string();
        assert!(
            names.insert(name.clone()),
            "duplicate `{ROOT_STATE_SEAM_MARKER}` directive for {name}"
        );
    }
    return names;
}

// The source with every comment and the contents of every string and char literal blanked to
// spaces, line breaks kept, so brace counting sees only code. Lifetimes (`'a`) are left intact.
fn mask_literals_and_comments(content: &str) -> String {
    let chars: Vec<char> = content.chars().collect();
    let mut out = String::with_capacity(content.len());
    let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if c == '/' && next == Some('*') {
            let mut depth = 0;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(chars[i]));
                    i += 1;
                }
            }
            continue;
        }
        let raw_start = (c == 'r' || (c == 'b' && next == Some('r')))
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'));
        if raw_start {
            let mut j = i + if c == 'b' { 2 } else { 1 };
            let mut hashes = 0;
            while chars.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if chars.get(j) == Some(&'"') {
                for k in i..=j {
                    out.push(chars[k]);
                }
                i = j + 1;
                while i < chars.len() {
                    if chars[i] == '"' && (0..hashes).all(|h| chars.get(i + 1 + h) == Some(&'#')) {
                        out.push('"');
                        for _ in 0..hashes {
                            out.push('#');
                        }
                        i += 1 + hashes;
                        break;
                    }
                    out.push(blank(chars[i]));
                    i += 1;
                }
                continue;
            }
        }
        if c == '"' {
            out.push('"');
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' {
                    out.push(' ');
                    i += 1;
                }
                if i < chars.len() {
                    out.push(blank(chars[i]));
                    i += 1;
                }
            }
            if i < chars.len() {
                out.push('"');
                i += 1;
            }
            continue;
        }
        if c == '\'' {
            let char_literal_end = if next == Some('\\') {
                (i + 2..chars.len().min(i + 12)).find(|&k| chars[k] == '\'')
            } else if chars.get(i + 2) == Some(&'\'') {
                Some(i + 2)
            } else {
                None
            };
            if let Some(end) = char_literal_end {
                out.push('\'');
                for _ in i + 1..end {
                    out.push(' ');
                }
                out.push('\'');
                i = end + 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    return out;
}

// Top-level `pub fn` / `pub async fn` signatures, each joined onto one line up to its opening brace.
fn collect_pub_fn_signatures(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    let masked = mask_literals_and_comments(content);
    let lines: Vec<&str> = masked.lines().collect();
    let mut i = 0;
    let mut brace_depth: i32 = 0;
    while i < lines.len() {
        let line = lines[i].trim();

        if (!line.starts_with("pub fn ") && !line.starts_with("pub async fn ")) || brace_depth > 0 {
            for c in line.chars() {
                match c {
                    '{' => brace_depth += 1,
                    '}' => brace_depth -= 1,
                    _ => {}
                }
            }
            i += 1;
            continue;
        }

        let mut sig = String::new();
        while i < lines.len() {
            let l = lines[i].trim();
            sig.push_str(l);
            sig.push(' ');
            for c in l.chars() {
                match c {
                    '{' => brace_depth += 1,
                    '}' => brace_depth -= 1,
                    _ => {}
                }
            }
            if l.contains('{') {
                break;
            }
            i += 1;
        }
        i += 1;
        out.push(sig);
    }
    return out;
}

struct DeclaredOutput {
    output: String,
    report: Vec<String>,
    // `crate-dir|function` census keys paired with the instantiated symbol each one produced.
    generated: Vec<(String, String)>,
    // Owned return carriers the emitted wrappers box, released by the shared free section.
    boxed_types: BTreeSet<String>,
}

// Emits every DECLARED_INSTANTIATIONS wrapper and DECLARED_CARRIERS create/free pair, in table
// order. Each entry must resolve, lower through the ordinary wrapper generator, and claim an unused
// symbol; any failure is a build error, so the table can never silently shrink.
fn generate_declared_instantiations(
    crates_dir: &Path,
    seen_names: &mut BTreeSet<String>,
) -> DeclaredOutput {
    let mut output = String::new();
    let mut report = Vec::new();
    let mut generated = Vec::new();
    let mut boxed_types = BTreeSet::new();
    let mut instantiations: Vec<Instantiation> = DECLARED_INSTANTIATIONS
        .iter()
        .map(|entry| Instantiation {
            crate_dir: entry.crate_dir.to_string(),
            function: entry.function.to_string(),
            ffi_name: entry.ffi_name.to_string(),
            type_args: entry
                .type_args
                .iter()
                .map(|(param, concrete)| (param.to_string(), concrete.to_string()))
                .collect(),
            declared: true,
        })
        .collect();
    instantiations.extend(collect_render_state_instantiations(crates_dir));
    instantiations.extend(collect_dyn_upcast_instantiations(crates_dir));
    for entry in &instantiations {
        let func = instantiate_generic_fn(crates_dir, entry);
        // C cannot build a slice of (kind, renderer) pairs, so the batch registrar takes parallel
        // arrays of kinds and built-in handles; the SDK signature it calls is pinned here.
        if entry.function == "register_node_renderers" {
            let state_type = &entry.type_args[0].1;
            let params: Vec<String> = func
                .params
                .iter()
                .map(|param| strip_crate_paths(&strip_lifetimes(&param.ty)).replace(' ', ""))
                .collect();
            assert_eq!(
                params,
                [
                    format!("&mut{state_type}"),
                    format!("&[(Kind,&NodeRenderer<{state_type}>)]"),
                ],
                "{} must take the state and (kind, renderer) entries",
                entry.ffi_name
            );
            assert!(
                seen_names.insert(entry.ffi_name.clone()),
                "{} collides with an existing FFI symbol",
                entry.ffi_name
            );
            let wrapper =
                renderer_handles::generate_node_renderers_registrar(&entry.ffi_name, state_type);
            writeln!(output, "{wrapper}").unwrap();
            report.push(format!(
                "{} = {}::{}<S = {state_type}> over built-in handle arrays",
                entry.ffi_name, entry.crate_dir, entry.function
            ));
            generated.push((
                format!("{}|{}", entry.crate_dir, entry.function),
                entry.ffi_name.clone(),
            ));
            continue;
        }
        let Some((wrapper, boxed)) = generate_ffi_wrapper(&func) else {
            assert!(
                !entry.declared,
                "declared instantiation {} must lower to a wrapper",
                entry.ffi_name
            );
            report.push(format!(
                "{} = {}::{} does not lower",
                entry.ffi_name, entry.crate_dir, entry.function
            ));
            continue;
        };
        let generic_symbol = format!("fn flight_{}(", entry.function);
        assert_eq!(
            wrapper.matches(&generic_symbol).count(),
            1,
            "{} must emit exactly one wrapper symbol",
            entry.ffi_name
        );
        let generic_call = format!("{QUALIFIER}::{}(", entry.function);
        assert_eq!(
            wrapper.matches(&generic_call).count(),
            1,
            "{} must call its generic function exactly once",
            entry.ffi_name
        );
        let turbofish: Vec<String> = entry
            .type_args
            .iter()
            .map(|(_, concrete)| qualify_type(concrete))
            .collect();
        let mut wrapper = wrapper
            .replace(&generic_symbol, &format!("fn {}(", entry.ffi_name))
            .replace(
                &generic_call,
                &format!(
                    "{QUALIFIER}::{}::<{}>(",
                    entry.function,
                    turbofish.join(", ")
                ),
            );
        if let Some(snapshot) = get_snapshot_return(&entry.function) {
            // The glue boxes the snapshot itself, so the wrapper's own boxing of the owned return
            // becomes a direct return of the glue's pointer.
            let call = format!(
                "    return Box::into_raw(Box::new({QUALIFIER}::{}::<{}>(",
                entry.function,
                turbofish.join(", ")
            );
            let lines: Vec<&str> = wrapper.lines().collect();
            let boxed: Vec<usize> = (0..lines.len())
                .filter(|&index| lines[index].starts_with(&call) && lines[index].ends_with(")));"))
                .collect();
            assert_eq!(boxed.len(), 1, "{} must box its snapshot return once", entry.ffi_name);
            let line = lines[boxed[0]];
            let rewritten = format!(
                "    return {}::<{}>({});",
                snapshot.glue,
                turbofish.join(", "),
                &line[call.len()..line.len() - ")));".len()]
            );
            wrapper = wrapper.replace(line, &rewritten);
            if !output.contains(snapshot.glue_source) {
                for symbol in snapshot.symbols {
                    assert!(
                        seen_names.insert(symbol.to_string()),
                        "{symbol} collides with an existing FFI symbol"
                    );
                }
                output.push_str(snapshot.glue_source);
            }
        }
        // Built-in renderers cross only as typed borrowed handles. The fixed render-cache
        // registrar resolves the same family carrier as the kind-taking registrar; any other
        // projection that would read a renderer through an erased pointer stays a census row.
        if !entry.declared && wrapper.contains("as *const flight_sdk::NodeRenderer<") {
            if entry.function == "register_render_cache_node_renderer" {
                wrapper = renderer_handles::guard_render_cache_node_renderer_instantiation(
                    &wrapper,
                    &entry.type_args[0].1,
                );
            } else {
                report.push(format!(
                    "{} = {}::{} reads a renderer through an erased pointer",
                    entry.ffi_name, entry.crate_dir, entry.function
                ));
                continue;
            }
        }
        // The renderer of a node-renderer registrar is a borrowed built-in handle, resolved
        // against its backend's statics before use, never an erased pointer read on trust.
        if entry.function == "register_node_renderer" {
            wrapper = renderer_handles::guard_node_renderer_instantiation(
                &wrapper,
                &entry.type_args[0].1,
            );
        }
        assert!(
            seen_names.insert(entry.ffi_name.clone()),
            "{} collides with an existing FFI symbol",
            entry.ffi_name
        );
        writeln!(output, "{wrapper}").unwrap();
        boxed_types.extend(boxed);
        let bindings: Vec<String> = entry
            .type_args
            .iter()
            .map(|(param, concrete)| format!("{param} = {concrete}"))
            .collect();
        report.push(format!(
            "{} = {}::{}<{}>",
            entry.ffi_name,
            entry.crate_dir,
            entry.function,
            bindings.join(", ")
        ));
        generated.push((
            format!("{}|{}", entry.crate_dir, entry.function),
            entry.ffi_name.clone(),
        ));
    }
    for seam in entity_node_seam::ENTITY_NODE_SEAMS {
        assert!(
            seen_names.insert(seam.symbol.to_string()),
            "{} collides with an existing FFI symbol",
            seam.symbol
        );
        writeln!(output, "{}", seam.source).unwrap();
        report.push(format!(
            "{} = {} over FlightNode as dyn Entity",
            seam.symbol, seam.census_key
        ));
        generated.push((seam.census_key.to_string(), seam.symbol.to_string()));
    }
    boxed_types.insert(entity_node_seam::STRIPPED_ENTITY.to_string());
    for dispatch in collect_node_trait_dispatches(crates_dir) {
        let entry = Instantiation {
            crate_dir: dispatch.crate_dir.clone(),
            function: dispatch.function.clone(),
            ffi_name: dispatch.ffi_name.clone(),
            type_args: vec![(
                dispatch.type_param.clone(),
                dispatch.implementers[0].clone(),
            )],
            declared: false,
        };
        let func = instantiate_generic_fn(crates_dir, &entry);
        let Some((wrapper, boxed)) = generate_ffi_wrapper(&func) else {
            report.push(format!(
                "{} = {}::{} does not lower",
                dispatch.ffi_name, dispatch.crate_dir, dispatch.function
            ));
            continue;
        };
        let wrapper = dispatch_node_trait_wrapper(&wrapper, &dispatch);
        assert!(
            seen_names.insert(dispatch.ffi_name.clone()),
            "{} collides with an existing FFI symbol",
            dispatch.ffi_name
        );
        writeln!(output, "{wrapper}").unwrap();
        boxed_types.extend(boxed);
        report.push(format!(
            "{} = {}::{}<T: {}> over {}",
            dispatch.ffi_name,
            dispatch.crate_dir,
            dispatch.function,
            dispatch.trait_name,
            dispatch.implementers.join(" | ")
        ));
        generated.push((
            format!("{}|{}", dispatch.crate_dir, dispatch.function),
            dispatch.ffi_name.clone(),
        ));
    }
    for carrier in DECLARED_CARRIERS {
        let arguments: Vec<String> = carrier
            .type_args
            .iter()
            .map(|ty| qualify_type(ty))
            .collect();
        let qualified = format!(
            "{}<{}>",
            qualify_type(carrier.container),
            arguments.join(", ")
        );
        for name in [carrier.create_name, carrier.free_name] {
            assert!(
                seen_names.insert(name.to_string()),
                "{name} collides with an existing FFI symbol"
            );
        }
        writeln!(
            output,
            "#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {create}() -> *mut std::ffi::c_void {{\n    let carrier: {qualified} = Default::default();\n    return Box::into_raw(Box::new(carrier)) as *mut std::ffi::c_void;\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {free}(ptr: *mut {qualified}) {{\n    if !ptr.is_null() {{\n        unsafe {{ drop(Box::from_raw(ptr)); }}\n    }}\n}}",
            create = carrier.create_name,
            free = carrier.free_name,
        )
        .unwrap();
        report.push(format!(
            "{} / {} = {}<{}>",
            carrier.create_name,
            carrier.free_name,
            carrier.container,
            carrier.type_args.join(", ")
        ));
    }
    return DeclaredOutput {
        output,
        report,
        generated,
        boxed_types,
    };
}

// Emits every BORROW_ERASED_BRACKETS entry: its handle support, begin, end and free, then one bool
// wrapper per consumer. Each begin, end and consumer signature must match the table exactly and be
// TypeScript-public, and every symbol must be unused; any drift is a build error.
fn generate_borrow_erased_brackets(
    crates_dir: &Path,
    seen_names: &mut BTreeSet<String>,
) -> DeclaredOutput {
    let mut output = String::new();
    let mut report = Vec::new();
    for bracket in render_pass_bracket::BORROW_ERASED_BRACKETS {
        let signatures = collect_bracket_crate_signatures(crates_dir, bracket.crate_dir);
        for (function, expected) in [
            (bracket.begin, bracket.begin_signature),
            (bracket.end, bracket.end_signature),
        ] {
            render_pass_bracket::check_bracket_signature(&signatures, function, expected)
                .unwrap_or_else(|error| panic!("{error}"));
            check_bracket_public(crates_dir, bracket.crate_dir, function);
        }
        let begin = parse_fn_signature(&format!(
            "{} {{",
            bracket.begin_signature.replacen("<'a>", "", 1)
        ))
        .expect("bracket begin signature parses");
        let target = lower_bracket_param(&begin.params[1], "return std::ptr::null_mut();");
        let clear = lower_bracket_param(&begin.params[2], "return std::ptr::null_mut();");
        output.push_str(&render_pass_bracket::generate_bracket_support(
            bracket, &target, &clear,
        ));
        for name in [bracket.ffi_begin, bracket.ffi_end, bracket.ffi_free] {
            assert!(
                seen_names.insert(name.to_string()),
                "{name} collides with an existing FFI symbol"
            );
        }
        report.push(format!(
            "{} / {} / {} = {}::{}..{} over {}",
            bracket.ffi_begin,
            bracket.ffi_end,
            bracket.ffi_free,
            bracket.crate_dir,
            bracket.begin,
            bracket.end,
            bracket.handle
        ));
        for consumer in bracket.consumers {
            let signatures = collect_bracket_crate_signatures(crates_dir, consumer.crate_dir);
            render_pass_bracket::check_bracket_signature(
                &signatures,
                consumer.function,
                consumer.signature,
            )
            .unwrap_or_else(|error| panic!("{error}"));
            check_bracket_public(crates_dir, consumer.crate_dir, consumer.function);
            let func = parse_fn_signature(&format!("{} {{", consumer.signature))
                .expect("bracket consumer signature parses");
            let params: Vec<_> = func.params[1..]
                .iter()
                .map(|param| lower_bracket_param(param, "return false;"))
                .collect();
            output.push_str(&render_pass_bracket::generate_bracket_consumer(
                bracket, consumer, &params,
            ));
            assert!(
                seen_names.insert(consumer.ffi_name.to_string()),
                "{} collides with an existing FFI symbol",
                consumer.ffi_name
            );
            report.push(format!(
                "{} = {}::{} over {}",
                consumer.ffi_name, consumer.crate_dir, consumer.function, bracket.handle
            ));
        }
        render_pass_bracket::check_bracket_free_link(&output, bracket)
            .unwrap_or_else(|error| panic!("{error}"));
    }
    return DeclaredOutput {
        output,
        report,
        generated: Vec::new(),
        boxed_types: BTreeSet::new(),
    };
}

// Every top-level `pub fn` signature in a crate's non-test source files.
fn collect_bracket_crate_signatures(crates_dir: &Path, crate_dir: &str) -> Vec<String> {
    let src_dir = crates_dir.join(crate_dir).join("src");
    emit_cargo_directive(&format!("rerun-if-changed={}", src_dir.display()));
    let mut files: Vec<_> = fs::read_dir(&src_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "rs") && root_census::is_library_path(path)
        })
        .collect();
    files.sort();
    let mut signatures = Vec::new();
    for path in files {
        signatures.extend(collect_pub_fn_signatures(
            &root_census::read_source_text(&path).unwrap(),
        ));
    }
    return signatures;
}

// A bracket function must be TypeScript-public in its crate, like any generated wrapper.
fn check_bracket_public(crates_dir: &Path, crate_dir: &str, function: &str) {
    let ts_exports = collect_ts_exports(&crates_dir.join(crate_dir).join("src"));
    assert!(
        ts_exports
            .public
            .contains(&public_perimeter::get_export_key(function)),
        "borrow-erased bracket function {function} must be TypeScript-public in {crate_dir}"
    );
}

// One non-handle bracket parameter through the ordinary parameter lowering. A pointer lowered from
// an `Option` may be NULL; every other pointer is required. A binding that rejects its handle (a
// node handle without the required view) returns `invalid_return`, the wrapper's failure result.
fn lower_bracket_param(param: &Param, invalid_return: &str) -> render_pass_bracket::LoweredParam {
    let mapped = map_param_to_ffi(&param.name, &param.ty).unwrap_or_else(|| {
        panic!(
            "borrow-erased bracket parameter {}: {} must lower ordinarily",
            param.name, param.ty
        )
    });
    let optional = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(param.ty.trim())))
        .starts_with("Option<");
    let mut required = Vec::new();
    let mut nullable = Vec::new();
    for (name, ty) in &mapped.ffi_params {
        if ty.starts_with('*') {
            if optional {
                nullable.push(name.clone());
            } else {
                required.push(name.clone());
            }
        }
    }
    let bindings = mapped
        .bindings
        .iter()
        .map(|binding| binding.replace(INVALID_NODE_RETURN, invalid_return))
        .collect();
    return render_pass_bracket::LoweredParam {
        ffi_params: mapped.ffi_params,
        bindings,
        call_expr: mapped.call_expr,
        required,
        nullable,
    };
}

// Reads the entry's generic signature from its crate and substitutes each bound type parameter,
// producing the concrete signature the ordinary generator lowers. The declared bindings must be
// exactly the function's type parameters, so an instantiation can never leave one unbound.
fn instantiate_generic_fn(crates_dir: &Path, entry: &Instantiation) -> ParsedFn {
    let src_dir = crates_dir.join(&entry.crate_dir).join("src");
    let prefix = format!("pub fn {}<", entry.function);
    let mut matches = Vec::new();
    let mut files: Vec<_> = fs::read_dir(&src_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "rs") && root_census::is_library_path(path)
        })
        .collect();
    files.sort();
    for path in files {
        let content = root_census::read_source_text(&path).unwrap();
        matches.extend(
            collect_pub_fn_signatures(&content)
                .into_iter()
                .filter(|sig| sig.trim().starts_with(&prefix)),
        );
    }
    assert_eq!(
        matches.len(),
        1,
        "{} must name exactly one generic `{}` in {}",
        entry.ffi_name,
        entry.function,
        entry.crate_dir
    );
    let sig = matches.remove(0);
    let after_name = &sig.trim()[prefix.len() - 1..];
    let params_start = after_name.find('(').unwrap();
    let generics_end = after_name[..params_start].rfind('>').unwrap();
    let declared: Vec<&str> = after_name[1..generics_end]
        .split(',')
        .map(|generic| generic.split(':').next().unwrap().trim())
        .filter(|generic| !generic.starts_with('\''))
        .collect();
    let bound: Vec<&str> = entry
        .type_args
        .iter()
        .map(|(param, _)| param.as_str())
        .collect();
    assert_eq!(
        declared, bound,
        "{} must bind exactly the type parameters of {}",
        entry.ffi_name, entry.function
    );
    let mut rest = after_name[params_start..].to_string();
    for (param, concrete) in &entry.type_args {
        rest = replace_type_parameter(&rest, param, concrete);
    }
    if let Some(snapshot) = get_snapshot_return(&entry.function) {
        assert_eq!(
            rest.matches(snapshot.borrowed_return).count(),
            1,
            "{} must return {} to cross as a snapshot",
            entry.ffi_name,
            snapshot.borrowed_return
        );
        rest = rest.replace(snapshot.borrowed_return, snapshot.owned_return);
    }
    let concrete_sig = format!("pub fn {}{rest}", entry.function);
    let mut func = parse_fn_signature(&concrete_sig)
        .unwrap_or_else(|| panic!("{} must parse once instantiated", entry.ffi_name));
    let ts_exports = collect_ts_exports(&src_dir);
    func.lacks_public_export = !ts_exports
        .public
        .contains(&public_perimeter::get_export_key(&func.name));
    assert!(
        !func.lacks_public_export,
        "{} must instantiate a TypeScript-public function",
        entry.ffi_name
    );
    return func;
}

// Replaces whole-identifier occurrences of a type parameter, leaving longer identifiers intact.
fn replace_type_parameter(text: &str, param: &str, concrete: &str) -> String {
    let mut out = String::new();
    let mut identifier = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() || c == '_' {
            identifier.push(c);
            continue;
        }
        if !identifier.is_empty() {
            out.push_str(if identifier == param {
                concrete
            } else {
                &identifier
            });
            identifier.clear();
        }
        out.push(c);
    }
    out.pop();
    return out;
}

fn parse_fn_signature(sig: &str) -> Option<ParsedFn> {
    let sig = sig.trim();
    let (after_pub_fn, is_async) = if let Some(signature) = sig.strip_prefix("pub fn ") {
        (signature, false)
    } else {
        (sig.strip_prefix("pub async fn ")?, true)
    };

    let name_end = after_pub_fn.find(|c: char| c == '(' || c == '<')?;
    let name = after_pub_fn[..name_end].trim().to_string();

    if after_pub_fn.as_bytes().get(name_end) == Some(&b'<') {
        let params_start = after_pub_fn.find('(')?;
        let generic_end = after_pub_fn[..params_start].rfind('>')?;
        let generics = &after_pub_fn[name_end + 1..generic_end];
        // Lifetime-only generics do not change the ABI after references are lowered. Type and
        // const generics still require explicit monomorphization and remain outside this scanner.
        if generics
            .split(',')
            .map(str::trim)
            .any(|generic| generic.is_empty() || !generic.starts_with('\''))
        {
            return None;
        }
    }

    let params_start = after_pub_fn.find('(')?;
    let params_end = find_matching_paren(after_pub_fn, params_start)?;
    let params_str = &after_pub_fn[params_start + 1..params_end];

    let params = parse_params(params_str)?;

    let after_params = after_pub_fn[params_end + 1..].trim();
    let ret = if after_params.starts_with("->") {
        let ret_str = after_params[2..].trim();
        let ret_end = ret_str.find('{').unwrap_or(ret_str.len());
        let ret_type = ret_str[..ret_end].trim().to_string();
        if ret_type.is_empty() {
            None
        } else {
            Some(ret_type)
        }
    } else {
        None
    };
    let (ret, ret_sentinel) = if is_async {
        // An `out: &mut T` written by a unit-result future round-trips through the completion:
        // the output names that out type alongside the declared result.
        let out_ty = params
            .iter()
            .find(|param| param.name == "out")
            .and_then(|param| param.ty.trim().strip_prefix("&mut "))
            .map(|inner| inner.trim().to_string());
        let ret = match (out_ty, ret) {
            (Some(out_ty), Some(output)) if is_async_unit_output(&output) => {
                Some(format!("{ASYNC_OUT_MARKER}<{out_ty}, {output}>"))
            }
            (_, ret) => ret,
        };
        (ret.map(|output| format!("{ASYNC_FN_OUTPUT}<{output}>")), "")
    } else {
        lower_result_return(ret)
    };

    Some(ParsedFn {
        name,
        params,
        ret,
        ret_sentinel,
        is_async,
        sdk_contract_export: false,
        sdk_contract_module: None,
        lacks_public_export: false,
        state_seam: false,
        root_state_seam: false,
        canonical_wrap: None,
        value_seam: None,
    })
    .map(normalize_canonical_return)
}

// Lowers a `Result<T, String>` return to the sentinel C reads: `T` as `Option<T>` (an `Option`
// payload is flattened), `()` as `bool`. The error text has no C carrier; the sentinel is the
// whole answer. Any other return passes through with an empty call suffix.
fn lower_result_return(ret: Option<String>) -> (Option<String>, &'static str) {
    let Some(ty) = ret.as_deref() else {
        return (ret, "");
    };
    let Some(ok) = ty
        .strip_prefix("Result<")
        .and_then(|rest| return rest.strip_suffix(", String>"))
    else {
        return (ret, "");
    };
    let ok = ok.trim();
    if ok == "()" {
        return (Some("bool".to_string()), ".is_ok()");
    }
    if ok.starts_with("Option<") {
        return (Some(ok.to_string()), ".ok().flatten()");
    }
    return (Some(format!("Option<{ok}>")), ".ok()");
}

fn find_matching_paren(s: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in s[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i);
                }
            }
            _ => {}
        }
    }
    None
}

fn parse_params(params_str: &str) -> Option<Vec<Param>> {
    let params_str = params_str.trim();
    if params_str.is_empty() {
        return Some(Vec::new());
    }

    let mut params = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let bytes = params_str.as_bytes();

    for i in 0..bytes.len() {
        match bytes[i] {
            b'<' | b'(' | b'[' => depth += 1,
            b'>' if i > 0 && bytes[i - 1] == b'-' => {} // `->` arrow, not bracket
            b'>' | b')' | b']' => depth -= 1,
            b',' if depth == 0 => {
                if let Some(p) = parse_single_param(&params_str[start..i]) {
                    params.push(p);
                } else {
                    return None;
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    if let Some(p) = parse_single_param(&params_str[start..]) {
        params.push(p);
    } else if !params_str[start..].trim().is_empty() {
        return None;
    }

    Some(params)
}

fn parse_single_param(param: &str) -> Option<Param> {
    let param = param.trim();
    if param.is_empty() {
        return None;
    }
    let colon = param.find(':')?;
    let mut name = param[..colon].trim().to_string();
    if let Some(rest) = name.strip_prefix("mut ") {
        name = rest.to_string();
    }
    let ty = param[colon + 1..].trim().to_string();
    Some(Param { name, ty })
}

// A TypeScript-public Rust constant or static and the shape its value crosses C in.
struct ConstantValue {
    name: String,
    ty: String,
    path: String,
    shape: ConstantShape,
}

// How a public value crosses C. A scalar, checked enum or text is returned by value; a shared `Ref`
// handle as a new owned handle; a named record, capability or `Arc` payload as a pointer borrowed for
// the process's lifetime; a list as a length and an indexed element of one of those shapes.
#[derive(Clone)]
enum ConstantShape {
    Value,
    SharedRef(String),
    Borrowed(BorrowedValue),
    List(ListElement),
    // A function pointer crossing as an owned value of the one callable alias with its signature.
    FunctionValue(function_values::FunctionValueAlias),
    // A `KindMap<V>` static: its kinds in insertion order, each with its value.
    KindTable(PairField),
}

// A borrowed value: its qualified type, the expression of a `&'static` to it, and whether the value
// is a `const` item, which has no address of its own until a static holds a copy.
#[derive(Clone)]
struct BorrowedValue {
    ty: String,
    deref: usize,
    is_const: bool,
}

#[derive(Clone)]
enum ListElement {
    Text,
    Scalar(String),
    SharedRef(String),
    Borrowed { ty: String, deref: usize },
    // A shared closure, by the crate alias C holds it as: always a caller-owned copy.
    Callable(String),
    // A plain function C invokes in place with its arguments.
    Call(Vec<CallParam>),
    // A value-namespace entry `(key, value)`: each field text, a scalar, a checked enum's
    // discriminant, or (for the value) a named record.
    Pair { key: PairField, value: PairField },
    // A fixed-size scalar array, written whole through an out pointer.
    ScalarArray(String, usize),
}

// One argument of a callable value: a reference to a named record, crossing as a pointer.
#[derive(Clone)]
struct CallParam {
    ty: String,
    mutable: bool,
}

#[derive(Clone)]
enum PairField {
    Text,
    Scalar(String),
    Enum(String),
    Record(String),
}

// Every TypeScript-public `pub const` or `pub static` of a scanned crate whose value crosses C: a
// scalar, a checked unit enum (as u32) or text by value; a `Ref<T>` handle, a named record or
// capability, an `Arc<T>` payload, or a list of any of those through the shapes above. Lazy statics
// are read through their `LazyLock`. Function pointers, tuples and generic values stay with their
// own lowerings. Each value is read through the SDK module that re-exports it.
fn collect_constant_values(src_dir: &Path) -> Vec<ConstantValue> {
    let lib_path = src_dir.join("lib.rs");
    if !lib_path.exists() {
        return Vec::new();
    }
    let ts_public = collect_ts_exports(src_dir).public;
    let value_names = |module: &Path| {
        let exports = root_census::collect_module_exports(src_dir, module);
        return exports
            .constants
            .union(&exports.types)
            .cloned()
            .collect::<BTreeSet<_>>();
    };
    let root_names = value_names(&lib_path);
    let contract_path = src_dir.join("contract.rs");
    let contract_names = if contract_path.exists() {
        value_names(&contract_path)
    } else {
        BTreeSet::new()
    };
    let module = package_module_name(src_dir);
    let mut entries: Vec<_> = fs::read_dir(src_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| root_census::is_library_path(&e.path()))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    let mut files = Vec::new();
    let mut aliases: BTreeMap<String, syn::Type> = BTreeMap::new();
    for entry in entries {
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname == "contract.rs" || fname == "lib.rs" {
            continue;
        }
        let content = root_census::read_source_text(entry.path()).unwrap();
        let Ok(file) = root_census::parse_rust_source(&content) else {
            continue;
        };
        for item in &file.items {
            if let syn::Item::Type(alias) = item
                && matches!(alias.vis, syn::Visibility::Public(_))
                && alias.generics.params.is_empty()
            {
                aliases.insert(alias.ident.to_string(), (*alias.ty).clone());
            }
        }
        files.push(file);
    }
    let mut out = Vec::new();
    for file in &files {
        for item in &file.items {
            let (vis, ident, item_ty, is_const) = match item {
                syn::Item::Const(constant) => (&constant.vis, &constant.ident, &*constant.ty, true),
                syn::Item::Static(value) => (&value.vis, &value.ident, &*value.ty, false),
                _ => continue,
            };
            if !matches!(vis, syn::Visibility::Public(_)) {
                continue;
            }
            let name = ident.to_string();
            if !ts_public.contains(&public_perimeter::get_export_key(&name)) {
                continue;
            }
            let path = if root_names.contains(&name) {
                format!("flight_sdk::{module}::{name}")
            } else if contract_names.contains(&name) {
                format!("flight_sdk::{module}::contract::{name}")
            } else {
                continue;
            };
            let ty = normalize_token_type(&item_ty.to_token_stream().to_string())
                .replace("&'static str", "&str");
            let shape = if is_scalar(&ty) || ty == "&str" || is_known_enum(&ty) {
                ConstantShape::Value
            } else {
                match get_constant_shape(item_ty, is_const, &aliases) {
                    Some(shape) => shape,
                    None => continue,
                }
            };
            out.push(ConstantValue {
                name,
                ty,
                path,
                shape,
            });
        }
    }
    return out;
}

// The shape a composite public value crosses C in, or None when it has no projection here.
fn get_constant_shape(
    ty: &syn::Type,
    is_const: bool,
    aliases: &BTreeMap<String, syn::Type>,
) -> Option<ConstantShape> {
    let (inner, lazy) = match get_single_generic(ty, "LazyLock") {
        Some(inner) => (inner, true),
        None => (ty.clone(), false),
    };
    let inner = resolve_constant_alias(&inner, aliases);
    if let syn::Type::BareFn(function) = &inner {
        let params: Vec<String> = function
            .inputs
            .iter()
            .map(|input| return input.ty.to_token_stream().to_string())
            .collect();
        let ret = match &function.output {
            syn::ReturnType::Default => None,
            syn::ReturnType::Type(_, ty) => Some(ty.to_token_stream().to_string()),
        };
        let alias = function_values::find_function_value_alias(
            FUNCTION_VALUE_ALIASES.get()?,
            &params,
            ret.as_deref(),
        )?;
        return Some(ConstantShape::FunctionValue(alias.clone()));
    }
    // A kind table is read in its insertion order; a record value is lent only from a static.
    if let Some(value) = get_single_generic(&inner, "KindMap") {
        let value = get_pair_field(&value, aliases)?;
        if is_const && matches!(value, PairField::Record(_)) {
            return None;
        }
        return Some(ConstantShape::KindTable(value));
    }
    if let Some(element) = get_list_element_type(&inner) {
        // A list of a const item has no address to lend, so only text and scalars cross by copy.
        let resolved = resolve_constant_alias(&element, aliases);
        let element = match get_callable_alias(&element, aliases) {
            Some(alias) => ListElement::Callable(qualify_type(&alias)),
            None => match get_call_params(&resolved) {
                Some(params) => ListElement::Call(params),
                // A const array has no address of its own; a static, or a const `&[..]`, does.
                None => get_list_element(
                    &resolved,
                    aliases,
                    !is_const || matches!(inner, syn::Type::Reference(_)),
                )?,
            },
        };
        if is_const
            && matches!(
                element,
                ListElement::Borrowed { .. } | ListElement::Callable(_) | ListElement::Call(_)
            )
        {
            return None;
        }
        return Some(ConstantShape::List(element));
    }
    if let Some(target) = get_single_generic(&inner, "Ref") {
        return Some(ConstantShape::SharedRef(get_plain_type_name(&target)?));
    }
    if let Some(target) = get_single_generic(&inner, "Arc") {
        return Some(ConstantShape::Borrowed(BorrowedValue {
            ty: qualify_type(&get_plain_type_name(&target)?),
            deref: usize::from(lazy) + 1,
            is_const,
        }));
    }
    let name = get_plain_type_name(&inner)?;
    if is_known_enum(&name) || is_scalar(&name) {
        return None;
    }
    return Some(ConstantShape::Borrowed(BorrowedValue {
        ty: qualify_type(&name),
        deref: usize::from(lazy),
        is_const,
    }));
}

fn get_list_element(
    element: &syn::Type,
    aliases: &BTreeMap<String, syn::Type>,
    addressable: bool,
) -> Option<ListElement> {
    if let syn::Type::Tuple(tuple) = element {
        let mut fields = tuple.elems.iter();
        let (Some(key), Some(value), None) = (fields.next(), fields.next(), fields.next()) else {
            return None;
        };
        let key = get_pair_field(key, aliases)?;
        let value = get_pair_field(value, aliases)?;
        if matches!(key, PairField::Record(_))
            || (matches!(value, PairField::Record(_)) && !addressable)
        {
            return None;
        }
        return Some(ListElement::Pair { key, value });
    }
    if let syn::Type::Array(array) = element {
        let scalar = normalize_token_type(&array.elem.to_token_stream().to_string());
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Int(length),
            ..
        }) = &array.len
        else {
            return None;
        };
        if !is_scalar(&scalar) {
            return None;
        }
        return Some(ListElement::ScalarArray(
            scalar,
            length.base10_parse().ok()?,
        ));
    }
    let text = normalize_token_type(&element.to_token_stream().to_string())
        .replace("&'static str", "&str");
    if text == "&str" {
        return Some(ListElement::Text);
    }
    if is_scalar(&text) {
        return Some(ListElement::Scalar(text));
    }
    if let Some(target) = get_single_generic(element, "Ref") {
        return Some(ListElement::SharedRef(get_plain_type_name(&target)?));
    }
    if let Some(target) = get_single_generic(element, "Arc") {
        return Some(ListElement::Borrowed {
            ty: qualify_type(&get_plain_type_name(&target)?),
            deref: 1,
        });
    }
    let name = get_plain_type_name(element)?;
    if is_known_enum(&name) {
        return None;
    }
    return Some(ListElement::Borrowed {
        ty: qualify_type(&name),
        deref: 0,
    });
}

// One field of a value-namespace entry, resolving a crate scalar alias such as `AppearanceFlags`.
fn get_pair_field(field: &syn::Type, aliases: &BTreeMap<String, syn::Type>) -> Option<PairField> {
    // A function alias is itself the carrier C holds, as for a closure list element.
    if let Some(name) = get_plain_type_name(field)
        && aliases
            .get(&name)
            .is_some_and(|target| matches!(target, syn::Type::BareFn(_)))
    {
        return Some(PairField::Record(qualify_type(&name)));
    }
    let resolved = resolve_constant_alias(field, aliases);
    let text = normalize_token_type(&resolved.to_token_stream().to_string())
        .replace("&'static str", "&str");
    if text == "&str" {
        return Some(PairField::Text);
    }
    if is_scalar(&text) {
        return Some(PairField::Scalar(text));
    }
    if is_known_enum(&text) || is_field_enum(&text) {
        return Some(PairField::Enum(text));
    }
    let name = get_plain_type_name(&resolved)?;
    return Some(PairField::Record(qualify_type(&name)));
}

// The element type of a `Vec<E>`, `[E; N]` or `&[E]`.
fn get_list_element_type(ty: &syn::Type) -> Option<syn::Type> {
    match ty {
        syn::Type::Array(array) => return Some((*array.elem).clone()),
        syn::Type::Reference(reference) => {
            if let syn::Type::Slice(slice) = &*reference.elem {
                return Some((*slice.elem).clone());
            }
            return None;
        }
        _ => return get_single_generic(ty, "Vec"),
    }
}

// The one type argument of `Wrapper<T>` (by last path segment), or None.
fn get_single_generic(ty: &syn::Type, wrapper: &str) -> Option<syn::Type> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    let last = path.path.segments.last()?;
    if last.ident != wrapper {
        return None;
    }
    let syn::PathArguments::AngleBracketed(arguments) = &last.arguments else {
        return None;
    };
    if arguments.args.len() != 1 {
        return None;
    }
    let syn::GenericArgument::Type(inner) = arguments.args.first()? else {
        return None;
    };
    return Some(inner.clone());
}

// A bare type name with no generic arguments or lifetimes, such as `Awd2BlockHandler`.
fn get_plain_type_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    if path.qself.is_some() || path.path.segments.len() != 1 {
        return None;
    }
    let segment = path.path.segments.first()?;
    if !matches!(segment.arguments, syn::PathArguments::None) {
        return None;
    }
    return Some(segment.ident.to_string());
}

// The arguments of a plain `fn(&A, &mut B)` returning nothing, each a reference to a named record.
fn get_call_params(ty: &syn::Type) -> Option<Vec<CallParam>> {
    let syn::Type::BareFn(function) = ty else {
        return None;
    };
    if !matches!(function.output, syn::ReturnType::Default) || function.variadic.is_some() {
        return None;
    }
    let mut params: Vec<CallParam> = Vec::new();
    for input in &function.inputs {
        let syn::Type::Reference(reference) = &input.ty else {
            return None;
        };
        params.push(CallParam {
            ty: qualify_type(&get_plain_type_name(&reference.elem)?),
            mutable: reference.mutability.is_some(),
        });
    }
    // C could pass one record for two parameters of a type, and a `&mut` beside any other borrow
    // of the same record is undefined behavior, so such a signature has no call projection.
    for (index, param) in params.iter().enumerate() {
        if params[index + 1..]
            .iter()
            .any(|other| other.ty == param.ty && (other.mutable || param.mutable))
        {
            return None;
        }
    }
    return Some(params);
}

// A crate-local alias naming a shared closure, `pub type Name = Arc<dyn Fn(..)>`: the alias itself is
// the carrier C holds, so it is never resolved through to the closure.
fn get_callable_alias(ty: &syn::Type, aliases: &BTreeMap<String, syn::Type>) -> Option<String> {
    let name = get_plain_type_name(ty)?;
    let target = aliases.get(&name)?;
    let inner = get_single_generic(target, "Arc")?;
    return matches!(inner, syn::Type::TraitObject(_)).then_some(name);
}

// A crate-local `pub type Name = T` resolved one level, so `SwfTagHandlerRef` reads as its `Arc`.
fn resolve_constant_alias(ty: &syn::Type, aliases: &BTreeMap<String, syn::Type>) -> syn::Type {
    return get_plain_type_name(ty)
        .and_then(|name| aliases.get(&name).cloned())
        .unwrap_or_else(|| ty.clone());
}

// The C symbols one public value projects to, given its base name: one accessor, or for a list a
// length and an indexed element.
fn get_constant_value_symbols(constant: &ConstantValue, base: &str) -> Vec<String> {
    return match constant.shape {
        ConstantShape::KindTable(_) | ConstantShape::List(ListElement::Pair { .. }) => vec![
            format!("{base}_len"),
            format!("{base}_key_at"),
            format!("{base}_value_at"),
        ],
        ConstantShape::List(ListElement::Call(_)) => vec![
            format!("{base}_len"),
            format!("{}_at", base.replacen("flight_get_", "flight_call_", 1)),
        ],
        ConstantShape::List(_) => vec![format!("{base}_len"), format!("{base}_at")],
        _ => vec![base.to_string()],
    };
}

// The `flight_free_*_ref` release of a shared `Ref<T>` handle.
fn get_shared_ref_free(target: &str) -> String {
    return format!(
        "flight_free_{}",
        boxed_free_suffix(&format!("flight_sdk::Ref<{}>", qualify_type(target)))
    );
}

// The record types an emitted value accessor lends as `*const T` borrowed for the process.
fn get_lent_constant_types(accessor: &str) -> Vec<String> {
    let mut lent = Vec::new();
    let mut lending = false;
    for line in accessor.lines() {
        if line.contains("flight-ffi ownership|borrowed|the process remains alive") {
            lending = true;
            continue;
        }
        if lending && let Some((_, ty)) = line.split_once(") -> *const ") {
            lent.push(ty.trim_end_matches(" {").trim().to_string());
            lending = false;
        }
    }
    return lent;
}

// The `Ref<T>` carriers the projected values hand out, so the shared free section releases them.
fn get_constant_value_boxed_types(constant: &ConstantValue) -> Option<String> {
    return match &constant.shape {
        ConstantShape::SharedRef(target) | ConstantShape::List(ListElement::SharedRef(target)) => {
            Some(format!("flight_sdk::Ref<{}>", qualify_type(target)))
        }
        _ => None,
    };
}

// The `_key_at` or `_value_at` accessor of a value-namespace table: text as an owned copy, a scalar
// or discriminant through an out pointer, and a record as a caller-owned copy or a lent element.
fn generate_pair_field_accessor(
    name: &str,
    ffi_name: &str,
    role: &str,
    source: &str,
    value: &str,
    field: &PairField,
    is_owned: &dyn Fn(&str) -> bool,
) -> String {
    return match field {
        PairField::Text => format!(
            "#[doc = \"flight-ffi contract|Returns an owned copy of the {role} of the {name} entry at index, freed with flight_free_string. An index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_{role}_at(index: usize) -> *mut std::ffi::c_char {{\n    let Some(entry) = {source} else {{\n        return std::ptr::null_mut();\n    }};\n    return std::ffi::CString::new({value}).unwrap_or_default().into_raw();\n}}\n"
        ),
        PairField::Scalar(scalar) => format!(
            "#[doc = \"flight-ffi contract|Writes the {role} of the {name} entry at index through out and returns true. An index past the end, or NULL out, returns false and writes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_{role}_at(index: usize, out: *mut {scalar}) -> bool {{\n    let Some(entry) = {source} else {{\n        return false;\n    }};\n    if out.is_null() {{\n        return false;\n    }}\n    unsafe {{ *out = {value}; }}\n    return true;\n}}\n"
        ),
        PairField::Enum(ty) => format!(
            "#[doc = \"flight-ffi contract|Writes the {ty} discriminant of the {role} of the {name} entry at index through out and returns true. An index past the end, or NULL out, returns false and writes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_{role}_at(index: usize, out: *mut u32) -> bool {{\n    let Some(entry) = {source} else {{\n        return false;\n    }};\n    if out.is_null() {{\n        return false;\n    }}\n    unsafe {{ *out = {value} as u32; }}\n    return true;\n}}\n"
        ),
        PairField::Record(qualified) if is_owned(qualified) => {
            let free = format!("flight_free_{}", boxed_free_suffix(qualified));
            format!(
                "#[doc = \"flight-ffi contract|Returns a caller-owned copy of the {role} of the {name} entry at index; the caller frees it with {free}. An index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_{role}_at(index: usize) -> *mut {qualified} {{\n    let Some(entry) = {source} else {{\n        return std::ptr::null_mut();\n    }};\n    let value: {qualified} = Clone::clone(&{value});\n    return Box::into_raw(Box::new(value));\n}}\n"
            )
        }
        PairField::Record(qualified) => format!(
            "#[doc = \"flight-ffi contract|Borrows the {role} of the {name} entry at index, which lives as long as the process. C never frees it; an index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|borrowed|the process remains alive\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_{role}_at(index: usize) -> *const {qualified} {{\n    let Some(entry) = {source} else {{\n        return std::ptr::null();\n    }};\n    let value: &'static {qualified} = &{value};\n    return std::ptr::from_ref(value);\n}}\n"
        ),
    };
}

// The accessors of one public value: scalars as themselves, checked enums as u32, text as an owned
// copy the caller releases with `flight_free_string`, a `Ref` as a new owned handle, a record or
// payload as a pointer borrowed for the process, and a list as `_len` and `_at`.
fn generate_constant_value_accessor(
    constant: &ConstantValue,
    ffi_name: &str,
    is_owned: &dyn Fn(&str) -> bool,
) -> String {
    let ConstantValue {
        name,
        ty,
        path,
        shape,
    } = constant;
    match shape {
        ConstantShape::Value => {}
        ConstantShape::KindTable(value) => {
            // The kinds are read through `key_order`, the insertion order TypeScript's Map keeps.
            let source = format!(
                "{path}.key_order.get(index).and_then(|kind| return {path}.entries.get_key_value(kind))"
            );
            return format!(
                "#[doc = \"flight-ffi contract|Returns the number of kinds in the {name} table.\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_len() -> usize {{\n    return {path}.key_order.len();\n}}\n{}{}",
                generate_pair_field_accessor(
                    name,
                    ffi_name,
                    "key",
                    &source,
                    "entry.0.as_str()",
                    &PairField::Text,
                    is_owned
                ),
                generate_pair_field_accessor(
                    name,
                    ffi_name,
                    "value",
                    &source,
                    "(*entry.1)",
                    value,
                    is_owned
                )
            );
        }
        ConstantShape::FunctionValue(alias) => {
            let qualified = qualify_type(&alias.name);
            let free = format!("flight_free_{}", boxed_free_suffix(&qualified));
            let value = function_values::get_function_value_expression(alias, path);
            return format!(
                "#[doc = \"flight-ffi contract|Returns a new owned {} holding the {name} function as a value; the caller frees it with {free}.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}() -> *mut {qualified} {{\n    let value: {qualified} = {value};\n    return Box::into_raw(Box::new(value));\n}}\n",
                alias.name
            );
        }
        ConstantShape::SharedRef(target) => {
            let qualified = qualify_type(target);
            let free = get_shared_ref_free(target);
            return format!(
                "#[doc = \"flight-ffi contract|Returns a new handle sharing the {name} {target} value; the caller frees it with {free}.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|flight_sdk::Ref<{qualified}>\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}() -> *mut std::ffi::c_void {{\n    let value: flight_sdk::Ref<{qualified}> = Clone::clone(&*{path});\n    return Box::into_raw(Box::new(value)) as *mut std::ffi::c_void;\n}}\n"
            );
        }
        ConstantShape::Borrowed(BorrowedValue {
            ty: qualified,
            deref,
            is_const,
        }) => {
            if is_owned(qualified) {
                let free = format!("flight_free_{}", boxed_free_suffix(qualified));
                let value = if *is_const {
                    format!("    let value: {qualified} = {path};\n")
                } else {
                    format!(
                        "    let value: {qualified} = Clone::clone(&{}{path});\n",
                        "*".repeat(*deref)
                    )
                };
                return format!(
                    "#[doc = \"flight-ffi contract|Returns a caller-owned copy of the {name} value; the caller frees it with {free}.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}() -> *mut {qualified} {{\n{value}    return Box::into_raw(Box::new(value));\n}}\n"
                );
            }
            let value = if *is_const {
                format!(
                    "    static VALUE: {qualified} = {path};\n    let value: &'static {qualified} = &VALUE;\n"
                )
            } else {
                format!(
                    "    let value: &'static {qualified} = &{}{path};\n",
                    "*".repeat(*deref)
                )
            };
            return format!(
                "#[doc = \"flight-ffi contract|Borrows the {name} value, which lives as long as the process. C never frees it.\"]\n#[doc = \"flight-ffi ownership|borrowed|the process remains alive\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}() -> *const {qualified} {{\n{value}    return std::ptr::from_ref(value);\n}}\n"
            );
        }
        ConstantShape::List(element) => {
            let len = format!(
                "#[doc = \"flight-ffi contract|Returns the number of elements of the {name} list.\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_len() -> usize {{\n    return {path}.len();\n}}\n"
            );
            let at = match element {
                ListElement::Pair { key, value } => format!(
                    "{}{}",
                    generate_pair_field_accessor(
                        name,
                        ffi_name,
                        "key",
                        &format!("{path}.get(index)"),
                        "entry.0",
                        key,
                        is_owned
                    ),
                    generate_pair_field_accessor(
                        name,
                        ffi_name,
                        "value",
                        &format!("{path}.get(index)"),
                        "entry.1",
                        value,
                        is_owned
                    )
                ),
                ListElement::ScalarArray(scalar, length) => format!(
                    "#[doc = \"flight-ffi contract|Writes the {length} {scalar} values of the {name} element at index through out, which must hold {length}, and returns true. An index past the end, or NULL out, returns false and writes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_at(index: usize, out: *mut {scalar}) -> bool {{\n    let Some(values) = {path}.get(index) else {{\n        return false;\n    }};\n    if out.is_null() {{\n        return false;\n    }}\n    unsafe {{ std::ptr::copy_nonoverlapping(values.as_ptr(), out, {length}) }};\n    return true;\n}}\n"
                ),
                ListElement::Text => format!(
                    "#[doc = \"flight-ffi contract|Returns an owned copy of the {name} element at index, freed with flight_free_string. An index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_at(index: usize) -> *mut std::ffi::c_char {{\n    let Some(text) = {path}.get(index) else {{\n        return std::ptr::null_mut();\n    }};\n    return std::ffi::CString::new(*text).unwrap_or_default().into_raw();\n}}\n"
                ),
                ListElement::Scalar(scalar) => format!(
                    "#[doc = \"flight-ffi contract|Writes the {name} element at index through out and returns true. An index past the end, or NULL out, returns false and writes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_at(index: usize, out: *mut {scalar}) -> bool {{\n    let Some(value) = {path}.get(index) else {{\n        return false;\n    }};\n    if out.is_null() {{\n        return false;\n    }}\n    unsafe {{ *out = *value; }}\n    return true;\n}}\n"
                ),
                ListElement::SharedRef(target) => {
                    let qualified = qualify_type(target);
                    let free = get_shared_ref_free(target);
                    format!(
                        "#[doc = \"flight-ffi contract|Returns a new handle sharing the {name} element at index; the caller frees it with {free}. An index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|flight_sdk::Ref<{qualified}>\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_at(index: usize) -> *mut std::ffi::c_void {{\n    let Some(element) = {path}.get(index) else {{\n        return std::ptr::null_mut();\n    }};\n    let value: flight_sdk::Ref<{qualified}> = Clone::clone(element);\n    return Box::into_raw(Box::new(value)) as *mut std::ffi::c_void;\n}}\n"
                    )
                }
                ListElement::Call(params) => {
                    let names: Vec<String> = params
                        .iter()
                        .enumerate()
                        .map(|(index, param)| {
                            let name =
                                to_snake_case(param.ty.rsplit("::").next().unwrap_or(&param.ty));
                            return if params[..index].iter().any(|other| other.ty == param.ty) {
                                format!("{name}_{index}")
                            } else {
                                name
                            };
                        })
                        .collect();
                    let signature = params
                        .iter()
                        .zip(&names)
                        .map(|(param, name)| {
                            let pointer = if param.mutable { "*mut" } else { "*const" };
                            return format!(", {name}: {pointer} {}", param.ty);
                        })
                        .collect::<String>();
                    let checks = names
                        .iter()
                        .map(|name| format!("{name}.is_null()"))
                        .collect::<Vec<_>>()
                        .join(" || ");
                    let arguments = params
                        .iter()
                        .zip(&names)
                        .map(|(param, name)| {
                            let borrow = if param.mutable { "&mut " } else { "&" };
                            return format!("unsafe {{ {borrow}*{name} }}");
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    let guard = if checks.is_empty() {
                        String::new()
                    } else {
                        format!("    if {checks} {{\n        return false;\n    }}\n")
                    };
                    let call = ffi_name.replacen("flight_get_", "flight_call_", 1);
                    format!(
                        "#[doc = \"flight-ffi contract|Invokes the {name} function at index with the given records and returns true. An index past the end, or a NULL record, returns false and invokes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {call}_at(index: usize{signature}) -> bool {{\n    let Some(function) = {path}.get(index) else {{\n        return false;\n    }};\n{guard}    function({arguments});\n    return true;\n}}\n"
                    )
                }
                ListElement::Callable(qualified) => {
                    let free = format!("flight_free_{}", boxed_free_suffix(qualified));
                    format!(
                        "#[doc = \"flight-ffi contract|Returns a caller-owned copy of the {name} element at index, sharing its closure; the caller frees it with {free}. An index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_at(index: usize) -> *mut {qualified} {{\n    let Some(element) = {path}.get(index) else {{\n        return std::ptr::null_mut();\n    }};\n    let value: {qualified} = Clone::clone(element);\n    return Box::into_raw(Box::new(value));\n}}\n"
                    )
                }
                ListElement::Borrowed {
                    ty: qualified,
                    deref,
                } if is_owned(qualified) => {
                    let free = format!("flight_free_{}", boxed_free_suffix(qualified));
                    format!(
                        "#[doc = \"flight-ffi contract|Returns a caller-owned copy of the {name} element at index; the caller frees it with {free}. An index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|owned-return|{free}|{qualified}\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_at(index: usize) -> *mut {qualified} {{\n    let Some(element) = {path}.get(index) else {{\n        return std::ptr::null_mut();\n    }};\n    let value: {qualified} = Clone::clone({}element);\n    return Box::into_raw(Box::new(value));\n}}\n",
                        if *deref == 0 {
                            String::new()
                        } else {
                            format!("&{}", "*".repeat(*deref))
                        }
                    )
                }
                ListElement::Borrowed {
                    ty: qualified,
                    deref,
                } => format!(
                    "#[doc = \"flight-ffi contract|Borrows the {name} element at index, which lives as long as the process. C never frees it; an index past the end returns NULL.\"]\n#[doc = \"flight-ffi ownership|borrowed|the process remains alive\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}_at(index: usize) -> *const {qualified} {{\n    let Some(element) = {path}.get(index) else {{\n        return std::ptr::null();\n    }};\n    let value: &'static {qualified} = {}element;\n    return std::ptr::from_ref(value);\n}}\n",
                    if *deref == 0 {
                        String::new()
                    } else {
                        format!("&{}", "*".repeat(*deref))
                    }
                ),
            };
            return format!("{len}{at}");
        }
    }
    if ty == "&str" {
        return format!(
            "#[doc = \"flight-ffi contract|Returns an owned copy of the {name} constant text; call flight_free_string when done.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}() -> *mut std::ffi::c_char {{\n    std::ffi::CString::new({path}).unwrap_or_default().into_raw()\n}}\n"
        );
    }
    if is_known_enum(ty) {
        return format!(
            "#[doc = \"flight-ffi contract|Returns the {name} constant as its {ty} u32 value.\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}() -> u32 {{\n    {path} as u32\n}}\n"
        );
    }
    return format!(
        "#[doc = \"flight-ffi contract|Returns the {name} constant.\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn {ffi_name}() -> {ty} {{\n    {path}\n}}\n"
    );
}

fn collect_pub_structs(src_dir: &Path) -> Vec<ParsedStruct> {
    let lib_path = src_dir.join("lib.rs");
    if !lib_path.exists() {
        return Vec::new();
    }

    let exported_types = collect_exported_type_names(&lib_path, src_dir);

    let mut structs = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(src_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path().extension().is_some_and(|ext| ext == "rs")
                && root_census::is_library_path(&e.path())
        })
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname == "contract.rs" || fname == "lib.rs" {
            continue;
        }
        let content = root_census::read_source_text(entry.path()).unwrap();
        let mut all_structs = Vec::new();
        parse_pub_structs(&content, &mut all_structs);
        for s in all_structs {
            if exported_types.contains(&s.name)
                || matches!(
                    s.name.as_str(),
                    "NodeFields" | "Node2DFields" | "Node3DFields"
                )
            {
                structs.push(s);
            }
        }
    }
    structs
}

fn collect_exported_type_names(lib_path: &Path, src_dir: &Path) -> BTreeSet<String> {
    return root_census::collect_module_exports(src_dir, lib_path).types;
}
fn collect_glob_type_names(file: &Path, src_dir: &Path, names: &mut BTreeSet<String>) {
    let content = match root_census::read_source_text(file) {
        Ok(c) => c,
        Err(_) => return,
    };
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with("pub use super::") && line.ends_with("::*;") {
            let inner = line
                .strip_prefix("pub use super::")
                .unwrap()
                .strip_suffix("::*;")
                .unwrap();
            let mod_file = src_dir.join(format!("{inner}.rs"));
            if mod_file.exists() {
                let mod_content = root_census::read_source_text(&mod_file).unwrap();
                let mut mod_structs = Vec::new();
                parse_pub_structs(&mod_content, &mut mod_structs);
                for s in mod_structs {
                    names.insert(s.name);
                }
            }
        }
        if line.starts_with("pub use super::") && !line.ends_with("::*;") {
            if let Some(name) = line.trim_end_matches(';').rsplit("::").next() {
                if name.chars().next().is_some_and(|c| c.is_uppercase()) {
                    names.insert(name.to_string());
                }
            }
        }
    }
}

fn parse_pub_structs(content: &str, out: &mut Vec<ParsedStruct>) {
    let Ok(file) = root_census::parse_rust_source(content) else {
        return;
    };
    for item in &file.items {
        let syn::Item::Struct(value) = item else {
            continue;
        };
        if !matches!(value.vis, syn::Visibility::Public(_)) || !value.generics.params.is_empty() {
            continue;
        }
        let syn::Fields::Named(named) = &value.fields else {
            continue;
        };
        let struct_name = value.ident.to_string();
        let fields = named
            .named
            .iter()
            .filter(|field| matches!(field.vis, syn::Visibility::Public(_)))
            .filter_map(|field| {
                let name = field.ident.as_ref()?.to_string();
                let ty = normalize_token_type(&field.ty.to_token_stream().to_string());
                (is_scalar(&ty)
                    || is_known_enum(&ty)
                    || is_field_enum(&ty)
                    || is_text_field_type(&ty)
                    || get_scalar_list_field_element(&ty).is_some()
                    || ty.starts_with("Option<")
                    || is_field_function_value_alias(&strip_crate_paths(&ty))
                    || is_text_node_data_special_field(&struct_name, &ty)
                    || is_bitmap_text_node_data_special_field(&struct_name, &ty)
                    || is_quad_batch_node_data_special_field(&struct_name, &ty)
                    || is_shape_node_data_special_field(&struct_name, &ty)
                    || is_scene2d_node_data_special_field(&struct_name, &ty)
                    || (TEXT_LIST_FIELD_RECORDS.contains(&struct_name.as_str())
                        && is_text_list_field(&ty)))
                .then_some(StructField { name, ty })
            })
            .collect();
        out.push(ParsedStruct {
            name: struct_name,
            fields,
        });
    }
}

// These text-node fields need discovery so the FlightNode accessors below can serve them, but
// their enums and owned carriers must never fall through to the ordinary raw-record ABI path.
fn is_text_node_data_special_field(struct_name: &str, ty: &str) -> bool {
    matches!(
        struct_name,
        "NativeTextData" | "RichTextData" | "TextLabelData"
    ) && (is_known_enum(ty)
        || simple_ref_inner(ty).as_deref() == Some("TextFormat")
        || ty == "Vec<TextFormatRange>")
}

fn is_shape_node_data_special_field(struct_name: &str, ty: &str) -> bool {
    if !matches!(
        struct_name,
        "ShapeData" | "MorphShapeData" | "Scale9ShapeData"
    ) {
        return false;
    }
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    matches!(
        resolved.as_str(),
        "ShapeScale9Grid" | "Vec<ShapeCommandToken>"
    ) || (!resolved.starts_with("Option<")
        && simple_ref_inner(&resolved)
            .is_some_and(|carrier| matches!(carrier.as_str(), "Path" | "ShapeBoundsState")))
}

fn is_bitmap_text_node_data_special_field(struct_name: &str, ty: &str) -> bool {
    struct_name == "BitmapTextData" && ty == "BitmapTextAlign"
}

fn is_quad_batch_node_data_special_field(struct_name: &str, ty: &str) -> bool {
    struct_name == "QuadBatchData" && ty == "QuadTransformType"
}

fn is_scene2d_node_data_special_field(struct_name: &str, ty: &str) -> bool {
    struct_name == "Scale9SpriteData" && ty == "Rectangle"
}

// A type's token text in source spelling: `Option < Vec < f32 > >` -> `Option<Vec<f32>>`.
fn normalize_token_type(tokens: &str) -> String {
    let mut out = String::new();
    for word in tokens.split_whitespace() {
        let joins = out.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '\'')
            && word.starts_with(|c: char| c.is_alphanumeric() || c == '_');
        if joins {
            out.push(' ');
        }
        out.push_str(word);
    }
    return out.replace(",", ", ");
}

fn parse_struct_field(line: &str) -> Option<StructField> {
    let line = line.trim().trim_end_matches(',');
    if !line.starts_with("pub ") {
        return None;
    }
    let after_pub = &line[4..];
    let colon = after_pub.find(':')?;
    let name = after_pub[..colon].trim().to_string();
    let ty = after_pub[colon + 1..].trim().to_string();
    if is_scalar(&ty) || ty.starts_with("Option<") {
        Some(StructField { name, ty })
    } else {
        None
    }
}

fn collect_host_capability_inventory(
    owner: &str,
    src_dir: &Path,
    crates_dir: &Path,
) -> Vec<HostCapabilityInventory> {
    let lib_path = src_dir.join("lib.rs");
    let public_types = if lib_path.exists() {
        collect_exported_type_names(&lib_path, src_dir)
    } else {
        BTreeSet::new()
    };
    let sources = collect_rust_source_files(src_dir);
    let mut aliases = BTreeMap::new();
    let mut parsed_files = Vec::new();
    for source in sources {
        let content = root_census::read_source_text(&source).unwrap();
        let file = root_census::parse_rust_source(&content)
            .unwrap_or_else(|error| panic!("failed to parse {}: {error}", source.display()));
        for item in &file.items {
            if let syn::Item::Type(alias) = item
                && alias.generics.params.is_empty()
            {
                aliases.insert(alias.ident.to_string(), (*alias.ty).clone());
            }
        }
        parsed_files.push((source, file));
    }

    let mut inventory = Vec::new();
    for (source, file) in parsed_files {
        for item in &file.items {
            let syn::Item::Struct(item) = item else {
                continue;
            };
            let name = item.ident.to_string();
            if !name.starts_with("Host") || !name.contains("Capabilit") {
                continue;
            }
            let fields = match item.fields.clone() {
                syn::Fields::Named(fields) => fields.named,
                syn::Fields::Unnamed(_) | syn::Fields::Unit => continue,
            };
            let fields = fields
                .into_iter()
                .filter_map(|field| {
                    let name = field.ident?.to_string();
                    let callback = get_host_capability_callback(&field.ty, &aliases, false, 0);
                    Some(HostCapabilityInventoryField {
                        name,
                        ty: rust_type_text(&field.ty),
                        callback,
                    })
                })
                .collect();
            inventory.push(HostCapabilityInventory {
                owner: owner.to_string(),
                source: source
                    .strip_prefix(crates_dir)
                    .unwrap_or(&source)
                    .to_path_buf(),
                public_reachable: public_types.contains(&name),
                name,
                fields,
            });
        }
    }
    inventory
}

// The sections of every enabled host feature, after checking that each lowers exactly its crate's
// public functions.
fn generate_host_sections(
    crates_dir: &Path,
) -> Vec<(&'static host_seam::HostFeature, host_seam::HostSection)> {
    let mut out = Vec::new();
    for feature in host_seam::HOST_FEATURES {
        if !is_cargo_feature_enabled(feature.feature_env) {
            continue;
        }
        let src_dir = crates_dir.join(feature.crate_dir).join("src");
        emit_cargo_directive(&format!("rerun-if-changed={}", src_dir.display()));
        let sources: Vec<String> = collect_rust_source_files(&src_dir)
            .iter()
            .map(|path| root_census::read_source_text(path).unwrap())
            .collect();
        let exports = host_seam::collect_host_exports(&sources);
        host_seam::check_host_scan_membership(feature, &exports)
            .unwrap_or_else(|error| panic!("{error}"));
        let mut section = host_seam::generate_host_section(feature);
        let tags: String = feature
            .token_names
            .iter()
            .map(|name| registry_tokens::family_tag_const(name))
            .collect();
        section.output = tags + &section.output;
        out.push((feature, section));
    }
    return out;
}

#[derive(Clone)]
struct HostSurfaceEnum {
    variants: Vec<(String, i32)>,
}

fn write_host_surface_metadata(
    out_dir: &Path,
    crates_dir: &Path,
    host_sections: &[(&host_seam::HostFeature, host_seam::HostSection)],
) {
    let mut output = String::from("flight-host-surface\t1\n");
    for (feature, section) in host_sections {
        let enums = collect_host_surface_enums(crates_dir, feature);
        let file = syn::parse_file(&section.output).unwrap_or_else(|error| {
            panic!(
                "failed to parse the generated {} host section for metadata: {error}",
                feature.feature
            )
        });
        let mut referenced_enums = BTreeSet::new();
        for item in &file.items {
            let syn::Item::Fn(function) = item else {
                continue;
            };
            if !matches!(function.vis, syn::Visibility::Public(_))
                || !host_function_has_section(function, feature.guard)
            {
                continue;
            }
            write_host_surface_function(
                &mut output,
                feature.guard,
                function,
                &enums,
                &mut referenced_enums,
            );
        }
        for name in referenced_enums {
            for (variant, value) in &enums[&name].variants {
                writeln!(
                    output,
                    "enum\t{}\t{name}\t{variant}\t{value}",
                    feature.guard
                )
                .unwrap();
            }
        }
    }
    fs::write(out_dir.join("flight_host_surface.tsv"), output).unwrap();
}

fn host_doc(attribute: &syn::Attribute) -> Option<String> {
    if !attribute.path().is_ident("doc") {
        return None;
    }
    let syn::Meta::NameValue(value) = &attribute.meta else {
        return None;
    };
    let syn::Expr::Lit(value) = &value.value else {
        return None;
    };
    let syn::Lit::Str(value) = &value.lit else {
        return None;
    };
    return Some(value.value());
}

fn host_function_has_section(function: &syn::ItemFn, guard: &str) -> bool {
    let expected = format!("{}{}", host_seam::SECTION_DOC_PREFIX, guard);
    return function
        .attrs
        .iter()
        .filter_map(host_doc)
        .any(|doc| doc == expected);
}

fn host_function_nullable_params(function: &syn::ItemFn) -> BTreeSet<String> {
    let mut nullable = BTreeSet::new();
    for doc in function.attrs.iter().filter_map(host_doc) {
        if let Some(names) = doc.strip_prefix("flight-ffi nullable|") {
            nullable.extend(names.split(',').map(str::trim).map(str::to_string));
        }
    }
    let symbol = function.sig.ident.to_string();
    let body = function.block.to_token_stream().to_string();
    for input in &function.sig.inputs {
        let syn::FnArg::Typed(input) = input else {
            continue;
        };
        let syn::Pat::Ident(pattern) = input.pat.as_ref() else {
            continue;
        };
        let name = get_binding_name(&pattern.ident.to_string());
        if matches!(input.ty.as_ref(), syn::Type::Ptr(_))
            && (symbol.starts_with("flight_free_")
                || symbol.starts_with("flight_destroy_")
                || (symbol.starts_with("flight_is_") && symbol.ends_with("_destroyed"))
                || body.contains(&format!("{name} . is_null"))
                || ((symbol.starts_with("flight_create_")
                    || symbol.starts_with("flight_explain_"))
                    && body.contains(&format!("{name} . as_ref"))))
        {
            nullable.insert(name);
        }
    }
    return nullable;
}

fn host_function_ownership(function: &syn::ItemFn) -> (String, String) {
    for doc in function.attrs.iter().filter_map(host_doc) {
        let Some(value) = doc.strip_prefix("flight-ffi ownership|") else {
            continue;
        };
        let fields: Vec<_> = value.split('|').collect();
        let ownership = fields.first().copied().unwrap_or_default().to_string();
        let ownership_type = if ownership == "owned-return" {
            fields.get(2).copied().unwrap_or_default().to_string()
        } else if ownership == "borrowed" {
            match &function.sig.output {
                syn::ReturnType::Type(_, ty) => match ty.as_ref() {
                    syn::Type::Ptr(pointer) => rust_type_text(&pointer.elem),
                    _ => rust_type_text(ty),
                },
                syn::ReturnType::Default => String::new(),
            }
        } else {
            String::new()
        };
        return (ownership, ownership_type);
    }
    return (String::new(), String::new());
}

fn host_return_is_nullable(function: &syn::ItemFn) -> bool {
    let syn::ReturnType::Type(_, ty) = &function.sig.output else {
        return false;
    };
    if !matches!(ty.as_ref(), syn::Type::Ptr(_)) {
        return false;
    }
    let body = function.block.to_token_stream().to_string();
    return body.contains("std :: ptr :: null (") || body.contains("std :: ptr :: null_mut (");
}

fn collect_host_surface_enums(
    crates_dir: &Path,
    feature: &host_seam::HostFeature,
) -> BTreeMap<String, HostSurfaceEnum> {
    let mut enums = BTreeMap::new();
    let src_dir = crates_dir.join(feature.crate_dir).join("src");
    for source in collect_rust_source_files(&src_dir) {
        let content = root_census::read_source_text(&source).unwrap();
        let file = root_census::parse_rust_source(&content)
            .unwrap_or_else(|error| panic!("failed to parse {}: {error}", source.display()));
        for item in &file.items {
            let syn::Item::Enum(item) = item else {
                continue;
            };
            if !matches!(item.vis, syn::Visibility::Public(_))
                || !item.attrs.iter().any(|attribute| {
                    return attribute.path().is_ident("repr")
                        && attribute
                            .to_token_stream()
                            .to_string()
                            .split(|character: char| !character.is_alphanumeric())
                            .any(|word| word == "u32");
                })
            {
                continue;
            }
            let mut next_value = 0i32;
            let mut variants = Vec::new();
            for variant in item.variants.clone() {
                assert!(
                    matches!(variant.fields, syn::Fields::Unit),
                    "{} must have unit variants to cross the host surface as u32",
                    item.ident
                );
                let value = match variant.discriminant {
                    Some((_, syn::Expr::Lit(expression))) => match expression.lit {
                        syn::Lit::Int(value) => value.base10_parse::<i32>().unwrap_or_else(|_| {
                            panic!(
                                "{}::{} has a non-i32 discriminant",
                                item.ident, variant.ident
                            )
                        }),
                        _ => panic!(
                            "{}::{} has a non-integer discriminant",
                            item.ident, variant.ident
                        ),
                    },
                    Some(_) => panic!(
                        "{}::{} needs a literal discriminant for host metadata",
                        item.ident, variant.ident
                    ),
                    None => next_value,
                };
                variants.push((variant.ident.to_string(), value));
                next_value = value.checked_add(1).unwrap_or_else(|| {
                    panic!(
                        "{}::{} overflows host enum metadata",
                        item.ident, variant.ident
                    )
                });
            }
            assert!(
                enums
                    .insert(item.ident.to_string(), HostSurfaceEnum { variants })
                    .is_none(),
                "{} defines duplicate host enum {}",
                feature.crate_dir,
                item.ident
            );
        }
    }
    return enums;
}

fn host_symbol_contains_enum(symbol: &str, enum_name: &str) -> bool {
    let symbol_words: Vec<_> = symbol.split('_').collect();
    let enum_stem = to_snake_case(enum_name);
    let enum_words: Vec<_> = enum_stem.split('_').collect();
    let mut next = 0usize;
    for word in symbol_words {
        if enum_words
            .get(next)
            .is_some_and(|expected| *expected == word)
        {
            next += 1;
        }
    }
    return next == enum_words.len();
}

fn host_value_enum(
    function: &syn::ItemFn,
    value_name: Option<&str>,
    ty: &syn::Type,
    enums: &BTreeMap<String, HostSurfaceEnum>,
) -> Option<String> {
    if rust_type_text(ty) != "u32" {
        return None;
    }
    let symbol = function.sig.ident.to_string();
    let body = function.block.to_token_stream().to_string();
    let mut candidates: Vec<_> = enums
        .keys()
        .filter(|name| body.contains(name.as_str()) || host_symbol_contains_enum(&symbol, name))
        .cloned()
        .collect();
    if candidates.is_empty()
        && let Some(value_name) = value_name
    {
        candidates.extend(
            enums
                .keys()
                .filter(|name| {
                    return to_snake_case(name)
                        .split('_')
                        .next_back()
                        .is_some_and(|suffix| suffix == value_name);
                })
                .cloned(),
        );
    }
    return (candidates.len() == 1).then(|| candidates.remove(0));
}

fn write_host_surface_function(
    output: &mut String,
    guard: &str,
    function: &syn::ItemFn,
    enums: &BTreeMap<String, HostSurfaceEnum>,
    referenced_enums: &mut BTreeSet<String>,
) {
    let symbol = function.sig.ident.to_string();
    let (return_type, return_enum) = match &function.sig.output {
        syn::ReturnType::Default => ("()".to_string(), None),
        syn::ReturnType::Type(_, ty) => (
            rust_type_text(ty),
            host_value_enum(function, None, ty, enums),
        ),
    };
    let (ownership, ownership_type) = host_function_ownership(function);
    if let Some(name) = &return_enum {
        referenced_enums.insert(name.clone());
    }
    writeln!(
        output,
        "function\t{guard}\t{symbol}\t{return_type}\t{}\t{ownership}\t{ownership_type}\t{}",
        host_return_is_nullable(function),
        return_enum.as_deref().unwrap_or_default()
    )
    .unwrap();
    let nullable = host_function_nullable_params(function);
    for (index, input) in function.sig.inputs.iter().enumerate() {
        let syn::FnArg::Typed(input) = input else {
            panic!("{symbol} cannot expose a receiver through the C host surface");
        };
        let syn::Pat::Ident(pattern) = input.pat.as_ref() else {
            panic!("{symbol} parameter {index} needs an identifier for host metadata");
        };
        let name = get_binding_name(&pattern.ident.to_string());
        let enum_name = host_value_enum(function, Some(&name), &input.ty, enums);
        if let Some(enum_name) = &enum_name {
            referenced_enums.insert(enum_name.clone());
        }
        writeln!(
            output,
            "param\t{guard}\t{symbol}\t{index}\t{name}\t{}\t{}\t{}",
            rust_type_text(&input.ty),
            nullable.contains(&name),
            enum_name.as_deref().unwrap_or_default()
        )
        .unwrap();
    }
}

// Every `pub static` built-in renderer and preset of the crates whose renderers C can borrow.
fn collect_builtin_renderer_statics(crates_dir: &Path) -> Vec<renderer_handles::BuiltinRenderer> {
    let mut sources = Vec::new();
    for crate_dir in renderer_handles::OWNING_CRATES {
        let src_dir = crates_dir.join(crate_dir).join("src");
        emit_cargo_directive(&format!("rerun-if-changed={}", src_dir.display()));
        for path in collect_rust_source_files(&src_dir) {
            sources.push((
                crate_dir.to_string(),
                root_census::read_source_text(path).unwrap(),
            ));
        }
    }
    return renderer_handles::collect_builtin_renderers(&sources);
}

fn collect_rust_source_files(dir: &Path) -> Vec<PathBuf> {
    fn visit(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<_> = fs::read_dir(dir).unwrap().filter_map(Result::ok).collect();
        entries.sort_by_key(|entry| entry.path());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                visit(&path, out);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && path
                    .file_name()
                    .is_some_and(|_| root_census::is_library_path(&path))
            {
                out.push(path);
            }
        }
    }

    let mut sources = Vec::new();
    visit(dir, &mut sources);
    sources
}

// The types a TypeScript-public function returns as a shared handle (`Ref<T>` or
// `Option<Ref<T>>`). C holds such an owner only as that handle, so its signal fields are reached
// through lock-scoped connects, never through a raw pointer into the unlocked value.
fn collect_ref_owned_signal_owners(crates_dir: &Path) -> BTreeSet<String> {
    // Canonical carriers always cross as `Ref<T>`, even when the shared handle is extracted from
    // an outcome instead of returned by a scanned SDK function. Their signal fields therefore use
    // the same lock-scoped connect and retained-accessor lowering as explicit `Ref<T>` producers.
    let mut owners: BTreeSet<String> = CANONICAL_REF_CARRIERS
        .iter()
        .map(|owner| (*owner).to_string())
        .collect();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if !src_dir.exists() {
            continue;
        }
        for func in get_scanned_pub_fns(&src_dir).iter() {
            if func.lacks_public_export {
                continue;
            }
            let Some(ret) = &func.ret else {
                continue;
            };
            let ret = strip_crate_paths(&resolve_type_alias(ret.trim()));
            let ret = ret
                .strip_prefix("Option<")
                .and_then(|rest| rest.strip_suffix('>'))
                .unwrap_or(&ret);
            if let Some(inner) = ret
                .strip_prefix("Ref<")
                .and_then(|rest| rest.strip_suffix('>'))
                && inner.chars().all(|c| c.is_alphanumeric() || c == '_')
            {
                owners.insert(inner.to_string());
            }
        }
    }
    owners
}

// The type names every Flight crate defines, keyed by crate directory, so a payload's nominal types
// resolve to their defining crate.
fn collect_crate_defined_type_names(
    crates_dir: &Path,
) -> BTreeMap<String, signal_identity::CrateIndex> {
    let mut defined = BTreeMap::new();
    let mut crates: Vec<_> = fs::read_dir(crates_dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name.starts_with("flight-"))
        .collect();
    crates.sort();
    for name in crates {
        let src_dir = crates_dir.join(&name).join("src");
        if !src_dir.exists() {
            continue;
        }
        let files: Vec<(String, syn::File)> = collect_rust_source_files(&src_dir)
            .iter()
            .filter_map(|path| {
                let file =
                    root_census::parse_rust_source(&root_census::read_source_text(path).ok()?)
                        .ok()?;
                Some((get_source_module_path(&src_dir, path), file.clone()))
            })
            .collect();
        defined.insert(name, signal_identity::index_crate(&files));
    }
    defined
}

// The module path of one source file: `lib.rs` is the root (`""`), `types.rs` is `types`, and
// `a/b.rs` or `a/b/mod.rs` is `a::b`.
fn get_source_module_path(src_dir: &Path, source: &Path) -> String {
    let relative = source.strip_prefix(src_dir).unwrap_or(source);
    let mut segments: Vec<String> = relative
        .with_extension("")
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect();
    if segments
        .last()
        .is_some_and(|last| last == "lib" || last == "mod")
    {
        segments.pop();
    }
    segments.join("::")
}

// Every `Signal<T>` on the public perimeter of one crate: pub fields of root-exported structs and
// parameters/returns of TS-public functions. A function's own generic parameter (`Signal<T>` in
// flight-signals) is the generic API, not a payload, and is not recorded.
fn collect_signal_inventory(
    owner: &str,
    src_dir: &Path,
    crates_dir: &Path,
    defined: &BTreeMap<String, signal_identity::CrateIndex>,
) -> Vec<SignalInventoryEntry> {
    let lib_path = src_dir.join("lib.rs");
    if !lib_path.exists() {
        return Vec::new();
    }
    let (public_types, glob_types) = collect_root_exported_item_names(&lib_path, src_dir);
    let ts_exports = collect_ts_exports(src_dir);
    let mut inventory = Vec::new();
    for source in collect_rust_source_files(src_dir) {
        let content = root_census::read_source_text(&source).unwrap();
        let file = root_census::parse_rust_source(&content)
            .unwrap_or_else(|error| panic!("failed to parse {}: {error}", source.display()));
        let relative = source
            .strip_prefix(crates_dir)
            .unwrap_or(&source)
            .to_path_buf();
        let module = get_source_module_path(src_dir, &source);
        let mut record = |item: String,
                          ty: &syn::Type,
                          generics: &BTreeSet<String>,
                          glob_export: bool| {
            for payload in find_signal_payloads(ty) {
                let (payload_text, identities) =
                    signal_identity::resolve_payload(&payload, defined, owner, &module, generics)
                        .unwrap_or_else(|error| panic!("{}: {item}: {error}", relative.display()));
                if generics.contains(&payload_text) {
                    continue;
                }
                inventory.push(SignalInventoryEntry {
                    owner: owner.to_string(),
                    source: relative.clone(),
                    item: item.clone(),
                    declared: signal_identity::display_type_text(ty)
                        .unwrap_or_else(|error| panic!("{}: {item}: {error}", relative.display())),
                    payload: payload_text,
                    identities,
                    glob_export,
                });
            }
        };
        for item in &file.items {
            match item {
                syn::Item::Struct(item) => {
                    let name = item.ident.to_string();
                    if !matches!(item.vis, syn::Visibility::Public(_))
                        || !public_types.contains(&name)
                    {
                        continue;
                    }
                    let syn::Fields::Named(fields) = &item.fields else {
                        continue;
                    };
                    let struct_generics = signal_identity::type_parameter_names(&item.generics);
                    for field in &fields.named {
                        if !matches!(field.vis, syn::Visibility::Public(_)) {
                            continue;
                        }
                        let field_name = field.ident.as_ref().unwrap().to_string();
                        record(
                            format!("{name}.{field_name}"),
                            &field.ty,
                            &struct_generics,
                            glob_types.contains(&name),
                        );
                    }
                }
                syn::Item::Fn(item) => {
                    let name = item.sig.ident.to_string();
                    if !matches!(item.vis, syn::Visibility::Public(_))
                        || !ts_exports
                            .public
                            .contains(&public_perimeter::get_export_key(&name))
                    {
                        continue;
                    }
                    let generics = signal_identity::type_parameter_names(&item.sig.generics);
                    for input in &item.sig.inputs {
                        if let syn::FnArg::Typed(input) = input {
                            let param = input.pat.to_token_stream().to_string();
                            record(format!("fn {name}({param})"), &input.ty, &generics, false);
                        }
                    }
                    if let syn::ReturnType::Type(_, ty) = &item.sig.output {
                        record(format!("fn {name} -> return"), ty, &generics, false);
                    }
                }
                _ => {}
            }
        }
    }
    inventory
}

// Item C gate. Every inventory payload needs a policy, every policy needs a payload, and the
// committed `signal_inventory.txt` is a ceiling on skipped producers and payloads: a new skip fails,
// while a burned-down skip or a grown perimeter passes with the committed copy untouched. Set
// `FLIGHT_FFI_UPDATE_SIGNAL_INVENTORY=1` to tighten the committed copy to the generated report.
fn check_signal_inventory(inventory: &[SignalInventoryEntry], report: &str) {
    let mut identities: BTreeMap<String, BTreeSet<signal_identity::PayloadIdentity>> =
        BTreeMap::new();
    for entry in inventory {
        identities
            .entry(entry.payload.clone())
            .or_default()
            .extend(entry.identities.iter().cloned());
    }
    if let Err(error) =
        signal_identity::check_payload_identities(&identities, get_signal_payload_stem)
    {
        panic!("signal payload identities are ambiguous: {error}");
    }
    let payloads: BTreeSet<&str> = inventory
        .iter()
        .map(|entry| entry.payload.as_str())
        .collect();
    let policies: BTreeSet<&str> = SIGNAL_PAYLOAD_POLICIES
        .iter()
        .map(|(payload, _)| *payload)
        .collect();
    let unclassified: Vec<&&str> = payloads.difference(&policies).collect();
    assert!(
        unclassified.is_empty(),
        "public Signal<T> payloads with no SIGNAL_PAYLOAD_POLICIES entry (add a connect or a named skip): {unclassified:?}"
    );
    let stale: Vec<&&str> = policies.difference(&payloads).collect();
    assert!(
        stale.is_empty(),
        "SIGNAL_PAYLOAD_POLICIES names payloads absent from the public perimeter: {stale:?}"
    );
    for (payload, decision) in SIGNAL_PAYLOAD_POLICIES {
        if let Some(reason) = decision.strip_prefix("skip:") {
            assert!(
                !reason.trim().is_empty(),
                "skipped signal payload {payload} needs a reason"
            );
        } else {
            assert_eq!(
                *decision, "connect",
                "unknown signal payload decision {decision:?} for {payload}"
            );
            assert!(
                get_signal_payload_class(payload).is_some(),
                "signal payload {payload} is marked connect but has no Task M callback lowering"
            );
        }
    }
    let manifest_dir = &GENERATE_CONFIG.get().unwrap().manifest_dir;
    // The GL scan of the `host-sdl` feature widens the perimeter, so that build keeps its own
    // committed inventory; the default build's file never changes with the feature.
    let committed_name = if is_cargo_feature_enabled("CARGO_FEATURE_HOST_SDL") {
        "signal_inventory_host_sdl.txt"
    } else {
        "signal_inventory.txt"
    };
    let committed_path = manifest_dir.join(committed_name);
    emit_cargo_directive(&format!("rerun-if-changed={}", committed_path.display()));
    emit_cargo_directive("rerun-if-env-changed=FLIGHT_FFI_UPDATE_SIGNAL_INVENTORY");
    if GENERATE_CONFIG.get().unwrap().update_signal_inventory {
        fs::write(&committed_path, report).unwrap();
        return;
    }
    let committed = root_census::read_source_text(&committed_path).unwrap_or_default();
    let regressions = signal_identity::get_signal_inventory_regressions(&committed, report);
    assert!(
        regressions.is_empty(),
        "{} bounds the skipped signals, and the generated inventory adds: {regressions:#?}",
        committed_path.display()
    );
}

// Task M's callback lowering class for one signal payload, or `None` when it has none.
fn get_signal_payload_class(payload: &str) -> Option<&'static str> {
    if payload == "()" {
        return Some("unit");
    }
    if is_scalar(payload) {
        return Some("scalar");
    }
    if is_known_enum(payload) {
        return Some("enum-u32");
    }
    if let Some(inner) = payload
        .strip_prefix("Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return (!inner.contains('<') && !inner.contains(',')).then_some("borrowed-ref-handle");
    }
    if !payload.contains('<')
        && !payload.contains('(')
        && !payload.contains(',')
        && payload != "String"
    {
        return Some("borrowed-struct");
    }
    None
}

// The wrapper stem for a connectable payload: `()` -> `unit`, `Ref<NetProgress>` ->
// `net_progress`, `Scene2DDocumentFetchProgress` -> `scene2d_document_fetch_progress`.
fn get_signal_payload_stem(payload: &str) -> String {
    if payload == "()" {
        return "unit".to_string();
    }
    let name = payload
        .strip_prefix("Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
        .unwrap_or(payload);
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (index, &character) in chars.iter().enumerate() {
        if character.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_is_lower = chars
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || (previous.is_ascii_uppercase() && next_is_lower) {
                out.push('_');
            }
        }
        out.push(character.to_ascii_lowercase());
    }
    out
}

// Every item name a crate root (`lib.rs`) re-exports, read with `syn` so grouped
// (`pub use contract::{A, B};`), renamed and glob (`pub use contract::*;`, `pub use crate::m::*;`)
// forms all count. `collect_exported_type_names` predates grouped root exports and feeds wrapper
// generation, so it is left unchanged; this reader serves the signal inventory only. The second
// set holds the names reached only through a root glob of a module other than `contract`.
fn collect_root_exported_item_names(
    lib_path: &Path,
    src_dir: &Path,
) -> (BTreeSet<String>, BTreeSet<String>) {
    fn module_file(src_dir: &Path, path: &[String]) -> Option<PathBuf> {
        let module = path
            .iter()
            .rfind(|segment| segment.as_str() != "crate" && segment.as_str() != "self")?;
        let file = src_dir.join(format!("{module}.rs"));
        return file.exists().then_some(file);
    }
    // `glob` is true below a crate-root glob of a module other than `contract` (`pub use types::*;`);
    // `root` marks a tree written in `lib.rs` itself.
    fn visit_tree(
        tree: &syn::UseTree,
        prefix: &mut Vec<String>,
        root: bool,
        glob: bool,
        src_dir: &Path,
        seen: &mut BTreeSet<PathBuf>,
        names: &mut BTreeMap<String, bool>,
    ) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                visit_tree(&path.tree, prefix, root, glob, src_dir, seen, names);
                prefix.pop();
            }
            syn::UseTree::Name(name) => {
                insert_name(names, name.ident.to_string(), glob);
            }
            syn::UseTree::Rename(rename) => {
                insert_name(names, rename.rename.to_string(), glob);
            }
            syn::UseTree::Glob(_) => {
                let glob =
                    glob || (root && prefix.last().is_some_and(|module| module != "contract"));
                if let Some(file) = module_file(src_dir, prefix) {
                    collect_module(&file, glob, src_dir, seen, names);
                }
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    visit_tree(item, prefix, root, glob, src_dir, seen, names);
                }
            }
        }
    }
    fn insert_name(names: &mut BTreeMap<String, bool>, name: String, glob: bool) {
        let entry = names.entry(name).or_insert(glob);
        *entry = *entry && glob;
    }
    fn collect_module(
        file: &Path,
        glob: bool,
        src_dir: &Path,
        seen: &mut BTreeSet<PathBuf>,
        names: &mut BTreeMap<String, bool>,
    ) {
        if !seen.insert(file.to_path_buf()) {
            return;
        }
        let content = root_census::read_source_text(file).unwrap();
        let Ok(parsed) = root_census::parse_rust_source(&content) else {
            return;
        };
        for item in &parsed.items {
            match item {
                syn::Item::Struct(item) if matches!(item.vis, syn::Visibility::Public(_)) => {
                    insert_name(names, item.ident.to_string(), glob);
                }
                syn::Item::Use(item) if matches!(item.vis, syn::Visibility::Public(_)) => {
                    visit_tree(
                        &item.tree,
                        &mut Vec::new(),
                        false,
                        glob,
                        src_dir,
                        seen,
                        names,
                    );
                }
                _ => {}
            }
        }
    }
    let mut names = BTreeMap::new();
    let content = root_census::read_source_text(lib_path).unwrap();
    if let Ok(parsed) = root_census::parse_rust_source(&content) {
        let mut seen = BTreeSet::new();
        for item in &parsed.items {
            if let syn::Item::Use(item) = item
                && matches!(item.vis, syn::Visibility::Public(_))
            {
                visit_tree(
                    &item.tree,
                    &mut Vec::new(),
                    true,
                    false,
                    src_dir,
                    &mut seen,
                    &mut names,
                );
            }
        }
    }
    let glob_only = names
        .iter()
        .filter(|(_, glob)| **glob)
        .map(|(name, _)| name.clone())
        .collect();
    (names.into_keys().collect(), glob_only)
}

// The payload type text of every `Signal<T>` anywhere inside `ty` (nested generics, references,
// tuples, callback parameters and returns).
fn find_signal_payloads(ty: &syn::Type) -> Vec<syn::Type> {
    struct SignalFinder {
        payloads: Vec<syn::Type>,
    }
    impl<'ast> syn::visit::Visit<'ast> for SignalFinder {
        fn visit_type_path(&mut self, path: &'ast syn::TypePath) {
            if let Some(segment) = path.path.segments.last()
                && segment.ident == "Signal"
                && let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments
                && let Some(syn::GenericArgument::Type(payload)) = arguments.args.first()
            {
                self.payloads.push(payload.clone());
            }
            syn::visit::visit_type_path(self, path);
        }
    }
    let mut finder = SignalFinder {
        payloads: Vec::new(),
    };
    syn::visit::Visit::visit_type(&mut finder, ty);
    finder.payloads
}

// Every known `#[repr(u32)]` enum by bare name, with its fully qualified variant paths in
// declaration order: the facts `ffi_enum_from_u32!` validation is built from.
fn collect_signal_lowering_enum_variants() -> BTreeMap<String, Vec<String>> {
    return KNOWN_ENUMS
        .get()
        .unwrap()
        .iter()
        .map(|(name, known)| {
            let qualified = qualify_type(name);
            let variants = known
                .variants
                .iter()
                .map(|variant| return format!("{qualified}::{variant}"))
                .collect();
            return (name.clone(), variants);
        })
        .collect();
}

// The one composition point for signal lowering: every generated signal wrapper is emitted from the
// inventory and the scanned facts in the context, and nothing else adds signal wrappers.
fn generate_signal_lowering(
    inventory: &[SignalInventoryEntry],
    context: &SignalLoweringContext,
) -> signal_lowering::SignalLoweringOutput {
    return signal_lowering::generate_signal_lowering(inventory, context);
}

fn generate_signal_inventory_report(inventory: &[SignalInventoryEntry]) -> String {
    let owners: BTreeSet<&str> = inventory.iter().map(|entry| entry.owner.as_str()).collect();
    let payloads: BTreeSet<&str> = inventory
        .iter()
        .map(|entry| entry.payload.as_str())
        .collect();
    let fields = inventory
        .iter()
        .filter(|entry| !entry.item.starts_with("fn "))
        .count();
    let functions = inventory.len() - fields;
    let ref_wrapped = inventory
        .iter()
        .filter(|entry| {
            entry.declared.starts_with("Ref<Signal")
                || entry.declared.starts_with("Option<Ref<Signal")
        })
        .count();
    // An owner whose every occurrence is glob-exported is listed by name: those crates define the
    // fields in their own modules and expose them with `pub use types::*;`, so each occurrence is
    // counted once, under its defining crate.
    let glob_owners: Vec<&str> = owners
        .iter()
        .copied()
        .filter(|owner| {
            inventory
                .iter()
                .filter(|entry| entry.owner == *owner)
                .all(|entry| entry.glob_export)
        })
        .collect();
    let mut report = String::new();
    writeln!(
        report,
        "Signal inventory: {} occurrences in {} owning crates ({} named-export, {} glob-export: {}; each occurrence counted once under its defining crate) ({fields} fields, {functions} function parameters/returns, {ref_wrapped} Ref-wrapped), {} payload types",
        inventory.len(),
        owners.len(),
        owners.len() - glob_owners.len(),
        glob_owners.len(),
        glob_owners.join(", "),
        payloads.len()
    )
    .unwrap();
    for entry in inventory {
        writeln!(
            report,
            "signal|{}|{}|{}|{}|{}",
            entry.owner,
            entry.source.display(),
            entry.item,
            entry.declared,
            entry.payload
        )
        .unwrap();
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in inventory {
        *counts.entry(entry.payload.as_str()).or_default() += 1;
    }
    for (payload, count) in counts {
        writeln!(report, "payload|{payload}|{count}").unwrap();
    }
    for entry in inventory {
        let decision = get_signal_producer_decision(entry);
        match decision.strip_prefix("skip:") {
            Some(reason) => writeln!(
                report,
                "producer|{}|{}|skip|{reason}",
                entry.owner, entry.item
            )
            .unwrap(),
            None => writeln!(report, "producer|{}|{}|{decision}", entry.owner, entry.item).unwrap(),
        }
    }
    for (payload, decision) in SIGNAL_PAYLOAD_POLICIES {
        match decision.strip_prefix("skip:") {
            Some(reason) => writeln!(report, "policy|{payload}|skip|{reason}").unwrap(),
            None => writeln!(
                report,
                "policy|{payload}|flight_connect_{}_signal|{}",
                get_signal_payload_stem(payload),
                get_signal_payload_class(payload).unwrap_or("none")
            )
            .unwrap(),
        }
    }
    report
}

fn generate_host_capability_inventory_report(inventory: &[HostCapabilityInventory]) -> String {
    let field_count: usize = inventory
        .iter()
        .map(|capability| capability.fields.len())
        .sum();
    let callbacks: Vec<_> = inventory
        .iter()
        .flat_map(|capability| {
            capability
                .fields
                .iter()
                .filter_map(|field| field.callback.as_ref())
        })
        .collect();
    let required_count = callbacks
        .iter()
        .filter(|callback| !callback.optional)
        .count();
    let optional_count = callbacks.len() - required_count;
    let mut signature_families = BTreeMap::new();
    for callback in &callbacks {
        *signature_families
            .entry(callback.signature.clone())
            .or_insert(0usize) += 1;
    }

    let mut report = String::new();
    writeln!(
        report,
        "Host capability inventory: {} structs, {field_count} fields, {} callback fields ({required_count} required, {optional_count} optional), {} signature families",
        inventory.len(),
        callbacks.len(),
        signature_families.len()
    )
    .unwrap();
    for capability in inventory {
        let withdrawn_priority =
            WITHDRAWN_HOST_CAPABILITY_PRIORITIES.contains(&capability.name.as_str());
        writeln!(
            report,
            "struct|{}|{}|{}|rust_public={}|ffi_constructor=false|withdrawn_priority={withdrawn_priority}|fields={}|callbacks={}",
            capability.owner,
            capability.source.display(),
            capability.name,
            capability.public_reachable,
            capability.fields.len(),
            capability
                .fields
                .iter()
                .filter(|field| field.callback.is_some())
                .count()
        )
        .unwrap();
        for field in &capability.fields {
            match &field.callback {
                Some(callback) => writeln!(
                    report,
                    "  field|{}|{}|{}|{}",
                    field.name,
                    if callback.optional {
                        "optional-callback"
                    } else {
                        "required-callback"
                    },
                    callback.signature,
                    field.ty
                ),
                None => writeln!(report, "  field|{}|data|{}", field.name, field.ty),
            }
            .unwrap();
            writeln!(
                report,
                "  decision|{}|unsupported|{}",
                field.name,
                if withdrawn_priority {
                    "withdrawn-capability-construction-deferred-beyond-alpha"
                } else {
                    "not-prioritized"
                }
            )
            .unwrap();
        }
    }
    for (signature, count) in signature_families {
        writeln!(report, "signature|{count}|{signature}").unwrap();
    }
    report
}

fn get_host_capability_callback(
    ty: &syn::Type,
    aliases: &BTreeMap<String, syn::Type>,
    optional: bool,
    depth: usize,
) -> Option<HostCapabilityCallback> {
    if depth > 16 {
        return None;
    }
    match ty {
        syn::Type::BareFn(function) => Some(HostCapabilityCallback {
            optional,
            signature: bare_fn_signature(function),
        }),
        syn::Type::Path(path) if path.qself.is_none() => {
            let segment = path.path.segments.last()?;
            if segment.ident == "Option" {
                let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
                    return None;
                };
                let inner = arguments.args.iter().find_map(|argument| match argument {
                    syn::GenericArgument::Type(ty) => Some(ty),
                    _ => None,
                })?;
                return get_host_capability_callback(inner, aliases, true, depth + 1);
            }
            if segment.ident == "Arc" {
                let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
                    return None;
                };
                let inner = arguments.args.iter().find_map(|argument| match argument {
                    syn::GenericArgument::Type(ty) => Some(ty),
                    _ => None,
                })?;
                let syn::Type::TraitObject(object) = inner else {
                    return None;
                };
                return trait_object_callback_signature(object).map(|signature| {
                    HostCapabilityCallback {
                        optional,
                        signature,
                    }
                });
            }
            if path.path.segments.len() == 1
                && let Some(alias) = aliases.get(&segment.ident.to_string())
            {
                return get_host_capability_callback(alias, aliases, optional, depth + 1);
            }
            None
        }
        _ => None,
    }
}

fn trait_object_callback_signature(object: &syn::TypeTraitObject) -> Option<String> {
    let function = object.bounds.iter().find_map(|bound| match bound {
        syn::TypeParamBound::Trait(bound) => {
            let segment = bound.path.segments.last()?;
            matches!(
                segment.ident.to_string().as_str(),
                "Fn" | "FnMut" | "FnOnce"
            )
            .then_some(segment)
        }
        _ => None,
    })?;
    let syn::PathArguments::Parenthesized(arguments) = &function.arguments else {
        return None;
    };
    let inputs = arguments
        .inputs
        .iter()
        .map(rust_type_text)
        .collect::<Vec<_>>()
        .join(", ");
    let output = return_type_text(&arguments.output);
    Some(format!("{}({inputs}){output}", function.ident))
}

fn bare_fn_signature(function: &syn::TypeBareFn) -> String {
    let inputs = function
        .inputs
        .iter()
        .map(|input| rust_type_text(&input.ty))
        .collect::<Vec<_>>()
        .join(", ");
    let output = return_type_text(&function.output);
    format!("fn({inputs}){output}")
}

fn return_type_text(output: &syn::ReturnType) -> String {
    match output {
        syn::ReturnType::Default => String::new(),
        syn::ReturnType::Type(_, ty) => format!(" -> {}", rust_type_text(ty)),
    }
}

fn rust_type_text(ty: &syn::Type) -> String {
    ty.to_token_stream().to_string()
}

// Plain `#[repr(C)]` value structs whose entire layout is public and recursively composed from
// scalars, generated enums, arrays, or other such structs can be declared by a C caller. They are
// roots of the reachability graph rather than opaque handles. A private field, generic argument,
// duplicate SDK name, or non-C representation keeps the type opaque and in need of a producer.
fn collect_caller_producible_value_types(crates_dir: &Path) -> BTreeSet<String> {
    let mut candidates = BTreeMap::<String, Option<BTreeSet<String>>>::new();
    for dir_name in get_scan_crates() {
        let src_dir = crates_dir.join(dir_name).join("src");
        if !src_dir.exists() {
            continue;
        }
        let mut entries: Vec<_> = fs::read_dir(&src_dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "rs")
                    && root_census::is_library_path(&entry.path())
            })
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let file_name = entry.file_name().to_string_lossy().to_string();
            if file_name == "contract.rs" || file_name == "lib.rs" {
                continue;
            }
            let content = root_census::read_source_text(entry.path()).unwrap();
            let file = root_census::parse_rust_source(&content).unwrap_or_else(|error| {
                panic!(
                    "failed to parse {} for C value layouts: {error}",
                    entry.path().display()
                )
            });
            for item in &file.items {
                let syn::Item::Struct(item) = item else {
                    continue;
                };
                let name = item.ident.to_string();
                let dependencies = caller_value_struct_dependencies(&item);
                match candidates.entry(name) {
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        entry.insert(dependencies);
                    }
                    std::collections::btree_map::Entry::Occupied(mut entry) => {
                        entry.insert(None);
                    }
                }
            }
        }
    }

    let mut producible = BTreeSet::new();
    loop {
        let discovered: Vec<_> = candidates
            .iter()
            .filter(|(name, dependencies)| {
                !producible.contains(*name)
                    && dependencies
                        .as_ref()
                        .is_some_and(|dependencies| dependencies.is_subset(&producible))
            })
            .map(|(name, _)| name.clone())
            .collect();
        if discovered.is_empty() {
            return producible;
        }
        producible.extend(discovered);
    }
}

fn caller_value_struct_dependencies(item: &syn::ItemStruct) -> Option<BTreeSet<String>> {
    if !matches!(item.vis, syn::Visibility::Public(_))
        || !item.generics.params.is_empty()
        || !item.attrs.iter().any(|attribute| {
            attribute.path().is_ident("repr")
                && attribute.meta.require_list().is_ok_and(|list| {
                    list.tokens
                        .to_string()
                        .split(',')
                        .any(|part| part.trim() == "C")
                })
        })
    {
        return None;
    }
    let syn::Fields::Named(fields) = &item.fields else {
        return None;
    };
    if fields.named.is_empty()
        || fields
            .named
            .iter()
            .any(|field| !matches!(field.vis, syn::Visibility::Public(_)))
    {
        return None;
    }
    let mut dependencies = BTreeSet::new();
    for field in &fields.named {
        dependencies.extend(caller_value_type_dependencies(&field.ty)?);
    }
    Some(dependencies)
}

fn caller_value_type_dependencies(ty: &syn::Type) -> Option<BTreeSet<String>> {
    match ty {
        syn::Type::Array(array) => caller_value_type_dependencies(&array.elem),
        syn::Type::Path(path) if path.qself.is_none() => {
            let segment = path.path.segments.last()?;
            if !matches!(segment.arguments, syn::PathArguments::None) {
                return None;
            }
            let name = segment.ident.to_string();
            if is_scalar(&name) || is_known_enum(&name) {
                return Some(BTreeSet::new());
            }
            Some([name].into_iter().collect())
        }
        _ => None,
    }
}

// Types that carry a callable: aliases whose target is (or names) an `Fn` / `fn` type, and plain
// structs with such a field. A nullable lookup returning one of these hands back what an earlier
// registration supplied, so reachability never lets it be the carrier's first producer.
fn collect_reachability_callable_types(
    plain_struct_fields: &BTreeMap<String, Option<Vec<(String, String)>>>,
    aliases: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    fn names_callable(ty: &str) -> bool {
        let compact: String = ty.chars().filter(|c| !c.is_whitespace()).collect();
        return compact.contains("Fn(") || compact.contains("fn(") || compact.contains("FnMut(");
    }
    let definitions = TYPE_DEFINITIONS.get().unwrap();
    let mut callable_aliases: BTreeSet<String> = BTreeSet::new();
    loop {
        let before = callable_aliases.len();
        for (name, entries) in definitions {
            let callable = entries.iter().any(|(_, definition)| match definition {
                TypeDefinition::Alias(target) => {
                    names_callable(target)
                        || target
                            .split(|c: char| !c.is_alphanumeric() && c != '_')
                            .any(|token| callable_aliases.contains(token))
                }
                _ => false,
            });
            if callable {
                callable_aliases.insert(name.clone());
            }
        }
        if callable_aliases.len() == before {
            break;
        }
    }
    let mut out: BTreeSet<String> = BTreeSet::new();
    for alias in &callable_aliases {
        out.insert(reachability::canonical_type_with_aliases(
            &qualify_type(alias),
            aliases,
        ));
    }
    for (name, fields) in plain_struct_fields {
        let Some(fields) = fields else { continue };
        let callable = fields.iter().any(|(_, ty)| {
            names_callable(ty)
                || ty
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|token| callable_aliases.contains(token))
        });
        if callable {
            out.insert(reachability::canonical_type_with_aliases(
                &qualify_type(name),
                aliases,
            ));
        }
    }
    return out;
}

fn collect_reachability_aliases() -> BTreeMap<String, String> {
    let mut aliases: BTreeMap<String, String> = TYPE_DEFINITIONS
        .get()
        .unwrap()
        .iter()
        .filter_map(|(name, definitions)| {
            let resolved = resolve_type_alias(name);
            if resolved == *name {
                return None;
            }
            let qualified = qualify_opaque_type(&resolved)?;
            let expected_target = reachability::canonical_type(&qualified);
            // A root export selects the SDK meaning for a shared name. Without one, every
            // definition must prove the vetted reachability alias target; nominal, generic, or
            // conflicting definitions remain distinct carriers rather than being guessed together.
            let exported_only = definitions.iter().any(|(exported, _)| *exported);
            let proven_target = reachability::unambiguous_alias_target(
                definitions
                    .iter()
                    .filter(|(exported, _)| *exported || !exported_only)
                    .map(|(_, definition)| match definition {
                        TypeDefinition::Alias(target) => {
                            qualify_opaque_type(target).and_then(|target| {
                                syn::parse_str::<syn::Type>(&target)
                                    .ok()
                                    .map(|_| reachability::canonical_type(&target))
                            })
                        }
                        TypeDefinition::Nominal { .. } | TypeDefinition::GenericAlias => None,
                    }),
            );
            (proven_target.as_deref() == Some(expected_target.as_str()))
                .then(|| (name.clone(), expected_target))
        })
        .collect();
    for (alias, scalar) in TYPED_ARRAY_REFS {
        aliases.insert((*alias).to_string(), format!("[{scalar}]"));
    }
    aliases
}

// Records each `pub struct` / `pub enum` with whether its `#[derive(...)]` list (across any
// attribute and doc lines before it) includes `Copy`, and each `pub type` alias.
fn parse_type_definitions(
    content: &str,
    exported: &BTreeSet<String>,
    out: &mut BTreeMap<String, Vec<(bool, TypeDefinition)>>,
) {
    let mut derives = String::new();
    let mut in_derive = false;
    let mut alias: Option<(String, String)> = None;
    for line in content.lines() {
        let line = line.trim();
        if let Some((name, mut target)) = alias.take() {
            target.push(' ');
            target.push_str(line);
            if target.contains(';') {
                record_alias(&name, &target, exported, out);
            } else {
                alias = Some((name, target));
            }
            continue;
        }
        if in_derive || line.starts_with("#[derive(") {
            derives.push_str(line);
            in_derive = !line.contains(")]");
            continue;
        }
        if line.starts_with("#[") || line.starts_with("//") || line.is_empty() {
            continue;
        }
        let declaration = line
            .strip_prefix("pub struct ")
            .or_else(|| line.strip_prefix("pub enum "));
        if let Some(rest) = declaration {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let copy = derives
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| word == "Copy");
            let is_exported = exported.contains(&name);
            out.entry(name)
                .or_default()
                .push((is_exported, TypeDefinition::Nominal { copy }));
        } else if let Some(rest) = line.strip_prefix("pub type ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let after_name = &rest[name.len()..];
            if after_name.trim_start().starts_with('<') {
                let is_exported = exported.contains(&name);
                out.entry(name)
                    .or_default()
                    .push((is_exported, TypeDefinition::GenericAlias));
            } else if let Some((_, target)) = after_name.split_once('=') {
                if target.contains(';') {
                    record_alias(&name, target, exported, out);
                } else {
                    alias = Some((name, target.to_string()));
                }
            }
        }
        derives.clear();
    }
}

fn record_alias(
    name: &str,
    target: &str,
    exported: &BTreeSet<String>,
    out: &mut BTreeMap<String, Vec<(bool, TypeDefinition)>>,
) {
    let target = target.split(';').next().unwrap_or("").trim();
    let target = strip_crate_paths(&target.split_whitespace().collect::<Vec<_>>().join(" "));
    out.entry(name.to_string())
        .or_default()
        .push((exported.contains(name), TypeDefinition::Alias(target)));
}

// The by-value ownership of a named, non-generic type, proven from its definitions, or None when
// it cannot be proven (no exported definition, conflicting definitions, or a generic container).
fn get_owned_param(ty: &str) -> Option<OwnedParam> {
    get_owned_param_at_depth(ty.trim(), 0)
}

fn get_owned_param_at_depth(ty: &str, depth: usize) -> Option<OwnedParam> {
    if depth > 8 {
        return None;
    }
    if is_scalar(ty) || ty.starts_with("fn(") {
        return Some(OwnedParam::Copied);
    }
    if ty.starts_with("Arc<") || ty.starts_with("Ref<") {
        return Some(OwnedParam::Cloned);
    }
    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return get_owned_param_at_depth(inner.trim(), depth + 1);
    }
    if let Some((element, length)) = ty
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .and_then(|array| array.split_once(';'))
    {
        let copied = length.trim().parse::<usize>().is_ok()
            && get_owned_param_at_depth(element.trim(), depth + 1) == Some(OwnedParam::Copied);
        return copied.then_some(OwnedParam::Copied);
    }
    if !ty.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let definitions = TYPE_DEFINITIONS.get()?.get(ty)?;
    // Root-exported definitions decide a shared name; otherwise every definition must agree.
    let exported_only = definitions.iter().any(|(exported, _)| *exported);
    let mut owned = definitions
        .iter()
        .filter(|(exported, _)| *exported || !exported_only)
        .map(|(_, definition)| match definition {
            TypeDefinition::Nominal { copy: true } => Some(OwnedParam::Copied),
            TypeDefinition::Nominal { copy: false } => Some(OwnedParam::Transferred),
            TypeDefinition::Alias(target) => get_owned_param_at_depth(target, depth + 1),
            TypeDefinition::GenericAlias => None,
        });
    let first = owned.next()??;
    owned.all(|other| other == Some(first)).then_some(first)
}

// The C header note for a parameter whose ownership is not obvious from its pointer shape.
fn get_param_ownership_note(ty: &str) -> Option<&'static str> {
    const CLONED: &str = "cloned; caller retains its handle";
    const TRANSFERRED: &str = "ownership transferred; do not use or free after call";
    const LOCKED: &str = "shared Ref handle; locked for the duration of the call";
    let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    if [ty.strip_prefix("&mut "), ty.strip_prefix('&')]
        .into_iter()
        .flatten()
        .any(|inner| REF_LOCKED_PARAM_TYPES.contains(&inner))
    {
        return Some(LOCKED);
    }
    if ty.starts_with('&') || is_opaque_fallback_excluded(&ty) || is_text_alias(&ty) {
        return None;
    }
    if ty.starts_with("Ref<") || ty.starts_with("Arc<") || ty.starts_with("SignalSlot<") {
        return Some(CLONED);
    }
    if is_caller_retained_clone_type(&ty)
        || opaque_clone_handle_type(&ty).is_some()
        || get_owned_param(&ty) == Some(OwnedParam::Cloned)
    {
        return Some(CLONED);
    }
    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let inner = inner.trim();
        if inner.starts_with('&') || is_opaque_fallback_excluded(inner) {
            return None;
        }
        if is_caller_retained_clone_type(inner) || opaque_clone_handle_type(inner).is_some() {
            return Some(CLONED);
        }
        if is_opaque_transferred_generic(inner) || can_transfer_named_opaque(inner) {
            return Some(TRANSFERRED);
        }
        if DYN_OPAQUE_TRAITS.iter().any(|(_, alias)| *alias == inner) {
            return Some(CLONED);
        }
        return None;
    }
    if is_opaque_transferred_generic(&ty) {
        return Some(TRANSFERRED);
    }
    if ty.contains('<') || is_scalar(&ty) || is_known_enum(&ty) {
        return None;
    }
    match get_owned_param(&ty).or_else(|| {
        TYPE_DEFINITIONS
            .get()
            .is_some_and(|definitions| definitions.contains_key(&ty))
            .then_some(OwnedParam::Transferred)
    })? {
        OwnedParam::Cloned => Some(CLONED),
        OwnedParam::Transferred => Some(TRANSFERRED),
        OwnedParam::Copied => None,
    }
}

// Every public non-generic enum in `file` with at least one payload variant, whose variants are each
// a unit or one unnamed field, as its variants and payload types in declaration order.
fn collect_payload_enums(
    file: &syn::File,
    out: &mut BTreeMap<String, Vec<Vec<(String, Option<String>)>>>,
) {
    for item in &file.items {
        let syn::Item::Enum(value) = item else {
            continue;
        };
        if !matches!(value.vis, syn::Visibility::Public(_)) || !value.generics.params.is_empty() {
            continue;
        }
        let mut variants = Vec::new();
        let mut shaped = true;
        for variant in &value.variants {
            let payload = match &variant.fields {
                syn::Fields::Unit => None,
                syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => Some(
                    normalize_token_type(&fields.unnamed[0].ty.to_token_stream().to_string()),
                ),
                _ => {
                    shaped = false;
                    break;
                }
            };
            variants.push((variant.ident.to_string(), payload));
        }
        if shaped && variants.iter().any(|(_, payload)| payload.is_some()) {
            out.entry(value.ident.to_string())
                .or_default()
                .push(variants);
        }
    }
}

fn parse_simple_enums(
    content: &str,
    owner: &str,
    repr: &str,
    out: &mut BTreeMap<String, Vec<KnownEnum>>,
) {
    let lines: Vec<&str> = content.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        if !line.starts_with("pub enum ") || !line.contains('{') {
            i += 1;
            continue;
        }
        let name_part = line.strip_prefix("pub enum ").unwrap();
        let name_end = name_part.find(|c: char| c == '{' || c == '<' || c == ' ');
        let name = match name_end {
            Some(e) => name_part[..e].trim().to_string(),
            None => {
                i += 1;
                continue;
            }
        };
        if name_part.contains('<') {
            i += 1;
            continue;
        }
        let has_repr_u32 = {
            let mut k = (i as isize) - 1;
            let mut found = false;
            while k >= 0 {
                let kline = lines[k as usize].trim();
                if kline == repr {
                    found = true;
                    break;
                }
                if kline.starts_with("#[") || kline.starts_with("//") || kline.is_empty() {
                    k -= 1;
                    continue;
                }
                break;
            }
            found
        };
        if !has_repr_u32 {
            i += 1;
            continue;
        }
        let mut all_unit = true;
        let mut variants = Vec::new();
        i += 1;
        while i < lines.len() {
            let vline = lines[i].trim();
            if vline == "}" {
                break;
            }
            i += 1;
            if vline.is_empty() || vline.starts_with("//") || vline.starts_with('#') {
                continue;
            }
            let vline = vline.trim_end_matches(',');
            if vline.contains('(') || vline.contains('{') {
                all_unit = false;
                break;
            }
            // Each comma-separated variant, named before any explicit `= discriminant`.
            for part in vline.split(',') {
                let variant: String = part
                    .trim()
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !variant.is_empty() {
                    variants.push(variant);
                }
            }
        }
        i += 1;
        if all_unit && variants.len() >= 2 {
            out.entry(name).or_default().push(KnownEnum {
                owner: owner.to_string(),
                variants,
            });
        }
    }
}

// Accessors for one known `repr(u32)` or field `repr(u8)` enum field: `get` returns its
// discriminant (0 for a NULL handle) and `set` stores a valid discriminant and returns true, while a
// NULL handle or a value that names no variant returns false and changes nothing. `by_value` reads a
// field enum's discriminant by value instead of reinterpreting `u32` storage.
fn generate_enum_field_accessors(
    snake: &str,
    qualified: &str,
    ref_only: bool,
    field: &str,
    ty: &str,
    by_value: bool,
) -> Vec<(String, String)> {
    let clean = get_binding_name(field);
    let getter = format!("flight_get_{snake}_{clean}");
    let setter = format!("flight_set_{snake}_{clean}");
    let owned_by_sdk = |name: &str| {
        return BORROW_PRODUCTION.get().is_some_and(|inventory| {
            inventory
                .function_names
                .contains(name.trim_start_matches("flight_"))
        });
    };
    if owned_by_sdk(&getter) || owned_by_sdk(&setter) {
        return Vec::new();
    }
    let conversion = if by_value {
        get_field_enum_conversion(ty, "value")
    } else {
        get_enum_conversion(ty, "value")
    };
    let discriminant = if by_value {
        // A field enum is a fieldless `Copy` `#[repr(u8)]` enum: its discriminant is read by value.
        format!("value.{field} as u32")
    } else {
        // A known enum is a fieldless `#[repr(u32)]` enum, so its storage is its discriminant.
        format!("unsafe {{ *std::ptr::from_ref(&value.{field}).cast::<u32>() }}")
    };
    let (handle, read, write) = if ref_only {
        (
            "*const std::ffi::c_void".to_string(),
            format!(
                "unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner)"
            ),
            format!(
                "unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner)"
            ),
        )
    } else {
        (
            format!("*const {qualified}"),
            // The plain reborrow forms are the ones host-lent carrier guards rewrite to the
            // resolved token, so a lent carrier's enum accessors read and write the real value.
            "unsafe { &*ptr }".to_string(),
            "unsafe { &mut *ptr }".to_string(),
        )
    };
    let mutable_handle = handle.replace("*const ", "*mut ");
    return vec![
        (
            getter.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Returns the {field} discriminant; 0 for a NULL handle.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(ptr: {handle}) -> u32 {{\n    if ptr.is_null() {{ return 0; }}\n    let value = {read};\n    {discriminant}\n}}"
            ),
        ),
        (
            setter.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Stores a valid {field} discriminant and returns true; a NULL handle or a value that names no variant returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(ptr: {mutable_handle}, value: u32) -> bool {{\n    if ptr.is_null() {{ return false; }}\n    let Some(value) = {conversion} else {{ return false; }};\n    {write}.{field} = value;\n    true\n}}"
            ),
        ),
    ];
}

fn generate_field_accessors(
    struct_name: &str,
    fields: &[StructField],
    seen_names: &mut BTreeSet<String>,
) -> String {
    if PACKAGE_PRIVATE_RUNTIME_STATE.contains(&struct_name) {
        return String::new();
    }
    if DYN_FIELD_VIEWS
        .get()
        .unwrap()
        .iter()
        .any(|view| view.fields_struct == struct_name)
    {
        // Only a dyn view reaches this struct; `generate_dyn_field_view_accessors` serves its fields
        // through the trait handle, and C could never produce the raw pointer.
        return String::new();
    }
    if matches!(struct_name, "NodeFields" | "Node2DFields" | "Node3DFields") {
        // Node views have their own accessors, including their optional fields.
        let scalar_fields: Vec<StructField> = fields
            .iter()
            .filter(|field| is_scalar(&field.ty))
            .map(|field| StructField {
                name: field.name.clone(),
                ty: field.ty.clone(),
            })
            .collect();
        return generate_node_field_accessors(struct_name, &scalar_fields, seen_names);
    }
    let snake = to_snake_case(struct_name);
    let qualified = qualify_type(struct_name);
    let ref_only = is_ref_only_borrow_type(struct_name);
    let mut output = String::new();

    for field in fields {
        for (name, code) in generate_text_node_data_accessors(struct_name, &field.name, &field.ty) {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        for (name, code) in
            generate_particle_emitter_node_data_accessors(struct_name, &field.name, &field.ty)
        {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        for (name, code) in generate_shape_node_data_accessors(struct_name, &field.name, &field.ty)
        {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        for (name, code) in
            generate_bitmap_text_node_data_accessors(struct_name, &field.name, &field.ty)
        {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        for (name, code) in
            generate_tilemap_node_data_accessors(struct_name, &field.name, &field.ty)
        {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        for (name, code) in
            generate_quad_batch_node_data_accessors(struct_name, &field.name, &field.ty)
        {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        for (name, code) in
            generate_scene2d_node_data_accessors(struct_name, &field.name, &field.ty)
        {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        for (name, code) in
            generate_movieclip_node_data_accessors(struct_name, &field.name, &field.ty)
        {
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                output.push_str(&code);
                output.push('\n');
            }
        }
        if is_text_node_data_special_field(struct_name, &field.ty)
            || is_bitmap_text_node_data_special_field(struct_name, &field.ty)
            || is_quad_batch_node_data_special_field(struct_name, &field.ty)
            || is_shape_node_data_special_field(struct_name, &field.ty)
            || is_scene2d_node_data_special_field(struct_name, &field.ty)
        {
            continue;
        }
        if struct_name == "RichTextData" {
            // Every RichTextData field crosses through the FlightNode rich-text accessors above; a
            // raw-record copy would take a pointer C never holds, since the data lives in its node.
            continue;
        }
        if field.ty.starts_with("Option<") {
            for (name, code) in
                generate_node_data_optional_ref_accessors(struct_name, &field.name, &field.ty)
            {
                if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                    output.push_str(&code);
                    output.push('\n');
                }
            }
            // Field-enum and handler-value accessors join the surface only where their record is
            // reachable, so a record C cannot hold gains no uncallable accessors.
            let field_enum = field
                .ty
                .strip_prefix("Option<")
                .and_then(|rest| rest.strip_suffix('>'))
                .is_some_and(|inner| {
                    let inner = strip_crate_paths(&resolve_type_alias(inner.trim()));
                    return is_field_enum(&inner) || is_field_function_value_alias(&inner);
                });
            for (name, code) in generate_optional_field_accessors(
                &snake,
                &qualified,
                ref_only,
                &field.name,
                &field.ty,
            ) {
                if !is_read_only_writer(struct_name, &name) && seen_names.insert(name.clone()) {
                    if field_enum {
                        FIELD_ENUM_ACCESSORS.lock().unwrap().push((name, code));
                    } else {
                        output.push_str(&code);
                        output.push('\n');
                    }
                }
            }
            continue;
        }
        if TEXT_LIST_FIELD_RECORDS.contains(&struct_name) && is_text_list_field(&field.ty) {
            assert!(!ref_only, "{struct_name} text list fields read an owned record");
            for (name, code) in generate_text_list_field_readers(&snake, &qualified, &field.name) {
                if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                    output.push_str(&code);
                    output.push('\n');
                }
            }
            continue;
        }
        if let Some((element, boxed)) = get_scalar_list_field_element(&field.ty) {
            for (name, code) in generate_scalar_list_field_accessors(
                &snake,
                &qualified,
                ref_only,
                &field.name,
                element,
                boxed,
            ) {
                if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                    output.push_str(&code);
                    output.push('\n');
                }
            }
            continue;
        }
        if is_text_field_type(&field.ty) {
            for (name, code) in
                generate_string_field_accessors(&snake, &qualified, ref_only, &field.name)
            {
                if !is_read_only_writer(struct_name, &name) && seen_names.insert(name) {
                    output.push_str(&code);
                    output.push('\n');
                }
            }
            continue;
        }
        if is_known_enum(&field.ty) || is_field_enum(&field.ty) {
            let field_enum = !is_known_enum(&field.ty);
            for (name, code) in generate_enum_field_accessors(
                &snake,
                &qualified,
                ref_only,
                &field.name,
                &field.ty,
                field_enum,
            ) {
                if !is_read_only_writer(struct_name, &name) && seen_names.insert(name.clone()) {
                    if field_enum {
                        FIELD_ENUM_ACCESSORS.lock().unwrap().push((name, code));
                    } else {
                        output.push_str(&code);
                        output.push('\n');
                    }
                }
            }
            continue;
        }
        if is_field_function_value_alias(&strip_crate_paths(&field.ty)) {
            // Like the optional handler fields, a handler value joins the surface only where its
            // record is reachable.
            let (name, code) = generate_function_value_field_getter(
                &snake,
                &qualified,
                ref_only,
                &field.name,
                &field.ty,
            );
            if !is_read_only_writer(struct_name, &name) && seen_names.insert(name.clone()) {
                FIELD_ENUM_ACCESSORS.lock().unwrap().push((name, code));
            }
            continue;
        }
        let getter_name = format!("flight_get_{snake}_{}", field.name);
        let setter_name = format!("flight_set_{snake}_{}", field.name);

        let ffi_ty = &field.ty;

        if seen_names.insert(getter_name.clone()) {
            if ref_only {
                writeln!(
                    output,
                    "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter_name}(ptr: *const std::ffi::c_void) -> {ffi_ty} {{\n    if ptr.is_null() {{ return Default::default(); }}\n    let value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    value.{}\n}}",
                    field.name
                )
                .unwrap();
            } else {
                writeln!(
                    output,
                    "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter_name}(ptr: *const {qualified}) -> {ffi_ty} {{\n    return unsafe {{ &*ptr }}.{};\n}}",
                    field.name
                )
                .unwrap();
            }
        }
        if !is_read_only_writer(struct_name, &setter_name) && seen_names.insert(setter_name.clone()) {
            if ref_only {
                writeln!(
                    output,
                    "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter_name}(ptr: *mut std::ffi::c_void, value: {ffi_ty}) -> {ffi_ty} {{\n    if ptr.is_null() {{ return Default::default(); }}\n    unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner).{} = value;\n    value\n}}",
                    field.name
                )
                .unwrap();
            } else {
                writeln!(
                    output,
                    "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter_name}(ptr: *mut {qualified}, value: {ffi_ty}) -> {ffi_ty} {{\n    unsafe {{ &mut *ptr }}.{} = value;\n    return value;\n}}",
                    field.name
                )
                .unwrap();
            }
        }
    }
    assert!(
        !READ_ONLY_RECORDS.contains(&struct_name)
            || !output.contains(&format!("fn flight_set_{snake}_")),
        "read-only record {struct_name} must not emit a setter"
    );
    output
}

// The first complete node-data batch: text node records. These accessors cross through FlightNode,
// never through a second pointer to the concrete node allocation. Scalar and enum fields copy;
// strings return owned copies; TextFormat fields retain registry-validated shared handles; and the
// TextFormatRange list crosses as one tagged, caller-owned Vec handle whose getter and setter clone
// the records (and therefore each record's TextFormat Ref). Existing public SDK functions keep
// their exact symbol and this fills only the missing half of a field pair.
fn generate_text_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    const TEXT_NODE_TYPES: &[&str] = &["NativeText", "RichText", "TextLabel"];

    let Some(node_name) = struct_name.strip_suffix("Data") else {
        return Vec::new();
    };
    if !TEXT_NODE_TYPES.contains(&node_name) {
        return Vec::new();
    }
    return generate_node_data_value_accessors(node_name, field, ty);
}

// ParticleEmitter2D and ParticleEmitter3D share one data record. Reuse the established node-data
// scalar and optional-Ref ownership rules for both concrete node kinds; only their required scalar
// lists need an additional copy-in/copy-out lowering.
fn generate_particle_emitter_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    if struct_name != "ParticleEmitterData" {
        return Vec::new();
    }
    let mut out = Vec::new();
    for node_name in ["ParticleEmitter2D", "ParticleEmitter3D"] {
        let mut accessors = generate_node_data_value_accessors(node_name, field, ty);
        if accessors.is_empty() {
            accessors = generate_node_data_optional_ref_accessors_for_node(
                node_name,
                field,
                ty,
                &["TextureAtlas"],
            );
        }
        out.extend(accessors);
    }
    out
}

// The Shape package has three concrete node/data pairs. Serve only fields whose existing carrier
// contract is complete: copied scalars, caller-owned cloned Path/ShapeBoundsState Ref handles, and
// an opaque tagged snapshot of the mixed ShapeCommandToken union.
fn generate_shape_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    let node_name = match struct_name {
        "ShapeData" => "Shape",
        "MorphShapeData" => "MorphShape",
        "Scale9ShapeData" => "Scale9Shape",
        _ => return Vec::new(),
    };
    let accessors = generate_node_data_value_accessors(node_name, field, ty);
    if !accessors.is_empty() {
        return accessors;
    }
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    if resolved == "Vec<ShapeCommandToken>" {
        let spec = vec_handle_element("ShapeCommandToken")
            .unwrap_or_else(|reason| panic!("shape command snapshot has no carrier: {reason}"));
        let node_snake = to_snake_case(node_name);
        let node_ty = qualify_type(node_name);
        let getter = format!("flight_get_{node_snake}_{field}");
        let setter = format!("flight_set_{node_snake}_{field}");
        let slug = spec.slug;
        let elem_ty = spec.elem_ty;
        let tag = spec.tag;
        let handle = format!("FfiVecHandle<{elem_ty}>");
        let owned = ownership_doc("owned-return", &format!("flight_vec_{slug}_free"), &handle);
        let access = format!(
            "    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return FAIL; }};\n    let Some(view) = ffi_node_concrete::<{node_ty}>(node) else {{ return FAIL; }};\n"
        );
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns an owned snapshot of {node_name}.data.{field}. Its mixed-union elements remain opaque to C and may only be borrowed through flight_vec_{slug}_get or passed back to ShapeCommandToken consumers. NULL or wrong-kind nodes return NULL.\"]\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> *mut {handle} {{\n{}    let values = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field}.clone();\n    Box::into_raw(Box::new(FfiVecHandle {{ tag: {tag}, values }}))\n}}",
                    access.replace("FAIL", "std::ptr::null_mut()")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Replaces {node_name}.data.{field} with a cloned snapshot and returns true. The caller retains its list handle. The SDK clear path first clears dependent paint bindings and invalidates cached content; NULL, another list family, or a NULL or wrong-kind node returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, values: *const {handle}) -> bool {{\n    let Some(values) = (unsafe {{ ffi_vec_{slug}_values_ref(values) }}) else {{ return false; }};\n    let values = values.clone();\n{}    flight_sdk::clear_shape_commands(&view);\n    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = values;\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }
    if resolved == "ShapeScale9Grid" {
        let node_snake = to_snake_case(node_name);
        let node_ty = qualify_type(node_name);
        let grid_ty = qualify_type(&resolved);
        let getter = format!("flight_get_{node_snake}_{field}");
        let setter = format!("flight_set_{node_snake}_{field}");
        let owned = ownership_doc("owned-return", "flight_free_shape_scale9_grid", &grid_ty);
        let access = format!(
            "    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return FAIL; }};\n    let Some(view) = ffi_node_concrete::<{node_ty}>(node) else {{ return FAIL; }};\n"
        );
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns an owned copy of {node_name}.data.{field}, or NULL for a NULL or wrong-kind node.\"]\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> *mut {grid_ty} {{\n{}    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field};\n    Box::into_raw(Box::new(value))\n}}",
                    access.replace("FAIL", "std::ptr::null_mut()")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Copies value into {node_name}.data.{field}, invalidates node content and returns true. The caller retains value; NULL values and NULL or wrong-kind nodes return false and change nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: *const {grid_ty}) -> bool {{\n{}    let Some(value) = (unsafe {{ value.as_ref() }}).copied() else {{ return false; }};\n    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = value;\n    let target: flight_sdk::NodeRef = view.clone();\n    flight_sdk::invalidate_content(&target);\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }
    generate_node_data_required_ref_accessors_for_node(node_name, field, ty, &["ShapeBoundsState"])
}

// BitmapText's public SDK setters already encode invalidation and optional-value semantics. Fill
// only their missing getters here: copied values, owned strings, and a caller-owned cloned
// GlyphSource handle. Optional scalars preserve the SDK setters' established sentinels.
fn generate_bitmap_text_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    if struct_name != "BitmapTextData" {
        return Vec::new();
    }

    let node_name = "BitmapText";
    let getter = format!("flight_get_bitmap_text_{field}");
    let access = "    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return FAIL; };\n    let Some(view) = ffi_node_concrete::<flight_sdk::BitmapText>(node) else { return FAIL; };\n";
    match field {
        "max_lines" => {
            return vec![(
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns BitmapText.data.max_lines, or -1 when absent or for a NULL or wrong-kind node handle. Values above i64::MAX saturate to i64::MAX.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> i64 {{\n{}    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.max_lines;\n    value.map_or(-1, |value| i64::try_from(value).unwrap_or(i64::MAX))\n}}",
                    access.replace("FAIL", "-1")
                ),
            )];
        }
        "wrap_width" => {
            return vec![(
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns BitmapText.data.wrap_width, or NaN when absent or for a NULL or wrong-kind node handle.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> f32 {{\n{}    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.wrap_width;\n    value.unwrap_or(f32::NAN)\n}}",
                    access.replace("FAIL", "f32::NAN")
                ),
            )];
        }
        _ => {}
    }

    let mut accessors = generate_node_data_value_accessors(node_name, field, ty);
    if accessors.is_empty() {
        accessors = generate_node_data_optional_ref_accessors_for_node(
            node_name,
            field,
            ty,
            &["GlyphSource"],
        );
    }
    accessors
}

// Tilemap's scalar grid metadata and tile ids copy through FlightNode. Its optional atlas uses the
// existing caller-owned cloned TextureAtlas carrier. columns and rows delegate writes to the
// established resize verb so they update together with tiles; material_data remains blocked until
// its nested optional trait-object list has a tagged carrier.
fn generate_tilemap_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    if struct_name != "TilemapData" {
        return Vec::new();
    }
    let mut accessors = generate_node_data_value_accessors("Tilemap", field, ty);
    if matches!(field, "columns" | "rows") {
        accessors.retain(|(name, _)| name.starts_with("flight_get_"));
        let setter = format!("flight_set_tilemap_{field}");
        let other = if field == "columns" {
            "rows"
        } else {
            "columns"
        };
        let arguments = if field == "columns" {
            "value, other"
        } else {
            "other, value"
        };
        accessors.push((
            setter.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Resizes Tilemap.data.{field} through the SDK resize verb so columns, rows and tiles remain coherent. Negative or overflowing dimensions, or a NULL or wrong-kind node handle, return false and change nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: i32) -> bool {{\n    if value < 0 {{ return false; }}\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};\n    let Some(view) = ffi_node_concrete::<flight_sdk::Tilemap>(node) else {{ return false; }};\n    let mut target = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);\n    let other = target.data.{other};\n    if other < 0 || value.checked_mul(other).is_none() {{ return false; }}\n    flight_sdk::resize_tilemap(&mut *target, {arguments});\n    true\n}}"
            ),
        ));
    }
    if accessors.is_empty() {
        accessors = generate_node_data_optional_ref_accessors_for_node(
            "Tilemap",
            field,
            ty,
            &["TextureAtlas"],
        );
    }
    accessors
}

// QuadBatch's coherent scalar fields cross through FlightNode. The optional atlas reuses the
// caller-owned cloned TextureAtlas carrier, instance_count delegates writes to the SDK resize verb,
// and the SDK transform-type setter remains authoritative for re-striding the buffer. Raw ids and
// transforms stay blocked because whole-buffer replacement lacks an invariant-preserving contract;
// material_data still needs a tagged carrier.
fn generate_quad_batch_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    if struct_name != "QuadBatchData" {
        return Vec::new();
    }
    if matches!(field, "ids" | "transforms") {
        return Vec::new();
    }
    let mut accessors = generate_node_data_value_accessors("QuadBatch", field, ty);
    if field == "instance_count" {
        accessors.retain(|(name, _)| name.starts_with("flight_get_"));
        accessors.push((
            "flight_set_quad_batch_instance_count".to_string(),
            "#[doc = \"flight-ffi contract|Resizes QuadBatch.data.instance_count through the SDK resize verb so ids and transforms retain sufficient capacity. A NULL or wrong-kind node handle returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_set_quad_batch_instance_count(node: *mut FlightNode, value: usize) -> bool {\n    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };\n    let Some(view) = ffi_node_concrete::<flight_sdk::QuadBatch>(node) else { return false; };\n    let mut target = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);\n    flight_sdk::resize_quad_batch(&mut *target, value);\n    true\n}"
                .to_string(),
        ));
    }
    if accessors.is_empty() {
        accessors = generate_node_data_optional_ref_accessors_for_node(
            "QuadBatch",
            field,
            ty,
            &["TextureAtlas"],
        );
    }
    accessors
}

fn generate_scene2d_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    if struct_name == "HtmlViewData" && matches!(field, "height" | "width") && ty == "f64" {
        let getter = format!("flight_get_html_view_{field}");
        let setter = format!("flight_set_html_view_{field}");
        let other = if field == "height" { "width" } else { "height" };
        let arguments = if field == "height" {
            "other, value"
        } else {
            "value, other"
        };
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns HtmlView.data.{field}, or 0 for a NULL or wrong-kind node handle.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> f64 {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return 0.0; }};\n    let Some(view) = ffi_node_concrete::<flight_sdk::HtmlView>(node) else {{ return 0.0; }};\n    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    value.data.{field}\n}}"
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Assigns HtmlView.data.{field} through set_html_view_size so local bounds are invalidated. A NULL or wrong-kind node handle returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: f64) -> bool {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};\n    let Some(view) = ffi_node_concrete::<flight_sdk::HtmlView>(node) else {{ return false; }};\n    let other = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{other};\n    flight_sdk::set_html_view_size(&view, {arguments});\n    true\n}}"
                ),
            ),
        ];
    }
    if struct_name == "Scale9SpriteData" && field == "scale9_grid" && ty == "Rectangle" {
        return vec![
            (
                "flight_get_scale9_sprite_scale9_grid".to_string(),
                "#[doc = \"flight-ffi contract|Returns a caller-owned copy of Scale9Sprite.data.scale9_grid, or NULL for a NULL or wrong-kind node handle. Release it with flight_free_rectangle.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_rectangle|flight_sdk::Rectangle\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_get_scale9_sprite_scale9_grid(node: *const FlightNode) -> *mut flight_sdk::Rectangle {\n    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };\n    let Some(view) = ffi_node_concrete::<flight_sdk::Scale9Sprite>(node) else { return std::ptr::null_mut(); };\n    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.scale9_grid.clone();\n    Box::into_raw(Box::new(value))\n}"
                    .to_string(),
            ),
            (
                "flight_set_scale9_sprite_scale9_grid".to_string(),
                "#[doc = \"flight-ffi contract|Copies scale9_grid into Scale9Sprite.data.scale9_grid and returns true. The rectangle remains caller-owned; a NULL rectangle, or a NULL or wrong-kind node handle, returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_set_scale9_sprite_scale9_grid(node: *mut FlightNode, scale9_grid: *const flight_sdk::Rectangle) -> bool {\n    if scale9_grid.is_null() { return false; }\n    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };\n    let Some(view) = ffi_node_concrete::<flight_sdk::Scale9Sprite>(node) else { return false; };\n    let value = unsafe { &*scale9_grid }.clone();\n    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.scale9_grid = value;\n    true\n}"
                    .to_string(),
            ),
        ];
    }
    return Vec::new();
}

fn generate_movieclip_node_data_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    if struct_name == "MovieClipData" && field == "timeline" {
        return generate_node_data_optional_ref_accessors_for_node(
            "MovieClip",
            field,
            ty,
            &["Timeline"],
        );
    }
    return Vec::new();
}

fn generate_node_data_value_accessors(
    node_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    assert!(
        NODE_TYPES
            .get()
            .is_some_and(|nodes| nodes.contains_key(node_name)),
        "{node_name} is in a node-data accessor batch but is not a discovered node"
    );

    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let node_snake = to_snake_case(node_name);
    let node_ty = qualify_type(node_name);
    let getter = format!("flight_get_{node_snake}_{field}");
    let setter = format!("flight_set_{node_snake}_{field}");
    let access = format!(
        "    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return FAIL; }};\n    let Some(view) = ffi_node_concrete::<{node_ty}>(node) else {{ return FAIL; }};\n"
    );

    if is_scalar(&resolved) {
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns {node_name}.data.{field}, or its zero value for a NULL or wrong-kind node handle.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> {resolved} {{\n{}    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    value.data.{field}\n}}",
                    access.replace("FAIL", "Default::default()")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Assigns {node_name}.data.{field} and returns true; a NULL or wrong-kind node handle returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: {resolved}) -> bool {{\n{}    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = value;\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }

    if let Some((element, boxed)) = get_scalar_list_field_element(&resolved) {
        let collect = if boxed {
            "unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec().into_boxed_slice()"
        } else {
            "unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec()"
        };
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Reports the {node_name}.data.{field} length through len and copies at most capacity elements into out; either may be NULL. Returns false for a NULL or wrong-kind node handle.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode, out: *mut {element}, capacity: usize, len: *mut usize) -> bool {{\n{}    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    if !len.is_null() {{ unsafe {{ *len = value.data.{field}.len(); }} }}\n    if !out.is_null() {{\n        for (index, item) in value.data.{field}.iter().take(capacity).enumerate() {{ unsafe {{ *out.add(index) = *item; }} }}\n    }}\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Replaces {node_name}.data.{field} with a copy of len elements and returns true; NULL values with nonzero len, or a NULL or wrong-kind node handle, returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, values: *const {element}, len: usize) -> bool {{\n    if values.is_null() && len != 0 {{ return false; }}\n    let values = {collect};\n{}    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = values;\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }

    if is_known_enum(&resolved) {
        let conversion = get_enum_conversion(&resolved, "value");
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns the {node_name}.data.{field} discriminant, or 0 for a NULL or wrong-kind node handle.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> u32 {{\n{}    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    value.data.{field} as u32\n}}",
                    access.replace("FAIL", "0")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Assigns a valid {node_name}.data.{field} discriminant and returns true; an unknown discriminant or NULL or wrong-kind node handle returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: u32) -> bool {{\n    let Some(value) = {conversion} else {{ return false; }};\n{}    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = value;\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }

    if is_text_field_type(&resolved) {
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns an owned copy of {node_name}.data.{field}, or NULL for a NULL or wrong-kind node handle. Release it with flight_free_string.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> *mut std::ffi::c_char {{\n{}    let text = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field}.clone();\n    std::ffi::CString::new(text).unwrap_or_default().into_raw()\n}}",
                    access.replace("FAIL", "std::ptr::null_mut()")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Copies borrowed UTF-8 text into {node_name}.data.{field} and returns true; NULL text, invalid UTF-8, or a NULL or wrong-kind node handle returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, text: *const std::ffi::c_char) -> bool {{\n    let Some(text) = (unsafe {{ ffi_c_str(text) }}) else {{ return false; }};\n    let text = text.to_string();\n{}    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = text;\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }

    if simple_ref_inner(&resolved).as_deref() == Some("TextFormat") {
        let registry_contract = "Handles are registry tokens, never pointers, and no token is ever reissued: a NULL, freed, forged or other-family handle is refused with the failure value and nothing is read or changed.";
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|{registry_contract}\"]\n#[doc = \"flight-ffi contract|Returns an owned clone of {node_name}.data.{field}, or NULL for a NULL or wrong-kind node handle.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_text_format_ref|flight_sdk::Ref<flight_sdk::TextFormat>\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> *mut std::ffi::c_void {{\n{}    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field}.clone();\n    ffi_issue_text_format(value)\n}}",
                    access.replace("FAIL", "std::ptr::null_mut()")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|{registry_contract}\"]\n#[doc = \"flight-ffi contract|Assigns {node_name}.data.{field} from a cloned TextFormat handle and returns true. The caller retains its handle; a stale, forged or other-family value, or a NULL or wrong-kind node handle, returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: *const std::ffi::c_void) -> bool {{\n    let Some(value) = ffi_resolve_text_format(value) else {{ return false; }};\n    let value = unsafe {{ &*value }}.clone();\n{}    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = value;\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }

    if resolved == "Vec<TextFormatRange>" {
        let spec = vec_handle_element("TextFormatRange")
            .unwrap_or_else(|reason| panic!("text node-data range list has no carrier: {reason}"));
        let slug = spec.slug;
        let elem_ty = spec.elem_ty;
        let tag = spec.tag;
        let handle = format!("FfiVecHandle<{elem_ty}>");
        let owned = ownership_doc("owned-return", &format!("flight_vec_{slug}_free"), &handle);
        return vec![
            (
                getter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Returns an owned snapshot of {node_name}.data.{field}; each record and its TextFormat handle are cloned. NULL or wrong-kind nodes return NULL.\"]\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> *mut {handle} {{\n{}    let values = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field}.clone();\n    Box::into_raw(Box::new(FfiVecHandle {{ tag: {tag}, values }}))\n}}",
                    access.replace("FAIL", "std::ptr::null_mut()")
                ),
            ),
            (
                setter.clone(),
                format!(
                    "#[doc = \"flight-ffi contract|Replaces {node_name}.data.{field} with a cloned snapshot and returns true. The caller retains its list handle; NULL, another list family, or a NULL or wrong-kind node returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, values: *const {handle}) -> bool {{\n    let Some(values) = (unsafe {{ ffi_vec_{slug}_values_ref(values) }}) else {{ return false; }};\n    let values = values.clone();\n{}    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = values;\n    true\n}}",
                    access.replace("FAIL", "false")
                ),
            ),
        ];
    }

    Vec::new()
}

fn generate_node_data_required_ref_accessors_for_node(
    node_name: &str,
    field: &str,
    ty: &str,
    additional_carriers: &[&str],
) -> Vec<(String, String)> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    if resolved.starts_with("Option<") {
        return Vec::new();
    }
    let Some(carrier) = simple_ref_inner(&resolved) else {
        return Vec::new();
    };
    if !is_canonical_ref_carrier(&carrier) && !additional_carriers.contains(&carrier.as_str()) {
        return Vec::new();
    }

    let node_snake = to_snake_case(node_name);
    let carrier_snake = to_snake_case(&carrier);
    let getter = format!("flight_get_{node_snake}_{field}");
    let setter = format!("flight_set_{node_snake}_{field}");
    let node_ty = qualify_type(node_name);
    let carrier_ty = qualify_type(&carrier);
    return vec![
        (
            getter.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Returns an owned clone of {node_name}.data.{field}, or NULL for a NULL or wrong-kind node handle. Release it with flight_free_{carrier_snake}_ref.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_{carrier_snake}_ref|flight_sdk::Ref<{carrier_ty}>\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> *mut std::ffi::c_void {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return std::ptr::null_mut(); }};\n    let Some(view) = ffi_node_concrete::<{node_ty}>(node) else {{ return std::ptr::null_mut(); }};\n    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field}.clone();\n    Box::into_raw(Box::new(value)) as *mut std::ffi::c_void\n}}"
            ),
        ),
        (
            setter.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Assigns {node_name}.data.{field} from a cloned {carrier} handle and returns true. The caller retains its handle; NULL values, or a NULL or wrong-kind node handle, return false and change nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: *const std::ffi::c_void) -> bool {{\n    if value.is_null() {{ return false; }}\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};\n    let Some(view) = ffi_node_concrete::<{node_ty}>(node) else {{ return false; }};\n    let value = unsafe {{ &*(value as *const flight_sdk::Ref<{carrier_ty}>) }}.clone();\n    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = value;\n    true\n}}"
            ),
        ),
    ];
}

// A node kind's public `data: KindData` is reached through FlightNode, never by exposing a second
// pointer to the concrete node allocation. Optional canonical `Ref<T>` fields clone one shared
// handle in each direction: get returns an owned handle, set borrows and retains its own clone, and
// NULL clears the field. The `KindData` suffix convention is admitted only when Kind is in the
// discovered Node inventory, so unrelated records ending in Data keep their ordinary accessors.
fn generate_node_data_optional_ref_accessors(
    struct_name: &str,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    let Some(node_name) = struct_name.strip_suffix("Data") else {
        return Vec::new();
    };
    if !NODE_TYPES
        .get()
        .is_some_and(|nodes| nodes.contains_key(node_name))
    {
        return Vec::new();
    }
    return generate_node_data_optional_ref_accessors_for_node(node_name, field, ty, &[]);
}

fn generate_node_data_optional_ref_accessors_for_node(
    node_name: &str,
    field: &str,
    ty: &str,
    additional_carriers: &[&str],
) -> Vec<(String, String)> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    if !resolved.starts_with("Option<") {
        return Vec::new();
    }
    let Some(carrier) = simple_ref_inner(&resolved) else {
        return Vec::new();
    };
    if !is_canonical_ref_carrier(&carrier) && !additional_carriers.contains(&carrier.as_str()) {
        return Vec::new();
    }

    let node_snake = to_snake_case(node_name);
    let carrier_snake = to_snake_case(&carrier);
    let getter = format!("flight_get_{node_snake}_{field}");
    let setter = format!("flight_set_{node_snake}_{field}");
    let node_ty = qualify_type(node_name);
    let carrier_ty = qualify_type(&carrier);
    return vec![
        (
            getter.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Returns an owned clone of {node_name}.data.{field}, or NULL when absent, the node handle is NULL, or the node has another kind. Release a non-NULL result with flight_free_{carrier_snake}_ref.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_{carrier_snake}_ref|flight_sdk::Ref<{carrier_ty}>\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> *mut std::ffi::c_void {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return std::ptr::null_mut(); }};\n    let Some(view) = ffi_node_concrete::<{node_ty}>(node) else {{ return std::ptr::null_mut(); }};\n    let value = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field}.clone();\n    match value {{\n        Some(value) => Box::into_raw(Box::new(value)) as *mut std::ffi::c_void,\n        None => std::ptr::null_mut(),\n    }}\n}}"
            ),
        ),
        (
            setter.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Assigns {node_name}.data.{field} without implicit invalidation. NULL clears it; a non-NULL {carrier} handle remains caller-owned and is cloned. A NULL or wrong-kind node handle returns false and changes nothing; true means assigned or cleared.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: *const std::ffi::c_void) -> bool {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};\n    let Some(view) = ffi_node_concrete::<{node_ty}>(node) else {{ return false; }};\n    let value = if value.is_null() {{ None }} else {{ Some(unsafe {{ &*(value as *const flight_sdk::Ref<{carrier_ty}>) }}.clone()) }};\n    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).data.{field} = value;\n    true\n}}"
            ),
        ),
    ];
}

// The scalar element of a required list field, `Vec<T>` or `Box<[T]>`, and whether it is boxed.
fn get_scalar_list_field_element(ty: &str) -> Option<(&str, bool)> {
    if let Some(element) = ty
        .strip_prefix("Vec<")
        .and_then(|rest| rest.strip_suffix('>'))
        .map(str::trim)
    {
        return is_scalar(element).then_some((element, false));
    }
    let element = ty
        .strip_prefix("Box<[")
        .and_then(|rest| rest.strip_suffix("]>"))
        .map(str::trim)?;
    return is_scalar(element).then_some((element, true));
}

// Accessors for one required scalar list field. `get` reports the length through `len` and copies
// at most `capacity` elements into `out` (either may be NULL, so a caller can size its buffer
// first) and returns true; a NULL handle returns false. `set` replaces the list with a copy of `len`
// elements and returns true; a NULL handle, or NULL values with a nonzero len, returns false and
// changes nothing. The elements are copied before the handle is locked, so a caller may pass
// elements the field holds.
fn generate_scalar_list_field_accessors(
    snake: &str,
    qualified: &str,
    ref_only: bool,
    field: &str,
    element: &str,
    boxed: bool,
) -> Vec<(String, String)> {
    let c_field = field.trim_start_matches("r#");
    let get = format!("flight_get_{snake}_{c_field}");
    let set = format!("flight_set_{snake}_{c_field}");
    let (get_param, read, set_param, write) = if ref_only {
        (
            "ptr: *const std::ffi::c_void".to_string(),
            format!(
                "    let value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n"
            ),
            "ptr: *mut std::ffi::c_void".to_string(),
            format!(
                "    let mut value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner);\n"
            ),
        )
    } else {
        (
            format!("ptr: *const {qualified}"),
            "    let value = unsafe { &*ptr };\n".to_string(),
            format!("ptr: *mut {qualified}"),
            "    let value = unsafe { &mut *ptr };\n".to_string(),
        )
    };
    let collect = if boxed {
        "unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec().into_boxed_slice()"
    } else {
        "unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec()"
    };
    return vec![
        (
            get.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Reports the {c_field} length through len and copies at most capacity elements into out; either may be NULL. Returns false only for a NULL handle.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {get}({get_param}, out: *mut {element}, capacity: usize, len: *mut usize) -> bool {{\n    if ptr.is_null() {{ return false; }}\n{read}    if !len.is_null() {{ unsafe {{ *len = value.{field}.len(); }} }}\n    if !out.is_null() {{\n        for (index, item) in value.{field}.iter().take(capacity).enumerate() {{ unsafe {{ *out.add(index) = *item; }} }}\n    }}\n    true\n}}"
            ),
        ),
        (
            set.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Replaces {c_field} with a copy of len elements and returns true; a NULL handle, or NULL values with a nonzero len, returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {set}({set_param}, values: *const {element}, len: usize) -> bool {{\n    if ptr.is_null() || (values.is_null() && len != 0) {{ return false; }}\n    let values = {collect};\n{write}    value.{field} = values;\n    true\n}}"
            ),
        ),
    ];
}

// Whether a required record field is plain text: `String` or an alias of it. A `Kind`, or a family
// alias of it, is excluded: a kind identifier is the identity kind dispatch reads, assigned when the
// value is created.
fn is_text_field_type(ty: &str) -> bool {
    let kind_alias = SCALAR_ALIASES
        .get()
        .is_some_and(|aliases| aliases.get(ty).is_some_and(|target| target == "Kind"));
    return ty != "Kind" && !kind_alias && resolve_type_alias(ty) == "String";
}

// Accessors for one required `String` field: `get` returns an owned copy of the text, released with
// `flight_free_string`, and NULL for a NULL handle; `set` copies borrowed UTF-8 text into the field
// and returns true, while a NULL handle, NULL text or invalid UTF-8 returns false and changes
// nothing. The text is read before the handle is locked, so a caller may pass text the field holds.
fn generate_string_field_accessors(
    snake: &str,
    qualified: &str,
    ref_only: bool,
    field: &str,
) -> Vec<(String, String)> {
    // A raw identifier (`r#type`) keeps its prefix for the field access and drops it from C names.
    let c_field = field.trim_start_matches("r#");
    let get = format!("flight_get_{snake}_{c_field}");
    let set = format!("flight_set_{snake}_{c_field}");
    let (get_param, read, set_param, write) = if ref_only {
        (
            "ptr: *const std::ffi::c_void".to_string(),
            format!(
                "    let value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n"
            ),
            "ptr: *mut std::ffi::c_void".to_string(),
            format!(
                "    let mut value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner);\n"
            ),
        )
    } else {
        (
            format!("ptr: *const {qualified}"),
            "    let value = unsafe { &*ptr };\n".to_string(),
            format!("ptr: *mut {qualified}"),
            "    let value = unsafe { &mut *ptr };\n".to_string(),
        )
    };
    return vec![
        (
            get.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Returns an owned copy of the {c_field} text, or NULL for a NULL handle.\"]\n#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {get}({get_param}) -> *mut std::ffi::c_char {{\n    if ptr.is_null() {{ return std::ptr::null_mut(); }}\n{read}    std::ffi::CString::new(value.{field}.as_str()).unwrap_or_default().into_raw()\n}}"
            ),
        ),
        (
            set.clone(),
            format!(
                "#[doc = \"flight-ffi contract|Copies the borrowed UTF-8 text into {c_field} and returns true; a NULL handle, NULL text or invalid UTF-8 returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {set}({set_param}, text: *const std::ffi::c_char) -> bool {{\n    if ptr.is_null() {{ return false; }}\n    let Some(text) = (unsafe {{ ffi_c_str(text) }}) else {{ return false; }};\n    let text = text.to_string();\n{write}    value.{field} = text;\n    true\n}}"
            ),
        ),
    ];
}

// The getter for one required handler-value field: an owned clone of the value, released with the
// alias's generated free, and NULL for a NULL handle. There is no setter: a record that carries its
// own handler (a memory sink's sink) is built around it.
fn generate_function_value_field_getter(
    snake: &str,
    qualified: &str,
    ref_only: bool,
    field: &str,
    ty: &str,
) -> (String, String) {
    let alias = qualify_type(&strip_crate_paths(ty));
    let free = format!("flight_free_{}", boxed_free_suffix(&alias));
    let name = format!("flight_get_{snake}_{field}");
    let (param, read) = if ref_only {
        (
            "ptr: *const std::ffi::c_void".to_string(),
            format!(
                "    let value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n"
            ),
        )
    } else {
        (
            format!("ptr: *const {qualified}"),
            "    let value = unsafe { &*ptr };\n".to_string(),
        )
    };
    let code = format!(
        "#[doc = \"flight-ffi contract|Returns an owned copy of the {field} handler value, or NULL for a NULL handle.\"]\n{}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({param}) -> *mut {alias} {{\n    if ptr.is_null() {{ return std::ptr::null_mut(); }}\n{read}    let out: {alias} = value.{field}.clone();\n    return Box::into_raw(Box::new(out));\n}}",
        ownership_doc("owned-return", &free, &alias)
    );
    return (name, code);
}

// Accessors for one optional field: `has`, `get`, `set` and `clear`, so C can tell an absent value
// from a present false, zero or empty string. Every accessor returns false (or NULL) for a NULL
// handle and changes nothing. Scalars, enums (as their u32 discriminant), strings, scalar lists and
// lists of plain records lower; any other optional shape has no accessors.
fn generate_optional_field_accessors(
    snake: &str,
    qualified: &str,
    ref_only: bool,
    field: &str,
    ty: &str,
) -> Vec<(String, String)> {
    let resolved = strip_crate_paths(&resolve_type_alias(ty.trim()));
    let Some(inner) = resolved
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
        .map(str::trim)
    else {
        return Vec::new();
    };
    let handle = |mutable: bool| -> (String, String) {
        if ref_only {
            let pointer = if mutable { "*mut" } else { "*const" };
            let lock = if mutable { "write" } else { "read" };
            let binding = if mutable { "mut " } else { "" };
            return (
                format!("ptr: {pointer} std::ffi::c_void"),
                format!(
                    "    if ptr.is_null() {{ return FAIL; }}\n    let {binding}value = unsafe {{ &*(ptr as *const flight_sdk::Ref<{qualified}>) }}.{lock}().unwrap_or_else(std::sync::PoisonError::into_inner);\n"
                ),
            );
        }
        if mutable {
            return (
                format!("ptr: *mut {qualified}"),
                "    if ptr.is_null() { return FAIL; }\n    let value = unsafe { &mut *ptr };\n"
                    .to_string(),
            );
        }
        return (
            format!("ptr: *const {qualified}"),
            "    if ptr.is_null() { return FAIL; }\n    let value = unsafe { &*ptr };\n"
                .to_string(),
        );
    };
    let wrapper = |name: &str, mutable: bool, params: &str, ret: &str, fail: &str, body: &str| {
        let (handle_param, access) = handle(mutable);
        let params = if params.is_empty() {
            handle_param
        } else {
            format!("{handle_param}, {params}")
        };
        let access = access.replace("FAIL", fail);
        let ownership = if ret == "*mut std::ffi::c_char" {
            "#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n"
        } else {
            ""
        };
        return (
            name.to_string(),
            format!(
                "{ownership}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({params}) -> {ret} {{\n{access}{body}\n}}"
            ),
        );
    };
    let has = format!("flight_has_{snake}_{field}");
    let get = format!("flight_get_{snake}_{field}");
    let set = format!("flight_set_{snake}_{field}");
    let clear = format!("flight_clear_{snake}_{field}");
    let mut out = vec![
        wrapper(
            &has,
            false,
            "",
            "bool",
            "false",
            &format!("    value.{field}.is_some()"),
        ),
        wrapper(
            &clear,
            true,
            "",
            "bool",
            "false",
            &format!("    value.{field} = None;\n    true"),
        ),
    ];
    if is_scalar(inner) {
        out.push(wrapper(&get, false, &format!("out: *mut {inner}"), "bool", "false", &format!(
            "    match value.{field} {{\n        Some(present) => {{ if !out.is_null() {{ unsafe {{ *out = present; }} }} true }}\n        None => false,\n    }}"
        )));
        out.push(wrapper(
            &set,
            true,
            &format!("present: {inner}"),
            "bool",
            "false",
            &format!("    value.{field} = Some(present);\n    true"),
        ));
        return out;
    }
    if is_known_enum(inner) {
        let conversion = get_enum_conversion(inner, "present");
        out.push(wrapper(&get, false, "out: *mut u32", "bool", "false", &format!(
            "    match &value.{field} {{\n        // A known enum is a fieldless `#[repr(u32)]` enum: its value is its u32 discriminant.\n        Some(present) => {{ if !out.is_null() {{ unsafe {{ *out = *(present as *const _ as *const u32); }} }} true }}\n        None => false,\n    }}"
        )));
        out.push(wrapper(&set, true, "present: u32", "bool", "false", &format!(
            "    let Some(present) = {conversion} else {{ return false; }};\n    value.{field} = Some(present);\n    true"
        )));
        return out;
    }
    if is_field_enum(inner) {
        let conversion = get_field_enum_conversion(inner, "present");
        out.push(wrapper(&get, false, "out: *mut u32", "bool", "false", &format!(
            "    match value.{field} {{\n        // A field enum is a fieldless `Copy` `#[repr(u8)]` enum: its discriminant is read by value.\n        Some(present) => {{ if !out.is_null() {{ unsafe {{ *out = present as u32; }} }} true }}\n        None => false,\n    }}"
        )));
        out.push(wrapper(&set, true, "present: u32", "bool", "false", &format!(
            "    let Some(present) = {conversion} else {{ return false; }};\n    value.{field} = Some(present);\n    true"
        )));
        return out;
    }
    if is_field_function_value_alias(inner) {
        // A handler field holds a function value: C reads a fresh owned copy of the alias's box,
        // NULL when absent, and sets one from any box it holds, which it keeps.
        let alias = qualify_type(inner);
        let free = format!("flight_free_{}", boxed_free_suffix(&alias));
        let (_, getter_code) = wrapper(
            &get,
            false,
            "",
            &format!("*mut {alias}"),
            "std::ptr::null_mut()",
            &format!(
                "    match &value.{field} {{\n        Some(present) => Box::into_raw(Box::new(present.clone())),\n        None => std::ptr::null_mut(),\n    }}"
            ),
        );
        out.push((
            get.clone(),
            format!(
                "{}{getter_code}",
                ownership_doc("owned-return", &free, &alias)
            ),
        ));
        out.push(wrapper(&set, true, &format!("present: *const {alias}"), "bool", "false", &format!(
            "    if present.is_null() {{ return false; }}\n    value.{field} = Some(unsafe {{ (*present).clone() }});\n    true"
        )));
        return out;
    }
    if OPTIONAL_RECORD_FIELD_TYPES.contains(&inner) {
        // An optional caller-authored record crosses as copies: C reads a fresh owned clone, NULL
        // when absent, and sets the field from any record it holds, which it keeps and frees.
        let record = qualify_type(inner);
        let free = format!("flight_free_{}", boxed_free_suffix(&record));
        let (_, getter_code) = wrapper(
            &get,
            false,
            "",
            &format!("*mut {record}"),
            "std::ptr::null_mut()",
            &format!(
                "    match &value.{field} {{\n        Some(present) => Box::into_raw(Box::new(present.clone())),\n        None => std::ptr::null_mut(),\n    }}"
            ),
        );
        out.push((
            get.clone(),
            format!(
                "{}{getter_code}",
                ownership_doc("owned-return", &free, &record)
            ),
        ));
        out.push(wrapper(&set, true, &format!("present: *const {record}"), "bool", "false", &format!(
            "    if present.is_null() {{ return false; }}\n    value.{field} = Some(unsafe {{ (*present).clone() }});\n    true"
        )));
        return out;
    }
    if inner == "String" {
        out.push(wrapper(&get, false, "", "*mut std::ffi::c_char", "std::ptr::null_mut()", &format!(
            "    match &value.{field} {{\n        Some(present) => std::ffi::CString::new(present.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}"
        )));
        // The text is read before the handle is locked: NULL or invalid UTF-8 changes nothing.
        let (handle_param, access) = handle(true);
        let access = access.replace("FAIL", "false");
        out.push((set.clone(), format!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {set}({handle_param}, present: *const std::ffi::c_char) -> bool {{\n    let Some(present) = (unsafe {{ ffi_c_str(present) }}) else {{ return false; }};\n{access}    value.{field} = Some(present.to_string());\n    true\n}}"
        )));
        return out;
    }
    if let Some(variants) = PAYLOAD_ENUMS.get().and_then(|enums| enums.get(inner)) {
        // A payload enum lowers read-only, as its variant index, -1 when absent, plus one reader
        // per variant whose payload C can hold: text as an owned copy, an `ArrayBuffer` copied out.
        // No `clear`: these fields include renderer runtime state C must not reset.
        out.retain(|(name, _)| *name != clear);
        let enum_ty = qualify_type(inner);
        out.push(wrapper(&format!("{get}_kind"), false, "", "i64", "-1", &format!(
            "    match &value.{field} {{\n        Some(present) => match present {{\n{}\n        }},\n        None => -1,\n    }}",
            variants
                .iter()
                .enumerate()
                .map(|(index, (variant, payload))| {
                    let pattern = if payload.is_some() { "(_)" } else { "" };
                    format!("            {enum_ty}::{variant}{pattern} => {index},")
                })
                .collect::<Vec<_>>()
                .join("\n")
        )));
        for (variant, payload) in variants {
            let reader = format!("{get}_{}", to_snake_case(variant));
            match payload.as_deref() {
                Some("String") => out.push(wrapper(&reader, false, "", "*mut std::ffi::c_char", "std::ptr::null_mut()", &format!(
                    "    match &value.{field} {{\n        Some({enum_ty}::{variant}(text)) => std::ffi::CString::new(text.as_str()).unwrap_or_default().into_raw(),\n        _ => std::ptr::null_mut(),\n    }}"
                ))),
                Some("ArrayBuffer") => out.push(wrapper(&reader, false, "out: *mut u8, capacity: usize, len: *mut usize", "bool", "false", &format!(
                    "    let Some({enum_ty}::{variant}(buffer)) = &value.{field} else {{ return false; }};\n    let storage = flight_sdk::get_array_buffer_storage(buffer);\n    let bytes = storage.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    if !len.is_null() {{ unsafe {{ *len = bytes.len(); }} }}\n    if !out.is_null() {{\n        for (index, byte) in bytes.iter().take(capacity).enumerate() {{ unsafe {{ *out.add(index) = *byte; }} }}\n    }}\n    true"
                ))),
                _ => {}
            }
        }
        return out;
    }
    let (list, shared) = match inner
        .strip_prefix("Arc<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        Some(list) => (list.trim(), true),
        None => (inner, false),
    };
    let Some(element) = list
        .strip_prefix("Vec<")
        .and_then(|rest| rest.strip_suffix('>'))
        .map(str::trim)
    else {
        return Vec::new();
    };
    let wrap = |expression: String| {
        if shared {
            format!("std::sync::Arc::new({expression})")
        } else {
            expression
        }
    };
    if is_scalar(element) {
        out.push(wrapper(&get, false, &format!("out: *mut {element}, capacity: usize, len: *mut usize"), "bool", "false", &format!(
            "    let Some(present) = &value.{field} else {{ return false; }};\n    if !len.is_null() {{ unsafe {{ *len = present.len(); }} }}\n    if !out.is_null() {{\n        for (index, item) in present.iter().take(capacity).enumerate() {{ unsafe {{ *out.add(index) = *item; }} }}\n    }}\n    true"
        )));
        let values = wrap("unsafe { ffi_slice_from_raw_parts(values, len) }.to_vec()".to_string());
        let (handle_param, access) = handle(true);
        let access = access.replace("FAIL", "false");
        out.push((set.clone(), format!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {set}({handle_param}, values: *const {element}, len: usize) -> bool {{\n    if values.is_null() && len != 0 {{ return false; }}\n{access}    value.{field} = Some({values});\n    true\n}}"
        )));
        return out;
    }
    let Some(record) = RECORD_TYPES.get().and_then(|records| records.get(element)) else {
        return Vec::new();
    };
    let record_ty = qualify_type(element);
    out.push(wrapper(&format!("{get}_len"), false, "len: *mut usize", "bool", "false", &format!(
        "    let Some(present) = &value.{field} else {{ return false; }};\n    if !len.is_null() {{ unsafe {{ *len = present.len(); }} }}\n    true"
    )));
    let mut set_params = Vec::new();
    let mut set_reads = Vec::new();
    let mut set_fields = Vec::new();
    for (sub, sub_ty) in record {
        if sub_ty == "String" {
            out.push(wrapper(&format!("{get}_{sub}"), false, "index: usize", "*mut std::ffi::c_char", "std::ptr::null_mut()", &format!(
                "    match value.{field}.as_ref().and_then(|present| present.get(index)) {{\n        Some(item) => std::ffi::CString::new(item.{sub}.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}"
            )));
            set_params.push(format!("{sub}: *const *const std::ffi::c_char"));
            set_reads.push(format!(
                "    let mut ffi_{sub} = Vec::with_capacity(len);\n    for index in 0..len {{\n        let Some(text) = (unsafe {{ ffi_c_str(*{sub}.add(index)) }}) else {{ return false; }};\n        ffi_{sub}.push(text.to_string());\n    }}"
            ));
        } else {
            out.push(wrapper(&format!("{get}_{sub}"), false, &format!("index: usize, out: *mut {sub_ty}"), "bool", "false", &format!(
                "    match value.{field}.as_ref().and_then(|present| present.get(index)) {{\n        Some(item) => {{ if !out.is_null() {{ unsafe {{ *out = item.{sub}; }} }} true }}\n        None => false,\n    }}"
            )));
            set_params.push(format!("{sub}: *const {sub_ty}"));
            set_reads.push(format!(
                "    let ffi_{sub} = unsafe {{ ffi_slice_from_raw_parts({sub}, len) }}.to_vec();"
            ));
        }
        set_fields.push(sub.clone());
    }
    let null_checks: Vec<String> = set_fields
        .iter()
        .map(|sub| format!("{sub}.is_null()"))
        .collect();
    let construct: Vec<String> = set_fields
        .iter()
        .map(|sub| format!("{sub}: ffi_{sub}[index].clone()"))
        .collect();
    let items = wrap(format!(
        "(0..len).map(|index| {record_ty} {{ {} }}).collect::<Vec<_>>()",
        construct.join(", ")
    ));
    let (handle_param, access) = handle(true);
    let access = access.replace("FAIL", "false");
    out.push((set.clone(), format!(
        "#[doc = \"flight-ffi contract|Sets the list from parallel arrays of len items, one per record field in declaration order; a NULL array with len 0 sets an empty list, and NULL or invalid UTF-8 text refuses the call without change.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {set}({handle_param}, {}, len: usize) -> bool {{\n    if len != 0 && ({}) {{ return false; }}\n{}\n{access}    value.{field} = Some({items});\n    true\n}}",
        set_params.join(", "),
        null_checks.join(" || "),
        set_reads.join("\n")
    )));
    return out;
}

fn generate_node_field_accessors(
    struct_name: &str,
    fields: &[StructField],
    seen_names: &mut BTreeSet<String>,
) -> String {
    let mut output = String::new();
    let (stem, view, field_read, field_write) = match struct_name {
        "NodeFields" => (
            "node",
            "Some(&node.node)",
            "guard.node_fields()",
            "guard.node_fields_mut()",
        ),
        "Node2DFields" => (
            "node2d",
            "node.node2d.as_ref()",
            "guard.node2d_fields()",
            "guard.node2d_fields_mut()",
        ),
        "Node3DFields" => (
            "node3d",
            "node.node3d.as_ref()",
            "guard.node3d_fields()",
            "guard.node3d_fields_mut()",
        ),
        _ => unreachable!(),
    };

    for field in fields {
        let getter_name = format!("flight_get_{stem}_{}", field.name);
        // A raw field write cannot shadow an SDK setter whose canonical verb also invalidates.
        // These are the two current collisions; non-colliding fields keep their concise names.
        let setter_name = match (struct_name, field.name.as_str()) {
            ("NodeFields", "enabled") => "flight_set_node_enabled_field".to_string(),
            ("Node3DFields", "alpha") => "flight_set_node3d_alpha_field".to_string(),
            _ => format!("flight_set_{stem}_{}", field.name),
        };
        let ffi_ty = &field.ty;
        if seen_names.insert(getter_name.clone()) {
            writeln!(
                output,
                "#[doc = \"flight-ffi contract|Reads {stem}.{} through the handle's read lock. NULL or a handle without the required node view returns the field type's default value (0, 0.0, or false).\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter_name}(node: *const FlightNode) -> {ffi_ty} {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return Default::default(); }};\n    let Some(view) = {view} else {{ return Default::default(); }};\n    let guard = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    {field_read}.{}\n}}",
                field.name,
                field.name
            )
            .unwrap();
        }
        if seen_names.insert(setter_name.clone()) {
            writeln!(
                output,
                "#[doc = \"flight-ffi contract|Assigns {stem}.{} through the handle's write lock without implicit invalidation. Returns true after assignment; NULL or a handle without the required node view returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter_name}(node: *mut FlightNode, value: {ffi_ty}) -> bool {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};\n    let Some(view) = {view} else {{ return false; }};\n    let mut guard = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);\n    {field_write}.{} = value;\n    true\n}}",
                field.name,
                field.name
            )
            .unwrap();
        }
    }

    if struct_name == "NodeFields" {
        let extras = [
            "flight_get_node_kind",
            "flight_set_node_kind",
            "flight_get_node_name",
            "flight_set_node_name",
        ];
        if extras
            .iter()
            .all(|name| seen_names.insert((*name).to_string()))
        {
            output.push_str(
                r#"#[doc = "flight-ffi contract|Returns an owned copy of node.kind; the caller must call flight_free_string. NULL handles or an interior-NUL value return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_kind(node: *const FlightNode) -> *mut std::ffi::c_char {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let guard = node.node.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    match std::ffi::CString::new(guard.node_fields().kind.as_str()) { Ok(value) => value.into_raw(), Err(_) => std::ptr::null_mut() }
}
#[doc = "flight-ffi contract|Assigns node.kind without implicit invalidation. NULL sets the kind to an empty string; invalid UTF-8 returns false and leaves the value unchanged; true means assigned. This mutability is intentional because kind is a public SDK field."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node_kind(node: *mut FlightNode, value: *const std::ffi::c_char) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let value = if value.is_null() { String::new() } else { match unsafe { std::ffi::CStr::from_ptr(value) }.to_str() { Ok(value) => value.to_owned(), Err(_) => return false } };
    node.node.write().unwrap_or_else(std::sync::PoisonError::into_inner).node_fields_mut().kind = value;
    true
}
#[doc = "flight-ffi contract|Returns an owned copy of node.name; the caller must call flight_free_string. NULL means no name, a NULL handle, or an interior-NUL stored name."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_name(node: *const FlightNode) -> *mut std::ffi::c_char {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let guard = node.node.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    match guard.node_fields().name.as_deref() {
        Some(value) => match std::ffi::CString::new(value) { Ok(value) => value.into_raw(), Err(_) => std::ptr::null_mut() },
        None => std::ptr::null_mut(),
    }
}
#[doc = "flight-ffi contract|Assigns a UTF-8 node.name without implicit invalidation. NULL clears the optional name; invalid UTF-8 returns false and leaves the value unchanged; true means assigned or cleared."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node_name(node: *mut FlightNode, value: *const std::ffi::c_char) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let value = if value.is_null() { None } else { match unsafe { std::ffi::CStr::from_ptr(value) }.to_str() { Ok(value) => Some(value.to_owned()), Err(_) => return false } };
    node.node.write().unwrap_or_else(std::sync::PoisonError::into_inner).node_fields_mut().name = value;
    true
}
"#,
            );
        }
    }

    if struct_name == "Node2DFields" {
        let extras = [
            "flight_has_node2d_blend_mode",
            "flight_get_node2d_blend_mode",
            "flight_set_node2d_blend_mode",
            "flight_get_node2d_clip",
            "flight_get_node2d_material",
            "flight_set_node2d_material",
            "flight_get_node2d_material_data",
            "flight_set_node2d_material_data",
            "flight_free_material2_d_ref",
            "flight_free_material_data_ref",
        ];
        if extras
            .iter()
            .all(|name| seen_names.insert((*name).to_string()))
        {
            output.push_str(generate_node2d_field_extras());
        }
    }

    if struct_name == "Node3DFields" {
        for (field, components) in [
            ("position", &["x", "y", "z"][..]),
            ("rotation", &["x", "y", "z", "w"][..]),
            ("scale", &["x", "y", "z"][..]),
        ] {
            for component in components {
                let getter = format!("flight_get_node3d_{field}_{component}");
                let setter = format!("flight_set_node3d_{field}_{component}");
                if seen_names.insert(getter.clone()) {
                    writeln!(output, "#[doc = \"flight-ffi contract|Reads node3d.{field}.{component} through the handle's read lock. NULL or a non-3D handle returns 0.0.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {getter}(node: *const FlightNode) -> f64 {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return 0.0; }};\n    let Some(view) = node.node3d.as_ref() else {{ return 0.0; }};\n    view.read().unwrap_or_else(std::sync::PoisonError::into_inner).node3d_fields().{field}.{component}\n}}").unwrap();
                }
                if seen_names.insert(setter.clone()) {
                    writeln!(output, "#[doc = \"flight-ffi contract|Assigns node3d.{field}.{component} through the handle's write lock without implicit invalidation. Returns true after assignment; NULL or a non-3D handle returns false and changes nothing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {setter}(node: *mut FlightNode, value: f64) -> bool {{\n    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};\n    let Some(view) = node.node3d.as_ref() else {{ return false; }};\n    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).node3d_fields_mut().{field}.{component} = value;\n    true\n}}").unwrap();
                }
            }
        }
        if seen_names.insert("flight_set_node3d_alpha".to_string()) {
            output.push_str(generate_node3d_alpha_setter_wrapper());
        }
    }
    return output;
}

fn generate_node2d_field_extras() -> &'static str {
    r#"#[doc = "flight-ffi contract|Returns whether node2d.blend_mode is present. NULL or a non-2D handle returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_has_node2d_blend_mode(node: *const FlightNode) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = node.node2d.as_ref() else { return false; };
    view.read().unwrap_or_else(std::sync::PoisonError::into_inner).node2d_fields().blend_mode.is_some()
}
#[doc = "flight-ffi contract|Reads node2d.blend_mode as 0 ADD, 1 DARKEN, 2 LIGHTEN, 3 MULTIPLY, 4 NORMAL, or 5 SCREEN. Returns -1 when absent, NULL, or wrong-kind; returns -2 for an unknown SDK value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node2d_blend_mode(node: *const FlightNode) -> i32 {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return -1; };
    let Some(view) = node.node2d.as_ref() else { return -1; };
    let guard = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    match guard.node2d_fields().blend_mode.as_deref() {
        None => -1,
        Some(flight_sdk::BLEND_MODE_ADD) => 0,
        Some(flight_sdk::BLEND_MODE_DARKEN) => 1,
        Some(flight_sdk::BLEND_MODE_LIGHTEN) => 2,
        Some(flight_sdk::BLEND_MODE_MULTIPLY) => 3,
        Some(flight_sdk::BLEND_MODE_NORMAL) => 4,
        Some(flight_sdk::BLEND_MODE_SCREEN) => 5,
        Some(_) => -2,
    }
}
#[doc = "flight-ffi contract|Assigns node2d.blend_mode without implicit invalidation. present=false clears it and ignores value. With present=true, values 0..5 select ADD, DARKEN, LIGHTEN, MULTIPLY, NORMAL, SCREEN; any other value returns false and changes nothing. NULL or wrong-kind returns false; true means assigned or cleared."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node2d_blend_mode(node: *mut FlightNode, value: i32, present: bool) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = node.node2d.as_ref() else { return false; };
    let value = if !present { None } else { Some(match value {
        0 => flight_sdk::BLEND_MODE_ADD,
        1 => flight_sdk::BLEND_MODE_DARKEN,
        2 => flight_sdk::BLEND_MODE_LIGHTEN,
        3 => flight_sdk::BLEND_MODE_MULTIPLY,
        4 => flight_sdk::BLEND_MODE_NORMAL,
        5 => flight_sdk::BLEND_MODE_SCREEN,
        _ => return false,
    }.to_owned()) };
    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).node2d_fields_mut().blend_mode = value;
    true
}
#[doc = "flight-ffi contract|Returns an owned clone of node2d.clip, or NULL when absent, NULL, or wrong-kind. Release a non-NULL result with flight_free_clip_region_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_clip_region_ref|flight_sdk::Ref<flight_sdk::ClipRegion>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node2d_clip(node: *const FlightNode) -> *mut std::ffi::c_void {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let Some(view) = node.node2d.as_ref() else { return std::ptr::null_mut(); };
    let guard = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    match guard.node2d_fields().clip.clone() {
        Some(value) => Box::into_raw(Box::new(value)) as *mut std::ffi::c_void,
        None => std::ptr::null_mut(),
    }
}
#[doc = "flight-ffi contract|Returns an owned clone of node2d.material, or NULL when absent, NULL, or wrong-kind. Release a non-NULL result with flight_free_material2_d_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_material2_d_ref|flight_sdk::Ref<dyn flight_sdk::Material2D>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node2d_material(node: *const FlightNode) -> *mut std::ffi::c_void {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let Some(view) = node.node2d.as_ref() else { return std::ptr::null_mut(); };
    let guard = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    match guard.node2d_fields().material.clone() { Some(value) => Box::into_raw(Box::new(value)) as *mut std::ffi::c_void, None => std::ptr::null_mut() }
}
#[doc = "flight-ffi contract|Assigns node2d.material without implicit invalidation. NULL clears it; a non-NULL value is cloned. NULL or wrong-kind node handles return false; true means assigned or cleared."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node2d_material(node: *mut FlightNode, value: *const std::ffi::c_void) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = node.node2d.as_ref() else { return false; };
    let value = if value.is_null() { None } else { Some(unsafe { &*(value as *const flight_sdk::Ref<dyn flight_sdk::Material2D>) }.clone()) };
    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).node2d_fields_mut().material = value;
    true
}
#[doc = "flight-ffi contract|Returns an owned clone of node2d.material_data, or NULL when absent, NULL, or wrong-kind. Release a non-NULL result with flight_free_material_data_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_material_data_ref|flight_sdk::Ref<dyn flight_sdk::MaterialData>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node2d_material_data(node: *const FlightNode) -> *mut std::ffi::c_void {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    let Some(view) = node.node2d.as_ref() else { return std::ptr::null_mut(); };
    let guard = view.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    match guard.node2d_fields().material_data.clone() { Some(value) => Box::into_raw(Box::new(value)) as *mut std::ffi::c_void, None => std::ptr::null_mut() }
}
#[doc = "flight-ffi contract|Assigns node2d.material_data without implicit invalidation. NULL clears it; a non-NULL value is cloned. NULL or wrong-kind node handles return false; true means assigned or cleared."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node2d_material_data(node: *mut FlightNode, value: *const std::ffi::c_void) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(view) = node.node2d.as_ref() else { return false; };
    let value = if value.is_null() { None } else { Some(unsafe { &*(value as *const flight_sdk::Ref<dyn flight_sdk::MaterialData>) }.clone()) };
    view.write().unwrap_or_else(std::sync::PoisonError::into_inner).node2d_fields_mut().material_data = value;
    true
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_material2_d_ref(value: *mut flight_sdk::Ref<dyn flight_sdk::Material2D>) { if !value.is_null() { unsafe { drop(Box::from_raw(value)); } } }
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_material_data_ref(value: *mut flight_sdk::Ref<dyn flight_sdk::MaterialData>) { if !value.is_null() { unsafe { drop(Box::from_raw(value)); } } }
"#
}

fn generate_import_diagnostic_formatter_wrapper() -> &'static str {
    r#"#[doc = "flight-ffi contract|Formats one item in a live import-diagnostic list. NULL, a foreign or destroyed list, or an out-of-range index returns NULL. The caller owns a non-NULL result; call flight_free_string when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_format_import_diagnostic(list: *mut FfiImportDiagnosticList, index: usize) -> *mut std::ffi::c_char {
    match unsafe { ffi_import_diagnostic_list_item(list, index) } {
        Some(diagnostic) => ffi_import_diagnostic_c_string(&flight_sdk::format_import_diagnostic(diagnostic)),
        None => std::ptr::null_mut(),
    }
}"#
}

fn generate_capture_baseline_provenance_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates capture-baseline provenance with every optional field absent, numeric field zero and boolean field false."]
#[doc = "flight-ffi ownership|owned-return|flight_free_capture_baseline_provenance|flight_sdk::CaptureBaselineProvenance"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_capture_baseline_provenance() -> *mut flight_sdk::CaptureBaselineProvenance {
    Box::into_raw(Box::new(flight_sdk::CaptureBaselineProvenance::default()))
}
"#
}

fn generate_render_target_clear_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an owned render target clear that broadcasts the given linear RGBA values to every color attachment. Depth and stencil are preserved unless explicitly set. Call flight_free_render_target_clear once the value is no longer needed."]
#[doc = "flight-ffi ownership|owned-return|flight_free_render_target_clear|flight_sdk::RenderTargetClear"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_render_target_clear_color(red: f32, green: f32, blue: f32, alpha: f32) -> *mut flight_sdk::RenderTargetClear {
    Box::into_raw(Box::new(flight_sdk::RenderTargetClear {
        color: Some([red, green, blue, alpha]),
        ..Default::default()
    }))
}

#[doc = "flight-ffi contract|Switches from broadcast color to per-attachment colors and appends the next attachment's clear. Pass false for enabled to preserve that attachment. The clear is borrowed mutably for this call only. Returns false for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_render_target_clear_attachment_color(clear: *mut flight_sdk::RenderTargetClear, enabled: bool, red: f32, green: f32, blue: f32, alpha: f32) -> bool {
    let Some(clear) = (unsafe { clear.as_mut() }) else {
        return false;
    };
    clear.color = None;
    clear.colors.get_or_insert_with(Vec::new).push(enabled.then_some([red, green, blue, alpha]));
    true
}

#[doc = "flight-ffi contract|Releases an owned render target clear. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_render_target_clear(clear: *mut flight_sdk::RenderTargetClear) {
    if !clear.is_null() {
        unsafe { drop(Box::from_raw(clear)); }
    }
}
"#
}

fn generate_texture_container_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an empty texture container for a canonical TextureContainerFormat string. Dimensions, levels, layers and faces start at zero; supercompression is None. NULL, invalid UTF-8 and unknown formats are programmer errors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_texture_container|flight_sdk::TextureContainer"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_texture_container(format: *const std::ffi::c_char) -> *mut flight_sdk::TextureContainer {
    let format = unsafe { ffi_c_str(format) }
        .and_then(flight_sdk::texture_formats::contract::parse_texture_container_format)
        .expect("format must be a canonical TextureContainerFormat string");
    Box::into_raw(Box::new(flight_sdk::TextureContainer {
        format,
        width: 0,
        height: 0,
        depth: 0,
        mip_levels: 0,
        layers: 0,
        faces: 0,
        supercompression: flight_sdk::TextureContainerSupercompression::None,
        levels: Vec::new(),
    }))
}
"#
}

fn generate_bitmap_texture_source_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Returns an owned TextureSourceRef view of the same Bitmap allocation. The Bitmap handle remains caller-owned; either handle keeps the allocation alive independently. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_texture_source_ref|flight_sdk::TextureSourceRef"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_bitmap_as_texture_source(bitmap: *const std::ffi::c_void) -> *mut std::ffi::c_void {
    if bitmap.is_null() { return std::ptr::null_mut(); }
    let bitmap = unsafe { &*(bitmap as *const flight_sdk::Ref<flight_sdk::Bitmap>) };
    let source: flight_sdk::TextureSourceRef = bitmap.clone();
    Box::into_raw(Box::new(source)) as *mut std::ffi::c_void
}
"#
}

fn generate_empty_requirement_catalog_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an empty caller-owned requirement catalog with no entries, translations, dispositions or backends."]
#[doc = "flight-ffi ownership|owned-return|flight_free_requirement_catalog|flight_sdk::RequirementCatalog"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_requirement_catalog() -> *mut flight_sdk::RequirementCatalog {
    Box::into_raw(Box::new(flight_sdk::create_requirement_catalog(&[], &[], &[])))
}
"#
}

fn generate_scene_coverage_registration_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Adds a registration for the given kind and RenderRegistryTable value. Copies all three UTF-8 strings. The diagnostics use the first registration for each kind and registry. The caller retains ownership and serializes access to this catalog while it is being modified. Returns false without changing the catalog for NULL, invalid text or an unknown registry value."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_scene_coverage_catalog_registration(catalog: *mut flight_sdk::SceneCoverageCatalog, kind: *const std::ffi::c_char, registry: u8, module: *const std::ffi::c_char, registrar: *const std::ffi::c_char) -> bool {
    use flight_sdk::RenderRegistryTable::*;
    let Some(registry) = [
        BlendRealization, EffectPaddingResolver, MaterialRenderer, MaterialTextureLister,
        ModifierSnippet, NodeRenderer, ShapeCommandHandler, ShapeRasterizer, TextureResolver,
    ].into_iter().find(|value| *value as u8 == registry) else {
        return false;
    };
    let (Some(kind), Some(module), Some(registrar)) = (unsafe {
        (ffi_c_str(kind), ffi_c_str(module), ffi_c_str(registrar))
    }) else {
        return false;
    };
    let registration = flight_sdk::CatalogRegistration {
        module: module.to_owned(),
        registrar: registrar.to_owned(),
    };
    let kind = kind.to_owned();
    let Some(catalog) = (unsafe { catalog.as_mut() }) else {
        return false;
    };
    if let Some(entry) = catalog.iter_mut().find(|entry| entry.kind == kind && entry.registry == registry) {
        entry.registrations.push(registration);
    } else {
        catalog.push(flight_sdk::CatalogEntry { kind, registrations: vec![registration], registry });
    }
    true
}
"#
}

fn generate_requirement_catalog_entry_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned requirement catalog entry with the five required fields; every optional field starts absent. NULL, invalid UTF-8 or an unknown facet are programmer errors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_requirement_catalog_entry|flight_sdk::RequirementCatalogEntry"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_requirement_catalog_entry(backend: *const std::ffi::c_char, facet: *const std::ffi::c_char, implementation_import: *const std::ffi::c_char, implementation_symbol: *const std::ffi::c_char, kind: *const std::ffi::c_char) -> *mut flight_sdk::RequirementCatalogEntry {
    let backend = unsafe { ffi_c_str(backend) }.expect("backend must be valid UTF-8");
    let facet = unsafe { ffi_c_str(facet) }
        .and_then(flight_sdk::requirement::contract::parse_requirement_facet)
        .expect("facet must be a canonical RequirementFacet string");
    let implementation_import = unsafe { ffi_c_str(implementation_import) }.expect("implementation import must be valid UTF-8");
    let implementation_symbol = unsafe { ffi_c_str(implementation_symbol) }.expect("implementation symbol must be valid UTF-8");
    let kind = unsafe { ffi_c_str(kind) }.expect("kind must be valid UTF-8");
    Box::into_raw(Box::new(flight_sdk::RequirementCatalogEntry {
        backend: backend.to_owned(),
        facet,
        implementation_import: implementation_import.to_owned(),
        implementation_symbol: implementation_symbol.to_owned(),
        kind: kind.to_owned(),
        family_order: None,
        parser_field: None,
        parser_export: None,
        content_parser_input_kind: None,
        registrar_import: None,
        registrar_symbol: None,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_requirement_catalog_entry(entry: *mut flight_sdk::RequirementCatalogEntry) {
    if !entry.is_null() { unsafe { drop(Box::from_raw(entry)); } }
}
"#
}

fn generate_requirement_catalog_entry_list_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an empty caller-owned output list for requirement catalog entry queries."]
#[doc = "flight-ffi ownership|owned-return|flight_free_requirement_catalog_entry_list|Vec<flight_sdk::RequirementCatalogEntryRef>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_requirement_catalog_entry_list() -> *mut Vec<flight_sdk::RequirementCatalogEntryRef> {
    Box::into_raw(Box::new(Vec::new()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_requirement_catalog_entry_list_length(entries: *const Vec<flight_sdk::RequirementCatalogEntryRef>) -> usize {
    if entries.is_null() { return 0; }
    unsafe { &*entries }.len()
}
#[doc = "flight-ffi ownership|borrowed|the requirement catalog entry list remains alive and unmodified"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_requirement_catalog_entry_list_item(entries: *const Vec<flight_sdk::RequirementCatalogEntryRef>, index: usize) -> *const flight_sdk::RequirementCatalogEntry {
    if entries.is_null() { return std::ptr::null(); }
    match unsafe { &*entries }.get(index) {
        Some(entry) => std::sync::Arc::as_ptr(entry),
        None => std::ptr::null(),
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_requirement_catalog_entry_list(entries: *mut Vec<flight_sdk::RequirementCatalogEntryRef>) {
    if !entries.is_null() { unsafe { drop(Box::from_raw(entries)); } }
}
"#
}

fn generate_requirement_set_constructor_wrapper() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a requirement set from canonical RequirementFacet strings and a live requirement-list handle. The inputs remain caller-owned and are copied. Invalid strings or a foreign, destroyed or callback-expired list are programmer errors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_requirement_set|flight_sdk::RequirementSet"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_requirement_set(covers_ptr: *const *const std::ffi::c_char, covers_len: usize, requirements: *mut FfiRequirementList) -> *mut flight_sdk::RequirementSet {
    let covers = unsafe { ffi_owned_c_string_array(covers_ptr, covers_len) }
        .iter()
        .map(|value| flight_sdk::requirement::contract::parse_requirement_facet(value).expect("cover must be a canonical RequirementFacet string"))
        .collect::<Vec<_>>();
    let requirements = unsafe { ffi_requirement_list_values(requirements) }
        .expect("requirements must be a live FfiRequirementList");
    Box::into_raw(Box::new(flight_sdk::create_requirement_set(&covers, requirements.as_slice())))
}
"#
}

fn generate_accessibility_node_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an accessibility-node record with the required id and role; every optional field starts absent. NULL, invalid UTF-8 id or role are programmer errors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_accessibility_node_handle|flight_sdk::AccessibilityNode"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_accessibility_node_handle(id: *const std::ffi::c_char, role: *const std::ffi::c_char) -> *mut flight_sdk::AccessibilityNode {
    let id = unsafe { ffi_c_str(id) }.expect("accessibility node id must be valid UTF-8");
    let role = unsafe { ffi_c_str(role) }.expect("accessibility node role must be valid UTF-8");
    Box::into_raw(Box::new(flight_sdk::create_accessibility_node(id, role)))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_accessibility_node_handle(node: *mut flight_sdk::AccessibilityNode) {
    if !node.is_null() { unsafe { drop(Box::from_raw(node)); } }
}
"#
}

fn generate_audio_device_handle_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Asks the host audio-device capability to create a device at sample_rate and returns its owned provider-issued handle. NULL host returns NULL. The numeric identity is opaque to C; pass it only to audio APIs. Before releasing it, destroy the provider device with flight_destroy_audio_device."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audio_device_handle|flight_sdk::AudioDeviceHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_audio_device_handle(host: *const flight_sdk::HostAudioDeviceCapability, sample_rate: f32) -> *mut flight_sdk::AudioDeviceHandle {
    if host.is_null() { return std::ptr::null_mut(); }
    let value = (unsafe { &*host }.create_device)(sample_rate);
    Box::into_raw(Box::new(value))
}
#[doc = "flight-ffi contract|Destroys the provider device named by a borrowed AudioDeviceHandle. NULL host or handle is a no-op. The caller retains the handle and must separately release it with flight_free_audio_device_handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_audio_device(host: *const flight_sdk::HostAudioDeviceCapability, handle: *const flight_sdk::AudioDeviceHandle) {
    if host.is_null() || handle.is_null() { return; }
    (unsafe { &*host }.destroy_device)(unsafe { *handle });
}
#[doc = "flight-ffi contract|Releases a non-NULL owned AudioDeviceHandle wrapper after its provider device has been destroyed. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_audio_device_handle(handle: *mut flight_sdk::AudioDeviceHandle) {
    if !handle.is_null() { unsafe { drop(Box::from_raw(handle)); } }
}
"#
}

fn generate_motion_path_direction_setter_wrapper() -> &'static str {
    r#"#[doc = "flight-ffi contract|Calls the SDK set_motion_path_direction verb. direction must be 1 for forward or -1 for backward; any other value is a programmer error."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_motion_path_direction(mp: *mut flight_sdk::MotionPath, direction: i8) {
    let direction = match direction {
        1 => flight_sdk::MotionPathDirection::Forward,
        -1 => flight_sdk::MotionPathDirection::Backward,
        _ => panic!("direction must be 1 or -1, got {}", direction),
    };
    flight_sdk::set_motion_path_direction(unsafe { &mut *mp }, direction);
}"#
}

fn generate_node2d_clip_setter_wrapper() -> &'static str {
    r#"#[doc = "flight-ffi contract|Calls the SDK set_node2d_clip verb and invalidates node appearance. NULL clears the clip; a non-NULL value is cloned. NULL or wrong-kind node handles return false; true means assigned or cleared."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node2d_clip(node: *mut FlightNode, value: *const std::ffi::c_void) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    let Some(node2d) = node.node2d.clone() else { return false; };
    let value = if value.is_null() { None } else { Some(unsafe { &*(value as *const flight_sdk::Ref<flight_sdk::ClipRegion>) }.clone()) };
    flight_sdk::set_node2d_clip(&node2d, value);
    true
}"#
}

fn generate_node_enabled_setter_wrapper() -> &'static str {
    r#"#[doc = "flight-ffi contract|Calls the SDK set_node_enabled verb, assigning node.enabled and invalidating the node's appearance, local bounds, local content, local transform, parent reference and world bounds. NULL returns false and changes nothing; true means assigned and invalidated."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node_enabled(node: *mut FlightNode, value: bool) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    flight_sdk::set_node_enabled(&node.node, value);
    true
}"#
}

fn generate_node3d_alpha_setter_wrapper() -> &'static str {
    r#"#[doc = "flight-ffi contract|Calls the SDK set_node3d_alpha verb, assigning node3d.alpha and invalidating node appearance. NULL or non-3D handles return false and change nothing; true means assigned and invalidated."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_node3d_alpha(node: *mut FlightNode, value: f32) -> bool {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    if node.node3d.is_none() { return false; }
    flight_sdk::set_node3d_alpha(&node.node, value);
    true
}"#
}

fn extract_dyn_trait(ty: &str) -> Option<String> {
    let inner = ty.strip_prefix("&mut ").or_else(|| ty.strip_prefix('&'))?;
    let inner = inner.strip_prefix("dyn ")?;
    let inner = inner.trim();
    if let Some(pos) = inner.rfind("::") {
        Some(inner[pos + 2..].to_string())
    } else {
        Some(inner.to_string())
    }
}

fn is_known_dyn_opaque(ty: &str) -> bool {
    extract_dyn_trait(ty)
        .map(|t| DYN_OPAQUE_TRAITS.iter().any(|(name, _)| *name == t))
        .unwrap_or(false)
}

// `dyn Trait` named directly, as the inner type of a `Ref<...>` handle, for a trait whose handles
// are opaque `Ref<dyn Trait>` pointers.
fn is_opaque_dyn(inner: &str) -> bool {
    inner
        .strip_prefix("dyn ")
        .is_some_and(|t| DYN_OPAQUE_TRAITS.iter().any(|(name, _)| *name == t.trim()))
}

fn is_known_dyn_mono(ty: &str) -> bool {
    extract_dyn_trait(ty)
        .map(|t| DYN_MONO_TRAITS.iter().any(|(name, _)| *name == t))
        .unwrap_or(false)
}

fn is_ffi_incompatible(ty: &str) -> bool {
    if ty.contains("dyn ") {
        if is_known_dyn_opaque(ty) || is_known_dyn_mono(ty) {
            return false;
        }
        return true;
    }
    is_tuple(ty)
        || ty.contains("Fn(")
        || ty.contains("FnMut(")
        || ty.contains("FnOnce(")
        || ty.contains('<')
        || ty.contains("::")
}

fn is_shape_bounds_context(ty: &str) -> bool {
    strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())))
        == "&mut dyn ShapeBoundsContext"
}

fn takes_shape_command_argument_cursor(func: &ParsedFn) -> bool {
    return func.params.iter().any(|param| {
        strip_crate_paths(&strip_lifetimes(&resolve_type_alias(param.ty.trim())))
            == "&dyn ShapeCommandArgumentCursor"
    });
}

fn sdk_function_path(func: &ParsedFn) -> String {
    if let Some(path) = &func.value_seam {
        return path.clone();
    }
    return match &func.sdk_contract_module {
        Some(module) => format!("flight_sdk::{module}::contract::{}", func.name),
        None => format!("flight_sdk::{}", func.name),
    };
}

// Immediate Task M callback seams use purpose-built carriers instead of pretending their data
// unions or callback payloads are layout-compatible with C. Every callback is valid only for the
// dynamic extent documented by its wrapper, and every Rust panic is contained at the ABI.
fn generate_task_m_wrapper(func: &ParsedFn) -> Option<(String, Option<String>)> {
    match func.name.as_str() {
        "build_particle_color_curve" => {
            assert_eq!(func.params.len(), 3);
            assert_eq!(func.params[0].ty, "&mut Vec<f32>");
            assert_eq!(func.params[1].ty, "&dyn Fn(f32) -> [f32; 3]");
            assert_eq!(func.params[2].ty, "i32");
            let value = FfiReturn::VecReturn(VecReturnSpec {
                element_ty: "f32".to_string(),
                element_is_ref: false,
            });
            let mut wrapper = String::from(
                r#"#[doc = "flight-ffi contract|Callback and context are valid only until this function returns and must not be retained. The callback output buffer is valid only for the callback duration and must not be retained."]
#[doc = "flight-ffi ownership|owned-return|flight_build_particle_color_curve_result_free|Vec<f32>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_build_particle_color_curve(
    sample_fn: extern "C" fn(*mut std::ffi::c_void, f32, *mut f32) -> bool,
    sample_ctx: *mut std::ffi::c_void,
    samples: i32,
) -> *mut std::ffi::c_void {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut values = Vec::new();
        flight_sdk::build_particle_color_curve(
            &mut values,
            &|value| {
                let mut color = [0.0_f32; 3];
                assert!(sample_fn(sample_ctx, value, color.as_mut_ptr()), "particle color callback failed");
                color
            },
            samples,
        );
        values
    }));
    match result {
        Ok(values) => Box::into_raw(Box::new(values)) as *mut std::ffi::c_void,
        Err(_) => std::ptr::null_mut(),
    }
}"#,
            );
            wrapper.push_str(&generate_vec_result_helpers(
                "flight_build_particle_color_curve",
                &value,
            ));
            return Some((wrapper, None));
        }
        "collect_import_diagnostics" => {
            assert_eq!(func.params.len(), 2);
            assert_eq!(func.params[0].ty, "&mut Vec<ImportDiagnostic>");
            assert_eq!(func.params[1].ty, "&dyn Fn(&mut Vec<ImportDiagnostic>)");
            return Some((
                String::from(
                    r#"#[doc = "flight-ffi contract|Callback and context are valid only until this function returns and must not be retained. The borrowed diagnostic-list handle is valid only for the callback duration and must not be retained or destroyed."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_collect_import_diagnostics(out: *mut FfiImportDiagnosticList, run_fn: extern "C" fn(*mut std::ffi::c_void, *mut FfiImportDiagnosticList) -> bool, run_ctx: *mut std::ffi::c_void) -> bool {
    if !is_ffi_import_diagnostic_list(out) { return false; }
    unsafe { (*out).values.clear(); }
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_fn(run_ctx, out))).unwrap_or(false)
}"#,
                ),
                None,
            ));
        }
        "collect_scene2d_requirements" => {
            assert_eq!(func.params.len(), 1);
            assert_eq!(func.params[0].ty, "&dyn Fn(&mut Vec<Requirement>)");
            return Some((
                String::from(
                    r#"#[doc = "flight-ffi contract|Callback and context are valid only until this function returns and must not be retained. The borrowed requirement-list handle is valid only for the callback duration and must not be retained or destroyed."]
#[doc = "flight-ffi ownership|owned-return|flight_free_requirement_set|flight_sdk::RequirementSet"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_collect_scene2d_requirements(
    run_fn: extern "C" fn(*mut std::ffi::c_void, *mut FfiRequirementList) -> bool,
    run_ctx: *mut std::ffi::c_void,
) -> *mut flight_sdk::RequirementSet {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::collect_scene2d_requirements(&|requirements| {
            let succeeded = ffi_with_requirement_list(requirements, |list| run_fn(run_ctx, list));
            assert!(succeeded, "requirement collector callback failed");
        })
    }));
    match result {
        Ok(requirements) => Box::into_raw(Box::new(requirements)),
        Err(_) => std::ptr::null_mut(),
    }
}"#,
                ),
                Some("flight_sdk::RequirementSet".to_string()),
            ));
        }
        "for_each_path_segment" => {
            assert_eq!(func.params.len(), 2);
            assert_eq!(func.params[0].ty, "&Path");
            assert_eq!(func.params[1].ty, "&mut dyn FnMut(PathSegment)");
            return Some((
                String::from(
                    r#"#[doc = "flight-ffi contract|Segment kind: 0 move, 1 line, 2 quadratic, 3 cubic, 4 close; unused coordinates are zero. The path is visited as it was when the call began. Callback and context are valid only until this function returns and must not be retained."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_for_each_path_segment(path: *const std::ffi::c_void, visitor_fn: Option<extern "C" fn(*mut std::ffi::c_void, u32, f64, f64, f64, f64, f64, f64) -> bool>, visitor_ctx: *mut std::ffi::c_void) -> bool {
    if path.is_null() { return false; }
    let Some(visitor_fn) = visitor_fn else { return false; };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // The visitor runs on a snapshot, so no lock is held while C code runs and the callback
        // may use the same path handle.
        let snapshot = Clone::clone(&*unsafe { &*(path as *const flight_sdk::Ref<flight_sdk::Path>) }.read().unwrap_or_else(std::sync::PoisonError::into_inner));
        flight_sdk::for_each_path_segment(&snapshot, &mut |segment| {
            let (kind, a, b, c, d, e, f) = match segment {
                flight_sdk::PathSegment::MoveTo { x, y } => (0, x, y, 0.0, 0.0, 0.0, 0.0),
                flight_sdk::PathSegment::LineTo { x, y } => (1, x, y, 0.0, 0.0, 0.0, 0.0),
                flight_sdk::PathSegment::QuadraticCurveTo { control_x, control_y, x, y } => (2, control_x, control_y, x, y, 0.0, 0.0),
                flight_sdk::PathSegment::CubicCurveTo { control_x1, control_y1, control_x2, control_y2, x, y } => (3, control_x1, control_y1, control_x2, control_y2, x, y),
                flight_sdk::PathSegment::Close => (4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            };
            assert!(visitor_fn(visitor_ctx, kind, a, b, c, d, e, f), "path segment callback failed");
        });
    }))
    .is_ok()
}"#,
                ),
                None,
            ));
        }
        _ => None,
    }
}

fn generate_ffi_wrapper(func: &ParsedFn) -> Option<(String, Option<String>)> {
    if let Some(wrapper) = generate_sdk_ffi_wrapper(func) {
        return Some(wrapper);
    }
    let alias = get_function_value_alias(func)?;
    return Some(generate_function_value_wrapper(func, alias));
}

// The alias a public function crosses as when it has no call wrapper of its own: the one callable
// alias with exactly its signature. Named policy decisions keep their function.
fn get_function_value_alias(
    func: &ParsedFn,
) -> Option<&'static function_values::FunctionValueAlias> {
    if func.lacks_public_export || func.is_async || explicit_skip_category(&func.name).is_some() {
        return None;
    }
    let params: Vec<String> = func.params.iter().map(|param| param.ty.clone()).collect();
    return function_values::find_function_value_alias(
        FUNCTION_VALUE_ALIASES.get()?,
        &params,
        func.ret.as_deref(),
    );
}

// Whether `name` is a public callable alias C can hold: a value some generated function produces.
fn is_function_value_alias(name: &str) -> bool {
    if !has_owned_producer(&qualify_type(name)) {
        return false;
    }
    return FUNCTION_VALUE_ALIASES.get().is_some_and(|aliases| {
        return aliases
            .values()
            .filter(|found| return found.len() == 1)
            .any(|found| return found[0].name == name);
    });
}

// A callable alias a record field may hand out as an owned copy. The GL effect aliases are excluded:
// their typed handle family owns every producer of theirs.
fn is_field_function_value_alias(name: &str) -> bool {
    return is_function_value_alias(name)
        && !effect_runner_handles::GL_EFFECT_FUNCTION_ALIASES.contains(&name);
}

fn get_function_value_producer_type(func: &ParsedFn) -> Option<String> {
    let alias = get_function_value_alias(func)?;
    let has_call_wrapper = if has_mono_dyn_param(func) {
        !generate_mono_wrappers(func).is_empty()
    } else {
        generate_sdk_ffi_wrapper(func).is_some()
    };
    if has_call_wrapper {
        return None;
    }
    return Some(qualify_type(&alias.name));
}

fn generate_function_value_wrapper(
    func: &ParsedFn,
    alias: &function_values::FunctionValueAlias,
) -> (String, Option<String>) {
    let qualified = qualify_type(&alias.name);
    let free = format!("flight_free_{}", boxed_free_suffix(&qualified));
    let value = function_values::get_function_value_expression(alias, &sdk_function_path(func));
    let wrapper = format!(
        "{}#[doc = \"flight-ffi contract|Returns a new owned {alias} holding the SDK function {name} as a value, for any function that takes a {alias}. Release it with {free}.\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn flight_{name}() -> *mut {qualified} {{\n    let value: {qualified} = {value};\n    return Box::into_raw(Box::new(value));\n}}\n",
        ownership_doc("owned-return", &free, &qualified),
        alias = alias.name,
        name = func.name,
    );
    return (wrapper, Some(qualified));
}

fn generate_sdk_ffi_wrapper(func: &ParsedFn) -> Option<(String, Option<String>)> {
    if explicit_skip_category(&func.name).is_some() {
        return None;
    }
    // A shape-bounds handler decodes a command through `&dyn ShapeCommandArgumentCursor`, whose
    // only implementation is private to flight-shape: C can hold the handler as a value and
    // register it, but has no cursor to call it with.
    if takes_shape_command_argument_cursor(func) {
        return None;
    }
    if func.lacks_public_export && !func.state_seam {
        return None;
    }
    if func.name == "connect_signal_at_frame_rate" {
        return Some((generate_signal_at_frame_rate_wrapper(), None));
    }
    if func.name == "connect_interaction_signal" {
        return Some((
            generate_interaction_signal_connect_wrapper(),
            boxed_value_type("Option<SlotId>"),
        ));
    }
    if func.name == "format_import_diagnostic" {
        return Some((
            generate_import_diagnostic_formatter_wrapper().to_string(),
            None,
        ));
    }
    if func.name == "create_requirement_set" {
        return Some((
            generate_requirement_set_constructor_wrapper().to_string(),
            boxed_value_type("RequirementSet"),
        ));
    }
    if func.name == "set_motion_path_direction" {
        return Some((
            generate_motion_path_direction_setter_wrapper().to_string(),
            None,
        ));
    }
    if func.name == "set_node2d_clip" {
        return Some((generate_node2d_clip_setter_wrapper().to_string(), None));
    }
    if func.name == "set_node_enabled" {
        return Some((generate_node_enabled_setter_wrapper().to_string(), None));
    }
    if func.name == "set_node3d_alpha" {
        return Some((generate_node3d_alpha_setter_wrapper().to_string(), None));
    }
    if let Some(wrapper) = generate_task_m_wrapper(func) {
        return Some(wrapper);
    }

    let mut ffi_params = Vec::new();
    let mut call_args = Vec::new();
    let mut guard_bindings = Vec::new();
    let mut reader_writebacks = Vec::new();
    let shape_bounds_context = func
        .params
        .iter()
        .find(|param| is_shape_bounds_context(&param.ty))
        .map(|param| get_binding_name(&param.name).to_string());

    // C pointers that lower a Rust `Option`: NULL is a valid argument, so reachability must not
    // treat them as required carriers.
    let mut nullable_params = Vec::new();
    let alias_borrow_pairs = collect_alias_borrow_pairs(func);
    let alias_borrow_groups = collect_alias_borrow_groups(func);
    for (index, param) in func.params.iter().enumerate() {
        let resolved_ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(param.ty.trim())));
        if let Some(group) = alias_borrow_groups
            .iter()
            .find(|group| group.iter().any(|member| member.index == index))
        {
            let member = group.iter().find(|member| member.index == index).unwrap();
            ffi_params.push(format!("{}: {}", param.name, member.pointer));
            if group[0].index == index {
                guard_bindings.extend(alias_borrow_group_bindings(group));
            }
            call_args.push(alias_borrow_group_call_expr(group, index));
            continue;
        }
        if let Some(pair) = alias_borrow_pairs
            .iter()
            .find(|pair| pair.first.index == index || pair.second.index == index)
        {
            let paired = if pair.first.index == index {
                &pair.first
            } else {
                &pair.second
            };
            ffi_params.push(format!("{}: {}", param.name, paired.pointer));
            if pair.first.index == index {
                guard_bindings.extend(alias_borrow_pair_bindings(pair));
            }
            call_args.push(alias_borrow_call_expr(pair, index));
            continue;
        }
        let mapped = map_param_to_ffi(&param.name, &param.ty)?;
        for (pname, pty) in &mapped.ffi_params {
            ffi_params.push(format!("{pname}: {pty}"));
            if resolved_ty.starts_with("Option<") && pty.starts_with('*') {
                nullable_params.push(pname.clone());
            }
        }
        guard_bindings.extend(mapped.bindings);
        call_args.push(mapped.call_expr);
        if resolved_ty == "&mut ByteReader<>" || resolved_ty == "&mut ByteReader" {
            let clean = get_binding_name(&param.name);
            reader_writebacks.push(format!(
                "        ffi_owned_{clean}.offset = sdk_{clean}.offset;"
            ));
        }

        let ty = resolved_ty;
        if let Some(trait_name) = extract_dyn_trait(&ty) {
            if matches!(trait_name.as_str(), "Node" | "Node2D" | "Node3D") {
                continue;
            }
            if let Some((_, ref_alias)) = DYN_OPAQUE_TRAITS.iter().find(|(n, _)| *n == trait_name) {
                let qualified_ref = qualify_type(ref_alias);
                let name = &param.name;
                let clean = get_binding_name(name);
                if ty.starts_with("&mut ") {
                    guard_bindings.push(format!(
                        "    let arc_{clean} = unsafe {{ &*({name} as *const {qualified_ref}) }};\n    \
                         let mut guard_{clean} = arc_{clean}.write().unwrap();\n    \
                         let dyn_{clean}: &mut dyn {QUALIFIER}::{trait_name} = &mut *guard_{clean};"
                    ));
                } else {
                    guard_bindings.push(format!(
                        "    let arc_{clean} = unsafe {{ &*({name} as *const {qualified_ref}) }};\n    \
                         let guard_{clean} = arc_{clean}.read().unwrap();\n    \
                         let dyn_{clean}: &dyn {QUALIFIER}::{trait_name} = &*guard_{clean};"
                    ));
                }
            }
        }
    }

    let (ret_decl, call_wrap) = match (&shape_bounds_context, &func.ret) {
        (Some(_), None) => (" -> bool".to_string(), FfiReturn::Void),
        (Some(_), Some(_)) => return None,
        (None, None) => (String::new(), FfiReturn::Void),
        (None, Some(ty)) => map_return_to_ffi(ty)?,
    };
    let invalid_return = invalid_parameter_return(&call_wrap);
    hoist_owned_takes(&mut guard_bindings);
    for binding in &mut guard_bindings {
        *binding = binding.replace(INVALID_NODE_RETURN, invalid_return);
    }
    // A returned disposer maps only for an allowlisted, callback-free call; the type alone is not
    // consent.
    if matches!(call_wrap, FfiReturn::DisposerReturn) {
        let param_types: Vec<String> = func
            .params
            .iter()
            .map(|param| strip_crate_paths(&resolve_type_alias(param.ty.trim())))
            .collect();
        let param_types: Vec<&str> = param_types.iter().map(String::as_str).collect();
        if !public_perimeter::is_disposer_function(&func.name, &param_types) {
            return None;
        }
    }
    append_tuple_out_params(&mut ffi_params, &call_wrap);
    append_borrowed_slice_out_param(&mut ffi_params, &call_wrap);
    append_async_callback_params(&mut ffi_params, &call_wrap);

    // An async value boxes its own output type, not the future the function returns.
    let (value_wrap, value_ty) = match &call_wrap {
        FfiReturn::AsyncCallback(spec) => (&spec.value, Some(spec.value_rust_ty.as_str())),
        _ => (&call_wrap, func.ret.as_deref()),
    };
    // A shared value is boxed, and read through result helpers, as the type it shares.
    let shared_ty = match value_wrap {
        FfiReturn::SharedClone(_) => value_ty.and_then(get_shared_value_type),
        _ => None,
    };
    let (value_wrap, value_ty) = match value_wrap {
        FfiReturn::SharedClone(value) => (&**value, shared_ty.as_deref()),
        _ => (value_wrap, value_ty),
    };
    let boxed_ty = boxed_type_for_return(value_wrap, value_ty);
    if matches!(
        value_wrap,
        FfiReturn::BoxReturn
            | FfiReturn::OptionBoxReturn
            | FfiReturn::ArcRefReturn
            | FfiReturn::OptionArcRefReturn
            | FfiReturn::NodeReturn(_)
            | FfiReturn::OptionNodeReturn(_)
            | FfiReturn::NodeArrayReturn(_)
            | FfiReturn::ArrayOutReturn(_)
            | FfiReturn::PortsOutcomeReturn(_)
    ) && boxed_ty.is_none()
    {
        return None;
    }

    let ffi_name = format!("flight_{}", func.name);
    let mut call = if func.is_async {
        if !reader_writebacks.is_empty() {
            return None;
        }
        async_fn_call(func, &call_args)?
    } else {
        wrap_canonical_call(
            func,
            format!(
                "{function}({args}){sentinel}",
                function = sdk_function_path(func),
                args = call_args.join(", "),
                sentinel = func.ret_sentinel
            ),
        )
    };
    if !reader_writebacks.is_empty() {
        call = format!(
            "{{\n        let ffi_result = {call};\n{}\n        ffi_result\n    }}",
            reader_writebacks.join("\n")
        );
    }

    let preamble = if guard_bindings.is_empty() {
        String::new()
    } else {
        format!("{}\n", guard_bindings.join("\n"))
    };

    let wgpu_pool_inputs = match func.name.as_str() {
        "acquire_wgpu_render_texture" => {
            Some("state.is_null() || pool.is_null() || descriptor.is_null()")
        }
        "release_wgpu_render_texture" => {
            Some("state.is_null() || pool.is_null() || render_texture.is_null()")
        }
        "destroy_wgpu_render_texture_pool" => Some("state.is_null() || pool.is_null()"),
        _ => None,
    };
    let body = if let Some(null_input) = wgpu_pool_inputs {
        let inner = generate_return_body(&call_wrap, &call, &preamble)
            .lines()
            .map(|line| format!("    {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "    if {null_input} {{\n        {invalid_return}\n    }}\n    return match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n{inner}\n    }})) {{\n        Ok(result) => result,\n        Err(_) => {{ {invalid_return} }}\n    }};"
        )
    } else if func.name == "watch_geolocation_position" {
        format!(
            "{preamble}    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {call})) {{\n        Ok(value) => value,\n        Err(_) => i32::MIN,\n    }}"
        )
    } else if let Some(context) = shape_bounds_context {
        format!(
            "{preamble}    let call_succeeded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n        {call};\n    }})).is_ok();\n    return call_succeeded && !ffi_{context}.failed;"
        )
    } else {
        generate_return_body(&call_wrap, &call, &preamble)
    };
    let helpers = generate_vec_result_helpers(&ffi_name, value_wrap);
    let ownership = wrapper_ownership_doc(
        func,
        &ffi_name,
        value_wrap,
        boxed_ty.as_deref(),
        matches!(call_wrap, FfiReturn::AsyncCallback(_)),
    )
    .unwrap_or_default();

    // Parameter ownership notes travel as doc attributes into the C header.
    let mut notes: String = func
        .params
        .iter()
        .filter_map(|param| {
            get_param_ownership_note(&param.ty)
                .map(|note| format!("#[doc = \"ffi-param {}: {note}\"]\n", param.name))
        })
        .collect();
    for param in &nullable_params {
        notes.push_str(&format!(
            "#[doc = \"{NULLABLE_PARAM_DOC_PREFIX}{param}\"]\n"
        ));
    }
    for param in &func.params {
        if let Some(kind) = optional_node_ref_slice_kind(&param.ty) {
            let required_view = match kind {
                NodeKind::Node => "Node",
                NodeKind::Node2D => "Node2D",
                NodeKind::Node3D => "Node3D",
            };
            notes.push_str(&format!(
                "#[doc = \"flight-ffi contract|Parameter {name} is a borrowed FlightNode pointer array: {name}_ptr may be NULL only when {name}_len is 0; NULL elements become None; every non-NULL element must provide the {required_view} view or the function returns its invalid-parameter sentinel without calling the SDK. The array and every handle remain caller-owned and need only stay alive for this call.\"]\n",
                name = param.name
            ));
        }
    }
    if !alias_borrow_pairs.is_empty() {
        notes.push_str("#[doc = \"flight-ffi contract|Borrowed handles are compared by allocation before locking. Shared aliases take one read lock; any pair containing a mutable borrow returns this function's ordinary invalid-parameter sentinel when both handles refer to one allocation. Distinct allocations are locked in allocation order.\"]\n");
    }
    if func.name == "watch_geolocation_position" {
        notes.push_str("#[doc = \"flight-ffi contract|Handler and error contexts are retained until flight_clear_geolocation_watch(id); each nullable release callback then receives its context exactly once, when the host drops that callback, and the caller must keep a context alive until it is released.\"]\n");
    }
    if wgpu_pool_inputs.is_some() {
        let failure = if matches!(call_wrap, FfiReturn::Void) {
            "returns without unwinding"
        } else {
            "returns NULL without unwinding"
        };
        notes.push_str(&format!(
            "#[doc = \"flight-ffi contract|A NULL input or a rejected pool operation {failure}.\"]\n"
        ));
    }
    if let FfiReturn::AsyncCallback(spec) = &call_wrap {
        if spec.value_rust_ty == "()" {
            notes.push_str(&format!(
                "#[doc = \"flight-ffi contract|{ASYNC_UNIT_COMPLETION_CONTRACT}\"]\n"
            ));
        } else if spec.out_round_trip {
            notes.push_str(&format!(
                "#[doc = \"flight-ffi contract|{ASYNC_OUT_COMPLETION_CONTRACT}\"]\n"
            ));
        }
    }
    if let Some(param) = func.params.iter().find(|param| {
        let ty = strip_crate_paths(&strip_lifetimes(param.ty.trim()));
        return matches!(ty.as_str(), "GltfSource<>" | "&GltfSource<>");
    }) {
        notes.push_str(&format!(
            "#[doc = \"flight-ffi contract|{} is the glTF document as UTF-8 JSON text; NULL or invalid UTF-8 is refused.\"]\n",
            param.name
        ));
    }
    if func.name == "create_filter_log_sink" {
        notes.push_str(&format!(
            "#[doc = \"flight-ffi contract|{FILTER_LOG_SINK_CONTRACT}\"]\n"
        ));
    }
    if func.name == "write_file_atomic" {
        notes.push_str("#[doc = \"flight-ffi contract|data_kind tag: 0 means bytes; 1 means UTF-8 text; all other tags are invalid.\"]\n");
    }
    Some((
        format!(
            "{notes}{ownership}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}({params}){ret_decl} {{\n{body}\n}}{helpers}",
            params = ffi_params.join(", "),
        ),
        boxed_ty,
    ))
}

fn has_mono_dyn_param(func: &ParsedFn) -> bool {
    func.params.iter().any(|p| {
        mono_dyn_trait(&strip_crate_paths(&strip_lifetimes(&resolve_type_alias(
            p.ty.trim(),
        ))))
        .is_some()
    })
}

// The DYN_MONO trait behind `&dyn T`, `&mut dyn T`, `Option<&dyn T>` or `Option<&mut dyn T>`.
// Only monomorphized wrappers accept the optional forms: each becomes a nullable pointer to the
// concrete type. Opaque traits keep `extract_dyn_trait`, whose guard bindings are not optional.
fn mono_dyn_trait(ty: &str) -> Option<String> {
    let reference = ty
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(ty);
    let trait_name = extract_dyn_trait(reference.trim())?;
    if DYN_MONO_TRAITS.iter().any(|(name, _)| *name == trait_name) {
        return Some(trait_name);
    }
    return None;
}

struct MonoParam {
    index: usize,
    #[allow(dead_code)]
    trait_name: String,
    concrete_types: Vec<String>,
}

fn collect_mono_params(func: &ParsedFn) -> Vec<MonoParam> {
    let mut result = Vec::new();
    for (i, p) in func.params.iter().enumerate() {
        let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(p.ty.trim())));
        if let Some(trait_name) = mono_dyn_trait(&ty) {
            if let Some((_, impls)) = DYN_MONO_TRAITS.iter().find(|(n, _)| *n == trait_name) {
                // These calls take the same 2D handle as their native producers.
                let concrete_types = match (func.name.as_str(), p.name.as_str()) {
                    ("set_video_texture_source", "texture")
                    | (
                        "destroy_gl_render_texture" | "explain_gl_render_texture",
                        "render_texture",
                    ) => vec!["Texture2D".to_string()],
                    _ => impls.iter().map(|s| s.to_string()).collect(),
                };
                result.push(MonoParam {
                    index: i,
                    trait_name: trait_name.to_string(),
                    concrete_types,
                });
            }
        }
    }
    result
}

fn generate_mono_wrappers(func: &ParsedFn) -> Vec<(String, String, Option<String>)> {
    if explicit_skip_category(&func.name).is_some() || func.lacks_public_export {
        return Vec::new();
    }

    let mono_params = collect_mono_params(func);
    if mono_params.is_empty() {
        return Vec::new();
    }

    let (ret_decl, call_wrap) = match &func.ret {
        None => (String::new(), FfiReturn::Void),
        Some(ty) => match map_return_to_ffi(ty) {
            Some(r) => r,
            None => return Vec::new(),
        },
    };

    let (value_wrap, value_ty) = match &call_wrap {
        FfiReturn::AsyncCallback(spec) => (&spec.value, Some(spec.value_rust_ty.as_str())),
        _ => (&call_wrap, func.ret.as_deref()),
    };
    let shared_ty = match value_wrap {
        FfiReturn::SharedClone(_) => value_ty.and_then(get_shared_value_type),
        _ => None,
    };
    let (value_wrap, value_ty) = match value_wrap {
        FfiReturn::SharedClone(value) => (&**value, shared_ty.as_deref()),
        _ => (value_wrap, value_ty),
    };
    let boxed_ty = boxed_type_for_return(value_wrap, value_ty);
    if matches!(
        value_wrap,
        FfiReturn::BoxReturn
            | FfiReturn::OptionBoxReturn
            | FfiReturn::ArcRefReturn
            | FfiReturn::OptionArcRefReturn
            | FfiReturn::NodeReturn(_)
            | FfiReturn::OptionNodeReturn(_)
            | FfiReturn::NodeArrayReturn(_)
            | FfiReturn::ArrayOutReturn(_)
            | FfiReturn::PortsOutcomeReturn(_)
    ) && boxed_ty.is_none()
    {
        return Vec::new();
    }

    let mut combos: Vec<Vec<(usize, &str)>> = vec![vec![]];
    for mp in &mono_params {
        let mut new_combos = Vec::new();
        for existing in &combos {
            for concrete in &mp.concrete_types {
                let mut combo = existing.clone();
                combo.push((mp.index, concrete.as_str()));
                new_combos.push(combo);
            }
        }
        combos = new_combos;
    }

    let mut wrappers = Vec::new();
    for combo in &combos {
        let suffix: Vec<String> = combo.iter().map(|(_, ty)| to_snake_case(ty)).collect();
        let ffi_name = format!("flight_{}__{}", func.name, suffix.join("__"));

        let mut ffi_params = Vec::new();
        let mut call_args = Vec::new();
        let mut bindings = Vec::new();
        let mut ok = true;

        for (i, param) in func.params.iter().enumerate() {
            if let Some((_, concrete_ty)) = combo.iter().find(|(idx, _)| *idx == i) {
                let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(param.ty.trim())));
                let qualified = qualify_type(concrete_ty);
                let trait_name = mono_dyn_trait(&ty).unwrap();
                let name = &param.name;
                if is_ref_only_borrow_type(concrete_ty) {
                    let clean = get_binding_name(name);
                    let mutable = ty.starts_with("&mut ") || ty.starts_with("Option<&mut ");
                    let optional = ty.starts_with("Option<");
                    ffi_params.push(format!(
                        "{name}: {} std::ffi::c_void",
                        if mutable { "*mut" } else { "*const" }
                    ));
                    if optional {
                        bindings.push(if mutable {
                            format!("    let mut guard_{clean} = if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner)) }};")
                        } else {
                            format!("    let guard_{clean} = if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner)) }};")
                        });
                        call_args.push(if mutable {
                            format!("guard_{clean}.as_deref_mut().map(|value| value as &mut dyn {QUALIFIER}::{trait_name})")
                        } else {
                            format!("guard_{clean}.as_deref().map(|value| value as &dyn {QUALIFIER}::{trait_name})")
                        });
                    } else {
                        bindings.push(format!(
                            "    if {name}.is_null() {{ {INVALID_NODE_RETURN} }}"
                        ));
                        bindings.push(if mutable {
                            format!("    let mut guard_{clean} = unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner);")
                        } else {
                            format!("    let guard_{clean} = unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);")
                        });
                        call_args.push(format!(
                            "{}*guard_{clean} as {}dyn {QUALIFIER}::{trait_name}",
                            if mutable { "&mut " } else { "&" },
                            if mutable { "&mut " } else { "&" }
                        ));
                    }
                } else if ty.starts_with("Option<&mut ") {
                    ffi_params.push(format!("{name}: *mut {qualified}"));
                    call_args.push(format!(
                        "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &mut *{name} }} as &mut dyn {QUALIFIER}::{trait_name}) }}"
                    ));
                } else if ty.starts_with("Option<&") {
                    ffi_params.push(format!("{name}: *const {qualified}"));
                    call_args.push(format!(
                        "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &*{name} }} as &dyn {QUALIFIER}::{trait_name}) }}"
                    ));
                } else if ty.starts_with("&mut ") {
                    ffi_params.push(format!("{}: *mut {qualified}", param.name));
                    call_args.push(format!(
                        "unsafe {{ &mut *{name} }} as &mut dyn {QUALIFIER}::{trait_name}",
                        name = param.name
                    ));
                } else {
                    ffi_params.push(format!("{}: *const {qualified}", param.name));
                    call_args.push(format!(
                        "unsafe {{ &*{name} }} as &dyn {QUALIFIER}::{trait_name}",
                        name = param.name
                    ));
                }
            } else {
                match map_param_to_ffi(&param.name, &param.ty) {
                    Some(mapped) => {
                        for (pname, pty) in &mapped.ffi_params {
                            ffi_params.push(format!("{pname}: {pty}"));
                        }
                        bindings.extend(mapped.bindings);
                        call_args.push(mapped.call_expr);
                    }
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
        }

        if !ok {
            continue;
        }
        let invalid_return = invalid_parameter_return(&call_wrap);
        hoist_owned_takes(&mut bindings);
        for binding in &mut bindings {
            *binding = binding.replace(INVALID_NODE_RETURN, invalid_return);
        }
        append_tuple_out_params(&mut ffi_params, &call_wrap);
        append_borrowed_slice_out_param(&mut ffi_params, &call_wrap);

        let call = if func.is_async {
            let Some(call) = async_fn_call(func, &call_args) else {
                continue;
            };
            call
        } else {
            wrap_canonical_call(
                func,
                format!(
                    "{function}({args}){sentinel}",
                    function = sdk_function_path(func),
                    args = call_args.join(", "),
                    sentinel = func.ret_sentinel
                ),
            )
        };

        let preamble = if bindings.is_empty() {
            String::new()
        } else {
            format!("{}\n", bindings.join("\n"))
        };
        let body = generate_return_body(&call_wrap, &call, &preamble);
        let helpers = generate_vec_result_helpers(&ffi_name, value_wrap);
        let ownership = wrapper_ownership_doc(
            func,
            &ffi_name,
            value_wrap,
            boxed_ty.as_deref(),
            matches!(call_wrap, FfiReturn::AsyncCallback(_)),
        )
        .unwrap_or_default();
        let notes: String = func
            .params
            .iter()
            .filter_map(|param| {
                get_param_ownership_note(&param.ty)
                    .map(|note| format!("#[doc = \"ffi-param {}: {note}\"]\n", param.name))
            })
            .collect();

        wrappers.push((
            ffi_name.clone(),
            format!(
                "{notes}{ownership}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}({params}){ret_decl} {{\n{body}\n}}{helpers}",
                params = ffi_params.join(", "),
            ),
            boxed_ty.clone(),
        ));
    }
    wrappers
}

enum FfiReturn {
    Void,
    Direct,
    BoxReturn,
    OptionBoxReturn,
    StringReturn,
    OptionStringReturn,
    ArcRefReturn,
    OptionArcRefReturn,
    NodeReturn(NodeReturnSpec),
    OptionNodeReturn(NodeReturnSpec),
    NodeArrayReturn(NodeKind),
    EnumReturn,
    OptionEnumReturn,
    OptionF32Return,
    OptionF64Return,
    OptionI32Return,
    OptionU32Return,
    // `Option<usize>` as `i64`: -1 is None, and a value above `i64::MAX` saturates.
    OptionUsizeReturn,
    OptionBoolReturn,
    // A copied byte buffer plus cursor. SDK ByteReader values borrow transient views of this data.
    OwnedByteReaderReturn,
    // Owned snapshots of the two public process-static effect metadata slices.
    EffectInputSliceReturn,
    EffectKindSliceReturn,
    VecReturn(VecReturnSpec),
    OptionVecReturn(VecReturnSpec),
    HashMapReturn(HashMapReturnSpec),
    OptionHashMapReturn(HashMapReturnSpec),
    // The element type of a boxed scalar slice (`Box<[T]>`).
    BoxSliceReturn(String),
    OptionBoxSliceReturn(String),
    TupleReturn(Vec<String>),
    OptionTupleReturn(Vec<String>),
    // The scalar element type of a copied borrowed slice. The FFI owns the copied Vec.
    SliceReturn(String),
    // A borrowed non-scalar slice returns its base and writes its length to `out_len`.
    BorrowedSliceReturn,
    RefReturn,
    OptionRefReturn,
    OptionBorrowedRefReturn,
    AsyncCallback(Box<AsyncCallbackSpec>),
    // `Arc<T>` / `Option<Arc<T>>`: the shared value is immutable, so C receives an owned clone of T
    // through T's own carrier and frees it as it would a T return.
    SharedClone(Box<FfiReturn>),
    // The scalar element type of a boxed `Vec<Vec<T>>`, read one inner list at a time.
    NestedVecReturn(String),
    // A fixed array of owned structs, written as boxed handles into the caller's `out_values` array.
    ArrayOutReturn(String),
    // `AccessibilityOperationOutcome<R>`: true when the operation ran; otherwise false with the
    // block reason discriminant written to `out_0`.
    OperationOutcomeReturn,
    // `MidiAccessPortsOutcome<P>`: a boxed outcome read through its `_result_*` helpers, holding the
    // qualified port type P.
    PortsOutcomeReturn(String),
    // `XmlRecord<String, String>`: a boxed record read by index or key through `_result_*` helpers.
    StringRecordReturn,
    // `Arc<dyn Fn() + Send + Sync>` returned as a disposer: a boxed `FfiDisposer` handle.
    DisposerReturn,
}

// A future return lowered to `complete_fn(complete_ctx, value, error)`: `value` is `value_ty`,
// converted from the future's output exactly as the synchronous `value` return would be.
struct AsyncCallbackSpec {
    // The value is the caller's `out` box, handed back; `value_rust_ty` names its type.
    out_round_trip: bool,
    value: FfiReturn,
    value_ty: String,
    value_rust_ty: String,
    fallible: bool,
}

struct VecReturnSpec {
    element_ty: String,
    element_is_ref: bool,
}

#[derive(Clone)]
struct NodeReturnSpec {
    kind: NodeKind,
    concrete: Option<String>,
}

struct HashMapReturnSpec {
    key_ty: String,
    value_ty: String,
}

fn async_future_output(ty: &str) -> Option<(String, bool)> {
    // An `async fn`'s declared output: a `Result<T, FlightError>` settles fallibly with T.
    if let Some(output) = ty
        .strip_prefix(ASYNC_FN_OUTPUT)
        .and_then(|rest| rest.strip_prefix('<'))
        .and_then(|rest| rest.strip_suffix('>'))
    {
        if let Some((out_ty, declared)) = split_async_out(output.trim()) {
            let declared = strip_crate_paths(&resolve_type_alias(&declared));
            let fallible = declared.starts_with("Result<");
            if fallible && async_future_output(&format!("{ASYNC_FN_OUTPUT}<{declared}>")).is_none()
            {
                return None;
            }
            return Some((format!("{ASYNC_OUT_MARKER}<{out_ty}>"), fallible));
        }
        let mut resolved = strip_crate_paths(&resolve_type_alias(output.trim()));
        if let Some(target) = RESULT_ALIASES
            .get()
            .and_then(|aliases| aliases.get(&resolved))
        {
            resolved = strip_crate_paths(target);
        }
        // A unit output settles as `true`; the completion's error string carries any rejection.
        if resolved == "()" {
            return Some((resolved, false));
        }
        // A rejection type with a completion error string: `FlightError`, or an `Unknown` reason.
        if let Some(value) = resolved
            .strip_prefix("Result<")
            .and_then(|rest| rest.strip_suffix('>'))
            .and_then(|rest| {
                let rest = rest.trim();
                return rest
                    .strip_suffix("FlightError")
                    .or_else(|| rest.strip_suffix("Unknown"));
            })
            .and_then(|rest| rest.trim_end().strip_suffix(','))
        {
            return Some((canonical_async_output(value.trim()).0, true));
        }
        // Any other rejection type has no completion error string.
        if resolved.starts_with("Result<") {
            return None;
        }
        return Some((canonical_async_output(&resolved).0, false));
    }
    for &(alias, fallible) in ASYNC_FUTURE_ALIASES {
        if let Some(output) = ty
            .strip_prefix(alias)
            .and_then(|rest| rest.strip_prefix('<'))
            .and_then(|rest| rest.strip_suffix('>'))
        {
            return Some((output.trim().to_string(), fallible));
        }
    }
    None
}

// An `async fn` output naming a canonical carrier settles as its one shared handle: `T` becomes
// `Ref<T>` and `Option<T>` becomes `Option<Ref<T>>`; the bool says whether the value is wrapped.
fn canonical_async_output(output: &str) -> (String, Option<bool>) {
    let (inner, optional) = match output
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        Some(inner) => (inner.trim(), true),
        None => (output.trim(), false),
    };
    if !is_canonical_ref_carrier(inner) {
        return (output.to_string(), None);
    }
    if optional {
        return (format!("Option<Ref<{inner}>>"), Some(true));
    }
    return (format!("Ref<{inner}>"), Some(false));
}

// The call of an `async fn` wrapper: every argument is captured as an owned value first and the
// future re-borrows the captures, so it reads nothing the caller still owns once the call returns.
// A canonical-carrier output settles as its one shared handle. None when an argument cannot be
// captured.
fn async_fn_call(func: &ParsedFn, call_args: &[String]) -> Option<String> {
    if call_args.len() != func.params.len() {
        return None;
    }
    // An out round-trip lends the caller's out record to the future once every argument has been
    // accepted; the completion hands the same pointer back, and nothing frees it.
    let out_round_trip = is_async_out_round_trip(func);
    let mut captures = Vec::new();
    let mut passes = Vec::new();
    for (index, (param, expr)) in func.params.iter().zip(call_args).enumerate() {
        if out_round_trip && param.name == "out" {
            captures.push(format!(
                "let ffi_async_out = crate::async_callback::FfiAsyncOut({});",
                param.name
            ));
            passes.push(
                "unsafe { &mut *crate::async_callback::get_ffi_async_out(&ffi_async_out) }"
                    .to_string(),
            );
            continue;
        }
        let Some((capture, pass)) = async_fn_capture(&param.ty, expr, index) else {
            break;
        };
        captures.push(capture);
        passes.push(pass);
    }
    if passes.len() != func.params.len() {
        return None;
    }
    if out_round_trip {
        return Some(format!(
            "{{ {captures} Box::pin(async move {{ {function}({passes}).await }}) }}",
            captures = captures.join(" "),
            function = sdk_function_path(func),
            passes = passes.join(", ")
        ));
    }
    let output = func
        .ret
        .as_deref()
        .and_then(|ret| ret.strip_prefix(ASYNC_FN_OUTPUT))
        .and_then(|rest| rest.strip_prefix('<'))
        .and_then(|rest| rest.strip_suffix('>'))
        .map(|output| {
            let resolved = strip_crate_paths(&resolve_type_alias(output.trim()));
            return RESULT_ALIASES
                .get()
                .and_then(|aliases| aliases.get(&resolved))
                .map_or(resolved, |target| strip_crate_paths(target));
        })
        .unwrap_or_default();
    let (ok_output, fallible) = match output
        .strip_prefix("Result<")
        .and_then(|rest| rest.strip_suffix('>'))
        .and_then(|rest| {
            let rest = rest.trim();
            return rest
                .strip_suffix("FlightError")
                .or_else(|| rest.strip_suffix("Unknown"));
        })
        .and_then(|rest| rest.trim_end().strip_suffix(','))
    {
        Some(value) => (value.trim().to_string(), true),
        None => (output.clone(), false),
    };
    let share = "std::sync::Arc::new(std::sync::RwLock::new(value))";
    let wrap = match canonical_async_output(&ok_output).1 {
        None => String::new(),
        Some(false) if fallible => format!(".map(|value| {share})"),
        Some(true) if fallible => {
            format!(".map(|value| value.map(|value| {share}))")
        }
        Some(false) => String::new(),
        Some(true) => format!(".map(|value| {share})"),
    };
    let settled = match canonical_async_output(&ok_output).1 {
        Some(false) if !fallible => format!(
            "{{ let value = {function}({passes}).await; {share} }}",
            function = sdk_function_path(func),
            passes = passes.join(", ")
        ),
        _ => format!(
            "{function}({passes}).await{wrap}",
            function = sdk_function_path(func),
            passes = passes.join(", ")
        ),
    };
    return Some(format!(
        "{{ {captures} Box::pin(async move {{ {settled} }}) }}",
        captures = captures.join(" ")
    ));
}

// The marker an `async fn`'s return is parsed into: its future settles through the same completion
// path as a provider future, with the borrowed arguments captured as owned clones first.
const ASYNC_FN_OUTPUT: &str = "FfiAsyncFnOutput";

// The output an `async fn` taking an `out: &mut T` settles with: the out box, handed back.
const ASYNC_OUT_MARKER: &str = "FfiAsyncOut";

// Whether an `async fn` lends its `out` box to the future and gets it back with the result.
fn is_async_out_round_trip(func: &ParsedFn) -> bool {
    return func
        .ret
        .as_deref()
        .and_then(|ret| ret.strip_prefix(ASYNC_FN_OUTPUT))
        .is_some_and(|rest| rest.starts_with(&format!("<{ASYNC_OUT_MARKER}<")));
}

// Whether an `async fn` output settles with no value: `()` or a `Result<(), E>`.
fn is_async_unit_output(output: &str) -> bool {
    let output = output.replace(' ', "");
    return output == "()" || output.starts_with("Result<(),");
}

// The out type and declared output of an `FfiAsyncOut<T, Output>` marker.
fn split_async_out(output: &str) -> Option<(String, String)> {
    let inner = output
        .strip_prefix(ASYNC_OUT_MARKER)?
        .strip_prefix('<')?
        .strip_suffix('>')?;
    let arguments = split_generic_arguments(inner)?;
    if arguments.len() != 2 {
        return None;
    }
    return Some((
        arguments[0].trim().to_string(),
        arguments[1].trim().to_string(),
    ));
}

// The owned capture and the borrowed re-pass for one `async fn` argument, so the driven future
// owns everything it reads and outlives no caller pointer; None for an argument that cannot be
// captured (a mutable borrow would let the future write after the call returned).
fn async_fn_capture(ty: &str, expr: &str, index: usize) -> Option<(String, String)> {
    // Aliases resolve first, as they do for synchronous parameters: `&Uint8Array` is `&[u8]`.
    let ty = strip_crate_paths(&resolve_type_alias(&strip_lifetimes(ty.trim())));
    let name = format!("ffi_async_arg_{index}");
    if ty.starts_with("&mut ") || ty.starts_with("Option<&mut ") || ty.starts_with("&[&") {
        return None;
    }
    if ty.starts_with("&[") {
        return Some((
            format!("let {name} = ({expr}).to_vec();"),
            format!("&{name}"),
        ));
    }
    if ty == "&str" {
        return Some((
            format!("let {name} = ({expr}).to_string();"),
            format!("&{name}"),
        ));
    }
    if ty == "Option<&str>" {
        return Some((
            format!("let {name} = ({expr}).map(str::to_string);"),
            format!("{name}.as_deref()"),
        ));
    }
    let borrowed = ty
        .strip_prefix("Option<&")
        .and_then(|rest| rest.strip_suffix('>'))
        .or_else(|| ty.strip_prefix('&'));
    if let Some(inner) = borrowed {
        if !is_async_capture_cloneable(inner.trim(), 0) {
            return None;
        }
    }
    if ty.starts_with('&') {
        return Some((
            format!("let {name} = ({expr}).clone();"),
            format!("&{name}"),
        ));
    }
    if ty.starts_with("Option<&") {
        return Some((
            format!("let {name} = ({expr}).cloned();"),
            format!("{name}.as_ref()"),
        ));
    }
    return Some((format!("let {name} = {expr};"), name));
}

// Whether an async wrapper can own a clone of a borrowed `ty` for the future's lifetime: a shared
// handle, an owned container, a scalar, a `Clone` type, or a crate alias of one of those.
fn is_async_capture_cloneable(ty: &str, depth: usize) -> bool {
    let outer = ty.split('<').next().unwrap_or(ty).trim();
    if matches!(
        outer,
        "Ref" | "Arc" | "String" | "Vec" | "Option" | "HashMap" | "BTreeMap"
    ) || is_scalar(ty)
        || CLONE_TYPES.get().is_some_and(|types| types.contains(outer))
    {
        return true;
    }
    if depth > 8 || !ty.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return false;
    }
    let Some(definitions) = TYPE_DEFINITIONS.get().and_then(|types| types.get(ty)) else {
        return false;
    };
    return !definitions.is_empty()
        && definitions.iter().all(|(_, definition)| match definition {
            TypeDefinition::Alias(target) => is_async_capture_cloneable(target.trim(), depth + 1),
            TypeDefinition::Nominal { .. } | TypeDefinition::GenericAlias => false,
        });
}

// Owned carriers only: a borrowed return cannot outlive the settled future, and
// tuple out-parameters have no place in a callback.
fn is_async_callback_value(value: &FfiReturn) -> bool {
    !matches!(
        value,
        FfiReturn::Void
            | FfiReturn::TupleReturn(_)
            | FfiReturn::OptionTupleReturn(_)
            | FfiReturn::SliceReturn(_)
            | FfiReturn::BorrowedSliceReturn
            | FfiReturn::RefReturn
            | FfiReturn::OptionRefReturn
            | FfiReturn::OptionBorrowedRefReturn
            | FfiReturn::AsyncCallback(_)
            | FfiReturn::ArrayOutReturn(_)
            | FfiReturn::OperationOutcomeReturn
    )
}

fn append_tuple_out_params(ffi_params: &mut Vec<String>, call_wrap: &FfiReturn) {
    if matches!(call_wrap, FfiReturn::ArrayOutReturn(_)) {
        ffi_params.push("out_values: *mut *mut std::ffi::c_void".to_string());
        return;
    }
    if matches!(call_wrap, FfiReturn::OperationOutcomeReturn) {
        ffi_params.push("out_0: *mut u32".to_string());
        return;
    }
    let (FfiReturn::TupleReturn(elements) | FfiReturn::OptionTupleReturn(elements)) = call_wrap
    else {
        return;
    };
    for (index, element) in elements.iter().enumerate() {
        ffi_params.push(format!("out_{index}: *mut {element}"));
    }
}

fn append_borrowed_slice_out_param(ffi_params: &mut Vec<String>, call_wrap: &FfiReturn) {
    if matches!(call_wrap, FfiReturn::BorrowedSliceReturn) {
        ffi_params.push("out_len: *mut usize".to_string());
    }
}

fn append_async_callback_params(ffi_params: &mut Vec<String>, call_wrap: &FfiReturn) {
    let FfiReturn::AsyncCallback(spec) = call_wrap else {
        return;
    };
    ffi_params.push(format!(
        "complete_fn: Option<extern \"C\" fn(*mut std::ffi::c_void, {}, *mut std::ffi::c_char)>",
        spec.value_ty
    ));
    ffi_params.push("complete_ctx: *mut std::ffi::c_void".to_string());
}

fn invalid_parameter_return(value: &FfiReturn) -> &'static str {
    match value {
        FfiReturn::SharedClone(value) => invalid_parameter_return(value),
        // An async wrapper refuses inside the closure that builds its future, then completes the
        // callback once with the refusal.
        FfiReturn::AsyncCallback(_) => "return None;",
        FfiReturn::Void | FfiReturn::TupleReturn(_) | FfiReturn::ArrayOutReturn(_) => "return;",
        FfiReturn::OptionTupleReturn(_) => "return false;",
        FfiReturn::BorrowedSliceReturn => "return std::ptr::null();",
        FfiReturn::OptionEnumReturn
        | FfiReturn::OptionU32Return
        | FfiReturn::OptionUsizeReturn
        | FfiReturn::OptionBoolReturn => "return -1;",
        FfiReturn::OptionF32Return => "return f32::NAN;",
        FfiReturn::OptionF64Return => "return f64::NAN;",
        FfiReturn::OptionI32Return => "return i64::MIN;",
        FfiReturn::Direct | FfiReturn::EnumReturn | FfiReturn::OperationOutcomeReturn => {
            "return Default::default();"
        }
        FfiReturn::BoxReturn
        | FfiReturn::OptionBoxReturn
        | FfiReturn::StringReturn
        | FfiReturn::OptionStringReturn
        | FfiReturn::ArcRefReturn
        | FfiReturn::OptionArcRefReturn
        | FfiReturn::NodeReturn(_)
        | FfiReturn::OptionNodeReturn(_)
        | FfiReturn::NodeArrayReturn(_)
        | FfiReturn::OwnedByteReaderReturn
        | FfiReturn::EffectInputSliceReturn
        | FfiReturn::EffectKindSliceReturn
        | FfiReturn::VecReturn(_)
        | FfiReturn::OptionVecReturn(_)
        | FfiReturn::HashMapReturn(_)
        | FfiReturn::OptionHashMapReturn(_)
        | FfiReturn::BoxSliceReturn(_)
        | FfiReturn::OptionBoxSliceReturn(_)
        | FfiReturn::SliceReturn(_)
        | FfiReturn::RefReturn
        | FfiReturn::OptionRefReturn
        | FfiReturn::OptionBorrowedRefReturn
        | FfiReturn::NestedVecReturn(_)
        | FfiReturn::PortsOutcomeReturn(_)
        | FfiReturn::StringRecordReturn
        | FfiReturn::DisposerReturn => "return std::ptr::null_mut();",
    }
}

// The value a callback receives alongside a non-null error: null for handles, false, NaN, -1 for
// signed carriers (the `Option<enum>` / `Option<u32>` / `Option<bool>` sentinel), and 0 otherwise.
fn get_async_callback_empty_value(value_ty: &str) -> &'static str {
    if value_ty.starts_with("*mut ") {
        return "std::ptr::null_mut()";
    }
    match value_ty {
        "bool" => "false",
        "f32" => "f32::NAN",
        "f64" => "f64::NAN",
        "i8" | "i16" | "i32" | "i64" | "isize" => "-1",
        _ => "0",
    }
}

// The caller-owned `error` string is null on success; on rejection, or a panic while building or
// polling the future, `value` is the type's empty carrier.
fn generate_async_callback_body(spec: &AsyncCallbackSpec, call: &str, preamble: &str) -> String {
    let value_ty = &spec.value_ty;
    let empty = get_async_callback_empty_value(value_ty);
    // Once an out round-trip starts, every completion hands the caller's `out` back: on fulfilment,
    // rejection, a panic while polling, and a task dropped before it settles. Nothing frees it.
    let out = "crate::async_callback::get_ffi_async_out(&ffi_out_return)";
    let started_empty = if spec.out_round_trip { out } else { empty };
    let settled = if spec.out_round_trip {
        String::new()
    } else if spec.value_rust_ty == "()" {
        "{ let () = value; (true, std::ptr::null_mut()) }".to_string()
    } else {
        let convert = generate_return_body(&spec.value, "value", "");
        format!("((move || -> {value_ty} {{\n{convert}\n            }})(), std::ptr::null_mut())")
    };
    let arms = if spec.out_round_trip {
        let result = if spec.fallible { "result" } else { "()" };
        let error = if spec.fallible {
            "match result { Ok(()) => std::ptr::null_mut(), Err(error) => crate::async_callback::get_ffi_async_error_string(&error) }"
        } else {
            "std::ptr::null_mut()"
        };
        format!(
            "            Ok({result}) => ({out}, {error}),\n            \
                 Err(error) => ({out}, error),"
        )
    } else if spec.fallible {
        format!(
            "            Ok(Ok(value)) => {settled},\n            \
                 Ok(Err(error)) => ({empty}, crate::async_callback::get_ffi_async_error_string(&error)),\n            \
                 Err(error) => ({empty}, error),"
        )
    } else {
        format!(
            "            Ok(value) => {settled},\n            \
                 Err(error) => ({empty}, error),"
        )
    };
    // A panic while building the future (a parameter binding's assertion, a typed throw, or a host
    // provider panicking before it returns a future) completes the callback once, here, and nothing
    // is driven; so the parameter preamble runs inside the same guarded closure as the call.
    format!(
        "    let Some(complete_fn) = complete_fn else {{\n        return;\n    }};\n    let future = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n{preamble}    Some({call})\n    }})) {{\n        \
                 Ok(Some(future)) => future,\n        \
                 Ok(None) => {{\n            \
                     complete_fn(complete_ctx, {empty}, crate::async_callback::get_ffi_async_refusal_string());\n            \
                     return;\n        \
                 }}\n        \
                 Err(payload) => {{\n            \
                     complete_fn(complete_ctx, {empty}, crate::async_callback::get_ffi_async_panic_string(payload));\n            \
                     return;\n        \
                 }}\n    \
             }};\n    \
             let complete_ctx = crate::async_callback::FfiAsyncContext(complete_ctx);\n{out_return}    \
             crate::async_callback::drive_ffi_async(Box::pin(async move {{\n        \
                 let guard = crate::async_callback::FfiCompletionGuard::new(move || {{\n            \
                     complete_fn(crate::async_callback::get_ffi_async_context(&complete_ctx), {started_empty}, crate::async_callback::get_ffi_async_dropped_string());\n        \
                 }});\n        \
                 let (value, error) = match crate::async_callback::settle_ffi_async(future).await {{\n{arms}\n        \
                 }};\n        \
                 guard.disarm();\n        \
                 complete_fn(crate::async_callback::get_ffi_async_context(&complete_ctx), value, error);\n    \
             }}));",
        out_return = if spec.out_round_trip {
            "    let ffi_out_return = crate::async_callback::FfiAsyncOut(out);\n"
        } else {
            ""
        }
    )
}

fn generate_return_body(call_wrap: &FfiReturn, call: &str, preamble: &str) -> String {
    match call_wrap {
        FfiReturn::AsyncCallback(spec) => generate_async_callback_body(spec, call, preamble),
        FfiReturn::SharedClone(value) => {
            let call = if matches!(
                **value,
                FfiReturn::OptionBoxReturn | FfiReturn::OptionVecReturn(_)
            ) {
                format!("{call}.map(|shared| (*shared).clone())")
            } else {
                format!("(*{call}).clone()")
            };
            generate_return_body(value, &call, preamble)
        }
        FfiReturn::Void => format!("{preamble}    {call};"),
        FfiReturn::Direct => format!("{preamble}    return {call};"),
        FfiReturn::BoxReturn => {
            format!("{preamble}    return Box::into_raw(Box::new({call}));")
        }
        FfiReturn::StringReturn => format!(
            "{preamble}    let s = {call};\n    \
                 let c_str = std::ffi::CString::new(s).unwrap_or_default();\n    \
                 return c_str.into_raw();"
        ),
        FfiReturn::OptionStringReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(s) => std::ffi::CString::new(s).unwrap_or_default().into_raw(),\n        \
                 None => std::ptr::null_mut(),\n    \
                 }}"
        ),
        FfiReturn::ArcRefReturn => format!(
            "{preamble}    let arc = {call};\n    \
                 return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;"
        ),
        FfiReturn::OptionArcRefReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(arc) => Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void,\n        \
                 None => std::ptr::null_mut(),\n    \
                 }}"
        ),
        FfiReturn::NodeReturn(spec) => {
            let constructor = node_handle_constructor(spec, call);
            format!("{preamble}    return Box::into_raw(Box::new({constructor}));")
        }
        FfiReturn::OptionNodeReturn(spec) => {
            let constructor = node_handle_constructor(spec, "node");
            format!(
                "{preamble}    match {call} {{\n        \
                     Some(node) => Box::into_raw(Box::new({constructor})),\n        \
                     None => std::ptr::null_mut(),\n    \
                     }}"
            )
        }
        FfiReturn::NodeArrayReturn(kind) => {
            let map = match kind {
                NodeKind::Node => "ffi_node_ref_from_node",
                NodeKind::Node2D => "ffi_node_ref_from_node2d",
                NodeKind::Node3D => "ffi_node_ref_from_node3d",
            };
            format!(
                "{preamble}    let values = {call}.into_iter().map({map}).collect();\n    \
                     return Box::into_raw(Box::new(FlightNodeArray {{ values }}));"
            )
        }
        FfiReturn::EnumReturn => format!("{preamble}    return {call} as u32;"),
        FfiReturn::OptionEnumReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v as i32,\n        \
                 None => -1,\n    \
                 }}"
        ),
        FfiReturn::OptionF32Return => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v,\n        \
                 None => f32::NAN,\n    \
                 }}"
        ),
        FfiReturn::OptionF64Return => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v,\n        \
                 None => f64::NAN,\n    \
                 }}"
        ),
        FfiReturn::OptionI32Return => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v as i64,\n        \
                 None => i64::MIN,\n    \
                 }}"
        ),
        FfiReturn::OptionU32Return => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v as i64,\n        \
                 None => -1,\n    \
                 }}"
        ),
        FfiReturn::OptionUsizeReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => i64::try_from(v).unwrap_or(i64::MAX),\n        \
                 None => -1,\n    \
                 }}"
        ),
        FfiReturn::OptionBoolReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v as i32,\n        \
                 None => -1,\n    \
                 }}"
        ),
        FfiReturn::OwnedByteReaderReturn => format!(
            "{preamble}    let reader = {call};\n    \
                 return Box::into_raw(Box::new(FfiOwnedByteReader {{ bytes: reader.view.to_vec().into_boxed_slice(), offset: reader.offset }}));"
        ),
        FfiReturn::EffectInputSliceReturn => format!(
            "{preamble}    let values = {call};\n    \
                 return Box::into_raw(Box::new(values.to_vec())) as *mut std::ffi::c_void;"
        ),
        FfiReturn::EffectKindSliceReturn => format!(
            "{preamble}    let values: Vec<String> = {call}.iter().map(|value| (*value).to_owned()).collect();\n    \
                 return Box::into_raw(Box::new(values)) as *mut std::ffi::c_void;"
        ),
        FfiReturn::OptionBoxReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => Box::into_raw(Box::new(v)),\n        \
                 None => std::ptr::null_mut(),\n    \
                 }}"
        ),
        FfiReturn::SliceReturn(_) => format!(
            "{preamble}    let slice = {call};\n    \
                 return Box::into_raw(Box::new(slice.to_vec())) as *mut std::ffi::c_void;"
        ),
        FfiReturn::BorrowedSliceReturn => format!(
            "{preamble}    let slice = {call};\n    \
                 if !out_len.is_null() {{ unsafe {{ *out_len = slice.len(); }} }}\n    \
                 return slice.as_ptr();"
        ),
        FfiReturn::RefReturn => format!("{preamble}    return {call} as *const _;"),
        FfiReturn::OptionRefReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v.as_ptr(),\n        \
                 None => std::ptr::null(),\n    \
                 }}"
        ),
        FfiReturn::OptionBorrowedRefReturn => format!(
            "{preamble}    match {call} {{\n        \
                 Some(v) => v as *const _,\n        \
                 None => std::ptr::null(),\n    \
                 }}"
        ),
        FfiReturn::VecReturn(_) | FfiReturn::HashMapReturn(_) | FfiReturn::BoxSliceReturn(_) => {
            format!(
                "{preamble}    let vec = {call};\n    \
                 return Box::into_raw(Box::new(vec)) as *mut std::ffi::c_void;"
            )
        }
        FfiReturn::OptionVecReturn(_)
        | FfiReturn::OptionHashMapReturn(_)
        | FfiReturn::OptionBoxSliceReturn(_) => format!(
            "{preamble}    match {call} {{\n        \
                 Some(vec) => Box::into_raw(Box::new(vec)) as *mut std::ffi::c_void,\n        \
                 None => std::ptr::null_mut(),\n    \
                 }}"
        ),
        FfiReturn::NestedVecReturn(_) => format!(
            "{preamble}    let lists = {call};\n    \
                 return Box::into_raw(Box::new(lists)) as *mut std::ffi::c_void;"
        ),
        // Null `out_values` drops the values; otherwise every slot receives an owned handle.
        FfiReturn::ArrayOutReturn(element) => {
            let value = if element.starts_with("flight_sdk::Ref<") {
                "std::sync::Arc::new(std::sync::RwLock::new(value))"
            } else {
                "value"
            };
            format!(
                "{preamble}    let values = {call};\n    \
                     if out_values.is_null() {{ return; }}\n    \
                     for (index, value) in values.into_iter().enumerate() {{\n        \
                         unsafe {{ *out_values.add(index) = Box::into_raw(Box::new({value})) as *mut std::ffi::c_void; }}\n    \
                     }}"
            )
        }
        FfiReturn::OperationOutcomeReturn => format!(
            "{preamble}    match {call} {{\n        \
                 flight_sdk::AccessibilityOperationOutcome::Ok(_) => true,\n        \
                 flight_sdk::AccessibilityOperationOutcome::Blocked(blocked) => {{\n            \
                     if !out_0.is_null() {{ unsafe {{ *out_0 = blocked.reason as u32; }} }}\n            \
                     false\n        \
                 }}\n    \
                 }}"
        ),
        FfiReturn::DisposerReturn => format!(
            "{preamble}    let dispose = {call};\n    \
                 return Box::into_raw(Box::new(FfiDisposer {{ dispose }}));"
        ),
        FfiReturn::StringRecordReturn => format!(
            "{preamble}    let record = {call};\n    \
                 return Box::into_raw(Box::new(record)) as *mut std::ffi::c_void;"
        ),
        FfiReturn::PortsOutcomeReturn(_) => format!(
            "{preamble}    let outcome = {call};\n    \
                 return Box::into_raw(Box::new(outcome)) as *mut std::ffi::c_void;"
        ),
        FfiReturn::TupleReturn(elements) => {
            let mut body = format!("{preamble}    let result = {call};");
            for (index, _) in elements.iter().enumerate() {
                write!(
                    body,
                    "\n    if !out_{index}.is_null() {{ unsafe {{ *out_{index} = result.{index}; }} }}"
                )
                .unwrap();
            }
            body
        }
        // Present -> true with every element written; absent -> false with outputs untouched.
        FfiReturn::OptionTupleReturn(elements) => {
            let mut body = format!(
                "{preamble}    let Some(result) = {call} else {{\n        return false;\n    }};"
            );
            for (index, _) in elements.iter().enumerate() {
                write!(
                    body,
                    "\n    if !out_{index}.is_null() {{ unsafe {{ *out_{index} = result.{index}; }} }}"
                )
                .unwrap();
            }
            body.push_str("\n    return true;");
            body
        }
    }
}

fn node_handle_constructor(spec: &NodeReturnSpec, value: &str) -> String {
    if spec.concrete.is_some() {
        return match spec.kind {
            NodeKind::Node => format!("ffi_node_from_concrete({value})"),
            NodeKind::Node2D => format!("ffi_node_from_concrete_2d({value})"),
            NodeKind::Node3D => format!("ffi_node_from_concrete_3d({value})"),
        };
    }
    return match spec.kind {
        NodeKind::Node => format!("ffi_node_from_node_ref({value})"),
        NodeKind::Node2D => format!("ffi_node_from_node2d_ref({value})"),
        NodeKind::Node3D => format!("ffi_node_from_node3d_ref({value})"),
    };
}

// A boxed `Vec<T>` or `Box<[T]>` result handle reads through `_result_len` / `_result_get` and is
// released by `_result_free`. Both are contiguous, so `_result_get(result, 0)` of a scalar slice is
// the base of `_result_len` elements.
fn generate_vec_result_helpers(ffi_name: &str, call_wrap: &FfiReturn) -> String {
    if matches!(call_wrap, FfiReturn::EffectInputSliceReturn) {
        return generate_effect_input_result_helpers(ffi_name);
    }
    if matches!(call_wrap, FfiReturn::EffectKindSliceReturn) {
        return generate_effect_kind_result_helpers(ffi_name);
    }
    if let FfiReturn::HashMapReturn(spec) | FfiReturn::OptionHashMapReturn(spec) = call_wrap {
        return generate_hash_map_result_helpers(ffi_name, spec);
    }
    let (element_ty, element_is_ref, container) = match call_wrap {
        FfiReturn::VecReturn(spec) | FfiReturn::OptionVecReturn(spec) => (
            spec.element_ty.as_str(),
            spec.element_is_ref,
            format!("Vec<{}>", spec.element_ty),
        ),
        FfiReturn::BoxSliceReturn(element) | FfiReturn::OptionBoxSliceReturn(element) => {
            (element.as_str(), false, format!("Box<[{element}]>"))
        }
        FfiReturn::SliceReturn(element) => (element.as_str(), false, format!("Vec<{element}>")),
        FfiReturn::NestedVecReturn(element) => {
            return generate_nested_vec_result_helpers(ffi_name, element);
        }
        FfiReturn::PortsOutcomeReturn(port) => {
            return generate_ports_outcome_result_helpers(ffi_name, port);
        }
        FfiReturn::StringRecordReturn => return generate_string_record_result_helpers(ffi_name),
        _ => return String::new(),
    };
    let get_return = if element_is_ref {
        "*const std::ffi::c_void".to_string()
    } else {
        format!("*const {element_ty}")
    };
    let get_value = if element_is_ref {
        "value as *const _ as *const std::ffi::c_void".to_string()
    } else {
        "value as *const _".to_string()
    };
    let borrowed = borrowed_ownership_doc(&format!("the {ffi_name} result handle remains alive"));
    format!(
        "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_len(result: *const std::ffi::c_void) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.len();\n}}\n{borrowed}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, index: usize) -> {get_return} {{\n    if result.is_null() {{ return std::ptr::null(); }}\n    match unsafe {{ &*(result as *const {container}) }}.get(index) {{\n        Some(value) => {get_value},\n        None => std::ptr::null(),\n    }}\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_free(result: *mut {container}) {{\n    if !result.is_null() {{ unsafe {{ drop(Box::from_raw(result)); }} }}\n}}"
    )
}

// A boxed `HashMap<K, V>` result exposes borrowed value pointers. String keys cross as independent
// owned copies; scalar keys cross directly. The map owns every value until `_result_free`.
fn generate_hash_map_result_helpers(ffi_name: &str, spec: &HashMapReturnSpec) -> String {
    let key = &spec.key_ty;
    let value = &spec.value_ty;
    let container = format!("std::collections::HashMap<{key}, {value}>");
    let borrowed = borrowed_ownership_doc(&format!("the {ffi_name} result handle remains alive"));
    let scalar_vector_element = value
        .strip_prefix("Vec<")
        .and_then(|rest| rest.strip_suffix('>'))
        .filter(|element| is_scalar(element));
    let accessors = if let Some(element) = scalar_vector_element {
        format!(
            "#[doc = \"flight-ffi contract|Returns the number of scalar values stored for key, or zero for a NULL result or missing key.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get_len(result: *const std::ffi::c_void, key: {key}) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.get(&key).map_or(0, Vec::len);\n}}\n#[doc = \"flight-ffi contract|Copies one scalar value for key and index into out_value and returns true. NULL results or outputs, missing keys, and out-of-range indices return false without writing.\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, key: {key}, index: usize, out_value: *mut {element}) -> bool {{\n    if result.is_null() || out_value.is_null() {{ return false; }}\n    let Some(value) = unsafe {{ &*(result as *const {container}) }}.get(&key).and_then(|values| values.get(index)) else {{ return false; }};\n    unsafe {{ *out_value = *value; }}\n    true\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get_key(result: *const std::ffi::c_void, index: usize, out_key: *mut {key}) -> bool {{\n    if result.is_null() || out_key.is_null() {{ return false; }}\n    let mut keys: Vec<{key}> = unsafe {{ &*(result as *const {container}) }}.keys().copied().collect();\n    keys.sort_unstable();\n    let Some(key) = keys.get(index) else {{ return false; }};\n    unsafe {{ *out_key = *key; }}\n    true\n}}\n"
        )
    } else if key == "String" {
        let owned_key = ownership_doc("owned-return", "flight_free_string", "std::ffi::c_char");
        format!(
            "{borrowed}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, key: *const std::ffi::c_char) -> *const {value} {{\n    if result.is_null() || key.is_null() {{ return std::ptr::null(); }}\n    let key = unsafe {{ std::ffi::CStr::from_ptr(key) }}.to_str().unwrap_or(\"\");\n    match unsafe {{ &*(result as *const {container}) }}.get(key) {{\n        Some(value) => value as *const _,\n        None => std::ptr::null(),\n    }}\n}}\n{owned_key}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get_key(result: *const std::ffi::c_void, index: usize) -> *mut std::ffi::c_char {{\n    if result.is_null() {{ return std::ptr::null_mut(); }}\n    match unsafe {{ &*(result as *const {container}) }}.keys().nth(index) {{\n        Some(key) => std::ffi::CString::new(key.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}\n}}\n"
        )
    } else {
        format!(
            "{borrowed}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, key: {key}) -> *const {value} {{\n    if result.is_null() {{ return std::ptr::null(); }}\n    match unsafe {{ &*(result as *const {container}) }}.get(&key) {{\n        Some(value) => value as *const _,\n        None => std::ptr::null(),\n    }}\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get_key(result: *const std::ffi::c_void, index: usize, out_key: *mut {key}) -> bool {{\n    if result.is_null() || out_key.is_null() {{ return false; }}\n    let mut keys: Vec<{key}> = unsafe {{ &*(result as *const {container}) }}.keys().copied().collect();\n    keys.sort_unstable();\n    let Some(key) = keys.get(index) else {{ return false; }};\n    unsafe {{ *out_key = *key; }}\n    true\n}}\n"
        )
    };
    format!(
        "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_len(result: *const std::ffi::c_void) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.len();\n}}\n{accessors}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_free(result: *mut {container}) {{\n    if !result.is_null() {{ unsafe {{ drop(Box::from_raw(result)); }} }}\n}}"
    )
}

// Process-static effect metadata crosses the ABI as an owned snapshot. Enum reads use -1 for a
// null handle or out-of-range index; kind reads return independent owned strings.
fn generate_effect_input_result_helpers(ffi_name: &str) -> String {
    let container = "Vec<flight_sdk::EffectInput>";
    format!(
        "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_len(result: *const std::ffi::c_void) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.len();\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, index: usize) -> i32 {{\n    if result.is_null() {{ return -1; }}\n    return unsafe {{ &*(result as *const {container}) }}.get(index).map_or(-1, |value| *value as i32);\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_free(result: *mut {container}) {{\n    if !result.is_null() {{ unsafe {{ drop(Box::from_raw(result)); }} }}\n}}"
    )
}

fn generate_effect_kind_result_helpers(ffi_name: &str) -> String {
    let container = "Vec<String>";
    let owned = ownership_doc("owned-return", "flight_free_string", "std::ffi::c_char");
    format!(
        "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_len(result: *const std::ffi::c_void) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.len();\n}}\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, index: usize) -> *mut std::ffi::c_char {{\n    if result.is_null() {{ return std::ptr::null_mut(); }}\n    match unsafe {{ &*(result as *const {container}) }}.get(index) {{\n        Some(value) => std::ffi::CString::new(value.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_free(result: *mut {container}) {{\n    if !result.is_null() {{ unsafe {{ drop(Box::from_raw(result)); }} }}\n}}"
    )
}

// A boxed `Vec<Vec<T>>` result: `_result_len` counts the inner lists, `_result_get_len` and
// `_result_get` give one inner list's length and base (null when out of range or empty), and
// `_result_free` releases every list. Inner bases stay valid until that free.
fn generate_nested_vec_result_helpers(ffi_name: &str, element: &str) -> String {
    let container = format!("Vec<Vec<{element}>>");
    let borrowed = borrowed_ownership_doc(&format!("the {ffi_name} result handle remains alive"));
    format!(
        "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_len(result: *const std::ffi::c_void) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.len();\n}}\n{borrowed}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, index: usize) -> *const {element} {{\n    if result.is_null() {{ return std::ptr::null(); }}\n    match unsafe {{ &*(result as *const {container}) }}.get(index) {{\n        Some(list) if !list.is_empty() => list.as_ptr(),\n        _ => std::ptr::null(),\n    }}\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get_len(result: *const std::ffi::c_void, index: usize) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.get(index).map_or(0, |list| list.len());\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_free(result: *mut {container}) {{\n    if !result.is_null() {{ unsafe {{ drop(Box::from_raw(result)); }} }}\n}}"
    )
}

// A boxed `MidiAccessPortsOutcome<P>` result: `_result_reason` is the reason discriminant (-1 for
// NULL), `_result_has_ports` tells an absent list from an empty one, and `_result_len` counts ports.
// `_result_get` returns an owned clone of one port's Ref handle (NULL for NULL or out of range) that
// outlives the outcome and is released once by `flight_free_<port>_ref`.
fn generate_ports_outcome_result_helpers(ffi_name: &str, port: &str) -> String {
    let container = format!("flight_sdk::MidiAccessPortsOutcome<{port}>");
    let owned_port = format!("flight_sdk::Ref<{port}>");
    let owned = ownership_doc(
        "owned-return",
        &format!("flight_free_{}", boxed_free_suffix(&owned_port)),
        &owned_port,
    );
    format!(
        "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_reason(result: *const std::ffi::c_void) -> i32 {{\n    if result.is_null() {{ return -1; }}\n    return unsafe {{ &*(result as *const {container}) }}.reason as i32;\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_has_ports(result: *const std::ffi::c_void) -> bool {{\n    if result.is_null() {{ return false; }}\n    return unsafe {{ &*(result as *const {container}) }}.ports.is_some();\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_len(result: *const std::ffi::c_void) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.ports.as_ref().map_or(0, |ports| ports.len());\n}}\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, index: usize) -> *mut std::ffi::c_void {{\n    if result.is_null() {{ return std::ptr::null_mut(); }}\n    match unsafe {{ &*(result as *const {container}) }}.ports.as_ref().and_then(|ports| ports.get(index)) {{\n        Some(port) => Box::into_raw(Box::new(port.clone())) as *mut std::ffi::c_void,\n        None => std::ptr::null_mut(),\n    }}\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_free(result: *mut {container}) {{\n    if !result.is_null() {{ unsafe {{ drop(Box::from_raw(result)); }} }}\n}}"
    )
}

// A boxed `XmlRecord<String, String>` result: `_result_len` counts entries, `_result_get_key` /
// `_result_get_value` read one entry in insertion order, and `_result_get` looks a value up by key.
// Every string is an owned copy freed with `flight_free_string`; missing entries read NULL.
fn generate_string_record_result_helpers(ffi_name: &str) -> String {
    // The record type is public through `parse_xml_attributes` but lives in the `xml_native` module.
    let container = "flight_sdk::xml_native::XmlRecord<String, String>";
    let owned = ownership_doc("owned-return", "flight_free_string", "std::ffi::c_char");
    format!(
        "\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_len(result: *const std::ffi::c_void) -> usize {{\n    if result.is_null() {{ return 0; }}\n    return unsafe {{ &*(result as *const {container}) }}.len();\n}}\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get(result: *const std::ffi::c_void, key: *const std::ffi::c_char) -> *mut std::ffi::c_char {{\n    if result.is_null() || key.is_null() {{ return std::ptr::null_mut(); }}\n    let key = unsafe {{ std::ffi::CStr::from_ptr(key) }}.to_str().unwrap_or(\"\");\n    match unsafe {{ &*(result as *const {container}) }}.get(key) {{\n        Some(value) => std::ffi::CString::new(value.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}\n}}\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get_key(result: *const std::ffi::c_void, index: usize) -> *mut std::ffi::c_char {{\n    if result.is_null() {{ return std::ptr::null_mut(); }}\n    match unsafe {{ &*(result as *const {container}) }}.keys().nth(index) {{\n        Some(key) => std::ffi::CString::new(key.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}\n}}\n{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_get_value(result: *const std::ffi::c_void, index: usize) -> *mut std::ffi::c_char {{\n    if result.is_null() {{ return std::ptr::null_mut(); }}\n    let record = unsafe {{ &*(result as *const {container}) }};\n    match record.keys().nth(index).and_then(|key| record.get(key.as_str())) {{\n        Some(value) => std::ffi::CString::new(value.as_str()).unwrap_or_default().into_raw(),\n        None => std::ptr::null_mut(),\n    }}\n}}\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {ffi_name}_result_free(result: *mut {container}) {{\n    if !result.is_null() {{ unsafe {{ drop(Box::from_raw(result)); }} }}\n}}"
    )
}

// All generated borrowed slices route through these helpers. Rust requires even an empty slice's
// pointer to be non-null and aligned, so a C NULL+zero pair is replaced with a dangling aligned
// pointer before constructing the empty slice. NULL+nonzero remains a caller contract violation.
fn generate_checked_slice_support() -> &'static str {
    r#"unsafe fn ffi_slice_from_raw_parts<'a, T>(values: *const T, count: usize) -> &'a [T] {
    assert!(!values.is_null() || count == 0, "null slice must have length zero");
    let values = if values.is_null() { std::ptr::NonNull::<T>::dangling().as_ptr() } else { values };
    unsafe { std::slice::from_raw_parts(values, count) }
}
unsafe fn ffi_slice_from_raw_parts_mut<'a, T>(values: *mut T, count: usize) -> &'a mut [T] {
    assert!(!values.is_null() || count == 0, "null mutable slice must have length zero");
    let values = if values.is_null() { std::ptr::NonNull::<T>::dangling().as_ptr() } else { values };
    unsafe { std::slice::from_raw_parts_mut(values, count) }
}
unsafe fn ffi_owned_c_string_array(values: *const *const std::ffi::c_char, count: usize) -> Vec<String> {
    unsafe { ffi_slice_from_raw_parts(values, count) }.iter().map(|value| {
        assert!(!value.is_null(), "string array contains a null pointer");
        unsafe { std::ffi::CStr::from_ptr(*value) }
            .to_str()
            .expect("string array contains invalid UTF-8")
            .to_owned()
    }).collect()
}
"#
}

// The FFI owns the bytes independently of the caller. Each SDK call constructs a short-lived
// ByteReader borrowing this allocation, then mutable calls copy only its cursor back. This avoids
// a self-referential Rust value while retaining the SDK's single ByteReader implementation.
fn generate_owned_byte_reader_support() -> &'static str {
    r#"pub struct FfiOwnedByteReader {
    bytes: Box<[u8]>,
    offset: usize,
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_owned_byte_reader(reader: *mut FfiOwnedByteReader) {
    if !reader.is_null() { unsafe { drop(Box::from_raw(reader)); } }
}
"#
}

// Item C retained signal callbacks. Every `flight_connect_*_signal` wrapper funnels into
// `ffi_connect_signal`, so one teardown mechanism serves every payload:
// - The slot closure owns an `FfiSignalCallbackRelease` guard; its `Drop` calls `release(ctx)`.
// - The guard lives exactly as long as the slot, so `release` runs exactly once, when the last
//   reference to the slot goes away: `flight_disconnect_signal_connection`, freeing a still-connected
//   handle (`flight_free_signal_connection` disconnects first), a `once` slot firing, scope
//   teardown, or the signal being cleared or disposed. A callback already in flight on another
//   thread keeps the slot alive until it returns, so `release` never overlaps or precedes a call,
//   and the callback can never run after `release`.
// - Callbacks run synchronously on the thread that emits the signal.
// Task M's lowering of one connectable payload into the C callback: the payload's Rust type, the
// callback's extra C parameters, the call arguments, and the slot closure's payload binding name.
fn get_signal_callback_lowering(payload: &str) -> (String, String, String, &'static str) {
    let class = get_signal_payload_class(payload)
        .unwrap_or_else(|| panic!("connect payload `{payload}` has no Task M class"));
    let rust_ty = qualify_signal_payload_rust_type(payload);
    let (callback_args, call_args) = match class {
        "unit" => (String::new(), String::new()),
        "scalar" => (format!(", {payload}"), ", *payload".to_string()),
        "enum-u32" => (", u32".to_string(), ", *payload as u32".to_string()),
        "borrowed-struct" => (
            format!(", *const {rust_ty}"),
            format!(", payload as *const {rust_ty}"),
        ),
        "borrowed-ref-handle" => (
            ", *const std::ffi::c_void".to_string(),
            format!(", payload as *const {rust_ty} as *const std::ffi::c_void"),
        ),
        other => panic!("unknown signal payload class `{other}`"),
    };
    let payload_name = if call_args.is_empty() {
        "_payload"
    } else {
        "payload"
    };
    (rust_ty, callback_args, call_args, payload_name)
}

// The Rust type a connectable payload names inside `flight_sdk::Signal<...>`.
fn qualify_signal_payload_rust_type(payload: &str) -> String {
    if payload == "()" || is_scalar(payload) {
        return payload.to_string();
    }
    if let Some(inner) = payload
        .strip_prefix("Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return format!("{QUALIFIER}::Ref<{}>", qualify_type(inner));
    }
    qualify_type(payload)
}

// How C reaches one inventoried signal: `function` (the SDK function itself crosses),
// `ref-connect` (a lock-scoped connect on an owner C holds as a shared `Ref` handle), `get` (a
// borrowed field getter), `get+enable` (an optional input signal on an `*Options` struct, which C
// creates in place before passing the options), or `skip:<reason>`. Producers hand out borrowed
// pointers to the owner's own field, never `Signal` clones: a clone owns a separate emit cell, so
// after the last disconnect resets one handle's cell, a reconnect through another handle is not
// reached by emits through the first.
fn get_signal_producer_decision(entry: &SignalInventoryEntry) -> String {
    if entry.item.starts_with("fn ") {
        return "function".to_string();
    }
    let policy = SIGNAL_PAYLOAD_POLICIES
        .iter()
        .find(|(payload, _)| *payload == entry.payload)
        .map(|(_, decision)| *decision)
        .unwrap_or("skip:unclassified");
    if policy != "connect" {
        return "skip:payload has no connect wrapper".to_string();
    }
    if entry.declared.starts_with("Arc<dyn Fn") {
        return "skip:host capability construction is withdrawn from the alpha ABI (Task S)"
            .to_string();
    }
    let payload = &entry.payload;
    let (owner, _) = entry.item.split_once('.').unwrap();
    let shapes = [
        format!("Signal<{payload}>"),
        format!("Ref<Signal<{payload}>>"),
        format!("Option<Signal<{payload}>>"),
        format!("Option<Ref<Signal<{payload}>>>"),
    ];
    if REF_OWNED_SIGNAL_OWNERS
        .get()
        .is_some_and(|owners| owners.contains(owner))
        && shapes.contains(&entry.declared)
    {
        return "ref-connect".to_string();
    }
    if [
        format!("Signal<{payload}>"),
        format!("Ref<Signal<{payload}>>"),
    ]
    .contains(&entry.declared)
    {
        return "get".to_string();
    }
    if [
        format!("Option<Signal<{payload}>>"),
        format!("Option<Ref<Signal<{payload}>>>"),
    ]
    .contains(&entry.declared)
    {
        return if owner.ends_with("Options") {
            "get+enable".to_string()
        } else {
            "get".to_string()
        };
    }
    panic!(
        "signal field {} declares `{}`, which has no producer rule",
        entry.item, entry.declared
    );
}

// Borrowed producers for every connectable signal field. The getter takes the owner the way the
// existing field accessors do (`*const Owner`) and returns a pointer into the owner's field;
// `Ref<Signal<T>>` fields return a pointer to the signal inside the shared cell, which lives as long
// as the owner's handle on it.
fn generate_signal_field_producers(inventory: &[SignalInventoryEntry]) -> String {
    let mut out = String::new();
    let mut names = BTreeSet::new();
    for entry in inventory {
        let decision = get_signal_producer_decision(entry);
        if decision == "ref-connect" {
            out.push_str(&generate_signal_ref_connect(entry, &mut names));
            continue;
        }
        if decision != "get" && decision != "get+enable" {
            continue;
        }
        let (owner, field) = entry.item.split_once('.').unwrap();
        let owner_ty = qualify_type(owner);
        let signal_ty = format!(
            "{QUALIFIER}::Signal<{}>",
            qualify_signal_payload_rust_type(&entry.payload)
        );
        let base = format!("{}_{field}", to_snake_case(owner));
        assert!(
            names.insert(base.clone()),
            "two signal producers share flight_get_{base}"
        );
        let borrowed = borrowed_ownership_doc(&format!(
            "the {owner} owner remains alive and its {field} field is not reassigned"
        ));
        let optional = entry.declared.starts_with("Option<");
        let shared = entry.declared.contains("Ref<Signal<");
        let borrow = if shared {
            format!("{{ let guard = signal.read().unwrap(); &*guard as *const {signal_ty} }}")
        } else {
            format!("signal as *const {signal_ty}")
        };
        let read = if optional {
            format!(
                "match &unsafe {{ &*owner }}.{field} {{ Some(signal) => {borrow}, None => std::ptr::null() }}"
            )
        } else {
            format!("{{ let signal = &unsafe {{ &*owner }}.{field}; {borrow} }}")
        };
        writeln!(
            out,
            "#[doc = \"flight-ffi contract|Returns a borrowed pointer to the {owner}.{field} signal for the flight_connect_*_signal wrappers; it is valid while the owner is alive and the field is not reassigned, and the caller never frees it. NULL owner{absent} returns NULL.\"]\n\
             {borrowed}#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_get_{base}(owner: *const {owner_ty}) -> *const {signal_ty} {{\n    \
                 if owner.is_null() {{ return std::ptr::null(); }}\n    \
                 return {read};\n\
             }}",
            absent = if optional { ", or an absent signal," } else { "" },
            borrowed = borrowed,
        )
        .unwrap();
        if decision != "get+enable" {
            continue;
        }
        let create = if shared {
            format!(
                "|| {QUALIFIER}::Ref::new(std::sync::RwLock::new({QUALIFIER}::create_signal()))"
            )
        } else {
            format!("{QUALIFIER}::create_signal")
        };
        writeln!(
            out,
            "#[doc = \"flight-ffi contract|Creates the optional {owner}.{field} signal if it is absent and returns a borrowed pointer to it, valid while the owner is alive and the field is not reassigned; the caller never frees it. Connect before passing the options to the call that emits through them. NULL owner returns NULL.\"]\n\
             {borrowed}#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_enable_{base}(owner: *mut {owner_ty}) -> *const {signal_ty} {{\n    \
                 if owner.is_null() {{ return std::ptr::null(); }}\n    \
                 let signal = unsafe {{ &mut *owner }}.{field}.get_or_insert_with({create});\n    \
                 return {borrow};\n\
             }}"
        )
        .unwrap();
    }
    out
}

// A lock-scoped connect for one signal field of an owner C holds as a shared `Ref` handle: the
// handle is read-locked only while the connection is made, and the connection reaches the signal
// weakly, so dropping the last owner handle drops the signal and releases the context once.
fn generate_signal_ref_connect(
    entry: &SignalInventoryEntry,
    names: &mut BTreeSet<String>,
) -> String {
    let (owner, field) = entry.item.split_once('.').unwrap();
    let owner_ty = qualify_type(owner);
    let (rust_ty, callback_args, call_args, payload_name) =
        get_signal_callback_lowering(&entry.payload);
    let base = format!("{}_{field}", to_snake_case(owner));
    assert!(
        names.insert(base.clone()),
        "two signal producers share flight_connect_{base}"
    );
    let optional = entry.declared.starts_with("Option<");
    let shared = entry.declared.contains("Ref<Signal<");
    let signal_ty = format!("{QUALIFIER}::Signal<{rust_ty}>");
    let reach = signal_ref_connect::get_ref_connect_reach(field, optional, shared, &signal_ty);
    let release = if reach.release.is_empty() {
        String::new()
    } else {
        format!("{}\n    ", reach.release)
    };
    let mut out = String::new();
    writeln!(
        out,
        "#[doc = \"flight-ffi contract|Connects callback_fn to the {owner}.{field} signal of a shared {owner} handle, which is read-locked only while the connection is made. NULL owner{absent} returns NULL without calling release_fn. Callback, release and teardown follow flight_connect_{stem}_signal; dropping the last {owner} handle drops the signal and releases the context once.\"]\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_signal_connection|flight_sdk::SignalConnection\"]\n\
         #[doc = \"{NULLABLE_PARAM_DOC_PREFIX}scope\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_connect_{base}(owner: *const std::ffi::c_void, callback_fn: Option<extern \"C\" fn(*mut std::ffi::c_void{callback_args})>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern \"C\" fn(*mut std::ffi::c_void)>, priority: i32, once: bool, scope: *const {QUALIFIER}::SignalScope) -> *mut {QUALIFIER}::SignalConnection {{\n    \
             if owner.is_null() {{ return std::ptr::null_mut(); }}\n    \
             let Some(callback) = callback_fn else {{ return std::ptr::null_mut(); }};\n    \
             let owner = unsafe {{ &*(owner as *const {QUALIFIER}::Ref<{owner_ty}>) }};\n    \
             let guard = owner.read().unwrap();\n    \
             {bind}\n    \
             let connection = ffi_connect_signal(signal, callback_ctx, release_fn, priority, once, scope, move |ctx, {payload_name}: &{rust_ty}| callback(ctx{call_args}));\n    \
             {release}drop(guard);\n    \
             return connection;\n\
         }}",
        absent = if optional { ", an absent signal," } else { "" },
        bind = reach.bind,
        stem = get_signal_payload_stem(&entry.payload),
    )
    .unwrap();
    out
}

// One `flight_connect_<payload>_signal` per `connect` policy. The callback receives the context
// first, then the payload lowered by its Task M class; the returned connection is owned by C and
// freed (which disconnects) with `flight_free_signal_connection`.
fn generate_signal_connect_wrappers() -> String {
    let mut out = String::new();
    for (payload, decision) in SIGNAL_PAYLOAD_POLICIES {
        if *decision != "connect" {
            continue;
        }
        let (rust_ty, callback_args, call_args, payload_name) =
            get_signal_callback_lowering(payload);
        let stem = get_signal_payload_stem(payload);
        writeln!(
            out,
            "#[doc = \"flight-ffi contract|{SIGNAL_CONNECT_CONTRACT}\"]\n\
             #[doc = \"flight-ffi ownership|owned-return|flight_free_signal_connection|flight_sdk::SignalConnection\"]\n\
             #[doc = \"{NULLABLE_PARAM_DOC_PREFIX}scope\"]\n\
             #[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn flight_connect_{stem}_signal(signal: *const {QUALIFIER}::Signal<{rust_ty}>, callback_fn: Option<extern \"C\" fn(*mut std::ffi::c_void{callback_args})>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern \"C\" fn(*mut std::ffi::c_void)>, priority: i32, once: bool, scope: *const {QUALIFIER}::SignalScope) -> *mut {QUALIFIER}::SignalConnection {{\n    \
                 let Some(callback) = callback_fn else {{ return std::ptr::null_mut(); }};\n    \
                 return ffi_connect_signal(signal, callback_ctx, release_fn, priority, once, scope, move |ctx, {payload_name}: &{rust_ty}| callback(ctx{call_args}));\n\
             }}"
        )
        .unwrap();
    }
    out
}

// `connect_signal_at_frame_rate` shares the signal connection teardown contract (one owned
// `SignalConnection`, context released exactly once) instead of the generic disposer lowering, so
// its wrapper is written here and counted as that source's generated wrapper.
// `connect_interaction_signal` decides acceptance before anything is retained: the name is decoded
// against the pointer signals alone (`slot` takes PointerEventData), so a focus or key name, or a
// value that is no InteractionSignalName at all, returns NULL before the callback is wrapped, and
// its context is never released because nothing took ownership of it. The accepted set is pinned
// against the SDK's own rule by interaction_signal_runtime_test.
fn generate_interaction_signal_connect_wrapper() -> String {
    let names = INTERACTION_POINTER_SIGNAL_NAMES
        .iter()
        .map(|name| format!("{QUALIFIER}::InteractionSignalName::{name}"))
        .collect::<Vec<_>>()
        .join(", ");
    return format!(
        r#"#[doc = "flight-ffi contract|{INTERACTION_SIGNAL_CONNECT_CONTRACT}"]
#[doc = "flight-ffi nullable|options"]
#[doc = "flight-ffi ownership|owned-return|flight_free_slot_id|flight_sdk::SlotId"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_connect_interaction_signal(manager: *const std::ffi::c_void, target: *const FlightNode, name: u32, slot_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const {QUALIFIER}::PointerEventData)>, slot_ctx: *mut std::ffi::c_void, slot_release: Option<extern "C" fn(*mut std::ffi::c_void)>, options: *const {QUALIFIER}::SignalConnectOptions) -> *mut {QUALIFIER}::SlotId {{
    let Some(name) = [{names}].into_iter().find(|pointer| *pointer as u32 == name) else {{
        return std::ptr::null_mut();
    }};
    if manager.is_null() || target.is_null() {{
        return std::ptr::null_mut();
    }}
    let Some(callback) = slot_fn else {{
        return std::ptr::null_mut();
    }};
    let Some(target) = (unsafe {{ ffi_node_handle(target) }}) else {{
        return std::ptr::null_mut();
    }};
    let target = target.node.clone();
    let guard = FfiSignalCallbackRelease {{ ctx: slot_ctx as usize, release: slot_release }};
    let slot: {QUALIFIER}::AnyInteractionSignalSlot = std::sync::Arc::new(move |event: &{QUALIFIER}::PointerEventData| callback(guard.ctx(), event));
    let manager = unsafe {{ &*(manager as *const {QUALIFIER}::Ref<{QUALIFIER}::InteractionManager>) }};
    let options = if options.is_null() {{ None }} else {{ Some(unsafe {{ &*options }}) }};
    return match {QUALIFIER}::connect_interaction_signal(manager, &target, name, slot, options) {{
        Some(id) => Box::into_raw(Box::new(id)),
        None => std::ptr::null_mut(),
    }};
}}"#
    );
}

// The InteractionSignalName variants whose payload is PointerEventData, in declaration order.
const INTERACTION_POINTER_SIGNAL_NAMES: &[&str] = &[
    "OnClick",
    "OnContextMenu",
    "OnDoubleClick",
    "OnPointerCancel",
    "OnPointerDoubleClick",
    "OnPointerDown",
    "OnPointerMove",
    "OnPointerOut",
    "OnPointerOver",
    "OnPointerRollOut",
    "OnPointerRollOver",
    "OnPointerUp",
    "OnReleaseOutside",
    "OnWheel",
];

// The header contract `flight_connect_interaction_signal` carries.
const INTERACTION_SIGNAL_CONNECT_CONTRACT: &str = "Connects slot_fn(slot_ctx, event) to the name pointer signal of target and counts it as a subscriber of manager, returning the registration flight_disconnect_interaction_signal takes. name must be a pointer InteractionSignalName: a focus or key name, or a value that is no InteractionSignalName, returns NULL, as does a NULL manager, target or slot_fn; nothing is then connected, counted or retained, and slot_release is never called. Once connected, slot_release(slot_ctx) runs exactly once, with no manager or signal lock held, when the registration is disconnected, a once connection has been called, or the target's signal is dropped. NULL options connects at default priority, repeating.";

fn generate_signal_at_frame_rate_wrapper() -> String {
    return format!(
        r#"#[doc = "flight-ffi contract|{SIGNAL_AT_FRAME_RATE_CONTRACT}"]
#[doc = "flight-ffi ownership|owned-return|flight_free_signal_connection|flight_sdk::SignalConnection"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_connect_signal_at_frame_rate(source: *const flight_sdk::Signal<flight_sdk::FrameTick>, fps: f64, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, f64)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut flight_sdk::SignalConnection {{
    if source.is_null() {{
        return std::ptr::null_mut();
    }}
    let Some(callback) = callback_fn else {{
        return std::ptr::null_mut();
    }};
    let guard = FfiSignalCallbackRelease {{ ctx: callback_ctx as usize, release: release_fn }};
    let slot: std::sync::Arc<dyn Fn(f64) + Send + Sync> = std::sync::Arc::new(move |total: f64| callback(guard.ctx(), total));
    let connection = flight_sdk::signals::contract::connect_signal_at_frame_rate_tracked(unsafe {{ &*source }}, fps, slot, None);
    return Box::into_raw(Box::new(connection));
}}"#
    );
}

// The header contract `flight_connect_signal_at_frame_rate` carries.
const SIGNAL_AT_FRAME_RATE_CONTRACT: &str = "Connects callback_fn(callback_ctx, accumulated_ms) to a FrameTick signal at a reduced frame rate and returns an owned connection; NULL source or callback_fn returns NULL without calling release_fn. Teardown matches flight_connect_*_signal: release_fn(callback_ctx) runs exactly once, with no signal lock held, when flight_free_signal_connection or flight_disconnect_signal_connection disconnects it, the source is cleared, or the last handle to the source is dropped; the callback never runs after it. Callbacks run on the emitting thread, and the connection reports disconnected as soon as it is torn down, even while a callback already running on another thread finishes.";

fn generate_signal_connection_support() -> &'static str {
    r#"struct FfiSignalCallbackRelease {
    ctx: usize,
    release: Option<extern "C" fn(*mut std::ffi::c_void)>,
}

// Slots read the context through this method so the closure captures the whole guard: a field
// read (`guard.ctx`) captures only the `usize` under edition 2021+ disjoint capture, which drops
// the guard, and releases the context, as soon as the connect call returns.
impl FfiSignalCallbackRelease {
    fn ctx(&self) -> *mut std::ffi::c_void {
        return self.ctx as *mut std::ffi::c_void;
    }
}
impl Drop for FfiSignalCallbackRelease {
    fn drop(&mut self) {
        if let Some(release) = self.release {
            release(self.ctx as *mut std::ffi::c_void);
        }
    }
}
// Builds every generated signal callback from the same context ownership guard. Tracked,
// debounced and throttled connections therefore share one release policy and cannot duplicate
// callback ownership across their payload families.
fn ffi_signal_slot<T: 'static>(
    ctx: *mut std::ffi::c_void,
    release: Option<extern "C" fn(*mut std::ffi::c_void)>,
    invoke: impl Fn(*mut std::ffi::c_void, &T) + Send + Sync + 'static,
) -> flight_sdk::SignalSlot<T> {
    let guard = FfiSignalCallbackRelease { ctx: ctx as usize, release };
    return std::sync::Arc::new(move |payload: &T| {
        invoke(guard.ctx(), payload);
    });
}
// Connects `invoke` (the payload lowering of one wrapper) to `signal` and returns the owned
// connection. NULL signal or callback returns NULL without connecting and without calling
// `release`: the caller still owns the context.
fn ffi_connect_signal<T: 'static>(
    signal: *const flight_sdk::Signal<T>,
    ctx: *mut std::ffi::c_void,
    release: Option<extern "C" fn(*mut std::ffi::c_void)>,
    priority: i32,
    once: bool,
    scope: *const flight_sdk::SignalScope,
    invoke: impl Fn(*mut std::ffi::c_void, &T) + Send + Sync + 'static,
) -> *mut flight_sdk::SignalConnection {
    if signal.is_null() {
        return std::ptr::null_mut();
    }
    let slot = ffi_signal_slot(ctx, release, invoke);
    let options = flight_sdk::SignalTrackedConnectOptions {
        priority: Some(priority),
        once: Some(once),
        scope: if scope.is_null() { None } else { Some(unsafe { (*scope).clone() }) },
    };
    let connection = flight_sdk::connect_signal_tracked(unsafe { &*signal }, slot, Some(&options));
    return Box::into_raw(Box::new(connection));
}
#[doc = "flight-ffi contract|Disconnects the connection if it is still connected, which releases the callback context exactly once, then frees the handle. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_signal_connection(connection: *mut flight_sdk::SignalConnection) {
    if connection.is_null() {
        return;
    }
    let connection = unsafe { Box::from_raw(connection) };
    flight_sdk::disconnect_signal_connection(&connection);
}
"#
}

// TextMeasureFunction is an SDK-retained callback value rather than a borrowed callback parameter.
// Its C constructor shares signal slots' release guard, so cloning the Arc never duplicates context
// ownership and the release hook runs only after the final SDK-held clone disappears. Each call
// lends C a length-delimited UTF-8 slice and a canonical TextFormat token for a private snapshot;
// the token is revoked before the Rust call returns, including during unwinding.
fn generate_text_measure_function_support() -> &'static str {
    r#"struct FfiTextMeasureFormatHandle(*const std::ffi::c_void);
impl FfiTextMeasureFormatHandle {
    fn get(&self) -> *const std::ffi::c_void {
        self.0
    }
}
impl Drop for FfiTextMeasureFormatHandle {
    fn drop(&mut self) {
        ffi_release_text_format(self.0);
    }
}
#[doc = "flight-ffi contract|Creates a retained text measurement callback. callback_fn receives callback_ctx, a UTF-8 byte slice valid only for that call (not NUL-terminated), and a read-only canonical TextFormat snapshot handle valid only for that call; it may use ordinary TextFormat getters but must not retain or free the snapshot, and any mutation affects only the discarded snapshot. If the snapshot-token sequence is exhausted, callback_fn is not called and the measurement returns NaN. Calls run on the invoking thread and may overlap, so callback_fn and callback_ctx must be thread-safe. NULL callback_fn returns NULL without calling release_fn. Otherwise release_fn(callback_ctx) runs exactly once, on whichever thread drops the SDK's last clone, after no callback can run again; freeing the returned handle only releases that handle's clone."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_measure_function|flight_sdk::TextMeasureFunction"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_text_measure_function(
    callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, usize, *const std::ffi::c_void) -> f32>,
    callback_ctx: *mut std::ffi::c_void,
    release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>,
) -> *mut flight_sdk::TextMeasureFunction {
    let Some(callback_fn) = callback_fn else {
        return std::ptr::null_mut();
    };
    let guard = FfiSignalCallbackRelease { ctx: callback_ctx as usize, release: release_fn };
    let measure: flight_sdk::TextMeasureFunction = std::sync::Arc::new(move |text, format| {
        let shared = std::sync::Arc::new(std::sync::RwLock::new(format.clone()));
        let format = FfiTextMeasureFormatHandle(ffi_issue_text_format(shared));
        if format.get().is_null() {
            return f32::NAN;
        }
        return callback_fn(
            guard.ctx(),
            text.as_ptr().cast::<std::ffi::c_char>(),
            text.len(),
            format.get(),
        );
    });
    Box::into_raw(Box::new(measure))
}
"#
}

// A disposer the SDK returned. `flight_call_disposer` runs it and returns false for NULL or when it
// panicked (the panic stays inside Rust); the SDK's disposers may be called again. Freeing releases
// the handle without running it, so work it would stop keeps running; free each handle once.
fn generate_disposer_support() -> &'static str {
    r#"pub struct FfiDisposer {
    dispose: std::sync::Arc<dyn Fn() + Send + Sync>,
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_call_disposer(disposer: *const FfiDisposer) -> bool {
    if disposer.is_null() { return false; }
    let dispose = unsafe { &(*disposer).dispose };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dispose())).is_ok()
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_disposer(disposer: *mut FfiDisposer) {
    if !disposer.is_null() { unsafe { drop(Box::from_raw(disposer)); } }
}
"#
}

// Typed reads of the boxed `StorageSetItemsResult` that `flight_set_storage_items` returns and
// `flight_free_storage_set_items_result` releases. `ok` is the outcome discriminant, `completed`
// counts the items written before any failure, `failed_key` is an owned copy of the failing key
// (freed with `flight_free_string`; NULL on success), and `reason` is the
// `StorageSetItemFailureReason` discriminant (-1 on success). NULL reads as false, 0, NULL and -1.
fn generate_storage_set_items_result_support() -> &'static str {
    r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_storage_set_items_result_completed(result: *const flight_sdk::StorageSetItemsResult) -> usize {
    if result.is_null() { return 0; }
    match unsafe { &*result } {
        flight_sdk::StorageBatchMutationOutcome::Ok(ok) => ok.completed,
        flight_sdk::StorageBatchMutationOutcome::Err(err) => err.completed,
    }
}
#[unsafe(no_mangle)]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
pub unsafe extern "C" fn flight_get_storage_set_items_result_failed_key(result: *const flight_sdk::StorageSetItemsResult) -> *mut std::ffi::c_char {
    if result.is_null() { return std::ptr::null_mut(); }
    match unsafe { &*result } {
        flight_sdk::StorageBatchMutationOutcome::Err(err) => match &err.failed_key {
            Some(key) => std::ffi::CString::new(key.as_str()).unwrap_or_default().into_raw(),
            None => std::ptr::null_mut(),
        },
        flight_sdk::StorageBatchMutationOutcome::Ok(_) => std::ptr::null_mut(),
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_storage_set_items_result_reason(result: *const flight_sdk::StorageSetItemsResult) -> i32 {
    if result.is_null() { return -1; }
    match unsafe { &*result } {
        flight_sdk::StorageBatchMutationOutcome::Err(err) => err.reason as i32,
        flight_sdk::StorageBatchMutationOutcome::Ok(_) => -1,
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_storage_set_items_result_ok(result: *const flight_sdk::StorageSetItemsResult) -> bool {
    if result.is_null() { return false; }
    matches!(unsafe { &*result }, flight_sdk::StorageBatchMutationOutcome::Ok(_))
}
"#
}

fn generate_node_handle_support() -> &'static str {
    r#"pub struct FfiNodeHandle {
    node: flight_sdk::NodeRef,
    node2d: Option<flight_sdk::Node2DRef>,
    node3d: Option<flight_sdk::Node3DRef>,
    concrete: Option<Box<dyn std::any::Any + Send + Sync>>,
}
pub type FlightNode = FfiNodeHandle;

pub struct FlightNodeArray {
    values: Vec<flight_sdk::NodeRef>,
}

fn ffi_node_from_node_ref(node: flight_sdk::NodeRef) -> FlightNode {
    let node2d = flight_sdk::as_node2d_ref(&node);
    let node3d = flight_sdk::as_node3d_ref(&node);
    FlightNode { node, node2d, node3d, concrete: None }
}
fn ffi_node_from_node2d_ref(node2d: flight_sdk::Node2DRef) -> FlightNode {
    let node: flight_sdk::NodeRef = node2d.clone();
    FlightNode { node, node2d: Some(node2d), node3d: None, concrete: None }
}
#[allow(dead_code)]
fn ffi_node_from_node3d_ref(node3d: flight_sdk::Node3DRef) -> FlightNode {
    let node: flight_sdk::NodeRef = node3d.clone();
    FlightNode { node, node2d: None, node3d: Some(node3d), concrete: None }
}
#[allow(dead_code)]
fn ffi_node_from_concrete<T: flight_sdk::Node + 'static>(value: flight_sdk::Ref<T>) -> FlightNode {
    let node: flight_sdk::NodeRef = value.clone();
    FlightNode { node, node2d: None, node3d: None, concrete: Some(Box::new(value)) }
}
fn ffi_node_from_concrete_2d<T: flight_sdk::Node2D + 'static>(value: flight_sdk::Ref<T>) -> FlightNode {
    let node: flight_sdk::NodeRef = value.clone();
    let node2d: flight_sdk::Node2DRef = value.clone();
    FlightNode { node, node2d: Some(node2d), node3d: None, concrete: Some(Box::new(value)) }
}
fn ffi_node_from_concrete_3d<T: flight_sdk::Node3D + 'static>(value: flight_sdk::Ref<T>) -> FlightNode {
    let node: flight_sdk::NodeRef = value.clone();
    let node3d: flight_sdk::Node3DRef = value.clone();
    FlightNode { node, node2d: None, node3d: Some(node3d), concrete: Some(Box::new(value)) }
}
fn ffi_node_ref_from_node(value: flight_sdk::NodeRef) -> flight_sdk::NodeRef { value }
#[allow(dead_code)]
fn ffi_node_ref_from_node2d(value: flight_sdk::Node2DRef) -> flight_sdk::NodeRef { value }
#[allow(dead_code)]
fn ffi_node_ref_from_node3d(value: flight_sdk::Node3DRef) -> flight_sdk::NodeRef { value }
unsafe fn ffi_node_handle<'a>(node: *const FlightNode) -> Option<&'a FlightNode> {
    if node.is_null() { return None; }
    Some(unsafe { &*node })
}
fn ffi_node_concrete<T: flight_sdk::Node + 'static>(node: &FlightNode) -> Option<flight_sdk::Ref<T>> {
    node.concrete
        .as_ref()
        .and_then(|value| value.downcast_ref::<flight_sdk::Ref<T>>())
        .cloned()
        .or_else(|| flight_sdk::downcast_node_ref::<T>(&node.node))
}
#[doc = "flight-ffi contract|FlightNode is an owned handle containing one shared reference, not the node allocation itself. The node remains alive while its graph or any handle retains it. flight_node_equals compares the underlying allocation, not handle addresses; NULL compares false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_node_equals(a: *const FlightNode, b: *const FlightNode) -> bool {
    let (Some(a), Some(b)) = (unsafe { ffi_node_handle(a) }, unsafe { ffi_node_handle(b) }) else { return false; };
    std::sync::Arc::ptr_eq(&a.node, &b.node)
}
#[doc = "flight-ffi contract|FlightNodeArray is the owned node-slice carrier. It stores shared node references; array get returns a new owned FlightNode handle, and clearing or freeing the array releases only its stored references."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_array|FlightNodeArray"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_node_array_create() -> *mut FlightNodeArray {
    Box::into_raw(Box::new(FlightNodeArray { values: Vec::new() }))
}
#[doc = "flight-ffi contract|Returns 0 for NULL; otherwise returns the exact number of stored node references."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_node_array_len(nodes: *const FlightNodeArray) -> usize {
    if nodes.is_null() { return 0; }
    unsafe { &*nodes }.values.len()
}
#[doc = "flight-ffi ownership|owned-return|flight_free_node|FlightNode"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_node_array_get(nodes: *const FlightNodeArray, index: usize) -> *mut FlightNode {
    if nodes.is_null() { return std::ptr::null_mut(); }
    let Some(node) = unsafe { &*nodes }.values.get(index) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(ffi_node_from_node_ref(node.clone())))
}
#[doc = "flight-ffi contract|Appends exactly one shared node reference. NULL array or node handles return false and do not change the array."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_node_array_push(nodes: *mut FlightNodeArray, node: *const FlightNode) -> bool {
    if nodes.is_null() { return false; }
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return false; };
    unsafe { &mut *nodes }.values.push(node.node.clone());
    true
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_node_array_clear(nodes: *mut FlightNodeArray) {
    if !nodes.is_null() { unsafe { &mut *nodes }.values.clear(); }
}
"#
}

// A requirement collector is either caller-owned (`create`/`destroy`) or a callback-scoped view
// installed by `collect_scene2d_requirements`. The registry makes both forms type/provenance
// checked; the scoped form unregisters on unwind and never owns the SDK Vec it views.
fn generate_requirement_list_support() -> &'static str {
    r#"pub struct FfiRequirementList {
    values: *mut Vec<flight_sdk::Requirement>,
    owned: bool,
}
static FFI_REQUIREMENT_LISTS: std::sync::Mutex<std::collections::BTreeSet<usize>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
fn get_ffi_requirement_lists() -> std::sync::MutexGuard<'static, std::collections::BTreeSet<usize>> {
    FFI_REQUIREMENT_LISTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
fn is_ffi_requirement_list(list: *const FfiRequirementList) -> bool {
    !list.is_null() && get_ffi_requirement_lists().contains(&(list as usize))
}
unsafe fn ffi_requirement_list_values<'a>(list: *mut FfiRequirementList) -> Option<&'a mut Vec<flight_sdk::Requirement>> {
    if !is_ffi_requirement_list(list) { return None; }
    let values = unsafe { (*list).values };
    if values.is_null() { return None; }
    Some(unsafe { &mut *values })
}
struct FfiRequirementListRegistration(usize);
impl Drop for FfiRequirementListRegistration {
    fn drop(&mut self) { get_ffi_requirement_lists().remove(&self.0); }
}
fn ffi_with_requirement_list<R>(values: &mut Vec<flight_sdk::Requirement>, run: impl FnOnce(*mut FfiRequirementList) -> R) -> R {
    let mut list = FfiRequirementList { values, owned: false };
    let list_ptr = &mut list as *mut FfiRequirementList;
    get_ffi_requirement_lists().insert(list_ptr as usize);
    let _registration = FfiRequirementListRegistration(list_ptr as usize);
    run(list_ptr)
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clear_requirement_list(list: *mut FfiRequirementList) {
    if let Some(values) = unsafe { ffi_requirement_list_values(list) } { values.clear(); }
}
#[doc = "flight-ffi ownership|owned-return|flight_destroy_requirement_list|FfiRequirementList"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_requirement_list() -> *mut FfiRequirementList {
    let values = Box::into_raw(Box::new(Vec::new()));
    let list = Box::into_raw(Box::new(FfiRequirementList { values, owned: true }));
    get_ffi_requirement_lists().insert(list as usize);
    list
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_requirement_list(list: *mut FfiRequirementList) {
    if !is_ffi_requirement_list(list) || !unsafe { (*list).owned } { return; }
    get_ffi_requirement_lists().remove(&(list as usize));
    let list = unsafe { Box::from_raw(list) };
    if list.owned && !list.values.is_null() { unsafe { drop(Box::from_raw(list.values)); } }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_requirement_list_facet(list: *const FfiRequirementList, index: usize) -> i32 {
    if !is_ffi_requirement_list(list) { return -1; }
    let values = unsafe { &*(*list).values };
    values.get(index).map_or(-1, |requirement| requirement.facet as i32)
}
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_requirement_list_key(list: *const FfiRequirementList, index: usize) -> *mut std::ffi::c_char {
    if !is_ffi_requirement_list(list) { return std::ptr::null_mut(); }
    let values = unsafe { &*(*list).values };
    match values.get(index) {
        Some(requirement) => std::ffi::CString::new(requirement.key.as_str()).unwrap_or_default().into_raw(),
        None => std::ptr::null_mut(),
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_requirement_list_length(list: *const FfiRequirementList) -> usize {
    if !is_ffi_requirement_list(list) { return 0; }
    unsafe { &*(*list).values }.len()
}
"#
}

// Immediate collector callbacks need one detail-free append primitive. Structured detail maps stay
// on the ownership-policy side until C has a typed ImportDiagnosticDetailValue map producer.
fn generate_import_diagnostic_append_support() -> &'static str {
    r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_import_diagnostic(
    list: *mut FfiImportDiagnosticList,
    severity: u32,
    kind: *const std::ffi::c_char,
    origin: *const std::ffi::c_char,
) -> bool {
    let Some(values) = (unsafe { ffi_import_diagnostic_list_values(list) }) else { return false; };
    if kind.is_null() || origin.is_null() { return false; }
    let severity = match severity {
        0 => flight_sdk::ImportDiagnosticSeverity::Drop,
        1 => flight_sdk::ImportDiagnosticSeverity::Recover,
        2 => flight_sdk::ImportDiagnosticSeverity::Reject,
        3 => flight_sdk::ImportDiagnosticSeverity::Skip,
        _ => return false,
    };
    let kind = unsafe { std::ffi::CStr::from_ptr(kind) }.to_str().unwrap_or("").to_owned();
    let origin = unsafe { std::ffi::CStr::from_ptr(origin) }.to_str().unwrap_or("").to_owned();
    values.push(flight_sdk::ImportDiagnostic { detail: None, kind, origin, severity });
    true
}
"#
}

// Caller-owned collectors behind exact mutable generic parameters, as (parameter type, handle
// struct, slug, value type). Each keeps the import diagnostic list's live-registry contract: the
// registry filters provenance and type for live handles and is not lifetime synchronization. NULL
// or a live handle of another type makes the wrapper return its empty value without calling the
// SDK; clear and destroy ignore it, and getters read 0, -1 or NULL. A handle is valid from
// `flight_create_<slug>` until its single `flight_destroy_<slug>` call; callers synchronize access
// and never use it after destroy. Ref values are read as owned clones released by the Ref's own
// free, so nothing a getter returns borrows from the collector.
const REGISTERED_HANDLES: &[(&str, &str, &str, &str)] = &[
    (
        "&mut HashMap<String, Ref<TextureAtlasRegion>>",
        "FfiTextureAtlasRegionMap",
        "texture_atlas_region_map",
        "std::collections::HashMap<String, flight_sdk::Ref<flight_sdk::TextureAtlasRegion>>",
    ),
    (
        "&mut HashMap<String, usize>",
        "FfiStringCountMap",
        "string_count_map",
        "std::collections::HashMap<String, usize>",
    ),
    (
        "&mut HashMap<u64, usize>",
        "FfiU64CountMap",
        "u64_count_map",
        "std::collections::HashMap<u64, usize>",
    ),
    (
        "&mut Vec<Option<Ref<TextureAtlas>>>",
        "FfiOptionalTextureAtlasList",
        "optional_texture_atlas_list",
        "Vec<Option<flight_sdk::Ref<flight_sdk::TextureAtlas>>>",
    ),
];

// The Ref types registered-handle getters box, so each gets its `flight_free_<type>_ref`.
const REGISTERED_HANDLE_REFS: &[&str] = &[
    "flight_sdk::Ref<flight_sdk::TextureAtlas>",
    "flight_sdk::Ref<flight_sdk::TextureAtlasRegion>",
];

fn generate_registered_handle_support() -> String {
    let mut output = String::new();
    for (_, handle, slug, value_ty) in REGISTERED_HANDLES {
        let registry = format!("FFI_{}_REGISTRY", slug.to_uppercase());
        write!(
            output,
            "pub struct {handle} {{\n    values: {value_ty},\n}}\n\
             static {registry}: std::sync::Mutex<std::collections::BTreeSet<usize>> = std::sync::Mutex::new(std::collections::BTreeSet::new());\n\
             fn get_ffi_{slug}_registry() -> std::sync::MutexGuard<'static, std::collections::BTreeSet<usize>> {{\n    {registry}.lock().unwrap_or_else(std::sync::PoisonError::into_inner)\n}}\n\
             fn is_ffi_{slug}(handle: *const {handle}) -> bool {{\n    !handle.is_null() && get_ffi_{slug}_registry().contains(&(handle as usize))\n}}\n\
             unsafe fn ffi_{slug}_values<'a>(handle: *mut {handle}) -> Option<&'a mut {value_ty}> {{\n    if !is_ffi_{slug}(handle) {{ return None; }}\n    Some(unsafe {{ &mut (*handle).values }})\n}}\n\
             unsafe fn get_ffi_{slug}<'a>(handle: *const {handle}) -> Option<&'a {value_ty}> {{\n    if !is_ffi_{slug}(handle) {{ return None; }}\n    Some(unsafe {{ &(*handle).values }})\n}}\n\
             #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_clear_{slug}(handle: *mut {handle}) {{\n    if let Some(values) = unsafe {{ ffi_{slug}_values(handle) }} {{ values.clear(); }}\n}}\n\
             #[doc = \"flight-ffi ownership|owned-return|flight_destroy_{slug}|{handle}\"]\n#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_create_{slug}() -> *mut {handle} {{\n    let handle = Box::into_raw(Box::new({handle} {{ values: Default::default() }}));\n    get_ffi_{slug}_registry().insert(handle as usize);\n    handle\n}}\n\
             #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_destroy_{slug}(handle: *mut {handle}) {{\n    if handle.is_null() || !get_ffi_{slug}_registry().remove(&(handle as usize)) {{ return; }}\n    unsafe {{ drop(Box::from_raw(handle)); }}\n}}\n\
             #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_get_{slug}_length(handle: *const {handle}) -> usize {{\n    unsafe {{ get_ffi_{slug}(handle) }}.map_or(0, |values| values.len())\n}}\n"
        )
        .unwrap();
    }
    // Map keys are indexed in byte order and returned as owned strings.
    output.push_str(
        r#"fn get_ffi_sorted_key<V>(values: &std::collections::HashMap<String, V>, index: usize) -> *mut std::ffi::c_char {
    let mut keys: Vec<&String> = values.keys().collect();
    keys.sort();
    match keys.get(index) {
        Some(key) => std::ffi::CString::new(key.as_str()).unwrap_or_default().into_raw(),
        None => std::ptr::null_mut(),
    }
}
unsafe fn get_ffi_key<'a>(key: *const std::ffi::c_char) -> Option<&'a str> {
    if key.is_null() { return None; }
    Some(unsafe { std::ffi::CStr::from_ptr(key) }.to_str().unwrap_or(""))
}
#[unsafe(no_mangle)]
#[doc = "flight-ffi ownership|owned-return|flight_free_texture_atlas_ref|flight_sdk::Ref<flight_sdk::TextureAtlas>"]
pub unsafe extern "C" fn flight_get_optional_texture_atlas_list_item(list: *const FfiOptionalTextureAtlasList, index: usize) -> *mut std::ffi::c_void {
    match unsafe { get_ffi_optional_texture_atlas_list(list) }.and_then(|values| values.get(index)) {
        Some(Some(atlas)) => Box::into_raw(Box::new(atlas.clone())) as *mut std::ffi::c_void,
        _ => std::ptr::null_mut(),
    }
}
#[unsafe(no_mangle)]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
pub unsafe extern "C" fn flight_get_string_count_map_key(map: *const FfiStringCountMap, index: usize) -> *mut std::ffi::c_char {
    match unsafe { get_ffi_string_count_map(map) } {
        Some(values) => get_ffi_sorted_key(values, index),
        None => std::ptr::null_mut(),
    }
}
// The count for `key`, or -1 when the map has no such key.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_string_count_map_value(map: *const FfiStringCountMap, key: *const std::ffi::c_char) -> i64 {
    let (Some(values), Some(key)) = (unsafe { get_ffi_string_count_map(map) }, unsafe { get_ffi_key(key) }) else { return -1; };
    values.get(key).map_or(-1, |count| *count as i64)
}
// The key at `index` in ascending order, written to `out_key`; false when out of range.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_u64_count_map_key(map: *const FfiU64CountMap, index: usize, out_key: *mut u64) -> bool {
    let Some(values) = (unsafe { get_ffi_u64_count_map(map) }) else { return false; };
    let mut keys: Vec<u64> = values.keys().copied().collect();
    keys.sort_unstable();
    let Some(key) = keys.get(index) else { return false; };
    if !out_key.is_null() { unsafe { *out_key = *key; } }
    true
}
// The count for `key`, or -1 when the map has no such key.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_u64_count_map_value(map: *const FfiU64CountMap, key: u64) -> i64 {
    unsafe { get_ffi_u64_count_map(map) }.and_then(|values| values.get(&key)).map_or(-1, |count| *count as i64)
}
#[unsafe(no_mangle)]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
pub unsafe extern "C" fn flight_get_texture_atlas_region_map_key(map: *const FfiTextureAtlasRegionMap, index: usize) -> *mut std::ffi::c_char {
    match unsafe { get_ffi_texture_atlas_region_map(map) } {
        Some(values) => get_ffi_sorted_key(values, index),
        None => std::ptr::null_mut(),
    }
}
// An owned clone of the region Ref for `key`, or NULL when the map has no such key.
#[unsafe(no_mangle)]
#[doc = "flight-ffi ownership|owned-return|flight_free_texture_atlas_region_ref|flight_sdk::Ref<flight_sdk::TextureAtlasRegion>"]
pub unsafe extern "C" fn flight_get_texture_atlas_region_map_value(map: *const FfiTextureAtlasRegionMap, key: *const std::ffi::c_char) -> *mut std::ffi::c_void {
    let (Some(values), Some(key)) = (unsafe { get_ffi_texture_atlas_region_map(map) }, unsafe { get_ffi_key(key) }) else { return std::ptr::null_mut(); };
    match values.get(key) {
        Some(region) => Box::into_raw(Box::new(region.clone())) as *mut std::ffi::c_void,
        None => std::ptr::null_mut(),
    }
}
"#,
    );
    output
}

// The caller-owned list behind every `Option<&mut Vec<ImportDiagnostic>>` parameter. C reads an item
// by (list, index) on every access, so no pointer into the Vec survives a call that can grow it.
// The live-list registry is a provenance and type filter for live handles, checked before any
// reference to the list type exists. It is not lifetime synchronization. NULL, or a live handle of
// another type, collects nothing, clear and destroy ignore it, and getters return the empty value
// (-1, NULL, 0, false or NaN), as they do for an index out of range. A list pointer is valid only
// from `flight_create_import_diagnostic_list` until its single
// `flight_destroy_import_diagnostic_list` call. Callers synchronize access to a list, never race a
// read, write or wrapper call against clear or destroy, and never use the pointer after destroy: a
// freed address can be reused by a later list. Strings getters return are owned and freed with
// `flight_free_string`.
fn generate_import_diagnostic_list_support() -> String {
    let mut output = String::from(
        "// Caller-owned Vec<ImportDiagnostic> collector; a wrapper borrows it for one call and NULL collects nothing.\n\
         pub struct FfiImportDiagnosticList {\n    values: Vec<flight_sdk::ImportDiagnostic>,\n}\n\
         // Addresses of the live lists `flight_create_import_diagnostic_list` returned. Membership is the\n\
         // only proof a pointer is a list; insertion and removal bracket the Box's whole lifetime.\n\
         static FFI_IMPORT_DIAGNOSTIC_LISTS: std::sync::Mutex<std::collections::BTreeSet<usize>> = std::sync::Mutex::new(std::collections::BTreeSet::new());\n",
    );
    output.push_str(
        "fn get_ffi_import_diagnostic_lists() -> std::sync::MutexGuard<'static, std::collections::BTreeSet<usize>> {\n    FFI_IMPORT_DIAGNOSTIC_LISTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)\n}\n\
         fn is_ffi_import_diagnostic_list(list: *const FfiImportDiagnosticList) -> bool {\n    !list.is_null() && get_ffi_import_diagnostic_lists().contains(&(list as usize))\n}\n\
         unsafe fn ffi_import_diagnostic_list_values<'a>(list: *mut FfiImportDiagnosticList) -> Option<&'a mut Vec<flight_sdk::ImportDiagnostic>> {\n    if !is_ffi_import_diagnostic_list(list) { return None; }\n    Some(unsafe { &mut (*list).values })\n}\n\
         unsafe fn ffi_import_diagnostic_list_item<'a>(list: *const FfiImportDiagnosticList, index: usize) -> Option<&'a flight_sdk::ImportDiagnostic> {\n    if !is_ffi_import_diagnostic_list(list) { return None; }\n    unsafe { &(*list).values }.get(index)\n}\n\
         // Detail entries are indexed in the UTF-16 key order `format_import_diagnostic` prints them in.\n\
         unsafe fn ffi_import_diagnostic_list_detail<'a>(list: *const FfiImportDiagnosticList, index: usize, detail_index: usize) -> Option<(&'a String, &'a flight_sdk::ImportDiagnosticDetailValue)> {\n    let detail = unsafe { ffi_import_diagnostic_list_item(list, index) }?.detail.as_ref()?;\n    let mut entries: Vec<_> = detail.iter().collect();\n    entries.sort_by(|left, right| left.0.encode_utf16().cmp(right.0.encode_utf16()));\n    entries.get(detail_index).copied()\n}\n\
         fn ffi_import_diagnostic_c_string(value: &str) -> *mut std::ffi::c_char {\n    std::ffi::CString::new(value).unwrap_or_default().into_raw()\n}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_clear_import_diagnostic_list(list: *mut FfiImportDiagnosticList) {\n    if let Some(values) = unsafe { ffi_import_diagnostic_list_values(list) } { values.clear(); }\n}\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_destroy_import_diagnostic_list|FfiImportDiagnosticList\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_create_import_diagnostic_list() -> *mut FfiImportDiagnosticList {\n    let list = Box::into_raw(Box::new(FfiImportDiagnosticList { values: Vec::new() }));\n    get_ffi_import_diagnostic_lists().insert(list as usize);\n    list\n}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_destroy_import_diagnostic_list(list: *mut FfiImportDiagnosticList) {\n    if list.is_null() || !get_ffi_import_diagnostic_lists().remove(&(list as usize)) { return; }\n    unsafe { drop(Box::from_raw(list)); }\n}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_detail_bool(list: *const FfiImportDiagnosticList, index: usize, detail_index: usize) -> bool {\n    match unsafe { ffi_import_diagnostic_list_detail(list, index, detail_index) } {\n        Some((_, flight_sdk::ImportDiagnosticDetailValue::Bool(value))) => *value,\n        _ => false,\n    }\n}\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_detail_key(list: *const FfiImportDiagnosticList, index: usize, detail_index: usize) -> *mut std::ffi::c_char {\n    match unsafe { ffi_import_diagnostic_list_detail(list, index, detail_index) } {\n        Some((key, _)) => ffi_import_diagnostic_c_string(key),\n        None => std::ptr::null_mut(),\n    }\n}\n\
         // 0 is Bool, 1 is Number and 2 is String.\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_detail_kind(list: *const FfiImportDiagnosticList, index: usize, detail_index: usize) -> i32 {\n    match unsafe { ffi_import_diagnostic_list_detail(list, index, detail_index) } {\n        Some((_, flight_sdk::ImportDiagnosticDetailValue::Bool(_))) => 0,\n        Some((_, flight_sdk::ImportDiagnosticDetailValue::Number(_))) => 1,\n        Some((_, flight_sdk::ImportDiagnosticDetailValue::String(_))) => 2,\n        None => -1,\n    }\n}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_detail_length(list: *const FfiImportDiagnosticList, index: usize) -> usize {\n    match unsafe { ffi_import_diagnostic_list_item(list, index) } {\n        Some(diagnostic) => diagnostic.detail.as_ref().map_or(0, |detail| detail.len()),\n        None => 0,\n    }\n}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_detail_number(list: *const FfiImportDiagnosticList, index: usize, detail_index: usize) -> f32 {\n    match unsafe { ffi_import_diagnostic_list_detail(list, index, detail_index) } {\n        Some((_, flight_sdk::ImportDiagnosticDetailValue::Number(value))) => *value,\n        _ => f32::NAN,\n    }\n}\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_detail_string(list: *const FfiImportDiagnosticList, index: usize, detail_index: usize) -> *mut std::ffi::c_char {\n    match unsafe { ffi_import_diagnostic_list_detail(list, index, detail_index) } {\n        Some((_, flight_sdk::ImportDiagnosticDetailValue::String(value))) => ffi_import_diagnostic_c_string(value),\n        _ => std::ptr::null_mut(),\n    }\n}\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_kind(list: *const FfiImportDiagnosticList, index: usize) -> *mut std::ffi::c_char {\n    match unsafe { ffi_import_diagnostic_list_item(list, index) } {\n        Some(diagnostic) => ffi_import_diagnostic_c_string(&diagnostic.kind),\n        None => std::ptr::null_mut(),\n    }\n}\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_length(list: *const FfiImportDiagnosticList) -> usize {\n    if !is_ffi_import_diagnostic_list(list) { return 0; }\n    unsafe { &(*list).values }.len()\n}\n\
         // The `format_import_diagnostic` line: severity, origin, kind and sorted detail.\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_message(list: *const FfiImportDiagnosticList, index: usize) -> *mut std::ffi::c_char {\n    match unsafe { ffi_import_diagnostic_list_item(list, index) } {\n        Some(diagnostic) => ffi_import_diagnostic_c_string(&flight_sdk::format_import_diagnostic(diagnostic)),\n        None => std::ptr::null_mut(),\n    }\n}\n\
         #[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_origin(list: *const FfiImportDiagnosticList, index: usize) -> *mut std::ffi::c_char {\n    match unsafe { ffi_import_diagnostic_list_item(list, index) } {\n        Some(diagnostic) => ffi_import_diagnostic_c_string(&diagnostic.origin),\n        None => std::ptr::null_mut(),\n    }\n}\n\
         // ImportDiagnosticSeverity discriminant: 0 Drop, 1 Recover, 2 Reject, 3 Skip.\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn flight_get_import_diagnostic_list_severity(list: *const FfiImportDiagnosticList, index: usize) -> i32 {\n    match unsafe { ffi_import_diagnostic_list_item(list, index) } {\n        Some(diagnostic) => diagnostic.severity as i32,\n        None => -1,\n    }\n}\n",
    );
    output
}

fn generate_shape_bounds_context_support() -> &'static str {
    r#"// Caller-owned implementation of the open ShapeBoundsContext trait.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct FfiShapeBoundsContextVTable {
    pub close_path: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void) -> bool>,
    pub cubic_curve_to: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64, f64, f64, f64, f64) -> bool>,
    pub draw_circle: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64, f64) -> bool>,
    pub draw_ellipse: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64, f64, f64) -> bool>,
    pub draw_rectangle: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64, f64, f64) -> bool>,
    pub draw_rounded_rectangle: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64, f64, f64, f64) -> bool>,
    pub expand_point: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64) -> bool>,
    pub flush_path: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void) -> bool>,
    pub line_to: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64) -> bool>,
    pub move_to: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64) -> bool>,
    pub quadratic_curve_to: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, f64, f64, f64) -> bool>,
    pub set_stroke_style: Option<unsafe extern "C-unwind" fn(*mut std::ffi::c_void, f64, u32, u32, f64) -> bool>,
}

impl FfiShapeBoundsContextVTable {
    fn is_complete(&self) -> bool {
        self.close_path.is_some()
            && self.cubic_curve_to.is_some()
            && self.draw_circle.is_some()
            && self.draw_ellipse.is_some()
            && self.draw_rectangle.is_some()
            && self.draw_rounded_rectangle.is_some()
            && self.expand_point.is_some()
            && self.flush_path.is_some()
            && self.line_to.is_some()
            && self.move_to.is_some()
            && self.quadratic_curve_to.is_some()
            && self.set_stroke_style.is_some()
    }
}

struct FfiShapeBoundsContext {
    context: *mut std::ffi::c_void,
    vtable: FfiShapeBoundsContextVTable,
    failed: bool,
}

impl FfiShapeBoundsContext {
    unsafe fn new(
        context: *mut std::ffi::c_void,
        vtable: *const FfiShapeBoundsContextVTable,
    ) -> Option<Self> {
        if vtable.is_null() {
            return None;
        }
        let vtable = unsafe { *vtable };
        if !vtable.is_complete() {
            return None;
        }
        Some(Self { context, vtable, failed: false })
    }
}

impl flight_sdk::ShapeBoundsContext for FfiShapeBoundsContext {
    fn close_path(&mut self) {
        if self.failed { return; }
        let Some(callback) = self.vtable.close_path else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context) };
    }

    fn cubic_curve_to(&mut self, control_x1: f64, control_y1: f64, control_x2: f64, control_y2: f64, x: f64, y: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.cubic_curve_to else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, control_x1, control_y1, control_x2, control_y2, x, y) };
    }

    fn draw_circle(&mut self, center_x: f64, center_y: f64, radius: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.draw_circle else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, center_x, center_y, radius) };
    }

    fn draw_ellipse(&mut self, center_x: f64, center_y: f64, radius_x: f64, radius_y: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.draw_ellipse else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, center_x, center_y, radius_x, radius_y) };
    }

    fn draw_rectangle(&mut self, x: f64, y: f64, width: f64, height: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.draw_rectangle else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, x, y, width, height) };
    }

    fn draw_rounded_rectangle(&mut self, x: f64, y: f64, width: f64, height: f64, radius: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.draw_rounded_rectangle else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, x, y, width, height, radius) };
    }

    fn expand_point(&mut self, x: f64, y: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.expand_point else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, x, y) };
    }

    fn flush_path(&mut self) {
        if self.failed { return; }
        let Some(callback) = self.vtable.flush_path else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context) };
    }

    fn line_to(&mut self, x: f64, y: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.line_to else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, x, y) };
    }

    fn move_to(&mut self, x: f64, y: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.move_to else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, x, y) };
    }

    fn quadratic_curve_to(&mut self, control_x: f64, control_y: f64, x: f64, y: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.quadratic_curve_to else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, control_x, control_y, x, y) };
    }

    fn set_stroke_style(&mut self, width: f64, caps: flight_sdk::CapsStyle, joints: flight_sdk::JointStyle, miter_limit: f64) {
        if self.failed { return; }
        let Some(callback) = self.vtable.set_stroke_style else { self.failed = true; return; };
        self.failed = !unsafe { callback(self.context, width, caps as u32, joints as u32, miter_limit) };
    }
}

"#
}

fn generate_vec_ref_handle_support(specs: &BTreeSet<VecRefHandleSpec>) -> String {
    if specs.is_empty() {
        return String::new();
    }
    let mut output = String::from(
        "// Exact, tagged handle families for caller-owned Vec<Ref<T>> output parameters.\n\
         #[repr(C)]\n\
         pub struct FfiVecRefHandle<T: ?Sized> {\n\
             tag: u64,\n\
             values: Vec<flight_sdk::Ref<T>>,\n\
         }\n",
    );
    for spec in specs {
        let slug = &spec.slug;
        let inner_ty = &spec.inner_ty;
        let tag = spec.tag;
        let handle_ty = format!("FfiVecRefHandle<{inner_ty}>");
        let owned = ownership_doc(
            "owned-return",
            &format!("flight_vec_ref_{slug}_free"),
            &handle_ty,
        );
        let borrowed =
            borrowed_ownership_doc(&format!("the flight_vec_ref_{slug} handle remains alive"));
        writeln!(
            output,
            r#"unsafe fn ffi_vec_ref_{slug}_values<'a>(handle: *mut FfiVecRefHandle<{inner_ty}>) -> &'a mut Vec<flight_sdk::Ref<{inner_ty}>> {{
    assert!(!handle.is_null(), "null Vec<Ref<{slug}>> handle");
    let handle = unsafe {{ &mut *handle }};
    assert_eq!(handle.tag, {tag}, "wrong Vec<Ref<{slug}>> handle type");
    &mut handle.values
}}
{owned}#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_ref_{slug}_create() -> *mut FfiVecRefHandle<{inner_ty}> {{
    Box::into_raw(Box::new(FfiVecRefHandle {{ tag: {tag}, values: Vec::new() }}))
}}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_ref_{slug}_len(handle: *const FfiVecRefHandle<{inner_ty}>) -> usize {{
    if handle.is_null() {{ return 0; }}
    let handle = unsafe {{ &*handle }};
    assert_eq!(handle.tag, {tag}, "wrong Vec<Ref<{slug}>> handle type");
    handle.values.len()
}}
{borrowed}#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_ref_{slug}_get(handle: *const FfiVecRefHandle<{inner_ty}>, index: usize) -> *const std::ffi::c_void {{
    if handle.is_null() {{ return std::ptr::null(); }}
    let handle = unsafe {{ &*handle }};
    assert_eq!(handle.tag, {tag}, "wrong Vec<Ref<{slug}>> handle type");
    match handle.values.get(index) {{
        Some(value) => value as *const _ as *const std::ffi::c_void,
        None => std::ptr::null(),
    }}
}}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_ref_{slug}_free(handle: *mut FfiVecRefHandle<{inner_ty}>) {{
    if handle.is_null() {{ return; }}
    assert_eq!(unsafe {{ (*handle).tag }}, {tag}, "wrong Vec<Ref<{slug}>> handle type");
    unsafe {{ drop(Box::from_raw(handle)); }}
}}"#
        )
        .unwrap();
    }
    output
}

fn generate_audio_channel_ref_accessor_support(specs: &BTreeSet<VecRefHandleSpec>) -> String {
    let spec = specs
        .iter()
        .find(|spec| spec.slug == "audio_channel")
        .expect("AudioChannel vector output requires its typed owned accessor");
    let tag = spec.tag;
    return format!(
        r#"#[doc = "flight-ffi contract|Returns an owned clone of one AudioChannel from a live tagged active-channel vector, or NULL for a NULL handle, a wrong handle type, or an out-of-range index. The vector remains caller-owned. Release a non-NULL result with flight_free_audio_channel_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audio_channel_ref|flight_sdk::Ref<flight_sdk::AudioChannel>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_ref_audio_channel_clone(handle: *const FfiVecRefHandle<flight_sdk::AudioChannel>, index: usize) -> *mut flight_sdk::Ref<flight_sdk::AudioChannel> {{
    if handle.is_null() {{ return std::ptr::null_mut(); }}
    let handle = unsafe {{ &*handle }};
    if handle.tag != {tag} {{ return std::ptr::null_mut(); }}
    if index >= handle.values.len() {{ return std::ptr::null_mut(); }}
    Box::into_raw(Box::new(handle.values[index].clone()))
}}
"#
    );
}

fn generate_tray_icon_ref_accessor_support(specs: &BTreeSet<VecRefHandleSpec>) -> String {
    let spec = specs
        .iter()
        .find(|spec| spec.slug == "tray_icon")
        .expect("TrayIcon vector output requires its typed owned accessor");
    let tag = spec.tag;
    return format!(
        r#"#[doc = "flight-ffi contract|Returns an owned clone of one TrayIcon from a live tagged host-populated tray vector, or NULL for a NULL handle, a wrong handle type, or an out-of-range index. The vector remains caller-owned. Release a non-NULL result with flight_free_tray_icon_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_tray_icon_ref|flight_sdk::Ref<flight_sdk::TrayIcon>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_ref_tray_icon_clone(handle: *const FfiVecRefHandle<flight_sdk::TrayIcon>, index: usize) -> *mut flight_sdk::Ref<flight_sdk::TrayIcon> {{
    if handle.is_null() {{ return std::ptr::null_mut(); }}
    let handle = unsafe {{ &*handle }};
    if handle.tag != {tag} {{ return std::ptr::null_mut(); }}
    if index >= handle.values.len() {{ return std::ptr::null_mut(); }}
    Box::into_raw(Box::new(handle.values[index].clone()))
}}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_tray_icon_ref(tray: *mut flight_sdk::Ref<flight_sdk::TrayIcon>) {{
    if !tray.is_null() {{
        unsafe {{ drop(Box::from_raw(tray)); }}
    }}
}}
"#
    );
}

fn generate_tray_animation_state_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned tray animation state from one host spawn capability and one shared signal-timer state. Both inputs are cloned and remain caller-owned. NULL inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_tray_animation_state|flight_sdk::TrayAnimationState"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_tray_animation_state_carrier(host_spawn: *const flight_sdk::HostSpawnCapability, timers: *const flight_sdk::Ref<flight_sdk::SignalTimerState>) -> *mut flight_sdk::TrayAnimationState {
    if host_spawn.is_null() || timers.is_null() { return std::ptr::null_mut(); }
    Box::into_raw(Box::new(flight_sdk::create_tray_animation_state(
        unsafe { &*host_spawn }.clone(),
        unsafe { &*timers }.clone(),
    )))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_tray_animation_state(state: *mut flight_sdk::TrayAnimationState) {
    if !state.is_null() {
        unsafe { drop(Box::from_raw(state)); }
    }
}
"#
}

fn generate_video_resource_ref_support() -> &'static str {
    r#"#[doc = "ffi-param resource: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi contract|Consumes one non-NULL caller-owned VideoResource value and moves it into its canonical shared Ref handle. NULL returns NULL. After a successful call the input pointer is invalid and must not be used with flight_destroy_video_resource or flight_free_video_resource. Release the returned handle with flight_free_video_resource_ref after calling flight_destroy_video_resource_ref when teardown is required."]
#[doc = "flight-ffi ownership|owned-return|flight_free_video_resource_ref|flight_sdk::Ref<flight_sdk::VideoResource>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_video_resource_into_ref(resource: *mut flight_sdk::VideoResource) -> *mut flight_sdk::Ref<flight_sdk::VideoResource> {
    if resource.is_null() { return std::ptr::null_mut(); }
    let resource = *unsafe { Box::from_raw(resource) };
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(resource))))
}
#[doc = "flight-ffi contract|Runs VideoResource provider teardown through a live shared handle without consuming that handle. NULL changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_video_resource_ref(host_video: *const flight_sdk::HostVideoCapability, resource: *const flight_sdk::Ref<flight_sdk::VideoResource>) {
    if host_video.is_null() || resource.is_null() { return; }
    let resource = unsafe { &*resource };
    flight_sdk::destroy_video_resource(unsafe { &*host_video }, &mut resource.write().unwrap_or_else(std::sync::PoisonError::into_inner));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_video_resource_ref(resource: *mut flight_sdk::Ref<flight_sdk::VideoResource>) {
    if !resource.is_null() {
        unsafe { drop(Box::from_raw(resource)); }
    }
}
"#
}

fn generate_video_channel_outcome_support() -> &'static str {
    r#"#[repr(C)]
pub struct FfiVideoChannelOutcome {
    value: Option<flight_sdk::Ref<flight_sdk::VideoChannel>>,
}
#[doc = "flight-ffi contract|Runs video playback and returns a non-NULL caller-owned outcome even when the source has no element. Inspect it with flight_video_channel_outcome_has_channel, transfer a present channel once with flight_video_channel_outcome_take, then release the outcome with flight_video_channel_outcome_free. NULL required inputs return NULL without starting playback."]
#[doc = "flight-ffi nullable|options"]
#[doc = "flight-ffi ownership|owned-return|flight_video_channel_outcome_free|FfiVideoChannelOutcome"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_play_video_resource_outcome(host_video: *const flight_sdk::HostVideoCapability, host_spawn: *const flight_sdk::HostSpawnCapability, runtime_state: *const flight_sdk::VideoChannelRuntimeStateRef, source: *const flight_sdk::Ref<flight_sdk::VideoResource>, options: *const flight_sdk::VideoPlayOptions) -> *mut FfiVideoChannelOutcome {
    if host_video.is_null() || host_spawn.is_null() || runtime_state.is_null() || source.is_null() {
        return std::ptr::null_mut();
    }
    let value = flight_sdk::play_video_resource(
        unsafe { &*host_video },
        unsafe { &*host_spawn },
        unsafe { &*runtime_state },
        unsafe { &*source },
        if options.is_null() { None } else { Some(unsafe { &*options }) },
    );
    Box::into_raw(Box::new(FfiVideoChannelOutcome { value }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_video_channel_outcome_has_channel(outcome: *const FfiVideoChannelOutcome) -> bool {
    !outcome.is_null() && unsafe { &*outcome }.value.is_some()
}
#[doc = "flight-ffi contract|Transfers the outcome's channel into a new caller-owned handle exactly once. NULL, an absent channel, or a previously taken channel returns NULL. The outcome remains caller-owned."]
#[doc = "flight-ffi ownership|owned-return|flight_free_video_channel_ref|flight_sdk::Ref<flight_sdk::VideoChannel>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_video_channel_outcome_take(outcome: *mut FfiVideoChannelOutcome) -> *mut flight_sdk::Ref<flight_sdk::VideoChannel> {
    if outcome.is_null() { return std::ptr::null_mut(); }
    let outcome = unsafe { &mut *outcome };
    let Some(channel) = outcome.value.take() else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(channel))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_video_channel_outcome_free(outcome: *mut FfiVideoChannelOutcome) {
    if !outcome.is_null() {
        unsafe { drop(Box::from_raw(outcome)); }
    }
}
"#
}

fn generate_midi_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Returns a new owned clone of an accepted MIDI access handle. NULL or an outcome without access returns NULL; the outcome remains caller-owned."]
#[doc = "flight-ffi ownership|owned-return|flight_free_midi_access_ref|flight_sdk::Ref<flight_sdk::MidiAccess>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_midi_access_request_outcome_access(outcome: *const flight_sdk::MidiAccessRequestOutcome) -> *mut std::ffi::c_void {
    if outcome.is_null() { return std::ptr::null_mut(); }
    match unsafe { &*outcome }.access.clone() {
        Some(access) => Box::into_raw(Box::new(access)) as *mut std::ffi::c_void,
        None => std::ptr::null_mut(),
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned MidiPort input variant holding a clone of one shared input-port handle. The input handle remains caller-owned. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_midi_port|flight_sdk::MidiPort"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_midi_port_from_input(port: *const std::ffi::c_void) -> *mut flight_sdk::MidiPort {
    if port.is_null() { return std::ptr::null_mut(); }
    let port = unsafe { &*(port as *const flight_sdk::Ref<flight_sdk::MidiInputPort>) }.clone();
    Box::into_raw(Box::new(flight_sdk::MidiPort::Input(port)))
}
#[doc = "flight-ffi contract|Creates a caller-owned MidiPort output variant holding a clone of one shared output-port handle. The output handle remains caller-owned. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_midi_port|flight_sdk::MidiPort"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_midi_port_from_output(port: *const std::ffi::c_void) -> *mut flight_sdk::MidiPort {
    if port.is_null() { return std::ptr::null_mut(); }
    let port = unsafe { &*(port as *const flight_sdk::Ref<flight_sdk::MidiOutputPort>) }.clone();
    Box::into_raw(Box::new(flight_sdk::MidiPort::Output(port)))
}
"#
}

fn generate_global_shortcut_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Returns a new owned clone of the shortcut handle from a successful create outcome. NULL or an unparseable outcome returns NULL; the outcome remains caller-owned."]
#[doc = "flight-ffi ownership|owned-return|flight_free_global_shortcut_ref|flight_sdk::Ref<flight_sdk::GlobalShortcut>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_create_global_shortcut_outcome_shortcut(outcome: *const flight_sdk::CreateGlobalShortcutOutcome) -> *mut std::ffi::c_void {
    if outcome.is_null() { return std::ptr::null_mut(); }
    match unsafe { &*outcome } {
        flight_sdk::CreateGlobalShortcutOutcome::Created(created) => Box::into_raw(Box::new(created.shortcut.clone())) as *mut std::ffi::c_void,
        flight_sdk::CreateGlobalShortcutOutcome::Unparseable(_) => std::ptr::null_mut(),
    }
}
"#
}

fn generate_audio_resource_failure_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned Unknown containing JavaScript null. It may be borrowed by APIs such as flight_create_audio_resource_failure; release it with flight_free_unknown."]
#[doc = "flight-ffi ownership|owned-return|flight_free_unknown|flight_sdk::Unknown"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_null_unknown() -> *mut flight_sdk::Unknown {
    let value: flight_sdk::Unknown = None;
    Box::into_raw(Box::new(value))
}
"#
}

fn generate_audio_resource_reference_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned external audio resource reference named fixture in the unresolved state. It may be explained, searched or reset; release it with flight_free_audio_resource_reference."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audio_resource_reference|flight_sdk::AudioResourceReference"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_named_external_audio_resource_reference() -> *mut flight_sdk::AudioResourceReference {
    let reference = flight_sdk::create_external_audio_resource_reference(
        "https://example.invalid/audio.ogg".to_string(),
    );
    {
        let mut value = reference.write().expect("a new external audio reference is not poisoned");
        value.name = Some("fixture".to_string());
    }
    Box::into_raw(Box::new(flight_sdk::AudioResourceReference::External(
        flight_sdk::ExternalAudioResourceReferenceValue { reference },
    )))
}
"#
}

fn generate_lighting_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones a borrowed LightProbe into a caller-owned shared handle. The original remains caller-owned. The shared handle may be passed in a probe array to flight_create_light_probe_grid; release it with flight_free_light_probe_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_light_probe_ref|flight_sdk::Ref<flight_sdk::LightProbe>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_share_light_probe(probe: *const flight_sdk::LightProbe) -> *mut flight_sdk::Ref<flight_sdk::LightProbe> {
    if probe.is_null() {
        return std::ptr::null_mut();
    }
    let shared = std::sync::Arc::new(std::sync::RwLock::new(unsafe { (*probe).clone() }));
    Box::into_raw(Box::new(shared))
}
"#
}

fn generate_spatial_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned canonical invalid-cell-size indexing notice for object 7 during insert. It may be formatted or reported; release it with flight_free_spatial_indexing_notice."]
#[doc = "flight-ffi ownership|owned-return|flight_free_spatial_indexing_notice|flight_sdk::SpatialIndexingNotice"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_invalid_cell_size_spatial_indexing_notice() -> *mut flight_sdk::SpatialIndexingNotice {
    Box::into_raw(Box::new(flight_sdk::SpatialIndexingNotice {
        cell_size: 0.0,
        id: 7,
        mode: flight_sdk::SpatialIndexingMode::Overflow,
        operation: flight_sdk::SpatialIndexingOperation::Insert,
        reason: Some(flight_sdk::SpatialIndexingReason::InvalidCellSize),
        would_occupy_bucket_count: 0.0,
    }))
}
"#
}

fn generate_token_scene_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned empty 2D Flight Document scene with a Group root for token resolution and substitution. Release it with flight_free_flight_document_scene."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document_scene|flight_sdk::FlightDocumentScene"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_empty_flight_document_scene() -> *mut flight_sdk::FlightDocumentScene {
    Box::into_raw(Box::new(flight_sdk::create_flight_document_scene(
        flight_sdk::FlightDocumentSceneDimension::Scene2D,
        "Group",
    )))
}
"#
}

fn generate_array_buffer_view_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Copies bytes into a caller-owned full-length Uint8Array view backed by SDK ArrayBuffer storage. NULL is accepted only with length zero."]
#[doc = "flight-ffi ownership|owned-return|flight_free_array_buffer_view|flight_sdk::ArrayBufferView"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_array_buffer_view_from_bytes(bytes: *const u8, length: usize) -> *mut flight_sdk::ArrayBufferView {
    let bytes = unsafe { ffi_slice_from_raw_parts(bytes, length) };
    let buffer = flight_sdk::create_array_buffer_from_bytes(bytes.to_vec().into_boxed_slice());
    let view = flight_sdk::create_array_buffer_view(&buffer, 0, length, flight_sdk::ArrayBufferViewKind::Uint8Array)
        .expect("a full-range view must fit its backing buffer");
    Box::into_raw(Box::new(view))
}
"#
}

fn generate_font_formats_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned CFF INDEX entry over the authored half-open byte range. Release it with flight_free_cff_index_entry."]
#[doc = "flight-ffi ownership|owned-return|flight_free_cff_index_entry|flight_sdk::CffIndexEntry"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_cff_index_entry(start: usize, end: usize) -> *mut flight_sdk::CffIndexEntry {
    Box::into_raw(Box::new(flight_sdk::CffIndexEntry { end, start }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_cff_index_entry(entry: *mut flight_sdk::CffIndexEntry) {
    if !entry.is_null() {
        unsafe { drop(Box::from_raw(entry)); }
    }
}
#[doc = "flight-ffi contract|Creates caller-owned WOFF2 glyf streams by parsing a canonical blank one-glyph transformed table. Release it with flight_free_woff2_glyf_streams."]
#[doc = "flight-ffi ownership|owned-return|flight_free_woff2_glyf_streams|flight_sdk::Woff2GlyfStreams"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_synthetic_woff2_glyf_streams() -> *mut flight_sdk::Woff2GlyfStreams {
    let mut bytes = vec![0_u8; 38];
    bytes[4..6].copy_from_slice(&1_u16.to_be_bytes());
    bytes[8..12].copy_from_slice(&2_u32.to_be_bytes());
    let buffer = flight_sdk::create_array_buffer_from_bytes(bytes.into_boxed_slice());
    let transformed = flight_sdk::create_array_buffer_view(
        &buffer,
        0,
        38,
        flight_sdk::ArrayBufferViewKind::Uint8Array,
    )
    .expect("the canonical WOFF2 transformed table fits its backing buffer");
    let streams = flight_sdk::read_woff2_glyf_streams(&transformed)
        .expect("the canonical WOFF2 transformed table has a complete stream directory");
    Box::into_raw(Box::new(streams))
}
#[doc = "flight-ffi contract|Creates the caller-owned table directory for the canonical default synthetic SFNT font. Use it with bytes from flight_create_synthetic_font(NULL); release it with flight_free_sfnt_table_directory."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sfnt_table_directory|flight_sdk::SfntTableDirectory"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_synthetic_sfnt_table_directory() -> *mut flight_sdk::SfntTableDirectory {
    let bytes = flight_sdk::create_synthetic_font(None);
    let directory = flight_sdk::read_sfnt_table_directory(&bytes)
        .expect("the canonical synthetic SFNT font has a complete table directory");
    Box::into_raw(Box::new(directory))
}
#[doc = "flight-ffi contract|Creates caller-owned SFNT glyph bounds from authored coordinates. Release it with flight_free_sfnt_glyph_bounds."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sfnt_glyph_bounds|flight_sdk::SfntGlyphBounds"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sfnt_glyph_bounds(x_min: f32, y_min: f32, x_max: f32, y_max: f32) -> *mut flight_sdk::SfntGlyphBounds {
    Box::into_raw(Box::new(flight_sdk::SfntGlyphBounds { x_max, x_min, y_max, y_min }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_sfnt_glyph_bounds(bounds: *mut flight_sdk::SfntGlyphBounds) {
    if !bounds.is_null() {
        unsafe { drop(Box::from_raw(bounds)); }
    }
}
#[doc = "flight-ffi contract|Copies authored bytes into a caller-owned SFNT table. NULL is accepted only with length zero. Release it with flight_free_sfnt_font_table."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sfnt_font_table|flight_sdk::SfntFontTable"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sfnt_font_table(tag: u32, data: *const u8, data_len: usize) -> *mut flight_sdk::SfntFontTable {
    let data = unsafe { ffi_slice_from_raw_parts(data, data_len) };
    Box::into_raw(Box::new(flight_sdk::SfntFontTable {
        data: data.to_vec().into_boxed_slice(),
        tag,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_sfnt_font_table(table: *mut flight_sdk::SfntFontTable) {
    if !table.is_null() {
        unsafe { drop(Box::from_raw(table)); }
    }
}
"#
}

fn generate_bitmapfont_formats_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones the built-in BmFontText entry from a fresh canonical bitmap-font registry into a caller-owned shared handle. NULL guard state returns NULL. The caller may register the entry under another kind; release its handle with flight_free_bitmap_font_format_entry_arc."]
#[doc = "flight-ffi ownership|owned-return|flight_free_bitmap_font_format_entry_arc|std::sync::Arc<flight_sdk::BitmapFontFormatEntry>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clone_bm_font_text_format_entry(guard_state: *const flight_sdk::BitmapFontGuardStateRef) -> *mut std::sync::Arc<flight_sdk::BitmapFontFormatEntry> {
    if guard_state.is_null() {
        return std::ptr::null_mut();
    }
    let registry = flight_sdk::create_bitmap_font_format_registry(unsafe { &*guard_state });
    let kind = flight_sdk::BITMAP_FONT_FORMAT_KIND_BM_FONT_TEXT.to_string();
    let entry = flight_sdk::get_bitmap_font_format(&registry, &kind)
        .expect("the canonical bitmap-font registry contains BmFontText");
    Box::into_raw(Box::new(entry))
}
"#
}

fn generate_text_markup_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones the built-in bold tag handler from a fresh canonical text-markup registry into a caller-owned handle. The caller may register it under another tag name; release its handle with flight_free_markup_tag_handler."]
#[doc = "flight-ffi ownership|owned-return|flight_free_markup_tag_handler|flight_sdk::text_markup::contract::MarkupTagHandler"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_bold_markup_tag_handler() -> *mut flight_sdk::text_markup::contract::MarkupTagHandler {
    let mut registry = flight_sdk::create_markup_tag_registry();
    flight_sdk::register_standard_markup_tags(&mut registry);
    let handler = flight_sdk::text_markup::contract::get_markup_tag_handler(&registry, "b")
        .expect("the canonical text-markup registry contains the bold tag");
    Box::into_raw(Box::new(handler))
}

#[doc = "flight-ffi contract|Creates a caller-owned shared class-style map containing a bold `warn` class. The map may be registered with flight_register_markup_class_styles; release the caller's handle with flight_free_text_format_record_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_format_record_ref|flight_sdk::Ref<flight_sdk::Record<flight_sdk::TextFormat>>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_bold_markup_class_styles() -> *mut flight_sdk::Ref<flight_sdk::Record<flight_sdk::TextFormat>> {
    let styles = std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::Record::default()));
    flight_sdk::set_record_value(
        &mut styles.write().expect("the new markup class-style map is unlocked"),
        "warn".to_string(),
        flight_sdk::TextFormat {
            bold: Some(true),
            ..flight_sdk::TextFormat::default()
        },
    );
    Box::into_raw(Box::new(styles))
}
"#
}

fn guard_text_markup_class_styles_registrar(source: &str) -> String {
    let start_marker = "pub unsafe extern \"C\" fn flight_register_markup_class_styles(";
    let start = source
        .find(start_marker)
        .expect("flight_register_markup_class_styles must be generated");
    let end = start
        + source[start..]
            .find("\n}\n")
            .expect("flight_register_markup_class_styles wrapper must end")
        + 3;
    let wrapper = &source[start..end];
    let erased = "styles: *const std::ffi::c_void";
    let typed = "styles: *const flight_sdk::Ref<flight_sdk::Record<flight_sdk::TextFormat>>";
    let registry_guard = "    if registry.is_null() { return; }\n";
    let styles_borrow = "unsafe { &*(styles as *const flight_sdk::Ref<flight_sdk::Record<flight_sdk::TextFormat>>) }";
    for (needle, description) in [
        (erased, "erased styles parameter"),
        (registry_guard, "registry null guard"),
        (styles_borrow, "erased styles borrow"),
    ] {
        assert_eq!(
            wrapper.matches(needle).count(),
            1,
            "flight_register_markup_class_styles {description} drifted"
        );
    }
    let guarded = wrapper
        .replacen(erased, typed, 1)
        .replacen(
            registry_guard,
            "    if registry.is_null() || styles.is_null() { return; }\n",
            1,
        )
        .replacen(styles_borrow, "unsafe { &*styles }", 1);
    let mut out = source.to_string();
    out.replace_range(start..end, &guarded);
    return out;
}

fn generate_textureatlas_formats_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones the built-in Aseprite entry from a fresh canonical texture-atlas registry into a caller-owned shared handle. The caller may register it under another kind; release its handle with flight_free_texture_atlas_format_entry_arc."]
#[doc = "flight-ffi ownership|owned-return|flight_free_texture_atlas_format_entry_arc|std::sync::Arc<flight_sdk::TextureAtlasFormatEntry>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_aseprite_texture_atlas_format_entry() -> *mut std::sync::Arc<flight_sdk::TextureAtlasFormatEntry> {
    let registry = flight_sdk::create_texture_atlas_format_registry();
    let kind = flight_sdk::TEXTURE_ATLAS_FORMAT_KIND_ASEPRITE.to_string();
    let entry = flight_sdk::get_texture_atlas_format(&registry, &kind)
        .expect("the canonical texture-atlas registry contains Aseprite");
    Box::into_raw(Box::new(entry))
}
"#
}

fn generate_spritesheet_formats_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones the built-in TexturePacker entry from a fresh canonical spritesheet registry into a caller-owned shared handle. The caller may register it under another kind; release its handle with flight_free_spritesheet_format_entry_arc."]
#[doc = "flight-ffi ownership|owned-return|flight_free_spritesheet_format_entry_arc|std::sync::Arc<flight_sdk::SpritesheetFormatEntry>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_texture_packer_spritesheet_format_entry() -> *mut std::sync::Arc<flight_sdk::SpritesheetFormatEntry> {
    let registry = flight_sdk::create_spritesheet_format_registry();
    let kind = flight_sdk::SPRITESHEET_FORMAT_KIND_TEXTURE_PACKER.to_string();
    let entry = flight_sdk::get_spritesheet_format(&registry, &kind)
        .expect("the canonical spritesheet registry contains TexturePacker");
    Box::into_raw(Box::new(entry))
}
#[doc = "flight-ffi contract|Lends the parsed spritesheet data for reading. NULL returns NULL. The pointer has no matching free and stays valid only while the StarlingParsed owner remains alive and no call takes that owner mutably."]
#[doc = "flight-ffi ownership|borrowed|the StarlingParsed owner remains alive and no call takes it mutably"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_starling_parsed_data(parsed: *const flight_sdk::StarlingParsed) -> *const flight_sdk::SpritesheetData {
    if parsed.is_null() { return std::ptr::null(); }
    std::ptr::from_ref(&unsafe { &*parsed }.data)
}
#[doc = "flight-ffi contract|Lends the parsed spritesheet data for writing through its field and list accessors. NULL returns NULL. The pointer has no matching free. Any other call through the StarlingParsed owner, including another lend or its free, ends this mutable lend."]
#[doc = "flight-ffi ownership|borrowed|the StarlingParsed owner remains alive and no other call through it occurs before this lend's last use"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_starling_parsed_data_mut(parsed: *mut flight_sdk::StarlingParsed) -> *mut flight_sdk::SpritesheetData {
    if parsed.is_null() { return std::ptr::null_mut(); }
    std::ptr::from_mut(&mut unsafe { &mut *parsed }.data)
}
#[doc = "flight-ffi contract|Lends the parsed Starling document for reading. NULL returns NULL. The pointer has no matching free and stays valid only while the StarlingParsed owner remains alive and no call takes that owner mutably."]
#[doc = "flight-ffi ownership|borrowed|the StarlingParsed owner remains alive and no call takes it mutably"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_starling_parsed_document(parsed: *const flight_sdk::StarlingParsed) -> *const flight_sdk::StarlingDocument {
    if parsed.is_null() { return std::ptr::null(); }
    std::ptr::from_ref(&unsafe { &*parsed }.document)
}
#[doc = "flight-ffi contract|Lends the parsed Starling document for writing through its field and sub-texture accessors. NULL returns NULL. The pointer has no matching free. Any other call through the StarlingParsed owner, including another lend or its free, ends this mutable lend."]
#[doc = "flight-ffi ownership|borrowed|the StarlingParsed owner remains alive and no other call through it occurs before this lend's last use"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_starling_parsed_document_mut(parsed: *mut flight_sdk::StarlingParsed) -> *mut flight_sdk::StarlingDocument {
    if parsed.is_null() { return std::ptr::null_mut(); }
    std::ptr::from_mut(&mut unsafe { &mut *parsed }.document)
}
"#
}

fn generate_scene2d_formats_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Parses borrowed UTF-8 JSON into a caller-owned value. NULL, invalid UTF-8, or invalid JSON returns NULL. The caller owns a non-NULL result; call flight_free_json_value when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_json_value|serde_json::Value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_json_value(source: *const std::ffi::c_char) -> *mut serde_json::Value {
    let Some(source) = (unsafe { ffi_c_str(source) }) else { return std::ptr::null_mut(); };
    let Ok(value) = serde_json::from_str(source) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(value))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_json_value(value: *mut serde_json::Value) {
    if !value.is_null() {
        unsafe { drop(Box::from_raw(value)); }
    }
}
#[doc = "flight-ffi contract|Parses a canonical supported Rive document containing one empty artboard. The caller owns the result; call flight_free_rive_document when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_document|flight_sdk::RiveDocument"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_synthetic_rive_document() -> *mut flight_sdk::RiveDocument {
    let source = [0x52_u8, 0x49, 0x56, 0x45, 7, 0, 0, 0, 1, 0];
    let document = flight_sdk::parse_rive_document(&source, None)
        .expect("the canonical Rive document has a supported header and one complete artboard");
    Box::into_raw(Box::new(document))
}
#[doc = "flight-ffi contract|Creates a caller-owned 10 by 10 Rive parametric-path core object. Release it with flight_free_rive_core_object."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_core_object|flight_sdk::RiveCoreObject"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_synthetic_rive_parametric_path_object() -> *mut flight_sdk::RiveCoreObject {
    Box::into_raw(Box::new(flight_sdk::RiveCoreObject {
        properties: vec![
            flight_sdk::RiveProperty {
                key: 20,
                r#type: flight_sdk::RiveFieldType::Double,
                value: flight_sdk::RiveValue::Double(10.0),
            },
            flight_sdk::RiveProperty {
                key: 21,
                r#type: flight_sdk::RiveFieldType::Double,
                value: flight_sdk::RiveValue::Double(10.0),
            },
        ],
        type_key: 15,
    }))
}
#[doc = "flight-ffi contract|Creates a caller-owned synthetic Rive linear-animation core object named walk with a two-second duration and 1.5 playback speed. Release it with flight_free_rive_core_object."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_core_object|flight_sdk::RiveCoreObject"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_synthetic_rive_linear_animation_object() -> *mut flight_sdk::RiveCoreObject {
    Box::into_raw(Box::new(flight_sdk::RiveCoreObject {
        properties: vec![
            flight_sdk::RiveProperty {
                key: 55,
                r#type: flight_sdk::RiveFieldType::String,
                value: flight_sdk::RiveValue::String("walk".to_string()),
            },
            flight_sdk::RiveProperty {
                key: 56,
                r#type: flight_sdk::RiveFieldType::Double,
                value: flight_sdk::RiveValue::Double(30.0),
            },
            flight_sdk::RiveProperty {
                key: 57,
                r#type: flight_sdk::RiveFieldType::Double,
                value: flight_sdk::RiveValue::Double(60.0),
            },
            flight_sdk::RiveProperty {
                key: 58,
                r#type: flight_sdk::RiveFieldType::Double,
                value: flight_sdk::RiveValue::Double(1.5),
            },
        ],
        type_key: 31,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_rive_core_object(object: *mut flight_sdk::RiveCoreObject) {
    if !object.is_null() {
        unsafe { drop(Box::from_raw(object)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned half-open Rive object range. Release it with flight_free_rive_object_range."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_object_range|flight_sdk::RiveObjectRange"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_rive_object_range(start: usize, end: usize) -> *mut flight_sdk::RiveObjectRange {
    Box::into_raw(Box::new(flight_sdk::RiveObjectRange { end, start }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_rive_object_range(range: *mut flight_sdk::RiveObjectRange) {
    if !range.is_null() {
        unsafe { drop(Box::from_raw(range)); }
    }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned Rive rebuild map for animation clips that do not contain mutable targets. Release it with flight_free_rive_rebuild_map."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_rebuild_map|std::collections::HashMap<usize, flight_sdk::RiveRebuild>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_rive_rebuild_map() -> *mut std::collections::HashMap<usize, flight_sdk::RiveRebuild> {
    Box::into_raw(Box::new(std::collections::HashMap::new()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_rive_rebuild_map(rebuilds: *mut std::collections::HashMap<usize, flight_sdk::RiveRebuild>) {
    if !rebuilds.is_null() {
        unsafe { drop(Box::from_raw(rebuilds)); }
    }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned Rive artboard graph. The caller owns the result; call flight_free_rive_artboard_graph when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_artboard_graph|flight_sdk::RiveArtboardGraph"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_rive_artboard_graph() -> *mut flight_sdk::RiveArtboardGraph {
    Box::into_raw(Box::new(flight_sdk::RiveArtboardGraph::default()))
}
#[doc = "flight-ffi contract|Creates a caller-owned Rive artboard graph with one points path and its empty skin child. Release it with flight_free_rive_artboard_graph."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_artboard_graph|flight_sdk::RiveArtboardGraph"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_synthetic_rive_skin_artboard_graph() -> *mut flight_sdk::RiveArtboardGraph {
    Box::into_raw(Box::new(flight_sdk::RiveArtboardGraph {
        objects: vec![
            flight_sdk::RiveCoreObject { properties: Vec::new(), type_key: 16 },
            flight_sdk::RiveCoreObject { properties: Vec::new(), type_key: 43 },
        ],
        parent_indices: vec![-1, 0],
        stream_end: 2,
        stream_start: 0,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_rive_artboard_graph(artboard: *mut flight_sdk::RiveArtboardGraph) {
    if !artboard.is_null() {
        unsafe { drop(Box::from_raw(artboard)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Rive weighted point. Returns NULL for an unknown point kind. Release it with flight_free_rive_weighted_point."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_weighted_point|flight_sdk::RiveWeightedPoint"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_rive_weighted_point(kind: u32, vertex: usize, x: f64, y: f64) -> *mut flight_sdk::RiveWeightedPoint {
    let Some(kind) = ffi_enum_from_u32!(kind, [
        flight_sdk::RiveWeightedPointKind::Point,
        flight_sdk::RiveWeightedPointKind::In,
        flight_sdk::RiveWeightedPointKind::Out,
    ]) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::RiveWeightedPoint { kind, vertex, x, y }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_rive_weighted_point(point: *mut flight_sdk::RiveWeightedPoint) {
    if !point.is_null() {
        unsafe { drop(Box::from_raw(point)); }
    }
}
#[doc = "flight-ffi contract|Copies authored path commands and coordinates into a caller-owned Rive path record. NULL is accepted only with the corresponding length zero. Returns NULL for an unknown winding. Release it with flight_free_rive_path_record."]
#[doc = "flight-ffi ownership|owned-return|flight_free_rive_path_record|flight_sdk::RivePathRecord"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_rive_path_record_from_commands(
    commands: *const u8,
    command_len: usize,
    data: *const f64,
    data_len: usize,
    path_index: usize,
    winding: u32,
) -> *mut flight_sdk::RivePathRecord {
    let Some(winding) = ffi_enum_from_u32!(winding, [
        flight_sdk::PathWinding::NonZero,
        flight_sdk::PathWinding::EvenOdd,
    ]) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::RivePathRecord {
        commands: unsafe { ffi_slice_from_raw_parts(commands, command_len) }.to_vec(),
        data: unsafe { ffi_slice_from_raw_parts(data, data_len) }.to_vec(),
        path_index,
        winding,
    }))
}
"#
}

fn generate_scene_document_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Parses a canonical caller-owned Flight document containing one empty Scene2D. The caller owns the result; call flight_free_flight_document when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document|flight_sdk::FlightDocument"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_synthetic_flight_document() -> *mut flight_sdk::FlightDocument {
    let source = "flight: 1\ndefaultScene: 0\nscenes:\n  - kind: Scene2D\n    scene:\n      kind: DisplayObject\n";
    let document = flight_sdk::parse_flight_document_text(source)
        .expect("the canonical Flight document contains one valid Scene2D");
    Box::into_raw(Box::new(document))
}
#[doc = "flight-ffi contract|Creates a caller-owned Flight document interactive-state binding with empty state metadata for the supplied live node. NULL or a foreign node handle returns NULL. The caller owns the result; call flight_free_flight_document_interactive_state_binding when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document_interactive_state_binding|flight_sdk::FlightDocumentInteractiveStateBinding"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_flight_document_interactive_state_binding(node: *const FlightNode) -> *mut flight_sdk::FlightDocumentInteractiveStateBinding {
    let Some(node) = (unsafe { ffi_node_handle(node) }) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::FlightDocumentInteractiveStateBinding {
        interactive_states: flight_sdk::FlightDocumentInteractiveStates::default(),
        node: node.node.clone(),
        transition: None,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_flight_document_interactive_state_binding(binding: *mut flight_sdk::FlightDocumentInteractiveStateBinding) {
    if !binding.is_null() {
        unsafe { drop(Box::from_raw(binding)); }
    }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned string set for Flight document binding-use tracking. The caller owns the result; call flight_free_flight_document_binding_key_set when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document_binding_key_set|std::collections::HashSet<String>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_flight_document_binding_key_set() -> *mut std::collections::HashSet<String> {
    Box::into_raw(Box::new(std::collections::HashSet::new()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_flight_document_binding_key_set(keys: *mut std::collections::HashSet<String>) {
    if !keys.is_null() {
        unsafe { drop(Box::from_raw(keys)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Flight document layout descriptor with empty targets and an empty authored tree. The caller owns the result; call flight_free_flight_document_layout_descriptor when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document_layout_descriptor|flight_sdk::FlightDocumentLayoutDescriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_flight_document_layout_descriptor() -> *mut flight_sdk::FlightDocumentLayoutDescriptor {
    Box::into_raw(Box::new(flight_sdk::FlightDocumentLayoutDescriptor {
        targets: Vec::new(),
        tree: std::sync::Arc::new(flight_sdk::FlightDocumentLayoutTree { nodes: Vec::new() }),
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_flight_document_layout_descriptor(descriptor: *mut flight_sdk::FlightDocumentLayoutDescriptor) {
    if !descriptor.is_null() {
        unsafe { drop(Box::from_raw(descriptor)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Flight document layout binding with empty targets and an empty authored tree. The caller owns the result; call flight_free_flight_document_layout_binding when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document_layout_binding|flight_sdk::FlightDocumentLayoutBinding"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_flight_document_layout_binding() -> *mut flight_sdk::FlightDocumentLayoutBinding {
    Box::into_raw(Box::new(flight_sdk::FlightDocumentLayoutBinding {
        targets: Vec::new(),
        tree: std::sync::Arc::new(flight_sdk::FlightDocumentLayoutTree { nodes: Vec::new() }),
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_flight_document_layout_binding(binding: *mut flight_sdk::FlightDocumentLayoutBinding) {
    if !binding.is_null() {
        unsafe { drop(Box::from_raw(binding)); }
    }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned Flight document materialized-node map. The caller owns the result; call flight_free_flight_document_materialized_nodes when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document_materialized_nodes|flight_sdk::FlightDocumentMaterializedNodes"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_flight_document_materialized_nodes() -> *mut flight_sdk::FlightDocumentMaterializedNodes {
    Box::into_raw(Box::new(std::collections::HashMap::new()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_flight_document_materialized_nodes(nodes: *mut flight_sdk::FlightDocumentMaterializedNodes) {
    if !nodes.is_null() {
        unsafe { drop(Box::from_raw(nodes)); }
    }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned Flight document written-node map. The caller owns the result; call flight_free_flight_document_written_nodes when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flight_document_written_nodes|flight_sdk::FlightDocumentWrittenNodes"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_flight_document_written_nodes() -> *mut flight_sdk::FlightDocumentWrittenNodes {
    Box::into_raw(Box::new(std::collections::HashMap::new()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_flight_document_written_nodes(nodes: *mut flight_sdk::FlightDocumentWrittenNodes) {
    if !nodes.is_null() {
        unsafe { drop(Box::from_raw(nodes)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Scene3D document camera with a perspective projection, identity transform, and canonical near and far planes. The caller owns the result; call flight_free_scene3d_document_camera when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_scene3d_document_camera|flight_sdk::Scene3DDocumentCamera"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_scene3d_document_camera() -> *mut flight_sdk::Scene3DDocumentCamera {
    Box::into_raw(Box::new(flight_sdk::Scene3DDocumentCamera {
        far: 1000.0,
        name: None,
        near: 0.1,
        node: None,
        projection: flight_sdk::Projection::Perspective(flight_sdk::create_perspective_projection()),
        transform: flight_sdk::create_transform3d(),
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_scene3d_document_camera(camera: *mut flight_sdk::Scene3DDocumentCamera) {
    if !camera.is_null() {
        unsafe { drop(Box::from_raw(camera)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Scene3D document light containing the canonical ambient-light descriptor at the identity transform. The caller owns the result; call flight_free_scene3d_document_light when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_scene3d_document_light|flight_sdk::Scene3DDocumentLight"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_scene3d_document_light() -> *mut flight_sdk::Scene3DDocumentLight {
    Box::into_raw(Box::new(flight_sdk::Scene3DDocumentLight {
        descriptor: std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::create_ambient_light())),
        name: None,
        node: None,
        transform: flight_sdk::create_transform3d(),
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_scene3d_document_light(light: *mut flight_sdk::Scene3DDocumentLight) {
    if !light.is_null() {
        unsafe { drop(Box::from_raw(light)); }
    }
}
"#
}

fn generate_movieclip_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned shared empty Spritesheet handle for APIs that retain spritesheet identity. The caller owns the result; call flight_free_spritesheet_ref when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_spritesheet_ref|flight_sdk::Ref<flight_sdk::Spritesheet>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_spritesheet_ref() -> *mut flight_sdk::Ref<flight_sdk::Spritesheet> {
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(
        flight_sdk::create_spritesheet(),
    ))))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_spritesheet_ref(spritesheet: *mut flight_sdk::Ref<flight_sdk::Spritesheet>) {
    if !spritesheet.is_null() {
        unsafe { drop(Box::from_raw(spritesheet)); }
    }
}
"#
}

fn generate_path_morph_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned shared empty PathMorph handle. It is a valid zero-command morph and seeds APIs that retain PathMorph identity; release it with flight_free_path_morph_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_path_morph_ref|flight_sdk::Ref<flight_sdk::PathMorph>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_path_morph_ref() -> *mut flight_sdk::Ref<flight_sdk::PathMorph> {
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(Default::default()))))
}
"#
}

fn generate_flow_state_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned shared FlowState handle with every field absent (no name, no lifecycle callbacks, render_below and update_below unset), the value a TypeScript caller writes as an empty literal. Fill it with the generated field setters; pushing or replacing clones the handle, so the stack and caller share one state identity. Release it with flight_free_flow_state_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_flow_state_ref|flight_sdk::Ref<flight_sdk::FlowState>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_flow_state_ref() -> *mut flight_sdk::Ref<flight_sdk::FlowState> {
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::FlowState {
        name: None,
        on_enter: None,
        on_exit: None,
        on_pause: None,
        on_resume: None,
        on_update: None,
        render_below: None,
        update_below: None,
    }))))
}
"#
}

// Every ParticleCollider variant: scalar fields and a ColliderMode discriminant, validated by
// ffi_enum_from_u32! so an out-of-range mode returns NULL instead of an invalid enum.
fn generate_particle_collider_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned CircleCollider ParticleCollider centred at (x, y). mode is the ColliderMode discriminant (0 Contain keeps particles inside, 1 Exclude keeps them outside); any other value returns NULL. Copy it into a collider list with flight_vec_particle_collider_push; release it with flight_free_particle_collider."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_collider|flight_sdk::ParticleCollider"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_collider_from_circle_collider(x: f32, y: f32, radius: f32, mode: u32, restitution: f32, friction: f32) -> *mut flight_sdk::ParticleCollider {
    let Some(mode) = ffi_enum_from_u32!(mode, [flight_sdk::ColliderMode::Contain, flight_sdk::ColliderMode::Exclude]) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::ParticleCollider::CircleCollider { x, y, radius, mode, restitution, friction }))
}
#[doc = "flight-ffi contract|Creates a caller-owned PlaneCollider ParticleCollider: the plane with normal (nx, ny, nz) at distance from the origin. Copy it into a collider list with flight_vec_particle_collider_push; release it with flight_free_particle_collider."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_collider|flight_sdk::ParticleCollider"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_collider_from_plane_collider(nx: f32, ny: f32, nz: f32, distance: f32, restitution: f32, friction: f32) -> *mut flight_sdk::ParticleCollider {
    Box::into_raw(Box::new(flight_sdk::ParticleCollider::PlaneCollider { nx, ny, nz, distance, restitution, friction }))
}
#[doc = "flight-ffi contract|Creates a caller-owned RectangleCollider ParticleCollider of width by height centred at (x, y). mode is the ColliderMode discriminant (0 Contain, 1 Exclude); any other value returns NULL. Copy it into a collider list with flight_vec_particle_collider_push; release it with flight_free_particle_collider."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_collider|flight_sdk::ParticleCollider"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_collider_from_rectangle_collider(x: f32, y: f32, width: f32, height: f32, mode: u32, restitution: f32, friction: f32) -> *mut flight_sdk::ParticleCollider {
    let Some(mode) = ffi_enum_from_u32!(mode, [flight_sdk::ColliderMode::Contain, flight_sdk::ColliderMode::Exclude]) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::ParticleCollider::RectangleCollider { x, y, width, height, mode, restitution, friction }))
}
#[doc = "flight-ffi contract|Creates a caller-owned SphereCollider ParticleCollider centred at (x, y, z). mode is the ColliderMode discriminant (0 Contain, 1 Exclude); any other value returns NULL. Copy it into a collider list with flight_vec_particle_collider_push; release it with flight_free_particle_collider."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_collider|flight_sdk::ParticleCollider"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_collider_from_sphere_collider(x: f32, y: f32, z: f32, radius: f32, mode: u32, restitution: f32, friction: f32) -> *mut flight_sdk::ParticleCollider {
    let Some(mode) = ffi_enum_from_u32!(mode, [flight_sdk::ColliderMode::Contain, flight_sdk::ColliderMode::Exclude]) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::ParticleCollider::SphereCollider { x, y, z, radius, mode, restitution, friction }))
}
"#
}

// The force variants whose every field is a plain scalar. AttractorForce and VortexForce carry an
// optional falloff and radius, so they stay unlowered until absence has a C representation.
fn generate_particle_force_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned DragForce ParticleForce that slows each particle in proportion to its velocity. Copy it into a force list with flight_vec_particle_force_push; release it with flight_free_particle_force."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_force|flight_sdk::ParticleForce"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_force_from_drag_force(strength: f32) -> *mut flight_sdk::ParticleForce {
    Box::into_raw(Box::new(flight_sdk::ParticleForce::DragForce { strength }))
}
#[doc = "flight-ffi contract|Creates a caller-owned TurbulenceForce ParticleForce: deterministic value noise sampled at each particle position times scale, applied with strength. Copy it into a force list with flight_vec_particle_force_push; release it with flight_free_particle_force."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_force|flight_sdk::ParticleForce"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_force_from_turbulence_force(strength: f32, scale: f32) -> *mut flight_sdk::ParticleForce {
    Box::into_raw(Box::new(flight_sdk::ParticleForce::TurbulenceForce { strength, scale }))
}
#[doc = "flight-ffi contract|Creates a caller-owned WindForce ParticleForce: a constant acceleration (x, y, z). Copy it into a force list with flight_vec_particle_force_push; release it with flight_free_particle_force."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_force|flight_sdk::ParticleForce"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_force_from_wind_force(x: f32, y: f32, z: f32) -> *mut flight_sdk::ParticleForce {
    Box::into_raw(Box::new(flight_sdk::ParticleForce::WindForce { x, y, z }))
}
"#
}

// TypeScript builds a `ShapeBoundsCommand` as a plain `{ key, fillBounds, strokeBounds }` record;
// C builds the same record empty and fills each mode from a ShapeBoundsCommandHandler value.
fn generate_shape_bounds_command_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned ShapeBoundsCommand for key that contributes no geometry in either mode; NULL when key is NULL or not UTF-8. Give each mode a handler with flight_set_shape_bounds_command_fill_bounds and flight_set_shape_bounds_command_stroke_bounds, then pass it to flight_register_shape_bounds_command, which takes ownership, or release it with flight_free_shape_bounds_command."]
#[doc = "flight-ffi ownership|owned-return|flight_free_shape_bounds_command|flight_sdk::ShapeBoundsCommand"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_shape_bounds_command(key: *const std::ffi::c_char) -> *mut flight_sdk::ShapeBoundsCommand {
    let Some(key) = (unsafe { ffi_c_str(key) }) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::ShapeBoundsCommand { fill_bounds: None, key: key.to_string(), stroke_bounds: None }))
}
"#
}

// A TypeScript log record is an object literal of log values. C builds the LogData record arm one
// LogValue at a time; the message arm and the `LogData | LogDataProvider` payload come from their
// generated variant constructors.
fn generate_log_data_record_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned LogData holding an empty record. Add fields with flight_insert_log_data_record_value, wrap it with flight_create_log_data_or_provider_from_data, and release it with flight_free_log_data."]
#[doc = "flight-ffi ownership|owned-return|flight_free_log_data|flight_sdk::LogData"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_log_data_from_record() -> *mut flight_sdk::LogData {
    Box::into_raw(Box::new(flight_sdk::LogData::Record(std::collections::HashMap::new())))
}
#[doc = "flight-ffi contract|Sets field key of a record LogData to a copy of value, replacing any earlier value; the caller keeps and still frees value. False when target is NULL or holds a message, or when key or value is NULL or key is not UTF-8."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_insert_log_data_record_value(target: *mut flight_sdk::LogData, key: *const std::ffi::c_char, value: *const flight_sdk::LogValue) -> bool {
    if target.is_null() || value.is_null() {
        return false;
    }
    let Some(key) = (unsafe { ffi_c_str(key) }) else { return false; };
    let flight_sdk::LogData::Record(record) = (unsafe { &mut *target }) else { return false; };
    record.insert(key.to_string(), unsafe { &*value }.clone());
    return true;
}
"#
}

fn generate_particle_object_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned ParticleObject at the SDK default: alpha and both scales 1, position and rotation 0, not visible (a free pool slot), no blend mode or color transform. Set its fields, then copy it into a pool with flight_vec_particle_object_push as many times as the pool has slots; the pool keeps its own copies, so release this one with flight_free_particle_object whenever convenient."]
#[doc = "flight-ffi ownership|owned-return|flight_free_particle_object|flight_sdk::ParticleObject"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_particle_object() -> *mut flight_sdk::ParticleObject {
    let value: flight_sdk::ParticleObject = Default::default();
    Box::into_raw(Box::new(value))
}
"#
}

// A LayoutTree is plain data the caller owns, as the TypeScript `{ nodes }` literal: nodes are
// copied in by value in parent-before-child order. The node producer takes ContainerStyle and
// ItemStyle by pointer, which also gives C their generated variant constructors.
fn generate_layout_tree_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned LayoutNode of kind with parent_index (-1 for a root), copying container_style and item_style; NULL for either is the TypeScript null style (ContainerStyle::None / ItemStyle::None). NULL or invalid UTF-8 kind returns NULL. Release it with flight_free_layout_node."]
#[doc = "flight-ffi nullable|container_style"]
#[doc = "flight-ffi nullable|item_style"]
#[doc = "flight-ffi ownership|owned-return|flight_free_layout_node|flight_sdk::LayoutNode"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_layout_node(kind: *const std::ffi::c_char, parent_index: i32, container_style: *const flight_sdk::ContainerStyle, item_style: *const flight_sdk::ItemStyle) -> *mut flight_sdk::LayoutNode {
    let Some(kind) = (unsafe { ffi_c_str(kind) }) else { return std::ptr::null_mut(); };
    let container_style = if container_style.is_null() { flight_sdk::ContainerStyle::None } else { unsafe { &*container_style }.clone() };
    let item_style = if item_style.is_null() { flight_sdk::ItemStyle::None } else { unsafe { &*item_style }.clone() };
    Box::into_raw(Box::new(flight_sdk::LayoutNode { container_style, item_style, kind: kind.to_string(), parent_index }))
}
#[doc = "flight-ffi contract|Creates a caller-owned empty LayoutTree. Add nodes in parent-before-child order with flight_add_layout_tree_node; release it with flight_free_layout_tree."]
#[doc = "flight-ffi ownership|owned-return|flight_free_layout_tree|flight_sdk::LayoutTree"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_layout_tree() -> *mut flight_sdk::LayoutTree {
    Box::into_raw(Box::new(flight_sdk::LayoutTree { nodes: Vec::new() }))
}
#[doc = "flight-ffi contract|Appends a copy of node to tree and returns its node index, which later nodes name as their parent_index; the caller keeps and still frees its own node. NULL tree or node appends nothing and returns -1."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_add_layout_tree_node(tree: *mut flight_sdk::LayoutTree, node: *const flight_sdk::LayoutNode) -> i32 {
    if tree.is_null() || node.is_null() { return -1; }
    let tree = unsafe { &mut *tree };
    tree.nodes.push(unsafe { &*node }.clone());
    return (tree.nodes.len() - 1) as i32;
}
"#
}

fn generate_morph_shape_endpoint_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned MorphShape color endpoint with absent alpha and zero color. Populate it with the generated field setters; release it with flight_free_morph_shape_color_endpoint."]
#[doc = "flight-ffi ownership|owned-return|flight_free_morph_shape_color_endpoint|flight_sdk::MorphShapeColorEndpoint"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_morph_shape_color_endpoint() -> *mut flight_sdk::MorphShapeColorEndpoint {
    Box::into_raw(Box::new(flight_sdk::MorphShapeColorEndpoint { alpha: None, color: 0 }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_morph_shape_color_endpoint(endpoint: *mut flight_sdk::MorphShapeColorEndpoint) {
    if !endpoint.is_null() { unsafe { drop(Box::from_raw(endpoint)); } }
}
#[doc = "flight-ffi contract|Creates a caller-owned MorphShape gradient endpoint with empty stop vectors and absent optional fields. Populate it with the generated field setters; release it with flight_free_morph_shape_gradient_endpoint."]
#[doc = "flight-ffi ownership|owned-return|flight_free_morph_shape_gradient_endpoint|flight_sdk::MorphShapeGradientEndpoint"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_morph_shape_gradient_endpoint() -> *mut flight_sdk::MorphShapeGradientEndpoint {
    Box::into_raw(Box::new(flight_sdk::MorphShapeGradientEndpoint {
        alphas: Vec::new(), colors: Vec::new(), focal_point_ratio: None, matrix: None, ratios: Vec::new(),
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_morph_shape_gradient_endpoint(endpoint: *mut flight_sdk::MorphShapeGradientEndpoint) {
    if !endpoint.is_null() { unsafe { drop(Box::from_raw(endpoint)); } }
}
#[doc = "flight-ffi contract|Creates a caller-owned MorphShape line endpoint with absent alpha, zero color and zero thickness. Populate it with the generated field setters; release it with flight_free_morph_shape_line_endpoint."]
#[doc = "flight-ffi ownership|owned-return|flight_free_morph_shape_line_endpoint|flight_sdk::MorphShapeLineEndpoint"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_morph_shape_line_endpoint() -> *mut flight_sdk::MorphShapeLineEndpoint {
    Box::into_raw(Box::new(flight_sdk::MorphShapeLineEndpoint { alpha: None, color: 0, thickness: 0.0 }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_morph_shape_line_endpoint(endpoint: *mut flight_sdk::MorphShapeLineEndpoint) {
    if !endpoint.is_null() { unsafe { drop(Box::from_raw(endpoint)); } }
}
"#
}

fn generate_skeleton2d_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a valid empty Skeleton2D through the canonical constructor. The caller owns the result; call flight_free_skeleton_2d when done."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d|flight_sdk::Skeleton2D"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_skeleton_2d() -> *mut flight_sdk::Skeleton2D {
    Box::into_raw(Box::new(flight_sdk::skeleton2d::contract::create_skeleton_2d(Vec::new())))
}
"#
}

fn generate_skeleton3d_joint_list_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned shared empty Node3D joint list for the canonical Skeleton3D constructor. The list remains caller-owned after construction; release it with flight_free_node3_dref_vec_ref."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node3_dref_vec_ref|flight_sdk::Ref<Vec<flight_sdk::Node3DRef>>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_skeleton3d_joint_list() -> *mut flight_sdk::Ref<Vec<flight_sdk::Node3DRef>> {
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(Vec::new()))))
}
"#
}

fn generate_animation_clip_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned shared AnimationClip through the canonical constructor with no channels, inferred zero duration, and no events."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_clip_ref|flight_sdk::Ref<flight_sdk::AnimationClip>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_animation_clip() -> *mut std::ffi::c_void {
    let clip = flight_sdk::create_animation_clip(Vec::new(), None, &[]);
    let handle: flight_sdk::Ref<flight_sdk::AnimationClip> = std::sync::Arc::new(std::sync::RwLock::new(clip));
    Box::into_raw(Box::new(handle)) as *mut std::ffi::c_void
}
"#
}

// The one typed asset loader C registers: a byte payload loaded by a C callback. The load callback
// receives a borrowed descriptor and an owned completion it must settle exactly once, possibly
// later and on another thread; settling only fills a slot, and the library's spawned acquisition
// observes it when the host pumps. The context follows the retained-callback convention.
fn generate_asset_byte_loader_support() -> &'static str {
    r#"// The C loader context: released exactly once, when the library drops the adapter that holds it.
struct FfiAssetByteLoaderContext {
    context: usize,
    release: Option<extern "C" fn(*mut std::ffi::c_void)>,
}
impl Drop for FfiAssetByteLoaderContext {
    fn drop(&mut self) {
        if let Some(release) = self.release {
            release(std::ptr::without_provenance_mut(self.context));
        }
    }
}
// The settled payload or failure message, and the waker of the acquisition awaiting it.
type FfiAssetByteLoadSlot = std::sync::Arc<std::sync::Mutex<(Option<Result<Vec<u8>, String>>, Option<std::task::Waker>)>>;
/// An owned completion for one byte load, settled exactly once by flight_complete_asset_byte_load or flight_fail_asset_byte_load.
pub struct FfiAssetByteLoad {
    slot: FfiAssetByteLoadSlot,
}
struct FfiAssetByteLoadFuture {
    slot: FfiAssetByteLoadSlot,
}
impl std::future::Future for FfiAssetByteLoadFuture {
    type Output = flight_sdk::ResourceLoadResult<Vec<u8>>;
    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Self::Output> {
        let mut slot = self.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match slot.0.take() {
            Some(Ok(bytes)) => std::task::Poll::Ready(Ok(bytes)),
            Some(Err(message)) => {
                let error: std::sync::Arc<dyn std::any::Any + Send + Sync> = std::sync::Arc::new(message);
                std::task::Poll::Ready(Err(Some(error)))
            }
            None => {
                slot.1 = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        }
    }
}
fn ffi_settle_asset_byte_load(completion: *mut FfiAssetByteLoad, outcome: Result<Vec<u8>, String>) {
    let completion = unsafe { Box::from_raw(completion) };
    let waker = {
        let mut slot = completion.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        slot.0 = Some(outcome);
        slot.1.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}
#[doc = "flight-ffi contract|Registers, or replaces, the loader for asset_type on a shared asset library: each acquisition of a descriptor of that type calls load_fn(load_ctx, descriptor, completion) synchronously on the acquiring thread. The descriptor handle is borrowed for the call only. The completion is owned by the callee, which settles it exactly once with flight_complete_asset_byte_load or flight_fail_asset_byte_load, during the call or later on any thread; load_fn must not block waiting on its own completion, though settling it before returning is fine. The acquisition resolves when the library's host pumps its spawned work. release_fn (nullable) receives load_ctx exactly once when the library drops this loader, on the thread that does so: a later registration for the same type, or the one dropping the last library handle. NULL library, asset_type or load_fn, or invalid UTF-8, returns false without calling release_fn."]
#[doc = "flight-ffi ownership|owned-callback|flight_free_asset_byte_load|FfiAssetByteLoad"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_asset_byte_loader(library: *const std::ffi::c_void, asset_type: *const std::ffi::c_char, load_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_void, *mut FfiAssetByteLoad)>, load_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {
    let Some(load_fn) = load_fn else { return false; };
    if library.is_null() { return false; }
    let Some(asset_type) = (unsafe { ffi_c_str(asset_type) }) else { return false; };
    let context = std::sync::Arc::new(FfiAssetByteLoaderContext { context: load_ctx.addr(), release: release_fn });
    let adapter = flight_sdk::AssetLoaderAdapter::<Vec<u8>> {
        load: std::sync::Arc::new(move |descriptor: &flight_sdk::Ref<flight_sdk::AssetDescriptor>| {
            let slot: FfiAssetByteLoadSlot = std::sync::Arc::new(std::sync::Mutex::new((None, None)));
            let completion = Box::into_raw(Box::new(FfiAssetByteLoad { slot: slot.clone() }));
            load_fn(std::ptr::without_provenance_mut(context.context), std::ptr::from_ref(descriptor).cast(), completion);
            return Box::pin(FfiAssetByteLoadFuture { slot }) as flight_sdk::ResourceLoadFuture<Vec<u8>>;
        }),
        dispose: std::sync::Arc::new(|_bytes: Vec<u8>| {}),
    };
    let library = unsafe { &*(library as *const flight_sdk::Ref<flight_sdk::AssetLibrary>) };
    flight_sdk::register_asset_loader(library, asset_type, &std::sync::Arc::new(std::sync::RwLock::new(adapter)));
    true
}
#[doc = "flight-ffi contract|Settles a byte load with a copy of len bytes and consumes the completion. A NULL completion, or NULL bytes with a nonzero len, returns false and consumes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_complete_asset_byte_load(completion: *mut FfiAssetByteLoad, bytes: *const u8, len: usize) -> bool {
    if completion.is_null() || (bytes.is_null() && len != 0) { return false; }
    let bytes = unsafe { ffi_slice_from_raw_parts(bytes, len) }.to_vec();
    ffi_settle_asset_byte_load(completion, Ok(bytes));
    true
}
#[doc = "flight-ffi contract|Settles a byte load as failed with a copy of message (NULL or invalid UTF-8 uses a generic message) and consumes the completion. A NULL completion returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_fail_asset_byte_load(completion: *mut FfiAssetByteLoad, message: *const std::ffi::c_char) -> bool {
    if completion.is_null() { return false; }
    let message = unsafe { ffi_c_str(message) }.unwrap_or("asset byte load failed").to_string();
    ffi_settle_asset_byte_load(completion, Err(message));
    true
}
#[doc = "flight-ffi contract|Abandons a byte load: settles it as failed and consumes the completion. NULL is ignored. Settling a completion with flight_complete_asset_byte_load or flight_fail_asset_byte_load also consumes it, so each completion is passed to exactly one of the three."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_asset_byte_load(completion: *mut FfiAssetByteLoad) {
    if completion.is_null() { return; }
    ffi_settle_asset_byte_load(completion, Err("asset byte load abandoned".to_string()));
}
#[doc = "flight-ffi contract|The byte length of the resident byte payload for id, or -1 when it is not resident or was not loaded as bytes. NULL library or id, or invalid UTF-8, returns -1."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_asset_byte_length(library: *const std::ffi::c_void, id: *const std::ffi::c_char) -> i64 {
    if library.is_null() { return -1; }
    let Some(id) = (unsafe { ffi_c_str(id) }) else { return -1; };
    let library = unsafe { &*(library as *const flight_sdk::Ref<flight_sdk::AssetLibrary>) };
    flight_sdk::get_asset::<Vec<u8>>(library, id).map_or(-1, |bytes| bytes.len() as i64)
}
"#
}

fn generate_animation_player_ref_support() -> &'static str {
    r#"#[doc = "ffi-param player: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi contract|Consumes one non-NULL caller-owned AnimationPlayer value and moves it into a shared Ref handle for crossfades and blend trees. NULL returns NULL. After success the input pointer is invalid and must not be used with flight_free_animation_player."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_player_ref|flight_sdk::Ref<flight_sdk::AnimationPlayer>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_animation_player_into_ref(player: *mut flight_sdk::AnimationPlayer) -> *mut flight_sdk::Ref<flight_sdk::AnimationPlayer> {
    if player.is_null() { return std::ptr::null_mut(); }
    let player = *unsafe { Box::from_raw(player) };
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(player))))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_animation_player_ref(player: *mut flight_sdk::Ref<flight_sdk::AnimationPlayer>) {
    if !player.is_null() {
        unsafe { drop(Box::from_raw(player)); }
    }
}
"#
}

fn generate_animation_blend_tree_ref_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned shared AnimationBlendTree through the canonical constructor with no inputs or channels."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_blend_tree_ref|flight_sdk::Ref<flight_sdk::AnimationBlendTree>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_animation_blend_tree_ref() -> *mut flight_sdk::Ref<flight_sdk::AnimationBlendTree> {
    Box::into_raw(Box::new(flight_sdk::animation::contract::create_animation_blend_tree_ref(&[])))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_animation_blend_tree_ref(tree: *mut flight_sdk::Ref<flight_sdk::AnimationBlendTree>) {
    if !tree.is_null() {
        unsafe { drop(Box::from_raw(tree)); }
    }
}
"#
}

fn generate_animation_state_machine_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned AnimationStateMachine with one unnamed state backed by the supplied shared blend tree. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_state_machine|flight_sdk::AnimationStateMachine"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_animation_state_machine_from_blend_tree(tree: *const flight_sdk::Ref<flight_sdk::AnimationBlendTree>) -> *mut flight_sdk::AnimationStateMachine {
    if tree.is_null() { return std::ptr::null_mut(); }
    let state = flight_sdk::create_animation_state_machine_state(unsafe { &*tree }.clone());
    Box::into_raw(Box::new(flight_sdk::animation::contract::create_animation_state_machine(&[state], None)))
}
#[doc = "ffi-param machine: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi contract|Consumes one non-NULL caller-owned AnimationStateMachine value and moves it into a shared Ref handle for layer nesting. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_state_machine_ref|flight_sdk::Ref<flight_sdk::AnimationStateMachine>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_animation_state_machine_into_ref(machine: *mut flight_sdk::AnimationStateMachine) -> *mut flight_sdk::Ref<flight_sdk::AnimationStateMachine> {
    if machine.is_null() { return std::ptr::null_mut(); }
    let machine = *unsafe { Box::from_raw(machine) };
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(machine))))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_animation_state_machine(machine: *mut flight_sdk::AnimationStateMachine) {
    if !machine.is_null() {
        unsafe { drop(Box::from_raw(machine)); }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_animation_state_machine_ref(machine: *mut flight_sdk::Ref<flight_sdk::AnimationStateMachine>) {
    if !machine.is_null() {
        unsafe { drop(Box::from_raw(machine)); }
    }
}
"#
}

fn generate_animation_track_carrier_support() -> &'static str {
    r#"#[doc = "ffi-param track: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi contract|Consumes one non-NULL caller-owned AnimationTrack value and moves it into a shared Ref handle for animation channels. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_track_ref|flight_sdk::Ref<flight_sdk::AnimationTrack>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_animation_track_into_ref(track: *mut flight_sdk::AnimationTrack) -> *mut flight_sdk::Ref<flight_sdk::AnimationTrack> {
    if track.is_null() { return std::ptr::null_mut(); }
    let track = *unsafe { Box::from_raw(track) };
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(track))))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_animation_track_ref(track: *mut flight_sdk::Ref<flight_sdk::AnimationTrack>) {
    if !track.is_null() {
        unsafe { drop(Box::from_raw(track)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned null animation TargetRef value for channels that address their target through a binder-provided context."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_target_ref|flight_sdk::TargetRef"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_animation_target_ref() -> *mut flight_sdk::TargetRef {
    Box::into_raw(Box::new(None))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_animation_target_ref(target: *mut flight_sdk::TargetRef) {
    if !target.is_null() {
        unsafe { drop(Box::from_raw(target)); }
    }
}
"#
}

fn generate_collada_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones the canonical COLLADA animation element decoder into a caller-owned shared handle."]
#[doc = "flight-ffi ownership|owned-return|flight_free_collada_element_decoder_ref|flight_sdk::Ref<flight_sdk::ColladaElementDecoder>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_collada_animation_decoder() -> *mut flight_sdk::Ref<flight_sdk::ColladaElementDecoder> {
    Box::into_raw(Box::new(flight_sdk::scene3d_formats::contract::COLLADA_ANIMATION_DECODER.clone()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_collada_element_decoder_ref(decoder: *mut flight_sdk::Ref<flight_sdk::ColladaElementDecoder>) {
    if !decoder.is_null() {
        unsafe { drop(Box::from_raw(decoder)); }
    }
}
"#
}

fn generate_gltf_draco_registry_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an empty caller-owned glTF Draco decoder registry. Registering a decoder replaces its optional slot; unregistering restores the empty state."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gltf_draco_registry|flight_sdk::GltfDracoRegistry"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gltf_draco_registry() -> *mut flight_sdk::GltfDracoRegistry {
    Box::into_raw(Box::new(flight_sdk::GltfDracoRegistry { decoder: None }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gltf_draco_registry(registry: *mut flight_sdk::GltfDracoRegistry) {
    if !registry.is_null() {
        unsafe { drop(Box::from_raw(registry)); }
    }
}
"#
}

fn generate_gltf_handler_ref_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones the canonical glTF animations core-feature handler into a caller-owned shared handle."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gltf_core_feature_handler_ref|flight_sdk::Ref<flight_sdk::GltfCoreFeatureHandler>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_gltf_animations_core_feature_handler() -> *mut flight_sdk::Ref<flight_sdk::GltfCoreFeatureHandler> {
    Box::into_raw(Box::new(flight_sdk::scene3d_formats::contract::GLTF_ANIMATIONS_CORE_FEATURE_HANDLER.clone()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gltf_core_feature_handler_ref(handler: *mut flight_sdk::Ref<flight_sdk::GltfCoreFeatureHandler>) {
    if !handler.is_null() {
        unsafe { drop(Box::from_raw(handler)); }
    }
}
#[doc = "flight-ffi contract|Clones the canonical glTF unlit extension handler into a caller-owned shared handle."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gltf_extension_handler_ref|flight_sdk::Ref<flight_sdk::GltfExtensionHandler>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_gltf_unlit_extension_handler() -> *mut flight_sdk::Ref<flight_sdk::GltfExtensionHandler> {
    Box::into_raw(Box::new(flight_sdk::scene3d_formats::contract::GLTF_UNLIT_EXTENSION_HANDLER.clone()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gltf_extension_handler_ref(handler: *mut flight_sdk::Ref<flight_sdk::GltfExtensionHandler>) {
    if !handler.is_null() {
        unsafe { drop(Box::from_raw(handler)); }
    }
}
"#
}

fn generate_scene3d_parser_handler_ref_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Clones the canonical MD2 animation section handler into a caller-owned shared handle."]
#[doc = "flight-ffi ownership|owned-return|flight_free_md2_section_handler_ref|flight_sdk::Ref<flight_sdk::Md2SectionHandler>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_md2_animation_section_handler() -> *mut flight_sdk::Ref<flight_sdk::Md2SectionHandler> {
    Box::into_raw(Box::new(flight_sdk::scene3d_formats::contract::MD2_ANIMATION_HANDLER.clone()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_md2_section_handler_ref(handler: *mut flight_sdk::Ref<flight_sdk::Md2SectionHandler>) {
    if !handler.is_null() {
        unsafe { drop(Box::from_raw(handler)); }
    }
}
#[doc = "flight-ffi contract|Clones the canonical MD5 skeleton section handler into a caller-owned shared handle."]
#[doc = "flight-ffi ownership|owned-return|flight_free_md5_section_handler_ref|flight_sdk::Ref<flight_sdk::Md5SectionHandler>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_md5_skeleton_section_handler() -> *mut flight_sdk::Ref<flight_sdk::Md5SectionHandler> {
    Box::into_raw(Box::new(flight_sdk::scene3d_formats::contract::MD5_SKELETON_HANDLER.clone()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_md5_section_handler_ref(handler: *mut flight_sdk::Ref<flight_sdk::Md5SectionHandler>) {
    if !handler.is_null() {
        unsafe { drop(Box::from_raw(handler)); }
    }
}
#[doc = "flight-ffi contract|Clones the canonical OBJ Blinn-Phong material handler into a caller-owned shared handle."]
#[doc = "flight-ffi ownership|owned-return|flight_free_obj_material_handler_ref|flight_sdk::Ref<flight_sdk::ObjMaterialHandler>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_obj_blinn_phong_material_handler() -> *mut flight_sdk::Ref<flight_sdk::ObjMaterialHandler> {
    Box::into_raw(Box::new(flight_sdk::scene3d_formats::contract::OBJ_BLINN_PHONG_MATERIAL_HANDLER.clone()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_obj_material_handler_ref(handler: *mut flight_sdk::Ref<flight_sdk::ObjMaterialHandler>) {
    if !handler.is_null() {
        unsafe { drop(Box::from_raw(handler)); }
    }
}
"#
}

fn generate_scene3d_mutable_record_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned STL feature output initialized to zero ASCII triangles for collectStlFeatures."]
#[doc = "flight-ffi ownership|owned-return|flight_free_stl_features|flight_sdk::StlFeatures"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_stl_features_output() -> *mut flight_sdk::StlFeatures {
    Box::into_raw(Box::new(flight_sdk::StlFeatures {
        triangle_count: 0,
        variant: flight_sdk::StlVariant::Ascii,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_stl_features(features: *mut flight_sdk::StlFeatures) {
    if !features.is_null() {
        unsafe { drop(Box::from_raw(features)); }
    }
}
#[doc = "flight-ffi contract|Creates one caller-owned skin influence value with the supplied joint index and weight."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skin_influence|flight_sdk::SkinInfluence"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_skin_influence(joint_index: f64, weight: f64) -> *mut flight_sdk::SkinInfluence {
    Box::into_raw(Box::new(flight_sdk::SkinInfluence { joint_index, weight }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skin_influence(influence: *mut flight_sdk::SkinInfluence) {
    if !influence.is_null() {
        unsafe { drop(Box::from_raw(influence)); }
    }
}
"#
}

fn generate_mesh_family_carrier_support() -> &'static str {
    return r#"#[doc = "flight-ffi contract|Transfers one caller-owned MeshGeometry value into a caller-owned shared reference. NULL returns NULL without taking ownership. On success the input value is consumed and must not be freed separately."]
#[doc = "ffi-param geometry: ownership transferred on success"]
#[doc = "flight-ffi ownership|owned-return|flight_free_mesh_geometry_ref|flight_sdk::Ref<flight_sdk::MeshGeometry>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_mesh_geometry_ref(geometry: *mut flight_sdk::MeshGeometry) -> *mut flight_sdk::Ref<flight_sdk::MeshGeometry> {
    if geometry.is_null() {
        return std::ptr::null_mut();
    }
    let geometry = *unsafe { Box::from_raw(geometry) };
    return Box::into_raw(Box::new(flight_sdk::create_mesh_geometry_ref(geometry)));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_mesh_geometry_ref(geometry: *mut flight_sdk::Ref<flight_sdk::MeshGeometry>) {
    if !geometry.is_null() {
        unsafe { drop(Box::from_raw(geometry)); }
    }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned MeshMaterials list. Concrete mesh factories clone the handle, so the caller retains and may free its copy after creation."]
#[doc = "flight-ffi ownership|owned-return|flight_free_mesh_materials|flight_sdk::MeshMaterials"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_mesh_materials() -> *mut flight_sdk::MeshMaterials {
    return Box::into_raw(Box::new(flight_sdk::create_mesh_materials()));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_mesh_materials(materials: *mut flight_sdk::MeshMaterials) {
    if !materials.is_null() {
        unsafe { drop(Box::from_raw(materials)); }
    }
}
"#;
}

fn generate_scene_coverage_catalog_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned empty scene coverage catalog. An empty catalog is valid and reports uncovered kinds as unavailable; release it with flight_free_scene_coverage_catalog."]
#[doc = "flight-ffi ownership|owned-return|flight_free_scene_coverage_catalog|flight_sdk::SceneCoverageCatalog"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_scene_coverage_catalog() -> *mut flight_sdk::SceneCoverageCatalog {
    Box::into_raw(Box::new(Vec::new()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_scene_coverage_catalog(catalog: *mut flight_sdk::SceneCoverageCatalog) {
    if !catalog.is_null() {
        unsafe { drop(Box::from_raw(catalog)); }
    }
}
"#
}

fn generate_md5_joint_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned zeroed MD5 root joint. Populate its fields with the generated setters before building a skeleton document."]
#[doc = "flight-ffi ownership|owned-return|flight_free_md5_joint|flight_sdk::Md5Joint"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_empty_md5_joint() -> *mut flight_sdk::Md5Joint {
    Box::into_raw(Box::new(flight_sdk::Md5Joint {
        name: String::new(),
        orientation_w: 0.0,
        orientation_x: 0.0,
        orientation_y: 0.0,
        orientation_z: 0.0,
        parent_index: -1,
        position_x: 0.0,
        position_y: 0.0,
        position_z: 0.0,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_md5_joint(joint: *mut flight_sdk::Md5Joint) {
    if !joint.is_null() {
        unsafe { drop(Box::from_raw(joint)); }
    }
}
"#
}

fn generate_pbr_extension_ref_support() -> String {
    let mut output = String::new();
    for (slug, ty, variant) in [
        ("anisotropy", "AnisotropyPbrExtension", "Anisotropy"),
        ("clearcoat", "ClearcoatPbrExtension", "Clearcoat"),
        ("iridescence", "IridescencePbrExtension", "Iridescence"),
        ("sheen", "SheenPbrExtension", "Sheen"),
        ("specular", "SpecularPbrExtension", "Specular"),
        (
            "transmission_volume",
            "TransmissionVolumePbrExtension",
            "TransmissionVolume",
        ),
        (
            "wrapped_diffuse",
            "WrappedDiffusePbrExtension",
            "WrappedDiffuse",
        ),
    ] {
        writeln!(
            output,
            r#"#[doc = "ffi-param extension: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi contract|Consumes one non-NULL caller-owned {ty} and moves it into a shared PbrExtension handle. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_pbr_extension_ref|flight_sdk::Ref<flight_sdk::PbrExtension>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_{slug}_pbr_extension_into_ref(extension: *mut flight_sdk::{ty}) -> *mut flight_sdk::Ref<flight_sdk::PbrExtension> {{
    if extension.is_null() {{ return std::ptr::null_mut(); }}
    let extension = *unsafe {{ Box::from_raw(extension) }};
    Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(
        flight_sdk::PbrExtension::{variant}(extension),
    ))))
}}"#
        )
        .unwrap();
    }
    return output;
}

fn generate_obj_material_library_accessor_support() -> &'static str {
    r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_obj_material_library_length(library: *const flight_sdk::ObjMaterialLibrary) -> usize {
    if library.is_null() { return 0; }
    unsafe { &*library }.materials.len()
}
#[doc = "flight-ffi contract|Returns the material at index as a borrowed pointer, or NULL for a NULL library or an out-of-range index."]
#[doc = "flight-ffi ownership|borrowed|the ObjMaterialLibrary input handle remains alive and unmodified, and no mutable material accessor is called"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_obj_material_library_material(library: *const flight_sdk::ObjMaterialLibrary, index: usize) -> *const flight_sdk::ObjMaterial {
    if library.is_null() { return std::ptr::null(); }
    match unsafe { &*library }.materials.get(index) {
        Some(entry) => std::ptr::from_ref(&entry.value),
        None => std::ptr::null(),
    }
}
#[doc = "flight-ffi contract|Lends the material at index for writing through its field accessors, or returns NULL for a NULL library or an out-of-range index."]
#[doc = "flight-ffi ownership|borrowed|the ObjMaterialLibrary input handle remains alive and no material accessor is called again; re-lending or reading a material ends every earlier mutable lend"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_obj_material_library_material_mut(library: *mut flight_sdk::ObjMaterialLibrary, index: usize) -> *mut flight_sdk::ObjMaterial {
    if library.is_null() { return std::ptr::null_mut(); }
    match unsafe { &mut *library }.materials.get_mut(index) {
        Some(entry) => std::ptr::from_mut(&mut entry.value),
        None => std::ptr::null_mut(),
    }
}
"#
}

fn generate_awd2_parse_options_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates caller-owned AWD2 parse options with every canonical block handler and no host decompression capabilities."]
#[doc = "flight-ffi ownership|owned-return|flight_free_awd2_parse_options|flight_sdk::Awd2ParseOptions"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_awd2_parse_options_with_all_handlers() -> *mut flight_sdk::Awd2ParseOptions {
    Box::into_raw(Box::new(flight_sdk::Awd2ParseOptions {
        blocks: flight_sdk::AWD2_ALL_BLOCK_HANDLERS.iter().cloned().collect(),
        deflate: None,
        lzma: None,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_awd2_parse_options(options: *mut flight_sdk::Awd2ParseOptions) {
    if !options.is_null() {
        unsafe { drop(Box::from_raw(options)); }
    }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned AWD2 parse-options fragment with every field absent."]
#[doc = "flight-ffi ownership|owned-return|flight_free_awd2_parse_options_fragment|flight_sdk::Awd2ParseOptionsFragment"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_awd2_parse_options_fragment() -> *mut flight_sdk::Awd2ParseOptionsFragment {
    Box::into_raw(Box::new(flight_sdk::Awd2ParseOptionsFragment {
        blocks: None,
        deflate: None,
        lzma: None,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_awd2_parse_options_fragment(fragment: *mut flight_sdk::Awd2ParseOptionsFragment) {
    if !fragment.is_null() {
        unsafe { drop(Box::from_raw(fragment)); }
    }
}
"#
}

fn generate_awd2_properties_read_accessor_support() -> &'static str {
    r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_awd2_properties_read_length(properties: *const flight_sdk::Awd2PropertiesRead) -> usize {
    if properties.is_null() { return 0; }
    unsafe { &*properties }.values.len()
}
#[doc = "flight-ffi contract|Returns the AWD2 property entry at index as a borrowed pointer, or NULL for a NULL properties result or an out-of-range index."]
#[doc = "flight-ffi ownership|borrowed|the Awd2PropertiesRead input handle remains alive and unmodified"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_awd2_properties_read_entry(properties: *const flight_sdk::Awd2PropertiesRead, index: usize) -> *const flight_sdk::Awd2PropertyEntry {
    if properties.is_null() { return std::ptr::null(); }
    match unsafe { &*properties }.values.get(index) {
        Some(entry) => std::ptr::from_ref(entry),
        None => std::ptr::null(),
    }
}
"#
}

fn generate_three_ds_chunk_dispatch_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an empty caller-owned 3DS chunk dispatch. Populate it with flight_build_three_ds_chunk_dispatch before parsing, or leave it empty to parse without registered chunk collectors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_three_ds_chunk_dispatch|flight_sdk::ThreeDsChunkDispatch"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_empty_three_ds_chunk_dispatch() -> *mut flight_sdk::ThreeDsChunkDispatch {
    Box::into_raw(Box::new(Vec::new()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_three_ds_chunk_dispatch(dispatch: *mut flight_sdk::ThreeDsChunkDispatch) {
    if !dispatch.is_null() {
        unsafe { drop(Box::from_raw(dispatch)); }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn flight_get_three_ds_all_chunk_handlers_length() -> usize {
    flight_sdk::THREE_DS_ALL_CHUNK_HANDLERS.len()
}
#[doc = "flight-ffi contract|Clones the canonical 3DS camera chunk handler into a caller-owned shared handle."]
#[doc = "flight-ffi ownership|owned-return|flight_free_three_ds_chunk_handler_ref|flight_sdk::Ref<flight_sdk::ThreeDsChunkHandler>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_clone_three_ds_camera_chunk_handler() -> *mut flight_sdk::Ref<flight_sdk::ThreeDsChunkHandler> {
    Box::into_raw(Box::new(flight_sdk::THREE_DS_CAMERA_HANDLER.clone()))
}
#[doc = "flight-ffi contract|Clones the canonical 3DS chunk handler at index into a caller-owned shared handle, or returns NULL for an out-of-range index."]
#[doc = "flight-ffi ownership|owned-return|flight_free_three_ds_chunk_handler_ref|flight_sdk::Ref<flight_sdk::ThreeDsChunkHandler>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clone_three_ds_all_chunk_handler(index: usize) -> *mut flight_sdk::Ref<flight_sdk::ThreeDsChunkHandler> {
    match flight_sdk::THREE_DS_ALL_CHUNK_HANDLERS.get(index) {
        Some(handler) => Box::into_raw(Box::new(handler.clone())),
        None => std::ptr::null_mut(),
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_three_ds_chunk_handler_ref(handler: *mut flight_sdk::Ref<flight_sdk::ThreeDsChunkHandler>) {
    if !handler.is_null() {
        unsafe { drop(Box::from_raw(handler)); }
    }
}
"#
}

fn generate_swf_parse_options_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates caller-owned SWF parse options with every canonical tag handler and no host decompression capabilities."]
#[doc = "flight-ffi ownership|owned-return|flight_free_swf_parse_options|flight_sdk::swf::contract::SwfParseOptions"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_swf_parse_options_with_all_handlers() -> *mut flight_sdk::swf::contract::SwfParseOptions {
    Box::into_raw(Box::new(flight_sdk::swf::contract::SwfParseOptions {
        deflate: None,
        lzma: None,
        tags: Some(flight_sdk::swf::contract::SWF_ALL_TAG_HANDLERS.clone()),
    }))
}
"#
}

fn generate_swf_reader_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned mutable SWF reader over a cloned shared byte-array handle and the supplied byte window. The source remains caller-owned. NULL source returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_swf_reader|flight_sdk::swf::contract::SwfReader"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_swf_reader(source: *const flight_sdk::Ref<Box<[u8]>>, start: usize, end: usize) -> *mut flight_sdk::swf::contract::SwfReader {
    if source.is_null() { return std::ptr::null_mut(); }
    Box::into_raw(Box::new(flight_sdk::swf::contract::SwfReader::new(
        unsafe { &*source }.clone(),
        start,
        end,
    )))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_swf_reader(reader: *mut flight_sdk::swf::contract::SwfReader) {
    if !reader.is_null() {
        unsafe { drop(Box::from_raw(reader)); }
    }
}
"#
}

fn generate_swf_glyph_outline_source_map_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates an empty caller-owned SWF glyph-outline source map. It can be passed to flight_create_swf_text_shape for text records that do not reference embedded fonts."]
#[doc = "flight-ffi ownership|owned-return|flight_create_glyph_outline_sources_from_swf_result_free|std::collections::HashMap<u32, std::sync::Arc<flight_sdk::GlyphOutlineSource>>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_empty_swf_glyph_outline_source_map() -> *mut std::collections::HashMap<u32, std::sync::Arc<flight_sdk::GlyphOutlineSource>> {
    Box::into_raw(Box::new(std::collections::HashMap::new()))
}
"#
}

fn generate_swf_jpeg_alpha_payload_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned SWF JPEG-alpha payload by copying the compressed alpha bytes and cloning the embedded-image reference. NULL reference, or NULL bytes with a nonzero length, returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_swf_jpeg_alpha_payload|flight_sdk::swf::contract::SwfJpegAlphaPayload"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_swf_jpeg_alpha_payload(
    character_id: u32,
    compressed_alpha_bytes: *const u8,
    compressed_alpha_len: usize,
    deblocking_parameter_present: bool,
    deblocking_parameter_raw: u16,
    height: u32,
    reference: *const flight_sdk::Ref<flight_sdk::EmbeddedImageResourceReference>,
    width: u32,
) -> *mut flight_sdk::swf::contract::SwfJpegAlphaPayload {
    if reference.is_null() || (compressed_alpha_bytes.is_null() && compressed_alpha_len != 0) {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(flight_sdk::swf::contract::SwfJpegAlphaPayload {
        character_id,
        compressed_alpha_bytes: unsafe { ffi_slice_from_raw_parts(compressed_alpha_bytes, compressed_alpha_len) }.into(),
        deblocking_parameter_raw: deblocking_parameter_present.then_some(deblocking_parameter_raw),
        height,
        reference: unsafe { &*reference }.clone(),
        width,
    }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_swf_jpeg_alpha_payload(payload: *mut flight_sdk::swf::contract::SwfJpegAlphaPayload) {
    if !payload.is_null() {
        unsafe { drop(Box::from_raw(payload)); }
    }
}
"#
}

fn generate_skeleton2d_animation_registry_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates the caller-owned Skeleton2D animation-target binder registry with its canonical bone and slot binders pre-registered."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_animation_target_registry|flight_sdk::Skeleton2DAnimationTargetBinderRegistry"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_animation_target_registry() -> *mut flight_sdk::Skeleton2DAnimationTargetBinderRegistry {
    Box::into_raw(Box::new(flight_sdk::create_skeleton_2d_animation_target_registry()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_animation_target_registry(registry: *mut flight_sdk::Skeleton2DAnimationTargetBinderRegistry) {
    if !registry.is_null() {
        unsafe { drop(Box::from_raw(registry)); }
    }
}
"#
}

fn generate_skeleton2d_constraint_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned Skeleton2D IK constraint at its canonical default. Fill its fields through the generated accessors before solving it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_ik_constraint|flight_sdk::Skeleton2DIkConstraint"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_ik_constraint() -> *mut flight_sdk::Skeleton2DIkConstraint {
    Box::into_raw(Box::new(flight_sdk::Skeleton2DIkConstraint::default()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_ik_constraint(constraint: *mut flight_sdk::Skeleton2DIkConstraint) {
    if !constraint.is_null() {
        unsafe { drop(Box::from_raw(constraint)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Skeleton2D path constraint at its canonical default. Fill its fields through the generated accessors before solving it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_path_constraint|flight_sdk::Skeleton2DPathConstraint"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_path_constraint() -> *mut flight_sdk::Skeleton2DPathConstraint {
    Box::into_raw(Box::new(flight_sdk::Skeleton2DPathConstraint::default()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_path_constraint(constraint: *mut flight_sdk::Skeleton2DPathConstraint) {
    if !constraint.is_null() {
        unsafe { drop(Box::from_raw(constraint)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Skeleton2D transform constraint at its canonical default. Fill its fields through the generated accessors before solving it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_transform_constraint|flight_sdk::Skeleton2DTransformConstraint"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_transform_constraint() -> *mut flight_sdk::Skeleton2DTransformConstraint {
    Box::into_raw(Box::new(flight_sdk::Skeleton2DTransformConstraint::default()))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_transform_constraint(constraint: *mut flight_sdk::Skeleton2DTransformConstraint) {
    if !constraint.is_null() {
        unsafe { drop(Box::from_raw(constraint)); }
    }
}
"#
}

fn generate_skeleton2d_point_attachment_carrier_support() -> &'static str {
    r#"#[doc = "flight-ffi contract|Creates a caller-owned PointAttachment2D at its canonical kind and default transform. Fill its fields through the generated accessors before computing it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_point_attachment_2d|flight_sdk::skeleton2d::contract::PointAttachment2D"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_point_attachment_2d() -> *mut flight_sdk::skeleton2d::contract::PointAttachment2D {
    let mut attachment = flight_sdk::skeleton2d::contract::PointAttachment2D::default();
    attachment.kind = String::from(flight_sdk::point_attachment_2d_kind());
    Box::into_raw(Box::new(attachment))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_point_attachment_2d(attachment: *mut flight_sdk::skeleton2d::contract::PointAttachment2D) {
    if !attachment.is_null() {
        unsafe { drop(Box::from_raw(attachment)); }
    }
}
"#
}

fn categorize_skip(func: &ParsedFn) -> String {
    if let Some((_, category, reason)) = get_backend_policy_skip(&func.name) {
        return format!("{category}({}: {reason})", func.name);
    }
    if let Some(carrier) = blocked_native_carrier(&func.name) {
        return format!("host_seam_policy_skip({}: requires {carrier})", func.name);
    }
    if let Some(category) = explicit_skip_category(&func.name) {
        return format!("{category}({})", func.name);
    }
    if func.lacks_public_export {
        return format!("no_ts_public_export({})", func.name);
    }
    let unproduced: Vec<String> = owned_consumed_types(func)
        .into_iter()
        .filter(|consumed| !has_owned_producer(consumed))
        .collect();
    if !unproduced.is_empty() {
        // The reason keeps its established shape; the stats report names what each one waits on.
        OWNERSHIP_BLOCKERS
            .lock()
            .unwrap()
            .insert(func.name.clone(), unproduced.join(", "));
        return format!("ownership_policy_skip({})", func.name);
    }
    for param in &func.params {
        let ty = &param.ty;
        let resolved = strip_crate_paths(&resolve_type_alias(ty));
        if resolved.contains("Fn(") || resolved.contains("FnMut(") || resolved.contains("FnOnce(") {
            if parse_closure_param(&resolved).is_none() {
                return format!("closure_param({})", ty);
            }
            continue;
        }
        if map_param_to_ffi(&param.name, &resolved).is_none() {
            if resolved.contains("dyn ")
                && !is_known_dyn_opaque(&resolved)
                && !is_known_dyn_mono(&resolved)
            {
                return format!("unknown_dyn_param({})", ty);
            }
            return format!("unmapped_param({})", ty);
        }
    }
    if let Some(ret) = &func.ret {
        let resolved = strip_crate_paths(&resolve_type_alias(ret));
        if resolved.contains("Fn(") || resolved.contains("FnMut(") || resolved.contains("FnOnce(") {
            return format!("closure_return({})", ret);
        }
        if resolved.contains("dyn ")
            && !is_known_dyn_opaque(&resolved)
            && !is_known_dyn_mono(&resolved)
        {
            return format!("unknown_dyn_return({})", ret);
        }
        if is_tuple(&resolved) {
            return format!("tuple_return({})", ret);
        }
        if map_return_to_ffi(&resolved).is_none() {
            return format!("unmapped_return({})", ret);
        }
    }
    // An `async fn` whose future would have to borrow caller state it cannot own a clone of.
    if func.is_async
        && let Some(param) = func
            .params
            .iter()
            .enumerate()
            .filter(|(_, param)| param.name != "out" || !is_async_out_round_trip(func))
            .find(|(index, param)| async_fn_capture(&param.ty, "x", *index).is_none())
            .map(|(_, param)| param)
    {
        return format!("async_uncapturable_argument({}: {})", param.name, param.ty);
    }
    format!("unknown({})", func.name)
}

fn is_by_design_public_skip(reason: &str) -> bool {
    [
        "behavior_policy_skip(",
        "backend_behavior_policy_skip(",
        "bracket_policy_skip(",
        "extension_policy_skip(",
        "guard_policy_skip(",
        "host_seam_policy_skip(",
        "import_handler_policy_skip(",
        "native_layout_policy_skip(",
        "nested_bracket_policy_skip(",
        "ownership_policy_skip(",
        "safety_policy_skip(",
        "scoped_callback_policy_skip(",
        "trait_carrier_policy_skip(",
    ]
    .iter()
    .any(|prefix| reason.starts_with(prefix))
}

const SCALARS: &[&str] = &[
    "f32", "f64", "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "usize", "isize", "bool",
];

fn is_scalar(ty: &str) -> bool {
    SCALARS.contains(&ty)
}

// The snake form of a type name as it appears in an SDK function name: a dimension suffix and an
// acronym stay whole words, so `Physics2DContactPoint` is `physics_2d_contact_point` and
// `HTMLViewData` is `html_view_data`.
fn type_name_snake_case(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            let boundary = (c.is_ascii_digit() && prev.is_alphabetic())
                || (c.is_uppercase() && prev.is_lowercase())
                || (c.is_uppercase() && prev.is_uppercase() && next_lower)
                || (c.is_uppercase() && prev.is_ascii_digit() && next_lower);
            if boundary && prev != '_' {
                out.push('_');
            }
        }
        out.push(c.to_ascii_lowercase());
    }
    return out;
}

fn to_snake_case(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() && i > 0 && !chars[i - 1].is_uppercase() && chars[i - 1] != '_' {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

// The `flight_free_*` suffix for a boxed return type. Ref<T> returns box the Arc handle itself, so
// their free name distinguishes that handle from a hypothetical boxed T.
fn opaque_type_slug(ty: &str) -> String {
    let ty = ty.trim();
    if ty == "()" {
        return "unit".to_string();
    }
    if let Some((outer, arguments)) = outer_generic_parts(ty) {
        let outer = outer.rsplit("::").next().unwrap_or(outer);
        let arguments = split_generic_arguments(arguments).unwrap_or_default();
        let arguments = arguments
            .into_iter()
            .map(opaque_type_slug)
            .collect::<Vec<_>>()
            .join("_");
        return match outer {
            "Ref" => format!("{arguments}_ref"),
            "Arc" => format!("{arguments}_arc"),
            "Signal" => format!("{arguments}_signal"),
            "SignalSlot" => format!("{arguments}_signal_slot"),
            "Tween" => format!("{arguments}_tween"),
            "Vec" => format!("{arguments}_vec"),
            "HashMap" => format!("{arguments}_hash_map"),
            "Option" => format!("optional_{arguments}"),
            _ => format!("{arguments}_{}", to_snake_case(outer)),
        };
    }
    let ty = ty.strip_prefix("dyn ").unwrap_or(ty);
    to_snake_case(ty.rsplit("::").next().unwrap_or(ty))
}

fn boxed_free_suffix(qualified_type: &str) -> String {
    if qualified_type == "FlightNode" {
        return "node".to_string();
    }
    if qualified_type == "FlightNodeArray" {
        return "node_array".to_string();
    }
    if let Some((element, length)) = qualified_type
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .and_then(|array| array.split_once(';'))
        .filter(|(element, _)| is_scalar(element.trim()))
    {
        return format!("{}_array_{}", element.trim(), length.trim());
    }
    for (alias, scalar) in TYPED_ARRAY_REFS {
        if qualified_type == format!("flight_sdk::Ref<Box<[{scalar}]>>") {
            return format!("{}_ref", to_snake_case(alias));
        }
    }
    if let Some(inner) = qualified_type
        .strip_prefix("flight_sdk::Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return format!("{}_ref", opaque_type_slug(inner));
    }
    let type_name = qualified_type.rsplit("::").next().unwrap_or(qualified_type);
    if type_name == "Signal<()>" {
        return "unit_signal".to_string();
    }
    if type_name == "Skeleton2D" {
        return "skeleton_2d".to_string();
    }
    return opaque_type_slug(qualified_type);
}

fn needs_generic_boxed_free(qualified_type: &str) -> bool {
    !TYPED_ARRAY_REFS
        .iter()
        .any(|(_, scalar)| qualified_type == format!("flight_sdk::Ref<Box<[{scalar}]>>"))
}

fn arc_ref_boxed_type(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let resolved = resolved
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(&resolved)
        .trim();
    if let Some((_, scalar)) = get_typed_array_ref(resolved) {
        return Some(format!("flight_sdk::Ref<Box<[{scalar}]>>"));
    }
    if let Some(inner) = resolved
        .strip_prefix("Arc<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return Some(format!("std::sync::Arc<{}>", qualify_opaque_type(inner)?));
    }
    let inner = resolved.strip_prefix("Ref<")?.strip_suffix('>')?.trim();
    Some(format!("flight_sdk::Ref<{}>", qualify_opaque_type(inner)?))
}

fn boxed_value_type(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let value = resolved
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(&resolved)
        .trim();
    if value.is_empty() || value.starts_with('&') || value.contains("dyn ") {
        return None;
    }
    Some(qualify_type(value))
}

fn boxed_type_for_return(value: &FfiReturn, value_ty: Option<&str>) -> Option<String> {
    match value {
        FfiReturn::BoxReturn | FfiReturn::OptionBoxReturn => boxed_value_type(value_ty?),
        FfiReturn::ArcRefReturn | FfiReturn::OptionArcRefReturn => arc_ref_boxed_type(value_ty?),
        FfiReturn::NodeReturn(_) | FfiReturn::OptionNodeReturn(_) => Some("FlightNode".to_string()),
        FfiReturn::NodeArrayReturn(_) => Some("FlightNodeArray".to_string()),
        FfiReturn::ArrayOutReturn(element) => Some(element.clone()),
        FfiReturn::PortsOutcomeReturn(port) => Some(format!("flight_sdk::Ref<{port}>")),
        _ => None,
    }
}

fn result_container_type(value: &FfiReturn) -> Option<String> {
    match value {
        FfiReturn::EffectInputSliceReturn => Some("Vec<flight_sdk::EffectInput>".to_string()),
        FfiReturn::EffectKindSliceReturn => Some("Vec<String>".to_string()),
        FfiReturn::VecReturn(spec) | FfiReturn::OptionVecReturn(spec) => {
            Some(format!("Vec<{}>", spec.element_ty))
        }
        FfiReturn::HashMapReturn(spec) | FfiReturn::OptionHashMapReturn(spec) => Some(format!(
            "std::collections::HashMap<{}, {}>",
            spec.key_ty, spec.value_ty
        )),
        FfiReturn::BoxSliceReturn(element) | FfiReturn::OptionBoxSliceReturn(element) => {
            Some(format!("Box<[{element}]>"))
        }
        FfiReturn::SliceReturn(element) => Some(format!("Vec<{element}>")),
        FfiReturn::NestedVecReturn(element) => Some(format!("Vec<Vec<{element}>>")),
        FfiReturn::PortsOutcomeReturn(port) => {
            Some(format!("flight_sdk::MidiAccessPortsOutcome<{port}>"))
        }
        FfiReturn::StringRecordReturn => {
            Some("flight_sdk::xml_native::XmlRecord<String,String>".to_string())
        }
        _ => None,
    }
}

// Every exact Rust type for which this source function emits an owned carrier. Result helper
// handles (Vec/HashMap/etc.) are producers just as direct `Box<T>` returns are.
fn owned_producer_types(func: &ParsedFn) -> BTreeSet<String> {
    if let Some(alias) = get_function_value_producer_type(func) {
        return BTreeSet::from([alias]);
    }
    let Some(ret) = &func.ret else {
        return BTreeSet::new();
    };
    let Some((_, call_wrap)) = map_return_to_ffi(ret) else {
        return BTreeSet::new();
    };
    let (value_wrap, value_ty) = match &call_wrap {
        FfiReturn::AsyncCallback(spec) => (&spec.value, Some(spec.value_rust_ty.as_str())),
        _ => (&call_wrap, Some(ret.as_str())),
    };
    let shared_ty = match value_wrap {
        FfiReturn::SharedClone(_) => value_ty.and_then(get_shared_value_type),
        _ => None,
    };
    let (value_wrap, value_ty) = match value_wrap {
        FfiReturn::SharedClone(value) => (&**value, shared_ty.as_deref()),
        _ => (value_wrap, value_ty),
    };
    let mut produced = BTreeSet::new();
    produced.extend(boxed_type_for_return(value_wrap, value_ty));
    produced.extend(result_container_type(value_wrap));
    return produced;
}

fn is_caller_retained_clone_type(ty: &str) -> bool {
    let name = ty.rsplit("::").next().unwrap_or(ty).trim();
    CALLER_RETAINED_CLONE_TYPES.contains(&name)
}

fn has_owned_producer(qualified: &str) -> bool {
    PRODUCIBLE_TYPES
        .get()
        .is_some_and(|types| types.lock().unwrap().contains(qualified))
}

// The exact owned box consumed by one parameter, including boxes returned by a callback. This is
// deliberately the same structural predicate used by the mappers below; generated wrappers are
// checked against generated producers after duplicate-symbol filtering.
fn owned_consumed_type(ty: &str) -> Option<String> {
    let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let ty = ty.as_str();
    // A canonical carrier by value clones from the caller's shared handle; nothing is consumed.
    if is_canonical_ref_carrier(ty) {
        return None;
    }

    if let Some(parsed) = parse_closure_param(ty) {
        let inner = parsed
            .ret
            .strip_prefix("Option<")
            .and_then(|rest| rest.strip_suffix('>'))
            .map(str::trim)
            .filter(|inner| {
                !inner.contains('<')
                    && !inner.contains("::")
                    && !is_scalar(inner)
                    && !is_known_enum(inner)
            })?;
        return qualify_opaque_type(inner);
    }

    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let inner = inner.trim();
        if is_caller_retained_clone_type(inner)
            || opaque_clone_handle_type(inner).is_some()
            || matches!(
                get_owned_param(inner),
                Some(OwnedParam::Copied | OwnedParam::Cloned)
            )
        {
            return None;
        }
        if is_opaque_transferred_generic(inner) || can_transfer_named_opaque(inner) {
            return qualify_opaque_type(inner);
        }
        return None;
    }

    if is_opaque_transferred_generic(ty) {
        return qualify_opaque_type(ty);
    }
    // A string alias by value crosses as owned text, which consumes no C handle.
    if is_text_alias(ty) {
        return None;
    }
    if !ty.contains('<')
        && !ty.contains("::")
        && !ty.starts_with('[')
        && !ty.starts_with('(')
        && !is_caller_retained_clone_type(ty)
        && get_owned_param(ty).or_else(|| {
            TYPE_DEFINITIONS
                .get()
                .is_some_and(|definitions| definitions.contains_key(ty))
                .then_some(OwnedParam::Transferred)
        }) == Some(OwnedParam::Transferred)
    {
        return Some(qualify_type(ty));
    }
    return None;
}

// A non-generic `pub type X = String;` alias, such as an open provider mode or kind string.
fn is_text_alias(ty: &str) -> bool {
    return TYPE_DEFINITIONS
        .get()
        .and_then(|definitions| definitions.get(ty))
        .is_some_and(|definitions| {
            return !definitions.is_empty()
                && definitions.iter().all(|(_, definition)| {
                    return matches!(definition, TypeDefinition::Alias(target) if target.trim() == "String");
                });
        });
}

fn owned_consumed_types(func: &ParsedFn) -> BTreeSet<String> {
    // A function value is never called through C, so its parameters consume nothing.
    if get_function_value_producer_type(func).is_some() {
        return BTreeSet::new();
    }
    func.params
        .iter()
        .filter_map(|param| owned_consumed_type(&param.ty))
        .collect()
}

fn ownership_doc(kind: &str, free: &str, owned_type: &str) -> String {
    format!("#[doc = \"flight-ffi ownership|{kind}|{free}|{owned_type}\"]\n")
}

fn borrowed_ownership_doc(anchor: &str) -> String {
    format!("#[doc = \"flight-ffi ownership|borrowed|{anchor}\"]\n")
}

fn explicit_lifetime(ty: &str) -> Option<&str> {
    let start = ty.find('\'')?;
    let end = ty[start + 1..]
        .find(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .map_or(ty.len(), |end| start + 1 + end);
    return Some(&ty[start..end]);
}

fn borrowed_return_anchor(function: &ParsedFn) -> String {
    let return_ty = function.ret.as_deref().unwrap_or_default();
    if return_ty.contains("'static") {
        return "the process remains alive".to_string();
    }

    let return_lifetime = explicit_lifetime(return_ty);
    let mut inputs: Vec<_> = function
        .params
        .iter()
        .filter(|parameter| {
            if let Some(lifetime) = return_lifetime {
                parameter.ty.contains(lifetime)
            } else {
                let ty = strip_crate_paths(&resolve_type_alias(parameter.ty.trim()));
                ty.starts_with('&') || ty.starts_with("Option<&")
            }
        })
        .map(|parameter| parameter.name.trim_start_matches('_'))
        .collect();
    inputs.sort_unstable();
    inputs.dedup();
    let alive = match inputs.as_slice() {
        [] => "the originating SDK value remains alive".to_string(),
        [input] => format!("the {input} input handle remains alive"),
        _ => format!("the {} input handles remain alive", inputs.join(", ")),
    };
    // A borrow into a plain Vec<T> handle's values is invalidated exactly as that handle's _get
    // result is: by a push or by a consumer that writes the handle.
    let mut vec_handles: Vec<_> = function
        .params
        .iter()
        .filter(|parameter| {
            return inputs.contains(&parameter.name.trim_start_matches('_'))
                && vec_handle_param_spec(&parameter.ty).is_some();
        })
        .map(|parameter| return parameter.name.trim_start_matches('_'))
        .collect();
    vec_handles.sort_unstable();
    return match vec_handles.as_slice() {
        [] => alive,
        [handle] => format!(
            "{alive}, and the {handle} Vec handle is not pushed to or passed to a consumer that writes it"
        ),
        _ => format!(
            "{alive}, and the {} Vec handles are not pushed to or passed to a consumer that writes them",
            vec_handles.join(", ")
        ),
    };
}

fn wrapper_ownership_doc(
    function: &ParsedFn,
    ffi_name: &str,
    value: &FfiReturn,
    boxed_type: Option<&str>,
    callback: bool,
) -> Option<String> {
    let delivery = if callback {
        "owned-callback"
    } else {
        "owned-return"
    };
    match value {
        FfiReturn::StringReturn | FfiReturn::OptionStringReturn => Some(ownership_doc(
            delivery,
            "flight_free_string",
            "std::ffi::c_char",
        )),
        FfiReturn::BoxReturn
        | FfiReturn::OptionBoxReturn
        | FfiReturn::ArcRefReturn
        | FfiReturn::OptionArcRefReturn
        | FfiReturn::NodeReturn(_)
        | FfiReturn::OptionNodeReturn(_)
        | FfiReturn::NodeArrayReturn(_) => {
            let owned_type = boxed_type?;
            Some(ownership_doc(
                delivery,
                &format!("flight_free_{}", boxed_free_suffix(owned_type)),
                owned_type,
            ))
        }
        FfiReturn::VecReturn(_)
        | FfiReturn::OptionVecReturn(_)
        | FfiReturn::HashMapReturn(_)
        | FfiReturn::OptionHashMapReturn(_)
        | FfiReturn::BoxSliceReturn(_)
        | FfiReturn::OptionBoxSliceReturn(_)
        | FfiReturn::SliceReturn(_)
        | FfiReturn::NestedVecReturn(_)
        | FfiReturn::PortsOutcomeReturn(_)
        | FfiReturn::StringRecordReturn => Some(ownership_doc(
            delivery,
            &format!("{ffi_name}_result_free"),
            &result_container_type(value)?,
        )),
        FfiReturn::DisposerReturn => Some(ownership_doc(
            delivery,
            "flight_free_disposer",
            "FfiDisposer",
        )),
        FfiReturn::OwnedByteReaderReturn => Some(ownership_doc(
            delivery,
            "flight_free_owned_byte_reader",
            "FfiOwnedByteReader",
        )),
        FfiReturn::EffectInputSliceReturn | FfiReturn::EffectKindSliceReturn => {
            Some(ownership_doc(
                delivery,
                &format!("{ffi_name}_result_free"),
                &result_container_type(value)?,
            ))
        }
        FfiReturn::ArrayOutReturn(_) => {
            let owned_type = boxed_type?;
            Some(ownership_doc(
                "owned-output",
                &format!("flight_free_{}", boxed_free_suffix(owned_type)),
                owned_type,
            ))
        }
        FfiReturn::RefReturn
        | FfiReturn::OptionRefReturn
        | FfiReturn::OptionBorrowedRefReturn
        | FfiReturn::BorrowedSliceReturn => {
            Some(borrowed_ownership_doc(&borrowed_return_anchor(function)))
        }
        _ => None,
    }
}

// Generic carriers. An outer generic wrapper maps only through its own template below, and only
// when every inner type maps soundly on its own; anything else stays rejected by the non-generic
// arms. Extension-point inner types never map (agents/ffi-public-lane.md).
fn map_generic_carrier_return(ty: &str) -> Option<Option<(String, FfiReturn)>> {
    // A returned no-argument closure is the SDK's disposer for work the call started.
    if ty == "Arc<dyn Fn() + Send + Sync>" {
        return Some(Some((
            " -> *mut FfiDisposer".to_string(),
            FfiReturn::DisposerReturn,
        )));
    }
    if let Some(inner) = ty
        .strip_prefix("Arc<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        if is_extension_point_type(inner) {
            return Some(Some((
                " -> *mut std::ffi::c_void".to_string(),
                FfiReturn::ArcRefReturn,
            )));
        }
        return Some(map_shared_value_return(inner.trim(), false));
    }
    if let Some(inner) = ty
        .strip_prefix("Option<Arc<")
        .and_then(|rest| rest.strip_suffix(">>"))
    {
        if is_extension_point_type(inner) {
            return Some(Some((
                " -> *mut std::ffi::c_void".to_string(),
                FfiReturn::OptionArcRefReturn,
            )));
        }
        return Some(map_shared_value_return(inner.trim(), true));
    }
    // Ref<Box<TypedArray>> -> a typed array Ref handle sharing the SDK's buffer.
    if get_typed_array_ref(ty).is_some() {
        return Some(Some((
            " -> *mut std::ffi::c_void".to_string(),
            FfiReturn::ArcRefReturn,
        )));
    }
    if ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
        .is_some_and(|inner| get_typed_array_ref(inner).is_some())
    {
        return Some(Some((
            " -> *mut std::ffi::c_void".to_string(),
            FfiReturn::OptionArcRefReturn,
        )));
    }
    // XmlRecord<String, String> -> a boxed record with typed index and key reads.
    if ty == "XmlRecord<String, String>" {
        return Some(Some((
            " -> *mut std::ffi::c_void".to_string(),
            FfiReturn::StringRecordReturn,
        )));
    }
    // AccessibilityOperationOutcome<R> over a fieldless reason enum -> bool plus the reason.
    if let Some(reason) = ty
        .strip_prefix("AccessibilityOperationOutcome<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return Some(
            is_known_enum(reason.trim())
                .then(|| (" -> bool".to_string(), FfiReturn::OperationOutcomeReturn)),
        );
    }
    // MidiAccessPortsOutcome<P> -> a boxed outcome whose ports are Ref handles.
    if let Some(port) = ty
        .strip_prefix("MidiAccessPortsOutcome<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let port = format!("Ref<{}>", port.trim());
        return Some(supported_ref_inner(&port).map(|inner| {
            (
                " -> *mut std::ffi::c_void".to_string(),
                FfiReturn::PortsOutcomeReturn(qualify_type(inner)),
            )
        }));
    }
    // Vec<Vec<T>> -> boxed nested lists of scalars.
    if let Some(inner) = ty
        .strip_prefix("Vec<Vec<")
        .and_then(|rest| rest.strip_suffix(">>"))
    {
        let inner = inner.trim();
        return Some(is_scalar(inner).then(|| {
            (
                " -> *mut std::ffi::c_void".to_string(),
                FfiReturn::NestedVecReturn(inner.to_string()),
            )
        }));
    }
    // [T; N] of owned structs -> N boxed handles written to `out_values`.
    if let Some((element, _length)) = ty
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .and_then(|inner| inner.split_once(';'))
    {
        let element = element.trim();
        if is_scalar(element) {
            return None;
        }
        // Each canonical element is wrapped into its own fresh shared handle.
        if is_canonical_ref_carrier(element) {
            return Some(Some((
                String::new(),
                FfiReturn::ArrayOutReturn(format!("flight_sdk::Ref<{}>", qualify_type(element))),
            )));
        }
        return Some(is_plain_struct_type(element).then(|| {
            (
                String::new(),
                FfiReturn::ArrayOutReturn(qualify_type(element)),
            )
        }));
    }
    None
}

// The typed arrays with a shared-buffer Ref handle family, as (alias, scalar).
const TYPED_ARRAY_REFS: &[(&str, &str)] = &[("Float32Array", "f32"), ("Uint8Array", "u8")];

// `Ref<Box<Uint8Array>>` or `Ref<Box<[u8]>>` -> ("Uint8Array", "u8").
fn get_typed_array_ref(ty: &str) -> Option<(&'static str, &'static str)> {
    let inner = ty
        .trim()
        .strip_prefix("Ref<Box<")?
        .strip_suffix(">>")?
        .trim();
    TYPED_ARRAY_REFS
        .iter()
        .find(|(alias, scalar)| inner == *alias || inner == format!("[{scalar}]"))
        .copied()
}

// A typed array Ref handle is a boxed `Ref<Box<[T]>>` that shares the SDK's buffer: writes through
// it are visible to every holder, and each handle is released once by its own free. `_read` and
// `_write` copy up to `count` elements from `offset` and return how many they copied; `_length` and
// the copies read 0 from NULL. Concurrent access is synchronized by the Ref's lock.
fn generate_typed_array_ref_support() -> String {
    let mut output = String::new();
    for (alias, scalar) in TYPED_ARRAY_REFS {
        let slug = to_snake_case(alias);
        let handle = format!("flight_sdk::Ref<Box<[{scalar}]>>");
        let owned = ownership_doc("owned-return", &format!("flight_free_{slug}_ref"), &handle);
        write!(
            output,
            "{owned}#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_create_{slug}_ref(values: *const {scalar}, count: usize) -> *mut std::ffi::c_void {{\n    let values: Box<[{scalar}]> = unsafe {{ ffi_slice_from_raw_parts(values, count) }}.into();\n    let handle: {handle} = std::sync::Arc::new(std::sync::RwLock::new(values));\n    return Box::into_raw(Box::new(handle)) as *mut std::ffi::c_void;\n}}\n\
             #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_free_{slug}_ref(handle: *mut {handle}) {{\n    if !handle.is_null() {{ unsafe {{ drop(Box::from_raw(handle)); }} }}\n}}\n\
             #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_get_{slug}_ref_length(handle: *const std::ffi::c_void) -> usize {{\n    if handle.is_null() {{ return 0; }}\n    return unsafe {{ &*(handle as *const {handle}) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner).len();\n}}\n\
             #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_read_{slug}_ref(handle: *const std::ffi::c_void, offset: usize, out: *mut {scalar}, count: usize) -> usize {{\n    if handle.is_null() || out.is_null() {{ return 0; }}\n    let values = unsafe {{ &*(handle as *const {handle}) }}.read().unwrap_or_else(std::sync::PoisonError::into_inner);\n    let source = values.get(offset..).unwrap_or(&[]);\n    let copied = source.len().min(count);\n    unsafe {{ std::ptr::copy_nonoverlapping(source.as_ptr(), out, copied) }};\n    return copied;\n}}\n\
             #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn flight_write_{slug}_ref(handle: *const std::ffi::c_void, offset: usize, values: *const {scalar}, count: usize) -> usize {{\n    if handle.is_null() || values.is_null() {{ return 0; }}\n    let mut target = unsafe {{ &*(handle as *const {handle}) }}.write().unwrap_or_else(std::sync::PoisonError::into_inner);\n    let Some(target) = target.get_mut(offset..) else {{ return 0; }};\n    let copied = target.len().min(count);\n    unsafe {{ std::ptr::copy_nonoverlapping(values, target.as_mut_ptr(), copied) }};\n    return copied;\n}}\n"
        )
        .unwrap();
    }
    output
}

// A named, non-generic SDK struct that an `&T` / `*const T` carrier can point at directly.
fn is_plain_struct_type(ty: &str) -> bool {
    !ty.is_empty()
        && ty != "str"
        && !is_scalar(ty)
        && !is_known_enum(ty)
        && !ty.starts_with('&')
        && !ty.starts_with('[')
        && !is_ffi_incompatible(ty)
        && !is_extension_point_type(ty)
}

// Generic slice carriers for parameters. Every element pointer is borrowed for the call only.
fn map_generic_carrier_param(name: &str, ty: &str) -> Option<Option<MappedParam>> {
    // An exact mutable collector -> its registered caller-owned handle. Without a live handle the
    // wrapper returns its empty value and never calls the SDK.
    if let Some((_, handle, slug, _)) = REGISTERED_HANDLES
        .iter()
        .find(|(param_ty, ..)| *param_ty == ty)
    {
        let clean = get_binding_name(name);
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), format!("*mut {handle}"))],
            bindings: vec![format!(
                "    let Some(values_{clean}) = (unsafe {{ ffi_{slug}_values({name}) }}) else {{ return Default::default(); }};"
            )],
            call_expr: format!("values_{clean}"),
        }));
    }
    // Ref<Box<TypedArray>> by value -> a typed array Ref handle, cloned for the call.
    if let Some((_, scalar)) = get_typed_array_ref(ty) {
        return Some(mapped_single(
            name,
            "*const std::ffi::c_void",
            format!("unsafe {{ (*({name} as *const flight_sdk::Ref<Box<[{scalar}]>>)).clone() }}"),
        ));
    }
    let inner = ty.strip_prefix("&[")?.strip_suffix(']')?.trim();
    // &[Ref<Box<TypedArray>>] -> an array of typed array Ref handles, each cloned for the call.
    if let Some((_, scalar)) = get_typed_array_ref(inner) {
        let ptr_name = format!("{name}_ptr");
        let len_name = format!("{name}_len");
        let binding = format!("{}_refs", name.trim_start_matches('_'));
        let element_ty = format!("flight_sdk::Ref<Box<[{scalar}]>>");
        return Some(Some(MappedParam {
            ffi_params: vec![
                (
                    ptr_name.clone(),
                    "*const *const std::ffi::c_void".to_string(),
                ),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: vec![
                format!(
                    "    assert!(!{ptr_name}.is_null() || {len_name} == 0, \"null Ref slice must have length zero\");"
                ),
                format!(
                    "    let {binding}_handles: &[*const std::ffi::c_void] = unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }};"
                ),
                format!(
                    "    let {binding}: Vec<{element_ty}> = {binding}_handles.iter().map(|handle| {{ assert!(!(*handle).is_null(), \"Ref slice contains a null handle\"); unsafe {{ &*(*handle as *const {element_ty}) }}.clone() }}).collect();"
                ),
            ],
            call_expr: format!("&{binding}"),
        }));
    }
    let ptr_name = format!("{name}_ptr");
    let len_name = format!("{name}_len");
    let binding = format!("{}_items", name.trim_start_matches('_'));
    let null_check = format!(
        "    assert!(!{ptr_name}.is_null() || {len_name} == 0, \"null array must have length zero\");"
    );
    let pointers = |element_ptr: &str| {
        format!(
            "    let {binding}_ptrs: &[*const {element_ptr}] = unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }};"
        )
    };

    // &[Vec<T>] of scalars -> (lists, lengths, count), copied into owned lists for the call.
    if let Some(element) = inner
        .strip_prefix("Vec<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let element = element.trim();
        if !is_scalar(element) {
            return Some(None);
        }
        let lengths_name = format!("{name}_lengths");
        return Some(Some(MappedParam {
            ffi_params: vec![
                (
                    ptr_name.clone(),
                    "*const *const std::ffi::c_void".to_string(),
                ),
                (lengths_name.clone(), "*const usize".to_string()),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: vec![
                format!(
                    "    assert!((!{ptr_name}.is_null() && !{lengths_name}.is_null()) || {len_name} == 0, \"null list array must have length zero\");"
                ),
                pointers("std::ffi::c_void"),
                format!(
                    "    let {binding}_lengths: &[usize] = unsafe {{ ffi_slice_from_raw_parts({lengths_name}, {len_name}) }};"
                ),
                format!(
                    "    let {binding}: Vec<Vec<{element}>> = {binding}_ptrs.iter().zip({binding}_lengths).map(|(list, length)| unsafe {{ ffi_slice_from_raw_parts(*list as *const {element}, *length) }}.to_vec()).collect();"
                ),
            ],
            call_expr: format!("&{binding}"),
        }));
    }

    // &[(&str, &str)] -> parallel key and value C string arrays sharing one count.
    if inner == "(&str, &str)" {
        let keys_name = format!("{name}_keys");
        let values_name = format!("{name}_values");
        return Some(Some(MappedParam {
            ffi_params: vec![
                (
                    keys_name.clone(),
                    "*const *const std::ffi::c_char".to_string(),
                ),
                (
                    values_name.clone(),
                    "*const *const std::ffi::c_char".to_string(),
                ),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: vec![
                format!(
                    "    assert!((!{keys_name}.is_null() && !{values_name}.is_null()) || {len_name} == 0, \"null string pair arrays must have length zero\");"
                ),
                format!(
                    "    let {binding}_keys: &[*const std::ffi::c_char] = unsafe {{ ffi_slice_from_raw_parts({keys_name}, {len_name}) }};"
                ),
                format!(
                    "    let {binding}_values: &[*const std::ffi::c_char] = unsafe {{ ffi_slice_from_raw_parts({values_name}, {len_name}) }};"
                ),
                format!(
                    "    let {binding}: Vec<(&str, &str)> = {binding}_keys.iter().zip({binding}_values).map(|(key, value)| {{ assert!(!(*key).is_null() && !(*value).is_null(), \"string pair arrays contain a null pointer\"); (unsafe {{ std::ffi::CStr::from_ptr(*key) }}.to_str().unwrap_or(\"\"), unsafe {{ std::ffi::CStr::from_ptr(*value) }}.to_str().unwrap_or(\"\")) }}).collect();"
                ),
            ],
            call_expr: format!("&{binding}"),
        }));
    }

    let element = inner.strip_prefix('&')?.trim();
    // &[&[T; N]] of scalars -> an array of fixed-array pointers.
    let (element_ty, element_ptr) = if let Some((scalar, length)) = element
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .and_then(|array| array.split_once(';'))
    {
        let scalar = scalar.trim();
        if !is_scalar(scalar) {
            return Some(None);
        }
        (
            format!("[{scalar}; {}]", length.trim()),
            "std::ffi::c_void".to_string(),
        )
    } else if is_plain_struct_type(element) || qualify_opaque_type(element).is_some() {
        // &[&T] -> an array of struct pointers.
        (
            qualify_opaque_type(element).unwrap(),
            "std::ffi::c_void".to_string(),
        )
    } else {
        return Some(None);
    };
    Some(Some(MappedParam {
        ffi_params: vec![
            (ptr_name.clone(), format!("*const *const {element_ptr}")),
            (len_name.clone(), "usize".to_string()),
        ],
        bindings: vec![
            null_check,
            pointers(&element_ptr),
            format!(
                "    let {binding}: Vec<&{element_ty}> = {binding}_ptrs.iter().map(|item| {{ assert!(!(*item).is_null(), \"array contains a null pointer\"); unsafe {{ &*(*item as *const {element_ty}) }} }}).collect();"
            ),
        ],
        call_expr: format!("&{binding}"),
    }))
}

// The shared value's own owned carrier: a boxed struct or a boxed Vec, never a borrow, a Ref
// handle, or a dyn/closure value whose clone would be a behavior object rather than data.
fn map_shared_value_return(inner: &str, optional: bool) -> Option<(String, FfiReturn)> {
    if inner.contains("dyn ") || is_extension_point_type(inner) {
        return None;
    }
    let value_ty = if optional {
        format!("Option<{inner}>")
    } else {
        inner.to_string()
    };
    let (decl, value) = map_return_to_ffi(&value_ty)?;
    let owned = if optional {
        matches!(
            value,
            FfiReturn::OptionBoxReturn | FfiReturn::OptionVecReturn(_)
        )
    } else {
        matches!(value, FfiReturn::BoxReturn | FfiReturn::VecReturn(_))
    };
    if !owned {
        return None;
    }
    Some((decl, FfiReturn::SharedClone(Box::new(value))))
}

fn get_shared_value_type(ty: &str) -> Option<String> {
    let resolved = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    if let Some(inner) = resolved
        .strip_prefix("Option<Arc<")
        .and_then(|rest| rest.strip_suffix(">>"))
    {
        return Some(format!("Option<{}>", inner.trim()));
    }
    let inner = resolved.strip_prefix("Arc<")?.strip_suffix('>')?;
    Some(inner.trim().to_string())
}

fn is_extension_point_type(ty: &str) -> bool {
    EXTENSION_POINT_TYPES.iter().any(|extension| {
        ty.split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == *extension)
    })
}

fn is_tuple(ty: &str) -> bool {
    ty.starts_with('(') && ty.ends_with(')')
}

fn scalar_tuple_elements(ty: &str) -> Option<Vec<String>> {
    if !is_tuple(ty) {
        return None;
    }
    let elements: Vec<String> = ty[1..ty.len() - 1]
        .split(',')
        .map(str::trim)
        .filter(|element| !element.is_empty())
        .map(str::to_string)
        .collect();
    if elements.len() < 2 || elements.iter().any(|element| !is_scalar(element)) {
        return None;
    }
    Some(elements)
}

fn supported_ref_inner(ty: &str) -> Option<&str> {
    let inner = ty.strip_prefix("Ref<")?.strip_suffix('>')?.trim();
    if let Some(trait_name) = inner.strip_prefix("dyn ") {
        let trait_name = trait_name.rsplit("::").next().unwrap_or(trait_name);
        if DYN_OPAQUE_TRAITS
            .iter()
            .any(|(known, _)| *known == trait_name)
            || DYN_MONO_TRAITS
                .iter()
                .any(|(known, _)| *known == trait_name)
        {
            return Some(inner);
        }
        return None;
    }
    if inner.contains('<') || inner.contains("::") {
        return None;
    }
    Some(inner)
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct VecRefHandleSpec {
    slug: String,
    inner_ty: String,
    tag: u64,
}

const VEC_REF_ALIAS_INNERS: &[(&str, &str)] = &[
    ("EffectRef", "Ref<dyn Effect>"),
    ("SwfAdjustmentRef", "Ref<dyn Adjustment>"),
];

fn vec_ref_handle_spec(ty: &str) -> Option<VecRefHandleSpec> {
    let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let inner = ty.strip_prefix("&mut Vec<")?.strip_suffix('>')?.trim();
    let inner = VEC_REF_ALIAS_INNERS
        .iter()
        .find_map(|(alias, resolved)| (*alias == inner).then_some(*resolved))
        .unwrap_or(inner);
    let ref_inner = supported_ref_inner(inner)?;
    let (dyn_prefix, bare_inner) = match ref_inner.strip_prefix("dyn ") {
        Some(inner) => ("dyn_", inner),
        None => ("", ref_inner),
    };
    let bare_inner = bare_inner.rsplit("::").next().unwrap_or(bare_inner);
    let slug = format!("{dyn_prefix}{}", to_snake_case(bare_inner));
    let inner_ty = qualify_type(ref_inner);
    let tag = inner_ty
        .as_bytes()
        .iter()
        .fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        });
    Some(VecRefHandleSpec {
        slug,
        inner_ty,
        tag,
    })
}

fn collect_vec_ref_handle_specs(func: &ParsedFn, specs: &mut BTreeSet<VecRefHandleSpec>) {
    specs.extend(
        func.params
            .iter()
            .filter_map(|param| vec_ref_handle_spec(&param.ty)),
    );
}

// One owned `Vec<T>` handle family: `FfiVecHandle<T>` with its create/push/len/get/free, tagged by
// the element type so a handle of another family is refused before its values are read. Most
// elements are plain values; ShapeCommandToken is deliberately opaque and read-only to C.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct VecHandleSpec {
    slug: String,
    elem_ty: String,
    tag: u64,
    // C exchanges a known enum as a checked u32 discriminant, never as a pointer that could
    // materialize an invalid Rust enum or mutate enum storage behind a shared borrow.
    enum_discriminant: bool,
    // Whether C can push a copy: only admitted, C-supplyable Clone elements get
    // flight_vec_<slug>_push.
    clone: bool,
}

// How a consumer parameter holds a plain `Vec<T>` handle's values.
#[derive(Clone, Copy, PartialEq)]
enum VecHandleShape {
    MutVec,
    OptionMutVec,
    Vec,
    Slice,
    MutSlice,
    OptionSlice,
}

// The element types the tagged `Vec<T>` handle family serves: the picking, binpack, shortcut,
// textbidi, text-selection and video list consumers, the statechart authoring records, the `i32` id
// lists spatial queries and timeline frame scripts fill, opaque ShapeCommandToken snapshots
// produced by shape nodes, and the caller-owned ParticleObject pools the particle simulation spawns
// into and updates in place.
// Every consumer of one of these elements takes its handle, so each element type has one C
// representation; other element types keep their existing lowering. The u32 family carries mesh
// position-group outputs without exposing a raw Vec<u32> across the boundary.
const VEC_HANDLE_ELEMENTS: &[&str] = &[
    "AnimationTrackValidationDiagnostic",
    "BidiRun",
    "CffIndexEntry",
    "ColladaElementCount",
    "ColladaIndexEntry",
    "ColorKeyframe",
    "CurveKeyframe",
    "ImageResourceReference",
    "LogEntry",
    "PackableRectangle",
    "ParticleCollider",
    "ParticleForce",
    "ParticleObject",
    "RivePathRecord",
    "RiveWeightedPoint",
    "SceneCoverageEntry",
    "Scene3DHit",
    "Scene3DDocumentMaterial",
    "ShapeCommandToken",
    "ShortcutModifier",
    "SfntFontTable",
    "StatechartCondition",
    "StatechartInput",
    "StatechartRegion",
    "StatechartState",
    "StatechartTransition",
    "TextFormatRange",
    "TextSelectionRectangle",
    "TextSegment",
    "ThreeDsChunkCount",
    "ThreeDsPivotEntry",
    "UnpackedRectangleExplanation",
    "VideoResourceUrl",
    "i32",
    "u32",
    "u8",
    "usize",
];

// The tagged `Vec<T>` handle family a parameter consumes and how: a `&mut Vec<T>`,
// `Option<&mut Vec<T>>` or `&Vec<T>`, or a `&[T]`, `&mut [T]` or `Option<&[T]>` of a non-scalar
// element (scalar slices keep their native pointer and length), when the element resolves to a
// VEC_HANDLE_ELEMENTS type. An admitted element whose ownership the family cannot carry stops
// generation with the refusal.
fn vec_handle_param_spec(ty: &str) -> Option<(VecHandleShape, VecHandleSpec)> {
    let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    if vec_ref_handle_spec(&ty).is_some() {
        return None;
    }
    let vec = [
        ("Option<&mut Vec<", VecHandleShape::OptionMutVec),
        ("&mut Vec<", VecHandleShape::MutVec),
        ("&Vec<", VecHandleShape::Vec),
    ]
    .into_iter()
    .find_map(|(prefix, shape)| {
        let rest = ty.strip_prefix(prefix)?;
        let inner = if shape == VecHandleShape::OptionMutVec {
            rest.strip_suffix(">>")?
        } else {
            rest.strip_suffix('>')?
        };
        return Some((shape, inner.trim()));
    });
    let (shape, inner) = match vec {
        Some(found) => found,
        None => {
            let (shape, inner) = [
                ("&mut [", VecHandleShape::MutSlice),
                ("Option<&[", VecHandleShape::OptionSlice),
                ("&[", VecHandleShape::Slice),
            ]
            .into_iter()
            .find_map(|(prefix, shape)| {
                let rest = ty.strip_prefix(prefix)?;
                let rest = if shape == VecHandleShape::OptionSlice {
                    rest.strip_suffix('>')?
                } else {
                    rest
                };
                return Some((shape, rest.strip_suffix(']')?.trim()));
            })?;
            if is_scalar(inner) {
                return None;
            }
            (shape, inner)
        }
    };
    let resolved = resolve_vec_element_alias(inner).ok()?;
    let bare = resolved.rsplit("::").next().unwrap_or(&resolved);
    if !VEC_HANDLE_ELEMENTS.contains(&bare) {
        return None;
    }
    let spec = vec_handle_element(inner)
        .unwrap_or_else(|reason| panic!("VEC_HANDLE_ELEMENTS admits {inner}, but the plain Vec<T> handle family refuses it: {reason}"));
    return Some((shape, spec));
}

// A supported element, classified by what its alias resolves to so one Rust type has one handle
// family: a scalar, a known enum, an SDK value type with no generic, borrowed, shared or string
// ownership of its own, or the explicitly opaque ShapeCommandToken snapshot element. Anything else
// is refused with the reason.
fn vec_handle_element(inner: &str) -> Result<VecHandleSpec, String> {
    let resolved = resolve_vec_element_alias(inner)?;
    let resolved = resolved.as_str();
    let bare = resolved.rsplit("::").next().unwrap_or(resolved);
    let opaque_snapshot = bare == "ShapeCommandToken";
    let plain = is_scalar(resolved) || is_known_enum(resolved);
    if !plain && !opaque_snapshot {
        if matches!(resolved, "String" | "str") {
            return Err(format!("{inner} elements own text C cannot hold by value"));
        }
        if resolved.starts_with("Ref<")
            || resolved.starts_with("Arc<")
            || CANONICAL_REF_CARRIERS.contains(&bare)
        {
            return Err(format!(
                "{inner} elements are shared handles, not plain values"
            ));
        }
        if resolved.contains(|c: char| return matches!(c, '<' | '&' | '[' | '('))
            || resolved.starts_with("dyn ")
        {
            return Err(format!(
                "{inner} elements carry generic, borrowed or trait ownership"
            ));
        }
        if is_ffi_incompatible(resolved) {
            return Err(format!("{inner} elements have no C carrier"));
        }
    }
    let elem_ty = qualify_type(resolved);
    let slug = to_snake_case(bare);
    // C cannot construct or lay out the mixed ShapeCommandToken union. Populated handles come only
    // from SDK producers, and omitting push keeps every borrowed token read-only to the caller.
    let clone = !opaque_snapshot
        && (plain
            || CLONE_TYPES
                .get()
                .is_some_and(|types| return types.contains(bare)));
    let tag = get_vec_handle_tag(&elem_ty);
    return Ok(VecHandleSpec {
        slug,
        elem_ty,
        tag,
        enum_discriminant: is_known_enum(resolved),
        clone,
    });
}

// An element type with every `pub type` alias followed to its target, so `SpatialObjectId` is
// `u32` and `ModifierKind` is `String`. A generic alias, or a name whose definitions disagree, is
// refused: the generator does not guess which type a C caller would be holding.
fn resolve_vec_element_alias(inner: &str) -> Result<String, String> {
    let mut resolved = strip_crate_paths(&resolve_type_alias(inner))
        .trim()
        .to_string();
    for _ in 0..8 {
        if resolved.contains('<') || is_scalar(&resolved) {
            break;
        }
        let bare = resolved
            .rsplit("::")
            .next()
            .unwrap_or(&resolved)
            .to_string();
        let Some(definitions) = TYPE_DEFINITIONS
            .get()
            .and_then(|types| return types.get(&bare))
        else {
            break;
        };
        let targets: BTreeSet<Option<&str>> = definitions
            .iter()
            .map(|(_, definition)| match definition {
                TypeDefinition::Alias(target) => Some(target.as_str()),
                TypeDefinition::Nominal { .. } => None,
                TypeDefinition::GenericAlias => Some(""),
            })
            .collect();
        match targets.into_iter().collect::<Vec<_>>().as_slice() {
            [None] => break,
            [Some("")] => return Err(format!("{inner} elements are a generic alias")),
            [Some(target)] => {
                resolved = strip_crate_paths(&resolve_type_alias(target))
                    .trim()
                    .to_string();
            }
            _ => return Err(format!("{inner} names several different types")),
        }
    }
    return Ok(resolved);
}

fn collect_vec_handle_specs(func: &ParsedFn, specs: &mut BTreeSet<VecHandleSpec>) {
    specs.extend(
        func.params
            .iter()
            .filter_map(|param| return vec_handle_param_spec(&param.ty))
            .map(|(_, spec)| return spec),
    );
}

// Every VEC_HANDLE_ELEMENTS type is served by a generated consumer, so the allowlist names no
// dead family, and each family has its own tag.
fn validate_required_vec_handle_specs(specs: &BTreeSet<VecHandleSpec>) {
    let served: BTreeSet<&str> = specs
        .iter()
        .map(|spec| return spec.elem_ty.rsplit("::").next().unwrap_or(&spec.elem_ty))
        .collect();
    let admitted: BTreeSet<&str> = VEC_HANDLE_ELEMENTS.iter().copied().collect();
    assert_eq!(
        served, admitted,
        "plain Vec<T> handle families must be exactly VEC_HANDLE_ELEMENTS"
    );
    let tags: BTreeSet<_> = specs.iter().map(|spec| return spec.tag).collect();
    assert_eq!(
        tags.len(),
        specs.len(),
        "plain Vec<T> handle tags must be unique"
    );
}

// The FNV-1a tag that tells one `Vec<T>` handle family from another.
fn get_vec_handle_tag(elem_ty: &str) -> u64 {
    return format!("vec:{elem_ty}").as_bytes().iter().fold(
        0xcbf29ce484222325_u64,
        |hash, byte| {
            return (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
        },
    );
}

// The text list family: `FfiVecHandle<String>` for the `&mut Vec<String>` / `&Vec<String>`
// parameters SDK collectors fill. Text cannot be lent by value, so `get` returns an owned copy and
// `push` copies the caller's UTF-8. NULL and other-family handles are refused like every family's.
const TEXT_VEC_HANDLE_SYMBOLS: &[&str] = &[
    "flight_vec_string_create",
    "flight_vec_string_free",
    "flight_vec_string_get",
    "flight_vec_string_len",
    "flight_vec_string_push",
];

fn generate_text_vec_handle_support() -> String {
    let tag = get_vec_handle_tag("String");
    let owned = ownership_doc(
        "owned-return",
        "flight_vec_string_free",
        "FfiVecHandle<String>",
    );
    let owned_text = ownership_doc("owned-return", "flight_free_string", "std::ffi::c_char");
    return format!(
        r#"unsafe fn ffi_vec_string_values<'a>(handle: *mut FfiVecHandle<String>) -> Option<&'a mut Vec<String>> {{
    if handle.is_null() || unsafe {{ (*handle).tag }} != {tag} {{ return None; }}
    return Some(unsafe {{ &mut (*handle).values }});
}}
unsafe fn ffi_vec_string_values_ref<'a>(handle: *const FfiVecHandle<String>) -> Option<&'a Vec<String>> {{
    if handle.is_null() || unsafe {{ (*handle).tag }} != {tag} {{ return None; }}
    return Some(unsafe {{ &(*handle).values }});
}}
#[doc = "flight-ffi contract|Creates an empty caller-owned text list; release it with flight_vec_string_free."]
{owned}#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_string_create() -> *mut FfiVecHandle<String> {{
    return Box::into_raw(Box::new(FfiVecHandle {{ tag: {tag}, values: Vec::new() }}));
}}
#[doc = "flight-ffi contract|Appends a copy of the UTF-8 text. Returns false for NULL or invalid UTF-8 text, or a NULL or other-family handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_string_push(handle: *mut FfiVecHandle<String>, text: *const std::ffi::c_char) -> bool {{
    let Some(text) = (unsafe {{ ffi_c_str(text) }}).map(str::to_string) else {{ return false; }};
    let Some(values) = (unsafe {{ ffi_vec_string_values(handle) }}) else {{ return false; }};
    values.push(text);
    return true;
}}
#[doc = "flight-ffi contract|The number of texts; 0 for a NULL or other-family handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_string_len(handle: *const FfiVecHandle<String>) -> usize {{
    return unsafe {{ ffi_vec_string_values_ref(handle) }}.map_or(0, Vec::len);
}}
#[doc = "flight-ffi contract|An owned copy of the text at index, released with flight_free_string; NULL past the end, for text with an interior NUL C cannot represent, or for a NULL or other-family handle."]
{owned_text}#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_string_get(handle: *const FfiVecHandle<String>, index: usize) -> *mut std::ffi::c_char {{
    return match unsafe {{ ffi_vec_string_values_ref(handle) }}.and_then(|values| return values.get(index)) {{
        Some(text) => std::ffi::CString::new(text.as_str()).map_or(std::ptr::null_mut(), std::ffi::CString::into_raw),
        None => std::ptr::null_mut(),
    }};
}}
#[doc = "flight-ffi contract|Releases a handle from flight_vec_string_create. NULL and other-family handles are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_string_free(handle: *mut FfiVecHandle<String>) {{
    if unsafe {{ ffi_vec_string_values(handle) }}.is_none() {{ return; }}
    unsafe {{ drop(Box::from_raw(handle)); }}
}}
"#
    );
}

fn generate_vec_handle_support(specs: &BTreeSet<VecHandleSpec>) -> String {
    if specs.is_empty() {
        return String::new();
    }
    let mut output = String::from(
        "// Exact, tagged handle families for caller-owned Vec<T> values. A consumer of a\n\
         // `&mut Vec<T>`, `&Vec<T>` or `&[T]` takes the same handle; a NULL handle or one of another\n\
         // family returns the consumer's failure value before any value is read.\n\
         #[repr(C)]\n\
         pub struct FfiVecHandle<T> {\n\
             tag: u64,\n\
             values: Vec<T>,\n\
         }\n",
    );
    for spec in specs {
        let slug = &spec.slug;
        let elem_ty = &spec.elem_ty;
        let tag = spec.tag;
        let handle_ty = format!("FfiVecHandle<{elem_ty}>");
        let owned = ownership_doc(
            "owned-return",
            &format!("flight_vec_{slug}_free"),
            &handle_ty,
        );
        let push = if spec.enum_discriminant {
            let enum_name = elem_ty.rsplit("::").next().unwrap_or(elem_ty);
            let conversion = get_enum_conversion(enum_name, "value");
            format!(
                r#"#[doc = "flight-ffi contract|Appends the checked enum discriminant. Returns false for an invalid discriminant or a NULL or other-family handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_{slug}_push(handle: *mut FfiVecHandle<{elem_ty}>, value: u32) -> bool {{
    if unsafe {{ ffi_vec_{slug}_values_ref(handle) }}.is_none() {{ return false; }}
    let Some(value) = {conversion} else {{ return false; }};
    let Some(values) = (unsafe {{ ffi_vec_{slug}_values(handle) }}) else {{ return false; }};
    values.push(value);
    return true;
}}
"#
            )
        } else if spec.clone {
            format!(
                r#"#[doc = "flight-ffi contract|Appends a copy of *value, which may be an element of this same handle. Returns false for a NULL value or a NULL or other-family handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_{slug}_push(handle: *mut FfiVecHandle<{elem_ty}>, value: *const {elem_ty}) -> bool {{
    // The value may be an element of this same handle (from _get), so it is copied through a shared
    // borrow before any mutable borrow of the values exists.
    if unsafe {{ ffi_vec_{slug}_values_ref(handle) }}.is_none() {{ return false; }}
    let Some(value) = (unsafe {{ value.as_ref() }}).cloned() else {{ return false; }};
    let Some(values) = (unsafe {{ ffi_vec_{slug}_values(handle) }}) else {{ return false; }};
    values.push(value);
    return true;
}}
"#
            )
        } else {
            String::new()
        };
        let get = if spec.enum_discriminant {
            format!(
                r#"#[doc = "flight-ffi contract|Writes the checked enum discriminant at index to out. Returns false past the end, for NULL, or for another-family handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_{slug}_get(handle: *const FfiVecHandle<{elem_ty}>, index: usize, out: *mut u32) -> bool {{
    let Some(value) = (unsafe {{ ffi_vec_{slug}_values_ref(handle) }}).and_then(|values| return values.get(index)) else {{ return false; }};
    let Some(out) = (unsafe {{ out.as_mut() }}) else {{ return false; }};
    *out = *value as u32;
    return true;
}}
"#
            )
        } else {
            let borrowed = borrowed_ownership_doc(&format!(
                "the flight_vec_{slug} handle remains alive and is not pushed to or passed to a consumer that writes it"
            ));
            format!(
                r#"#[doc = "flight-ffi contract|The value at index, borrowed; NULL past the end or for a NULL or other-family handle."]
{borrowed}#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_{slug}_get(handle: *const FfiVecHandle<{elem_ty}>, index: usize) -> *const {elem_ty} {{
    return unsafe {{ ffi_vec_{slug}_values_ref(handle) }}.and_then(|values| return values.get(index)).map_or(std::ptr::null(), std::ptr::from_ref);
}}
"#
            )
        };
        writeln!(
            output,
            r#"unsafe fn ffi_vec_{slug}_values<'a>(handle: *mut FfiVecHandle<{elem_ty}>) -> Option<&'a mut Vec<{elem_ty}>> {{
    if handle.is_null() || unsafe {{ (*handle).tag }} != {tag} {{ return None; }}
    return Some(unsafe {{ &mut (*handle).values }});
}}
unsafe fn ffi_vec_{slug}_values_ref<'a>(handle: *const FfiVecHandle<{elem_ty}>) -> Option<&'a Vec<{elem_ty}>> {{
    if handle.is_null() || unsafe {{ (*handle).tag }} != {tag} {{ return None; }}
    return Some(unsafe {{ &(*handle).values }});
}}
#[doc = "flight-ffi contract|Creates an empty caller-owned Vec<{elem_ty}> handle; release it with flight_vec_{slug}_free."]
{owned}#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_{slug}_create() -> *mut FfiVecHandle<{elem_ty}> {{
    return Box::into_raw(Box::new(FfiVecHandle {{ tag: {tag}, values: Vec::new() }}));
}}
{push}#[doc = "flight-ffi contract|The number of values; 0 for a NULL or other-family handle."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_{slug}_len(handle: *const FfiVecHandle<{elem_ty}>) -> usize {{
    return unsafe {{ ffi_vec_{slug}_values_ref(handle) }}.map_or(0, Vec::len);
}}
{get}#[doc = "flight-ffi contract|Releases a handle from flight_vec_{slug}_create. NULL and other-family handles are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_vec_{slug}_free(handle: *mut FfiVecHandle<{elem_ty}>) {{
    if unsafe {{ ffi_vec_{slug}_values(handle) }}.is_none() {{ return; }}
    unsafe {{ drop(Box::from_raw(handle)); }}
}}"#
        )
        .unwrap();
    }
    return output;
}

fn validate_required_vec_ref_handle_specs(specs: &BTreeSet<VecRefHandleSpec>) {
    let actual: BTreeSet<_> = specs
        .iter()
        .map(|spec| (spec.slug.as_str(), spec.inner_ty.as_str()))
        .collect();
    let expected: BTreeSet<_> = [
        ("app_window", "flight_sdk::AppWindow"),
        ("audio_channel", "flight_sdk::AudioChannel"),
        ("dyn_adjustment", "dyn flight_sdk::Adjustment"),
        ("dyn_effect", "dyn flight_sdk::Effect"),
        ("dyn_material3_d", "dyn flight_sdk::Material3D"),
        ("dyn_modifier", "dyn flight_sdk::Modifier"),
        ("flow_state", "flight_sdk::FlowState"),
        (
            "gltf_core_feature_handler",
            "flight_sdk::GltfCoreFeatureHandler",
        ),
        ("gltf_extension_handler", "flight_sdk::GltfExtensionHandler"),
        ("gui_dialog_entry", "flight_sdk::GuiDialogEntry"),
        ("texture", "flight_sdk::Texture"),
        ("texture_atlas_region", "flight_sdk::TextureAtlasRegion"),
        ("tray_icon", "flight_sdk::TrayIcon"),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        actual, expected,
        "generated mutable Vec<Ref<_>> handle types changed"
    );
    let tags: BTreeSet<_> = specs.iter().map(|spec| spec.tag).collect();
    assert_eq!(
        tags.len(),
        specs.len(),
        "mutable Vec<Ref<_>> handle tags must be unique"
    );
}

fn outer_generic_parts(ty: &str) -> Option<(&str, &str)> {
    let start = ty.find('<')?;
    if !ty.ends_with('>') {
        return None;
    }
    let mut depth = 0usize;
    for (index, character) in ty.char_indices().skip_while(|(index, _)| *index < start) {
        match character {
            '<' => depth += 1,
            '>' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 && index != ty.len() - 1 {
                    return None;
                }
            }
            _ => {}
        }
    }
    (depth == 0).then(|| (ty[..start].trim(), ty[start + 1..ty.len() - 1].trim()))
}

fn split_generic_arguments(arguments: &str) -> Option<Vec<&str>> {
    let mut result = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, character) in arguments.char_indices() {
        match character {
            '<' | '[' | '(' => depth += 1,
            '>' | ']' | ')' => depth = depth.checked_sub(1)?,
            ',' if depth == 0 => {
                let argument = arguments[start..index].trim();
                if argument.is_empty() {
                    return None;
                }
                result.push(argument);
                start = index + 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return None;
    }
    let argument = arguments[start..].trim();
    if argument.is_empty() {
        return None;
    }
    result.push(argument);
    Some(result)
}

// A Rust type used only behind an opaque pointer. Generic arguments still have to be exact in the
// generated Rust cast, even though C and HashLink see only `void *`.
fn qualify_opaque_type(ty: &str) -> Option<String> {
    let ty = ty.trim();
    if ty == "Detector" {
        return Some(format!(
            "std::sync::Arc<dyn Fn(&{QUALIFIER}::skeleton2d_formats::contract::JsonRecord) -> bool + Send + Sync>"
        ));
    }
    if ty == "Census" {
        return Some(format!(
            "std::sync::Arc<dyn Fn(&{QUALIFIER}::skeleton2d_formats::contract::JsonRecord) -> std::collections::HashMap<String, usize> + Send + Sync>"
        ));
    }
    if ty.is_empty()
        || ty.as_bytes().contains(&39)
        || ty.starts_with('&')
        || ty.contains("Fn(")
        || ty.contains("FnMut(")
        || ty.contains("FnOnce(")
    {
        return None;
    }
    if ty == "()" || is_scalar(ty) || ty == "String" {
        return Some(ty.to_string());
    }
    if let Some(inner) = ty.strip_prefix("dyn ") {
        let trait_name = inner.rsplit("::").next().unwrap_or(inner).trim();
        if DYN_OPAQUE_TRAITS
            .iter()
            .any(|(known, _)| *known == trait_name)
            || DYN_MONO_TRAITS
                .iter()
                .any(|(known, _)| *known == trait_name)
        {
            return Some(format!("dyn {QUALIFIER}::{trait_name}"));
        }
        return None;
    }
    if let Some(inner) = ty.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
        let (element, length) = inner.split_once(';')?;
        length.trim().parse::<usize>().ok()?;
        return Some(format!(
            "[{}; {}]",
            qualify_opaque_type(element.trim())?,
            length.trim()
        ));
    }
    if let Some((outer, arguments)) = outer_generic_parts(ty) {
        let outer = outer.rsplit("::").next().unwrap_or(outer);
        let arguments = split_generic_arguments(arguments)?
            .into_iter()
            .map(qualify_opaque_type)
            .collect::<Option<Vec<_>>>()?;
        let expected_arguments = match outer {
            "Vec" | "Option" | "Box" | "Arc" | "Ref" | "Signal" | "SignalSlot" | "Tween"
            | "Record" | "HashSet" => 1,
            "HashMap" => 2,
            _ => arguments.len(),
        };
        if arguments.len() != expected_arguments {
            return None;
        }
        let qualified_outer = match outer {
            "Vec" | "Option" | "Box" => outer.to_string(),
            "Arc" => "std::sync::Arc".to_string(),
            "HashMap" => "std::collections::HashMap".to_string(),
            "HashSet" => "std::collections::HashSet".to_string(),
            _ => format!("{QUALIFIER}::{outer}"),
        };
        return Some(format!("{qualified_outer}<{}>", arguments.join(", ")));
    }
    if ty.contains('<') || ty.contains('>') || ty.starts_with('(') || ty == "str" {
        return None;
    }
    let name = ty.rsplit("::").next().unwrap_or(ty);
    if name == "Value" {
        return Some("serde_json::Value".to_string());
    }
    if let Some((_, module)) = CONTRACT_LANE_ENUMS.iter().find(|(known, _)| *known == name) {
        return Some(format!("{QUALIFIER}::{module}::contract::{name}"));
    }
    if let Some((_, module)) = CONTRACT_LANE_TYPES.iter().find(|(known, _)| *known == name) {
        return Some(format!("{QUALIFIER}::{module}::contract::{name}"));
    }
    if let Some(module) = CONTRACT_ONLY_TYPE_MODULES
        .get()
        .and_then(|modules| modules.get(name))
    {
        return Some(format!("{QUALIFIER}::{module}::contract::{name}"));
    }
    (!name.is_empty()).then(|| format!("{QUALIFIER}::{name}"))
}

fn qualify_type(ty: &str) -> String {
    if let Some(qualified) = qualify_opaque_type(ty) {
        return qualified;
    }
    if let Some((_, module)) = CONTRACT_LANE_ENUMS.iter().find(|(name, _)| *name == ty) {
        return format!("{QUALIFIER}::{module}::contract::{ty}");
    }
    if is_scalar(ty) || ty.starts_with('[') || ty.starts_with('(') || ty == "String" {
        ty.to_string()
    } else if let Some(inner) = ty.strip_prefix("dyn ") {
        format!("dyn {QUALIFIER}::{inner}")
    } else {
        format!("{QUALIFIER}::{ty}")
    }
}

// Records every type name a file defines: a scalar alias with its scalar, and a struct, an enum or
// any other alias with a non-scalar marker, so a shared name resolves to nothing.
fn collect_scalar_alias_definitions(file: &syn::File, out: &mut BTreeMap<String, Vec<String>>) {
    for item in &file.items {
        let (name, definition) = match item {
            syn::Item::Struct(item) => (item.ident.to_string(), String::new()),
            syn::Item::Enum(item) => (item.ident.to_string(), String::new()),
            syn::Item::Type(item) => {
                let scalar = match item.ty.as_ref() {
                    syn::Type::Path(ty)
                        if matches!(item.vis, syn::Visibility::Public(_))
                            && item.generics.params.is_empty()
                            && ty.qself.is_none() =>
                    {
                        ty.path.get_ident().map(|ident| ident.to_string())
                    }
                    _ => None,
                };
                (item.ident.to_string(), scalar.unwrap_or_default())
            }
            _ => continue,
        };
        out.entry(name).or_default().push(definition);
    }
}

fn resolve_type_alias(ty: &str) -> String {
    // Aliases match by bare name, so `&flight_entity::Uint8Array` must lose its path first or it
    // falls through to an opaque pointer to an unsized slice.
    let mut unqualified = strip_crate_paths(ty);
    // RenderTexture is a Texture2D with a render-target source. Both pool leases and the
    // standalone constructor use the existing canonical Texture2D handle at the ABI.
    if unqualified.contains("RenderTexture") {
        unqualified = replace_type_parameter(&unqualified, "RenderTexture", "Texture2D");
    }
    // `NonEntityCreateResult<T>` is `pub type NonEntityCreateResult<T> = T`: an identity alias
    // that only documents a non-Entity `create*` result, so the ABI sees `T` itself.
    while let Some(inner) = unqualified
        .strip_prefix("NonEntityCreateResult<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        unqualified = inner.trim().to_string();
    }
    if let Some(aliases) = SCALAR_ALIASES.get() {
        for (alias, scalar) in aliases {
            if unqualified.contains(alias.as_str()) {
                unqualified = replace_type_parameter(&unqualified, alias, scalar);
            }
        }
    }
    let ty = unqualified.as_str();
    if let Some(resolved) = CALLBACK_ALIASES
        .get()
        .and_then(|aliases| callback_alias::resolve_callback_alias(ty, aliases))
    {
        return resolved;
    }
    let slice_aliases: &[(&str, &str)] = &[
        ("Uint8Array", "[u8]"),
        ("Int8Array", "[i8]"),
        ("Uint16Array", "[u16]"),
        ("Int16Array", "[i16]"),
        ("Uint32Array", "[u32]"),
        ("Int32Array", "[i32]"),
        ("Float32Array", "[f32]"),
        ("Float64Array", "[f64]"),
    ];
    for &(alias, resolved) in slice_aliases {
        if let Some(rest) = ty.strip_prefix("Option<&mut ") {
            if let Some(inner) = rest.strip_suffix('>') {
                if inner.trim() == alias {
                    return format!("Option<&mut {resolved}>");
                }
            }
        }
        if let Some(rest) = ty.strip_prefix("Option<&") {
            if let Some(inner) = rest.strip_suffix('>') {
                if inner.trim() == alias {
                    return format!("Option<&{resolved}>");
                }
            }
        }
        if let Some(rest) = ty.strip_prefix("&mut ") {
            if rest.trim() == alias {
                return format!("&mut {resolved}");
            }
        }
        if let Some(rest) = ty.strip_prefix('&') {
            if rest.trim() == alias {
                return format!("&{resolved}");
            }
        }
    }

    for &(alias, resolved) in slice_aliases {
        if let Some(rest) = ty.strip_prefix("Box<") {
            if let Some(inner) = rest.strip_suffix('>') {
                if inner.trim() == alias {
                    return format!("Box<{resolved}>");
                }
            }
        }
        if let Some(rest) = ty.strip_prefix("Option<Box<") {
            if let Some(inner) = rest.strip_suffix(">>") {
                if inner.trim() == alias {
                    return format!("Option<Box<{resolved}>>");
                }
            }
        }
    }

    let like_aliases: &[(&str, &str)] = &[("Scene3DLightsLike", "Scene3DLights")];
    for &(alias, resolved) in like_aliases {
        if let Some(rest) = ty.strip_prefix("&mut ") {
            if rest.trim() == alias {
                return format!("&mut {resolved}");
            }
        }
        if let Some(rest) = ty.strip_prefix('&') {
            if rest.trim() == alias {
                return format!("&{resolved}");
            }
        }
    }

    let clock_alias = "Arc<dyn Fn() -> f64 + Send + Sync>";
    let aliases: &[(&str, &str)] = &[
        ("Physics2DAbiObjectId", "u32"),
        ("Physics3DAbiObjectId", "u32"),
        ("Physics2DAbiWorldHandle", "u32"),
        ("Physics3DAbiWorldHandle", "u32"),
        ("SpatialObjectId", "i32"),
        ("SourceId", "u64"),
        ("Kind", "String"),
        ("NetMethod", "String"),
        ("AnimationPlayerRef", "Ref<AnimationPlayer>"),
        ("AnimationStateMachineRef", "Ref<AnimationStateMachine>"),
        ("CameraGuardStateRef", "Ref<CameraGuardState>"),
        ("AnimationBlendTreeRef", "Ref<AnimationBlendTree>"),
        ("DebugStateRef", "Ref<DebugState>"),
        ("FlowGuardStateRef", "Ref<FlowGuardState>"),
        ("InteractionInputSource", "Ref<InputManager>"),
        ("LogStateRef", "Ref<LogState>"),
        ("Node2DRef", "Ref<dyn Node2D>"),
        ("Node3DRef", "Ref<dyn Node3D>"),
        ("NodeRef", "Ref<dyn Node>"),
        ("Physics2DContactRef", "Ref<Physics2DContact>"),
        ("RigidBody3DRef", "Ref<RigidBody3D>"),
        (
            "Scene2DResourceFailureGuardStateRef",
            "Ref<Scene2DResourceFailureGuardState>",
        ),
        ("ShapeBoundsStateRef", "Ref<ShapeBoundsState>"),
        ("ShapeRuntimeRef", "Ref<ShapeRuntime>"),
        ("Skeleton3DGuardStateRef", "Ref<Skeleton3DGuardState>"),
        ("SocketGuardStateRef", "Ref<SocketGuardState>"),
        ("StatechartGuardStateRef", "Ref<StatechartGuardState>"),
        ("TimelineRef", "Ref<Timeline>"),
        ("BitmapTextClock", clock_alias),
        ("ClockProvider", clock_alias),
        ("EasingFn", "Arc<dyn Fn(f32) -> f32 + Send + Sync>"),
        ("MovieClipGuardClock", clock_alias),
        ("NodeGuardClock", clock_alias),
        ("Physics2DGuardClock", clock_alias),
        ("Scene2DResourceFailureClock", clock_alias),
        ("Scene3DResourceFailureClock", clock_alias),
        ("Skeleton3DGuardClock", clock_alias),
        ("TextGuardClock", clock_alias),
        ("TextMarkupClock", clock_alias),
    ];
    for &(alias, resolved) in aliases {
        if ty == alias {
            return resolved.to_string();
        }
        if let Some(rest) = ty.strip_prefix("&mut ") {
            if rest.trim() == alias {
                return format!("&mut {resolved}");
            }
        }
        if let Some(rest) = ty.strip_prefix('&') {
            if rest.trim() == alias {
                return format!("&{resolved}");
            }
        }
        if let Some(rest) = ty.strip_prefix("Option<&mut ") {
            if let Some(inner) = rest.strip_suffix('>') {
                if inner.trim() == alias {
                    return format!("Option<&mut {resolved}>");
                }
            }
        }
        if let Some(rest) = ty.strip_prefix("Option<&") {
            if let Some(inner) = rest.strip_suffix('>') {
                if inner.trim() == alias {
                    return format!("Option<&{resolved}>");
                }
            }
        }
        if let Some(rest) = ty.strip_prefix("Option<") {
            if let Some(inner) = rest.strip_suffix('>') {
                if inner.trim() == alias {
                    return format!("Option<{resolved}>");
                }
            }
        }
    }
    ty.to_string()
}

// The nullable release callback a retained callback context is handed to exactly once.
const FFI_RELEASE_FN_TYPE: &str = "Option<extern \"C\" fn(*mut std::ffi::c_void)>";

struct MappedParam {
    ffi_params: Vec<(String, String)>,
    bindings: Vec<String>,
    call_expr: String,
}

#[derive(Clone)]
enum AliasBorrowSource {
    Node(NodeKind),
    RefOnly(String),
}

#[derive(Clone)]
struct AliasBorrowParam {
    index: usize,
    name: String,
    group: String,
    pointer: String,
    mutable: bool,
    source: AliasBorrowSource,
}

struct AliasBorrowPair {
    first: AliasBorrowParam,
    second: AliasBorrowParam,
}

fn alias_borrow_param(index: usize, param: &Param) -> Option<AliasBorrowParam> {
    let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(param.ty.trim())));
    let ty = resolve_type_alias(&ty);
    let (mutable, inner) = if let Some(inner) = ty.strip_prefix("&mut ") {
        (true, inner.trim())
    } else if let Some(inner) = ty.strip_prefix('&') {
        (false, inner.trim())
    } else {
        return None;
    };

    if is_ref_only_borrow_type(inner) {
        let qualified = qualify_type(inner);
        return Some(AliasBorrowParam {
            index,
            name: param.name.clone(),
            group: format!("ref:{qualified}"),
            pointer: if mutable {
                "*mut std::ffi::c_void"
            } else {
                "*const std::ffi::c_void"
            }
            .to_string(),
            mutable,
            source: AliasBorrowSource::RefOnly(qualified),
        });
    }

    let kind = match inner {
        "dyn Node" => NodeKind::Node,
        "dyn Node2D" => NodeKind::Node2D,
        "dyn Node3D" => NodeKind::Node3D,
        _ => return None,
    };
    return Some(AliasBorrowParam {
        index,
        name: param.name.clone(),
        group: format!("node:{kind:?}"),
        pointer: if mutable {
            "*mut FlightNode"
        } else {
            "*const FlightNode"
        }
        .to_string(),
        mutable,
        source: AliasBorrowSource::Node(kind),
    });
}

fn collect_alias_borrow_pairs(func: &ParsedFn) -> Vec<AliasBorrowPair> {
    let mut groups: BTreeMap<String, Vec<AliasBorrowParam>> = BTreeMap::new();
    for (index, param) in func.params.iter().enumerate() {
        if let Some(param) = alias_borrow_param(index, param) {
            groups.entry(param.group.clone()).or_default().push(param);
        }
    }

    let mut pairs = Vec::new();
    for group in groups.into_values().filter(|group| group.len() == 2) {
        pairs.push(AliasBorrowPair {
            first: group[0].clone(),
            second: group[1].clone(),
        });
    }
    return pairs;
}

// Three or more aliasable borrows of one Ref-only allocation type: each distinct allocation is
// locked once, in address order, through one lock group.
fn collect_alias_borrow_groups(func: &ParsedFn) -> Vec<Vec<AliasBorrowParam>> {
    let mut groups: BTreeMap<String, Vec<AliasBorrowParam>> = BTreeMap::new();
    for (index, param) in func.params.iter().enumerate() {
        if let Some(param) = alias_borrow_param(index, param) {
            groups.entry(param.group.clone()).or_default().push(param);
        }
    }
    let groups: Vec<_> = groups
        .into_values()
        .filter(|group| group.len() >= 3)
        .collect();
    for group in &groups {
        assert!(
            group
                .iter()
                .all(|param| matches!(param.source, AliasBorrowSource::RefOnly(_))),
            "{} has three or more aliasable node borrows; extend the grouped lowering before emitting it",
            func.name
        );
    }
    return groups;
}

fn alias_borrow_group_bindings(group: &[AliasBorrowParam]) -> Vec<String> {
    let lead = get_binding_name(&group[0].name);
    let mut bindings = Vec::new();
    for param in group {
        bindings.extend(alias_borrow_arc_binding(param));
    }
    let arcs: Vec<String> = group
        .iter()
        .map(|param| format!("arc_{}", get_binding_name(&param.name)))
        .collect();
    let mutable: Vec<&str> = group
        .iter()
        .map(|param| if param.mutable { "true" } else { "false" })
        .collect();
    bindings.push(format!(
        "    let Some(mut ffi_group_{lead}) = ffi_lock_ref_group(&[{}], &[{}]) else {{ {INVALID_NODE_RETURN} }};",
        arcs.join(", "),
        mutable.join(", ")
    ));
    for (member, param) in group.iter().enumerate() {
        if param.mutable {
            bindings.push(format!(
                "    let mut guard_{} = ffi_group_{lead}.take_write({member});",
                get_binding_name(&param.name)
            ));
        }
    }
    return bindings;
}

fn alias_borrow_group_call_expr(group: &[AliasBorrowParam], index: usize) -> String {
    let lead = get_binding_name(&group[0].name);
    let member = group.iter().position(|param| param.index == index).unwrap();
    let param = &group[member];
    if param.mutable {
        return format!("&mut guard_{}", get_binding_name(&param.name));
    }
    return format!("ffi_group_{lead}.read({member})");
}

const FFI_REF_GROUP_SUPPORT: &str = r#"// One lock per distinct allocation of a group of borrowed Ref handles of one type.
enum FfiRefGuard<'a, T> {
    Read(std::sync::RwLockReadGuard<'a, T>),
    Write(std::sync::RwLockWriteGuard<'a, T>),
}
struct FfiRefGroup<'a, T> {
    guards: Vec<Option<FfiRefGuard<'a, T>>>,
    slots: Vec<usize>,
}
// Locks each distinct allocation once, in address order, so two calls never wait on each other in
// opposite orders. A mutable member that shares its allocation with any other member is refused:
// one object cannot be written and read through two references at once.
fn ffi_lock_ref_group<'a, T>(arcs: &[&'a std::sync::Arc<std::sync::RwLock<T>>], mutable: &[bool]) -> Option<FfiRefGroup<'a, T>> {
    let mut distinct: Vec<usize> = Vec::new();
    let mut slots = Vec::with_capacity(arcs.len());
    for (member, arc) in arcs.iter().enumerate() {
        match distinct.iter().position(|first| std::sync::Arc::ptr_eq(arcs[*first], arc)) {
            Some(slot) => {
                if mutable[member] || mutable[distinct[slot]] {
                    return None;
                }
                slots.push(slot);
            }
            None => {
                slots.push(distinct.len());
                distinct.push(member);
            }
        }
    }
    let mut order: Vec<usize> = (0..distinct.len()).collect();
    order.sort_by_key(|slot| std::sync::Arc::as_ptr(arcs[distinct[*slot]]) as *const () as usize);
    let mut guards: Vec<Option<FfiRefGuard<'a, T>>> = (0..distinct.len()).map(|_| None).collect();
    for slot in order {
        let arc = arcs[distinct[slot]];
        guards[slot] = Some(if mutable[distinct[slot]] {
            FfiRefGuard::Write(arc.write().unwrap_or_else(std::sync::PoisonError::into_inner))
        } else {
            FfiRefGuard::Read(arc.read().unwrap_or_else(std::sync::PoisonError::into_inner))
        });
    }
    return Some(FfiRefGroup { guards, slots });
}
impl<'a, T> FfiRefGroup<'a, T> {
    // Moves a mutable member's write guard out of the group; each is taken once.
    fn take_write(&mut self, member: usize) -> std::sync::RwLockWriteGuard<'a, T> {
        match self.guards[self.slots[member]].take() {
            Some(FfiRefGuard::Write(guard)) => guard,
            _ => unreachable!("a mutable member owns its own write guard"),
        }
    }
    fn read(&self, member: usize) -> &T {
        match &self.guards[self.slots[member]] {
            Some(FfiRefGuard::Read(guard)) => guard,
            _ => unreachable!("a shared member reads through a read guard"),
        }
    }
}

"#;

fn alias_borrow_arc_binding(param: &AliasBorrowParam) -> Vec<String> {
    let clean = get_binding_name(&param.name);
    match &param.source {
        AliasBorrowSource::RefOnly(qualified) => vec![
            format!(
                "    if {}.is_null() {{ {INVALID_NODE_RETURN} }}",
                param.name
            ),
            format!(
                "    let arc_{clean} = unsafe {{ &*({} as *const flight_sdk::Ref<{qualified}>) }};",
                param.name
            ),
        ],
        AliasBorrowSource::Node(kind) => {
            let (arc_ty, selected) = match kind {
                NodeKind::Node => (
                    "flight_sdk::NodeRef",
                    format!("Some(ffi_node_{clean}.node.clone())"),
                ),
                NodeKind::Node2D => (
                    "flight_sdk::Node2DRef",
                    format!("ffi_node_{clean}.node2d.clone()"),
                ),
                NodeKind::Node3D => (
                    "flight_sdk::Node3DRef",
                    format!("ffi_node_{clean}.node3d.clone()"),
                ),
            };
            vec![
                format!(
                    "    let Some(ffi_node_{clean}) = (unsafe {{ ffi_node_handle({}) }}) else {{ {INVALID_NODE_RETURN} }};",
                    param.name
                ),
                format!(
                    "    let Some(owned_arc_{clean}): Option<{arc_ty}> = {selected} else {{ {INVALID_NODE_RETURN} }};"
                ),
                format!("    let arc_{clean} = &owned_arc_{clean};"),
            ]
        }
    }
}

fn alias_borrow_pair_bindings(pair: &AliasBorrowPair) -> Vec<String> {
    let first = get_binding_name(&pair.first.name);
    let second = get_binding_name(&pair.second.name);
    let mut bindings = alias_borrow_arc_binding(&pair.first);
    bindings.extend(alias_borrow_arc_binding(&pair.second));
    let aliases = format!("std::sync::Arc::ptr_eq(arc_{first}, arc_{second})");

    match (pair.first.mutable, pair.second.mutable) {
        (false, false) => {
            bindings.push(format!(
                "    let (guard_{first}, guard_{second}) = if {aliases} {{ (arc_{first}.read().unwrap_or_else(std::sync::PoisonError::into_inner), None) }} else if (std::sync::Arc::as_ptr(arc_{first}) as *const () as usize) < (std::sync::Arc::as_ptr(arc_{second}) as *const () as usize) {{ (arc_{first}.read().unwrap_or_else(std::sync::PoisonError::into_inner), Some(arc_{second}.read().unwrap_or_else(std::sync::PoisonError::into_inner))) }} else {{ let guard_{second} = arc_{second}.read().unwrap_or_else(std::sync::PoisonError::into_inner); let guard_{first} = arc_{first}.read().unwrap_or_else(std::sync::PoisonError::into_inner); (guard_{first}, Some(guard_{second})) }};"
            ));
        }
        (true, true) => {
            bindings.push(format!("    if {aliases} {{ {INVALID_NODE_RETURN} }}"));
            bindings.push(format!(
                "    let (mut guard_{first}, mut guard_{second}) = if (std::sync::Arc::as_ptr(arc_{first}) as *const () as usize) < (std::sync::Arc::as_ptr(arc_{second}) as *const () as usize) {{ (arc_{first}.write().unwrap_or_else(std::sync::PoisonError::into_inner), arc_{second}.write().unwrap_or_else(std::sync::PoisonError::into_inner)) }} else {{ let guard_{second} = arc_{second}.write().unwrap_or_else(std::sync::PoisonError::into_inner); let guard_{first} = arc_{first}.write().unwrap_or_else(std::sync::PoisonError::into_inner); (guard_{first}, guard_{second}) }};"
            ));
        }
        (true, false) => {
            bindings.push(format!("    if {aliases} {{ {INVALID_NODE_RETURN} }}"));
            bindings.push(format!(
                "    let (mut guard_{first}, guard_{second}) = if (std::sync::Arc::as_ptr(arc_{first}) as *const () as usize) < (std::sync::Arc::as_ptr(arc_{second}) as *const () as usize) {{ (arc_{first}.write().unwrap_or_else(std::sync::PoisonError::into_inner), arc_{second}.read().unwrap_or_else(std::sync::PoisonError::into_inner)) }} else {{ let guard_{second} = arc_{second}.read().unwrap_or_else(std::sync::PoisonError::into_inner); let guard_{first} = arc_{first}.write().unwrap_or_else(std::sync::PoisonError::into_inner); (guard_{first}, guard_{second}) }};"
            ));
        }
        (false, true) => {
            bindings.push(format!("    if {aliases} {{ {INVALID_NODE_RETURN} }}"));
            bindings.push(format!(
                "    let (guard_{first}, mut guard_{second}) = if (std::sync::Arc::as_ptr(arc_{first}) as *const () as usize) < (std::sync::Arc::as_ptr(arc_{second}) as *const () as usize) {{ (arc_{first}.read().unwrap_or_else(std::sync::PoisonError::into_inner), arc_{second}.write().unwrap_or_else(std::sync::PoisonError::into_inner)) }} else {{ let guard_{second} = arc_{second}.write().unwrap_or_else(std::sync::PoisonError::into_inner); let guard_{first} = arc_{first}.read().unwrap_or_else(std::sync::PoisonError::into_inner); (guard_{first}, guard_{second}) }};"
            ));
        }
    }
    return bindings;
}

fn alias_borrow_guard_expr(param: &AliasBorrowParam, clean: &str) -> String {
    let borrow = if param.mutable { "&mut " } else { "&" };
    let deref = if matches!(&param.source, AliasBorrowSource::Node(_)) {
        "*"
    } else {
        ""
    };
    format!("{borrow}{deref}guard_{clean}")
}

fn alias_borrow_call_expr(pair: &AliasBorrowPair, index: usize) -> String {
    if index == pair.first.index {
        return alias_borrow_guard_expr(&pair.first, &get_binding_name(&pair.first.name));
    }
    assert_eq!(index, pair.second.index);
    if pair.second.mutable {
        return alias_borrow_guard_expr(&pair.second, &get_binding_name(&pair.second.name));
    }
    if !pair.first.mutable {
        let first = get_binding_name(&pair.first.name);
        let second = get_binding_name(&pair.second.name);
        let fallback = alias_borrow_guard_expr(&pair.first, &first);
        return format!("guard_{second}.as_deref().unwrap_or({fallback})");
    }
    return alias_borrow_guard_expr(&pair.second, &get_binding_name(&pair.second.name));
}

// A required C string: the wrapper returns its failure sentinel for NULL or invalid UTF-8 before
// any SDK call, so no text is ever silently replaced.
fn required_text_param(name: &str, owned: bool) -> MappedParam {
    let clean = get_binding_name(name);
    return MappedParam {
        ffi_params: vec![(name.to_string(), "*const std::ffi::c_char".to_string())],
        bindings: vec![format!(
            "    let Some(ffi_text_{clean}) = (unsafe {{ ffi_c_str({name}) }}) else {{ {INVALID_NODE_RETURN} }};"
        )],
        call_expr: if owned {
            format!("ffi_text_{clean}.to_string()")
        } else {
            format!("ffi_text_{clean}")
        },
    };
}

fn mapped_single(name: &str, ffi_ty: &str, call_expr: String) -> Option<MappedParam> {
    Some(MappedParam {
        ffi_params: vec![(name.to_string(), ffi_ty.to_string())],
        bindings: Vec::new(),
        call_expr,
    })
}

// A required value read through a borrowed pointer (copied or cloned): NULL refuses the call with
// the wrapper's invalid-parameter return instead of being dereferenced.
fn mapped_non_null(name: &str, ffi_ty: &str, call_expr: String) -> Option<MappedParam> {
    Some(MappedParam {
        ffi_params: vec![(name.to_string(), ffi_ty.to_string())],
        bindings: vec![format!(
            "    if {name}.is_null() {{ {INVALID_NODE_RETURN} }}"
        )],
        call_expr,
    })
}

// A parameter whose ownership C transfers into the call. The box is taken in a binding that
// `hoist_owned_takes` runs before every other guard, so an early return for any other argument drops
// the value instead of leaking it. `required` names the handle a NULL pointer aborts on; `None`
// reads NULL as `None`.
fn mapped_taken(
    name: &str,
    ffi_ty: &str,
    required: Option<&str>,
    take_expr: String,
) -> Option<MappedParam> {
    let clean = get_binding_name(name);
    let take = match required {
        Some(ty) => format!(
            "    assert!(!{name}.is_null(), \"{name} must be an owned {ty} handle\");\n    let {OWNED_TAKE_PREFIX}{clean} = {take_expr};"
        ),
        None => format!(
            "    let {OWNED_TAKE_PREFIX}{clean} = if {name}.is_null() {{ None }} else {{ Some({take_expr}) }};"
        ),
    };
    Some(MappedParam {
        ffi_params: vec![(name.to_string(), ffi_ty.to_string())],
        bindings: vec![take],
        call_expr: format!("{OWNED_TAKE_PREFIX}{clean}"),
    })
}

const OWNED_TAKE_PREFIX: &str = "ffi_owned_";

// Moves every owned-param take ahead of the other guards, keeping each group's order.
fn hoist_owned_takes(bindings: &mut Vec<String>) {
    let marker = format!("let {OWNED_TAKE_PREFIX}");
    let (mut takes, rest): (Vec<String>, Vec<String>) = std::mem::take(bindings)
        .into_iter()
        .partition(|binding| binding.contains(&marker));
    takes.extend(rest);
    *bindings = takes;
}

fn strip_lifetimes(ty: &str) -> String {
    let mut result = ty.to_string();
    while let Some(start) = result.find('\'') {
        let end = result[start + 1..]
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .map(|i| start + 1 + i)
            .unwrap_or(result.len());
        result = format!("{}{}", &result[..start], result[end..].trim_start());
    }
    result
}

fn strip_crate_paths(ty: &str) -> String {
    let crate_prefixes: &[&str] = &[
        "flight_entity::",
        "flight_xml::",
        "flight_animation::",
        "flight_node::",
        "flight_path::",
        "flight_requirement::",
        "flight_scene2d::",
        "flight_scene3d::",
        "crate::types::",
        "crate::",
    ];
    let mut result = ty.to_string();
    for prefix in crate_prefixes {
        result = result.replace(prefix, "");
    }
    result
}

struct ParsedClosure {
    params: Vec<(String, bool)>,
    ret: String,
    is_arc: bool,
    is_mut: bool,
}

fn parse_closure_param(ty: &str) -> Option<ParsedClosure> {
    let is_arc;
    let is_mut;
    let fn_part;
    if let Some(inner) = ty.strip_prefix("&dyn Fn(") {
        is_arc = false;
        is_mut = false;
        fn_part = inner;
    } else if let Some(inner) = ty.strip_prefix("&mut dyn FnMut(") {
        is_arc = false;
        is_mut = true;
        fn_part = inner;
    } else if let Some(rest) = ty.strip_prefix("Arc<dyn Fn(") {
        if let Some(inner) = rest.strip_suffix('>') {
            let inner = inner
                .trim_end_matches("+ Send + Sync")
                .trim_end_matches("+ Send")
                .trim_end_matches("+ Sync")
                .trim();
            is_arc = true;
            is_mut = false;
            fn_part = inner;
        } else {
            return None;
        }
    } else {
        return None;
    }

    let paren_end = fn_part.find(')')?;
    let params_str = &fn_part[..paren_end];
    let rest = fn_part[paren_end + 1..].trim();

    let ret = if rest.is_empty() {
        "void".to_string()
    } else if let Some(ret_ty) = rest.strip_prefix("-> ") {
        ret_ty.trim().to_string()
    } else {
        return None;
    };

    let mut params = Vec::new();
    if !params_str.is_empty() {
        for p in params_str.split(',') {
            let p = p.trim();
            if p.is_empty() {
                continue;
            }
            if p.starts_with('&') {
                params.push((p[1..].trim().to_string(), true));
            } else {
                params.push((p.to_string(), false));
            }
        }
    }

    Some(ParsedClosure {
        params,
        ret,
        is_arc,
        is_mut,
    })
}

fn opaque_clone_handle_type(ty: &str) -> Option<String> {
    if matches!(ty, "Census" | "Detector") {
        return qualify_opaque_type(ty);
    }
    let (outer, _) = outer_generic_parts(ty)?;
    let outer = outer.rsplit("::").next().unwrap_or(outer);
    matches!(outer, "Arc" | "Ref" | "SignalSlot").then(|| qualify_opaque_type(ty))?
}

fn is_opaque_transferred_generic(ty: &str) -> bool {
    outer_generic_parts(ty).is_some_and(|(outer, _)| {
        matches!(
            outer.rsplit("::").next().unwrap_or(outer),
            "HashMap" | "Signal" | "Tween" | "Vec"
        )
    })
}

fn can_transfer_named_opaque(ty: &str) -> bool {
    if ty.contains('<') || ty.contains("::") {
        return false;
    }
    get_owned_param(ty) == Some(OwnedParam::Transferred)
        || (get_owned_param(ty).is_none()
            && TYPE_DEFINITIONS
                .get()
                .is_some_and(|definitions| definitions.contains_key(ty)))
}

fn is_opaque_fallback_excluded(ty: &str) -> bool {
    OPAQUE_FALLBACK_EXCLUDED_TYPES.iter().any(|excluded| {
        ty.split(|character: char| !character.is_alphanumeric() && character != '_')
            .any(|word| word == *excluded)
    })
}

// Last-resort carrier for data types whose layout is deliberately hidden from C. Policy checks
// have already run before this mapper: this function never turns a dyn behavior extension into a
// data handle.
fn map_opaque_fallback_param(name: &str, ty: &str) -> Option<MappedParam> {
    if is_opaque_fallback_excluded(ty) {
        return None;
    }

    for (prefix, mutable) in [("Option<&mut [", true), ("Option<&[", false)] {
        if let Some(element) = ty
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_suffix("]>"))
        {
            let element = qualify_opaque_type(element.trim())?;
            let ptr_name = format!("{name}_ptr");
            let len_name = format!("{name}_len");
            let pointer = if mutable { "*mut" } else { "*const" };
            let adapter = if mutable {
                "ffi_slice_from_raw_parts_mut"
            } else {
                "ffi_slice_from_raw_parts"
            };
            return Some(MappedParam {
                ffi_params: vec![
                    (ptr_name.clone(), format!("{pointer} std::ffi::c_void")),
                    (len_name.clone(), "usize".to_string()),
                ],
                bindings: Vec::new(),
                call_expr: format!(
                    "if {ptr_name}.is_null() && {len_name} == 0 {{ None }} else {{ Some(unsafe {{ {adapter}({ptr_name} as {pointer} {element}, {len_name}) }}) }}"
                ),
            });
        }
    }

    for (prefix, mutable) in [("&mut [", true), ("&[", false)] {
        if let Some(element) = ty
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_suffix(']'))
        {
            let element = qualify_opaque_type(element.trim())?;
            let ptr_name = format!("{name}_ptr");
            let len_name = format!("{name}_len");
            let pointer = if mutable { "*mut" } else { "*const" };
            let adapter = if mutable {
                "ffi_slice_from_raw_parts_mut"
            } else {
                "ffi_slice_from_raw_parts"
            };
            return Some(MappedParam {
                ffi_params: vec![
                    (ptr_name.clone(), format!("{pointer} std::ffi::c_void")),
                    (len_name.clone(), "usize".to_string()),
                ],
                bindings: Vec::new(),
                call_expr: format!(
                    "unsafe {{ {adapter}({ptr_name} as {pointer} {element}, {len_name}) }}"
                ),
            });
        }
    }

    for (prefix, mutable) in [("Option<&mut ", true), ("Option<&", false)] {
        if let Some(inner) = ty
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_suffix('>'))
        {
            if !is_ffi_incompatible(inner.trim()) {
                return None;
            }
            let qualified = qualify_opaque_type(inner.trim())?;
            let pointer = if mutable { "*mut" } else { "*const" };
            let borrow = if mutable { "&mut *" } else { "&*" };
            return mapped_single(
                name,
                &format!("{pointer} std::ffi::c_void"),
                format!(
                    "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ {borrow}({name} as {pointer} {qualified}) }}) }}"
                ),
            );
        }
    }

    for (prefix, mutable) in [("&mut ", true), ("&", false)] {
        if let Some(inner) = ty.strip_prefix(prefix) {
            if !is_ffi_incompatible(inner.trim()) {
                return None;
            }
            let qualified = qualify_opaque_type(inner.trim())?;
            let pointer = if mutable { "*mut" } else { "*const" };
            let borrow = if mutable { "&mut *" } else { "&*" };
            // A required borrowed handle: NULL refuses the call before the cast is read.
            return mapped_non_null(
                name,
                &format!("{pointer} std::ffi::c_void"),
                format!("unsafe {{ {borrow}({name} as {pointer} {qualified}) }}"),
            );
        }
    }

    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let inner = inner.trim();
        if is_caller_retained_clone_type(inner) {
            let qualified = qualify_opaque_type(inner)?;
            return mapped_single(
                name,
                "*const std::ffi::c_void",
                format!(
                    "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ (*({name} as *const {qualified})).clone() }}) }}"
                ),
            );
        }
        if let Some(qualified) = opaque_clone_handle_type(inner) {
            return mapped_single(
                name,
                "*const std::ffi::c_void",
                format!(
                    "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ (*({name} as *const {qualified})).clone() }}) }}"
                ),
            );
        }
        let qualified = qualify_opaque_type(inner)?;
        // A typed handle keeps its own pointer type, so the C header can name its struct.
        if function_values::get_typed_c_handle(inner).is_some()
            && get_owned_param(inner) == Some(OwnedParam::Copied)
        {
            return mapped_single(
                name,
                &format!("*const {qualified}"),
                format!("if {name}.is_null() {{ None }} else {{ Some(unsafe {{ *{name} }}) }}"),
            );
        }
        return match get_owned_param(inner) {
            Some(OwnedParam::Copied) => mapped_single(
                name,
                "*const std::ffi::c_void",
                format!(
                    "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ *({name} as *const {qualified}) }}) }}"
                ),
            ),
            Some(OwnedParam::Cloned) => mapped_single(
                name,
                "*const std::ffi::c_void",
                format!(
                    "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ (*({name} as *const {qualified})).clone() }}) }}"
                ),
            ),
            Some(OwnedParam::Transferred)
                if can_transfer_named_opaque(inner) && has_owned_producer(&qualified) =>
            {
                mapped_taken(
                    name,
                    "*mut std::ffi::c_void",
                    None,
                    format!("*unsafe {{ Box::from_raw({name} as *mut {qualified}) }}"),
                )
            }
            None if (is_opaque_transferred_generic(inner) || can_transfer_named_opaque(inner))
                && has_owned_producer(&qualified) =>
            {
                mapped_taken(
                    name,
                    "*mut std::ffi::c_void",
                    None,
                    format!("*unsafe {{ Box::from_raw({name} as *mut {qualified}) }}"),
                )
            }
            _ => None,
        };
    }

    if let Some(qualified) = opaque_clone_handle_type(ty) {
        return mapped_single(
            name,
            "*const std::ffi::c_void",
            format!("unsafe {{ (*({name} as *const {qualified})).clone() }}"),
        );
    }
    if is_opaque_transferred_generic(ty) {
        let qualified = qualify_opaque_type(ty)?;
        if !has_owned_producer(&qualified) {
            return None;
        }
        return mapped_taken(
            name,
            "*mut std::ffi::c_void",
            Some(ty),
            format!("*unsafe {{ Box::from_raw({name} as *mut {qualified}) }}"),
        );
    }
    None
}

const INVALID_NODE_RETURN: &str = "__FLIGHT_INVALID_NODE_RETURN__";

// Reads a C string parameter: `None` for NULL or invalid UTF-8.
const FFI_C_STR_SUPPORT: &str = "// A C string parameter as text: None for NULL or invalid UTF-8, which callers refuse.\nunsafe fn ffi_c_str<'a>(text: *const std::ffi::c_char) -> Option<&'a str> {\n    if text.is_null() {\n        return None;\n    }\n    return unsafe { std::ffi::CStr::from_ptr(text) }.to_str().ok();\n}\n\n";

fn node_param_selection(name: &str, inner: &str) -> Option<(NodeReturnSpec, Vec<String>, String)> {
    let spec = node_return_spec(inner)?;
    let clean = get_binding_name(name);
    let handle = format!("ffi_node_{clean}");
    let value = format!("node_{clean}");
    let selected = if let Some(concrete) = &spec.concrete {
        format!("ffi_node_concrete::<flight_sdk::{concrete}>({handle})")
    } else {
        match spec.kind {
            NodeKind::Node => format!("Some({handle}.node.clone())"),
            NodeKind::Node2D => format!("{handle}.node2d.clone()"),
            NodeKind::Node3D => format!("{handle}.node3d.clone()"),
        }
    };
    let bindings = vec![
        format!(
            "    let Some({handle}) = (unsafe {{ ffi_node_handle({name}) }}) else {{ {INVALID_NODE_RETURN} }};"
        ),
        format!("    let Some({value}) = {selected} else {{ {INVALID_NODE_RETURN} }};"),
    ];
    return Some((spec, bindings, value));
}

fn map_node_param(name: &str, ty: &str) -> Option<Option<MappedParam>> {
    let clean = get_binding_name(name);

    if let Some(inner) = ty
        .strip_prefix("&mut Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let (_, bindings, value) = node_param_selection(name, inner.trim())?;
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*mut FlightNode".to_string())],
            bindings,
            call_expr: format!("&mut {value}"),
        }));
    }
    if let Some(inner) = ty
        .strip_prefix("&Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let (_, bindings, value) = node_param_selection(name, inner.trim())?;
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const FlightNode".to_string())],
            bindings,
            call_expr: format!("&{value}"),
        }));
    }
    if let Some(inner) = ty
        .strip_prefix("Option<&Ref<")
        .and_then(|rest| rest.strip_suffix(">>"))
    {
        let spec = node_return_spec(inner.trim())?;
        let selected = if let Some(concrete) = &spec.concrete {
            format!("ffi_node_concrete::<flight_sdk::{concrete}>(ffi_node_{clean})")
        } else {
            match spec.kind {
                NodeKind::Node => format!("Some(ffi_node_{clean}.node.clone())"),
                NodeKind::Node2D => format!("ffi_node_{clean}.node2d.clone()"),
                NodeKind::Node3D => format!("ffi_node_{clean}.node3d.clone()"),
            }
        };
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const FlightNode".to_string())],
            bindings: vec![
                format!("    let ffi_node_{clean} = unsafe {{ ffi_node_handle({name}) }};"),
                format!(
                    "    let node_{clean} = match ffi_node_{clean} {{ None => None, Some(ffi_node_{clean}) => match {selected} {{ Some(value) => Some(value), None => {{ {INVALID_NODE_RETURN} }} }} }};"
                ),
            ],
            call_expr: format!("node_{clean}.as_ref()"),
        }));
    }
    if let Some(inner) = ty
        .strip_prefix("Ref<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let (_, bindings, value) = node_param_selection(name, inner.trim())?;
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const FlightNode".to_string())],
            bindings,
            call_expr: value,
        }));
    }

    if let Some(inner) = ty
        .strip_prefix("Option<Ref<")
        .and_then(|rest| rest.strip_suffix(">>"))
    {
        let spec = node_return_spec(inner.trim())?;
        let selected = if let Some(concrete) = &spec.concrete {
            format!("ffi_node_concrete::<flight_sdk::{concrete}>(ffi_node_{clean})")
        } else {
            match spec.kind {
                NodeKind::Node => format!("Some(ffi_node_{clean}.node.clone())"),
                NodeKind::Node2D => format!("ffi_node_{clean}.node2d.clone()"),
                NodeKind::Node3D => format!("ffi_node_{clean}.node3d.clone()"),
            }
        };
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const FlightNode".to_string())],
            bindings: vec![
                format!("    let ffi_node_{clean} = unsafe {{ ffi_node_handle({name}) }};"),
                format!(
                    "    let node_{clean} = match ffi_node_{clean} {{ None => None, Some(ffi_node_{clean}) => match {selected} {{ Some(value) => Some(value), None => {{ {INVALID_NODE_RETURN} }} }} }};"
                ),
            ],
            call_expr: format!("node_{clean}"),
        }));
    }

    let (mutable, trait_name) = if let Some(inner) = ty.strip_prefix("&mut dyn ") {
        (true, inner.trim())
    } else if let Some(inner) = ty.strip_prefix("&dyn ") {
        (false, inner.trim())
    } else {
        (false, "")
    };
    let trait_kind = match trait_name {
        "Node" => Some(NodeKind::Node),
        "Node2D" => Some(NodeKind::Node2D),
        "Node3D" => Some(NodeKind::Node3D),
        _ => None,
    };
    if let Some(kind) = trait_kind {
        let arc_ty = match kind {
            NodeKind::Node => "flight_sdk::NodeRef",
            NodeKind::Node2D => "flight_sdk::Node2DRef",
            NodeKind::Node3D => "flight_sdk::Node3DRef",
        };
        let selected = match kind {
            NodeKind::Node => format!("Some(ffi_node_{clean}.node.clone())"),
            NodeKind::Node2D => format!("ffi_node_{clean}.node2d.clone()"),
            NodeKind::Node3D => format!("ffi_node_{clean}.node3d.clone()"),
        };
        let guard = if mutable { "write" } else { "read" };
        let reference = if mutable { "&mut *" } else { "&*" };
        let mut bindings = vec![
            format!(
                "    let Some(ffi_node_{clean}) = (unsafe {{ ffi_node_handle({name}) }}) else {{ {INVALID_NODE_RETURN} }};"
            ),
            format!(
                "    let Some(arc_{clean}): Option<{arc_ty}> = {selected} else {{ {INVALID_NODE_RETURN} }};"
            ),
        ];
        bindings.push(if mutable {
            format!("    let mut guard_{clean} = arc_{clean}.{guard}().unwrap_or_else(std::sync::PoisonError::into_inner);")
        } else {
            format!("    let guard_{clean} = arc_{clean}.{guard}().unwrap_or_else(std::sync::PoisonError::into_inner);")
        });
        bindings.push(format!(
            "    let dyn_{clean}: {}dyn flight_sdk::{trait_name} = {reference}guard_{clean};",
            if mutable { "&mut " } else { "&" }
        ));
        return Some(Some(MappedParam {
            ffi_params: vec![(
                name.to_string(),
                if mutable {
                    "*mut FlightNode"
                } else {
                    "*const FlightNode"
                }
                .to_string(),
            )],
            bindings,
            call_expr: format!("dyn_{clean}"),
        }));
    }

    let (mutable, inner) = if let Some(inner) = ty.strip_prefix("&mut ") {
        (true, inner.trim())
    } else if let Some(inner) = ty.strip_prefix('&') {
        (false, inner.trim())
    } else {
        (false, "")
    };
    if !inner.is_empty()
        && NODE_TYPES
            .get()
            .is_some_and(|types| types.contains_key(inner))
    {
        let (_, mut bindings, value) = node_param_selection(name, inner)?;
        bindings.push(if mutable {
            format!("    let mut guard_{clean} = {value}.write().unwrap_or_else(std::sync::PoisonError::into_inner);")
        } else {
            format!("    let guard_{clean} = {value}.read().unwrap_or_else(std::sync::PoisonError::into_inner);")
        });
        return Some(Some(MappedParam {
            ffi_params: vec![(
                name.to_string(),
                if mutable {
                    "*mut FlightNode"
                } else {
                    "*const FlightNode"
                }
                .to_string(),
            )],
            bindings,
            call_expr: if mutable {
                format!("&mut *guard_{clean}")
            } else {
                format!("&*guard_{clean}")
            },
        }));
    }

    if let Some(inner) = ty
        .strip_prefix("&[Option<")
        .and_then(|rest| rest.strip_suffix(">]"))
        && let Some(kind) = node_ref_kind(inner.trim())
    {
        let ptr_name = format!("{name}_ptr");
        let len_name = format!("{name}_len");
        let view_ty = match kind {
            NodeKind::Node => "flight_sdk::NodeRef",
            NodeKind::Node2D => "flight_sdk::Node2DRef",
            NodeKind::Node3D => "flight_sdk::Node3DRef",
        };
        let selected = match kind {
            NodeKind::Node => format!("Some(ffi_node_{clean}.node.clone())"),
            NodeKind::Node2D => format!("ffi_node_{clean}.node2d.clone()"),
            NodeKind::Node3D => format!("ffi_node_{clean}.node3d.clone()"),
        };
        return Some(Some(MappedParam {
            ffi_params: vec![
                (ptr_name.clone(), "*const *const FlightNode".to_string()),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: vec![
                format!(
                    "    if {ptr_name}.is_null() && {len_name} != 0 {{ {INVALID_NODE_RETURN} }}"
                ),
                format!(
                    "    let node_handles_{clean}: &[*const FlightNode] = unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }};"
                ),
                format!(
                    "    let mut node_views_{clean}: Vec<Option<{view_ty}>> = Vec::with_capacity({len_name});"
                ),
                format!(
                    "    for handle in node_handles_{clean} {{ if handle.is_null() {{ node_views_{clean}.push(None); }} else {{ let Some(ffi_node_{clean}) = (unsafe {{ ffi_node_handle(*handle) }}) else {{ {INVALID_NODE_RETURN} }}; let Some(view) = {selected} else {{ {INVALID_NODE_RETURN} }}; node_views_{clean}.push(Some(view)); }} }}"
                ),
            ],
            call_expr: format!("node_views_{clean}.as_slice()"),
        }));
    }

    if let Some(inner) = ty
        .strip_prefix("&[")
        .and_then(|rest| rest.strip_suffix(']'))
        && let Some(kind) = node_ref_kind(inner.trim())
    {
        let (mut bindings, call_expr) = match kind {
            NodeKind::Node => (
                vec![format!("    let nodes_{clean} = unsafe {{ &*{name} }};")],
                format!("nodes_{clean}.values.as_slice()"),
            ),
            NodeKind::Node2D | NodeKind::Node3D => {
                let projection = if kind == NodeKind::Node2D {
                    "flight_sdk::as_node2d_ref"
                } else {
                    "flight_sdk::as_node3d_ref"
                };
                (
                    vec![
                        format!("    let nodes_{clean} = unsafe {{ &*{name} }};"),
                        format!(
                            "    let Some(node_views_{clean}) = nodes_{clean}.values.iter().map({projection}).collect::<Option<Vec<_>>>() else {{ {INVALID_NODE_RETURN} }};"
                        ),
                    ],
                    format!("node_views_{clean}.as_slice()"),
                )
            }
        };
        bindings.insert(
            0,
            format!("    if {name}.is_null() {{ {INVALID_NODE_RETURN} }}"),
        );
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const FlightNodeArray".to_string())],
            bindings,
            call_expr,
        }));
    }

    if let Some(inner) = ty
        .strip_prefix("Option<&[")
        .and_then(|rest| rest.strip_suffix("]>"))
        && let Some(kind) = node_ref_kind(inner.trim())
    {
        let view_ty = match kind {
            NodeKind::Node => "flight_sdk::NodeRef",
            NodeKind::Node2D => "flight_sdk::Node2DRef",
            NodeKind::Node3D => "flight_sdk::Node3DRef",
        };
        let projection = match kind {
            NodeKind::Node => "Some(node.clone())",
            NodeKind::Node2D => "flight_sdk::as_node2d_ref(node)",
            NodeKind::Node3D => "flight_sdk::as_node3d_ref(node)",
        };
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const FlightNodeArray".to_string())],
            bindings: vec![format!(
                "    let node_views_{clean}: Option<Vec<{view_ty}>> = if {name}.is_null() {{ None }} else {{ let nodes = unsafe {{ &*{name} }}; match nodes.values.iter().map(|node| {projection}).collect::<Option<Vec<_>>>() {{ Some(values) => Some(values), None => {{ {INVALID_NODE_RETURN} }} }} }};"
            )],
            call_expr: format!("node_views_{clean}.as_deref()"),
        }));
    }

    if let Some(inner) = ty
        .strip_prefix("&mut Vec<")
        .and_then(|rest| rest.strip_suffix('>'))
        && node_ref_kind(inner.trim()) == Some(NodeKind::Node)
    {
        return Some(Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*mut FlightNodeArray".to_string())],
            bindings: vec![
                format!("    if {name}.is_null() {{ {INVALID_NODE_RETURN} }}"),
                format!("    let nodes_{clean} = unsafe {{ &mut *{name} }};"),
            ],
            call_expr: format!("&mut nodes_{clean}.values"),
        }));
    }

    return None;
}

fn map_ref_only_borrow(name: &str, ty: &str) -> Option<MappedParam> {
    let clean = get_binding_name(name);
    let (mutable, inner) = if let Some(inner) = ty.strip_prefix("&mut ") {
        (true, inner.trim())
    } else if let Some(inner) = ty.strip_prefix('&') {
        (false, inner.trim())
    } else {
        return None;
    };
    if !is_ref_only_borrow_type(inner) {
        return None;
    }
    let qualified = qualify_type(inner);
    let pointer = if mutable {
        "*mut std::ffi::c_void"
    } else {
        "*const std::ffi::c_void"
    };
    let mut bindings = vec![
        format!("    if {name}.is_null() {{ {INVALID_NODE_RETURN} }}"),
        format!(
            "    let arc_{clean} = unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }};"
        ),
    ];
    bindings.push(if mutable {
        format!("    let mut guard_{clean} = arc_{clean}.write().unwrap_or_else(std::sync::PoisonError::into_inner);")
    } else {
        format!("    let guard_{clean} = arc_{clean}.read().unwrap_or_else(std::sync::PoisonError::into_inner);")
    });
    return Some(MappedParam {
        ffi_params: vec![(name.to_string(), pointer.to_string())],
        bindings,
        call_expr: if mutable {
            format!("&mut guard_{clean}")
        } else {
            format!("&guard_{clean}")
        },
    });
}

fn map_param_to_ffi(name: &str, ty: &str) -> Option<MappedParam> {
    let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    // An explicit reference lifetime can sit between `&` and a typed-array alias, so run the alias
    // resolver once more after removing lifetimes (`&'a Uint8Array` -> `&[u8]`).
    let ty = resolve_type_alias(&ty);
    let ty = ty.as_str();
    let lifetime_data_ty = ty.strip_suffix("<>").unwrap_or(ty);

    if let Some(mapped) = map_node_param(name, ty) {
        return mapped;
    }
    // A glTF source crosses as its JSON text, the one variant C can build: no public producer
    // yields the shared `Ref<GltfDocument>` the document variant borrows.
    let gltf_source_by_ref = match lifetime_data_ty {
        "GltfSource" => Some(false),
        "&GltfSource" => Some(true),
        _ => None,
    };
    if let Some(by_ref) = gltf_source_by_ref {
        let clean = get_binding_name(name);
        let mut mapped = required_text_param(name, false);
        mapped.bindings.push(format!(
            "    let ffi_gltf_{clean} = flight_sdk::GltfSource::Json(flight_sdk::GltfJsonSource {{ source: ffi_text_{clean} }});"
        ));
        mapped.call_expr = if by_ref {
            format!("&ffi_gltf_{clean}")
        } else {
            format!("ffi_gltf_{clean}")
        };
        return Some(mapped);
    }
    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let (mutable, borrowed) = match inner.trim().strip_prefix("&mut ") {
            Some(rest) => (true, rest.trim()),
            None => (false, inner.trim().strip_prefix('&').unwrap_or("").trim()),
        };
        if is_canonical_ref_carrier(borrowed) {
            let clean = get_binding_name(name);
            let qualified = qualify_type(borrowed);
            let lock = if mutable { "write" } else { "read" };
            let binding = if mutable { "mut " } else { "" };
            return Some(MappedParam {
                ffi_params: vec![(
                    name.to_string(),
                    format!(
                        "*{} std::ffi::c_void",
                        if mutable { "mut" } else { "const" }
                    ),
                )],
                bindings: vec![format!(
                    "    let {binding}guard_{clean} = if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}.{lock}().unwrap_or_else(std::sync::PoisonError::into_inner)) }};"
                )],
                call_expr: if mutable {
                    format!("guard_{clean}.as_deref_mut()")
                } else {
                    format!("guard_{clean}.as_deref()")
                },
            });
        }
    }
    if canonical_element_collection(ty) {
        return None;
    }
    if is_canonical_ref_carrier(ty) {
        // A by-value consumer gets a clone of the value; a type that cannot be cloned has no
        // by-value lowering from a shared handle.
        if !CLONE_TYPES.get().is_some_and(|types| types.contains(ty)) {
            return None;
        }
        let clean = get_binding_name(name);
        let mut mapped = map_ref_only_borrow(name, &format!("&{ty}"))?;
        mapped.call_expr = format!("(*guard_{clean}).clone()");
        return Some(mapped);
    }
    if let Some(mapped) = map_ref_only_borrow(name, ty) {
        return Some(mapped);
    }

    // A borrowed SDK type that C only ever holds as its shared `Ref` handle crosses as that
    // handle, locked for the duration of the call, so no unlocked pointee is ever exposed.
    for (prefix, write) in [("&mut ", true), ("&", false)] {
        if let Some(inner) = ty.strip_prefix(prefix)
            && REF_LOCKED_PARAM_TYPES.contains(&inner)
        {
            let clean = get_binding_name(name);
            let qualified = qualify_type(inner);
            let lock = if write { "write" } else { "read" };
            let borrow = if write { "&mut " } else { "&" };
            return Some(MappedParam {
                ffi_params: vec![(name.to_string(), "*const std::ffi::c_void".to_string())],
                bindings: vec![format!(
                    "    let {borrow_kw}ffi_locked_{clean} = unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}.{lock}().unwrap();",
                    borrow_kw = if write { "mut " } else { "" }
                )],
                call_expr: format!("{borrow}ffi_locked_{clean}"),
            });
        }
    }

    // The handle owns bytes and cursor, but never an SDK ByteReader. Borrow its bytes into a
    // transient view for exactly one call; mutable wrappers write the resulting cursor back.
    if ty == "&ByteReader<>" || ty == "&ByteReader" {
        let clean = get_binding_name(name);
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const FfiOwnedByteReader".to_string())],
            bindings: vec![
                format!("    assert!(!{name}.is_null(), \"{name} must be a byte-reader handle\");"),
                format!("    let ffi_owned_{clean} = unsafe {{ &*{name} }};"),
                format!(
                    "    let sdk_{clean} = flight_sdk::ByteReader {{ view: &ffi_owned_{clean}.bytes, offset: ffi_owned_{clean}.offset }};"
                ),
            ],
            call_expr: format!("&sdk_{clean}"),
        });
    }
    if ty == "&mut ByteReader<>" || ty == "&mut ByteReader" {
        let clean = get_binding_name(name);
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*mut FfiOwnedByteReader".to_string())],
            bindings: vec![
                format!("    assert!(!{name}.is_null(), \"{name} must be a byte-reader handle\");"),
                format!("    let ffi_owned_{clean} = unsafe {{ &mut *{name} }};"),
                format!(
                    "    let mut sdk_{clean} = flight_sdk::ByteReader {{ view: &ffi_owned_{clean}.bytes, offset: ffi_owned_{clean}.offset }};"
                ),
            ],
            call_expr: format!("&mut sdk_{clean}"),
        });
    }

    // The three public format detectors consume a byte view synchronously. C supplies one
    // borrowed pointer/length pair; using the typed-array arm preserves the exact view window and
    // never constructs or retains an SDK ArrayBuffer identity.
    let byte_data = match lifetime_data_ty {
        "AudioMimeTypeData" => Some(("AudioMimeTypeData", "AudioMimeTypeUint8Array", "data")),
        "FontFormatData" => Some(("FontFormatData", "FontFormatUint8Array", "bytes")),
        "VideoMimeTypeData" => Some(("VideoMimeTypeData", "VideoMimeTypeUint8Array", "data")),
        _ => None,
    };
    if let Some((data_ty, view_ty, field)) = byte_data {
        let ptr_name = "data_ptr".to_string();
        let len_name = "data_len".to_string();
        return Some(MappedParam {
            ffi_params: vec![
                (ptr_name.clone(), "*const u8".to_string()),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: Vec::new(),
            call_expr: format!(
                "flight_sdk::{data_ty}::Uint8Array(flight_sdk::{view_ty} {{ {field}: unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }} }})"
            ),
        });
    }

    // FileAtomicWriteData is consumed only while the provider future is constructed. Kind 0 is a
    // byte view and kind 1 is UTF-8 text; every other discriminant is rejected inside the async
    // wrapper's panic boundary before provider code runs.
    if lifetime_data_ty == "FileAtomicWriteData" {
        let kind_name = format!("{name}_kind");
        let ptr_name = "data_ptr".to_string();
        let len_name = "data_len".to_string();
        return Some(MappedParam {
            ffi_params: vec![
                (kind_name.clone(), "u32".to_string()),
                (ptr_name.clone(), "*const u8".to_string()),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: Vec::new(),
            call_expr: format!(
                "match {kind_name} {{ 0 => flight_sdk::FileAtomicWriteData::Bytes(flight_sdk::FileAtomicWriteBytes {{ data: unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }} }}), 1 => flight_sdk::FileAtomicWriteData::Text(flight_sdk::FileAtomicWriteText {{ data: std::str::from_utf8(unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }}).expect(\"atomic text data must be valid UTF-8\") }}), _ => panic!(\"invalid FileAtomicWriteData kind\") }}"
            ),
        });
    }

    // `None` inherits the parent channel, `Some(None)` clears it and `Some(Some(text))` replaces
    // it. The explicit outer flag plus nullable text pointer preserves all three states.
    if ty == "Option<Option<String>>" {
        let present_name = format!("{name}_present");
        return Some(MappedParam {
            ffi_params: vec![
                (present_name.clone(), "bool".to_string()),
                (name.to_string(), "*const std::ffi::c_char".to_string()),
            ],
            bindings: Vec::new(),
            call_expr: format!(
                "if !{present_name} {{ None }} else if {name}.is_null() {{ Some(None) }} else {{ Some(Some(unsafe {{ std::ffi::CStr::from_ptr({name}) }}.to_str().expect(\"nested optional string must be valid UTF-8\").to_owned())) }}"
            ),
        });
    }

    // RequirementFacet is repr(u8) in the Rust IR, while every C enum lane is a checked u32.
    if ty == "RequirementFacet" {
        let binding = format!("{}_enum", get_binding_name(name));
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), "u32".to_string())],
            bindings: vec![format!(
                "    let {binding} = match ffi_enum_from_u32!({name}, [flight_sdk::RequirementFacet::CompressionKind, flight_sdk::RequirementFacet::DocumentFormat, flight_sdk::RequirementFacet::Physics2DJointKind, flight_sdk::RequirementFacet::SceneBlendMode, flight_sdk::RequirementFacet::SceneMaterialKind, flight_sdk::RequirementFacet::SceneModifierKind, flight_sdk::RequirementFacet::SceneNodeKind, flight_sdk::RequirementFacet::SceneResourceMimeType, flight_sdk::RequirementFacet::SceneShapeCommand, flight_sdk::RequirementFacet::SceneTextureSourceKind]) {{ Some(value) => value, None => panic!(\"{name} must be a RequirementFacet discriminant, got {{}}\", {name}) }};"
            )],
            call_expr: binding,
        });
    }

    // Option<&mut Vec<ImportDiagnostic>> -> a nullable, registered diagnostics list. NULL does not collect.
    if ty == "Option<&mut Vec<ImportDiagnostic>>" {
        return mapped_single(
            name,
            "*mut FfiImportDiagnosticList",
            format!("unsafe {{ ffi_import_diagnostic_list_values({name}) }}"),
        );
    }

    // Requirement callbacks receive a provenance-checked list handle. NULL preserves the SDK's
    // optional no-op sink, while callback-scoped handles are invalidated on return.
    if ty == "Option<&mut Vec<Requirement>>" {
        return mapped_single(
            name,
            "*mut FfiRequirementList",
            format!("unsafe {{ ffi_requirement_list_values({name}) }}"),
        );
    }

    // ShapeBoundsContext is an open, stateful public trait. Its C carrier is a caller-owned context
    // pointer plus a complete typed vtable; validation happens before any callback can mutate it.
    if ty == "&mut dyn ShapeBoundsContext" {
        let clean = get_binding_name(name);
        let context_ptr = format!("{name}_ptr");
        let vtable = format!("{name}_vtable");
        return Some(MappedParam {
            ffi_params: vec![
                (context_ptr.clone(), "*mut std::ffi::c_void".to_string()),
                (
                    vtable.clone(),
                    "*const FfiShapeBoundsContextVTable".to_string(),
                ),
            ],
            bindings: vec![format!(
                "    let Some(mut ffi_{clean}) = (unsafe {{ FfiShapeBoundsContext::new({context_ptr}, {vtable}) }}) else {{ return false; }};"
            )],
            call_expr: format!("&mut ffi_{clean}"),
        });
    }

    // &str / &'static str -> *const c_char; NULL or invalid UTF-8 is refused, never read as "".
    if ty == "&str" || ty == "&'static str" {
        return Some(required_text_param(name, false));
    }

    // &String / &Kind -> *const c_char, refused the same way; the text is copied into a String that
    // lives for the call, so a kind or label crosses as text rather than a Rust String pointer.
    if ty == "&String" || ty == "&Kind" {
        let mut mapped = required_text_param(name, true);
        mapped.call_expr = format!("&{}", mapped.call_expr);
        return Some(mapped);
    }

    // Option<f64> -> f64 with NaN sentinel
    if ty == "Option<f64>" {
        return mapped_single(
            name,
            "f64",
            format!("if {name}.is_nan() {{ None }} else {{ Some({name}) }}"),
        );
    }

    // Option<bool> -> i32 with -1 sentinel
    if ty == "Option<bool>" {
        return mapped_single(
            name,
            "i32",
            format!("if {name} < 0 {{ None }} else {{ Some({name} != 0) }}"),
        );
    }

    // Option<i32> -> i32 with i32::MIN sentinel
    if ty == "Option<i32>" {
        return mapped_single(
            name,
            "i32",
            format!("if {name} == i32::MIN {{ None }} else {{ Some({name}) }}"),
        );
    }

    // Option<&str> / Option<String> -> nullable *const c_char: NULL is None; invalid UTF-8 is
    // refused with the wrapper's sentinel.
    if ty == "Option<&str>" || ty == "Option<String>" {
        let clean = get_binding_name(name);
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const std::ffi::c_char".to_string())],
            bindings: vec![format!(
                "    let ffi_text_{clean} = if {name}.is_null() {{ None }} else {{ match unsafe {{ ffi_c_str({name}) }} {{ Some(text) => Some(text), None => {{ {INVALID_NODE_RETURN} }} }} }};"
            )],
            call_expr: if ty == "Option<String>" {
                format!("ffi_text_{clean}.map(str::to_string)")
            } else {
                format!("ffi_text_{clean}")
            },
        });
    }

    // Option<&String> / Option<&Kind> -> nullable *const c_char: NULL is None; invalid UTF-8 is
    // refused; present text is copied into a String that lives for the call.
    if ty == "Option<&String>" || ty == "Option<&Kind>" {
        let clean = get_binding_name(name);
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), "*const std::ffi::c_char".to_string())],
            bindings: vec![format!(
                "    let ffi_owned_{clean} = if {name}.is_null() {{ None }} else {{ match unsafe {{ ffi_c_str({name}) }} {{ Some(text) => Some(text.to_string()), None => {{ {INVALID_NODE_RETURN} }} }} }};"
            )],
            call_expr: format!("ffi_owned_{clean}.as_ref()"),
        });
    }

    // Option<&[T]> -> nullable pointer + length for scalar T
    if let Some(inner) = ty.strip_prefix("Option<&[") {
        if let Some(inner) = inner.strip_suffix("]>") {
            let inner = inner.trim();
            if is_scalar(inner) {
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                return Some(MappedParam {
                    ffi_params: vec![
                        (ptr_name.clone(), format!("*const {inner}")),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: Vec::new(),
                    call_expr: format!(
                        "if {ptr_name}.is_null() && {len_name} == 0 {{ None }} else {{ Some(unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }}) }}"
                    ),
                });
            }
        }
    }

    // Option<&[Ref<T>]> -> nullable array of opaque Ref handles + length. Each handle points to
    // the boxed Ref value produced by this FFI, so clone the handles into contiguous Rust Refs
    // rather than reinterpreting the handle pointers as Arc storage.
    if let Some(inner) = ty.strip_prefix("Option<&[") {
        if let Some(inner) = inner.strip_suffix("]>") {
            if let Some(ref_inner) = supported_ref_inner(inner.trim()) {
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                let binding_name = format!("{}_refs", name.trim_start_matches('_'));
                let element_ty = format!("flight_sdk::Ref<{}>", qualify_type(ref_inner));
                return Some(MappedParam {
                    ffi_params: vec![
                        (
                            ptr_name.clone(),
                            "*const *const std::ffi::c_void".to_string(),
                        ),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: vec![
                        format!(
                            "    assert!(!{ptr_name}.is_null() || {len_name} == 0, \"null Ref slice must have length zero\");"
                        ),
                        format!(
                            "    let {binding_name}: Option<Vec<{element_ty}>> = if {ptr_name}.is_null() {{ None }} else {{ Some(unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }}.iter().map(|handle| {{ assert!(!(*handle).is_null(), \"Ref slice contains a null handle\"); unsafe {{ &*(*handle as *const {element_ty}) }}.clone() }}).collect()) }};"
                        ),
                    ],
                    call_expr: format!("{binding_name}.as_deref()"),
                });
            }
        }
    }

    // Option<&mut [T]> -> nullable pointer + length for scalar T
    if let Some(inner) = ty.strip_prefix("Option<&mut [") {
        if let Some(inner) = inner.strip_suffix("]>") {
            let inner = inner.trim();
            if is_scalar(inner) {
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                return Some(MappedParam {
                    ffi_params: vec![
                        (ptr_name.clone(), format!("*mut {inner}")),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: Vec::new(),
                    call_expr: format!(
                        "if {ptr_name}.is_null() && {len_name} == 0 {{ None }} else {{ Some(unsafe {{ ffi_slice_from_raw_parts_mut({ptr_name}, {len_name}) }}) }}"
                    ),
                });
            }
        }
    }

    // Option<&mut T> -> nullable *mut T
    if let Some(inner) = ty.strip_prefix("Option<&mut ") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if !inner.starts_with('[') && !is_ffi_incompatible(inner) && !is_scalar(inner) {
                let qualified = qualify_type(inner);
                return mapped_single(
                    name,
                    &format!("*mut {qualified}"),
                    format!(
                        "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &mut *{name} }}) }}"
                    ),
                );
            }
        }
    }

    // Option<&T> -> nullable *const T
    if let Some(inner) = ty.strip_prefix("Option<&") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if inner != "str"
                && !inner.starts_with('[')
                && !is_ffi_incompatible(inner)
                && !is_scalar(inner)
            {
                let qualified = qualify_type(inner);
                return mapped_single(
                    name,
                    &format!("*const {qualified}"),
                    format!(
                        "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &*{name} }}) }}"
                    ),
                );
            }
        }
    }

    // Option<f32> -> f32 with NaN sentinel
    if ty == "Option<f32>" {
        return mapped_single(
            name,
            "f32",
            format!("if {name}.is_nan() {{ None }} else {{ Some({name}) }}"),
        );
    }

    // Option<u32> -> i64 with -1 sentinel
    if ty == "Option<u32>" {
        return mapped_single(
            name,
            "i64",
            format!("if {name} < 0 {{ None }} else {{ Some({name} as u32) }}"),
        );
    }

    // Option<usize> -> i64 with -1 sentinel
    if ty == "Option<usize>" {
        return mapped_single(
            name,
            "i64",
            format!("if {name} < 0 {{ None }} else {{ Some({name} as usize) }}"),
        );
    }

    // Option<enum> -> i32 with -1 sentinel
    if let Some(inner) = ty.strip_prefix("Option<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if is_known_enum(inner) {
                // -1 is None; any other value must be a real discriminant, checked before the enum
                // exists. A caller passing anything else has violated the ABI.
                let label = name.trim_start_matches("r#");
                let binding = format!("{}_enum", get_binding_name(name));
                let conversion = get_enum_conversion(inner, "raw");
                return Some(MappedParam {
                    ffi_params: vec![(name.to_string(), "i32".to_string())],
                    bindings: vec![format!(
                        "    let {binding} = match {name} {{ -1 => None, raw => match u32::try_from(raw).ok().and_then(|raw| {conversion}) {{ Some(value) => Some(value), None => panic!(\"{label} must be -1 or a {inner} discriminant, got {{}}\", {name}) }} }};"
                    )],
                    call_expr: binding,
                });
            }
        }
    }

    // &mut Ref<T> -> *mut c_void (opaque handle to Arc<RwLock<T>>)
    if let Some(inner) = ty.strip_prefix("&mut Ref<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if !inner.contains('<') && !inner.contains("::") {
                let qualified = qualify_type(inner);
                return mapped_single(
                    name,
                    "*mut std::ffi::c_void",
                    format!("unsafe {{ &mut *({name} as *mut flight_sdk::Ref<{qualified}>) }}"),
                );
            }
        }
    }

    // &Ref<T> -> *const c_void (opaque handle to Arc<RwLock<T>>)
    if let Some(inner) = ty.strip_prefix("&Ref<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if !inner.contains('<') && !inner.contains("::") {
                let qualified = qualify_type(inner);
                return mapped_single(
                    name,
                    "*const std::ffi::c_void",
                    format!("unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}"),
                );
            }
        }
    }

    // &mut [T; N] -> *mut T (fixed-size array, no length needed)
    if let Some(inner) = ty.strip_prefix("&mut [") {
        if let Some(inner) = inner.strip_suffix(']') {
            let inner = inner.trim();
            if let Some((elem, size_str)) = inner.split_once(';') {
                let elem = elem.trim();
                let size_str = size_str.trim();
                if size_str.parse::<usize>().is_ok()
                    && (is_scalar(elem)
                        || (!is_ffi_incompatible(elem)
                            && !elem.contains('<')
                            && !elem.starts_with('&')
                            && !elem.starts_with('[')))
                {
                    let qualified = qualify_type(elem);
                    return mapped_single(
                        name,
                        &format!("*mut {qualified}"),
                        format!("unsafe {{ &mut *({name} as *mut [{qualified}; {size_str}]) }}"),
                    );
                }
            }
        }
    }

    // &[T; N] -> *const T (fixed-size array, no length needed)
    if let Some(inner) = ty.strip_prefix("&[") {
        if let Some(inner) = inner.strip_suffix(']') {
            let inner = inner.trim();
            if let Some((elem, size_str)) = inner.split_once(';') {
                let elem = elem.trim();
                let size_str = size_str.trim();
                if size_str.parse::<usize>().is_ok()
                    && (is_scalar(elem)
                        || (!is_ffi_incompatible(elem)
                            && !elem.contains('<')
                            && !elem.starts_with('&')
                            && !elem.starts_with('[')))
                {
                    let qualified = qualify_type(elem);
                    return mapped_single(
                        name,
                        &format!("*const {qualified}"),
                        format!("unsafe {{ &*({name} as *const [{qualified}; {size_str}]) }}"),
                    );
                }
            }
        }
    }

    // Option<XRef> by value, where `XRef = Ref<dyn X>` names an opaque trait handle -> nullable
    // pointer to the caller's `XRef` (the value `flight_free_x_ref` releases), cloned for the call.
    if let Some(inner) = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        let inner = inner.trim();
        if DYN_OPAQUE_TRAITS.iter().any(|(_, alias)| *alias == inner) {
            let qualified = qualify_type(inner);
            return mapped_single(
                name,
                "*const std::ffi::c_void",
                format!(
                    "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ (*({name} as *const {qualified})).clone() }}) }}"
                ),
            );
        }
    }

    // &[String] and open string aliases -> arrays of validated NUL-terminated C strings copied
    // into Rust-owned Strings for the call. Never reinterpret caller memory as Rust String structs.
    if matches!(ty, "&[String]" | "&[PermissionName]" | "&[TrayIconSource]") {
        let ptr_name = format!("{name}_ptr");
        let len_name = format!("{name}_len");
        let binding_name = format!("{}_strings", name.trim_start_matches('_'));
        return Some(MappedParam {
            ffi_params: vec![
                (
                    ptr_name.clone(),
                    "*const *const std::ffi::c_char".to_string(),
                ),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: vec![format!(
                "    let {binding_name} = unsafe {{ ffi_owned_c_string_array({ptr_name}, {len_name}) }};"
            )],
            call_expr: format!("&{binding_name}"),
        });
    }

    // TextureContainerFormat is a closed string union at the TypeScript boundary. Copy and parse
    // those strings instead of requiring callers to construct an array of Rust enum values.
    if ty == "&[TextureContainerFormat]" {
        let ptr_name = format!("{name}_ptr");
        let len_name = format!("{name}_len");
        let binding_name = format!("{}_values", name.trim_start_matches('_'));
        return Some(MappedParam {
            ffi_params: vec![
                (
                    ptr_name.clone(),
                    "*const *const std::ffi::c_char".to_string(),
                ),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: vec![format!(
                "    let {binding_name} = unsafe {{ ffi_owned_c_string_array({ptr_name}, {len_name}) }}.iter().map(|value| flight_sdk::texture_formats::contract::parse_texture_container_format(value).expect(\"unsupported TextureContainerFormat string\")).collect::<Vec<_>>();"
            )],
            call_expr: format!("&{binding_name}"),
        });
    }

    // &[&str] -> array of borrowed NUL-terminated C strings + length, decoded like a `&str`
    // parameter for the duration of the SDK call.
    if ty == "&[&str]" {
        let ptr_name = format!("{name}_ptr");
        let len_name = format!("{name}_len");
        let binding_name = format!("{}_strs", name.trim_start_matches('_'));
        return Some(MappedParam {
            ffi_params: vec![
                (
                    ptr_name.clone(),
                    "*const *const std::ffi::c_char".to_string(),
                ),
                (len_name.clone(), "usize".to_string()),
            ],
            bindings: vec![
                format!(
                    "    let {binding_name}_ptrs: &[*const std::ffi::c_char] = unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }};"
                ),
                format!(
                    "    let {binding_name}: Vec<&str> = {binding_name}_ptrs.iter().map(|text| {{ assert!(!(*text).is_null(), \"string array contains a null pointer\"); unsafe {{ std::ffi::CStr::from_ptr(*text) }}.to_str().unwrap_or(\"\") }}).collect();"
                ),
            ],
            call_expr: format!("&{binding_name}"),
        });
    }

    // &[Ref<T>] -> array of opaque Ref handles + length. Preserve caller ownership by cloning
    // each boxed Ref handle for the duration of the SDK call.
    // A slice of an opaque dyn alias (`&[EffectRef]`) is the same array of `Ref<dyn Trait>` handles,
    // never a raw run of fat `Arc` values a C caller cannot build.
    if let Some(inner) = ty.strip_prefix("&[") {
        if let Some(inner) = inner.strip_suffix(']') {
            let opaque_alias = DYN_OPAQUE_TRAITS
                .iter()
                .find(|(_, alias)| *alias == inner.trim())
                .map(|(_, alias)| qualify_type(alias));
            let ref_element = supported_ref_inner(inner.trim())
                .map(|ref_inner| format!("flight_sdk::Ref<{}>", qualify_type(ref_inner)));
            if let Some(element_ty) = ref_element.or(opaque_alias) {
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                let binding_name = format!("{}_refs", name.trim_start_matches('_'));
                return Some(MappedParam {
                    ffi_params: vec![
                        (
                            ptr_name.clone(),
                            "*const *const std::ffi::c_void".to_string(),
                        ),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: vec![
                        format!(
                            "    assert!(!{ptr_name}.is_null() || {len_name} == 0, \"null Ref slice must have length zero\");"
                        ),
                        format!(
                            "    let {binding_name}_handles: &[*const std::ffi::c_void] = unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }};"
                        ),
                        format!(
                            "    let {binding_name}: Vec<{element_ty}> = {binding_name}_handles.iter().map(|handle| {{ assert!(!(*handle).is_null(), \"Ref slice contains a null handle\"); unsafe {{ &*(*handle as *const {element_ty}) }}.clone() }}).collect();"
                        ),
                    ],
                    call_expr: format!("&{binding_name}"),
                });
            }
        }
    }

    if let Some(Some(mapped)) = map_generic_carrier_param(name, ty) {
        return Some(mapped);
    }

    // &mut Vec<T>, Option<&mut Vec<T>>, &Vec<T> and non-scalar &[T], &mut [T] and Option<&[T]>
    // of a VEC_HANDLE_ELEMENTS element -> the plain Vec<T> handle family, so that element has one
    // C representation.
    if let Some((shape, spec)) = vec_handle_param_spec(ty) {
        let clean = get_binding_name(name);
        let slug = &spec.slug;
        let (pointer, accessor) = match shape {
            VecHandleShape::MutVec | VecHandleShape::OptionMutVec | VecHandleShape::MutSlice => {
                ("*mut", "values")
            }
            _ => ("*const", "values_ref"),
        };
        let binding = match shape {
            VecHandleShape::OptionMutVec => format!(
                "    let {clean}_values = if {name}.is_null() {{ None }} else {{ let Some(values) = (unsafe {{ ffi_vec_{slug}_{accessor}({name}) }}) else {{ {INVALID_NODE_RETURN} }}; Some(values) }};"
            ),
            VecHandleShape::OptionSlice => format!(
                "    let {clean}_values = if {name}.is_null() {{ None }} else {{ let Some(values) = (unsafe {{ ffi_vec_{slug}_{accessor}({name}) }}) else {{ {INVALID_NODE_RETURN} }}; Some(values.as_slice()) }};"
            ),
            _ => format!(
                "    let Some({clean}_values) = (unsafe {{ ffi_vec_{slug}_{accessor}({name}) }}) else {{ {INVALID_NODE_RETURN} }};"
            ),
        };
        let call_expr = match shape {
            VecHandleShape::Slice => format!("{clean}_values.as_slice()"),
            VecHandleShape::MutSlice => format!("{clean}_values.as_mut_slice()"),
            _ => format!("{clean}_values"),
        };
        return Some(MappedParam {
            ffi_params: vec![(
                name.to_string(),
                format!("{pointer} FfiVecHandle<{}>", spec.elem_ty),
            )],
            bindings: vec![binding],
            call_expr,
        });
    }

    // &mut [T] -> (*mut T, usize)
    if let Some(inner) = ty.strip_prefix("&mut [") {
        if let Some(inner) = inner.strip_suffix(']') {
            let inner = inner.trim();
            if is_scalar(inner)
                || (!is_ffi_incompatible(inner)
                    && !inner.contains('<')
                    && !inner.contains(';')
                    && !inner.contains('[')
                    && !inner.starts_with('&'))
            {
                let qualified = qualify_type(inner);
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                return Some(MappedParam {
                    ffi_params: vec![
                        (ptr_name.clone(), format!("*mut {qualified}")),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: Vec::new(),
                    call_expr: format!(
                        "unsafe {{ ffi_slice_from_raw_parts_mut({ptr_name}, {len_name}) }}"
                    ),
                });
            }
        }
    }

    // &[T] -> (*const T, usize)
    if let Some(inner) = ty.strip_prefix("&[") {
        if let Some(inner) = inner.strip_suffix(']') {
            let inner = inner.trim();
            if is_scalar(inner)
                || (!is_ffi_incompatible(inner)
                    && !inner.contains('<')
                    && !inner.contains(';')
                    && !inner.contains('[')
                    && !inner.starts_with('&'))
            {
                // PbrUvSet is a u32 alias. Expose the scalar element so C can
                // pass caller-owned indices and reachability can see that input.
                let qualified = qualify_type(if inner == "PbrUvSet" { "u32" } else { inner });
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                return Some(MappedParam {
                    ffi_params: vec![
                        (ptr_name.clone(), format!("*const {qualified}")),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: Vec::new(),
                    call_expr: format!(
                        "unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }}"
                    ),
                });
            }
        }
    }

    // &dyn Trait / &mut dyn Trait -> opaque handle (Strategy A: NodeRef, Node2DRef, Node3DRef)
    // These need special handling: the RwLock guard must outlive the function call,
    // so we can't inline the expression. Instead we mark them as DynOpaque and handle
    // them in generate_ffi_wrapper's body generation.
    if let Some(trait_name) = extract_dyn_trait(ty) {
        if DYN_OPAQUE_TRAITS.iter().any(|(n, _)| *n == trait_name) {
            let clean = get_binding_name(name);
            return Some(MappedParam {
                ffi_params: vec![(
                    name.to_string(),
                    if ty.starts_with("&mut ") {
                        "*mut std::ffi::c_void".to_string()
                    } else {
                        "*const std::ffi::c_void".to_string()
                    },
                )],
                bindings: Vec::new(),
                call_expr: format!("dyn_{clean}"),
            });
        }
    }

    // &mut Vec<Ref<T>> -> an exact opaque handle family. C sees void*, while the generated Rust
    // ABI keeps distinct generic pointer types and validates a per-type tag before exposing values.
    if let Some(spec) = vec_ref_handle_spec(ty) {
        let handle_ty = format!("FfiVecRefHandle<{}>", spec.inner_ty);
        return mapped_single(
            name,
            &format!("*mut {handle_ty}"),
            format!("unsafe {{ ffi_vec_ref_{}_values({name}) }}", spec.slug),
        );
    }

    // &mut Vec<String> / &Vec<String> -> the tagged text list handle; NULL or another family's
    // handle refuses the call before any text is read.
    let text_list = match ty {
        "&mut Vec<String>" => Some(true),
        "&Vec<String>" => Some(false),
        _ => None,
    };
    if let Some(mutable) = text_list {
        let clean = get_binding_name(name);
        let (pointer, values) = if mutable {
            ("*mut", "ffi_vec_string_values")
        } else {
            ("*const", "ffi_vec_string_values_ref")
        };
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), format!("{pointer} FfiVecHandle<String>"))],
            bindings: vec![format!(
                "    let Some(ffi_vec_{clean}) = (unsafe {{ {values}({name}) }}) else {{ {INVALID_NODE_RETURN} }};"
            )],
            call_expr: format!("ffi_vec_{clean}"),
        });
    }

    // &mut Vec<T> -> *mut c_void (opaque handle)
    if let Some(inner) = ty.strip_prefix("&mut Vec<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if is_scalar(inner)
                || is_known_enum(inner)
                || (!is_ffi_incompatible(inner) && !inner.contains('<'))
            {
                let qualified_inner = qualify_type(inner);
                return mapped_non_null(
                    name,
                    "*mut std::ffi::c_void",
                    format!("unsafe {{ &mut *({name} as *mut Vec<{qualified_inner}>) }}"),
                );
            }
        }
    }
    // &Vec<T> -> *const c_void (opaque handle)
    if let Some(inner) = ty.strip_prefix("&Vec<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if is_scalar(inner)
                || is_known_enum(inner)
                || (!is_ffi_incompatible(inner) && !inner.contains('<'))
            {
                let qualified_inner = qualify_type(inner);
                return mapped_non_null(
                    name,
                    "*const std::ffi::c_void",
                    format!("unsafe {{ &*({name} as *const Vec<{qualified_inner}>) }}"),
                );
            }
        }
    }

    // Vec<T> owned param -> *mut c_void (takes ownership of boxed Vec)
    if let Some(inner) = ty.strip_prefix("Vec<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if is_scalar(inner)
                || is_known_enum(inner)
                || (!is_ffi_incompatible(inner) && !inner.contains('<'))
            {
                let qualified_inner = qualify_type(inner);
                let qualified = format!("Vec<{qualified_inner}>");
                if !has_owned_producer(&qualified) {
                    return None;
                }
                return mapped_taken(
                    name,
                    "*mut std::ffi::c_void",
                    Some(&qualified),
                    format!("unsafe {{ *Box::from_raw({name} as *mut Vec<{qualified_inner}>) }}"),
                );
            }
        }
    }

    // Ref<T> owned -> *const c_void (caller passes a cloned Arc)
    if let Some(inner) = ty.strip_prefix("Ref<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if !inner.contains("dyn ") && !inner.contains('<') && !inner.contains("::") {
                let qualified = qualify_type(inner);
                return mapped_non_null(
                    name,
                    "*const std::ffi::c_void",
                    format!(
                        "unsafe {{ (*({name} as *const flight_sdk::Ref<{qualified}>)).clone() }}"
                    ),
                );
            }
        }
    }

    // Option<Ref<T>> -> nullable *const c_void
    if let Some(inner) = ty.strip_prefix("Option<Ref<") {
        if let Some(inner) = inner.strip_suffix(">>") {
            let inner = inner.trim();
            if (!inner.contains("dyn ") || is_opaque_dyn(inner))
                && !inner.contains('<')
                && !inner.contains("::")
            {
                let qualified = qualify_type(inner);
                return mapped_single(
                    name,
                    "*const std::ffi::c_void",
                    format!(
                        "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ (*({name} as *const flight_sdk::Ref<{qualified}>)).clone() }}) }}"
                    ),
                );
            }
        }
    }

    // Option<&Ref<T>> -> nullable *const c_void
    if let Some(inner) = ty.strip_prefix("Option<&Ref<") {
        if let Some(inner) = inner.strip_suffix(">>") {
            let inner = inner.trim();
            if (!inner.contains("dyn ") || is_opaque_dyn(inner))
                && !inner.contains('<')
                && !inner.contains("::")
            {
                let qualified = qualify_type(inner);
                return mapped_single(
                    name,
                    "*const std::ffi::c_void",
                    format!(
                        "if {name}.is_null() {{ None }} else {{ Some(unsafe {{ &*({name} as *const flight_sdk::Ref<{qualified}>) }}) }}"
                    ),
                );
            }
        }
    }

    // Box<TypedArray> -> (*mut T, usize) taking ownership
    if let Some(inner) = ty.strip_prefix("Box<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            let resolved_inner = resolve_type_alias(inner);
            if let Some(slice_inner) = resolved_inner.strip_prefix('[') {
                if let Some(slice_inner) = slice_inner.strip_suffix(']') {
                    let elem = slice_inner.trim();
                    if is_scalar(elem) {
                        let ptr_name = format!("{name}_ptr");
                        let len_name = format!("{name}_len");
                        return Some(MappedParam {
                            ffi_params: vec![
                                (ptr_name.clone(), format!("*mut {elem}")),
                                (len_name.clone(), "usize".to_string()),
                            ],
                            bindings: Vec::new(),
                            call_expr: format!(
                                "if {len_name} == 0 {{ Vec::new().into_boxed_slice() }} else {{ assert!(!{ptr_name}.is_null(), \"null owned slice must have length zero\"); unsafe {{ Vec::from_raw_parts({ptr_name}, {len_name}, {len_name}) }}.into_boxed_slice() }}"
                            ),
                        });
                    }
                }
            }
        }
    }

    // Option<&[T]> for non-scalar struct types -> nullable pointer + length
    if let Some(inner) = ty.strip_prefix("Option<&[") {
        if let Some(inner) = inner.strip_suffix("]>") {
            let inner = inner.trim();
            if !is_scalar(inner)
                && !is_ffi_incompatible(inner)
                && !inner.contains('<')
                && !inner.contains(';')
                && !inner.contains('[')
                && !inner.starts_with('&')
            {
                let qualified = qualify_type(inner);
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                return Some(MappedParam {
                    ffi_params: vec![
                        (ptr_name.clone(), format!("*const {qualified}")),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: Vec::new(),
                    call_expr: format!(
                        "if {ptr_name}.is_null() && {len_name} == 0 {{ None }} else {{ Some(unsafe {{ ffi_slice_from_raw_parts({ptr_name}, {len_name}) }}) }}"
                    ),
                });
            }
        }
    }

    // Option<&mut [T]> for non-scalar struct types -> nullable pointer + length
    if let Some(inner) = ty.strip_prefix("Option<&mut [") {
        if let Some(inner) = inner.strip_suffix("]>") {
            let inner = inner.trim();
            if !is_scalar(inner)
                && !is_ffi_incompatible(inner)
                && !inner.contains('<')
                && !inner.contains(';')
                && !inner.contains('[')
                && !inner.starts_with('&')
            {
                let qualified = qualify_type(inner);
                let ptr_name = format!("{name}_ptr");
                let len_name = format!("{name}_len");
                return Some(MappedParam {
                    ffi_params: vec![
                        (ptr_name.clone(), format!("*mut {qualified}")),
                        (len_name.clone(), "usize".to_string()),
                    ],
                    bindings: Vec::new(),
                    call_expr: format!(
                        "if {ptr_name}.is_null() && {len_name} == 0 {{ None }} else {{ Some(unsafe {{ ffi_slice_from_raw_parts_mut({ptr_name}, {len_name}) }}) }}"
                    ),
                });
            }
        }
    }

    // Option<Arc<dyn Fn(args) -> ret>> -> nullable fn+ctx pair
    if let Some(inner) = ty.strip_prefix("Option<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let resolved_inner =
                strip_crate_paths(&strip_lifetimes(&resolve_type_alias(inner.trim())));
            if let Some(parsed) = parse_closure_param(&resolved_inner) {
                if parsed.is_arc
                    && parsed.params.iter().all(|(cty, _)| {
                        let resolved = strip_crate_paths(&resolve_type_alias(cty));
                        is_scalar(&resolved) || is_known_enum(&resolved)
                    })
                    && (parsed.ret == "void" || is_scalar(&parsed.ret))
                {
                    let fn_name = format!("{name}_fn");
                    let ctx_name = format!("{name}_ctx");
                    let mut ffi_fn_params = vec!["*mut std::ffi::c_void".to_string()];
                    let mut ffi_fn_args_str = Vec::new();
                    let mut outer_closure_params = Vec::new();
                    for (i, (cty, _)) in parsed.params.iter().enumerate() {
                        let resolved_cty = strip_crate_paths(&resolve_type_alias(cty));
                        let arg_name = format!("__a{i}");
                        if is_known_enum(&resolved_cty) {
                            ffi_fn_params.push("u32".to_string());
                            ffi_fn_args_str.push(format!("{arg_name} as u32"));
                            outer_closure_params
                                .push(format!("{arg_name}: {}", qualify_type(&resolved_cty)));
                        } else {
                            ffi_fn_params.push(resolved_cty.clone());
                            ffi_fn_args_str.push(arg_name.clone());
                            outer_closure_params.push(format!("{arg_name}: {resolved_cty}"));
                        }
                    }
                    let ffi_ret = if parsed.ret == "void" {
                        String::new()
                    } else {
                        format!(" -> {}", parsed.ret)
                    };
                    let ffi_fn_sig =
                        format!("extern \"C\" fn({}){ffi_ret}", ffi_fn_params.join(", "));
                    let outer_params_str = outer_closure_params.join(", ");
                    let arc_call_args = if ffi_fn_args_str.is_empty() {
                        "__guard.ctx()".to_string()
                    } else {
                        format!("__guard.ctx(), {}", ffi_fn_args_str.join(", "))
                    };
                    let option_fn_sig = format!("Option<{ffi_fn_sig}>");
                    let release_name = format!("{name}_release");
                    // A NULL callback retains nothing, so the context stays the caller's and its
                    // release never runs.
                    let closure_body = format!(
                        "match {fn_name} {{ None => None, Some(__f_inner) => {{ let __guard = FfiSignalCallbackRelease {{ ctx: {ctx_name} as usize, release: {release_name} }}; let __f = __f_inner as usize; Some(std::sync::Arc::new(move |{outer_params_str}| {{ let __fp: {ffi_fn_sig} = unsafe {{ std::mem::transmute(__f) }}; __fp({arc_call_args}) }})) }} }}"
                    );
                    return Some(MappedParam {
                        ffi_params: vec![
                            (fn_name, option_fn_sig),
                            (ctx_name, "*mut std::ffi::c_void".to_string()),
                            (release_name, FFI_RELEASE_FN_TYPE.to_string()),
                        ],
                        bindings: Vec::new(),
                        call_expr: closure_body,
                    });
                }
            }
        }
    }

    // &dyn Fn(args) -> ret / &mut dyn FnMut(args) -> ret -> extern "C" fn(*mut c_void, args) -> ret + *mut c_void
    if let Some(parsed) = parse_closure_param(ty) {
        let fn_name = format!("{name}_fn");
        let ctx_name = format!("{name}_ctx");
        let mut ffi_fn_params = vec!["*mut std::ffi::c_void".to_string()];
        let mut ffi_fn_args_str = Vec::new();
        let mut outer_closure_params = Vec::new();
        for (i, (cty, is_ref)) in parsed.params.iter().enumerate() {
            let resolved_cty = strip_crate_paths(&resolve_type_alias(cty));
            let arg_name = format!("__a{i}");
            if is_scalar(&resolved_cty) {
                ffi_fn_params.push(resolved_cty.clone());
                ffi_fn_args_str.push(arg_name.clone());
                outer_closure_params.push(format!("{arg_name}: {resolved_cty}"));
            } else if *is_ref && resolved_cty.starts_with("Ref<") {
                let inner = resolved_cty
                    .strip_prefix("Ref<")
                    .and_then(|s| s.strip_suffix('>'))
                    .unwrap_or(&resolved_cty);
                let qualified_inner = if inner.starts_with("dyn ") {
                    let trait_name = inner.strip_prefix("dyn ").unwrap();
                    format!("dyn {QUALIFIER}::{trait_name}")
                } else {
                    format!("{QUALIFIER}::{inner}")
                };
                let qualified_ref = format!("{QUALIFIER}::Ref<{qualified_inner}>");
                if let Some(spec) = node_return_spec(inner) {
                    let constructor =
                        node_handle_constructor(&spec, &format!("{arg_name}.clone()"));
                    ffi_fn_params.push("*const FlightNode".to_string());
                    ffi_fn_args_str.push(format!("&{constructor} as *const FlightNode"));
                } else {
                    ffi_fn_params.push("*const std::ffi::c_void".to_string());
                    ffi_fn_args_str
                        .push(format!("{arg_name} as *const _ as *const std::ffi::c_void"));
                }
                outer_closure_params.push(format!("{arg_name}: &{qualified_ref}"));
            } else if *is_ref && resolved_cty.starts_with('[') && resolved_cty.ends_with(']') {
                let elem = resolved_cty[1..resolved_cty.len() - 1].trim();
                if is_scalar(elem) {
                    ffi_fn_params.push(format!("*const {elem}"));
                    ffi_fn_params.push("usize".to_string());
                    ffi_fn_args_str.push(format!("{arg_name}.as_ptr()"));
                    ffi_fn_args_str.push(format!("{arg_name}.len()"));
                    outer_closure_params.push(format!("{arg_name}: &[{elem}]"));
                } else {
                    return None;
                }
            } else if *is_ref
                && !resolved_cty.contains('<')
                && !resolved_cty.contains("dyn ")
                && !resolved_cty.starts_with('[')
            {
                let qualified = qualify_type(&resolved_cty);
                ffi_fn_params.push(format!("*const {qualified}"));
                ffi_fn_args_str.push(format!("{arg_name} as *const _ as *const {qualified}"));
                outer_closure_params.push(format!("{arg_name}: &{qualified}"));
            } else {
                return None;
            }
        }
        // A callback may return an optional opaque value through a nullable owned box. The
        // callback transfers a non-null box to this wrapper, which consumes it before calling the
        // SDK. This is the callback-side counterpart of an owned opaque parameter.
        let opaque_option_return = parsed
            .ret
            .strip_prefix("Option<")
            .and_then(|rest| rest.strip_suffix('>'))
            .map(str::trim)
            .filter(|inner| {
                !inner.contains('<')
                    && !inner.contains("::")
                    && !is_scalar(inner)
                    && !is_known_enum(inner)
            })
            .and_then(qualify_opaque_type)
            .filter(|qualified| has_owned_producer(qualified));
        let ffi_ret = if parsed.ret == "void" {
            String::new()
        } else if is_scalar(&parsed.ret) {
            format!(" -> {}", parsed.ret)
        } else if let Some(qualified) = &opaque_option_return {
            format!(" -> *mut {qualified}")
        } else {
            return None;
        };
        let ffi_fn_sig = format!("extern \"C\" fn({}){ffi_ret}", ffi_fn_params.join(", "));
        let outer_params_str = outer_closure_params.join(", ");
        let inner_args = if ffi_fn_args_str.is_empty() {
            format!("{ctx_name}")
        } else {
            format!("{ctx_name}, {}", ffi_fn_args_str.join(", "))
        };
        let arc_call_args = if ffi_fn_args_str.is_empty() {
            "__guard.ctx()".to_string()
        } else {
            format!("__guard.ctx(), {}", ffi_fn_args_str.join(", "))
        };
        let direct_callback_call = if let Some(qualified) = &opaque_option_return {
            format!(
                "{{ let __value = ({fn_name})({inner_args}); if __value.is_null() {{ None }} else {{ Some(*unsafe {{ Box::from_raw(__value as *mut {qualified}) }}) }} }}"
            )
        } else {
            format!("({fn_name})({inner_args})")
        };
        let arc_callback_call = if let Some(qualified) = &opaque_option_return {
            format!(
                "{{ let __value = __fp({arc_call_args}); if __value.is_null() {{ None }} else {{ Some(*unsafe {{ Box::from_raw(__value as *mut {qualified}) }}) }} }}"
            )
        } else {
            format!("__fp({arc_call_args})")
        };
        // A retained (`Arc`) callback owns its context through a release guard: the SDK may keep
        // the closure past this call, so `{name}_release(ctx)` runs exactly once, when the SDK drops
        // its last handle to it. A borrowed (`&dyn Fn`) callback is only called during this call
        // and takes no release.
        let release_name = format!("{name}_release");
        let closure_body = if parsed.is_arc {
            format!(
                "{{ let __guard = FfiSignalCallbackRelease {{ ctx: {ctx_name} as usize, release: {release_name} }}; let __f = {fn_name} as usize; std::sync::Arc::new(move |{outer_params_str}| {{ let __fp: {ffi_fn_sig} = unsafe {{ std::mem::transmute(__f) }}; {arc_callback_call} }}) }}"
            )
        } else if parsed.is_mut {
            format!("&mut |{outer_params_str}| {direct_callback_call}")
        } else {
            format!("&|{outer_params_str}| {direct_callback_call}")
        };
        // A NULL callback is refused before anything is retained, so its context stays the
        // caller's and its release never runs.
        let bindings = vec![format!(
            "    let Some({fn_name}) = {fn_name} else {{ {INVALID_NODE_RETURN} }};"
        )];
        let mut ffi_params = vec![
            (fn_name, format!("Option<{ffi_fn_sig}>")),
            (ctx_name, "*mut std::ffi::c_void".to_string()),
        ];
        if parsed.is_arc {
            ffi_params.push((release_name, FFI_RELEASE_FN_TYPE.to_string()));
        }
        return Some(MappedParam {
            ffi_params,
            bindings,
            call_expr: closure_body,
        });
    }

    if let Some(mapped) = map_opaque_fallback_param(name, ty) {
        return Some(mapped);
    }

    if is_opaque_fallback_excluded(ty) {
        return None;
    }

    if is_ffi_incompatible(ty) {
        return None;
    }

    // &mut T -> *mut T
    if let Some(inner) = ty.strip_prefix("&mut ") {
        let inner = inner.trim();
        if inner == "str" || inner.starts_with('[') || is_ffi_incompatible(inner) {
            return None;
        }
        let qualified = qualify_type(inner);
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), format!("*mut {qualified}"))],
            bindings: vec![format!(
                "    if {name}.is_null() {{ {INVALID_NODE_RETURN} }}"
            )],
            call_expr: format!("unsafe {{ &mut *{name} }}"),
        });
    }

    // &T -> *const T
    if let Some(inner) = ty.strip_prefix('&') {
        let inner = inner.trim();
        if inner == "str" || inner.starts_with('[') || is_ffi_incompatible(inner) {
            return None;
        }
        let qualified = qualify_type(inner);
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), format!("*const {qualified}"))],
            bindings: vec![format!(
                "    if {name}.is_null() {{ {INVALID_NODE_RETURN} }}"
            )],
            call_expr: format!("unsafe {{ &*{name} }}"),
        });
    }

    // String param -> *const c_char; NULL or invalid UTF-8 is refused, never read as "".
    if ty == "String" {
        return Some(required_text_param(name, true));
    }
    // An open string alias (a provider-defined mode or kind) by value is owned text.
    if is_text_alias(ty) {
        return Some(required_text_param(name, true));
    }

    // Scalar types pass through
    if is_scalar(ty) {
        return mapped_single(name, ty, name.to_string());
    }

    // A direct enum is checked against its variants before it exists; any other value is a
    // programmer error.
    if is_known_enum(ty) {
        let label = name.trim_start_matches("r#");
        let binding = format!("{}_enum", get_binding_name(name));
        let conversion = get_enum_conversion(ty, name);
        return Some(MappedParam {
            ffi_params: vec![(name.to_string(), "u32".to_string())],
            bindings: vec![format!(
                "    let {binding} = match {conversion} {{ Some(value) => value, None => panic!(\"{label} must be a {ty} discriminant, got {{}}\", {name}) }};"
            )],
            call_expr: binding,
        });
    }

    // Owned fixed-size array [T; N] -> *const T
    if ty.starts_with('[') {
        if let Some(inner) = ty.strip_prefix('[') {
            if let Some(inner) = inner.strip_suffix(']') {
                if let Some((elem, size_str)) = inner.split_once(';') {
                    let elem = elem.trim();
                    let size_str = size_str.trim();
                    if size_str.parse::<usize>().is_ok()
                        && (is_scalar(elem)
                            || (!is_ffi_incompatible(elem)
                                && !elem.contains('<')
                                && !elem.starts_with('&')
                                && !elem.starts_with('[')))
                    {
                        // Only a `Copy` element type makes the array a plain copy.
                        if get_owned_param(elem) != Some(OwnedParam::Copied) {
                            return None;
                        }
                        let qualified = qualify_type(elem);
                        return mapped_non_null(
                            name,
                            &format!("*const {qualified}"),
                            format!("unsafe {{ *({name} as *const [{qualified}; {size_str}]) }}"),
                        );
                    }
                }
            }
        }
    }

    // A small, evidence-backed set of Clone data values has only a borrowed public producer. Clone
    // from a caller-retained typed pointer instead of inventing an owned box for it.
    if is_caller_retained_clone_type(ty) {
        let qualified = qualify_type(ty);
        return mapped_non_null(
            name,
            &format!("*const {qualified}"),
            format!("unsafe {{ (*{name}).clone() }}"),
        );
    }

    // Owned named T, by its proven ownership: a `Copy` value is copied from `*const T`, a
    // `Ref`/`Arc` alias is cloned from the caller's borrowed handle, and any other value consumes
    // a non-null box produced by another generated wrapper. A definition alone proves the Rust
    // ownership shape, never that C can construct the box.
    if !ty.contains('<') && !ty.contains("::") && !ty.starts_with('[') && !ty.starts_with('(') {
        let qualified = qualify_type(ty);
        let ownership = get_owned_param(ty).or_else(|| {
            TYPE_DEFINITIONS
                .get()
                .is_some_and(|definitions| definitions.contains_key(ty))
                .then_some(OwnedParam::Transferred)
        })?;
        return match ownership {
            OwnedParam::Copied => mapped_non_null(
                name,
                &format!("*const {qualified}"),
                format!("unsafe {{ *{name} }}"),
            ),
            OwnedParam::Cloned => mapped_non_null(
                name,
                &format!("*const {qualified}"),
                format!("unsafe {{ (*{name}).clone() }}"),
            ),
            OwnedParam::Transferred => {
                if !has_owned_producer(&qualified) {
                    return None;
                }
                mapped_taken(
                    name,
                    &format!("*mut {qualified}"),
                    Some(ty),
                    format!("*unsafe {{ Box::from_raw({name}) }}"),
                )
            }
        };
    }

    None
}

fn node_return_spec(inner: &str) -> Option<NodeReturnSpec> {
    let inner = inner.trim();
    let kind = match inner {
        "dyn Node" => NodeKind::Node,
        "dyn Node2D" => NodeKind::Node2D,
        "dyn Node3D" => NodeKind::Node3D,
        _ => *NODE_TYPES.get()?.get(inner)?,
    };
    let concrete = (!inner.starts_with("dyn ")).then(|| inner.to_string());
    return Some(NodeReturnSpec { kind, concrete });
}

fn node_ref_kind(ty: &str) -> Option<NodeKind> {
    let resolved = resolve_type_alias(ty.trim());
    let inner = resolved.strip_prefix("Ref<")?.strip_suffix('>')?;
    return node_return_spec(inner).map(|spec| spec.kind);
}

fn optional_node_ref_slice_kind(ty: &str) -> Option<NodeKind> {
    let ty = strip_crate_paths(&strip_lifetimes(ty.trim()));
    let inner = ty.strip_prefix("&[Option<")?.strip_suffix(">]")?.trim();
    node_ref_kind(inner)
}

fn map_return_to_ffi(ty: &str) -> Option<(String, FfiReturn)> {
    let ty = strip_crate_paths(&strip_lifetimes(&resolve_type_alias(ty.trim())));
    let ty = ty.as_str();

    if ty == "ByteReader" || ty == "ByteReader<>" {
        return Some((
            " -> *mut FfiOwnedByteReader".to_string(),
            FfiReturn::OwnedByteReaderReturn,
        ));
    }
    if ty == "&[EffectInput]" {
        return Some((
            " -> *mut std::ffi::c_void".to_string(),
            FfiReturn::EffectInputSliceReturn,
        ));
    }
    if ty == "&[&str]" {
        return Some((
            " -> *mut std::ffi::c_void".to_string(),
            FfiReturn::EffectKindSliceReturn,
        ));
    }

    // An `async fn` whose output has no completion lowering stays unlowered.
    if ty.starts_with(ASYNC_FN_OUTPUT) && async_future_output(ty).is_none() {
        return None;
    }
    // Provider future -> void return plus trailing `complete_fn` / `complete_ctx` parameters.
    if let Some((output, fallible)) = async_future_output(ty) {
        let output = output.as_str();
        // A unit output settles as `true`, so its completion value is a `bool`. An out round-trip
        // settles with the out box itself, so it needs that box's owned return.
        let out_ty = output
            .strip_prefix(ASYNC_OUT_MARKER)
            .and_then(|rest| rest.strip_prefix('<'))
            .and_then(|rest| rest.strip_suffix('>'));
        let value_source = match out_ty {
            Some(out_ty) => out_ty,
            None if output == "()" => "bool",
            None => output,
        };
        let (value_decl, value) = map_return_to_ffi(value_source)?;
        if let Some(out_ty) = out_ty
            && (!matches!(value, FfiReturn::BoxReturn)
                || !has_owned_producer(&qualify_type(out_ty)))
        {
            return None;
        }
        if !is_async_callback_value(&value) {
            return None;
        }
        let value_ty = value_decl.strip_prefix(" -> ")?.to_string();
        return Some((
            String::new(),
            FfiReturn::AsyncCallback(Box::new(AsyncCallbackSpec {
                value,
                value_ty,
                value_rust_ty: out_ty.unwrap_or(output).to_string(),
                fallible,
                out_round_trip: out_ty.is_some(),
            })),
        ));
    }

    if let Some(mapped) = map_generic_carrier_return(ty) {
        return mapped;
    }

    let optional_hash_map = ty
        .strip_prefix("Option<")
        .and_then(|rest| rest.strip_suffix('>'));
    let hash_map_ty = optional_hash_map.unwrap_or(ty).trim();
    if let Some((outer, arguments)) = outer_generic_parts(hash_map_ty) {
        if outer.rsplit("::").next().unwrap_or(outer) == "HashMap" {
            let arguments = split_generic_arguments(arguments)?;
            if arguments.len() == 2 && matches!(arguments[0].trim(), "String" | "u32" | "usize") {
                let key_ty = arguments[0].trim();
                let value_ty = arguments[1].trim();
                let spec = HashMapReturnSpec {
                    key_ty: key_ty.to_string(),
                    value_ty: qualify_opaque_type(value_ty)?,
                };
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    if optional_hash_map.is_some() {
                        FfiReturn::OptionHashMapReturn(spec)
                    } else {
                        FfiReturn::HashMapReturn(spec)
                    },
                ));
            }
        }
    }

    // Option<String> -> nullable *mut c_char
    if ty == "Option<String>" {
        return Some((
            " -> *mut std::ffi::c_char".to_string(),
            FfiReturn::OptionStringReturn,
        ));
    }

    // Every abstract or concrete node Ref returns the one opaque FlightNode carrier.
    if let Some(inner) = ty.strip_prefix("Ref<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if let Some(spec) = node_return_spec(inner) {
                return Some((
                    " -> *mut FlightNode".to_string(),
                    FfiReturn::NodeReturn(spec),
                ));
            }
        }
    }

    if let Some(inner) = ty.strip_prefix("Option<Ref<") {
        if let Some(inner) = inner.strip_suffix(">>") {
            let inner = inner.trim();
            if let Some(spec) = node_return_spec(inner) {
                return Some((
                    " -> *mut FlightNode".to_string(),
                    FfiReturn::OptionNodeReturn(spec),
                ));
            }
        }
    }

    // A heterogeneous node vector is one opaque node-array handle, never an array of raw Ref
    // carriers. Items recovered from it are ordinary owned FlightNode handles.
    if let Some(inner) = ty.strip_prefix("Vec<") {
        if let Some(inner) = inner.strip_suffix('>')
            && let Some(kind) = node_ref_kind(inner.trim())
        {
            return Some((
                " -> *mut FlightNodeArray".to_string(),
                FfiReturn::NodeArrayReturn(kind),
            ));
        }
    }

    // Ref<T> -> *mut c_void (boxed Arc handle)
    if let Some(inner) = ty.strip_prefix("Ref<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if qualify_opaque_type(inner).is_some() {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::ArcRefReturn,
                ));
            }
        }
    }

    // Option<Ref<T>> -> nullable *mut c_void
    if let Some(inner) = ty.strip_prefix("Option<Ref<") {
        if let Some(inner) = inner.strip_suffix(">>") {
            let inner = inner.trim();
            if qualify_opaque_type(inner).is_some() {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::OptionArcRefReturn,
                ));
            }
        }
    }

    // Vec<Ref<T>> -> *mut c_void (boxed Vec with result accessors)
    if let Some(inner) = ty.strip_prefix("Vec<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if let Some(ref_inner) = supported_ref_inner(inner) {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::VecReturn(VecReturnSpec {
                        element_ty: format!("flight_sdk::Ref<{}>", qualify_type(ref_inner)),
                        element_is_ref: true,
                    }),
                ));
            }
        }
    }

    // Vec<T> -> *mut c_void (boxed Vec with result accessors)
    if let Some(inner) = ty.strip_prefix("Vec<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if qualify_opaque_type(inner).is_some() {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::VecReturn(VecReturnSpec {
                        element_ty: qualify_opaque_type(inner).unwrap(),
                        element_is_ref: false,
                    }),
                ));
            }
        }
    }

    // Option<Vec<Ref<T>>> -> nullable *mut c_void
    if let Some(inner) = ty.strip_prefix("Option<Vec<") {
        if let Some(inner) = inner.strip_suffix(">>") {
            let inner = inner.trim();
            if let Some(ref_inner) = supported_ref_inner(inner) {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::OptionVecReturn(VecReturnSpec {
                        element_ty: format!("flight_sdk::Ref<{}>", qualify_type(ref_inner)),
                        element_is_ref: true,
                    }),
                ));
            }
        }
    }

    // Option<Vec<T>> -> nullable *mut c_void
    if let Some(inner) = ty.strip_prefix("Option<Vec<") {
        if let Some(inner) = inner.strip_suffix(">>") {
            let inner = inner.trim();
            if qualify_opaque_type(inner).is_some() {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::OptionVecReturn(VecReturnSpec {
                        element_ty: qualify_opaque_type(inner).unwrap(),
                        element_is_ref: false,
                    }),
                ));
            }
        }
    }

    // Scalar tuples return through typed out-parameters.
    if let Some(elements) = scalar_tuple_elements(ty) {
        return Some((String::new(), FfiReturn::TupleReturn(elements)));
    }

    // Signal<()> -> owned opaque handle (a cloned signal sharing the source's listeners), released
    // with flight_free_unit_signal; Option<Signal<()>> -> the same handle or null.
    if ty == "Signal<()>" {
        return Some((
            " -> *mut flight_sdk::Signal<()>".to_string(),
            FfiReturn::BoxReturn,
        ));
    }
    if ty == "Option<Signal<()>>" {
        return Some((
            " -> *mut flight_sdk::Signal<()>".to_string(),
            FfiReturn::OptionBoxReturn,
        ));
    }

    // Optional scalar tuples return a presence flag and write the same out-parameters.
    if let Some(elements) = ty
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
        .and_then(|inner| scalar_tuple_elements(inner.trim()))
    {
        return Some((
            " -> bool".to_string(),
            FfiReturn::OptionTupleReturn(elements),
        ));
    }

    // Box<[T]> (typed arrays) -> *mut c_void (opaque owned handle)
    if let Some(inner) = ty.strip_prefix("Box<[") {
        if let Some(inner) = inner.strip_suffix("]>") {
            let inner = inner.trim();
            if is_scalar(inner) {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::BoxSliceReturn(inner.to_string()),
                ));
            }
        }
    }

    // Option<Box<[T]>> -> nullable *mut c_void
    if let Some(inner) = ty.strip_prefix("Option<Box<[") {
        if let Some(inner) = inner.strip_suffix("]>>") {
            let inner = inner.trim();
            if is_scalar(inner) {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::OptionBoxSliceReturn(inner.to_string()),
                ));
            }
        }
    }

    // [T; N] fixed-size array -> *mut T (box the array)
    if ty.starts_with('[') {
        if let Some(inner) = ty.strip_prefix('[') {
            if let Some(inner) = inner.strip_suffix(']') {
                if let Some((elem, _size_str)) = inner.split_once(';') {
                    let elem = elem.trim();
                    if is_scalar(elem) {
                        return Some((format!(" -> *mut {ty}"), FfiReturn::BoxReturn));
                    }
                }
            }
        }
    }

    // Option<EnumType> -> i32 with -1 sentinel for None
    if let Some(inner) = ty.strip_prefix("Option<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if is_known_enum(inner) {
                return Some((" -> i32".to_string(), FfiReturn::OptionEnumReturn));
            }
        }
    }

    // Option<f32> -> f32 with NaN sentinel
    if ty == "Option<f32>" {
        return Some((" -> f32".to_string(), FfiReturn::OptionF32Return));
    }

    // Option<f64> -> f64 with NaN sentinel
    if ty == "Option<f64>" {
        return Some((" -> f64".to_string(), FfiReturn::OptionF64Return));
    }

    // Option<i32> -> i64 with i64::MIN sentinel
    if ty == "Option<i32>" {
        return Some((" -> i64".to_string(), FfiReturn::OptionI32Return));
    }

    // Option<u32>, Option<u16> and Option<u8> -> i64 with -1 sentinel; every value fits exactly.
    if matches!(ty, "Option<u32>" | "Option<u16>" | "Option<u8>") {
        return Some((" -> i64".to_string(), FfiReturn::OptionU32Return));
    }

    // Option<usize> -> i64 with -1 sentinel, matching the `Option<usize>` parameter.
    if ty == "Option<usize>" {
        return Some((" -> i64".to_string(), FfiReturn::OptionUsizeReturn));
    }

    // Option<bool> -> i32 with -1 sentinel (0 false, 1 true), matching the `Option<bool>` parameter
    if ty == "Option<bool>" {
        return Some((" -> i32".to_string(), FfiReturn::OptionBoolReturn));
    }

    // Option<&[T; N]> -> nullable *const T (pointer to caller's fixed array)
    if let Some(inner) = ty.strip_prefix("Option<&[") {
        if let Some(inner) = inner.strip_suffix("]>") {
            if let Some((elem, _size_str)) = inner.split_once(';') {
                let elem = elem.trim();
                if is_scalar(elem) {
                    return Some((format!(" -> *const {elem}"), FfiReturn::OptionRefReturn));
                }
            }
        }
    }

    // Option<&'static [T]> -> nullable ptr (returned as-is, caller must not free)
    if let Some(inner) = ty.strip_prefix("Option<&[") {
        if let Some(inner) = inner.strip_suffix("]>") {
            let inner = inner.trim();
            if is_scalar(inner) {
                return Some((format!(" -> *const {inner}"), FfiReturn::OptionRefReturn));
            }
        }
    }

    // Option<T> where T is a known non-generic struct -> nullable *mut T (boxed)
    if let Some(inner) = ty.strip_prefix("Option<") {
        if let Some(inner) = inner.strip_suffix('>') {
            let inner = inner.trim();
            if let Some(borrowed) = inner.strip_prefix('&') {
                let borrowed = borrowed.trim();
                // A borrowed trait object is a fat pointer, which has no C representation; a
                // canonical carrier has no borrowed form.
                if borrowed.starts_with("dyn ") || is_canonical_ref_carrier(borrowed) {
                    return None;
                }
                if !borrowed.starts_with('[') && !is_scalar(borrowed) && borrowed != "str" {
                    let qualified = qualify_opaque_type(borrowed)?;
                    return Some((
                        format!(" -> *const {qualified}"),
                        FfiReturn::OptionBorrowedRefReturn,
                    ));
                }
            }
            if !inner.contains('<')
                && !inner.contains("::")
                && !inner.starts_with('&')
                && !is_scalar(inner)
                && !is_ffi_incompatible(inner)
            {
                return Some((
                    format!(" -> *mut {}", qualify_type(inner)),
                    FfiReturn::OptionBoxReturn,
                ));
            }
        }
    }

    if ty == "Option<&str>" || ty == "Option<&'static str>" {
        return Some((
            " -> *mut std::ffi::c_char".to_string(),
            FfiReturn::OptionStringReturn,
        ));
    }

    if ty == "&str" || ty == "&'static str" {
        return Some((
            " -> *mut std::ffi::c_char".to_string(),
            FfiReturn::StringReturn,
        ));
    }

    // &'static [T] -> boxed copy for FFI boundary
    if let Some(inner) = ty.strip_prefix("&[") {
        if let Some(inner) = inner.strip_suffix(']') {
            let inner = inner.trim();
            if is_scalar(inner) {
                return Some((
                    " -> *mut std::ffi::c_void".to_string(),
                    FfiReturn::SliceReturn(inner.to_string()),
                ));
            }
            let qualified = qualify_opaque_type(inner)?;
            return Some((
                format!(" -> *const {qualified}"),
                FfiReturn::BorrowedSliceReturn,
            ));
        }
    }

    // &T and &mut T reference returns -> *const T (borrowing from input data). A `&mut T` return
    // aliases a parameter the caller already holds mutably, so C reads it back as const. A
    // canonical carrier has no borrowed form: C holds it only as its shared handle.
    if let Some(inner) = ty.strip_prefix('&') {
        let inner = inner.trim();
        let inner = inner.strip_prefix("mut ").unwrap_or(inner).trim();
        if is_canonical_ref_carrier(inner) {
            return None;
        }
        if !inner.starts_with('[') && !is_ffi_incompatible(inner) && !is_scalar(inner) {
            let qualified = qualify_type(inner);
            return Some((format!(" -> *const {qualified}"), FfiReturn::RefReturn));
        }
    }

    if ty.starts_with('&') {
        return None;
    }

    if is_scalar(ty) {
        return Some((format!(" -> {ty}"), FfiReturn::Direct));
    }
    if ty == "String" {
        return Some((
            " -> *mut std::ffi::c_char".to_string(),
            FfiReturn::StringReturn,
        ));
    }
    if ty.starts_with('[') {
        return None;
    }
    if is_known_enum(ty) {
        return Some((" -> u32".to_string(), FfiReturn::EnumReturn));
    }
    // An optional the branches above do not lower has no C representation yet; boxing the
    // `Option` itself would hand C a Rust layout under a non-optional ownership contract.
    if ty.starts_with("Option<") {
        return None;
    }
    let qualified = qualify_opaque_type(ty)?;
    Some((format!(" -> *mut {qualified}"), FfiReturn::BoxReturn))
}

// flight-lint: allow(hidden-state) a scan cache: a crate yields the same functions on every call.
thread_local! {
    // Each crate's public functions, keyed by its source directory; see `get_scanned_pub_fns`.
    static SCANNED_PUB_FNS: std::cell::RefCell<
        std::collections::HashMap<PathBuf, std::rc::Rc<Vec<ParsedFn>>>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

#[cfg(test)]
mod constant_value_tests {
    use super::*;

    fn call_params(signature: &str) -> Option<Vec<CallParam>> {
        return get_call_params(&syn::parse_str(signature).unwrap());
    }

    #[test]
    fn call_projection_refuses_a_mutable_record_that_could_alias_another_argument() {
        assert!(call_params("fn(&mut RiveImportRegistry)").is_some());
        assert!(call_params("fn(&PathBooleanKernel, &mut RiveImportRegistry)").is_some());
        assert!(call_params("fn(&Kernel, &Kernel)").is_some());
        assert!(call_params("fn(&Registry, &mut Registry)").is_none());
        assert!(call_params("fn(&mut Registry, &mut Registry)").is_none());
        assert!(call_params("fn(&mut Registry, &Kernel, &Registry)").is_none());
    }

    #[test]
    fn lent_constant_types_are_read_from_borrowed_accessors_only() {
        let accessor = "#[doc = \"flight-ffi ownership|borrowed|the process remains alive\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn flight_get_a() -> *const flight_sdk::Lent {\n}\n#[doc = \"flight-ffi ownership|owned-return|flight_free_owned|flight_sdk::Owned\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn flight_get_b() -> *mut flight_sdk::Owned {\n}\n#[doc = \"flight-ffi ownership|borrowed|the process remains alive\"]\n#[unsafe(no_mangle)]\npub extern \"C\" fn flight_get_c_at(index: usize) -> *const flight_sdk::Element {\n}\n";
        assert_eq!(
            get_lent_constant_types(accessor),
            vec![
                "flight_sdk::Lent".to_string(),
                "flight_sdk::Element".to_string()
            ]
        );
    }
}

#[cfg(test)]
mod read_only_record_tests {
    use super::*;

    #[test]
    fn read_only_records_keep_readers_and_drop_every_writer() {
        let record = "Scene3DRenderList";
        for reader in [
            "flight_get_scene3_drender_list_mesh_count",
            "flight_has_scene3_drender_list_lights",
            "flight_is_scene3_drender_list_empty",
        ] {
            assert!(!is_read_only_writer(record, reader), "{reader}");
        }
        for writer in [
            "flight_set_scene3_drender_list_mesh_count",
            "flight_clear_scene3_drender_list_lights",
            "flight_get_scene3_drender_list_visible_meshes_at_mut",
            "flight_push_scene3_drender_list_visible_meshes",
        ] {
            assert!(is_read_only_writer(record, writer), "{writer}");
        }
        assert!(!is_read_only_writer("Scene3DLightBlock", "flight_set_scene3_dlight_block_version"));
    }
}
