//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderers are backend-typed dispatch over the host Canvas 2D API trait object and the generic render state they draw for
// flight-lint: allow-file(f64) D1: shape command coordinates, widths and pen positions are the TS Number lane the command stream carries

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use flight_effects::Effect;
use flight_entity::{Entity, EntityRuntimeSlot, Kind, Ref};
use flight_geometry::Matrix;
use flight_host::{
    Canvas2DContext, CanvasGradient, CanvasPattern, CanvasRenderingContext2D, HostImageSource,
};
use flight_materials::Material2D;
use flight_registry::KindMap;
use flight_render::{
    RenderProxy2D, RenderRegistries, RenderRegistryTable, RenderState, RenderStateFields,
    RenderStateOptions, RenderStateRuntime, RenderTexture, Scene3DGraphSyncPolicy,
};
use flight_shape::{LineScaleMode, ShapeCommandToken};
use flight_surface::{CanvasSurface, HostCanvasCapability};
use flight_texture::{Texture, TextureSource, TextureSourceKind, TextureVariant};

/// Resolves a texture of one source kind to an image a Canvas 2D context draws (TS
/// `CanvasTextureResolver`), or `None` when it has none.
pub type CanvasTextureResolver = Arc<
    dyn Fn(&CanvasTextureResolvers, &dyn TextureVariant) -> Option<Arc<HostImageSource>>
        + Send
        + Sync,
>;

/// Where a resolver set reports a texture source kind it has no resolver for.
pub type CanvasTextureResolverMiss = Arc<dyn Fn(RenderRegistryTable, Kind) + Send + Sync>;

/// Replays one shape command into a Canvas 2D context (TS `CanvasShapeHandler`): `commands` is the
/// whole stream, `index` the first argument of the command being drawn, and the resolver set lends
/// what its fill needs.
pub type CanvasShapeHandler = fn(
    &dyn Canvas2DContext,
    &mut CanvasShapeDrawState,
    &[ShapeCommandToken],
    usize,
    &CanvasTextureResolvers,
);

/// What a canvas effect runner is handed (TS `CanvasEffectContext`): the state it runs for, the
/// target it reads, the distinct target it writes, and the pool it borrows scratch targets from.
/// The renderer owns this seam; `flight-effects-canvas` supplies the built-in runners.
pub struct CanvasEffectContext<'a> {
    pub state: &'a CanvasRenderState,
    pub source: &'a Ref<CanvasRenderTarget>,
    pub dest: &'a Ref<CanvasRenderTarget>,
    pub pool: &'a mut CanvasRenderTargetPool,
}

/// The canvas realization registered against an effect `kind` (TS `CanvasEffectRunner`).
pub type CanvasEffectRunner = fn(&mut CanvasEffectContext<'_>, &dyn Effect);

/// A shape command a canvas replays, registered on a render state by its key (TS
/// `CanvasShapeCommand`). Its bounds contribution is registered separately, on the caller's shape
/// bounds state.
#[derive(Clone)]
pub struct CanvasShapeCommand {
    pub draw: CanvasShapeHandler,
    pub key: String,
}

/// A declarative Canvas draw-state delta a material contributes around a draw (TS
/// `CanvasMaterialState`). Alpha stays on the node appearance path rather than material policy.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasMaterialState {
    pub composite: Option<String>,
    pub filter: Option<String>,
}

/// Maps a material to the draw-state delta it contributes on a canvas (TS
/// `CanvasQuadMaterialRenderer`).
#[derive(Clone, Copy)]
pub struct CanvasQuadMaterialRenderer {
    pub get_state: fn(&dyn Material2D) -> CanvasMaterialState,
}

/// The pen, styles and pending path one command-stream replay carries between commands (TS
/// `CanvasShapeDrawState`). The path itself lives in the context; this holds what the stream has
/// said about it.
pub struct CanvasShapeDrawState {
    pub allow_smoothing: bool,
    // The texture fill's view extent and drawable, which let an axis-aligned rectangle fill
    // copy the texture directly; `bitmap_src` is `None` for any other fill.
    pub bitmap_h: f64,
    pub bitmap_src: Option<Arc<HostImageSource>>,
    pub bitmap_w: f64,
    pub current_x: f64,
    pub current_y: f64,
    // The fill's own matrix and its inverse, applied around the fill so a fill style paints in the
    // fill's space; both are `None` for a fill without one or with a singular one.
    pub fill_matrix: Option<Matrix>,
    pub fill_matrix_inverse: Option<Matrix>,
    pub fill_style: CanvasShapeStyle,
    pub has_current_point: bool,
    pub has_fill: bool,
    pub has_pending_path: bool,
    pub has_stroke: bool,
    pub line_scale_mode: LineScaleMode,
    pub stroke_style: CanvasShapeStyle,
    pub stroke_width: f64,
    pub subpath_start_x: f64,
    pub subpath_start_y: f64,
    // The canvas `fill()` rule: `nonzero` or `evenodd`.
    pub winding_rule: String,
}

