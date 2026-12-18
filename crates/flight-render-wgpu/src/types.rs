//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) D17: render-wgpu contracts carry native wgpu values and Rust callback/trait-object forms of the TS GPU* and closure types
// flight-lint: allow-file(contract-vocabulary, file-structure, sugar-delegates) D17 native wgpu binding: the backend's contract types hold host-supplied wgpu resources, and the render-state trait implementations are required plumbing
//! The WebGPU backend contract types (TS `types/src/Wgpu*.ts` owned by render-wgpu). Native GPU
//! objects are the host-supplied `wgpu` resources (D17); the device tier is shared by every render
//! state built on one device, and per-state frame scaffolding lives in the state's runtime.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock, Weak};

use flight_camera::Camera3D;
use flight_effects::Effect;
use flight_entity::{AnySlot, Entity, EntityRuntimeSlot, Float32Array, Ref};
use flight_host::{HostImageSource, HostSpawnCapability, WgpuDevice, WgpuSurfaceContext};
use flight_image::{HostImageCapability, ImageResolverState};
use flight_lighting::{Scene3DLightBlock, Scene3DLightsLike};
use flight_materials::{
    BlendMode, ColorScaleBias, Material, Material2D, MaterialData, TintMaterialData,
};
use flight_meshgeometry::MeshGeometry;
use flight_node::NodeRef;
use flight_platform::PlatformEndianness;
use flight_registry::KindMap;
use flight_render::{
    RenderProxy2D, RenderRegistries, RenderState, RenderStateBackend, RenderStateFields,
    RenderStateRuntime, RenderTexture, Scene3DRenderProxy, ShapeRasterizer,
};
use flight_scene3d::Mesh;
use flight_shading::Modifier;
use flight_signals::Signal;
use flight_stream::SharedFuture;
use flight_surface::{HostCanvasCapability, WgpuPresentationSurface};
use flight_texture::{RenderTargetColorSpace, Sampler, Texture, TextureColorSpace, TextureVariant};
use flight_texture_formats::TextureContainerFormat;
use flight_velocity::VelocityField;

use flight_image::CompressedImageResource;

use crate::wgpu_canvas_context::{WgpuCanvasConfiguration, WgpuCanvasFrame};

/// WebGPU buffer usage flags.
pub const WGPU_BUFFER_USAGE: &[(&str, u32)] = &[
    ("COPY_DST", wgpu::BufferUsages::COPY_DST.bits()),
    ("COPY_SRC", wgpu::BufferUsages::COPY_SRC.bits()),
    ("INDEX", wgpu::BufferUsages::INDEX.bits()),
    ("INDIRECT", wgpu::BufferUsages::INDIRECT.bits()),
    ("MAP_READ", wgpu::BufferUsages::MAP_READ.bits()),
    ("MAP_WRITE", wgpu::BufferUsages::MAP_WRITE.bits()),
    ("QUERY_RESOLVE", wgpu::BufferUsages::QUERY_RESOLVE.bits()),
    ("STORAGE", wgpu::BufferUsages::STORAGE.bits()),
    ("UNIFORM", wgpu::BufferUsages::UNIFORM.bits()),
    ("VERTEX", wgpu::BufferUsages::VERTEX.bits()),
];

/// The uses a custom-draw buffer is read as (TS `WgpuCustomBufferUsage`), combined with `|`. Flight's
/// own codes, shared by every backend's custom-draw resources; every custom buffer can also be
/// written.
pub const WGPU_CUSTOM_BUFFER_USAGE: &[(&str, u32)] =
    &[("INDEX", 2), ("STORAGE", 8), ("UNIFORM", 4), ("VERTEX", 1)];

/// WebGPU color channel write masks.
pub const WGPU_COLOR_WRITE: &[(&str, u32)] = &[
    ("ALL", wgpu::ColorWrites::ALL.bits()),
    ("ALPHA", wgpu::ColorWrites::ALPHA.bits()),
    ("BLUE", wgpu::ColorWrites::BLUE.bits()),
    ("GREEN", wgpu::ColorWrites::GREEN.bits()),
    ("RED", wgpu::ColorWrites::RED.bits()),
];

/// WebGPU map mode flags as accepted by the public TypeScript API.
pub const WGPU_MAP_MODE: &[(&str, u32)] = &[("READ", 0x0001), ("WRITE", 0x0002)];

/// WebGPU shader stage visibility flags.
pub const WGPU_SHADER_STAGE: &[(&str, u32)] = &[
    ("COMPUTE", wgpu::ShaderStages::COMPUTE.bits()),
    ("FRAGMENT", wgpu::ShaderStages::FRAGMENT.bits()),
    ("VERTEX", wgpu::ShaderStages::VERTEX.bits()),
];

/// WebGPU texture usage flags.
pub const WGPU_TEXTURE_USAGE: &[(&str, u32)] = &[
    ("COPY_DST", wgpu::TextureUsages::COPY_DST.bits()),
    ("COPY_SRC", wgpu::TextureUsages::COPY_SRC.bits()),
    (
        "RENDER_ATTACHMENT",
        wgpu::TextureUsages::RENDER_ATTACHMENT.bits(),
    ),
    (
        "STORAGE_BINDING",
        wgpu::TextureUsages::STORAGE_BINDING.bits(),
    ),
    (
        "TEXTURE_BINDING",
        wgpu::TextureUsages::TEXTURE_BINDING.bits(),
    ),
];

/// The native payload of a `flight_host::WgpuDevice` handle (D26 Q1: a native device carries its
/// queue). A host provider wraps exactly this value in the handle it supplies, built with
/// `create_wgpu_native_device`. `lost` is the device's stored loss promise (TS `GPUDevice.lost`,
/// D20): registered when the payload is constructed, before any loss can occur, it resolves once
/// and every clone of the payload shares it.
#[derive(Clone)]
pub struct WgpuNativeDevice {
    /// Captured by the opening host. A device supplied without its adapter has no flag snapshot.
    pub downlevel: Option<wgpu::DownlevelCapabilities>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub(crate) lost: SharedFuture<WgpuDeviceLostInfo>,
    // The host's spawn capability (D5, D15/D20): device-loss continuations run on it.
    pub(crate) host_spawn: HostSpawnCapability,
    pub(crate) command_observer:
        Arc<RwLock<Option<crate::wgpu_command_observer::WgpuCommandObserver>>>,
}

/// The construction-time hook that settles a device's stored loss promise (D20, Principal
/// cafc5d6b): resolving it settles `lost` once for every awaiter. Tests inject a loss through this
/// same hook.
#[derive(Clone)]
pub struct WgpuDeviceLossHook {
    pub(crate) inner: Arc<Mutex<WgpuDeviceLossHookState>>,
}

pub(crate) struct WgpuDeviceLossHookState {
    pub(crate) resolved: Option<WgpuDeviceLostInfo>,
    pub(crate) sender: Option<futures::channel::oneshot::Sender<WgpuDeviceLostInfo>>,
}

/// Why a device was lost (TS `GPUDeviceLostReason`): `Destroyed` is Flight's own orderly release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuDeviceLostReason {
    Destroyed,
    Unknown,
}

/// The device's own loss report, carried through unchanged (TS `GPUDeviceLostInfo`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WgpuDeviceLostInfo {
    pub message: String,
    pub reason: WgpuDeviceLostReason,
}

/// Loss notification for one physical device (TS `WgpuDeviceSignals`). Emits at most once, and
/// only for an unexpected loss.
#[derive(Clone)]
pub struct WgpuDeviceSignals {
    pub on_device_lost: Signal<WgpuDeviceLostInfo>,
}

/// Device-native objects allocated together on first rendering use (TS
/// `WgpuDeviceRuntimeResources`).
#[derive(Clone, Debug)]
pub struct WgpuDeviceRuntimeResources {
    pub linear_sampler: wgpu::Sampler,
    pub nearest_sampler: wgpu::Sampler,
    pub texture_bind_group_layout: wgpu::BindGroupLayout,
    pub uniform_bind_group_layout: wgpu::BindGroupLayout,
}

/// One cached mip-chain downsample pipeline and its texture+sampler layout.
#[derive(Clone, Debug)]
pub struct WgpuMipmapPipeline {
    pub bind_group_layout: wgpu::BindGroupLayout,
    pub pipeline: wgpu::RenderPipeline,
}

/// One device-tier teardown (TS `(device: GPUDevice) => void`).
pub type WgpuDeviceTeardown = Arc<dyn Fn(&WgpuNativeDevice) + Send + Sync>;

