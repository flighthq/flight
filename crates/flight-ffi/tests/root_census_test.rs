//! Pins the TypeScript-root census: every root-lane value is generated and reachable, accepted by
//! design with a reason that proves it has no C ABI meaning, or listed in the committed actionable
//! residual under the cause the generator derives. The residual must equal the derived one exactly
//! and may only shrink relative to the base it is merged onto. The headline census is the bundled
//! native build, whose residual is committed in full. A host-winit, host-sdl, host-image-codecs or
//! host-audio-codecs build derives the default residual less the rows its committed delta lists,
//! and checks both against that build's residual.

#[path = "../public_perimeter.rs"]
#[allow(dead_code)]
mod public_perimeter;
#[path = "../root_census.rs"]
#[allow(dead_code)]
mod root_census;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use root_census::{
    BY_DESIGN_CLASSES, Row, Status, collect_module_exports, get_uncovered_by_design_rows,
    is_library_source, parse_by_design, render_residual, validate_reason,
};

const COMMITTED_RESIDUAL: &str = include_str!("ffi_root_census_residual.tsv");
const COMMITTED_BY_DESIGN: &str = include_str!("ffi_root_census_by_design.tsv");
fn generated_residual() -> &'static str {
    crate::generated("ffi_root_census_residual.tsv")
}

fn generated_census() -> &'static str {
    crate::generated("ffi_root_census.tsv")
}
const RESIDUAL_PATH: &str = "crates/flight-ffi/tests/ffi_root_census_residual.tsv";
// The exact forward cause changes the shrink check accepts, each a row moving to a more specific
// cause that stays in the actionable residual: async lowering that now succeeds and leaves the
// generated wrapper a separate reachability gap; a real compiled owner implementation that is
// generic; a native owner resolved for a constant or for a callable whose carrier is missing; and
// a generic function projected onto concrete instantiations whose carrier is missing. Every other
// cause change, every reversal and every added row is growth.
// Every `gl` build scans the four active GL crates, so its first real classification replaces
// unscanned_crate. These forward transitions are accepted only for those crates and only in those
// builds; each row stays actionable.
const HOST_GL_CRATES: &[&str] = &["effects-gl", "render-gl", "scene2d-gl", "scene3d-gl"];
const HOST_GL_FORWARD_CAUSE_TRANSITIONS: &[(&str, &str)] = &[
    ("unscanned_crate", "generic_function"),
    ("unscanned_crate", "no_rust_implementation"),
    ("unscanned_crate", "skip:backend_behavior_policy_skip"),
    ("unscanned_crate", "skip:host_seam_policy_skip"),
    ("unscanned_crate", "skip:native_layout_policy_skip"),
    ("unscanned_crate", "skip:nested_bracket_policy_skip"),
    ("unscanned_crate", "skip:safety_policy_skip"),
    ("unscanned_crate", "skip:trait_carrier_policy_skip"),
];
const HOST_GL_BUILD: bool = cfg!(feature = "gl");
const FORWARD_CAUSE_TRANSITIONS: &[(&str, &str)] = &[
    ("skip:async_uncapturable_argument", "unreachable_carrier"),
    ("no_rust_implementation", "generic_function"),
    ("unscanned_crate", "constant_value"),
    ("unscanned_crate", "unreachable_carrier"),
    ("generic_function", "unreachable_carrier"),
];
// The projection-era ceilings counted these exact wrappers as covered before the native carrier
// check. Keep each gap visible until its real producer (and any matching teardown) is available.
const RESTORED_CARRIER_GAPS: &[(&str, &str)] = &[
    ("surface", "createGlSurface"),
    ("surface", "createWgpuSurface"),
    ("texture", "advanceVideoTexture"),
    ("texture", "createVideoTexture"),
    ("texture", "getVideoTextureHeight"),
    ("texture", "getVideoTextureWidth"),
    ("texture", "isVideoTextureFrameReady"),
    ("texture", "setVideoTextureSource"),
];
// A host build whose scan makes rows of the default residual reachable derives the default residual
// less the rows of its committed delta, given here with its path. Winit's input carriers reach the
// input attach and detach rows; the SDL host's GL backend scan reaches the GL crates' rows; the
// native image and audio codec hosts' decode capabilities reach the image decoders and audio
// loaders.
#[cfg(all(feature = "host-winit", not(feature = "native")))]
const HOST_RESIDUAL_DELTA: Option<(&str, &str)> = Some((
    include_str!("ffi_root_census_residual_host_winit.delta"),
    "crates/flight-ffi/tests/ffi_root_census_residual_host_winit.delta",
));
#[cfg(all(
    feature = "host-sdl",
    not(any(feature = "host-winit", feature = "native"))
))]
const HOST_RESIDUAL_DELTA: Option<(&str, &str)> = Some((
    include_str!("ffi_root_census_residual_host_sdl.delta"),
    "crates/flight-ffi/tests/ffi_root_census_residual_host_sdl.delta",
));
#[cfg(all(
    feature = "host-image-codecs",
    not(any(feature = "host-sdl", feature = "host-winit"))
))]
const HOST_RESIDUAL_DELTA: Option<(&str, &str)> = Some((
    include_str!("ffi_root_census_residual_host_image_codecs.delta"),
    "crates/flight-ffi/tests/ffi_root_census_residual_host_image_codecs.delta",
));
// The bundled native build is the headline census: it scans every host and GL crate, so its
// residual is committed in full rather than as a delta of the default one, and nothing in it is
// unscanned.
#[cfg(feature = "native")]
const HOST_RESIDUAL_DELTA: Option<(&str, &str)> = None;
#[cfg(feature = "native")]
const NATIVE_RESIDUAL: Option<(&str, &str)> = Some((
    include_str!("ffi_root_census_residual_native.tsv"),
    "crates/flight-ffi/tests/ffi_root_census_residual_native.tsv",
));
#[cfg(not(feature = "native"))]
const NATIVE_RESIDUAL: Option<(&str, &str)> = None;
// Before the native residual was committed in full, a native build derived its ceiling from the
// default residual less this delta. The shrink check still reads it on a base that predates the
// full file.
const NATIVE_RESIDUAL_DELTA_PATH: &str =
    "crates/flight-ffi/tests/ffi_root_census_residual_native.delta";
const UNIX_IPC_SURFACE: &[(&str, &str, &str)] = &[
    (
        "invokeIpc",
        "flight_invoke_unix_ipc",
        "skip:ownership_policy_skip",
    ),
    (
        "onIpcInvoke",
        "flight_on_unix_ipc_invoke",
        "unreachable_carrier",
    ),
    (
        "onIpcMessage",
        "flight_on_unix_ipc_message",
        "unreachable_carrier",
    ),
    (
        "onceIpcMessage",
        "flight_once_unix_ipc_message",
        "unreachable_carrier",
    ),
    (
        "sendIpcMessage",
        "flight_send_unix_ipc_message",
        "skip:ownership_policy_skip",
    ),
    (
        "sendIpcMessageTo",
        "flight_send_unix_ipc_message_to",
        "generic_function",
    ),
];
#[cfg(all(
    feature = "host-audio-codecs",
    not(any(
        feature = "host-image-codecs",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const HOST_RESIDUAL_DELTA: Option<(&str, &str)> = Some((
    include_str!("ffi_root_census_residual_host_audio_codecs.delta"),
    "crates/flight-ffi/tests/ffi_root_census_residual_host_audio_codecs.delta",
));
// The caller GL build scans the GL crates without any host, so it reaches the caller GL draw
// objects' rows.
#[cfg(all(
    feature = "gl",
    not(any(
        feature = "host-audio-codecs",
        feature = "host-image-codecs",
        feature = "host-sdl",
        feature = "host-winit"
    ))
))]
const HOST_RESIDUAL_DELTA: Option<(&str, &str)> = Some((
    include_str!("ffi_root_census_residual_gl.delta"),
    "crates/flight-ffi/tests/ffi_root_census_residual_gl.delta",
));
#[cfg(not(any(
    feature = "gl",
    feature = "host-audio-codecs",
    feature = "host-image-codecs",
    feature = "host-sdl",
    feature = "host-winit"
)))]
const HOST_RESIDUAL_DELTA: Option<(&str, &str)> = None;