/// What a shape fills or strokes with: a CSS color, a gradient or a pattern (TS
/// `string | CanvasGradient | CanvasPattern`).
#[derive(Clone)]
pub enum CanvasShapeStyle {
    Color(String),
    Gradient(CanvasGradient),
    Pattern(CanvasPattern),
}

/// The canvas resources textures and shape fills resolve through, independent of any render state
/// (TS `CanvasTextureResolvers`): the canvas host that lends offscreen surfaces, the resolvers
/// registered per texture source kind, the miss seam, and the caches and surfaces it owns, which
/// `destroy_canvas_texture_resolvers` frees. It is shared, so its tables sit behind locks.
pub struct CanvasTextureResolvers {
    pub canvas_host: HostCanvasCapability,
    pub(crate) bitmap_images: Mutex<HashMap<usize, CanvasBitmapImageEntry>>,
    pub(crate) owned_surfaces: Mutex<Vec<Ref<CanvasSurface>>>,
    pub(crate) registry: Mutex<HashMap<TextureSourceKind, CanvasTextureResolver>>,
    pub(crate) registry_miss: Mutex<Option<CanvasTextureResolverMiss>>,
    pub(crate) texture_windows: Mutex<HashMap<usize, CanvasTextureWindowEntry>>,
}

// A bitmap's image, keyed by the bitmap's identity and kept until the bitmap's version moves.
pub(crate) struct CanvasBitmapImageEntry {
    pub(crate) bitmap: Weak<std::sync::RwLock<dyn TextureSource>>,
    pub(crate) image: Arc<HostImageSource>,
    pub(crate) version: u32,
}

// A texture window drawn into its own surface, kept while every input it was drawn from holds.
pub(crate) struct CanvasTextureWindowEntry {
    pub(crate) image: Arc<HostImageSource>,
    pub(crate) key: CanvasTextureWindowKey,
    pub(crate) texture: Weak<std::sync::RwLock<Texture>>,
}

// Everything a texture window's pixels depend on.
#[derive(Clone, PartialEq)]
pub(crate) struct CanvasTextureWindowKey {
    pub(crate) flip_x: bool,
    pub(crate) flip_y: bool,
    pub(crate) image_version: i64,
    pub(crate) source: usize,
    pub(crate) texture_version: u32,
    pub(crate) uv: [f64; 5],
}

/// How a canvas render state composites a blend mode (TS `CanvasRenderState.applyBlendMode`): a
/// fixed-function `BlendMode` or an `AdvancedBlendMode` name, or `None` for normal compositing.
pub type CanvasBlendModeApplication = fn(&mut CanvasRenderState, Option<&str>);

/// The CSS filter a canvas render state draws a proxy with (TS
/// `CanvasRenderState.canvasCssFilterResolver`), or `None` to draw it unfiltered.
pub type CanvasCssFilterResolver =
    fn(&CanvasRenderState, &RenderProxy2D<CanvasRenderState>) -> Option<String>;

/// A callback a canvas render state runs once when it is destroyed (TS
/// `registerCanvasRenderStateTeardown`).
pub type CanvasRenderStateTeardown = Box<dyn FnOnce(&mut CanvasRenderState) + Send + Sync>;

/// The drawing bracket for one canvas target (TS `CanvasRenderPass`), returned by
/// `begin_canvas_render_pass` and consumed by `end_canvas_render_pass`. It carries the context the
/// pass draws through, the target it binds and the target's extent.
#[derive(Clone)]
pub struct CanvasRenderPass {
    pub(crate) runtime: EntityRuntimeSlot,
    pub context: CanvasRenderingContext2D,
    pub(crate) id: u64,
    pub target: Ref<CanvasRenderTarget>,
    pub viewport: CanvasRenderPassViewport,
}

/// Read-only view of an open pass. Only the owning handle can end it.
pub struct CanvasActiveRenderPass<'a> {
    pub context: &'a CanvasRenderingContext2D,
    pub target: &'a Ref<CanvasRenderTarget>,
    pub viewport: CanvasRenderPassViewport,
}

/// A pass's drawable extent in device pixels (TS `CanvasRenderPassViewport`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CanvasRenderPassViewport {
    pub height: u32,
    pub width: u32,
}