/// The device tier shared by every state on one device (TS `WgpuDeviceRuntime`): the loss fact,
/// immutable pipelines/layouts/samplers, and uploaded-texture realizations. TS WeakMaps keyed by an
/// entity are keyed by its numeric entity id (D12); the raw host-image cache keeps the exact
/// `HostImageSource` identity.
pub struct WgpuDeviceRuntime {
    pub native: WgpuNativeDevice,
    pub references: u32,
    pub teardowns: Vec<WgpuDeviceTeardown>,
    pub lost: Option<WgpuDeviceLostInfo>,
    pub signals: Option<WgpuDeviceSignals>,
    pub resources: Option<WgpuDeviceRuntimeResources>,
    pub pipeline_cache: HashMap<String, wgpu::RenderPipeline>,
    pub sampler_cache: HashMap<u32, wgpu::Sampler>,
    pub mipmap_pipeline_cache: HashMap<wgpu::TextureFormat, WgpuMipmapPipeline>,
    pub texture_cache: Vec<(Weak<HostImageSource>, Ref<WgpuTextureEntry>)>,
    pub texture_source_premultiplied_texture_cache: HashMap<u64, Ref<WgpuTextureEntry>>,
    pub texture_source_premultiplied_srgb_texture_cache: HashMap<u64, Ref<WgpuTextureEntry>>,
    pub texture_source_straight_texture_cache: HashMap<u64, Ref<WgpuTextureEntry>>,
    pub texture_source_straight_srgb_texture_cache: HashMap<u64, Ref<WgpuTextureEntry>>,
    pub video_texture_cache: Option<HashMap<u64, Ref<WgpuTextureEntry>>>,
    pub video_srgb_texture_cache: Option<HashMap<u64, Ref<WgpuTextureEntry>>>,
    pub wgpu_external_texture_cache: Option<HashMap<u64, Ref<WgpuTextureEntry>>>,
    pub wgpu_render_texture_cache: Option<HashMap<u64, WgpuRenderTextureEntry>>,
    pub scene_mesh_upload_cache: Option<HashMap<u64, WgpuMeshUpload>>,
    pub standard_material_module: Option<wgpu::ShaderModule>,
    pub color_scale_bias_module: Option<wgpu::ShaderModule>,
    pub packed_tint_module: Option<wgpu::ShaderModule>,
    pub color_matrix_module: Option<wgpu::ShaderModule>,
    pub shape_mesh_color_scale_bias_pipelines: Option<HashMap<String, WgpuShapeMeshPipeline>>,
    pub particle_resources: Option<WgpuParticleResources>,
    pub quad_batch_resources: Option<WgpuQuadBatchResources>,
    pub triangles_resources: Option<WgpuTrianglesResources>,
    pub custom_batch_resources: Option<WgpuCustomBatchResources>,
}

/// Shared handle to one device tier.
pub type WgpuDeviceRuntimeRef = Ref<WgpuDeviceRuntime>;

/// A device a render state can be built on (TS `WgpuDeviceState`). The device tier lives behind the
/// entity, shared by every state derived from it.
#[derive(Clone)]
pub struct WgpuDeviceState {
    pub(crate) runtime: EntityRuntimeSlot,
    pub device: WgpuDevice,
    pub(crate) context: Option<WgpuDeviceRuntimeRef>,
}

/// The per-state blend hook (TS `applyBlendMode`).
pub type WgpuApplyBlendMode = fn(&mut WgpuRenderState, Option<&BlendMode>);

/// The shared cell holding a state's blend hook. Derived offscreen states resolve their parent's
/// cell at the draw seam, so support enabled after derivation is visible to them.
pub type WgpuApplyBlendModeSlot = Arc<RwLock<Option<WgpuApplyBlendMode>>>;

/// A derived state's link to the state it was derived from (TS `applyBlendModeParent`): the
/// parent's hook cell and the parent's own link. Both are shared cells, so a hook installed or a
/// parent re-linked after derivation is visible through the whole chain.
#[derive(Clone)]
pub struct WgpuApplyBlendModeParent {
    pub apply_blend_mode: WgpuApplyBlendModeSlot,
    pub parent: WgpuApplyBlendModeParentSlot,
}

/// The shared cell holding a state's derivation link; `None` for a root state.
pub type WgpuApplyBlendModeParentSlot = Arc<RwLock<Option<WgpuApplyBlendModeParent>>>;

/// One state-tier teardown (TS `(state: WgpuRenderState) => void`).
pub type WgpuRenderStateTeardown = Arc<dyn Fn(&mut WgpuRenderState) + Send + Sync>;

/// The WebGPU render state (TS `WgpuRenderState extends RenderState`). `Send + Sync` (D17): every
/// native object it holds is a thread-safe `wgpu` handle.
pub struct WgpuRenderState {
    pub(crate) render: RenderStateFields,
    pub(crate) render_runtime: RenderStateRuntime<WgpuRenderState>,
    pub(crate) render_registries: RenderRegistries<WgpuRenderState>,
    pub apply_blend_mode: WgpuApplyBlendModeSlot,
    pub device_state: WgpuDeviceState,
    pub device: WgpuDevice,
    pub format: wgpu::TextureFormat,
    // The host capabilities the raster paths (text, rasterized shapes) allocate surfaces and images
    // through (TS `RenderState.canvasHost` / `imageHost`, backend fields per D17).
    pub canvas_host: Option<HostCanvasCapability>,
    pub image_host: Option<HostImageCapability>,
    // The host image measurer invalidation re-measures surface images through (TS module-global
    // `registerHostImageDimensionResolver`; D5 caller-owned and shared). `None` keeps the size the
    // image host measured, as TS does with no resolver registered.
    pub image_resolver: Option<Ref<ImageResolverState>>,
    pub(crate) runtime: WgpuRenderStateRuntime,
}

/// The outcome of deriving an offscreen state from an existing one (TS
/// `WgpuOffscreenRenderStateResult`): a dead device is an expected outcome, reported rather than
/// thrown.
// The ok arm carries the whole derived state by value, as the source returns it; boxing it would
// change the result shape.
#[allow(clippy::large_enum_variant)]
pub enum WgpuOffscreenRenderStateResult {
    DeviceLost(WgpuOffscreenRenderStateDeviceLost),
    Ok(WgpuOffscreenRenderStateOk),
}

/// The `device-lost` arm: the device's own loss report.
pub struct WgpuOffscreenRenderStateDeviceLost {
    pub(crate) runtime: EntityRuntimeSlot,
    pub info: WgpuDeviceLostInfo,
}

/// The `ok` arm: the derived state.
pub struct WgpuOffscreenRenderStateOk {
    pub(crate) runtime: EntityRuntimeSlot,
    pub state: WgpuRenderState,
}

/// The color-adjustment value forms the quad paths accept (TS `ColorScaleBias | TintMaterialData |
/// readonly number[]`).
#[derive(Clone, Debug)]
pub enum WgpuColorScaleBiasInput {
    ColorScaleBias(ColorScaleBias),
    TintMaterialData(TintMaterialData),
    Values(WgpuColorScaleBiasValues),
}

/// The opt-in inline color-adjustment fold for the WebGPU sprite/quad batch (TS
/// `WgpuColorAdjustmentMaterialFeature`). Registered as persistent per-state policy by
/// scene2d-wgpu's `register_wgpu_color_adjustment_material_feature`; absent on a state that never
/// opted in. The shader chunks are the backend-authored pointwise color remap spliced into promoted
/// material-family variants (3D compilers read only these); `draw_shape_meshes` is the optional
/// tessellated solid-fill hook; `record` folds one instance's adjustment into the active batch;
/// `resolve_flush` returns a tinted batch's group-3 storage data and folded module, or `None` for
/// the lean material path.
pub struct WgpuColorAdjustmentMaterialFeature {
    pub fragment_shader_chunk: &'static str,
    pub matrix_fragment_shader_chunk: &'static str,
    pub draw_shape_meshes: Option<
        fn(
            &mut WgpuRenderState,
            &RenderProxy2D<WgpuRenderState>,
            &[WgpuShapeMesh],
            &mut WgpuShapeMeshBuffers,
        ),
    >,
    pub record: fn(&mut WgpuRenderStateRuntime, Option<&WgpuColorScaleBiasInput>, u32),
    pub resolve_flush: fn(&mut WgpuRenderState, u32) -> Option<WgpuColorAdjustmentFlush>,
}

/// One tessellated solid fill or stroke (TS `WgpuShapeMesh`): float2 positions, uint16 triangle
/// indices, the region's packed `0xRRGGBBAA` color and its alpha.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WgpuShapeMesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
    pub color: u32,
    pub alpha: f32,
}

/// Reports a color adjustment recorded while no feature is registered (TS
/// `WgpuColorAdjustmentMaterialFeatureGuard`).
pub type WgpuColorAdjustmentMaterialFeatureGuard =
    fn(&mut WgpuRenderState, &WgpuColorScaleBiasInput);

/// What a velocity writer draws through (TS `WgpuVelocityContext`): the state, the render-agnostic
/// velocity field, the target's pixel size and the state's pixel ratio.
// flight-lint: allow(f64) width/height and pixel_ratio are CPU spatial values in f64 (foreman-e0d2390c, foreman-2c184842): u32 device sizes widen exactly; only GPU extents stay u32
pub struct WgpuVelocityContext<'a> {
    pub state: &'a mut WgpuRenderState,
    pub field: &'a VelocityField,
    pub width: f64,
    pub height: f64,
    pub pixel_ratio: f64,
}

