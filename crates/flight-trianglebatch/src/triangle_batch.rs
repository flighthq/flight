//! flight-compiler: target-native

//! TriangleBatch construction, payload mutation, versioning, bounds and hit testing (TS
//! `triangleBatch.ts`).

// flight-lint: allow-file(f64) D1: coordinates and pixel-space values are the TS Number lane, narrowed once into the Float32Array vertex lanes

use std::sync::{Arc, Mutex, PoisonError, RwLock};

use flight_entity::{Ref, allocate_entity};
use flight_geometry::{Rectangle, Vector2, copy_rectangle, create_rectangle};
use flight_node::Node;
use flight_scene2d::{Node2DRuntime, Node2DRuntimeMethods, create_node2d, create_node2d_runtime};
use flight_signals::{create_signal, emit_signal};

use crate::types::*;

/// Allocates an empty batch node (TS `createTriangleBatch`).
// flight-lint: allow(conform-params) D23 B: authored options removed; kind assigns fields after create
pub fn create_triangle_batch() -> Ref<TriangleBatch> {
    let mut out: TriangleBatch = create_node2d(
        TRIANGLE_BATCH_KIND.to_string(),
        Some(create_triangle_batch_runtime),
    );
    initialize_triangle_batch(&mut out);
    return flight_scene2d::publish_node2d(out);
}

/// Allocates empty batch data (TS `createTriangleBatchData`).
pub fn create_triangle_batch_data() -> TriangleBatchData {
    let mut out: TriangleBatchData = allocate_entity();
    initialize_triangle_batch_data(&mut out);
    return out;
}

/// Allocates the inherited Node2D runtime with the vertex-bounds callback installed (TS
/// `createTriangleBatchRuntime`).
pub fn create_triangle_batch_runtime() -> Node2DRuntime {
    let methods = Node2DRuntimeMethods {
        compute_local_bounds_rectangle: Some(Arc::new(compute_cached_triangle_batch_local_bounds)),
        is_local_bounds_rectangle_valid: None,
    };
    return create_node2d_runtime(Some(&methods));
}

/// Allocates the opt-in signal group (TS `createTriangleBatchSignals`).
pub fn create_triangle_batch_signals() -> Ref<TriangleBatchSignals> {
    let mut out: TriangleBatchSignals = allocate_entity();
    initialize_triangle_batch_signals(&mut out);
    return Arc::new(RwLock::new(out));
}

/// Initializes the batch-specific fields of a pre-allocated node (TS `initializeTriangleBatch`).
// flight-lint: allow(conform-extra) D23 I: public initialize seam extracted from create_triangle_batch
pub fn initialize_triangle_batch(out: &mut TriangleBatch) {
    initialize_triangle_batch_data(&mut out.data);
    out.triangle_batch_runtime = Arc::new(RwLock::new(TriangleBatchRuntime::default()));
    out.triangle_batch_signals = None;
}

/// Writes the empty layout (TS `initializeTriangleBatchData`).
pub fn initialize_triangle_batch_data(out: &mut TriangleBatchData) {
    out.attributes = None;
    out.colors = None;
    out.culling = TriangleBatchCulling::None;
    out.index_count = 0;
    out.indices = Vec::new();
    out.positions = Vec::new();
    out.texture = None;
    out.uvs = Vec::new();
    out.version = 0;
    out.vertex_count = 0;
}

/// Writes fresh signals (TS `initializeTriangleBatchSignals`).
pub fn initialize_triangle_batch_signals(out: &mut TriangleBatchSignals) {
    out.on_cleared = create_signal();
    out.on_invalidated = create_signal();
}

/// Empties the batch, keeping capacity (TS `clearTriangleBatch`). Fires `on_cleared` when signals
/// are enabled.
pub fn clear_triangle_batch(target: &mut TriangleBatch) {
    target.data.vertex_count = 0;
    target.data.index_count = 0;
    invalidate_triangle_batch(target);
    if let Some(signals) = get_triangle_batch_signals(target) {
        emit_signal(&signals.read().unwrap().on_cleared, &());
    }
}

/// Drops the per-vertex colors, so every vertex draws opaque white (TS `clearTriangleBatchColors`).
pub fn clear_triangle_batch_colors(target: &mut TriangleBatch) {
    if target.data.colors.is_none() {
        return;
    }
    target.data.colors = None;
    invalidate_triangle_batch(target);
}