// Causes the generator derives. A skip cause carries the generator's skip category.
const DERIVED_CAUSES: &[&str] = &[
    "async_function",
    "constant_value",
    "generic_function",
    "no_rust_crate",
    "no_rust_implementation",
    "node_data_field_accessor",
    "type_value",
    "undiscovered_function",
    "unreachable_carrier",
    "unscanned_crate",
];

// `residual` less every row `delta` lists. A `-package<TAB>export<TAB>cause` line names a default
// row the host build removes; the legacy unprefixed form remains accepted. A line
// `~package<TAB>export<TAB>old<TAB>new` names a default row whose cause the host build replaces. A
// row may be named once. The result is a ceiling, so a delta row the residual no longer has, or a
// replacement whose old cause the default residual has since moved past, is an improvement already
// made and is ignored rather than rejected.
fn apply_residual_delta(residual: &str, delta: &str) -> String {
    let mut removals: BTreeSet<&str> = BTreeSet::new();
    let mut replacements: BTreeMap<(&str, &str), (&str, &str)> = BTreeMap::new();
    let mut named: BTreeSet<(&str, &str)> = BTreeSet::new();
    for line in delta.lines() {
        let key = match line.strip_prefix('~') {
            Some(replacement) => {
                let fields: Vec<&str> = replacement.split('\t').collect();
                let [package, export, old, new] = fields[..] else {
                    panic!("host residual delta replacement `{line}` must have four fields");
                };
                replacements.insert((package, export), (old, new));
                (package, export)
            }
            None => {
                let removal = line.strip_prefix('-').unwrap_or(line);
                let mut fields = removal.split('\t');
                removals.insert(removal);
                (
                    fields.next().unwrap_or_default(),
                    fields.next().unwrap_or_default(),
                )
            }
        };
        assert!(
            named.insert(key),
            "duplicate host residual delta row {}\t{}",
            key.0,
            key.1
        );
    }
    let mut applied = String::with_capacity(residual.len());
    for line in residual.lines() {
        if removals.remove(line) {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if let [package, export, _] = fields[..]
            && let Some((_, new)) = replacements.remove(&(package, export))
        {
            applied.push_str(&format!("{package}\t{export}\t{new}\n"));
            continue;
        }
        applied.push_str(line);
        applied.push('\n');
    }
    return applied;
}

// The ceiling this build's residual must stay within: the committed native residual in a native
// build, otherwise the committed default residual less the host delta when the build has one.
fn expected_residual() -> String {
    if let Some((native, _)) = NATIVE_RESIDUAL {
        return native_residual_for_target(native.to_string());
    }
    return match HOST_RESIDUAL_DELTA {
        Some((delta, _)) => apply_residual_delta(COMMITTED_RESIDUAL, delta),
        None => COMMITTED_RESIDUAL.to_string(),
    };
}

fn native_residual_for_target(mut residual: String) -> String {
    // The headline native ceiling is measured on Unix. Other targets still lack a provider.
    if !cfg!(unix) {
        for (export, _, cause) in UNIX_IPC_SURFACE {
            let row = format!("ipc\t{export}\t{cause}");
            if !residual.lines().any(|line| line == row) {
                residual.push_str(&row);
                residual.push('\n');
            }
        }
    }
    residual
}

fn residual_rows(text: &str) -> BTreeMap<(String, String), String> {
    let mut rows = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [package, export, cause] = fields[..] else {
            panic!("residual line `{line}` must have three fields");
        };
        let previous = rows.insert((package.to_string(), export.to_string()), cause.to_string());
        assert!(
            previous.is_none(),
            "duplicate residual row {package}\t{export}"
        );
    }
    return rows;
}

fn repository_root() -> &'static Path {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
}

fn git(arguments: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(repository_root())
        .output()
        .ok()?;
    return output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).to_string());
}

// The base this tree merges onto: `FLIGHT_FFI_CENSUS_BASE` when set, otherwise the merge base with
// `origin/develop`.
fn census_base() -> Option<String> {
    return match std::env::var("FLIGHT_FFI_CENSUS_BASE") {
        Ok(base) => Some(base),
        Err(_) => Some(
            git(&["merge-base", "HEAD", "origin/develop"])?
                .trim()
                .to_string(),
        ),
    };
}

// The generator source on the census base, or `None` when there is no base.
fn base_generator() -> Option<String> {
    let base = census_base()?;
    return git(&["show", &format!("{base}:{GENERATOR_PATH}")]);
}

// The residual on the census base. `None` when the base predates the residual. A native build reads
// the base's full native residual, or on an older base its default residual less its native delta.
// A host build with a delta applies the base's copy of that delta when the base has one.
fn base_residual() -> Option<String> {
    let base = census_base()?;
    if let Some((_, native_path)) = NATIVE_RESIDUAL {
        if let Some(native) = git(&["show", &format!("{base}:{native_path}")]) {
            return Some(native_residual_for_target(native));
        }
        let residual = git(&["show", &format!("{base}:{RESIDUAL_PATH}")])?;
        return Some(native_residual_for_target(
            match git(&["show", &format!("{base}:{NATIVE_RESIDUAL_DELTA_PATH}")]) {
                Some(delta) => apply_residual_delta(&residual, &delta),
                None => residual,
            },
        ));
    }
    let residual = git(&["show", &format!("{base}:{RESIDUAL_PATH}")])?;
    if let Some((_, delta_path)) = HOST_RESIDUAL_DELTA
        && let Some(delta) = git(&["show", &format!("{base}:{delta_path}")])
    {
        return Some(apply_residual_delta(&residual, &delta));
    }
    return Some(residual);
}

// Task S withdrew the host capability constructors the default struct constructor rule had
// generated. They were the only producers of the host-supplied capability carriers in a build
// without a codec host, so the ten roots they alone closed return to the actionable residual. The
// shrink check accepts exactly those rows, each newly added as unreachable_carrier, only while the
// base predates the fix: once a base carries TASK_S_FIX_MARKER in its generator, the rows are part
// of its residual and the allowance no longer applies. A native build bundles the codec hosts that
// supply these carriers, so it never accepts them.
const TASK_S_REOPENED_ROWS: &[(&str, &str)] = &[
    ("audio", "getAudioDecodeSlot"),
    ("audio", "hasAudioDecodeSlot"),
    ("audio", "loadAudioResourceFromBase64"),
    ("audio", "loadAudioResourceFromBytes"),
    ("audio", "loadAudioResourceFromUrl"),
    ("image", "resolveImageResourceReference"),
    ("image-codec", "decodeImage"),
    ("image-codec", "decodeImagePremultiplied"),
    ("image-codec", "encodeImage"),
    ("scene2d-resources", "loadScene2DImageResources"),
];
const TASK_S_FIX_MARKER: &str = "fn is_host_supplied_type(";
// Public GL exports the default build cannot reach: it does not scan the GL crates, so each reads as
// unscanned_crate there, the class of every other render-gl and scene2d-gl export, while a
// GL-scanning build generates it and adds nothing to the native residual. The shrink check accepts exactly these
// rows, with exactly that cause, only in a build that does not scan GL.
const GL_PROFILE_ROWS: &[(&str, &str)] = &[
    ("effects-gl", "bakeGlEffectCache"),
    ("effects-gl", "endGlEffectPassToTarget"),
    ("effects-gl", "invalidateGlEffectCache"),
    ("render-gl", "GlCustomBufferUsage"),
    ("render-gl", "GlCustomColorWrite"),
    ("render-gl", "appendGlCustomRenderPipelineTextureUnit"),
    ("render-gl", "appendGlCustomRenderPipelineUniformBlock"),
    ("render-gl", "appendGlCustomRenderPipelineVertexAttribute"),
    ("render-gl", "appendGlCustomRenderPipelineVertexBuffer"),
    ("render-gl", "copyGlCustomTextureToTexture"),
    ("render-gl", "createGlAttachmentTexture"),
    ("render-gl", "createGlCustomBuffer"),
    ("render-gl", "createGlCustomRenderPipeline"),
    ("render-gl", "createGlCustomRenderPipelineDescriptor"),
    ("render-gl", "createGlCustomRenderTarget"),
    ("render-gl", "createGlCustomSampler"),
    ("render-gl", "createGlCustomSamplerDescriptor"),
    ("render-gl", "createGlCustomShaderProgram"),
    ("render-gl", "createGlCustomTexture"),
    ("render-gl", "createGlCustomTextureDescriptor"),
    ("render-gl", "createGlCustomTextureView"),
    ("render-gl", "destroyGlCustomBuffer"),
    ("render-gl", "destroyGlCustomRenderPipeline"),
    ("render-gl", "destroyGlCustomSampler"),
    ("render-gl", "destroyGlCustomShaderProgram"),
    ("render-gl", "destroyGlCustomTexture"),
    ("render-gl", "destroyGlCustomTextureView"),
    ("render-gl", "explainGlCustomSamplerLodBias"),
    ("render-gl", "explainGlCustomShaderProgram"),
    ("render-gl", "explainGlCustomTexture"),
    ("render-gl", "generateGlCustomTextureMipmaps"),
    ("render-gl", "getGlCustomTextureDescriptor"),
    ("render-gl", "getGlCustomTextureSampleCount"),
    ("render-gl", "readGlCustomTexture"),
    ("render-gl", "setGlCustomRenderPipelineBlend"),
    ("render-gl", "setGlCustomRenderPipelineColorWriteMask"),
    ("render-gl", "setGlCustomRenderPipelineDepth"),
    ("render-gl", "setGlCustomRenderPipelinePrimitive"),
    ("render-gl", "setGlCustomRenderPipelineStencilFace"),
    ("render-gl", "setGlCustomRenderPipelineStencilMasks"),
    ("render-gl", "setGlCustomSamplerDescriptorAddressModes"),
    ("render-gl", "setGlCustomSamplerDescriptorFilters"),
    ("render-gl", "setGlCustomSamplerDescriptorLodBias"),
    ("render-gl", "setGlCustomSamplerDescriptorLodClamps"),
    ("render-gl", "setGlCustomSamplerDescriptorMaxAnisotropy"),
    ("render-gl", "writeGlCustomBuffer"),
    ("render-gl", "writeGlCustomTexture"),
    ("scene2d-gl", "areGlCustomShaderBatchGuardsEnabled"),
    ("scene2d-gl", "enableGlCustomShaderBatchGuards"),
    ("scene2d-gl", "explainGlCustomShaderBatch"),
    ("scene2d-gl", "explainGlVectorClip"),
    ("scene2d-gl", "registerGlCustomBatchShader"),
];
const GENERATOR_PATH: &str = "crates/flight-ffi/build.rs";
const NATIVE_BUILD: bool = cfg!(feature = "native");

