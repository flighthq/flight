//! flight-compiler: target-native

//! QuadBatch construction, instance-buffer operations, signals and bounds (TS `quadBatch.ts`).

use std::sync::{Arc, RwLock};

use flight_entity::{Float32Array, Ref, allocate_entity};
use flight_geometry::{Rectangle, Vector2, copy_rectangle, create_rectangle};
use flight_materials::contract::{MaterialData, ShaderAttribute, TintMaterialData};
use flight_node::{Node, NodeRef, invalidate_node_local_bounds};
use flight_scene2d::{Node2DRuntime, Node2DRuntimeMethods, create_node2d, create_node2d_runtime};
use flight_signals::{create_signal, emit_signal};
use flight_texture::{get_texture_height, get_texture_width};
use flight_textureatlas::TextureAtlasRotation;

use crate::types::*;

const QUAD_MATRIX3X2_STRIDE: usize = 6;
// flight-lint: allow(f32) unit quad corners scale the f32 region sizes of the TS Float32Array lane
const QUAD_CORNER_X: [f32; 4] = [0.0, 1.0, 1.0, 0.0];
// flight-lint: allow(f32) unit quad corners scale the f32 region sizes of the TS Float32Array lane
const QUAD_CORNER_Y: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const QUAD_VECTOR2_STRIDE: usize = 2;

/// The `u16` sentinel that marks a logically deleted instance.
pub const QUAD_BATCH_DELETED_ID: u16 = 0xffff;

/// Allocates an atlas-backed batch node (TS `createQuadBatch`).
// flight-lint: allow(conform-params) D23 B: authored options removed; kind assigns fields after create
pub fn create_quad_batch() -> Ref<QuadBatch> {
    let mut out: QuadBatch =
        create_node2d(QUAD_BATCH_KIND.to_string(), Some(create_quad_batch_runtime));
    initialize_quad_batch(&mut out);
    return flight_scene2d::publish_node2d(out);
}

/// Allocates the batch's instance data (TS `createQuadBatchData`).
// flight-lint: allow(conform-params) D23 B: authored options removed
pub fn create_quad_batch_data() -> QuadBatchData {
    let mut out: QuadBatchData = allocate_entity();
    initialize_quad_batch_data(&mut out);
    return out;
}

/// Allocates the inherited Node2D runtime with the batch's explicit-bounds callback installed (TS
/// `createQuadBatchRuntime`). Batch-specific fields are stored on the node's private runtime handle.
pub fn create_quad_batch_runtime() -> Node2DRuntime {
    let methods = Node2DRuntimeMethods {
        compute_local_bounds_rectangle: Some(Arc::new(copy_local_bounds_rectangle)),
        is_local_bounds_rectangle_valid: None,
    };
    return create_node2d_runtime(Some(&methods));
}

/// Allocates the opt-in signal group (TS `createQuadBatchSignals`).
pub fn create_quad_batch_signals() -> Ref<QuadBatchSignals> {
    let mut out: QuadBatchSignals = allocate_entity();
    initialize_quad_batch_signals(&mut out);
    return Arc::new(RwLock::new(out));
}

/// Allocates an empty triangle list for `expand_quad_batch_triangles` (TS `createQuadBatchTriangles`).
pub fn create_quad_batch_triangles() -> QuadBatchTriangles {
    return allocate_entity();
}

/// Initializes the batch-specific fields of a pre-allocated node (TS `initializeQuadBatch`).
// flight-lint: allow(conform-extra) D23 I: public initialize seam extracted from create_quad_batch
pub fn initialize_quad_batch(out: &mut QuadBatch) {
    initialize_quad_batch_data(&mut out.data);
    out.quad_batch_runtime = Arc::new(RwLock::new(QuadBatchRuntime::default()));
    out.quad_batch_signals = None;
}

/// Initializes instance data with defaults (TS `initializeQuadBatchData`).
// flight-lint: allow(conform-params) D23 B: authored data options removed; initialize mirrors create
pub fn initialize_quad_batch_data(out: &mut QuadBatchData) {
    out.atlas = None;
    out.attributes = None;
    out.ids = Vec::new();
    out.instance_count = 0;
    out.material_data = None;
    out.transforms = Vec::new();
    out.transform_type = QuadTransformType::Vector2;
}

/// Initializes a signal group with three fresh signals (TS `initializeQuadBatchSignals`).
pub fn initialize_quad_batch_signals(out: &mut QuadBatchSignals) {
    out.on_cleared = create_signal();
    out.on_instance_appended = create_signal();
    out.on_instance_removed = create_signal();
}