/// A new batch with independent arrays and a shared texture (TS `cloneTriangleBatch`).
pub fn clone_triangle_batch(source: &TriangleBatch) -> Ref<TriangleBatch> {
    let batch = create_triangle_batch();
    {
        let mut guard = batch.write().unwrap();
        let data = &mut guard.data;
        data.attributes = source.data.attributes.clone();
        data.colors = source.data.colors.clone();
        data.culling = source.data.culling;
        data.index_count = source.data.index_count;
        data.indices = source.data.indices.clone();
        data.positions = source.data.positions.clone();
        data.texture = source.data.texture.clone();
        data.uvs = source.data.uvs.clone();
        data.vertex_count = source.data.vertex_count;
    }
    return batch;
}

// A local-bounds rectangle cached on the kind runtime and recomputed when the version moves.
fn compute_cached_triangle_batch_local_bounds(out: &mut Rectangle, source: &dyn Node) {
    let Some(batch) = source.as_any().downcast_ref::<TriangleBatch>() else {
        return;
    };
    let mut runtime = batch.triangle_batch_runtime.write().unwrap();
    let version = Some(batch.data.version);
    if runtime.local_bounds_rectangle.is_none() || runtime.local_bounds_version != version {
        let mut bounds = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_triangle_batch_local_bounds_rectangle(&mut bounds, batch);
        runtime.local_bounds_rectangle = Some(bounds);
        runtime.local_bounds_version = version;
    }
    copy_rectangle(out, runtime.local_bounds_rectangle.as_ref().unwrap());
}