// Whether the shrink check accepts the Task S reopenings: only against a base whose generator
// predates the fix, and never in a native build.
fn task_s_reopening_applies(base_generator: &str, native: bool) -> bool {
    return !native && !base_generator.contains(TASK_S_FIX_MARKER);
}

// `growth` less the additions of exactly the Task S reopened rows as unreachable_carrier, when the
// reopening applies. Any other cause for one of those rows, and every other row, stays growth.
fn without_task_s_reopenings(growth: Vec<String>, applies: bool) -> Vec<String> {
    if !applies {
        return growth;
    }
    return growth
        .into_iter()
        .filter(|line| {
            !TASK_S_REOPENED_ROWS.iter().any(|(package, export)| {
                *line == format!("added {package}\t{export}\tunreachable_carrier")
            })
        })
        .collect();
}

// `growth` less the additions of exactly the GL profile rows as unscanned_crate, in a build that does
// not scan the GL crates. Any other cause for one of those rows, and every other row, stays growth.
fn without_gl_profile_rows(growth: Vec<String>, host_gl: bool) -> Vec<String> {
    if host_gl {
        return growth;
    }
    return growth
        .into_iter()
        .filter(|line| {
            !GL_PROFILE_ROWS.iter().any(|(package, export)| {
                *line == format!("added {package}\t{export}\tunscanned_crate")
            })
        })
        .collect();
}

// Rows of `head` absent from `base`, and rows whose cause differs, except the exact forward
// transitions FORWARD_CAUSE_TRANSITIONS names.
fn residual_growth(
    base: &BTreeMap<(String, String), String>,
    head: &BTreeMap<(String, String), String>,
) -> Vec<String> {
    return residual_growth_in_build(base, head, HOST_GL_BUILD);
}

// `residual_growth` for a build that does or does not scan the active GL crates.
fn residual_growth_in_build(
    base: &BTreeMap<(String, String), String>,
    head: &BTreeMap<(String, String), String>,
    host_gl: bool,
) -> Vec<String> {
    let mut growth = Vec::new();
    for (key, cause) in head {
        match base.get(key) {
            None if cause == "unreachable_carrier"
                && RESTORED_CARRIER_GAPS.contains(&(key.0.as_str(), key.1.as_str())) => {}
            None => growth.push(format!("added {}\t{}\t{cause}", key.0, key.1)),
            Some(previous) if previous != cause => {
                let transition = (previous.as_str(), cause.as_str());
                let spine_reader = key.0 == "skeleton2d-formats"
                    && (key.1.starts_with("spineBinary") || key.1.starts_with("spineJson"))
                    && (key.1.ends_with("SectionReader") || key.1.ends_with("TimelineReader"));
                let node_fields_key = matches!(
                    (key.0.as_str(), key.1.as_str()),
                    ("scene2d", "Node2DFieldsKey") | ("scene3d", "Node3DFieldsKey")
                );
                let skeleton_kind_namespace = key.0 == "skeleton2d-formats"
                    && matches!(
                        key.1.as_str(),
                        "DragonBonesSectionKind"
                            | "DragonBonesTimelineKind"
                            | "SpineBinarySectionKind"
                            | "SpineBinaryTimelineKind"
                            | "SpineJsonSectionKind"
                            | "SpineJsonTimelineKind"
                    );
                let skeleton2d_namespace = key.0 == "skeleton2d"
                    && matches!(
                        key.1.as_str(),
                        "Skeleton2DAnimationPath"
                            | "Skeleton2DAnimationTargetKind"
                            | "Skeleton2DConstraintKind"
                            | "Skeleton2DPathPositionMode"
                            | "Skeleton2DPathRotateMode"
                            | "Skeleton2DPathSpacingMode"
                            | "Skeleton2DSlotAnimationPath"
                            | "TransformMode2D"
                    );
                let scene2d_format_namespace = key.0 == "scene2d-formats"
                    && matches!(
                        key.1.as_str(),
                        "LottieLayerKind"
                            | "LottieMaskKind"
                            | "LottieShapeItemKind"
                            | "SvgClipKind"
                            | "SvgElementKind"
                    );
                let wgpu_flag_namespace = key.0 == "render-wgpu"
                    && matches!(
                        key.1.as_str(),
                        "WgpuBufferUsage"
                            | "WgpuColorWrite"
                            | "WgpuMapMode"
                            | "WgpuShaderStage"
                            | "WgpuTextureUsage"
                    );
                let physics2d_abi_namespace = key.0 == "physics2d-abi"
                    && matches!(
                        key.1.as_str(),
                        "Physics2DAbiQueryValue" | "Physics2DAbiSolverConfigValue"
                    );
                let blend_mode_namespace = key.0 == "materials" && key.1 == "BlendMode";
                let composite_namespace = key.0 == "effects"
                    && matches!(key.1.as_str(), "AdvancedBlendMode" | "CompositeOperator");
                let modifier_slot_namespace = key.0 == "shading" && key.1 == "ModifierSlot";
                let interactive_state_namespace =
                    key.0 == "interaction" && key.1 == "NodeInteractiveStateRefusalReason";
                let menu_role_namespace = key.0 == "menu" && key.1 == "WellKnownMenuItemRole";
                let appearance_flags_namespace = key.0 == "node" && key.1 == "AppearanceFlags";
                let rust_value_alias = (spine_reader
                    || node_fields_key
                    || skeleton_kind_namespace
                    || skeleton2d_namespace
                    || scene2d_format_namespace
                    || wgpu_flag_namespace
                    || physics2d_abi_namespace
                    || blend_mode_namespace
                    || composite_namespace
                    || modifier_slot_namespace
                    || interactive_state_namespace
                    || menu_role_namespace
                    || appearance_flags_namespace)
                    && transition == ("no_rust_implementation", "constant_value");
                let texture_native_owner = key.0 == "texture"
                    && public_perimeter::TEXTURE_NATIVE_OWNERS
                        .iter()
                        .any(|&(name, _)| name == key.1.as_str())
                    && transition == ("no_rust_implementation", "unreachable_carrier");
                let bitmap_native_owner = key.0 == "bitmap"
                    && public_perimeter::BITMAP_NATIVE_OWNERS
                        .iter()
                        .any(|&(name, _)| name == key.1.as_str())
                    && transition == ("no_rust_implementation", "unreachable_carrier");
                let gl_window_observer = key.0 == "render-gl"
                    && matches!(
                        key.1.as_str(),
                        "attachWindowRenderContext" | "detachWindowRenderContext"
                    )
                    && transition == ("no_rust_implementation", "unreachable_carrier");
                let surface_native_owner = key.0 == "surface"
                    && public_perimeter::SURFACE_NATIVE_OWNERS
                        .iter()
                        .any(|&(name, owner)| {
                            let native_carrier =
                                transition == ("no_rust_implementation", "unreachable_carrier");
                            let gl_disabled = !host_gl
                                && owner == "flight-render-gl"
                                && transition == ("no_rust_implementation", "unscanned_crate");
                            name == key.1.as_str() && (native_carrier || gl_disabled)
                        });
                let file_log_carrier = key.0 == "log"
                    && matches!(key.1.as_str(), "createFileLogSink" | "destroyFileLogSink")
                    && transition == ("no_rust_implementation", "unreachable_carrier");
                // The node runtime-tier initializers compose package-private runtime state that only
                // the node constructors build, so they join their siblings' reviewed policy skip
                // (COMPOSITION_RUNTIME_POLICY_SKIP_FNS in build.rs) instead of awaiting a carrier.
                let composition_runtime_initializer = key.0 == "node"
                    && matches!(
                        key.1.as_str(),
                        "initAppearanceRuntimeTrait" | "initTransform3DRuntimeTrait"
                    )
                    && transition == ("unreachable_carrier", "skip:extension_policy_skip");
                let forward = FORWARD_CAUSE_TRANSITIONS.contains(&transition)
                    || composition_runtime_initializer
                    || rust_value_alias
                    || texture_native_owner
                    || bitmap_native_owner
                    || gl_window_observer
                    || surface_native_owner
                    || file_log_carrier
                    || (host_gl
                        && HOST_GL_CRATES.contains(&key.0.as_str())
                        && HOST_GL_FORWARD_CAUSE_TRANSITIONS.contains(&transition));
                if !forward {
                    growth.push(format!(
                        "cause of {}\t{} changed from {previous} to {cause}",
                        key.0, key.1
                    ));
                }
            }
            Some(_) => {}
        }
    }
    return growth;
}