/// Appends one translation-only instance, growing the typed-array lengths when required (TS
/// `appendQuadBatchInstance`). The fixed two-float write is intentional even for a matrix batch,
/// matching the source's documented vector-only append operation.
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn append_quad_batch_instance(target: &mut QuadBatch, id: u16, x: f64, y: f64) -> usize {
    let index = target.data.instance_count;
    resize_quad_batch(target, index + 1);
    target.data.ids[index] = id;
    let offset = index * QUAD_VECTOR2_STRIDE;
    target.data.transforms[offset] = x as f32;
    target.data.transforms[offset + 1] = y as f32;
    if let Some(signals) = get_quad_batch_signals(target) {
        emit_signal(&signals.read().unwrap().on_instance_appended, &index);
    }
    return index;
}

/// Clears the logical length without changing allocated buffer lengths (TS `clearQuadBatch`).
pub fn clear_quad_batch(target: &mut QuadBatch) {
    target.data.instance_count = 0;
    if let Some(signals) = get_quad_batch_signals(target) {
        emit_signal(&signals.read().unwrap().on_cleared, &());
    }
}

/// Creates a fresh node with shared atlas/material identities and independent instance buffers (TS
/// `cloneQuadBatch`).
pub fn clone_quad_batch(source: &QuadBatch) -> Ref<QuadBatch> {
    let batch = create_quad_batch();
    {
        let mut guard = batch.write().unwrap();
        guard.data.atlas = source.data.atlas.clone();
        guard.data.attributes = source.data.attributes.clone();
        guard.data.ids = source.data.ids.clone();
        guard.data.instance_count = source.data.instance_count;
        guard.data.material_data = source.data.material_data.clone();
        guard.data.transforms = source.data.transforms.clone();
        guard.data.transform_type = source.data.transform_type;
    }
    return batch;
}

/// Stably removes sentinel-id holes from the logical prefix without shrinking buffers (TS
/// `compactQuadBatch`).
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn compact_quad_batch(target: &mut QuadBatch) {
    let data = &mut target.data;
    if data.instance_count == 0 {
        return;
    }
    let stride = get_quad_batch_transform_stride(data.transform_type);
    let mut write = 0;
    for read in 0..data.instance_count {
        if data.ids.get(read).copied() == Some(QUAD_BATCH_DELETED_ID) {
            continue;
        }
        if write != read {
            if let Some(id) = data.ids.get(read).copied()
                && let Some(target_id) = data.ids.get_mut(write)
            {
                *target_id = id;
            }
            let destination = write * stride;
            let source = read * stride;
            for component in 0..stride {
                let value = data
                    .transforms
                    .get(source + component)
                    .copied()
                    .unwrap_or(f32::NAN);
                if let Some(target_value) = data.transforms.get_mut(destination + component) {
                    *target_value = value;
                }
            }
            if let Some(material_data) = &mut data.material_data {
                if material_data.len() <= write {
                    material_data.resize(write + 1, None);
                }
                material_data[write] = material_data.get(read).cloned().unwrap_or(None);
            }
            if let Some(attributes) = &mut data.attributes {
                move_quad_batch_attribute_records(attributes, write, read);
            }
        }
        write += 1;
    }
    data.instance_count = write;
}

/// Computes the union of valid instance quads without storing or invalidating it (TS
/// `computeQuadBatchLocalBoundsRectangle`).
pub fn compute_quad_batch_local_bounds_rectangle(out: &mut Rectangle, source: &QuadBatch) {
    let data = &source.data;
    let Some(atlas) = &data.atlas else {
        set_zero_rectangle(out);
        return;
    };
    if data.instance_count == 0 {
        set_zero_rectangle(out);
        return;
    }
    let atlas = atlas.read().unwrap();
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    match data.transform_type {
        QuadTransformType::Vector2 => {
            for index in 0..data.instance_count {
                let Some(region) = get_quad_region(&atlas.regions, &data.ids, index) else {
                    continue;
                };
                let region = region.read().unwrap();
                if region.width <= 0.0 || region.height <= 0.0 {
                    continue;
                }
                let offset = index * QUAD_VECTOR2_STRIDE;
                let Some((&x, &y)) = data
                    .transforms
                    .get(offset)
                    .zip(data.transforms.get(offset + 1))
                else {
                    continue;
                };
                let (x, y) = (f64::from(x), f64::from(y));
                let (width, height) = logical_region_size(
                    f64::from(region.width),
                    f64::from(region.height),
                    region.rotation,
                );
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x + width);
                max_y = max_y.max(y + height);
            }
        }
        QuadTransformType::Matrix3x2 => {
            for index in 0..data.instance_count {
                let Some(region) = get_quad_region(&atlas.regions, &data.ids, index) else {
                    continue;
                };
                let region = region.read().unwrap();
                if region.width <= 0.0 || region.height <= 0.0 {
                    continue;
                }
                let offset = index * QUAD_MATRIX3X2_STRIDE;
                let Some(matrix) = data.transforms.get(offset..offset + QUAD_MATRIX3X2_STRIDE)
                else {
                    continue;
                };
                let (width, height) = logical_region_size(
                    f64::from(region.width),
                    f64::from(region.height),
                    region.rotation,
                );
                let (quad_min_x, quad_min_y, quad_max_x, quad_max_y) =
                    transformed_quad_bounds(matrix, width, height);
                min_x = min_x.min(quad_min_x);
                min_y = min_y.min(quad_min_y);
                max_x = max_x.max(quad_max_x);
                max_y = max_y.max(quad_max_y);
            }
        }
    }
    if min_x == f64::INFINITY {
        set_zero_rectangle(out);
        return;
    }
    out.x = min_x;
    out.y = min_y;
    out.width = max_x - min_x;
    out.height = max_y - min_y;
}

