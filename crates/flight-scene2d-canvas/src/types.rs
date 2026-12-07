//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderers are backend-typed dispatch over the host Canvas 2D API trait object and the generic render state they draw for
// flight-lint: allow-file(f64) D1: shape command coordinates, widths and pen positions are the TS Number lane the command stream carries

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use flight_entity::{Kind, Ref};
use flight_geometry::Matrix;
use flight_host::{Canvas2DContext, CanvasGradient, CanvasPattern, HostImageSource};
use flight_render::RenderRegistryTable;
use flight_shape::{LineScaleMode, ShapeCommandToken};
use flight_surface::{CanvasSurface, HostCanvasCapability};
use flight_texture::{Texture, TextureSource, TextureSourceKind};

/// Resolves a texture of one source kind to an image a Canvas 2D context draws (TS
/// `CanvasTextureResolver`), or `None` when it has none.
pub type CanvasTextureResolver =
    Arc<dyn Fn(&CanvasTextureResolvers, &Texture) -> Option<Arc<HostImageSource>> + Send + Sync>;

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

/// A shape command a canvas replays, registered on a render state by its key (TS
/// `CanvasShapeCommand`). Its bounds contribution is registered separately, on the caller's shape
/// bounds state.
#[derive(Clone)]
pub struct CanvasShapeCommand {
    pub draw: CanvasShapeHandler,
    pub key: String,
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