fn row(package: &str, export: &str, status: Status) -> Row {
    return Row {
        package: package.to_string(),
        export: export.to_string(),
        status,
    };
}

mod census_residual {
    use super::*;

    #[test]
    fn targeted_ipc_coverage_requires_the_unix_provider() {
        let census = generated_census();
        for (export, wrapper, cause) in UNIX_IPC_SURFACE {
            if cfg!(all(unix, feature = "host-ipc-unix")) {
                let row = format!("ipc\t{export}\tgenerated\t");
                assert!(census.lines().any(|line| line == row), "{export}");
                let graph = crate::generated("ffi_reachability_graph.tsv");
                let node = format!("function|{wrapper}|surface|reachable|-");
                assert!(graph.lines().any(|line| line == node), "{wrapper}");
            } else {
                let row = format!("ipc\t{export}\t{cause}");
                assert!(
                    generated_residual().lines().any(|line| line == row),
                    "{export}"
                );
            }
        }
    }

    // The committed residual is a ceiling. The derived residual may drop rows or move a cause
    // forward without touching it; a row the ceiling lacks, or a cause that moves any other way,
    // is a regression.
    #[test]
    fn derived_residual_stays_within_the_committed_ceiling() {
        let growth = residual_growth(
            &residual_rows(&expected_residual()),
            &residual_rows(generated_residual()),
        );
        assert!(
            growth.is_empty(),
            "root census residual regressed against the committed ceiling: {growth:#?}"
        );
    }