fn copy_local_bounds_rectangle(out: &mut Rectangle, source: &dyn Node) {
    let Some(source) = source.as_any().downcast_ref::<QuadBatch>() else {
        return;
    };
    let runtime = source.quad_batch_runtime.read().unwrap();
    if let Some(rectangle) = &runtime.local_bounds_rectangle {
        copy_rectangle(out, rectangle);
    }
}

fn cross_sign(ax: f64, ay: f64, bx: f64, by: f64, px: f64, py: f64) -> bool {
    return (bx - ax) * (py - ay) - (by - ay) * (px - ax) >= 0.0;
}

/// Creates and attaches the signal registry on first access (TS `enableQuadBatchSignals`).
pub fn enable_quad_batch_signals(target: &mut QuadBatch) -> Ref<QuadBatchSignals> {
    if let Some(signals) = &target.quad_batch_signals {
        return signals.clone();
    }
    let signals = create_quad_batch_signals();
    target.quad_batch_signals = Some(signals.clone());
    return signals;
}

/// Expands `source` into `out` as an indexed triangle list (TS `expandQuadBatchTriangles`): four
/// vertices (corners (0,0), (1,0), (1,1), (0,1) of the quad) and two triangles per drawable quad, in quad
/// order, over the region's logical size through the quad's own transform, with texture coordinates
/// normalized over the atlas texture exactly as the stock quad renderers map them (rotated regions
/// included). Positions are batch-local, so the node transform still applies. Quads whose id names no
/// region or whose region has no area are skipped. Each named per-quad attribute stream repeats its
/// quad's record on the quad's four vertices; a record past the end of a short stream reads as zero.
// flight-lint: allow(f32) reads and writes the TS Float32Array lanes; region and transform values stay f32 as the stock quad path uses them
pub fn expand_quad_batch_triangles(out: &mut QuadBatchTriangles, source: &QuadBatch) {
    let data = &source.data;
    out.vertex_count = 0;
    out.index_count = 0;
    let Some(atlas) = &data.atlas else {
        out.attributes = None;
        return;
    };
    if data.instance_count == 0 {
        out.attributes = None;
        return;
    }
    let atlas = atlas.read().unwrap();
    let vertex_capacity = data.instance_count * 4;
    out.positions
        .resize(out.positions.len().max(vertex_capacity * 2), 0.0);
    out.uvs.resize(out.uvs.len().max(vertex_capacity * 3), 0.0);
    out.indices
        .resize(out.indices.len().max(data.instance_count * 6), 0);
    let streams: &[(String, ShaderAttribute)] = data.attributes.as_deref().unwrap_or(&[]);
    if streams.is_empty() {
        out.attributes = None;
    } else {
        let previous = out.attributes.take().unwrap_or_default();
        out.attributes = Some(
            streams
                .iter()
                .map(|(name, stream)| {
                    let reused = previous
                        .iter()
                        .find(|(key, kept)| key == name && kept.components == stream.components)
                        .map(|(_, kept)| kept.values.clone())
                        .unwrap_or_default();
                    let mut values = reused;
                    values.resize(values.len().max(vertex_capacity * stream.components), 0.0);
                    return (
                        name.clone(),
                        ShaderAttribute {
                            components: stream.components,
                            values,
                        },
                    );
                })
                .collect(),
        );
    }
    let (iw, ih) = match &atlas.texture {
        Some(texture) => {
            let texture = texture.read().unwrap();
            (
                1.0 / get_texture_width(&*texture).max(1) as f32,
                1.0 / get_texture_height(&*texture).max(1) as f32,
            )
        }
        None => (1.0, 1.0),
    };
    let is_vector2 = data.transform_type == QuadTransformType::Vector2;
    let mut quads = 0;
    for index in 0..data.instance_count {
        let Some(region) = get_quad_region(&atlas.regions, &data.ids, index) else {
            continue;
        };
        let region = region.read().unwrap();
        if region.width <= 0.0 || region.height <= 0.0 {
            continue;
        }
        let (a, b, c, d, tx, ty) = if is_vector2 {
            let o = index * QUAD_VECTOR2_STRIDE;
            (
                1.0,
                0.0,
                0.0,
                1.0,
                data.transforms.get(o).copied().unwrap_or(0.0),
                data.transforms.get(o + 1).copied().unwrap_or(0.0),
            )
        } else {
            let o = index * QUAD_MATRIX3X2_STRIDE;
            let at = |k: usize| data.transforms.get(o + k).copied().unwrap_or(0.0);
            (at(0), at(1), at(2), at(3), at(4), at(5))
        };
        let rotated = region.rotation != TextureAtlasRotation::None;
        let counterclockwise = region.rotation == TextureAtlasRotation::Counterclockwise90;
        let w = if rotated { region.height } else { region.width };
        let h = if rotated { region.width } else { region.height };
        let u0 = region.x * iw;
        let v0 = region.y * ih;
        let u1 = (region.x + region.width) * iw;
        let v1 = (region.y + region.height) * ih;
        // Texture coordinate = origin + axis_u * corner_x + axis_v * corner_y, as the stock quad shaders map it.
        let origin_u = if rotated {
            if counterclockwise { u0 } else { u1 }
        } else {
            u0
        };
        let origin_v = if rotated && counterclockwise { v1 } else { v0 };
        let axis_uu = if rotated { 0.0 } else { u1 - u0 };
        let axis_uv = if rotated {
            if counterclockwise { v0 - v1 } else { v1 - v0 }
        } else {
            0.0
        };
        let axis_vu = if rotated {
            if counterclockwise { u1 - u0 } else { u0 - u1 }
        } else {
            0.0
        };
        let axis_vv = if rotated { 0.0 } else { v1 - v0 };
        let vertex = quads * 4;
        for corner in 0..4 {
            let cx = QUAD_CORNER_X[corner];
            let cy = QUAD_CORNER_Y[corner];
            let p = (vertex + corner) * 2;
            out.positions[p] = a * cx * w + c * cy * h + tx;
            out.positions[p + 1] = b * cx * w + d * cy * h + ty;
            let t = (vertex + corner) * 3;
            out.uvs[t] = origin_u + axis_uu * cx + axis_vu * cy;
            out.uvs[t + 1] = origin_v + axis_uv * cx + axis_vv * cy;
            out.uvs[t + 2] = 0.0;
        }
        if let Some(expanded) = &mut out.attributes {
            for ((_, record), (_, target)) in streams.iter().zip(expanded.iter_mut()) {
                let n = record.components;
                for corner in 0..4 {
                    for k in 0..n {
                        target.values[(vertex + corner) * n + k] =
                            record.values.get(index * n + k).copied().unwrap_or(0.0);
                    }
                }
            }
        }
        let i = quads * 6;
        let vertex = vertex as u32;
        out.indices[i..i + 6].copy_from_slice(&[
            vertex,
            vertex + 1,
            vertex + 2,
            vertex,
            vertex + 2,
            vertex + 3,
        ]);
        quads += 1;
    }
    out.vertex_count = quads * 4;
    out.index_count = quads * 6;
}

