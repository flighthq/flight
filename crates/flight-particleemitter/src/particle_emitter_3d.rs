//! flight-compiler: target-native

use flight_entity::Ref;
use flight_geometry::Aabb;
use flight_particles::{ParticleEmitterConfig, ParticleEmitterState};

use crate::emit_particle_burst_3d::emit_particle_burst_3d_impl;
use crate::types::{
    PARTICLE_COLOR_STRIDE, PARTICLE_EMITTER_DELETED_ID, PARTICLE_TRANSFORM_STRIDE,
    PARTICLE_VELOCITY_STRIDE_3D, ParticleEmitter3D, ParticleEmitterData,
};

pub fn append_particle_emitter_3d_particle(
    target: &Ref<ParticleEmitter3D>,
    id: u16,
    x: f32,
    y: f32,
    z: f32,
    rotation: f32,
    scale: f32,
) -> usize {
    let mut guard = target.write().unwrap();
    return append_particle_emitter_3d_particle_impl(&mut guard.data, id, x, y, z, rotation, scale);
}

pub(crate) fn append_particle_emitter_3d_particle_impl(
    data: &mut ParticleEmitterData,
    id: u16,
    x: f32,
    y: f32,
    z: f32,
    rotation: f32,
    scale: f32,
) -> usize {
    let index = data.particle_count;
    let needed = index + 1;
    if get_particle_emitter_3d_capacity_impl(data) < needed {
        let new_capacity = needed.max(data.particle_count * 2).max(8);
        reserve_particle_emitter_3d_impl(data, new_capacity);
    }
    data.particle_count = needed;
    data.ids[index] = id;
    let tt = index * PARTICLE_TRANSFORM_STRIDE;
    data.transforms[tt] = x;
    data.transforms[tt + 1] = y;
    data.transforms[tt + 2] = rotation;
    data.transforms[tt + 3] = scale;
    data.positions_z[index] = z;
    data.alphas[index] = 1.0;
    let ct = index * PARTICLE_COLOR_STRIDE;
    data.colors[ct] = 1.0;
    data.colors[ct + 1] = 1.0;
    data.colors[ct + 2] = 1.0;
    let vt = index * PARTICLE_VELOCITY_STRIDE_3D;
    data.velocities[vt] = 0.0;
    data.velocities[vt + 1] = 0.0;
    data.velocities[vt + 2] = 0.0;
    return index;
}

pub fn clear_particle_emitter_3d(target: &Ref<ParticleEmitter3D>) {
    let mut guard = target.write().unwrap();
    clear_particle_emitter_3d_impl(&mut guard.data);
}

pub(crate) fn clear_particle_emitter_3d_impl(data: &mut ParticleEmitterData) {
    data.particle_count = 0;
}

pub fn compact_particle_emitter_3d(target: &Ref<ParticleEmitter3D>) {
    let mut guard = target.write().unwrap();
    compact_particle_emitter_3d_impl(&mut guard.data);
}

pub(crate) fn compact_particle_emitter_3d_impl(data: &mut ParticleEmitterData) {
    if data.particle_count == 0 {
        return;
    }
    let mut write = 0;
    for read in 0..data.particle_count {
        if data.ids[read] == PARTICLE_EMITTER_DELETED_ID {
            continue;
        }
        if write != read {
            data.ids[write] = data.ids[read];
            let tt = write * PARTICLE_TRANSFORM_STRIDE;
            let tts = read * PARTICLE_TRANSFORM_STRIDE;
            data.transforms[tt] = data.transforms[tts];
            data.transforms[tt + 1] = data.transforms[tts + 1];
            data.transforms[tt + 2] = data.transforms[tts + 2];
            data.transforms[tt + 3] = data.transforms[tts + 3];
            data.alphas[write] = data.alphas[read];
            let ct = write * PARTICLE_COLOR_STRIDE;
            let cts = read * PARTICLE_COLOR_STRIDE;
            data.colors[ct] = data.colors[cts];
            data.colors[ct + 1] = data.colors[cts + 1];
            data.colors[ct + 2] = data.colors[cts + 2];
            let vt = write * PARTICLE_VELOCITY_STRIDE_3D;
            let vts = read * PARTICLE_VELOCITY_STRIDE_3D;
            data.velocities[vt] = data.velocities[vts];
            data.velocities[vt + 1] = data.velocities[vts + 1];
            data.velocities[vt + 2] = data.velocities[vts + 2];
            data.positions_z[write] = data.positions_z[read];
        }
        write += 1;
    }
    data.particle_count = write;
}