/// Draws one renderable kind's velocity into the bound velocity target during the velocity pass (TS
/// `WgpuVelocityWriter`), registered per kind: the draw-time analog of a color renderer.
pub type WgpuVelocityWriter = fn(&mut WgpuVelocityContext<'_>, &NodeRef);

/// Raw color-adjustment numbers (TS `readonly number[]`).
#[derive(Clone, Debug)]
pub struct WgpuColorScaleBiasValues {
    pub values: Vec<f32>,
}

/// The per-flush realization of a tinted batch (TS `WgpuColorAdjustmentFlush`).
#[derive(Clone, Debug)]
pub struct WgpuColorAdjustmentFlush {
    pub data: WgpuColorAdjustmentFlushData,
    pub floats: u32,
    pub module: wgpu::ShaderModule,
}

/// The per-instance storage data of one tinted flush (TS `Float32Array | Uint32Array`).
#[derive(Clone, Debug)]
pub enum WgpuColorAdjustmentFlushData {
    F32(WgpuColorAdjustmentFlushF32),
    U32(WgpuColorAdjustmentFlushU32),
}

/// Float per-instance storage (TS `Float32Array`).
#[derive(Clone, Debug)]
pub struct WgpuColorAdjustmentFlushF32 {
    pub data: Vec<f32>,
}

/// Integer per-instance storage (TS `Uint32Array`).
#[derive(Clone, Debug)]
pub struct WgpuColorAdjustmentFlushU32 {
    pub data: Vec<u32>,
}

/// Pure registration policy owned by one WebGPU render pipeline (TS `WgpuRenderRegistries`; the
/// backend-neutral tables live in the state's `RenderRegistries`). Tables are persistent snapshots
/// shared through `Arc`. Effect registrations are typed (`WgpuEffectRegistration`, the plugin
/// interface this crate owns), as are the shape rasterizer (render's `ShapeRasterizer`) and the
/// velocity writers this crate owns, the color-adjustment feature contract (filled by
/// scene2d-wgpu), and the 3D seams scene3d-wgpu fills: passes, mesh-material renderers, modifier
/// snippets and the GPU skinning adapter, each a typed `&'static` table or fn type (D17).
#[derive(Clone)]
pub struct WgpuRenderRegistries {
    pub blend_realizations: Option<Arc<KindMap<crate::WgpuBlendRealization>>>,
    pub color_adjustment_feature: Option<&'static WgpuColorAdjustmentMaterialFeature>,
    pub color_adjustment_feature_guard: Option<WgpuColorAdjustmentMaterialFeatureGuard>,
    pub compressed_texture_decoder: Option<WgpuCompressedTextureDecoder>,
    pub compressed_texture_upload: Option<WgpuCompressedTextureUploader>,
    // Absent until the first registration, so a state that never draws a custom-shaded batch
    // carries nothing.
    pub custom_batch_shader_guard: Option<WgpuCustomBatchShaderGuard>,
    pub custom_batch_shaders: Option<Arc<KindMap<WgpuCustomBatchShaderSource>>>,
    pub custom_effect_shaders: Option<Arc<KindMap<Arc<WgpuCustomShaderEffectSource>>>>,
    pub custom_material_shaders: Arc<KindMap<WgpuCustomMaterialShaderSource>>,
    pub effects: Arc<KindMap<WgpuEffectRegistration>>,
    pub gpu_skinning: Option<&'static WgpuSkinningAdapter>,
    pub material_renderers: Arc<KindMap<WgpuMaterialRenderer>>,
    pub modifier_snippets: Arc<KindMap<&'static WgpuModifierSnippet>>,
    pub passes: Option<Arc<Vec<WgpuScene3DPass>>>,
    pub shape_rasterizer: Option<ShapeRasterizer<WgpuRenderState>>,
    pub texture_resolvers: Arc<KindMap<WgpuTextureResolver>>,
    pub velocity_writers: Arc<KindMap<WgpuVelocityWriter>>,
}

/// Source and resource bindings for a fullscreen custom effect.
#[derive(Clone, Debug)]
pub struct WgpuCustomShaderEffectSource {
    pub bindings: WgpuCustomShaderEffectBindings,
    pub fragment_source: Box<str>,
}

/// Names and layouts in a custom effect's fragment shader.
#[derive(Clone, Debug, Default)]
pub struct WgpuCustomShaderEffectBindings {
    pub bitmap_inputs: Vec<String>,
    pub uniform_byte_size: u32,
    pub uniforms: Vec<WgpuCustomShaderEffectUniformBinding>,
}

/// A named numeric value in the fragment shader's uniform buffer, with byte offsets and stride.
#[derive(Clone, Debug)]
pub struct WgpuCustomShaderEffectUniformBinding {
    pub byte_offset: u32,
    pub byte_stride: u32,
    pub name: String,
    pub value_count: u32,
}

/// What a WebGPU effect runner is handed (TS `WgpuEffectContext`): the state, the input it reads,
/// the output it writes, the pool it borrows intermediate targets from, and the scene G-buffer
/// attachments (`None` when the scene did not produce them; depth- and velocity-dependent recipes
/// then fall back to color-only paths). `source` and `dest` are distinct targets the pipeline
/// ping-pongs between stages.
pub struct WgpuEffectContext<'a> {
    pub state: &'a mut WgpuRenderState,
    pub source: Ref<WgpuTextureRenderTarget>,
    pub dest: Ref<WgpuTextureRenderTarget>,
    pub pool: &'a mut WgpuRenderTargetPool,
    pub scene_depth_texture: Option<wgpu::Texture>,
    pub scene_velocity_texture: Option<wgpu::Texture>,
}

/// The per-backend realization registered against an effect kind (TS `WgpuEffectRunner`): one
/// function over targets.
pub type WgpuEffectRunner = fn(&mut WgpuEffectContext<'_>, &dyn Effect);

/// Whether one effect instance can resolve the external resources it names (TS
/// `WgpuEffectResolver`).
pub type WgpuEffectResolver = fn(&mut WgpuRenderState, &dyn Effect) -> bool;

/// One effect-registry entry (TS `WgpuEffectRegistration`): the runner and its optional
/// per-instance resolver.
#[derive(Clone, Copy)]
pub struct WgpuEffectRegistration {
    pub is_resolvable: Option<WgpuEffectResolver>,
    pub runner: WgpuEffectRunner,
}

/// One material-renderer table entry (TS `WgpuMeshMaterialRenderer | WgpuQuadMaterialRenderer`): each
/// reader takes only its own family's variant, so a kind both scenes use never crosses over.
// flight-lint: allow(enum-payload-named) D17 typed renderer table entry: the mesh arm holds the registered `&'static` renderer, as the scene2d node-renderer tables do
#[derive(Clone)]
pub enum WgpuMaterialRenderer {
    Mesh(&'static WgpuMeshMaterialRenderer),
    Quad(WgpuQuadMaterialRenderer),
}

/// Per-backend 3D draw behavior for a material kind (TS `WgpuMeshMaterialRenderer`), registered
/// against the kind in the shared material-renderer table and filled by scene3d-wgpu. `bind` binds
/// the pipeline and uploads the per-run camera, light block and material once per contiguous run
/// (`None` only for the default material); `draw` uploads geometry lazily and issues one subset's
/// draw. The light block arrives as its shared handle: its identity keys the per-block Frame
/// binding (TS: the block object), and that cache holds the handle, so the identity cannot be reused.
pub struct WgpuMeshMaterialRenderer {
    pub bind: fn(&mut WgpuRenderState, Option<&dyn Material>, &Ref<Scene3DLightBlock>, &Camera3D),
    pub draw: fn(&mut WgpuRenderState, &Scene3DRenderProxy, &MeshGeometry),
}

/// One 3D pass run after the scene's mesh draws (TS `WgpuScene3DPass`), e.g. the 3D particle
/// emitter pass.
pub type WgpuScene3DPass = fn(&mut WgpuRenderState, &NodeRef, &Camera3D, &Scene3DLightsLike);

/// The GPU skinning seam (TS `WgpuSkinningAdapter`), filled by scene3d-wgpu's adapter: the skinned
/// WGSL prelude extensions, the palette bind groups and layouts for the shadow and mesh paths, the
/// skinned upload and the skinned vertex layouts. The palettes arrive as their shared handles: a
/// palette's identity keys its per-frame arena region (TS: the Float32Array object), and the arena
/// holds the handle for the frame, so that identity cannot be reused.
pub struct WgpuSkinningAdapter {
    pub extend_mesh_prelude: fn(&str) -> String,
    pub extend_shadow_depth_prelude: fn(&str) -> String,
    pub get_draw_bind_group: fn(&mut WgpuRenderState, &Ref<Box<Float32Array>>) -> wgpu::BindGroup,
    pub get_draw_layout: fn(&mut WgpuRenderState) -> wgpu::BindGroupLayout,
    pub get_mesh_draw_bind_group: fn(
        &mut WgpuRenderState,
        &Ref<Box<Float32Array>>,
        &Ref<Box<Float32Array>>,
    ) -> wgpu::BindGroup,
    pub get_mesh_draw_layout: fn(&mut WgpuRenderState) -> wgpu::BindGroupLayout,
    pub get_upload_vertices: fn(&MeshGeometry) -> Option<Vec<f32>>,
    pub has_bind_pose: fn(&MeshGeometry) -> bool,
    pub is_gpu_skinned: fn(&Mesh) -> bool,
    pub vertex_buffer_layouts: &'static [wgpu::VertexBufferLayout<'static>],
}

/// What a modifier snippet compiles against (TS `WgpuModifierCompileContext`): the texture slot
/// allocator and the float offset of the modifier's reserved three-vec4 uniform record (a snippet
/// divides it by 4 for the vec4 index).
pub struct WgpuModifierCompileContext<'a> {
    pub acquire_texture: &'a mut dyn FnMut(Option<&Ref<Texture>>) -> u32,
    pub uniform_base: u32,
}

/// The WGSL one modifier contributes (TS `WgpuModifierContribution`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WgpuModifierContribution {
    pub declarations: Option<String>,
    pub source: String,
}

