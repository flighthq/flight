//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) D17: scene2d-wgpu contracts carry native wgpu values, host handles and the Rust callback/trait-object forms of the TS closure and CanvasRenderingContext2D types
// flight-lint: allow-file(file-structure, sugar-delegates) D16 renderer-data trait implementations are required plumbing beside the declarations
//! The scene2d-wgpu contract types (TS `types/src/Wgpu*.ts` owned by scene2d-wgpu), the
//! renderer-private scratch records, and the per-state package record that replaces the source's
//! module WeakMaps (D5). The color-adjustment feature contract and `WgpuShapeMesh` live in
//! render-wgpu, which types the registry slot (D8 lowest namer).

use std::sync::Arc;

use flight_entity::Ref;
use flight_host::CanvasRenderingContext2D;
use flight_image::ImageResource;
use flight_node::RendererDataFields;
use flight_registry::KindMap;
use flight_render::{CanvasHostSurfaces, NodeRenderer};
use flight_render_wgpu::{
    WgpuRenderRegistries, WgpuRenderState, WgpuShapeMesh, WgpuShapeMeshBuffers,
    WgpuTextureRenderTarget, WgpuTrianglesBuffers,
};
use flight_surface::{CanvasSurface, CanvasTextRaster};
use flight_text::RichText;
use flight_textlayout::TextLayoutResult;

/// A complete render configuration (TS `WgpuRenderRegistries` as the presets carry it): the
/// backend registries plus the node renderer table, which Rust keeps in the state's backend-neutral
/// `RenderRegistries`. Apply with `create_wgpu_render_state` options built from `registries` and
/// `register_node_renderers(state, &node_renderers)`.
pub struct WgpuScene2DRenderPreset {
    pub node_renderers: KindMap<&'static NodeRenderer<WgpuRenderState>>,
    pub registries: WgpuRenderRegistries,
}

/// Per-frame GPU draw statistics for a render state (TS `WgpuRenderStats`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WgpuRenderStats {
    /// Number of GPU draw calls issued this frame.
    pub draw_call_count: u32,
    /// Total sprite/quad/particle instances drawn this frame.
    pub instance_count: u32,
    /// Number of quad-batch writer flushes triggered this frame.
    pub batch_flush_count: u32,
    /// Number of canvas-to-GPU texture uploads issued this frame.
    pub texture_upload_count: u32,
}

/// Draws editable-input chrome onto a rich text field's offscreen canvas (TS
/// `WgpuRichTextOverlay`): the context, the field, its layout, the field size and the displayed text.
pub type WgpuRichTextOverlay =
    fn(&CanvasRenderingContext2D, &Ref<RichText>, &TextLayoutResult, f32, f32, &str);

/// The fallback that rasterizes the fills a WGPU render state cannot tessellate (TS
/// `ShapeRasterizer` as `registerWgpuShapeRasterizer` holds it): render's
/// `ShapeRasterizer<WgpuRenderState>`, named here so a C caller holds it as a handle of its own
/// backend.
pub type WgpuShapeRasterizer = Arc<
    dyn Fn(&CanvasRenderingContext2D, &[flight_shape::ShapeCommandToken], &mut WgpuRenderState)
        + Send
        + Sync,
>;

/// The per-node cache every shape strategy reads and writes (TS `WgpuShapeRendererData`): the
/// tessellated half (`meshes`, `mesh_buffers`) and the rasterized half (`surface`, `image`, `last_*`).
#[derive(Default)]
// flight-lint: allow(f64) logical and allocated surface sizes, scales and the pixel ratio are f64 CPU cache values (Task Q)
pub struct WgpuShapeRendererData {
    pub(crate) renderer_data: RendererDataFields,
    /// The raster surface's allocated size in device pixels. It only grows: a smaller raster draws into
    /// its top-left corner and samples that part, so a shape whose scale animates does not reallocate.
    pub alloc_h: f64,
    pub alloc_w: f64,
    pub image: Option<Ref<ImageResource>>,
    pub last_content_id: i64,
    pub last_h: f64,
    pub last_pixel_ratio_x: f64,
    pub last_pixel_ratio_y: f64,
    pub last_w: f64,
    pub mesh_buffers: WgpuShapeMeshBuffers,
    pub mesh_version: i64,
    pub meshes: Option<Vec<WgpuShapeMesh>>,
    pub surface: Option<Ref<CanvasSurface>>,
}

/// The scratch a TextLabel node keeps on the WebGPU backend (TS `WgpuTextLabelData`): its raster
/// surface and image, the allocated pixel size, and the logical size last drawn.
#[derive(Default)]
// flight-lint: allow(f64) logical and allocated surface sizes, scales and the pixel ratio are f64 CPU cache values (Task Q)
pub struct WgpuTextLabelData {
    pub(crate) renderer_data: RendererDataFields,
    pub alloc_h: f64,
    pub alloc_w: f64,
    pub image: Option<Ref<ImageResource>>,
    pub last_content_id: i64,
    pub last_pixel_ratio: f64,
    // The text raster the surface was last drawn with; a change re-rasterizes the label.
    pub last_raster: Option<CanvasTextRaster>,
    pub log_h: f64,
    pub log_w: f64,
    pub surface: Option<Ref<CanvasSurface>>,
}