    #[test]
    fn ceiling_rejects_new_and_backward_rows_and_accepts_burned_down_rows() {
        let ceiling = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tunreachable_carrier\n",
        );
        let burned_down = residual_rows("# h\na\tf\tunreachable_carrier\n");
        assert!(residual_growth(&ceiling, &burned_down).is_empty());
        assert!(residual_growth(&ceiling, &residual_rows("# h\n")).is_empty());
        let added = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tunreachable_carrier\na\th\tgeneric_function\n",
        );
        assert_eq!(
            residual_growth(&ceiling, &added),
            vec!["added a\th\tgeneric_function".to_string()]
        );
        let backward = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tskip:async_uncapturable_argument\n",
        );
        assert_eq!(residual_growth(&ceiling, &backward).len(), 1);
    }

    #[test]
    fn ceiling_only_restores_the_previously_misclassified_carrier_gaps() {
        let ceiling = BTreeMap::new();
        let derived = residual_rows(
            "surface\tcreateWgpuSurface\tunreachable_carrier\n\
             surface\tdestroyWgpuSurface\tunreachable_carrier\n\
             texture\tcreateVideoTexture\tskip:host_seam_policy_skip\n",
        );
        assert_eq!(
            residual_growth(&ceiling, &derived),
            [
                "added surface\tdestroyWgpuSurface\tunreachable_carrier",
                "added texture\tcreateVideoTexture\tskip:host_seam_policy_skip",
            ]
        );
    }

    #[test]
    fn every_residual_cause_is_derived() {
        for cause in residual_rows(COMMITTED_RESIDUAL).values() {
            assert!(
                DERIVED_CAUSES.contains(&cause.as_str()) || cause.starts_with("skip:"),
                "{cause} is not a derived cause"
            );
        }
    }

    #[test]
    fn actionable_count_stays_visible_until_burned_down() {
        let residual = residual_rows(generated_residual()).len();
        assert!(
            residual <= residual_rows(&expected_residual()).len(),
            "the actionable residual grew past the committed ceiling"
        );
        let summary = generated_census()
            .lines()
            .find(|line| line.starts_with("summary|"))
            .expect("census summary");
        assert!(
            summary.ends_with(&format!("|{residual} actionable")),
            "census summary `{summary}` must report the {residual} residual rows"
        );
        let actionable = generated_census()
            .lines()
            .filter(|line| line.split('\t').nth(2) == Some("actionable"))
            .count();
        assert_eq!(actionable, residual);
    }

    #[test]
    fn residual_only_shrinks_against_the_base() {
        let Some(base) = base_residual() else {
            return;
        };
        let reopening =
            task_s_reopening_applies(&base_generator().unwrap_or_default(), NATIVE_BUILD);
        let growth = without_gl_profile_rows(
            without_task_s_reopenings(
                residual_growth(&residual_rows(&base), &residual_rows(&expected_residual())),
                reopening,
            ),
            HOST_GL_BUILD,
        );
        assert!(
            growth.is_empty(),
            "the actionable residual may only shrink: {growth:#?}"
        );
    }

    #[test]
    fn residual_delta_removes_listed_rows_and_ignores_a_row_already_burned_down() {
        let residual = "# h\na\tf\tasync_function\na\tg\tconstant_value\n";
        assert_eq!(
            apply_residual_delta(residual, "-a\tf\tasync_function\n"),
            "# h\na\tg\tconstant_value\n"
        );
        assert_eq!(
            apply_residual_delta(residual, "a\tf\tasync_function\n"),
            "# h\na\tg\tconstant_value\n"
        );
        assert_eq!(apply_residual_delta(residual, ""), residual);
        assert_eq!(
            apply_residual_delta(residual, "a\th\ttype_value\n"),
            residual
        );
    }

    #[test]
    fn residual_delta_replaces_a_cause_ignores_stale_replacements_and_rejects_duplicates() {
        let residual = "# h\nr\tf\tunscanned_crate\nr\tg\tunscanned_crate\n";
        assert_eq!(
            apply_residual_delta(
                residual,
                "~r\tf\tunscanned_crate\tskip:safety_policy_skip\nr\tg\tunscanned_crate\n"
            ),
            "# h\nr\tf\tskip:safety_policy_skip\n"
        );
        // The default row moved on, or is gone: the host's replacement still bounds the row.
        assert_eq!(
            apply_residual_delta(residual, "~r\tf\tconstant_value\tgeneric_function\n"),
            "# h\nr\tf\tgeneric_function\nr\tg\tunscanned_crate\n"
        );
        assert_eq!(
            apply_residual_delta(residual, "~r\th\tunscanned_crate\tgeneric_function\n"),
            residual
        );
        for delta in [
            "~r\tf\tunscanned_crate\tgeneric_function\n~r\tf\tunscanned_crate\tconstant_value\n",
            "~r\tf\tunscanned_crate\tgeneric_function\nr\tf\tunscanned_crate\n",
        ] {
            let rejected = std::panic::catch_unwind(|| {
                apply_residual_delta(residual, delta);
            });
            assert!(rejected.is_err(), "{delta:?} was accepted");
        }
    }

    // The GL profile rows are unscanned in a build that does not scan GL and generated in one that
    // does, so they never reach the GL-scanning (native) residual.
    #[test]
    fn gl_profile_rows_are_unscanned_without_gl_and_generated_with_gl() {
        for (package, export) in GL_PROFILE_ROWS {
            let unscanned = format!("{package}\t{export}\tunscanned_crate");
            let in_residual = generated_residual().lines().any(|line| line == unscanned);
            assert_eq!(in_residual, !HOST_GL_BUILD, "{package} {export}");
            if HOST_GL_BUILD {
                let generated = format!("{package}\t{export}\tgenerated");
                assert!(
                    generated_census()
                        .lines()
                        .any(|line| line.starts_with(&generated)),
                    "{package} {export} must be generated where GL is scanned"
                );
            }
        }
    }

    #[test]
    fn shrink_check_accepts_the_gl_profile_rows_only_as_unscanned_outside_gl_builds() {
        let base = residual_rows("# h\nother\th\tunscanned_crate\n");
        let mut added = String::from("# h\nother\th\tunscanned_crate\n");
        for (package, export) in GL_PROFILE_ROWS {
            added.push_str(&format!("{package}\t{export}\tunscanned_crate\n"));
        }
        let head = residual_rows(&added);
        assert!(without_gl_profile_rows(residual_growth(&base, &head), false).is_empty());
        assert_eq!(
            without_gl_profile_rows(residual_growth(&base, &head), true).len(),
            GL_PROFILE_ROWS.len()
        );
        // Any other cause for a profile row stays growth.
        let mut other = String::from("# h\nother\th\tunscanned_crate\n");
        for (package, export) in GL_PROFILE_ROWS {
            other.push_str(&format!("{package}\t{export}\tunreachable_carrier\n"));
        }
        assert_eq!(
            without_gl_profile_rows(residual_growth(&base, &residual_rows(&other)), false).len(),
            GL_PROFILE_ROWS.len()
        );
    }

    #[test]
    fn shrink_check_accepts_the_task_s_reopenings_only_against_a_pre_fix_base_outside_native() {
        let base = residual_rows("# h\nother\th\tunreachable_carrier\n");
        let mut reopened = String::from("# h\nother\th\tunreachable_carrier\n");
        for (package, export) in TASK_S_REOPENED_ROWS {
            reopened.push_str(&format!("{package}\t{export}\tunreachable_carrier\n"));
        }
        let head = residual_rows(&reopened);
        let pre_fix = task_s_reopening_applies("fn other() {}", false);
        let fixed = task_s_reopening_applies("fn is_host_supplied_type(name: &str)", false);
        let native = task_s_reopening_applies("fn other() {}", true);
        assert!(pre_fix && !fixed && !native);
        assert!(without_task_s_reopenings(residual_growth(&base, &head), pre_fix).is_empty());
        assert_eq!(
            without_task_s_reopenings(residual_growth(&base, &head), fixed).len(),
            TASK_S_REOPENED_ROWS.len()
        );
        assert_eq!(
            without_task_s_reopenings(residual_growth(&base, &head), native).len(),
            TASK_S_REOPENED_ROWS.len()
        );
        let unrelated = residual_rows(&format!(
            "{reopened}audio\tplayAudio\tunreachable_carrier\n"
        ));
        assert_eq!(
            without_task_s_reopenings(residual_growth(&base, &unrelated), pre_fix),
            vec!["added audio\tplayAudio\tunreachable_carrier".to_string()]
        );
        let other_cause = residual_rows(&reopened.replace(
            "image-codec\tdecodeImage\tunreachable_carrier",
            "image-codec\tdecodeImage\tgeneric_function",
        ));
        assert_eq!(
            without_task_s_reopenings(residual_growth(&base, &other_cause), pre_fix),
            vec!["added image-codec\tdecodeImage\tgeneric_function".to_string()]
        );
        let base_with_row = residual_rows(
            "# h\nother\th\tunreachable_carrier\nimage\tresolveImageResourceReference\tconstant_value\n",
        );
        assert_eq!(
            without_task_s_reopenings(residual_growth(&base_with_row, &head), pre_fix).len(),
            1
        );
    }

    #[test]
    fn shrink_check_accepts_host_gl_transitions_only_for_gl_crates_in_host_builds() {
        let base = residual_rows(
            "# h\nrender-gl\tf\tunscanned_crate\neffects-gl\tg\tunscanned_crate\nother\th\tunscanned_crate\n",
        );
        let classified = residual_rows(
            "# h\nrender-gl\tf\tskip:backend_behavior_policy_skip\neffects-gl\tg\tgeneric_function\nother\th\tunscanned_crate\n",
        );
        assert!(residual_growth_in_build(&base, &classified, true).is_empty());
        assert_eq!(residual_growth_in_build(&base, &classified, false).len(), 2);
        let other_crate = residual_rows(
            "# h\nrender-gl\tf\tunscanned_crate\neffects-gl\tg\tunscanned_crate\nother\th\tskip:backend_behavior_policy_skip\n",
        );
        assert_eq!(residual_growth_in_build(&base, &other_crate, true).len(), 1);
        let unknown = residual_rows(
            "# h\nrender-gl\tf\tskip:invented_policy_skip\neffects-gl\tg\tunscanned_crate\nother\th\tunscanned_crate\n",
        );
        assert_eq!(residual_growth_in_build(&base, &unknown, true).len(), 1);
        assert_eq!(residual_growth_in_build(&classified, &base, true).len(), 2);
        let added = residual_rows(
            "# h\nrender-gl\tf\tunscanned_crate\neffects-gl\tg\tunscanned_crate\nother\th\tunscanned_crate\nrender-gl\tn\tgeneric_function\n",
        );
        assert_eq!(
            residual_growth_in_build(&base, &added, true),
            vec!["added render-gl\tn\tgeneric_function".to_string()]
        );
    }

    #[test]
    fn shrink_check_accepts_only_the_forward_async_lowering_transition() {
        let base = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tunreachable_carrier\na\th\tskip:unmapped_return\na\ti\tasync_function\n",
        );
        let lowered = residual_rows(
            "# h\na\tf\tunreachable_carrier\na\tg\tunreachable_carrier\na\th\tskip:unmapped_return\na\ti\tasync_function\n",
        );
        assert!(residual_growth(&base, &lowered).is_empty());
        let reverse = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tskip:async_uncapturable_argument\na\th\tskip:unmapped_return\na\ti\tasync_function\n",
        );
        assert_eq!(
            residual_growth(&base, &reverse),
            vec![
                "cause of a\tg changed from unreachable_carrier to skip:async_uncapturable_argument"
                    .to_string()
            ]
        );
        let other_skip = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tunreachable_carrier\na\th\tunreachable_carrier\na\ti\tasync_function\n",
        );
        assert_eq!(residual_growth(&base, &other_skip).len(), 1);
        let other_cause = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tunreachable_carrier\na\th\tskip:unmapped_return\na\ti\tunreachable_carrier\n",
        );
        assert_eq!(residual_growth(&base, &other_cause).len(), 1);
        let elsewhere = residual_rows(
            "# h\na\tf\tskip:extension_policy_skip\na\tg\tunreachable_carrier\na\th\tskip:unmapped_return\na\ti\tasync_function\n",
        );
        assert_eq!(residual_growth(&base, &elsewhere).len(), 1);
        let added = residual_rows(
            "# h\na\tf\tskip:async_uncapturable_argument\na\tg\tunreachable_carrier\na\th\tskip:unmapped_return\na\ti\tasync_function\nb\tj\tunreachable_carrier\n",
        );
        assert_eq!(
            residual_growth(&base, &added),
            vec!["added b\tj\tunreachable_carrier".to_string()]
        );
    }

    #[test]
    fn shrink_check_accepts_only_the_owner_resolution_transitions() {
        let base = residual_rows(
            "# h\nr\tg\tno_rust_implementation\nw\tc\tunscanned_crate\nw\tu\tunscanned_crate\nw\tx\tunscanned_crate\n",
        );
        let resolved = residual_rows(
            "# h\nr\tg\tgeneric_function\nw\tc\tconstant_value\nw\tu\tunreachable_carrier\nw\tx\tunscanned_crate\n",
        );
        assert!(residual_growth(&base, &resolved).is_empty());
        let reversed = residual_rows(
            "# h\nr\tg\tgeneric_function\nw\tc\tconstant_value\nw\tu\tunreachable_carrier\nw\tx\tunscanned_crate\n",
        );
        assert_eq!(residual_growth(&reversed, &base).len(), 3);
        let unlisted = residual_rows(
            "# h\nr\tg\tno_rust_implementation\nw\tc\tunscanned_crate\nw\tu\tunscanned_crate\nw\tx\tgeneric_function\n",
        );
        assert_eq!(
            residual_growth(&base, &unlisted),
            vec!["cause of w\tx changed from unscanned_crate to generic_function".to_string()]
        );
        let other_source = residual_rows(
            "# h\nr\tg\tconstant_value\nw\tc\tunscanned_crate\nw\tu\tunscanned_crate\nw\tx\tunscanned_crate\n",
        );
        assert_eq!(residual_growth(&base, &other_source).len(), 1);
        let added = residual_rows(
            "# h\nr\tg\tno_rust_implementation\nw\tc\tunscanned_crate\nw\tu\tunscanned_crate\nw\tx\tunscanned_crate\nn\tz\tgeneric_function\n",
        );
        assert_eq!(
            residual_growth(&base, &added),
            vec!["added n\tz\tgeneric_function".to_string()]
        );
    }

    #[test]
    fn shrink_check_accepts_spine_reader_aliases_without_refreshing_the_ceiling() {
        let base = residual_rows(
            "skeleton2d-formats\tspineBinaryBonesSectionReader\tno_rust_implementation\n\
             skeleton2d-formats\tspineJsonDeformTimelineReader\tno_rust_implementation\n\
             skeleton2d-formats\tspineJsonUnrelated\tno_rust_implementation\n",
        );
        let aliases = residual_rows(
            "skeleton2d-formats\tspineBinaryBonesSectionReader\tconstant_value\n\
             skeleton2d-formats\tspineJsonDeformTimelineReader\tconstant_value\n\
             skeleton2d-formats\tspineJsonUnrelated\tno_rust_implementation\n",
        );
        assert!(residual_growth(&base, &aliases).is_empty());
        assert_eq!(residual_growth(&aliases, &base).len(), 2);

        let unrelated = residual_rows("skeleton2d-formats\tspineJsonUnrelated\tconstant_value\n");
        assert_eq!(residual_growth(&base, &unrelated).len(), 1);
    }

    #[test]
    fn shrink_check_accepts_the_node2d_fields_key_alias() {
        let base = residual_rows("scene2d\tNode2DFieldsKey\tno_rust_implementation\n");
        let alias = residual_rows("scene2d\tNode2DFieldsKey\tconstant_value\n");
        assert!(residual_growth(&base, &alias).is_empty());
        assert_eq!(residual_growth(&alias, &base).len(), 1);
    }

    #[test]
    fn shrink_check_accepts_a_projected_generic_left_with_a_carrier_gap() {
        let base = residual_rows("# h\nr\tg\tgeneric_function\nr\th\tunreachable_carrier\n");
        let projected =
            residual_rows("# h\nr\tg\tunreachable_carrier\nr\th\tunreachable_carrier\n");
        assert!(residual_growth_in_build(&base, &projected, false).is_empty());
        let reversed = residual_rows("# h\nr\tg\tgeneric_function\nr\th\tgeneric_function\n");
        assert_eq!(
            residual_growth_in_build(&base, &reversed, false),
            vec!["cause of r\th changed from unreachable_carrier to generic_function".to_string()]
        );
        let added = residual_rows(
            "# h\nr\tg\tgeneric_function\nr\th\tunreachable_carrier\nr\tn\tunreachable_carrier\n",
        );
        assert_eq!(
            residual_growth_in_build(&base, &added, false),
            vec!["added r\tn\tunreachable_carrier".to_string()]
        );
    }

    #[test]
    fn shrink_check_rejects_an_added_row_and_a_weakened_cause() {
        let base = residual_rows("# h\na\tf\tasync_function\na\tg\tconstant_value\n");
        let added =
            residual_rows("# h\na\tf\tasync_function\na\tg\tconstant_value\nb\th\ttype_value\n");
        assert_eq!(
            residual_growth(&base, &added),
            vec!["added b\th\ttype_value".to_string()]
        );
        let weakened =
            residual_rows("# h\na\tf\tskip:extension_policy_skip\na\tg\tconstant_value\n");
        assert_eq!(residual_growth(&base, &weakened).len(), 1);
        let shrunk = residual_rows("# h\na\tg\tconstant_value\n");
        assert!(residual_growth(&base, &shrunk).is_empty());
    }

    #[test]
    #[should_panic(expected = "duplicate residual row")]
    fn rejects_a_duplicate_row() {
        residual_rows("# h\na\tf\tasync_function\na\tf\tasync_function\n");
    }

    #[test]
    fn renders_only_actionable_rows_in_order() {
        let rows = [
            row("a", "f", Status::Generated),
            row("a", "g", Status::Actionable("async_function".to_string())),
            row("b", "h", Status::ByDesign("browser_runtime: x".to_string())),
        ];
        assert_eq!(
            render_residual(&rows),
            "# package\texport\tcause\na\tg\tasync_function\n"
        );
    }
}