/// The backend-side WGSL compiler for one open modifier kind (TS `WgpuModifierSnippet extends
/// ModifierDefinition`): the definition's kind, slot and define signature, plus `contribution`
/// emitting WGSL, the optional `bind` writing the modifier's three-vec4 uniform record and the
/// optional `textures` writing its texture references in acquisition order.
pub struct WgpuModifierSnippet {
    pub kind: &'static str,
    pub slot: &'static str,
    pub get_define_signature: Option<fn(&dyn Modifier) -> String>,
    pub bind: Option<fn(&dyn Modifier, &mut [f32], usize)>,
    pub contribution:
        fn(&dyn Modifier, usize, &mut WgpuModifierCompileContext<'_>) -> WgpuModifierContribution,
    pub textures: Option<fn(&dyn Modifier, &mut Vec<Option<Ref<Texture>>>, usize) -> usize>,
}

/// The GPU upload of one mesh geometry on one device (TS `WgpuMeshUpload`), cached in the device
/// tier's scene-mesh upload cache keyed by the geometry's entity id. Non-indexed geometry has no
/// index buffer or format, and `index_count` then carries the vertex count.
#[derive(Clone, Debug)]
pub struct WgpuMeshUpload {
    pub index_buffer: Option<wgpu::Buffer>,
    pub index_count: u32,
    pub index_format: Option<wgpu::IndexFormat>,
    pub skin_bind_uploaded: Option<bool>,
    pub version: u32,
    pub vertex_buffer: wgpu::Buffer,
}

/// Per-backend behavior for a quad-batch material kind (TS `WgpuQuadMaterialRenderer`).
#[derive(Clone)]
pub struct WgpuQuadMaterialRenderer {
    pub instance_float_count: u32,
    pub get_shader_module: fn(&mut WgpuRenderState) -> wgpu::ShaderModule,
    pub pack_instance: Option<
        fn(
            &mut WgpuRenderState,
            Option<&Ref<dyn Material2D>>,
            Option<&Ref<dyn MaterialData>>,
            &mut [f32],
            usize,
        ),
    >,
}

/// Synchronously realizes a texture for one render state (TS `WgpuTextureResolver`); `None` is the
/// not-ready/unsupported sentinel.
pub type WgpuTextureResolver = fn(
    &mut WgpuRenderState,
    &dyn TextureVariant,
    bool,
    TextureColorSpace,
) -> Option<Ref<WgpuTextureEntry>>;

/// CPU fallback for a block-compressed family the device lacks (TS
/// `WgpuCompressedTextureDecoder`): tightly packed RGBA8 for one level, or `None`.
pub type WgpuCompressedTextureDecoder =
    Arc<dyn Fn(TextureContainerFormat, u32, u32, &[u8]) -> Option<Vec<u8>> + Send + Sync>;

/// Opt-in bridge from a compressed image to a sampleable entry (TS
/// `WgpuCompressedTextureUploader`).
pub type WgpuCompressedTextureUploader = fn(
    &mut WgpuRenderState,
    &CompressedImageResource,
    Option<&WgpuCompressedTextureDecoder>,
    Option<TextureColorSpace>,
) -> Option<Ref<WgpuTextureEntry>>;

/// A complete WGSL module registered for a custom shader material (TS
/// `WgpuCustomMaterialShaderSource`).
pub type WgpuCustomMaterialShaderSource = String;

/// Block-compression families enabled on a device (TS `WgpuCompressedTextureSupport`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WgpuCompressedTextureSupport {
    pub astc: bool,
    pub bc: bool,
    pub etc2: bool,
}

/// Adapter capabilities that gate format and feature paths (TS `WgpuAdapterCapabilities`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuAdapterCapabilities {
    pub max_sample_count: u32,
    pub max_texture_dimension_2d: u32,
    pub supports_float32_filterable: bool,
    pub supports_timestamp_query: bool,
}

/// Device-tier particle pipeline resources (TS `WgpuParticleResources`).
#[derive(Clone, Debug)]
pub struct WgpuParticleResources {
    pub instance_bind_group_layout: wgpu::BindGroupLayout,
    pub module: wgpu::ShaderModule,
    pub pipeline_layout: wgpu::PipelineLayout,
    pub pipelines: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
}

/// Device-tier quad-batch pipeline resources (TS `WgpuQuadBatchResources`). Pipelines are keyed by
/// the material's shader module, then by blend+stencil state.
#[derive(Clone, Debug)]
pub struct WgpuQuadBatchResources {
    pub instance_bind_group_layout: wgpu::BindGroupLayout,
    pub material_bind_group_layout: wgpu::BindGroupLayout,
    pub base_pipeline_layout: wgpu::PipelineLayout,
    pub material_pipeline_layout: wgpu::PipelineLayout,
    pub pipelines: HashMap<wgpu::ShaderModule, HashMap<String, wgpu::RenderPipeline>>,
}

/// One triangle list's GPU buffers (TS `WgpuTrianglesBuffers`), owned by the caller (a renderer
/// keeps one set per node) because a queue write lands before the pass executes, so two lists drawn
/// in one pass cannot share a stream. Each buffer is `None` until the first draw that needs it and
/// grows by replacement; the superseded buffer is retired, since an in-flight submit may read it.
#[derive(Clone, Debug, Default)]
pub struct WgpuTrianglesBuffers {
    pub color_buffer: Option<wgpu::Buffer>,
    pub color_capacity: u64,
    pub index_buffer: Option<wgpu::Buffer>,
    pub index_capacity: u64,
    pub position_buffer: Option<wgpu::Buffer>,
    pub position_capacity: u64,
    pub uniform_bind_group: Option<wgpu::BindGroup>,
    pub uniform_buffer: Option<wgpu::Buffer>,
    pub uv_buffer: Option<wgpu::Buffer>,
    pub uv_capacity: u64,
}

/// The WGSL hook source a CustomShaderMaterial key holds for the 2D batch pipeline (TS
/// `WgpuCustomBatchShaderSource`), registered with `register_wgpu_custom_batch_shader`. Flight writes
/// the module around it and owns position, transform and texture coordinate: `fragment` defines
/// `flightCustomFragment`, and `vertex`, when given, defines `flightCustomVertex`, which cannot move a
/// vertex. See the TS type for the full hook contract, which is the same WGSL on both sides.
#[derive(Clone, Debug, Default)]
pub struct WgpuCustomBatchShaderSource {
    pub fragment: String,
    pub vertex: Option<String>,
}

/// Reports a custom-shaded batch that drew nothing, by shader key and status (TS
/// `customBatchShaderGuard`); bound by `enable_wgpu_custom_shader_batch_guards`.
pub type WgpuCustomBatchShaderGuard = fn(&WgpuRenderState, &str, &str);

/// One composed custom batch module, its pipeline layout and its pipeline cache, per shader key and
/// stream/uniform/texture layout. Rust's device-tier slot for the TS module-scoped program cache.
#[derive(Clone)]
// flight-lint: allow(conform-extra) D12 device-tier home of the TS WeakMap-held custom batch program
pub struct WgpuCustomBatchProgram {
    pub module: wgpu::ShaderModule,
    pub pipeline_layout: wgpu::PipelineLayout,
    pub pipelines: HashMap<String, wgpu::RenderPipeline>,
    pub stream_components: Vec<usize>,
}

/// The custom batch pipeline's device resources (scene2d-wgpu), created on first use: the uniform
/// group layout, the untextured white group and every composed program.
#[derive(Clone)]
// flight-lint: allow(conform-extra) D12 device-tier home of the TS WeakMap-held custom batch resources
pub struct WgpuCustomBatchResources {
    pub programs: HashMap<String, WgpuCustomBatchProgram>,
    pub uniform_bind_group_layout: wgpu::BindGroupLayout,
    pub white_bind_group: wgpu::BindGroup,
}

/// The indexed-triangle shader, layouts and pipelines for one device (TS
/// `WgpuTrianglesResources`), created by the first `draw_wgpu_triangles`. Pipelines are keyed by
/// color format, node blend mode and cull face, all baked pipeline state. `white_bind_group` binds
/// a 1x1 white texture for a list drawn without a texture, and `compacted_indices` is the scratch
/// stream for index data naming vertices past the vertex count.
#[derive(Clone, Debug)]
pub struct WgpuTrianglesResources {
    pub compacted_indices: Vec<u32>,
    pub module: wgpu::ShaderModule,
    pub pipeline_layout: wgpu::PipelineLayout,
    pub pipelines: HashMap<String, wgpu::RenderPipeline>,
    pub uniform_bind_group_layout: wgpu::BindGroupLayout,
    pub white_bind_group: wgpu::BindGroup,
    pub white_texture: wgpu::Texture,
}

/// The two shared 2D bind-group layouts (TS `WgpuBindGroupLayouts`).
pub struct WgpuBindGroupLayouts {
    pub(crate) runtime: EntityRuntimeSlot,
    pub texture_bind_group_layout: wgpu::BindGroupLayout,
    pub uniform_bind_group_layout: wgpu::BindGroupLayout,
}

/// A bound bitmap shader: a pipeline plus a bind hook writing its per-draw uniforms (TS
/// `WgpuBitmapShader`).
#[derive(Clone)]
pub struct WgpuBitmapShader {
    pub pipeline: wgpu::RenderPipeline,
    pub bind: fn(&mut WgpuRenderState, f32),
}

/// One active contour clip's GPU resources (TS `WgpuClipContourEntry`).
#[derive(Clone, Debug)]
pub struct WgpuClipContourEntry {
    pub vertex_buffer: wgpu::Buffer,
    pub vertex_count: u32,
    pub uniform_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
    pub depth: u32,
}

/// Cached contour-clip stencil pipelines (TS `WgpuClipContourPipelines`).
#[derive(Clone, Debug)]
pub struct WgpuClipContourPipelines {
    pub write: wgpu::RenderPipeline,
    pub erase: wgpu::RenderPipeline,
    pub bind_group_layout: wgpu::BindGroupLayout,
}