pub fn compute_particle_emitter_3d_local_bounds_aabb(
    out: &mut Aabb,
    source: &Ref<ParticleEmitter3D>,
) {
    let guard = source.read().unwrap();
    compute_particle_emitter_3d_local_bounds_aabb_impl(out, &guard.data);
}

// flight-lint: allow(f64) f32 particle positions widen into the f64 geometry bounds
pub(crate) fn compute_particle_emitter_3d_local_bounds_aabb_impl(
    out: &mut Aabb,
    data: &ParticleEmitterData,
) {
    if data.particle_count == 0 {
        out.min.x = 0.0;
        out.min.y = 0.0;
        out.min.z = 0.0;
        out.max.x = 0.0;
        out.max.y = 0.0;
        out.max.z = 0.0;
        return;
    }
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut min_z = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut max_z = f32::NEG_INFINITY;
    for i in 0..data.particle_count {
        let tt = i * PARTICLE_TRANSFORM_STRIDE;
        let px = data.transforms[tt];
        let py = data.transforms[tt + 1];
        let pz = data.positions_z[i];
        let scale = data.transforms[tt + 3];
        let r = std::f32::consts::FRAC_1_SQRT_2 * scale.abs();
        if px - r < min_x {
            min_x = px - r;
        }
        if py - r < min_y {
            min_y = py - r;
        }
        if pz - r < min_z {
            min_z = pz - r;
        }
        if px + r > max_x {
            max_x = px + r;
        }
        if py + r > max_y {
            max_y = py + r;
        }
        if pz + r > max_z {
            max_z = pz + r;
        }
    }
    // Particle positions are the f32 transform lane; the bounds widen into the f64 Aabb.
    out.min.x = f64::from(min_x);
    out.min.y = f64::from(min_y);
    out.min.z = f64::from(min_z);
    out.max.x = f64::from(max_x);
    out.max.y = f64::from(max_y);
    out.max.z = f64::from(max_z);
}

/// Emits `count` particles at once at (`x`, `y`, `z`), the 3D counterpart of
/// `emit_particle_burst_2d`. `tint`, a packed `0xRRGGBBAA` color (build one with `pack_color` or
/// `pack_opaque_color` from `flight_color`), multiplies each particle's spawn color and alpha.
pub fn emit_particle_burst_3d(
    emitter: &Ref<ParticleEmitter3D>,
    state: &mut ParticleEmitterState,
    config: &ParticleEmitterConfig,
    count: f32,
    x: f32,
    y: f32,
    z: f32,
    tint: Option<u32>,
) -> usize {
    let mut guard = emitter.write().unwrap();
    return emit_particle_burst_3d_impl(&mut guard.data, state, config, count, x, y, z, tint);
}

pub fn get_particle_emitter_3d_capacity(source: &Ref<ParticleEmitter3D>) -> usize {
    let guard = source.read().unwrap();
    return get_particle_emitter_3d_capacity_impl(&guard.data);
}

pub(crate) fn get_particle_emitter_3d_capacity_impl(data: &ParticleEmitterData) -> usize {
    let color_capacity = data.colors.len() / PARTICLE_COLOR_STRIDE;
    let transform_capacity = data.transforms.len() / PARTICLE_TRANSFORM_STRIDE;
    let velocity_capacity = data.velocities.len() / PARTICLE_VELOCITY_STRIDE_3D;
    return data
        .ids
        .len()
        .min(data.alphas.len())
        .min(data.positions_z.len())
        .min(color_capacity)
        .min(transform_capacity)
        .min(velocity_capacity);
}

pub fn get_particle_emitter_3d_particle_alpha(
    source: &Ref<ParticleEmitter3D>,
    index: usize,
) -> f32 {
    let guard = source.read().unwrap();
    return get_particle_emitter_3d_particle_alpha_impl(&guard.data, index);
}

pub(crate) fn get_particle_emitter_3d_particle_alpha_impl(
    data: &ParticleEmitterData,
    index: usize,
) -> f32 {
    if index >= data.particle_count {
        return -1.0;
    }
    return data.alphas[index];
}

pub fn get_particle_emitter_3d_particle_id(source: &Ref<ParticleEmitter3D>, index: usize) -> i32 {
    let guard = source.read().unwrap();
    return get_particle_emitter_3d_particle_id_impl(&guard.data, index);
}

