//! flight-compiler: rust-only

//! TriangleBatch declarations (TS `types.ts`). The layout, index width, texture transport, culling
//! convention and sampling ownership are recorded on `TriangleBatchData`.

use std::sync::Arc;

use flight_entity::{EntityRuntimeSlot, Ref};
use flight_geometry::Rectangle;
use flight_materials::contract::ShaderAttribute;
use flight_scene2d::Node2DFields;
use flight_signals::Signal;
use flight_texture::contract::Texture;

/// The node kind of a triangle batch (TS `TriangleBatchKind`).
pub const TRIANGLE_BATCH_KIND: &str = "TriangleBatch";

/// A 2D batch of indexed, optionally textured and vertex-colored triangles (TS `TriangleBatch`).
/// The one entity runtime and uid live in the composed `Node2DFields`.
pub struct TriangleBatch {
    pub(crate) node: Node2DFields,
    pub data: TriangleBatchData,
    pub(crate) triangle_batch_runtime: Ref<TriangleBatchRuntime>,
    pub(crate) triangle_batch_signals: Option<Ref<TriangleBatchSignals>>,
}

/// Which triangles a batch drops by winding (TS `TriangleBatchCulling`), with the values and sign
/// convention of shape's `TriangleCulling`: a triangle whose corners run clockwise as drawn in
/// y-down local space has positive signed area; `Positive` drops those, `Negative` drops the rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum TriangleBatchCulling {
    Negative,
    #[default]
    None,
    Positive,
}

/// A batch's fixed vertex layout and payload (TS `TriangleBatchData`). `positions` holds one
/// (x, y) per vertex, `uvs` one (u, v, w) per vertex, `colors` one packed `0xRRGGBBAA` per vertex
/// (`None` draws opaque white), and `indices` three vertex indices per triangle. Only
/// `[0, vertex_count)` and `[0, index_count)` are live; longer vectors are reserved capacity.
///
/// `u` and `v` are normalized over the texture view; `w` is reserved room for perspective-correct
/// texturing that every renderer ignores today. Without a texture the UVs are ignored and each
/// triangle draws its vertex colors under the node's color adjustment. Indices are 32-bit so one
/// batch stays one draw past 65,536 vertices; both GPU backends index with 32-bit values natively.
/// The texture is a plain `Texture` rather than an atlas and frame: triangles carry their own UVs,
/// so an atlas frame is baked into `uvs` once. Sampling belongs to the texture's sampler, as for a
/// Sprite, so the batch carries no wrap or filtering setting of its own.
#[repr(C)]
// flight-lint: allow(f32) the vertex arrays are the TS Float32Array lanes
pub struct TriangleBatchData {
    runtime: EntityRuntimeSlot,
    /// Named per-vertex float streams for a CustomShaderMaterial, one record per vertex, kept in the TS
    /// `Record` insertion order (D3). Call `invalidate_triangle_batch` after writing one.
    pub attributes: Option<Vec<(String, ShaderAttribute)>>,
    pub colors: Option<Vec<u32>>,
    pub culling: TriangleBatchCulling,
    pub index_count: usize,
    pub indices: Vec<u32>,
    pub positions: Vec<f32>,
    pub texture: Option<Ref<Texture>>,
    pub uvs: Vec<f32>,
    /// Bumped by every mutation through this crate and by `invalidate_triangle_batch`.
    pub version: u32,
    pub vertex_count: usize,
}

/// Why a batch would not draw every index it holds (TS `TriangleBatchExplanation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriangleBatchExplanation {
    /// Live indices naming no live vertex; each triangle using one is not drawn.
    pub out_of_range_index_count: usize,
    /// Live indices past the last whole triangle; they draw nothing.
    pub partial_triangle_index_count: usize,
    pub status: TriangleBatchStatus,
    /// Whole triangles a renderer draws.
    pub triangle_count: usize,
}

/// Receives a batch whose index data draws less than it holds (TS `TriangleBatchGuard`).
pub type TriangleBatchGuard = Arc<dyn Fn(&TriangleBatch, &TriangleBatchExplanation) + Send + Sync>;

/// Batch-specific runtime fields (TS `TriangleBatchRuntime` past the inherited Node2D tier): local
/// bounds computed from the vertices and the payload version they were computed at (`None` before
/// the first computation; TS uses -1).
#[derive(Clone, Debug)]
pub struct TriangleBatchRuntime {
    pub local_bounds_rectangle: Option<Rectangle>,
    pub local_bounds_version: Option<u32>,
}

/// The opt-in batch signal group (TS `TriangleBatchSignals`).
pub struct TriangleBatchSignals {
    runtime: EntityRuntimeSlot,
    pub on_cleared: Signal<()>,
    /// Emits the new version after any mutation or `invalidate_triangle_batch`.
    pub on_invalidated: Signal<u32>,
}

/// How completely a batch's index data draws (TS `TriangleBatchStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TriangleBatchStatus {
    Complete,
    OutOfRangeIndices,
    PartialTriangle,
}

impl Default for TriangleBatch {
    fn default() -> Self {
        return Self {
            node: Node2DFields::default(),
            data: TriangleBatchData::default(),
            triangle_batch_runtime: Ref::new(std::sync::RwLock::new(
                TriangleBatchRuntime::default(),
            )),
            triangle_batch_signals: None,
        };
    }
}

impl Default for TriangleBatchData {
    fn default() -> Self {
        return Self {
            runtime: EntityRuntimeSlot::default(),
            attributes: None,
            colors: None,
            culling: TriangleBatchCulling::None,
            index_count: 0,
            indices: Vec::new(),
            positions: Vec::new(),
            texture: None,
            uvs: Vec::new(),
            version: 0,
            vertex_count: 0,
        };
    }
}

impl Default for TriangleBatchRuntime {
    fn default() -> Self {
        return Self {
            local_bounds_rectangle: None,
            local_bounds_version: None,
        };
    }
}

impl Default for TriangleBatchSignals {
    fn default() -> Self {
        return Self {
            runtime: EntityRuntimeSlot::default(),
            on_cleared: Signal::default(),
            on_invalidated: Signal::default(),
        };
    }
}

flight_scene2d::impl_node2d!(TriangleBatch);
flight_entity::impl_entity!(TriangleBatchData);
flight_entity::impl_entity!(TriangleBatchSignals);