/// A pixel-space scissor rectangle (TS `WgpuScissorRect`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WgpuScissorRect {
    pub height: f32,
    pub width: f32,
    pub x: f32,
    pub y: f32,
}

/// Per-shape reusable GPU buffer slots for the tessellated solid-fill path (TS
/// `WgpuShapeMeshBuffers`).
#[derive(Clone, Debug, Default)]
pub struct WgpuShapeMeshBuffers {
    pub vertex_buffers: Vec<wgpu::Buffer>,
    pub vertex_capacities: Vec<u64>,
    pub index_buffers: Vec<wgpu::Buffer>,
    pub index_capacities: Vec<u64>,
    pub uniform_buffers: Vec<wgpu::Buffer>,
    pub bind_groups: Vec<wgpu::BindGroup>,
    pub color_scale_bias_uniform_buffers: Vec<wgpu::Buffer>,
    pub color_scale_bias_bind_groups: Vec<wgpu::BindGroup>,
}

/// A cached flat-color tessellated-shape pipeline (TS `WgpuShapeMeshPipeline`).
#[derive(Clone, Debug)]
pub struct WgpuShapeMeshPipeline {
    pub pipeline: wgpu::RenderPipeline,
    pub bind_group_layout: wgpu::BindGroupLayout,
}

/// One quad-batch writer pool slot (TS `WgpuQuadBatchWriterBufferSlot`).
#[derive(Clone, Debug, Default)]
pub struct WgpuQuadBatchWriterBufferSlot {
    pub instance_buffer: Option<wgpu::Buffer>,
    pub instance_capacity: u64,
    pub material_buffer: Option<wgpu::Buffer>,
    pub material_capacity: u64,
}

/// One 3D instanced-draw pool slot (TS `WgpuMeshInstanceBufferSlot`).
#[derive(Clone, Debug, Default)]
pub struct WgpuMeshInstanceBufferSlot {
    pub buffer: Option<wgpu::Buffer>,
    pub capacity: u64,
}

/// The group(1) bind groups over one resource's view, one per sampler (TS `WgpuTextureBindings`).
pub type WgpuTextureBindings = HashMap<wgpu::Sampler, wgpu::BindGroup>;

/// An uploaded GPU texture plus the per-sampler bind groups derived from it (TS `WgpuTextureEntry`,
/// with `WgpuTextureResource`'s allocation axes). The source-version (`version`) and video
/// (`width`/`height`/`uploaded_version`) arms of the TS subtypes are carried here, unset where the
/// entry has no such source.
pub struct WgpuTextureEntry {
    pub(crate) runtime: EntityRuntimeSlot,
    pub bindings: WgpuTextureBindings,
    pub mip_level_count: u32,
    pub sampler: Option<wgpu::Sampler>,
    pub straight_alpha: Option<bool>,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub version: Option<u32>,
    pub video: Option<WgpuVideoTextureState>,
}

/// The dynamic-video arm of a texture entry (TS `WgpuVideoTextureEntry`'s own fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuVideoTextureState {
    pub height: u32,
    pub uploaded_version: i64,
    pub width: u32,
}

/// What a render pass binds and clears (TS `WgpuRenderTarget`): a screen target presenting into a
/// swap chain, or a texture target owning sampleable storage.
#[derive(Clone)]
pub enum WgpuRenderTarget {
    Screen(Ref<WgpuScreenRenderTarget>),
    Texture(Ref<WgpuTextureRenderTarget>),
}

/// The swap-chain surface as a render target (TS `WgpuScreenRenderTarget`). It has no sampleable
/// texture: a fresh presentation texture is acquired each frame. Antialiasing and capture are data
/// here, realized through the slots their opt-in modules install.
pub struct WgpuScreenRenderTarget {
    pub(crate) runtime: EntityRuntimeSlot,
    pub antialias: bool,
    pub antialias_resolve_bind_group: Option<wgpu::BindGroup>,
    pub antialias_texture: Option<wgpu::Texture>,
    pub antialias_view: Option<wgpu::TextureView>,
    pub acquire_antialias_view:
        Option<fn(&mut WgpuRenderState, &mut WgpuScreenRenderTarget) -> wgpu::TextureView>,
    pub encode_antialias_resolve:
        Option<fn(&WgpuRenderState, &WgpuScreenRenderTarget, &mut wgpu::CommandEncoder)>,
    pub capture_buffer: Option<wgpu::Buffer>,
    pub capture_bytes_per_row: u32,
    pub capture_enabled: bool,
    pub capture_height: u32,
    pub capture_texture: Option<wgpu::Texture>,
    pub capture_width: u32,
    pub acquire_capture_texture: Option<fn(&mut WgpuScreenRenderTarget) -> wgpu::Texture>,
    pub encode_capture: Option<fn(&mut WgpuScreenRenderTarget, &mut wgpu::CommandEncoder)>,
    pub color_attachments: u32,
    pub color_space: RenderTargetColorSpace,
    pub context: WgpuSurfaceContext,
    pub depth_stencil_texture: wgpu::Texture,
    pub depth_stencil_view: wgpu::TextureView,
    pub device: WgpuNativeDevice,
    pub format: wgpu::TextureFormat,
    pub height: u32,
    pub presentation_view: Option<wgpu::TextureView>,
    pub sample_count: u32,
    pub surface: WgpuPresentationSurface,
    pub width: u32,
    pub(crate) configuration: WgpuCanvasConfiguration,
    pub(crate) frame: Option<WgpuCanvasFrame>,
    pub(crate) reconfigure_pending: bool,
    pub(crate) skipped_frame_texture: Option<wgpu::Texture>,
    pub(crate) capture_map_pending: bool,
}

/// Options for a screen target (TS `WgpuScreenRenderTargetOptions`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WgpuScreenRenderTargetOptions {
    pub alpha_mode: Option<flight_surface::GpuCanvasAlphaMode>,
    pub color_space: Option<RenderTargetColorSpace>,
    pub format: Option<wgpu::TextureFormat>,
}

/// Offscreen, sampleable render storage (TS `WgpuTextureRenderTarget`).
pub struct WgpuTextureRenderTarget {
    pub(crate) runtime: EntityRuntimeSlot,
    pub bindings: WgpuTextureBindings,
    pub color_attachments: u32,
    pub color_space: RenderTargetColorSpace,
    pub depth_stencil_texture: wgpu::Texture,
    pub depth_stencil_view: wgpu::TextureView,
    pub format: wgpu::TextureFormat,
    pub height: u32,
    pub mip_level_count: u32,
    pub sample_count: u32,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
}

/// A free-list of reusable texture targets (TS `WgpuRenderTargetPool`).
pub struct WgpuRenderTargetPool {
    pub(crate) runtime: EntityRuntimeSlot,
    pub free: Vec<Ref<WgpuTextureRenderTarget>>,
}

/// The logical extent of a pass (TS `WgpuRenderPassViewport`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WgpuRenderPassViewport {
    pub height: f32,
    pub width: f32,
}

/// One clip's unwind form (TS `'rect' | 'contour'`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuClipForm {
    Contour,
    Rect,
}

/// What a custom draw must match (TS `WgpuCustomDrawTarget`): the active pass's color and
/// depth-stencil attachment formats, their sample count, their extent in physical pixels (the bounds
/// of any viewport or scissor rectangle), the stencil reference of the clip the draw sits inside,
/// and whether the attachments are a caller-owned target rather than Flight's pass. Read from the
/// live attachments, so a pipeline built from it is compatible with the pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuCustomDrawTarget {
    pub caller_owned: bool,
    pub color_format: wgpu::TextureFormat,
    pub depth_stencil_format: wgpu::TextureFormat,
    pub height: u32,
    pub sample_count: u32,
    pub stencil_reference: u32,
    pub width: u32,
}

/// Which faces a caller stencil test setter configures (TS `WgpuCustomStencilFace`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuCustomStencilFace {
    Front,
    Back,
    Both,
}

/// The color blending a custom render pipeline descriptor starts from (TS
/// `WgpuCustomBlendPreset`): replace, Flight's premultiplied-alpha blend, or straight-alpha blend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuCustomBlendPreset {
    Replace,
    PremultipliedAlpha,
    StraightAlpha,
}

/// The kind of resource one custom bind group layout entry binds (TS `WgpuCustomBindingKind`):
/// a uniform or read-only storage buffer (its offset given when the group is set when dynamic), a
/// float texture view of one dimension, or a sampler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WgpuCustomBindingKind {
    Buffer { storage: bool, dynamic: bool },
    Texture(wgpu::TextureViewDimension),
    Sampler { filtering: bool },
}

/// One binding of a custom bind group layout (TS `WgpuCustomBindGroupLayoutEntry`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuCustomBindGroupLayoutEntry {
    pub binding: u32,
    pub kind: WgpuCustomBindingKind,
    pub visibility: wgpu::ShaderStages,
}

/// The entries of one custom bind group layout, in append order (TS
/// `WgpuCustomBindGroupLayoutDescriptor`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WgpuCustomBindGroupLayoutDescriptor {
    pub entries: Vec<WgpuCustomBindGroupLayoutEntry>,
}

/// A caller bind group layout (TS `WgpuCustomBindGroupLayout`): the native layout, the entries it
/// was built from, and the device it belongs to. Clones share one identity: a bind group fits a
/// pipeline slot only when both were built from the same layout.
#[derive(Clone)]
pub struct WgpuCustomBindGroupLayout {
    pub(crate) device: Arc<dyn std::any::Any + Send + Sync>,
    pub entries: Vec<WgpuCustomBindGroupLayoutEntry>,
    pub(crate) identity: Arc<()>,
    pub native: wgpu::BindGroupLayout,
}