mod by_design {
    use super::*;

    #[test]
    fn committed_table_parses_and_every_reason_names_a_class() {
        let table = parse_by_design(COMMITTED_BY_DESIGN).unwrap();
        assert!(!table.is_empty());
        for reason in table.values() {
            let class = reason.split_once(": ").unwrap().0;
            assert!(BY_DESIGN_CLASSES.iter().any(|(name, _)| *name == class));
        }
    }

    #[test]
    fn rejects_lowering_causes_dressed_as_reasons() {
        for reason in [
            "browser_runtime: async API",
            "browser_runtime: takes a callback",
            "browser_runtime: optional fields",
            "browser_runtime: not re-exported at the crate root",
            "browser_runtime: hard to lower",
            "browser_runtime: no Rust implementation",
            "javascript_runtime: a generic function",
        ] {
            assert!(validate_reason(reason).is_err(), "{reason} must be refused");
        }
    }

    #[test]
    fn rejects_an_unknown_class_and_empty_prose() {
        assert!(validate_reason("too_complex: reasons").is_err());
        assert!(validate_reason("browser_runtime: ").is_err());
        assert!(validate_reason("browser_runtime").is_err());
        assert!(validate_reason("browser_runtime: draws through a Canvas 2D context").is_ok());
    }

    #[test]
    fn rejects_a_duplicate_row() {
        let text = "a\tf\tbrowser_runtime: x y\na\tf\tbrowser_runtime: x y\n";
        assert!(parse_by_design(text).is_err());
    }