/// The scratch a RichText node keeps on the WebGPU backend (TS `WgpuRichTextData`).
#[derive(Default)]
// flight-lint: allow(f64) logical and allocated surface sizes, scales and the pixel ratio are f64 CPU cache values (Task Q)
pub struct WgpuRichTextData {
    pub(crate) renderer_data: RendererDataFields,
    pub alloc_h: f64,
    pub alloc_w: f64,
    pub image: Option<Ref<ImageResource>>,
    pub surface: Option<Ref<CanvasSurface>>,
}

/// The scratch a Scale9Shape node keeps on the WebGPU backend (TS `WgpuScale9ShapeData`).
#[derive(Default)]
// flight-lint: allow(f64) logical and allocated surface sizes, scales and the pixel ratio are f64 CPU cache values (Task Q)
pub struct WgpuScale9ShapeData {
    pub(crate) renderer_data: RendererDataFields,
    pub image: Option<Ref<ImageResource>>,
    pub last_h: f64,
    pub last_scale_x: f64,
    pub last_scale_y: f64,
    pub last_content_id: i64,
    pub last_pixel_ratio: f64,
    pub last_w: f64,
    pub surface: Option<Ref<CanvasSurface>>,
}

/// One render cache's offscreen target, keyed by the cache's entity id (TS
/// `Map<RenderCache, WgpuTextureRenderTarget>`).
pub(crate) struct WgpuRenderCacheTargetEntry {
    pub(crate) cache: u64,
    pub(crate) target: Ref<WgpuTextureRenderTarget>,
}

/// The lazily compiled velocity pipeline of one state (TS `WgpuVelocityPipeline`).
pub(crate) struct WgpuVelocityPipeline {
    pub(crate) pipeline: wgpu::RenderPipeline,
    pub(crate) uniform_buffer: wgpu::Buffer,
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) cursor: u32,
    pub(crate) scratch: [f32; 8],
}

/// The per-state record of this package (the source's module WeakMaps keyed by state), held in
/// render-wgpu's opaque `scene2d_runtime` slot (D5).
#[derive(Default)]
pub(crate) struct Scene2DWgpuRuntime {
    pub(crate) canvas_host_surfaces: CanvasHostSurfaces,
    pub(crate) render_cache_targets: Option<Vec<WgpuRenderCacheTargetEntry>>,
    pub(crate) stats: Option<WgpuRenderStats>,
    pub(crate) text_input_overlay: Option<WgpuRichTextOverlay>,
    pub(crate) velocity_pass: Option<wgpu::RenderPass<'static>>,
    pub(crate) velocity_pipeline: Option<WgpuVelocityPipeline>,
}

/// A TriangleBatch's per-node GPU buffers as renderer data. TS keeps the `WgpuTrianglesBuffers` set
/// itself in the proxy's renderer data; Rust renderer data is a trait object, so the set rides in
/// this record.
// flight-lint: allow(conform-extra) Rust renderer data must implement the RendererData trait; TS stores the buffer set directly
#[derive(Default)]
pub struct WgpuTriangleBatchRendererData {
    pub(crate) renderer_data: RendererDataFields,
    pub buffers: WgpuTrianglesBuffers,
}

/// A custom-shaded batch's per-node GPU buffers by role (TS `WgpuCustomShaderBatchBuffers`): each
/// buffer with its byte capacity, plus the uniform bind group naming the two uniform buffers.
/// Allocated by the first draw and grown as needed.
#[derive(Clone, Debug, Default)]
pub struct WgpuCustomShaderBatchBuffers {
    pub buffers: std::collections::HashMap<String, (wgpu::Buffer, u64)>,
    pub custom_uniform_bytes: u64,
    pub uniform_bind_group: Option<wgpu::BindGroup>,
}

/// Why a CustomShaderMaterial batch would or would not draw (TS `WgpuCustomShaderBatchExplanation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct WgpuCustomShaderBatchExplanation {
    pub status: WgpuCustomShaderBatchStatus,
}

/// `Ready` draws; every other status draws nothing (TS `WgpuCustomShaderBatchStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuCustomShaderBatchStatus {
    EmptyKey,
    InvalidAttribute,
    InvalidTexture,
    InvalidUniform,
    MissingSource,
    Ready,
    TooManyAttributes,
    TooManyTextures,
}

/// The custom-shader QuadBatch renderer's per-node buffers.
// flight-lint: allow(conform-extra) Rust renderer-data carrier for the TS per-node buffer object
#[derive(Default)]
pub struct WgpuCustomShaderQuadBatchRendererData {
    pub(crate) renderer_data: RendererDataFields,
    pub buffers: WgpuCustomShaderBatchBuffers,
}

/// The custom-shader TriangleBatch renderer's per-node buffers: the stock set for a batch without a
/// CustomShaderMaterial and the custom set for one with it.
// flight-lint: allow(conform-extra) Rust renderer-data carrier for the TS per-node buffer pair
#[derive(Default)]
pub struct WgpuCustomShaderTriangleBatchRendererData {
    pub(crate) renderer_data: RendererDataFields,
    pub custom: WgpuCustomShaderBatchBuffers,
    pub stock: WgpuTrianglesBuffers,
}

flight_node::impl_renderer_data!(WgpuCustomShaderQuadBatchRendererData);
flight_node::impl_renderer_data!(WgpuCustomShaderTriangleBatchRendererData);
flight_node::impl_renderer_data!(WgpuShapeRendererData);
flight_node::impl_renderer_data!(WgpuTriangleBatchRendererData);
flight_node::impl_renderer_data!(WgpuTextLabelData);
flight_node::impl_renderer_data!(WgpuRichTextData);
flight_node::impl_renderer_data!(WgpuScale9ShapeData);