/// The resource one custom bind group binding supplies (TS `WgpuCustomBindingResource`): a buffer
/// range, a texture view or a sampler.
#[derive(Clone, Debug)]
pub enum WgpuCustomBindingResource {
    Buffer {
        buffer: wgpu::Buffer,
        offset: u64,
        size: u64,
    },
    TextureView(wgpu::TextureView),
    Sampler(wgpu::Sampler),
}

/// The resources of one custom bind group for one layout, in append order (TS
/// `WgpuCustomBindGroupDescriptor`).
#[derive(Clone)]
pub struct WgpuCustomBindGroupDescriptor {
    pub entries: Vec<(u32, WgpuCustomBindingResource)>,
    pub layout: WgpuCustomBindGroupLayout,
}

/// A dynamic buffer binding's bounds, checked against the offset given when its group is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WgpuCustomDynamicBinding {
    pub(crate) alignment: u64,
    pub(crate) buffer_size: u64,
    pub(crate) offset: u64,
    pub(crate) size: u64,
}

/// One non-indexed draw of a batch (TS `WgpuCustomDrawRange`); see `draw_wgpu_custom_batch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuCustomDrawRange {
    pub vertex_count: u32,
    pub instance_count: u32,
    pub first_vertex: u32,
    pub first_instance: u32,
}

/// One indexed draw of a batch (TS `WgpuCustomIndexedDrawRange`); see
/// `draw_wgpu_custom_indexed_batch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuCustomIndexedDrawRange {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
}

/// A caller bind group (TS `WgpuCustomBindGroup`): the native group, the layout it was built for and
/// the bounds of its dynamic buffer bindings, in binding order.
#[derive(Clone)]
pub struct WgpuCustomBindGroup {
    pub(crate) device: Arc<dyn std::any::Any + Send + Sync>,
    pub(crate) dynamic_bindings: Vec<WgpuCustomDynamicBinding>,
    pub(crate) layout: Arc<()>,
    pub native: wgpu::BindGroup,
}

/// One vertex buffer slot of a custom render pipeline (TS `WgpuCustomVertexBufferLayout`); a stride
/// of 0 reads every vertex or instance from the same bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct WgpuCustomVertexBufferLayout {
    pub attributes: Vec<wgpu::VertexAttribute>,
    pub step_mode: wgpu::VertexStepMode,
    pub stride: u64,
}

/// The caller-owned description of one custom render pipeline (TS
/// `WgpuCustomRenderPipelineDescriptor`): shader entry points, vertex buffer layouts, bind group
/// layouts and fixed-function state. Attachment formats, sample count and the clip's stencil test
/// come from the custom draw the pipeline is created on.
#[derive(Clone)]
pub struct WgpuCustomRenderPipelineDescriptor {
    pub bind_group_layouts: Vec<WgpuCustomBindGroupLayout>,
    pub blend: Option<wgpu::BlendState>,
    pub color_write_mask: wgpu::ColorWrites,
    pub cull_mode: Option<wgpu::Face>,
    pub depth_compare: wgpu::CompareFunction,
    pub depth_write: bool,
    pub fragment_entry: String,
    pub front_face: wgpu::FrontFace,
    pub immediate_size: u32,
    pub module: wgpu::ShaderModule,
    // The caller's own stencil test, run only on a caller-owned target; `None` leaves the stencil to
    // the clip the draw sits inside.
    pub stencil: Option<wgpu::StencilState>,
    pub topology: wgpu::PrimitiveTopology,
    pub vertex_buffers: Vec<WgpuCustomVertexBufferLayout>,
    pub vertex_entry: String,
}

/// What a draw needs from the pipeline it runs: the target shape it was built for, its bind group
/// layouts, and per vertex buffer slot the stride, step mode and the end of its last attribute.
#[derive(Clone, Debug)]
pub(crate) struct WgpuCustomPipelineShape {
    pub(crate) bind_group_layouts: Vec<Arc<()>>,
    pub(crate) caller_stencil: bool,
    pub(crate) clipped: bool,
    pub(crate) color_format: wgpu::TextureFormat,
    pub(crate) depth_stencil_format: wgpu::TextureFormat,
    pub(crate) immediate_size: u32,
    pub(crate) sample_count: u32,
    pub(crate) vertex_buffers: Vec<(u64, wgpu::VertexStepMode, u64)>,
}

/// A caller render pipeline (TS `WgpuCustomRenderPipeline`): the native pipeline and the shape a
/// draw is checked against. It can be set on any custom draw whose target and clip state match the
/// draw it was created on.
#[derive(Clone)]
pub struct WgpuCustomRenderPipeline {
    pub(crate) device: Arc<dyn std::any::Any + Send + Sync>,
    pub native: wgpu::RenderPipeline,
    pub(crate) shape: Arc<WgpuCustomPipelineShape>,
}

/// One validated command a custom draw recorder holds until it is encoded.
#[derive(Clone, Debug)]
pub(crate) enum WgpuCustomDrawCommand {
    Draw(std::ops::Range<u32>, std::ops::Range<u32>),
    DrawIndexed(std::ops::Range<u32>, i32, std::ops::Range<u32>),
    SetBindGroup(u32, wgpu::BindGroup, Vec<u32>),
    SetBlendConstant(wgpu::Color),
    SetImmediates(u32, Vec<u8>),
    SetIndexBuffer(wgpu::Buffer, wgpu::IndexFormat, u64),
    SetPipeline(wgpu::RenderPipeline),
    SetScissorRect([u32; 4]),
    SetStencilReference(u32),
    SetVertexBuffer(u32, wgpu::Buffer, u64),
    SetViewport([f32; 6]),
}

/// The validated command state of one custom draw (TS `WgpuCustomDrawRecorder`): what is bound so
/// far, so each command is checked before it can reach Flight's shared pass, and the commands not
/// yet encoded. A custom draw records through its own recorder and encodes each command at once; a
/// caller that cannot hold the draw between calls (Flight's C bridge) keeps a detached recorder and
/// encodes it when the draw ends.
pub struct WgpuCustomDrawRecorder {
    pub(crate) bind_groups: std::collections::BTreeMap<u32, Arc<()>>,
    pub(crate) commands: Vec<WgpuCustomDrawCommand>,
    pub(crate) device: wgpu::Device,
    pub(crate) device_identity: Arc<dyn std::any::Any + Send + Sync>,
    // Each bound group with dynamic bindings, by index: the native group a batch rebinds with each
    // draw's offsets, and the bounds those offsets are checked against.
    pub(crate) dynamic_groups:
        std::collections::BTreeMap<u32, (wgpu::BindGroup, Vec<WgpuCustomDynamicBinding>)>,
    pub(crate) index_buffer: Option<(wgpu::IndexFormat, u64)>,
    pub(crate) max_bind_groups: u32,
    pub(crate) max_vertex_buffers: u32,
    pub(crate) pipeline: Option<Arc<WgpuCustomPipelineShape>>,
    pub(crate) target: WgpuCustomDrawTarget,
    pub(crate) vertex_buffers: std::collections::BTreeMap<u32, u64>,
}

/// Caller-owned attachments a custom draw renders into in a pass of its own, outside Flight's (TS
/// `WgpuCustomRenderTarget`): a color view, a depth-stencil view of the same extent and sample count,
/// and, when multisampled, the single-sample view the color resolves into. The caller keeps the
/// textures; Flight neither samples, composites nor destroys them.
#[derive(Clone)]
pub struct WgpuCustomRenderTarget {
    pub color_view: wgpu::TextureView,
    pub depth_stencil_view: wgpu::TextureView,
    pub device_identity: Arc<dyn std::any::Any + Send + Sync>,
    pub resolve_view: Option<wgpu::TextureView>,
    pub target: WgpuCustomDrawTarget,
}

/// The caller-owned description of one sampler (TS `WgpuCustomSamplerDescriptor`): an address mode
/// per axis, the magnification, minification and mipmap filters, the maximum anisotropy (1 to 16;
/// above 1 needs every filter linear) and the clamps on the mip level sampled. WebGPU has no LOD
/// bias; see `explain_wgpu_sampler_lod_bias`.
#[derive(Clone, Debug, PartialEq)]
pub struct WgpuCustomSamplerDescriptor {
    pub address_mode_u: wgpu::AddressMode,
    pub address_mode_v: wgpu::AddressMode,
    pub address_mode_w: wgpu::AddressMode,
    pub lod_max_clamp: f32,
    pub lod_min_clamp: f32,
    pub mag_filter: wgpu::FilterMode,
    pub max_anisotropy: u16,
    pub min_filter: wgpu::FilterMode,
    pub mipmap_filter: wgpu::MipmapFilterMode,
}

/// The block compression family a texture format needs and the device feature that enables it
/// (TS `WgpuCustomTextureCompression`): BC (BC1 to BC7), ETC2 (ETC2 and EAC) and ASTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuCustomTextureCompression {
    None,
    Bc,
    Etc2,
    Astc,
}

/// Why `explain_wgpu_texture` accepts or refuses a texture descriptor (TS
/// `WgpuCustomTextureExplanation`). `missing_compression` names the family a `MissingCompression`
/// status needs and is `None` otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuCustomTextureExplanation {
    pub missing_compression: WgpuCustomTextureCompression,
    pub status: WgpuCustomTextureStatus,
}