pub(crate) fn get_particle_emitter_3d_particle_id_impl(
    data: &ParticleEmitterData,
    index: usize,
) -> i32 {
    if index >= data.particle_count {
        return -1;
    }
    return data.ids[index] as i32;
}

pub fn get_particle_emitter_3d_particle_velocity(
    out: &mut [f32; 3],
    source: &Ref<ParticleEmitter3D>,
    index: usize,
) -> bool {
    let guard = source.read().unwrap();
    return get_particle_emitter_3d_particle_velocity_impl(out, &guard.data, index);
}

pub(crate) fn get_particle_emitter_3d_particle_velocity_impl(
    out: &mut [f32; 3],
    data: &ParticleEmitterData,
    index: usize,
) -> bool {
    if index >= data.particle_count {
        return false;
    }
    let vt = index * PARTICLE_VELOCITY_STRIDE_3D;
    out[0] = data.velocities[vt];
    out[1] = data.velocities[vt + 1];
    out[2] = data.velocities[vt + 2];
    return true;
}

// flight-lint: allow(f64) helper for f64 view-depth comparison
fn is_depth_greater(a: u32, b: u32, depths: &[f64]) -> bool {
    let ad = depths[a as usize];
    let bd = depths[b as usize];
    return ad > bd || (ad == bd && a > b);
}

pub fn remove_particle_emitter_3d_particle(target: &Ref<ParticleEmitter3D>, index: usize) {
    let mut guard = target.write().unwrap();
    remove_particle_emitter_3d_particle_impl(&mut guard.data, index);
}

pub(crate) fn remove_particle_emitter_3d_particle_impl(
    data: &mut ParticleEmitterData,
    index: usize,
) {
    if data.particle_count == 0 {
        return;
    }
    let last = data.particle_count - 1;
    if index > last {
        return;
    }
    if index < last {
        data.ids[index] = data.ids[last];
        let tt = index * PARTICLE_TRANSFORM_STRIDE;
        let tts = last * PARTICLE_TRANSFORM_STRIDE;
        data.transforms[tt] = data.transforms[tts];
        data.transforms[tt + 1] = data.transforms[tts + 1];
        data.transforms[tt + 2] = data.transforms[tts + 2];
        data.transforms[tt + 3] = data.transforms[tts + 3];
        data.alphas[index] = data.alphas[last];
        let ct = index * PARTICLE_COLOR_STRIDE;
        let cts = last * PARTICLE_COLOR_STRIDE;
        data.colors[ct] = data.colors[cts];
        data.colors[ct + 1] = data.colors[cts + 1];
        data.colors[ct + 2] = data.colors[cts + 2];
        let vt = index * PARTICLE_VELOCITY_STRIDE_3D;
        let vts = last * PARTICLE_VELOCITY_STRIDE_3D;
        data.velocities[vt] = data.velocities[vts];
        data.velocities[vt + 1] = data.velocities[vts + 1];
        data.velocities[vt + 2] = data.velocities[vts + 2];
        data.positions_z[index] = data.positions_z[last];
    }
    data.particle_count = last;
}

pub fn reserve_particle_emitter_3d(target: &Ref<ParticleEmitter3D>, capacity: usize) {
    let mut guard = target.write().unwrap();
    reserve_particle_emitter_3d_impl(&mut guard.data, capacity);
}

pub(crate) fn reserve_particle_emitter_3d_impl(data: &mut ParticleEmitterData, capacity: usize) {
    if get_particle_emitter_3d_capacity_impl(data) >= capacity {
        return;
    }
    data.alphas.resize(capacity, 0.0);
    data.colors.resize(capacity * PARTICLE_COLOR_STRIDE, 0.0);
    data.ids.resize(capacity, 0);
    data.positions_z.resize(capacity, 0.0);
    data.transforms
        .resize(capacity * PARTICLE_TRANSFORM_STRIDE, 0.0);
    data.velocities
        .resize(capacity * PARTICLE_VELOCITY_STRIDE_3D, 0.0);
}

pub fn set_particle_emitter_3d_particle(
    target: &Ref<ParticleEmitter3D>,
    index: usize,
    id: u16,
    x: f32,
    y: f32,
    z: f32,
    rotation: f32,
    scale: f32,
) {
    let mut guard = target.write().unwrap();
    set_particle_emitter_3d_particle_impl(&mut guard.data, index, id, x, y, z, rotation, scale);
}