/// Returns the common usable capacity of the id and transform buffers (TS
/// `getQuadBatchCapacity`).
pub fn get_quad_batch_capacity(source: &QuadBatch) -> usize {
    let stride = get_quad_batch_transform_stride(source.data.transform_type);
    return source
        .data
        .ids
        .len()
        .min(source.data.transforms.len() / stride);
}

/// Returns an instance id, or `-1` outside the logical prefix (TS `getQuadBatchInstanceId`).
pub fn get_quad_batch_instance_id(source: &QuadBatch, index: i32) -> i32 {
    if index < 0 || index as usize >= source.data.instance_count {
        return -1;
    }
    return source
        .data
        .ids
        .get(index as usize)
        .map(|id| *id as i32)
        .unwrap_or(-1);
}

/// Writes the translation of an instance to `out` (TS `getQuadBatchInstanceTransform`).
pub fn get_quad_batch_instance_transform(
    out: &mut Vector2,
    source: &QuadBatch,
    index: i32,
) -> bool {
    if index < 0 || index as usize >= source.data.instance_count {
        return false;
    }
    let index = index as usize;
    let offset = match source.data.transform_type {
        QuadTransformType::Vector2 => index * QUAD_VECTOR2_STRIDE,
        QuadTransformType::Matrix3x2 => index * QUAD_MATRIX3X2_STRIDE + 4,
    };
    let Some((&x, &y)) = source
        .data
        .transforms
        .get(offset)
        .zip(source.data.transforms.get(offset + 1))
    else {
        return false;
    };
    out.x = f64::from(x);
    out.y = f64::from(y);
    return true;
}