/// The canvas renderer's state (TS `CanvasRenderState`): how to draw, not where. The context is
/// installed by `begin_canvas_render_pass` from the target it binds and restored by its end; it is
/// `None` outside any pass, where drawing is API misuse.
pub struct CanvasRenderState {
    pub render: RenderStateFields,
    pub runtime: RenderStateRuntime<CanvasRenderState>,
    pub registries: RenderRegistries<CanvasRenderState>,
    pub apply_blend_mode: Option<CanvasBlendModeApplication>,
    pub canvas_runtime: CanvasRenderStateRuntime,
    pub context: Option<CanvasRenderingContext2D>,
    pub css_filter_resolver: Option<CanvasCssFilterResolver>,
}

/// Options `create_canvas_render_state` reads (TS `CanvasRenderStateOptions`). A state needs a
/// texture resolver set: `canvas_texture_resolvers` to share one, or `canvas_host` to create its
/// own over that host.
#[derive(Default)]
pub struct CanvasRenderStateOptions {
    pub render_registries: RenderStateOptions<CanvasRenderState>,
    pub blend_mode_application: Option<CanvasBlendModeApplication>,
    pub canvas_host: Option<HostCanvasCapability>,
    pub canvas_texture_resolvers: Option<Arc<CanvasTextureResolvers>>,
    pub effects: Option<KindMap<CanvasEffectRunner>>,
    pub image_smoothing_enabled: Option<bool>,
    pub image_smoothing_quality: Option<String>,
    pub material_renderers: Option<KindMap<CanvasQuadMaterialRenderer>>,
    pub pixel_ratio: Option<f64>,
    pub round_pixels: Option<bool>,
    pub scene_graph_sync_policy: Option<Scene3DGraphSyncPolicy>,
}

/// The canvas state's own machinery (TS `CanvasRenderStateRuntime`): the open passes, the bound
/// target, the compositing values last written to the context, the resolver set, the canvas host
/// offscreen surfaces come from, the smoothing policy and the teardowns.
pub struct CanvasRenderStateRuntime {
    // Backdrop targets a blend or composite effect names by key, so it can read a layer it did not
    // produce. The table holds the targets only and never frees them; `None` until one registers.
    pub canvas_blend_effect_backdrops: Option<HashMap<String, Ref<CanvasRenderTarget>>>,
    pub canvas_host: Option<HostCanvasCapability>,
    pub canvas_texture_resolvers: Arc<CanvasTextureResolvers>,
    // The alpha last written to the context; NaN forces the next write.
    pub current_alpha: f32,
    // The blend mode last composited; `None` is normal compositing.
    pub current_blend_mode: Option<String>,
    pub current_render_target: Option<Ref<CanvasRenderTarget>>,
    pub destroyed: bool,
    // The effect runners an effect pass dispatches through, by effect kind.
    pub effects: KindMap<CanvasEffectRunner>,
    pub image_smoothing_enabled: bool,
    pub image_smoothing_quality: String,
    // The material renderers a quad batch or tilemap draw consults, by material kind.
    pub material_renderers: Option<KindMap<CanvasQuadMaterialRenderer>>,
    pub(crate) next_pass_id: u64,
    // Open passes, innermost last, each with what its end restores.
    pub(crate) pass_stack: Vec<CanvasSavedPassState>,
    // Texture source kinds the resolver set found no resolver for, waiting to be reported through
    // the state's registry-miss signal: the set reports without the state in hand.
    pub(crate) pending_texture_misses: Arc<Mutex<Vec<(RenderRegistryTable, Kind)>>>,
    // The render-cache targets this state composites, by cache entity id; `None` until the first
    // target is allocated, when the state registers the teardown that destroys them.
    // CSS filter strings bound to nodes for this state, by node entity id.
    pub(crate) css_filters: HashMap<u64, String>,
    pub(crate) render_cache_targets: Option<HashMap<u64, Ref<CanvasRenderTarget>>>,
    pub render_textures: CanvasRenderTextures,
    pub teardowns: Vec<CanvasRenderStateTeardown>,
}

/// A Canvas 2D render target (TS `CanvasRenderTarget`): a host surface and the context it carries,
/// in device pixels. A screen target's surface belongs to its caller; a texture target's surface
/// was lent by `canvas_host` and is returned to it on destruction.
pub struct CanvasRenderTarget {
    pub(crate) runtime: EntityRuntimeSlot,
    pub canvas_host: Option<HostCanvasCapability>,
    pub color_attachments: u32,
    pub context: CanvasRenderingContext2D,
    pub height: u32,
    pub surface: Ref<CanvasSurface>,
    pub surface_ownership: CanvasRenderTargetSurfaceOwnership,
    pub width: u32,
}

/// Who owns a canvas target's surface (TS `CanvasRenderTargetSurfaceOwnership`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasRenderTargetSurfaceOwnership {
    Caller,
    Flight,
}

