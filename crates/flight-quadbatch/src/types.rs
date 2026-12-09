//! flight-compiler: rust-only

//! QuadBatch declarations (TS `QuadBatch.ts`, `QuadBatchSignals.ts`, `QuadTransformType.ts`).

// flight-lint: allow-file(contract-vocabulary) D16 canonical MaterialData is an open entity family retained through Ref<dyn MaterialData>

use flight_entity::{EntityRuntimeSlot, Ref};
use flight_geometry::Rectangle;
use flight_materials::contract::{MaterialData, ShaderAttribute};
use flight_scene2d::Node2DFields;
use flight_signals::Signal;
use flight_textureatlas::TextureAtlas;

/// The node kind of an atlas-backed quad batch (TS `QuadBatchKind`).
pub const QUAD_BATCH_KIND: &str = "QuadBatch";

/// The per-instance transform layout (TS `QuadTransformType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum QuadTransformType {
    Matrix3x2,
    #[default]
    Vector2,
}

/// An atlas-backed multi-quad 2D node (TS `QuadBatch`). The one entity runtime and uid live in
/// the composed `Node2DFields`; the kind runtime below is private mutable state, not another entity.
pub struct QuadBatch {
    pub(crate) node: Node2DFields,
    pub data: QuadBatchData,
    pub(crate) quad_batch_runtime: Ref<QuadBatchRuntime>,
    pub(crate) quad_batch_signals: Option<Ref<QuadBatchSignals>>,
}

/// Instance buffers and shared resources of a batch (TS `QuadBatchData`). Vector lengths preserve
/// typed-array allocation lengths, while `instance_count` is the independent logical length.
#[repr(C)]
// flight-lint: allow(f32) the instance transform buffers are the TS Float32Array lane
pub struct QuadBatchData {
    runtime: EntityRuntimeSlot,
    pub atlas: Option<Ref<TextureAtlas>>,
    /// Named per-quad float streams for a CustomShaderMaterial, one record per quad, kept in the TS
    /// `Record` insertion order (D3). Swap-remove and compaction move a quad's records with it.
    pub attributes: Option<Vec<(String, ShaderAttribute)>>,
    pub ids: Vec<u16>,
    pub instance_count: usize,
    pub material_data: Option<Vec<Option<Ref<dyn MaterialData>>>>,
    pub transforms: Vec<f32>,
    pub transform_type: QuadTransformType,
}

/// Batch-specific mutable runtime fields (TS `QuadBatchRuntime` past the inherited Node2D tier).
#[derive(Clone, Debug, Default)]
// flight-lint: allow(f32) the instance transform buffers are the TS Float32Array lane
pub struct QuadBatchRuntime {
    pub instance_velocities: Option<Vec<f32>>,
    pub local_bounds_rectangle: Option<Rectangle>,
}

/// The opt-in batch signal registry (TS `QuadBatchSignals`).
pub struct QuadBatchSignals {
    runtime: EntityRuntimeSlot,
    pub on_cleared: Signal<()>,
    pub on_instance_appended: Signal<usize>,
    pub on_instance_removed: Signal<(usize, i32)>,
}

/// A QuadBatch expanded into an indexed triangle list (TS `QuadBatchTriangles`, filled by
/// `expand_quad_batch_triangles`): four vertices and two triangles per drawable quad, in quad order,
/// with the corners and texture coordinates the stock quad renderers draw and each named per-quad
/// attribute record repeated on its quad's four vertices. It has no vertex colors and no culling. The
/// vectors are reusable capacity; only `[0, vertex_count)` and `[0, index_count)` are live.
#[derive(Clone, Debug, Default)]
// flight-lint: allow(f32) positions, texture coordinates and streams are the TS Float32Array lanes uploaded as GPU vertex data
pub struct QuadBatchTriangles {
    runtime: EntityRuntimeSlot,
    pub attributes: Option<Vec<(String, ShaderAttribute)>>,
    pub index_count: usize,
    pub indices: Vec<u32>,
    pub positions: Vec<f32>,
    pub uvs: Vec<f32>,
    pub vertex_count: usize,
}

impl Default for QuadBatch {
    fn default() -> Self {
        return Self {
            node: Node2DFields::default(),
            data: QuadBatchData::default(),
            quad_batch_runtime: Ref::default(),
            quad_batch_signals: None,
        };
    }
}

impl Default for QuadBatchData {
    fn default() -> Self {
        return Self {
            runtime: EntityRuntimeSlot::default(),
            atlas: None,
            attributes: None,
            ids: Vec::new(),
            instance_count: 0,
            material_data: None,
            transforms: Vec::new(),
            transform_type: QuadTransformType::Vector2,
        };
    }
}

impl Default for QuadBatchSignals {
    fn default() -> Self {
        return Self {
            runtime: EntityRuntimeSlot::default(),
            on_cleared: Signal::default(),
            on_instance_appended: Signal::default(),
            on_instance_removed: Signal::default(),
        };
    }
}

flight_scene2d::impl_node2d!(QuadBatch);
flight_entity::impl_entity!(QuadBatchData);
flight_entity::impl_entity!(QuadBatchSignals);
flight_entity::impl_entity!(QuadBatchTriangles);