    #[test]
    fn reports_a_row_that_covers_no_ungenerated_value_without_failing() {
        let table = parse_by_design("a\tf\tbrowser_runtime: x y\n").unwrap();
        let rows = [row("a", "f", Status::Generated)];
        assert_eq!(get_uncovered_by_design_rows(&rows, &table), ["a\tf"]);
        let rows = [row(
            "a",
            "f",
            Status::ByDesign("browser_runtime: x y".to_string()),
        )];
        assert!(get_uncovered_by_design_rows(&rows, &table).is_empty());
    }
}

mod discovery {
    use super::*;

    fn fixture(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("flight-ffi-root-census")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (file, content) in files {
            std::fs::write(root.join(file), content).unwrap();
        }
        return root;
    }

    #[test]
    fn follows_braced_globbed_and_renamed_reexports() {
        let root = fixture(
            "reexports",
            &[
                (
                    "lib.rs",
                    "mod a;\nmod b;\nmod c;\npub use a::{\n    alpha,\n    Beta,\n};\npub use crate::b::*;\npub use c::gamma as delta;\n",
                ),
                (
                    "a.rs",
                    "pub fn alpha() {}\npub struct Beta;\npub fn hidden() {}\n",
                ),
                (
                    "b.rs",
                    "pub fn bravo() {}\npub struct Bravo;\npub const BRAVO_SIZE: usize = 2;\npub static BRAVO_TABLE: [u8; 1] = [0];\nconst HIDDEN_SIZE: usize = 1;\nfn private() {}\n",
                ),
                ("c.rs", "pub fn gamma() {}\n"),
            ],
        );
        let exports = collect_module_exports(&root, &root.join("lib.rs"));
        assert_eq!(
            exports.functions,
            BTreeSet::from(["alpha", "bravo", "delta"].map(String::from))
        );
        assert_eq!(
            exports.types,
            BTreeSet::from(["Beta", "Bravo"].map(String::from))
        );
        assert_eq!(
            exports.constants,
            BTreeSet::from(["BRAVO_SIZE", "BRAVO_TABLE"].map(String::from))
        );
    }

    #[test]
    fn decides_library_files_from_module_declarations_not_names() {
        let root = fixture(
            "library",
            &[
                (
                    "lib.rs",
                    "mod hit_tests;\nmod register_text_hit_test;\n#[cfg(test)]\nmod hit_tests_test;\n",
                ),
                ("hit_tests.rs", ""),
                ("register_text_hit_test.rs", ""),
                ("hit_tests_test.rs", ""),
                ("stray.rs", ""),
            ],
        );
        assert!(is_library_source(&root, "lib.rs"));
        assert!(is_library_source(&root, "hit_tests.rs"));
        assert!(is_library_source(&root, "register_text_hit_test.rs"));
        assert!(!is_library_source(&root, "hit_tests_test.rs"));
        assert!(!is_library_source(&root, "stray.rs"));
    }
}

#[test]
fn census_covers_the_named_omissions() {
    let census: BTreeMap<(String, String), String> = generated_census()
        .lines()
        .skip(2)
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            (
                (fields[0].to_string(), fields[1].to_string()),
                fields[2].to_string(),
            )
        })
        .collect();
    // Functions behind lib-level `pub use` globs and braced lists in flight-input and flight-swf
    // are discovered: each crate has generated values, and none is left undiscovered.
    for package in ["input", "swf"] {
        assert!(
            census
                .iter()
                .any(|((owner, _), class)| owner == package && class == "generated"),
            "{package} must have generated root values"
        );
    }
    assert!(
        !generated_census().contains("\tundiscovered_function"),
        "no root function may be left undiscovered"
    );
}

#[test]
fn signal_generic_roots_use_their_concrete_native_compositions() {
    let census = generated_census();
    for name in [
        "cancelSignal",
        "clearSignal",
        "connectSignal",
        "connectSignalDebounced",
        "connectSignalThrottled",
        "connectSignalTracked",
        "createSignal",
        "disconnectSignal",
        "emitSignal",
        "emitSignalSafe",
        "getSignalSlotCount",
        "hasSignalSlots",
        "isSlotConnected",
    ] {
        let expected = format!("signals\t{name}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == expected),
            "{name} must resolve through the typed signal composition"
        );
    }
}

#[test]
fn mesh_materials_owner_unlocks_every_concrete_mesh_factory() {
    let census = generated_census();
    for name in ["createBillboard", "createInstancedMesh", "createMesh"] {
        let expected = format!("scene3d\t{name}\tgenerated\t");
        assert!(
            census.lines().any(|line| line == expected),
            "{name} must consume the owned MeshMaterials carrier"
        );
    }
}

#[test]
fn drawable_surface_operations_follow_the_native_renderer() {
    let rows = residual_rows(generated_residual());
    for &(operation, owner) in public_perimeter::SURFACE_NATIVE_OWNERS {
        let cause = rows.get(&("surface".to_string(), operation.to_string()));
        if owner == "flight-render-gl" && !HOST_GL_BUILD {
            assert_eq!(cause.map(String::as_str), Some("unscanned_crate"));
        } else {
            assert_ne!(cause.map(String::as_str), Some("no_rust_implementation"));
        }
    }
}

#[test]
fn bitmap_readback_and_mesh_kind_values_follow_the_native_owners() {
    let census = generated_census();
    for (package, name) in [
        ("bitmap", "captureBitmapFromImageResource"),
        ("meshgeometry", "InstancedMeshKind"),
        ("meshgeometry", "MeshKind"),
    ] {
        let key = format!("{package}\t{name}\t");
        let row = census.lines().find(|line| line.starts_with(&key)).unwrap();
        assert!(!row.ends_with("\tno_rust_implementation"), "{row}");
    }
}

#[test]
fn wasm_facade_operations_follow_the_native_owner() {
    let rows: BTreeMap<_, _> = generated_census()
        .lines()
        .skip(2)
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some((
                (fields.next()?, fields.next()?),
                (fields.next()?, fields.next()?),
            ))
        })
        .collect();
    for (facade, native, operation) in [
        ("bitmap-wasm", "bitmap", "applyBitmapCurve"),
        ("bitmap-wasm", "bitmap", "getBitmapHistogram"),
        ("compression-wasm", "compression", "compressDeflate"),
        ("compression-wasm", "compression", "decompressLzma"),
        ("compression-wasm", "compression", "sdkHostCompressDeflate"),
    ] {
        let facade_status = rows[&(facade, operation)];
        assert_eq!(facade_status, rows[&(native, operation)]);
        assert_ne!(facade_status.0, "by_design");
        assert_ne!(facade_status.1, "unscanned_crate");
    }
    for (facade, operation) in [
        ("bitmap-wasm", "initBitmapWasm"),
        ("compression-wasm", "initCompressionWasm"),
        ("physics2d-abi-wasm", "createPhysics2DAbi"),
        ("physics2d-abi-wasm", "initPhysics2DAbiWasm"),
        ("physics3d-abi-wasm", "createPhysics3DAbi"),
        ("physics3d-abi-wasm", "initPhysics3DAbiWasm"),
    ] {
        assert_eq!(rows[&(facade, operation)].0, "by_design");
    }
}

#[test]
fn texture_source_kinds_follow_their_native_owners() {
    let census = generated_census();
    for name in [
        "BitmapTextureSourceKind",
        "CompressedImageTextureSourceKind",
        "ExternalTextureSourceKind",
        "ImageTextureSourceKind",
        "RenderTargetTextureSourceKind",
    ] {
        let prefix = format!("texture\t{name}\tgenerated\t");
        assert!(
            census.lines().any(|line| line.starts_with(&prefix)),
            "{name}"
        );
    }
}

#[test]
fn texture_operations_follow_their_native_owners() {
    let census = generated_census();
    for &(name, _) in public_perimeter::TEXTURE_NATIVE_OWNERS
        .iter()
        .filter(|&&(name, _)| !name.ends_with("Kind"))
    {
        let generated = format!("texture\t{name}\tgenerated\t");
        let blocked_by_carrier = format!("texture\t{name}\tactionable\tunreachable_carrier");
        assert!(
            census
                .lines()
                .any(|line| line == generated || line == blocked_by_carrier),
            "{name} must use the existing native operation"
        );
    }
    let rust = crate::generated("ffi_generated.rs");
    assert!(!rust.contains("fn flight_set_video_texture_source__texture("));
}