/// Returns the batch-specific runtime fields (TS `getQuadBatchRuntime`; the inherited tier is
/// `flight_scene2d::get_node2d_runtime`).
pub fn get_quad_batch_runtime(source: &QuadBatch) -> Ref<QuadBatchRuntime> {
    return source.quad_batch_runtime.clone();
}

/// Returns the attached signal group without allocating it (TS `getQuadBatchSignals`).
pub fn get_quad_batch_signals(source: &QuadBatch) -> Option<Ref<QuadBatchSignals>> {
    return source.quad_batch_signals.clone();
}

/// Returns the float stride of a transform layout (TS `getQuadBatchTransformStride`).
pub fn get_quad_batch_transform_stride(transform_type: QuadTransformType) -> usize {
    return match transform_type {
        QuadTransformType::Vector2 => QUAD_VECTOR2_STRIDE,
        QuadTransformType::Matrix3x2 => QUAD_MATRIX3X2_STRIDE,
    };
}

fn get_quad_region<'a>(
    regions: &'a [Ref<flight_textureatlas::TextureAtlasRegion>],
    ids: &[u16],
    index: usize,
) -> Option<&'a Ref<flight_textureatlas::TextureAtlasRegion>> {
    let id = *ids.get(index)? as usize;
    return regions.get(id);
}

/// AABB hit test at a point (TS `hitTestQuadBatchPoint`).
pub fn hit_test_quad_batch_point(source: &QuadBatch, point: &Vector2) -> i32 {
    return hit_test_quad_batch_point_xy(source, point.x, point.y);
}

/// Exact polygon hit test at a point (TS `hitTestQuadBatchPointExact`).
pub fn hit_test_quad_batch_point_exact(source: &QuadBatch, point: &Vector2) -> i32 {
    return hit_test_quad_batch_point_exact_xy(source, point.x, point.y);
}

/// Exact polygon hit test at coordinates (TS `hitTestQuadBatchPointExactXY`).
pub fn hit_test_quad_batch_point_exact_xy(source: &QuadBatch, x: f64, y: f64) -> i32 {
    let data = &source.data;
    let Some(atlas) = &data.atlas else {
        return -1;
    };
    if data.instance_count == 0 {
        return -1;
    }
    let atlas = atlas.read().unwrap();
    match data.transform_type {
        QuadTransformType::Vector2 => {
            for index in 0..data.instance_count {
                let Some(region) = get_quad_region(&atlas.regions, &data.ids, index) else {
                    continue;
                };
                let region = region.read().unwrap();
                let offset = index * QUAD_VECTOR2_STRIDE;
                let Some((&dx, &dy)) = data
                    .transforms
                    .get(offset)
                    .zip(data.transforms.get(offset + 1))
                else {
                    continue;
                };
                let (dx, dy) = (f64::from(dx), f64::from(dy));
                let (width, height) = logical_region_size(
                    f64::from(region.width),
                    f64::from(region.height),
                    region.rotation,
                );
                if x >= dx && x < dx + width && y >= dy && y < dy + height {
                    return index as i32;
                }
            }
        }
        QuadTransformType::Matrix3x2 => {
            for index in 0..data.instance_count {
                let Some(region) = get_quad_region(&atlas.regions, &data.ids, index) else {
                    continue;
                };
                let region = region.read().unwrap();
                if region.width <= 0.0 || region.height <= 0.0 {
                    continue;
                }
                let offset = index * QUAD_MATRIX3X2_STRIDE;
                let Some(matrix) = data.transforms.get(offset..offset + QUAD_MATRIX3X2_STRIDE)
                else {
                    continue;
                };
                let (width, height) = logical_region_size(
                    f64::from(region.width),
                    f64::from(region.height),
                    region.rotation,
                );
                let [x0, y0, x1, y1, x2, y2, x3, y3] =
                    transformed_quad_corners(matrix, width, height);
                if cross_sign(x0, y0, x1, y1, x, y)
                    && cross_sign(x1, y1, x2, y2, x, y)
                    && cross_sign(x2, y2, x3, y3, x, y)
                    && cross_sign(x3, y3, x0, y0, x, y)
                {
                    return index as i32;
                }
            }
        }
    }
    return -1;
}