/// Writes the local bounds of every vertex a drawn triangle uses (TS
/// `computeTriangleBatchLocalBoundsRectangle`): whole triangles only, and none naming a vertex past
/// `vertex_count`. Empty bounds at the origin for an empty batch. Malformed index data is reported
/// to the installed guard.
pub fn compute_triangle_batch_local_bounds_rectangle(out: &mut Rectangle, source: &TriangleBatch) {
    let data = &source.data;
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for triangle in get_live_triangles(data) {
        for vertex in triangle {
            let x = f64::from(data.positions[vertex * 2]);
            let y = f64::from(data.positions[vertex * 2 + 1]);
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if min_x > max_x {
        (out.x, out.y, out.width, out.height) = (0.0, 0.0, 0.0, 0.0);
    } else {
        (out.x, out.y, out.width, out.height) = (min_x, min_y, max_x - min_x, max_y - min_y);
    }
    let guard = TRIANGLE_BATCH_GUARD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    if let Some(guard) = guard {
        let explanation = explain_triangle_batch(source);
        if explanation.status != TriangleBatchStatus::Complete {
            guard(source, &explanation);
        }
    }
}

/// Creates and attaches the signal group on first access (TS `enableTriangleBatchSignals`).
pub fn enable_triangle_batch_signals(target: &mut TriangleBatch) -> Ref<TriangleBatchSignals> {
    if let Some(signals) = &target.triangle_batch_signals {
        return signals.clone();
    }
    let signals = create_triangle_batch_signals();
    target.triangle_batch_signals = Some(signals.clone());
    return signals;
}

/// Why `source` would not draw every live index, as plain data (TS `explainTriangleBatch`).
pub fn explain_triangle_batch(source: &TriangleBatch) -> TriangleBatchExplanation {
    let data = &source.data;
    let partial_triangle_index_count = data.index_count % 3;
    let mut out_of_range_index_count = 0;
    let mut triangle_count = 0;
    for triangle in data.indices[..data.index_count - partial_triangle_index_count].chunks_exact(3)
    {
        let missing = triangle
            .iter()
            .filter(|index| **index as usize >= data.vertex_count)
            .count();
        out_of_range_index_count += missing;
        if missing == 0 {
            triangle_count += 1;
        }
    }
    let status = if out_of_range_index_count > 0 {
        TriangleBatchStatus::OutOfRangeIndices
    } else if partial_triangle_index_count > 0 {
        TriangleBatchStatus::PartialTriangle
    } else {
        TriangleBatchStatus::Complete
    };
    return TriangleBatchExplanation {
        out_of_range_index_count,
        partial_triangle_index_count,
        status,
        triangle_count,
    };
}

// The whole triangles naming only live vertices, as vertex index triples.
fn get_live_triangles(data: &TriangleBatchData) -> impl Iterator<Item = [usize; 3]> + '_ {
    let end = data.index_count - data.index_count % 3;
    return data.indices[..end].chunks_exact(3).filter_map(|triangle| {
        let corners = [
            triangle[0] as usize,
            triangle[1] as usize,
            triangle[2] as usize,
        ];
        return corners
            .iter()
            .all(|vertex| *vertex < data.vertex_count)
            .then_some(corners);
    });
}

/// The number of indices the batch holds room for (TS `getTriangleBatchIndexCapacity`).
pub fn get_triangle_batch_index_capacity(source: &TriangleBatch) -> usize {
    return source.data.indices.len();
}

/// The batch's kind runtime (TS `getTriangleBatchRuntime`).
pub fn get_triangle_batch_runtime(source: &TriangleBatch) -> Ref<TriangleBatchRuntime> {
    return source.triangle_batch_runtime.clone();
}

/// The signal group, or `None` until enabled (TS `getTriangleBatchSignals`).
pub fn get_triangle_batch_signals(source: &TriangleBatch) -> Option<Ref<TriangleBatchSignals>> {
    return source.triangle_batch_signals.clone();
}

/// The number of vertices the batch holds room for (TS `getTriangleBatchVertexCapacity`).
pub fn get_triangle_batch_vertex_capacity(source: &TriangleBatch) -> usize {
    return (source.data.positions.len() / 2).min(source.data.uvs.len() / 3);
}

/// The topmost drawn triangle containing `point` (TS `hitTestTriangleBatchPoint`).
pub fn hit_test_triangle_batch_point(source: &TriangleBatch, point: &Vector2) -> i32 {
    return hit_test_triangle_batch_point_xy(source, point.x, point.y);
}

/// The index of the topmost triangle (the last drawn) containing the local point, edges included,
/// or -1 (TS `hitTestTriangleBatchPointXY`). Culled, zero-area and out-of-range triangles never hit.
pub fn hit_test_triangle_batch_point_xy(source: &TriangleBatch, x: f64, y: f64) -> i32 {
    let data = &source.data;
    let corner = |vertex: usize| {
        (
            f64::from(data.positions[vertex * 2]),
            f64::from(data.positions[vertex * 2 + 1]),
        )
    };
    let triangle_count = data.index_count / 3;
    for triangle in (0..triangle_count).rev() {
        let indices = &data.indices[triangle * 3..triangle * 3 + 3];
        if indices
            .iter()
            .any(|index| *index as usize >= data.vertex_count)
        {
            continue;
        }
        let (ax, ay) = corner(indices[0] as usize);
        let (bx, by) = corner(indices[1] as usize);
        let (cx, cy) = corner(indices[2] as usize);
        // A zero-area triangle covers no area, and a culled one is not drawn; neither hits.
        let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        let culled = match data.culling {
            TriangleBatchCulling::Positive => area > 0.0,
            TriangleBatchCulling::Negative => area < 0.0,
            TriangleBatchCulling::None => false,
        };
        if area == 0.0 || culled {
            continue;
        }
        let d1 = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
        let d2 = (cx - bx) * (y - by) - (cy - by) * (x - bx);
        let d3 = (ax - cx) * (y - cy) - (ay - cy) * (x - cx);
        let has_negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
        let has_positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
        if !(has_negative && has_positive) {
            return triangle as i32;
        }
    }
    return -1;
}

/// Bumps the payload version and invalidates the local bounds (TS `invalidateTriangleBatch`). The
/// crate's own mutators call it; call it after writing the vectors or counts directly. Fires
/// `on_invalidated` with the new version when signals are enabled.
pub fn invalidate_triangle_batch(target: &mut TriangleBatch) {
    target.data.version = target.data.version.wrapping_add(1);
    let runtime = target.node_runtime_mut();
    runtime.local_bounds_id = runtime.local_bounds_id.wrapping_add(1);
    if let Some(signals) = get_triangle_batch_signals(target) {
        emit_signal(
            &signals.read().unwrap().on_invalidated,
            &target.data.version,
        );
    }
}

/// Grows the arrays to at least the given capacities, keeping contents; never shrinks and leaves
/// the version alone (TS `reserveTriangleBatch`).
pub fn reserve_triangle_batch(
    target: &mut TriangleBatch,
    vertex_capacity: usize,
    index_capacity: usize,
) {
    let data = &mut target.data;
    if data.positions.len() < vertex_capacity * 2 {
        data.positions.resize(vertex_capacity * 2, 0.0);
    }
    if data.uvs.len() < vertex_capacity * 3 {
        data.uvs.resize(vertex_capacity * 3, 0.0);
    }
    if let Some(colors) = &mut data.colors
        && colors.len() < vertex_capacity
    {
        colors.resize(vertex_capacity, WHITE);
    }
    if data.indices.len() < index_capacity {
        data.indices.resize(index_capacity, 0);
    }
}

/// Sets the live counts, doubling capacity when growing (TS `resizeTriangleBatch`).
pub fn resize_triangle_batch(target: &mut TriangleBatch, vertex_count: usize, index_count: usize) {
    let vertex_capacity = get_triangle_batch_vertex_capacity(target);
    let index_capacity = target.data.indices.len();
    reserve_triangle_batch(
        target,
        if vertex_capacity < vertex_count {
            vertex_count.max(vertex_capacity * 2)
        } else {
            vertex_capacity
        },
        if index_capacity < index_count {
            index_count.max(index_capacity * 2)
        } else {
            index_capacity
        },
    );
    target.data.vertex_count = vertex_count;
    target.data.index_count = index_count;
    invalidate_triangle_batch(target);
}

/// Writes packed `0xRRGGBBAA` colors (build each with `pack_color` or `pack_opaque_color` from
/// `flight_color`) for vertices `[start, start + colors.len())`, turning per-vertex color on with
/// every other vertex white (TS `setTriangleBatchColorRange`). No-ops outside `[0, vertex_count)`.
// flight-lint: allow(conform-array) D9 packed RGBA colors are the TS Uint32Array lane
pub fn set_triangle_batch_color_range(target: &mut TriangleBatch, start: usize, colors: &[u32]) {
    if start + colors.len() > target.data.vertex_count {
        return;
    }
    let capacity = get_triangle_batch_vertex_capacity(target);
    let stored = target.data.colors.get_or_insert_with(Vec::new);
    if stored.len() < capacity {
        stored.resize(capacity, WHITE);
    }
    stored[start..start + colors.len()].copy_from_slice(colors);
    invalidate_triangle_batch(target);
}

/// Installs (or clears) the hook bounds computation reports malformed index data to (TS
/// `setTriangleBatchGuard`).
pub fn set_triangle_batch_guard(guard: Option<TriangleBatchGuard>) {
    *TRIANGLE_BATCH_GUARD
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = guard;
}

/// Writes indices `[start, start + indices.len())` (TS `setTriangleBatchIndexRange`). No-ops
/// outside `[0, index_count)`.
// flight-lint: allow(conform-array) D9 vertex indices are the TS Uint32Array lane
pub fn set_triangle_batch_index_range(target: &mut TriangleBatch, start: usize, indices: &[u32]) {
    if start + indices.len() > target.data.index_count {
        return;
    }
    target.data.indices[start..start + indices.len()].copy_from_slice(indices);
    invalidate_triangle_batch(target);
}

/// Writes (x, y) pairs for vertices `[start, start + positions.len() / 2)` (TS
/// `setTriangleBatchPositionRange`). No-ops outside `[0, vertex_count)` or for uneven pairs.
// flight-lint: allow(conform-array) D9 array negotiation: TS ArrayLike<number> maps to the canonical &[f64] slice lane
pub fn set_triangle_batch_position_range(
    target: &mut TriangleBatch,
    start: usize,
    positions: &[f64],
) {
    write_triangle_batch_tuples(target, false, 2, start, positions);
}

/// Writes (u, v, w) triples for vertices `[start, start + uvs.len() / 3)` (TS
/// `setTriangleBatchUvRange`); w is the reserved perspective slot. No-ops outside `[0, vertex_count)`
/// or for uneven triples.
// flight-lint: allow(conform-array) D9 array negotiation: TS ArrayLike<number> maps to the canonical &[f64] slice lane
pub fn set_triangle_batch_uv_range(target: &mut TriangleBatch, start: usize, uvs: &[f64]) {
    write_triangle_batch_tuples(target, true, 3, start, uvs);
}

fn write_triangle_batch_tuples(
    target: &mut TriangleBatch,
    uvs: bool,
    stride: usize,
    start: usize,
    values: &[f64],
) {
    if values.len() % stride != 0 || start + values.len() / stride > target.data.vertex_count {
        return;
    }
    let array = if uvs {
        &mut target.data.uvs
    } else {
        &mut target.data.positions
    };
    for (offset, value) in values.iter().enumerate() {
        array[start * stride + offset] = *value as f32;
    }
    invalidate_triangle_batch(target);
}

// flight-lint: allow(hidden-state) opt-in dev-only diagnostics slot (D5): read only while bounds are computed, cannot change any returned value, defaults to None in production, and TS keeps the same module-level slot
static TRIANGLE_BATCH_GUARD: Mutex<Option<TriangleBatchGuard>> = Mutex::new(None);

const WHITE: u32 = 0xffffffff;