fn generated_wrapper(name: &str) -> &'static str {
    return crate::generated("ffi_generated.rs")
        .split_once(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("missing generated wrapper {name}"))
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
}

#[test]
fn render_texture_constructor_and_pool_share_the_texture2d_handle() {
    let graph = crate::generated("ffi_reachability_graph.tsv");
    for symbol in [
        "flight_create_render_texture",
        "flight_acquire_wgpu_render_texture",
    ] {
        let expected = format!("produce|{symbol}|Box<flight_sdk::Ref<flight_sdk::Texture2D>>");
        assert!(
            graph.lines().any(|line| line == expected),
            "{symbol}: {expected}"
        );
    }
    let census = generated_census();
    assert!(
        census
            .lines()
            .any(|line| line == "texture\tcreateRenderTexture\tgenerated\t")
    );
}

#[cfg(feature = "host-sdl")]
#[test]
fn gl_render_texture_destroy_and_explain_take_the_pool_handle_type() {
    for operation in ["destroy", "explain"] {
        let symbol = format!("flight_{operation}_gl_render_texture__texture2_d");
        let body = generated_wrapper(&symbol);
        assert!(body.contains("flight_sdk::Ref<flight_sdk::Texture2D>"));
        assert!(!crate::generated("ffi_generated.rs").contains(&format!(
            "fn flight_{operation}_gl_render_texture__texture("
        )));
    }
}

#[test]
fn wgpu_render_texture_pool_rejects_null_inputs_and_contains_panics() {
    for (symbol, input, refusal) in [
        (
            "flight_acquire_wgpu_render_texture",
            "descriptor",
            "return std::ptr::null_mut();",
        ),
        (
            "flight_release_wgpu_render_texture",
            "render_texture",
            "return;",
        ),
        ("flight_destroy_wgpu_render_texture_pool", "pool", "return;"),
    ] {
        let body = generated_wrapper(symbol);
        let (guard, invocation) = body.split_once("std::panic::catch_unwind").unwrap();
        assert!(guard.contains("state.is_null() || pool.is_null()"));
        assert!(guard.contains(&format!("{input}.is_null()")));
        assert!(guard.contains(refusal));
        assert!(invocation.contains(&format!("Err(_) => {{ {refusal} }}")));
    }
}

#[test]
fn wrappers_wait_for_their_native_carriers() {
    let rust = crate::generated("ffi_generated.rs");
    for &(function, _) in public_perimeter::NATIVE_CARRIER_BLOCKED_FNS {
        let generated_by_host = (cfg!(feature = "host-image-wgpu")
            && public_perimeter::HOST_IMAGE_WGPU_SATISFIED_NATIVE_CARRIER_FNS.contains(&function))
            || (cfg!(feature = "gl")
                && public_perimeter::GL_SATISFIED_NATIVE_CARRIER_FNS.contains(&function))
            || (cfg!(feature = "host-sdl")
                && public_perimeter::HOST_SDL_SATISFIED_NATIVE_CARRIER_FNS.contains(&function))
            || (cfg!(feature = "host-winit")
                && public_perimeter::HOST_WINIT_SATISFIED_NATIVE_CARRIER_FNS.contains(&function));
        assert_eq!(
            rust.contains(&format!("fn flight_{function}(")),
            generated_by_host,
            "{function}",
        );
        assert!(!rust.contains(&format!("fn flight_{function}__")));
    }
    let mut documented_sources = BTreeSet::new();
    for report in crate::generated("ffi_stats.txt")
        .lines()
        .filter_map(|line| line.strip_prefix("  blocked carrier: "))
    {
        let (source, carrier) = report.split_once(": requires ").unwrap();
        let (package, function) = source.split_once('|').unwrap();
        assert!(package.starts_with("flight-") && documented_sources.insert(source));
        assert!(
            public_perimeter::NATIVE_CARRIER_BLOCKED_FNS.contains(&(function, carrier)),
            "{source} must identify a known missing carrier"
        );
    }
    // The C-implemented LogTransport carrier produces the owned transport the file log sink takes,
    // so both sink wrappers and the teardown outcome's accessors are generated.
    assert!(rust.contains("fn flight_create_file_log_sink("));
    assert!(rust.contains("fn flight_destroy_file_log_sink("));
    assert!(rust.contains("fn flight_get_file_log_sink_destroy_outcome_reason("));
    let rows = residual_rows(generated_residual());
    for (package, name) in [("log", "createFileLogSink"), ("log", "destroyFileLogSink")] {
        assert_eq!(
            rows.get(&(package.to_string(), name.to_string()))
                .map(String::as_str),
            None,
            "{name}"
        );
    }
}

#[cfg(feature = "host-winit")]
#[test]
fn winit_native_surface_handle_wrapper_resolves_surface_ref_tokens() {
    let wrapper = generated_wrapper("flight_create_wgpu_surface_from_native_handle");
    assert!(wrapper.contains("handle: *const flight_sdk::SurfaceRef"));
    assert!(wrapper.contains("ffi_resolve_winit_lent_surface(handle)"));
    assert!(wrapper.contains("flight_sdk::get_surface_handle(&*ffi_surface_guard_handle)"));
}

#[cfg(feature = "host-sdl")]
#[test]
fn native_surface_handle_wrappers_resolve_surface_ref_tokens() {
    for name in [
        "flight_create_gl_surface_from_native_handle",
        "flight_create_wgpu_surface_from_native_handle",
    ] {
        let wrapper = generated_wrapper(name);
        assert!(
            wrapper.contains("handle: *const flight_sdk::SurfaceRef"),
            "{name} must accept the canonical surface carrier"
        );
        assert!(
            wrapper.contains("ffi_resolve_sdl_window_carrier(handle)"),
            "{name} must resolve the host-lent token"
        );
        assert!(
            wrapper.contains("flight_sdk::get_surface_handle(&*ffi_surface_guard_handle)"),
            "{name} must clone the private native identity from the surface"
        );
    }
}

#[test]
fn particle_descriptors_use_their_native_factories() {
    let census = generated_census();
    for &(name, _) in public_perimeter::PARTICLE_FORMAT_NATIVE_NAMES {
        let generated = format!("particles-formats\t{name}\tgenerated\t");
        assert!(census.lines().any(|line| line == generated), "{name}");
    }
}

#[cfg(feature = "host-sdl")]
#[test]
fn sdl_builtins_have_reachable_gl_wrappers() {
    for (package, operation) in [
        ("effects-gl", "createGlEffectState"),
        ("render-gl", "attachWindowRenderContext"),
        ("render-gl", "createGlTextureRenderTarget"),
        ("render-gl", "beginGlRenderPass"),
        ("render-gl", "createGlRenderState"),
        ("render-gl", "createGlRenderViewResources"),
        ("render-gl", "createGlScreenRenderTarget"),
        ("render-gl", "renderIntoGlRenderTexture"),
        ("render-gl", "resolveGlQuadMaterialRenderer"),
        ("render-gl", "withGlRenderState"),
        ("scene3d-gl", "renderGlScene3D"),
        ("scene2d-gl", "renderGlScene2D"),
        ("scene3d-gl", "bakeGlEnvironmentIbl"),
        ("surface", "createGlSurface"),
        ("surface", "createGlSurfaceFromNativeHandle"),
        ("surface", "createWgpuSurfaceFromNativeHandle"),
        ("surface", "destroyGlSurface"),
        ("surface", "destroyWgpuSurface"),
    ] {
        let expected = format!("{package}\t{operation}\tgenerated");
        assert!(
            generated_census().lines().any(|line| {
                line.strip_prefix(&expected)
                    .is_some_and(|suffix| suffix.starts_with('\t'))
            }),
            "{package}/{operation} must be generated and reachable under host-sdl"
        );
    }
    assert!(
        generated_residual().lines().all(|line| {
            let mut fields = line.split('\t');
            let package = fields.next().unwrap_or_default();
            let _ = fields.next();
            !matches!(
                package,
                "effects-gl" | "render-gl" | "scene2d-gl" | "scene3d-gl"
            ) || fields.next() != Some("unscanned_crate")
        }),
        "host-sdl must classify its scanned GL packages using their actual lowering results"
    );
}