pub fn set_particle_emitter_3d_particle_alpha(
    target: &Ref<ParticleEmitter3D>,
    index: usize,
    alpha: f32,
) {
    let mut guard = target.write().unwrap();
    set_particle_emitter_3d_particle_alpha_impl(&mut guard.data, index, alpha);
}

pub(crate) fn set_particle_emitter_3d_particle_alpha_impl(
    data: &mut ParticleEmitterData,
    index: usize,
    alpha: f32,
) {
    if index >= data.particle_count {
        return;
    }
    data.alphas[index] = alpha;
}

pub fn set_particle_emitter_3d_particle_color(
    target: &Ref<ParticleEmitter3D>,
    index: usize,
    r: f32,
    g: f32,
    b: f32,
) {
    let mut guard = target.write().unwrap();
    set_particle_emitter_3d_particle_color_impl(&mut guard.data, index, r, g, b);
}

pub(crate) fn set_particle_emitter_3d_particle_color_impl(
    data: &mut ParticleEmitterData,
    index: usize,
    r: f32,
    g: f32,
    b: f32,
) {
    if index >= data.particle_count {
        return;
    }
    let ct = index * PARTICLE_COLOR_STRIDE;
    data.colors[ct] = r;
    data.colors[ct + 1] = g;
    data.colors[ct + 2] = b;
}

pub(crate) fn set_particle_emitter_3d_particle_impl(
    data: &mut ParticleEmitterData,
    index: usize,
    id: u16,
    x: f32,
    y: f32,
    z: f32,
    rotation: f32,
    scale: f32,
) {
    if index >= data.particle_count {
        return;
    }
    data.ids[index] = id;
    let tt = index * PARTICLE_TRANSFORM_STRIDE;
    data.transforms[tt] = x;
    data.transforms[tt + 1] = y;
    data.transforms[tt + 2] = rotation;
    data.transforms[tt + 3] = scale;
    data.positions_z[index] = z;
}

pub fn set_particle_emitter_3d_particle_velocity(
    target: &Ref<ParticleEmitter3D>,
    index: usize,
    vx: f32,
    vy: f32,
    vz: f32,
) {
    let mut guard = target.write().unwrap();
    set_particle_emitter_3d_particle_velocity_impl(&mut guard.data, index, vx, vy, vz);
}

pub(crate) fn set_particle_emitter_3d_particle_velocity_impl(
    data: &mut ParticleEmitterData,
    index: usize,
    vx: f32,
    vy: f32,
    vz: f32,
) {
    if index >= data.particle_count {
        return;
    }
    let vt = index * PARTICLE_VELOCITY_STRIDE_3D;
    data.velocities[vt] = vx;
    data.velocities[vt + 1] = vy;
    data.velocities[vt + 2] = vz;
}

// flight-lint: allow(f64) helper for f64 view-depth heap sort
fn sift_max_heap(indices: &mut [u32], depths: &[f64], start: usize, count: usize) {
    let mut root = start;
    loop {
        let mut child = 2 * root + 1;
        if child >= count {
            break;
        }
        if child + 1 < count && is_depth_greater(indices[child + 1], indices[child], depths) {
            child += 1;
        }
        if is_depth_greater(indices[child], indices[root], depths) {
            indices.swap(root, child);
            root = child;
        } else {
            break;
        }
    }
}

// flight-lint: allow(conform-extra) D16: Rust convenience wrapper; TS only has indices-based sort
// flight-lint: allow(f64) camera view matrices are f64; f32 particle positions widen for the depth key
pub fn sort_particle_emitter_3d_by_view_depth(
    emitter: &Ref<ParticleEmitter3D>,
    view_matrix: &[f64; 16],
) {
    let mut guard = emitter.write().unwrap();
    sort_particle_emitter_3d_by_view_depth_impl(&mut guard.data, view_matrix);
}