/// AABB hit test at coordinates (TS `hitTestQuadBatchPointXY`).
pub fn hit_test_quad_batch_point_xy(source: &QuadBatch, x: f64, y: f64) -> i32 {
    let data = &source.data;
    let Some(atlas) = &data.atlas else {
        return -1;
    };
    if data.instance_count == 0 {
        return -1;
    }
    let atlas = atlas.read().unwrap();
    match data.transform_type {
        QuadTransformType::Vector2 => {
            for index in 0..data.instance_count {
                let Some(region) = get_quad_region(&atlas.regions, &data.ids, index) else {
                    continue;
                };
                let region = region.read().unwrap();
                let offset = index * QUAD_VECTOR2_STRIDE;
                let Some((&dx, &dy)) = data
                    .transforms
                    .get(offset)
                    .zip(data.transforms.get(offset + 1))
                else {
                    continue;
                };
                let (dx, dy) = (f64::from(dx), f64::from(dy));
                let (width, height) = logical_region_size(
                    f64::from(region.width),
                    f64::from(region.height),
                    region.rotation,
                );
                if x >= dx && x < dx + width && y >= dy && y < dy + height {
                    return index as i32;
                }
            }
        }
        QuadTransformType::Matrix3x2 => {
            for index in 0..data.instance_count {
                let Some(region) = get_quad_region(&atlas.regions, &data.ids, index) else {
                    continue;
                };
                let region = region.read().unwrap();
                if region.width <= 0.0 || region.height <= 0.0 {
                    continue;
                }
                let offset = index * QUAD_MATRIX3X2_STRIDE;
                let Some(matrix) = data.transforms.get(offset..offset + QUAD_MATRIX3X2_STRIDE)
                else {
                    continue;
                };
                let (width, height) = logical_region_size(
                    f64::from(region.width),
                    f64::from(region.height),
                    region.rotation,
                );
                let (min_x, min_y, max_x, max_y) = transformed_quad_bounds(matrix, width, height);
                if x >= min_x && x < max_x && y >= min_y && y < max_y {
                    return index as i32;
                }
            }
        }
    }
    return -1;
}

/// Visits the logical prefix in order with a borrowed stride-length transform view (TS
/// `iterateQuadBatchInstances`).
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn iterate_quad_batch_instances(
    source: &QuadBatch,
    visitor: &mut dyn FnMut(usize, u16, &[f32]),
) {
    let data = &source.data;
    let stride = get_quad_batch_transform_stride(data.transform_type);
    for index in 0..data.instance_count {
        let Some(id) = data.ids.get(index).copied() else {
            continue;
        };
        let offset = index * stride;
        let Some(transform) = data.transforms.get(offset..offset + stride) else {
            continue;
        };
        visitor(index, id, transform);
    }
}

fn logical_region_size(width: f64, height: f64, rotation: TextureAtlasRotation) -> (f64, f64) {
    if rotation == TextureAtlasRotation::None {
        return (width, height);
    }
    return (height, width);
}

// Copies quad `from`'s record over quad `to` in every stream; a stream too short to hold either
// record is left as it is (TS `moveQuadBatchAttributeRecords`).
fn move_quad_batch_attribute_records(
    attributes: &mut [(String, ShaderAttribute)],
    to: usize,
    from: usize,
) {
    for (_, attribute) in attributes.iter_mut() {
        let components = attribute.components;
        if (to.max(from) + 1) * components > attribute.values.len() {
            continue;
        }
        attribute
            .values
            .copy_within(from * components..(from + 1) * components, to * components);
    }
}

/// Returns the atlas-backed quad batch node kind.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn quad_batch_kind() -> &'static str {
    return QUAD_BATCH_KIND;
}

/// Swap-removes one logical instance and emits its former last index, or `-1` when no swap was
/// needed (TS `removeQuadBatchInstance`).
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn remove_quad_batch_instance(target: &mut QuadBatch, index: i32) {
    if index < 0 {
        return;
    }
    let index = index as usize;
    let data = &mut target.data;
    let Some(last) = data.instance_count.checked_sub(1) else {
        return;
    };
    if index > last {
        return;
    }
    let swap_source = if index < last { last as i32 } else { -1 };
    if index < last {
        if let Some(id) = data.ids.get(last).copied()
            && let Some(target_id) = data.ids.get_mut(index)
        {
            *target_id = id;
        }
        let stride = get_quad_batch_transform_stride(data.transform_type);
        let destination = index * stride;
        let source = last * stride;
        for component in 0..stride {
            let value = data
                .transforms
                .get(source + component)
                .copied()
                .unwrap_or(f32::NAN);
            if let Some(target_value) = data.transforms.get_mut(destination + component) {
                *target_value = value;
            }
        }
        if let Some(material_data) = &mut data.material_data {
            if material_data.len() <= index {
                material_data.resize(index + 1, None);
            }
            material_data[index] = material_data.get(last).cloned().unwrap_or(None);
        }
        if let Some(attributes) = &mut data.attributes {
            move_quad_batch_attribute_records(attributes, index, last);
        }
    }
    data.instance_count = last;
    if let Some(signals) = get_quad_batch_signals(target) {
        emit_signal(
            &signals.read().unwrap().on_instance_removed,
            &(index, swap_source),
        );
    }
}