/// Whether a texture descriptor can be created on a device, or the first reason it cannot (TS
/// `WgpuCustomTextureStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuCustomTextureStatus {
    Creatable,
    /// The layer count does not suit the dimension, a cube is not square, or the dimension is 1D.
    InvalidShape,
    /// A side or the layer count is zero or larger than the device's limit.
    InvalidExtent,
    /// The mip count is longer than the full chain of the largest side.
    InvalidMipLevelCount,
    /// A block-compressed format on a 3D texture.
    CompressedDimension,
    /// A block-compressed format whose width or height is not a whole number of blocks.
    UnalignedCompressedExtent,
    /// A block-compressed format whose compression family the device does not enable.
    MissingCompression,
    /// A depth or stencil format, which only `create_wgpu_attachment_texture` takes.
    AttachmentOnlyFormat,
}

/// The caller-owned description of one native texture (TS `WgpuCustomTextureDescriptor`). Plain
/// data: nothing is allocated on a device until `create_wgpu_texture`. A cube is 6 square layers and
/// a cube array a multiple of 6; `dimension` is checked against the layer count and shape when a
/// texture is created. A `mip_level_count` of 0 requests the full chain down to 1x1 (1x1x1 for a
/// volume), and a `format` of `None` uses the render state's own format.
#[derive(Clone, Debug, PartialEq)]
pub struct WgpuCustomTextureDescriptor {
    pub depth_or_array_layers: u32,
    pub dimension: wgpu::TextureViewDimension,
    pub format: Option<wgpu::TextureFormat>,
    pub height: u32,
    pub mip_level_count: u32,
    pub width: u32,
}

/// The enclosing pass state one begin/end bracket saves and restores (TS `WgpuSavedPassState`).
#[derive(Clone)]
pub struct WgpuSavedPassState {
    pub clip_forms: Vec<WgpuClipForm>,
    pub color_format: Option<wgpu::TextureFormat>,
    pub current_mask_depth: u32,
    pub current_scissor_rect: Option<WgpuScissorRect>,
    pub mask_write_mode: bool,
    pub render_target: Option<WgpuRenderTarget>,
    pub render_target_viewport: Option<WgpuRenderPassViewport>,
    pub scissor_stack: Vec<WgpuScissorRect>,
}

/// One open pass on a state's pass stack (TS `WgpuRenderPass`'s data). Rust splits the TS pass
/// handle: this record lives in the state's runtime, and the caller holds a `WgpuRenderPass` that
/// borrows the state, so a nested pass reborrows its enclosing pass and brackets close in order.
#[derive(Clone)]
pub struct WgpuRenderPassRecord {
    pub(crate) runtime: EntityRuntimeSlot,
    pub(crate) physical_scissor: [u32; 4],
    pub color_view: wgpu::TextureView,
    pub has_encoder: bool,
    pub owns_frame: bool,
    pub saved: WgpuSavedPassState,
    pub target: WgpuRenderTarget,
    pub viewport: WgpuRenderPassViewport,
}

/// The drawing bracket a draw entry point takes (TS `WgpuRenderPass`): the state it draws through
/// and the pass it is bound to.
pub struct WgpuRenderPass<'a> {
    pub state: &'a mut WgpuRenderState,
    pub index: usize,
}

/// A render texture's realization status (TS `WgpuRenderTextureStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuRenderTextureStatus {
    Ready,
    Released,
    Unrendered,
    Writing,
}

/// A render texture's diagnostic (TS `WgpuRenderTextureExplanation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuRenderTextureExplanation {
    pub height: u32,
    pub status: WgpuRenderTextureStatus,
    pub width: u32,
}

/// The runtime-owned realization of one render texture (TS `WgpuRenderTextureEntry`).
#[derive(Clone)]
pub struct WgpuRenderTextureEntry {
    pub status: WgpuRenderTextureStatus,
    pub target: Ref<WgpuTextureRenderTarget>,
    // The sampleable view of `target` the texture resolvers return (TS: the target is itself a
    // WgpuTextureEntry); rebuilt whenever the target's storage changes.
    pub(crate) sampled: Option<Ref<WgpuTextureEntry>>,
}

/// An app-level render-texture lease pool (TS `WgpuRenderTexturePool`), locked to the first device
/// that uses it.
pub struct WgpuRenderTexturePool {
    pub(crate) runtime: EntityRuntimeSlot,
    pub device: Option<WgpuDevice>,
    pub destroyed: bool,
    pub effect_targets: WgpuRenderTargetPool,
    pub free: Vec<Ref<RenderTexture>>,
    pub leased: Vec<Ref<RenderTexture>>,
}

/// Observes a render texture read while unrendered or being written (TS
/// `WgpuRenderTextureGuard`).
pub type WgpuRenderTextureGuard = Arc<
    dyn Fn(&mut WgpuRenderState, &dyn TextureVariant, &WgpuRenderTextureExplanation) + Send + Sync,
>;

/// A fullscreen-pass pipeline (TS `WgpuFullscreenPipeline`).
pub struct WgpuFullscreenPipeline {
    pub(crate) runtime: EntityRuntimeSlot,
    pub pipeline: wgpu::RenderPipeline,
    pub pipeline_layout: wgpu::PipelineLayout,
    // The zeroed group bound at @group(0) when a pass has no uniforms (WebGPU requires every group
    // the layout declares to be set), built once with the pipeline.
    pub(crate) placeholder_uniform_bind_group: wgpu::BindGroup,
    pub uniform_bind_group_layout: wgpu::BindGroupLayout,
    pub texture_bind_group_layouts: Vec<wgpu::BindGroupLayout>,
}

/// Whether the uniform byte layout is validated on this host (TS `WgpuUniformEndiannessStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuUniformEndiannessStatus {
    Unvalidated,
    Validated,
}

/// The uniform-endianness diagnostic (TS `WgpuUniformEndiannessExplanation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuUniformEndiannessExplanation {
    pub endianness: PlatformEndianness,
    pub status: WgpuUniformEndiannessStatus,
}

/// Options for creating a render state (TS `WgpuRenderStateOptions`: the render options plus the
/// WGPU registries). `None` keeps each default.
// flight-lint: allow(f64) pixel_ratio is the f64 render-state device pixel ratio option (foreman-e0d2390c)
#[derive(Clone, Default)]
pub struct WgpuRenderStateOptions {
    pub blend_realizations: Option<KindMap<crate::WgpuBlendRealization>>,
    pub canvas_host: Option<HostCanvasCapability>,
    pub color_adjustment_feature: Option<&'static WgpuColorAdjustmentMaterialFeature>,
    pub color_adjustment_feature_guard: Option<WgpuColorAdjustmentMaterialFeatureGuard>,
    pub compressed_texture_decoder: Option<WgpuCompressedTextureDecoder>,
    pub compressed_texture_upload: Option<WgpuCompressedTextureUploader>,
    pub custom_material_shaders: Option<KindMap<WgpuCustomMaterialShaderSource>>,
    pub effects: Option<KindMap<WgpuEffectRegistration>>,
    pub format: Option<wgpu::TextureFormat>,
    pub gpu_skinning: Option<&'static WgpuSkinningAdapter>,
    pub image_host: Option<HostImageCapability>,
    pub image_resolver: Option<Ref<ImageResolverState>>,
    pub image_smoothing_enabled: Option<bool>,
    pub material_renderers: Option<KindMap<WgpuMaterialRenderer>>,
    pub modifier_snippets: Option<KindMap<&'static WgpuModifierSnippet>>,
    pub passes: Option<Vec<WgpuScene3DPass>>,
    pub pixel_ratio: Option<f64>,
    pub round_pixels: Option<bool>,
    pub scene_graph_sync_policy: Option<flight_render::Scene3DGraphSyncPolicy>,
    pub shape_rasterizer: Option<ShapeRasterizer<WgpuRenderState>>,
    pub texture_resolvers: Option<KindMap<WgpuTextureResolver>>,
    pub velocity_writers: Option<KindMap<WgpuVelocityWriter>>,
}

/// The texture-sampling descriptor the quad-batch writer resolves per flush (TS `SamplerLike`).
pub type WgpuSamplerLike = Sampler;