// flight-lint: allow(conform-extra) D16: Rust convenience wrapper; TS only has indices-based sort
// flight-lint: allow(f64) camera view matrices are f64; f32 particle positions widen for the depth key
pub(crate) fn sort_particle_emitter_3d_by_view_depth_impl(
    data: &mut ParticleEmitterData,
    view_matrix: &[f64; 16],
) {
    let count = data.particle_count;
    if count <= 1 {
        return;
    }
    let m02 = view_matrix[2];
    let m12 = view_matrix[6];
    let m22 = view_matrix[10];

    let mut indices: Vec<usize> = (0..count).collect();
    indices.sort_by(|&a, &b| {
        let ta = a * PARTICLE_TRANSFORM_STRIDE;
        let tb = b * PARTICLE_TRANSFORM_STRIDE;
        let depth_a = f64::from(data.transforms[ta]) * m02
            + f64::from(data.transforms[ta + 1]) * m12
            + f64::from(data.positions_z[a]) * m22;
        let depth_b = f64::from(data.transforms[tb]) * m02
            + f64::from(data.transforms[tb + 1]) * m12
            + f64::from(data.positions_z[b]) * m22;
        depth_a
            .partial_cmp(&depth_b)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let old_ids = data.ids[..count].to_vec();
    let old_transforms = data.transforms[..count * PARTICLE_TRANSFORM_STRIDE].to_vec();
    let old_alphas = data.alphas[..count].to_vec();
    let old_colors = data.colors[..count * PARTICLE_COLOR_STRIDE].to_vec();
    let old_velocities = data.velocities[..count * PARTICLE_VELOCITY_STRIDE_3D].to_vec();
    let old_positions_z = data.positions_z[..count].to_vec();

    for (dst, &src) in indices.iter().enumerate() {
        data.ids[dst] = old_ids[src];
        let dtt = dst * PARTICLE_TRANSFORM_STRIDE;
        let stt = src * PARTICLE_TRANSFORM_STRIDE;
        data.transforms[dtt] = old_transforms[stt];
        data.transforms[dtt + 1] = old_transforms[stt + 1];
        data.transforms[dtt + 2] = old_transforms[stt + 2];
        data.transforms[dtt + 3] = old_transforms[stt + 3];
        data.alphas[dst] = old_alphas[src];
        let dct = dst * PARTICLE_COLOR_STRIDE;
        let sct = src * PARTICLE_COLOR_STRIDE;
        data.colors[dct] = old_colors[sct];
        data.colors[dct + 1] = old_colors[sct + 1];
        data.colors[dct + 2] = old_colors[sct + 2];
        let dvt = dst * PARTICLE_VELOCITY_STRIDE_3D;
        let svt = src * PARTICLE_VELOCITY_STRIDE_3D;
        data.velocities[dvt] = old_velocities[svt];
        data.velocities[dvt + 1] = old_velocities[svt + 1];
        data.velocities[dvt + 2] = old_velocities[svt + 2];
        data.positions_z[dst] = old_positions_z[src];
    }
}

// flight-lint: allow(f64) TS uses JS number (f64) for view-depth accumulation to avoid f32 precision loss
pub fn sort_particle_emitter_3d_indices_by_view_depth(
    out_indices: &mut [u32],
    out_view_depths: &mut [f64],
    source: &Ref<ParticleEmitter3D>,
    position_to_view: &[f64; 16],
) -> bool {
    let guard = source.read().unwrap();
    return sort_particle_emitter_3d_indices_by_view_depth_impl(
        out_indices,
        out_view_depths,
        &guard.data,
        position_to_view,
    );
}

// flight-lint: allow(f64) TS uses JS number (f64) for view-depth accumulation to avoid f32 precision loss
pub(crate) fn sort_particle_emitter_3d_indices_by_view_depth_impl(
    out_indices: &mut [u32],
    out_view_depths: &mut [f64],
    data: &ParticleEmitterData,
    position_to_view: &[f64; 16],
) -> bool {
    let count = data.particle_count;
    if get_particle_emitter_3d_capacity_impl(data) < count
        || out_indices.len() < count
        || out_view_depths.len() < count
    {
        return false;
    }

    let transforms = &data.transforms;
    let positions_z = &data.positions_z;
    for index in 0..count {
        let tt = index * PARTICLE_TRANSFORM_STRIDE;
        let x = transforms[tt] as f64;
        let y = transforms[tt + 1] as f64;
        let z = positions_z[index] as f64;
        out_indices[index] = index as u32;
        out_view_depths[index] = position_to_view[2] * x
            + position_to_view[6] * y
            + position_to_view[10] * z
            + position_to_view[14];
    }

    let n = count;
    for start in (0..n / 2).rev() {
        sift_max_heap(out_indices, out_view_depths, start, n);
    }
    for end in (1..n).rev() {
        out_indices.swap(0, end);
        sift_max_heap(out_indices, out_view_depths, 0, end);
    }
    return true;
}