/// Ensures both typed-array lengths support at least `capacity` instances (TS `reserveQuadBatch`).
pub fn reserve_quad_batch(target: &mut QuadBatch, capacity: usize) {
    if get_quad_batch_capacity(target) >= capacity {
        return;
    }
    if target.data.ids.len() < capacity {
        target.data.ids.resize(capacity, 0);
    }
    let transform_length = capacity * get_quad_batch_transform_stride(target.data.transform_type);
    if target.data.transforms.len() < transform_length {
        target.data.transforms.resize(transform_length, 0.0);
    }
}

/// Changes the logical instance count, doubling common capacity when growth requires allocation
/// (TS `resizeQuadBatch`).
pub fn resize_quad_batch(target: &mut QuadBatch, instance_count: usize) {
    let old_instance_count = target.data.instance_count;
    target.data.instance_count = instance_count;
    if old_instance_count >= instance_count {
        return;
    }
    let capacity = get_quad_batch_capacity(target);
    if capacity < instance_count {
        reserve_quad_batch(target, instance_count.max(capacity * 2));
    }
}

/// Writes one translation-only instance inside the logical prefix (TS `setQuadBatchInstance`).
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn set_quad_batch_instance(target: &mut QuadBatch, index: i32, id: u16, x: f64, y: f64) {
    if index < 0 || index as usize >= target.data.instance_count {
        return;
    }
    let index = index as usize;
    let Some(target_id) = target.data.ids.get_mut(index) else {
        return;
    };
    *target_id = id;
    let offset = index * QUAD_VECTOR2_STRIDE;
    // The transform buffer is the TS Float32Array instance lane: each coordinate narrows once.
    if let Some(target_x) = target.data.transforms.get_mut(offset) {
        *target_x = x as f32;
    }
    if let Some(target_y) = target.data.transforms.get_mut(offset + 1) {
        *target_y = y as f32;
    }
}

/// Writes one full affine instance inside the logical prefix (TS
/// `setQuadBatchInstanceMatrix`).
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn set_quad_batch_instance_matrix(
    target: &mut QuadBatch,
    index: i32,
    id: u16,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    tx: f64,
    ty: f64,
) {
    if index < 0 || index as usize >= target.data.instance_count {
        return;
    }
    let index = index as usize;
    let Some(target_id) = target.data.ids.get_mut(index) else {
        return;
    };
    *target_id = id;
    let offset = index * QUAD_MATRIX3X2_STRIDE;
    let Some(matrix) = target
        .data
        .transforms
        .get_mut(offset..offset + QUAD_MATRIX3X2_STRIDE)
    else {
        return;
    };
    // The transform buffer is the TS Float32Array instance lane: each element narrows once.
    matrix.copy_from_slice(&[a as f32, b as f32, c as f32, d as f32, tx as f32, ty as f32]);
}

/// Copies a contiguous transform range into the logical prefix (TS
/// `setQuadBatchInstanceRange`).
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn set_quad_batch_instance_range(
    target: &mut QuadBatch,
    start_index: i32,
    count: i32,
    source: &Float32Array,
) {
    if start_index < 0 || count <= 0 {
        return;
    }
    let start_index = start_index as usize;
    let count = count as usize;
    let Some(end_index) = start_index.checked_add(count) else {
        return;
    };
    if end_index > target.data.instance_count {
        return;
    }
    let stride = get_quad_batch_transform_stride(target.data.transform_type);
    let destination = start_index * stride;
    let length = count * stride;
    for component in 0..length {
        let value = source.get(component).copied().unwrap_or(f32::NAN);
        if let Some(target_value) = target.data.transforms.get_mut(destination + component) {
            *target_value = value;
        }
    }
}