/// Package-private GPU state of one render state (TS `WgpuRenderStateRuntime`). Fields the source
/// declares only for packages that consume this runtime (clips, shapes, particles, quad-batch and
/// mesh instancing) are kept so those backends share one record.
pub struct WgpuRenderStateRuntime {
    pub context: WgpuDeviceRuntimeRef,
    pub registries: WgpuRenderRegistries,
    pub modifier_snippet_revision: u32,
    pub apply_blend_mode_parent: WgpuApplyBlendModeParentSlot,
    pub current_blend_mode: Option<BlendMode>,
    pub flush_pending_draws: Option<fn(&mut WgpuRenderState)>,
    pub teardowns: Vec<WgpuRenderStateTeardown>,
    pub borrowed_surface_extent: Option<WgpuRenderPassViewport>,
    pub uniform_buffer: wgpu::Buffer,
    pub uniform_data: Vec<f32>,
    pub uniform_offset: u32,
    pub uniform_stride: u32,
    pub uniform_bind_group: wgpu::BindGroup,
    pub matrix_array: [f32; 9],
    pub mipmap_degraded_guard: Option<WgpuMipmapDegradedGuard>,
    pub mipmap_generator: Option<WgpuMipmapGenerator>,
    pub wgpu_render_texture_guard: Option<WgpuRenderTextureGuard>,
    // The scene2d-wgpu color-adjustment feature guard's own log destination.
    pub color_adjustment_feature_guard_log: Option<flight_log::LogStateRef>,
    // The scene2d-wgpu custom-shaded batch guard's own log destination.
    pub custom_batch_shader_guard_log: Option<flight_log::LogStateRef>,
    pub default_bitmap_shader: Option<WgpuBitmapShader>,
    pub webgpu_shader_binding_resolver:
        Option<fn(&WgpuRenderState, u64) -> Option<WgpuBitmapShader>>,
    pub shader_bindings: HashMap<u64, WgpuBitmapShader>,
    pub particle_instance_buffer: Option<wgpu::Buffer>,
    pub particle_instance_data: Option<Vec<f32>>,
    pub particle_instance_capacity: u32,
    pub quad_batch_writer_blend_mode: Option<BlendMode>,
    pub quad_batch_writer_material: Option<Ref<dyn Material2D>>,
    pub quad_batch_writer_material_renderer: Option<WgpuQuadMaterialRenderer>,
    pub quad_batch_writer_material_floats: u32,
    pub quad_batch_writer_count: u32,
    pub quad_batch_writer_instance_data: Vec<f32>,
    pub quad_batch_writer_material_data: Vec<f32>,
    pub quad_batch_writer_texture: Option<Ref<WgpuTextureEntry>>,
    pub quad_batch_writer_sampler: Option<WgpuSamplerLike>,
    pub quad_batch_writer_smoothing: Option<bool>,
    pub quad_batch_writer_color_scale_bias_mode: Option<u32>,
    pub quad_batch_writer_uniform_color_scale_bias: Option<WgpuColorScaleBiasInput>,
    pub quad_batch_writer_color_scale_bias_data: Option<Vec<f32>>,
    pub quad_batch_writer_color_matrix_data: Option<Vec<f32>>,
    pub quad_batch_writer_color_tint_data: Option<Vec<u32>>,
    pub quad_batch_writer_buffer_pool: Vec<WgpuQuadBatchWriterBufferSlot>,
    pub quad_batch_writer_buffer_cursor: u32,
    pub mesh_instance_buffer_pool: Vec<WgpuMeshInstanceBufferSlot>,
    pub mesh_instance_buffer_cursor: u32,
    pub command_encoder: Option<wgpu::CommandEncoder>,
    // Counts the command encoders opened (TS: the encoder object's identity). Backends that key
    // per-frame state by the frame's encoder compare this serial while `command_encoder` is open.
    pub command_encoder_serial: u64,
    pub render_pass: Option<wgpu::RenderPass<'static>>,
    pub frame_screen_target: Option<Ref<WgpuScreenRenderTarget>>,
    pub surface_antialias_resolve_bind_group_layout: Option<wgpu::BindGroupLayout>,
    pub surface_antialias_resolve_pipeline: Option<wgpu::RenderPipeline>,
    pub clip_forms: Vec<WgpuClipForm>,
    pub current_mask_depth: u32,
    pub mask_write_mode: bool,
    pub clip_contour_pipelines: Option<HashMap<wgpu::TextureFormat, WgpuClipContourPipelines>>,
    pub clip_contour_stack: Vec<WgpuClipContourEntry>,
    pub retired_buffers: Option<Vec<wgpu::Buffer>>,
    pub retired_textures: Option<Vec<wgpu::Texture>>,
    pub shape_mesh_pipelines: Option<HashMap<String, WgpuShapeMeshPipeline>>,
    pub scissor_stack: Vec<WgpuScissorRect>,
    pub current_scissor_rect: Option<WgpuScissorRect>,
    /// Re-issues `current_scissor_rect` on a resumed pass's fresh encoder (TS `scissorResume`).
    /// Installed by the first scissor the state sets, so a scene that never clips does not carry
    /// the restore.
    pub scissor_resume: Option<fn(&mut WgpuRenderState)>,
    pub render_target_viewport: Option<WgpuRenderPassViewport>,
    pub current_color_format: Option<wgpu::TextureFormat>,
    pub current_render_target: Option<WgpuRenderTarget>,
    pub pass_stack: Vec<WgpuRenderPassRecord>,
    pub destroyed: bool,
    /// Per-state runtime owned by effects-wgpu (TS module WeakMaps keyed by the render state:
    /// effect-pass infrastructure, pipeline caches, gradient ramps, blend backdrops and effect
    /// guards). Opaque here; only effects-wgpu reads it (D15 slot).
    pub effect_runtime: AnySlot,
    // The per-state record of the scene2d-wgpu package (its TS module WeakMaps keyed by state: cache
    // targets, velocity pipeline and pass, canvas surface ownership, the text-input overlay), held
    // opaquely and owned by that package (D5: state-owned, never module-global).
    pub scene2d_runtime: Option<Box<dyn std::any::Any + Send + Sync>>,
    // The per-state record of the scene3d-wgpu package (TS `getWgpuScene3DRuntime`'s module WeakMap
    // keyed by state), held opaquely and owned by that package (D5).
    pub scene3d_runtime: Option<Box<dyn std::any::Any + Send + Sync>>,
}

/// Reports a mipmapped upload degraded to one level (TS `mipmapDegradedGuard`).
pub type WgpuMipmapDegradedGuard = Arc<dyn Fn(&WgpuRenderState) + Send + Sync>;

/// A registered mip-chain generator (TS `mipmapGenerator`).
pub type WgpuMipmapGenerator =
    fn(&mut WgpuRenderState, &wgpu::Texture, u32, u32, wgpu::TextureFormat);

impl WgpuBindGroupLayouts {
    pub(crate) fn with_layouts(
        texture_bind_group_layout: wgpu::BindGroupLayout,
        uniform_bind_group_layout: wgpu::BindGroupLayout,
    ) -> Self {
        return WgpuBindGroupLayouts {
            runtime: EntityRuntimeSlot::default(),
            texture_bind_group_layout,
            uniform_bind_group_layout,
        };
    }
}

impl WgpuOffscreenRenderStateDeviceLost {
    pub(crate) fn with_info(info: WgpuDeviceLostInfo) -> Self {
        return WgpuOffscreenRenderStateDeviceLost {
            runtime: EntityRuntimeSlot::default(),
            info,
        };
    }
}

impl WgpuOffscreenRenderStateOk {
    pub(crate) fn with_state(state: WgpuRenderState) -> Self {
        return WgpuOffscreenRenderStateOk {
            runtime: EntityRuntimeSlot::default(),
            state,
        };
    }
}

impl WgpuDeviceState {
    pub(crate) fn with_context(device: WgpuDevice, context: WgpuDeviceRuntimeRef) -> Self {
        return WgpuDeviceState {
            runtime: EntityRuntimeSlot::default(),
            device,
            context: Some(context),
        };
    }
}

flight_entity::impl_entity!(WgpuDeviceState);
flight_entity::impl_entity!(WgpuOffscreenRenderStateDeviceLost);
flight_entity::impl_entity!(WgpuOffscreenRenderStateOk);
flight_entity::impl_entity!(WgpuBindGroupLayouts);
flight_entity::impl_entity!(WgpuTextureEntry);
flight_entity::impl_entity!(WgpuTextureRenderTarget);
flight_entity::impl_entity!(WgpuScreenRenderTarget);
flight_entity::impl_entity!(WgpuRenderTargetPool);
flight_entity::impl_entity!(WgpuRenderPassRecord);
flight_entity::impl_entity!(WgpuRenderTexturePool);
flight_entity::impl_entity!(WgpuFullscreenPipeline);

impl Entity for WgpuRenderState {
    fn entity_runtime(&self) -> &EntityRuntimeSlot {
        return self.render.entity_runtime();
    }

    fn entity_runtime_mut(&mut self) -> &mut EntityRuntimeSlot {
        return self.render.entity_runtime_mut();
    }
}

impl RenderState for WgpuRenderState {
    fn render_backend(&self) -> RenderStateBackend {
        return RenderStateBackend::Wgpu;
    }

    fn render_registries(&self) -> &RenderRegistries<Self> {
        return &self.render_registries;
    }

    fn render_registries_mut(&mut self) -> &mut RenderRegistries<Self> {
        return &mut self.render_registries;
    }

    fn render_runtime(&self) -> &RenderStateRuntime<Self> {
        return &self.render_runtime;
    }

    fn render_runtime_mut(&mut self) -> &mut RenderStateRuntime<Self> {
        return &mut self.render_runtime;
    }

    fn render_state(&self) -> &RenderStateFields {
        return &self.render;
    }

    fn render_state_mut(&mut self) -> &mut RenderStateFields {
        return &mut self.render;
    }
}

// flight-lint: allow(sugar-delegates) trait boilerplate: the stored loss future has no Debug form
impl std::fmt::Debug for WgpuNativeDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f
            .debug_struct("WgpuNativeDevice")
            .field("device", &self.device)
            .field("queue", &self.queue)
            .finish_non_exhaustive();
    }
}

impl flight_render::RenderViewTarget for WgpuScreenRenderTarget {
    fn get_render_view_target_size(&self) -> flight_render::RenderTargetSize {
        return flight_render::RenderTargetSize {
            width: f64::from(self.width),
            height: f64::from(self.height),
        };
    }
}

impl flight_render::RenderViewTarget for WgpuTextureRenderTarget {
    fn get_render_view_target_size(&self) -> flight_render::RenderTargetSize {
        return flight_render::RenderTargetSize {
            width: f64::from(self.width),
            height: f64::from(self.height),
        };
    }
}