// What ending a pass restores: the enclosing pass's context, target and compositing shadow.
pub(crate) struct CanvasSavedPassState {
    pub(crate) context: Option<CanvasRenderingContext2D>,
    pub(crate) current_alpha: f32,
    pub(crate) current_blend_mode: Option<String>,
    pub(crate) id: u64,
    pub(crate) viewport: CanvasRenderPassViewport,
    pub(crate) target: Option<Ref<CanvasRenderTarget>>,
}

/// A render texture's canvas target and its status (TS `CanvasRenderTextureEntry`).
#[derive(Clone)]
pub struct CanvasRenderTextureEntry {
    pub status: CanvasRenderTextureStatus,
    pub target: Ref<CanvasRenderTarget>,
}

/// What a render texture's canvas target holds (TS `CanvasRenderTextureExplanation`): its extent,
/// or the texture's own when it has no target yet, and its status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanvasRenderTextureExplanation {
    pub height: u32,
    pub status: CanvasRenderTextureStatus,
    pub width: u32,
}

/// The render textures a canvas state draws into, keyed by the identity of each texture's render
/// target source. Shared so the render-texture resolver reads it without the state.
pub type CanvasRenderTextures = Arc<Mutex<HashMap<u64, CanvasRenderTextureEntry>>>;

/// Offscreen targets effect runners borrow as scratch (TS `CanvasRenderTargetPool`), over the
/// canvas host that lends their surfaces.
pub struct CanvasRenderTargetPool {
    pub(crate) runtime: EntityRuntimeSlot,
    pub canvas_host: HostCanvasCapability,
    pub free: Vec<Ref<CanvasRenderTarget>>,
    pub in_use: Vec<Ref<CanvasRenderTarget>>,
}

/// Render textures a canvas state leases and recycles (TS `CanvasRenderTexturePool`), with the
/// effect scratch targets beside them. The first state to use it owns it; destruction makes it
/// permanently unusable.
pub struct CanvasRenderTexturePool {
    pub(crate) runtime: EntityRuntimeSlot,
    pub destroyed: bool,
    pub effect_targets: CanvasRenderTargetPool,
    pub free: Vec<Ref<RenderTexture>>,
    pub leased: Vec<Ref<RenderTexture>>,
    pub owner: Option<u64>,
}

/// One canvas drawn at a logical size and pixel ratio stated once, at `create_canvas_view` (TS
/// `CanvasView`). The backing store is `ceil(width * pixel_ratio)` x `ceil(height * pixel_ratio)`
/// pixels; `render_transform` is scale(`pixel_ratio`), logical units to backing pixels, passed to
/// `render_canvas_scene2d` so the scene root stays unscaled. The view never sets a display size.
/// Fields change only through `resize_canvas_view`.
pub struct CanvasView {
    pub(crate) runtime: EntityRuntimeSlot,
    pub height: f64,
    pub pixel_ratio: f64,
    pub render_transform: Matrix,
    pub screen: Ref<CanvasRenderTarget>,
    pub state: CanvasRenderState,
    pub surface: Ref<CanvasSurface>,
    pub width: f64,
}

// flight-lint: allow(sugar-delegates) D12 entity identity lives in the composed render-state fields
impl Entity for CanvasRenderState {
    fn entity_runtime(&self) -> &EntityRuntimeSlot {
        return self.render.entity_runtime();
    }

    fn entity_runtime_mut(&mut self) -> &mut EntityRuntimeSlot {
        return self.render.entity_runtime_mut();
    }
}

// flight-lint: allow(sugar-delegates) D16 the generic RenderState contract exposes composed fields directly
impl RenderState for CanvasRenderState {
    fn render_registries(&self) -> &RenderRegistries<Self> {
        return &self.registries;
    }

    fn render_registries_mut(&mut self) -> &mut RenderRegistries<Self> {
        return &mut self.registries;
    }

    fn render_runtime(&self) -> &RenderStateRuntime<Self> {
        return &self.runtime;
    }

    fn render_runtime_mut(&mut self) -> &mut RenderStateRuntime<Self> {
        return &mut self.runtime;
    }

    fn render_state(&self) -> &RenderStateFields {
        return &self.render;
    }

    fn render_state_mut(&mut self) -> &mut RenderStateFields {
        return &mut self.render;
    }
}

flight_entity::impl_entity!(CanvasRenderPass);

flight_entity::impl_entity!(CanvasRenderTarget);

/// Where a render texture's hidden canvas target stands (TS `CanvasRenderTextureStatus`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CanvasRenderTextureStatus {
    Ready,
    Released,
    #[default]
    Unrendered,
    Writing,
}

flight_entity::impl_entity!(CanvasRenderTargetPool);

flight_entity::impl_entity!(CanvasRenderTexturePool);

flight_entity::impl_entity!(CanvasView);