/// Lazily allocates per-instance material data and stores a multiply tint, `rgba`, a packed
/// `0xRRGGBBAA` color (build one with `pack_color` or `pack_opaque_color` from `flight_color`) (TS
/// `setQuadBatchInstanceTint`).
pub fn set_quad_batch_instance_tint(target: &mut QuadBatch, index: i32, rgba: u32) {
    if index < 0 || index as usize >= target.data.instance_count {
        return;
    }
    let index = index as usize;
    let material_data = target
        .data
        .material_data
        .get_or_insert_with(|| vec![None; target.data.instance_count]);
    if material_data.len() <= index {
        material_data.resize(index + 1, None);
    }
    let mut tint: TintMaterialData = allocate_entity();
    tint.tint = rgba;
    let tint: Ref<dyn MaterialData> = Arc::new(RwLock::new(tint));
    material_data[index] = Some(tint);
}

/// Copies explicit local bounds into the batch runtime and invalidates the Node bounds cache (TS
/// `setQuadBatchLocalBoundsRectangle`).
pub fn set_quad_batch_local_bounds_rectangle(target: &Ref<QuadBatch>, rect: &Rectangle) {
    let runtime = {
        let target = target.read().unwrap();
        get_quad_batch_runtime(&target)
    };
    {
        let mut runtime = runtime.write().unwrap();
        let local = runtime
            .local_bounds_rectangle
            .get_or_insert_with(|| create_rectangle(0.0, 0.0, 0.0, 0.0));
        copy_rectangle(local, rect);
    }
    let node: NodeRef = target.clone();
    invalidate_node_local_bounds(&node);
}

/// Re-strides the transform buffer while preserving its typed-array allocation semantics (TS
/// `setQuadBatchTransformType`).
// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
pub fn set_quad_batch_transform_type(target: &mut QuadBatch, new_type: QuadTransformType) {
    let data = &mut target.data;
    if data.transform_type == new_type {
        return;
    }
    let count = data.instance_count;
    match new_type {
        QuadTransformType::Matrix3x2 => {
            let capacity = (data.transforms.len() / QUAD_VECTOR2_STRIDE).max(count);
            let mut transforms = vec![0.0; capacity * QUAD_MATRIX3X2_STRIDE];
            for index in (0..count).rev() {
                let source = index * QUAD_VECTOR2_STRIDE;
                let destination = index * QUAD_MATRIX3X2_STRIDE;
                let x = data.transforms.get(source).copied().unwrap_or(f32::NAN);
                let y = data.transforms.get(source + 1).copied().unwrap_or(f32::NAN);
                transforms[destination..destination + QUAD_MATRIX3X2_STRIDE]
                    .copy_from_slice(&[1.0, 0.0, 0.0, 1.0, x, y]);
            }
            data.transforms = transforms;
        }
        QuadTransformType::Vector2 => {
            for index in 0..count {
                let source = index * QUAD_MATRIX3X2_STRIDE;
                let destination = index * QUAD_VECTOR2_STRIDE;
                let x = data.transforms.get(source + 4).copied().unwrap_or(f32::NAN);
                let y = data.transforms.get(source + 5).copied().unwrap_or(f32::NAN);
                if let Some(target_x) = data.transforms.get_mut(destination) {
                    *target_x = x;
                }
                if let Some(target_y) = data.transforms.get_mut(destination + 1) {
                    *target_y = y;
                }
            }
        }
    }
    data.transform_type = new_type;
}

fn set_zero_rectangle(out: &mut Rectangle) {
    out.x = 0.0;
    out.y = 0.0;
    out.width = 0.0;
    out.height = 0.0;
}

// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
fn transformed_quad_bounds(matrix: &[f32], width: f64, height: f64) -> (f64, f64, f64, f64) {
    let [x0, y0, x1, y1, x2, y2, x3, y3] = transformed_quad_corners(matrix, width, height);
    return (
        x0.min(x1).min(x2).min(x3),
        y0.min(y1).min(y2).min(y3),
        x0.max(x1).max(x2).max(x3),
        y0.max(y1).max(y2).max(y3),
    );
}

// flight-lint: allow(f32) reads or writes the TS Float32Array instance transform lane; coordinates are f64 and narrow once at each store
fn transformed_quad_corners(matrix: &[f32], width: f64, height: f64) -> [f64; 8] {
    let a = f64::from(matrix[0]);
    let b = f64::from(matrix[1]);
    let c = f64::from(matrix[2]);
    let d = f64::from(matrix[3]);
    let tx = f64::from(matrix[4]);
    let ty = f64::from(matrix[5]);
    return [
        tx,
        ty,
        a * width + tx,
        b * width + ty,
        a * width + c * height + tx,
        b * width + d * height + ty,
        c * height + tx,
        d * height + ty,
    ];
}
