//! flight-compiler: target-native

//! Leasing and recycling render textures on the canvas backend.

// flight-lint: allow-file(contract-vocabulary) D17 pooled render textures are shared entity handles leased through draw callbacks over the host canvas capability

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{Arc, RwLock};

use flight_entity::{EntityRuntimeSlot, Ref, get_entity_id};
use flight_render::{
    CreateRenderTextureOptions, RenderTarget, RenderTargetDescriptor, RenderTexture,
    create_render_texture,
};
use flight_surface::HostCanvasCapability;
use flight_texture::{
    RenderTargetColorSpace, TextureColorSpace, TextureSource, TextureUvTransform,
    reset_texture_uv_transform,
};

use crate::canvas_render_target::destroy_canvas_texture_render_target;
use crate::canvas_render_texture::{
    destroy_canvas_render_texture, invalidate_canvas_render_texture,
};
use crate::types::{
    CanvasRenderState, CanvasRenderTargetPool, CanvasRenderTexturePool, CanvasRenderTextureStatus,
};

/// An empty pool whose effect scratch targets borrow surfaces from `canvas_host` (TS
/// `createCanvasRenderTexturePool`).
pub fn create_canvas_render_texture_pool(
    canvas_host: &HostCanvasCapability,
) -> CanvasRenderTexturePool {
    return CanvasRenderTexturePool {
        runtime: EntityRuntimeSlot::default(),
        destroyed: false,
        effect_targets: CanvasRenderTargetPool {
            runtime: EntityRuntimeSlot::default(),
            canvas_host: canvas_host.clone(),
            free: Vec::new(),
            in_use: Vec::new(),
        },
        free: Vec::new(),
        leased: Vec::new(),
        owner: None,
    };
}

/// Leases a render texture at `descriptor` from `pool`, reusing a released one when there is one
/// (TS `acquireCanvasRenderTexture`). Its UV transform resets, its color space follows the
/// descriptor (sRGB by default), and its target is unrendered until drawn.
pub fn acquire_canvas_render_texture(
    state: &CanvasRenderState,
    pool: &mut CanvasRenderTexturePool,
    descriptor: &RenderTargetDescriptor,
) -> Ref<RenderTexture> {
    assert_usable_canvas_render_texture_pool(state, pool);
    let leased = pool.free.pop().unwrap_or_else(|| {
        Arc::new(RwLock::new(create_render_texture(
            &CreateRenderTextureOptions {
                color_attachments: descriptor.color_attachments,
                color_formats: descriptor.color_formats.clone(),
                color_space: Some(get_canvas_texture_color_space(descriptor.color_space)),
                depth: descriptor.depth,
                flip_x: None,
                flip_y: None,
                format: descriptor.format,
                height: descriptor.height.max(0.0) as u32,
                sample_count: descriptor.sample_count,
                sampler: None,
                uv_offset: None,
                uv_rotation: None,
                uv_scale: None,
                width: descriptor.width.max(0.0) as u32,
            },
        )))
    });
    let mut render_texture = leased.write().unwrap();
    apply_canvas_render_target_descriptor(&mut render_texture, descriptor);
    reset_texture_uv_transform(&mut *render_texture);
    render_texture.texture_fields_mut().color_space =
        get_canvas_texture_color_space(descriptor.color_space);
    invalidate_canvas_render_texture(state, &*render_texture, None);
    drop(render_texture);
    pool.leased.push(leased.clone());
    return leased;
}

fn apply_canvas_render_target_descriptor(
    render_texture: &mut RenderTexture,
    descriptor: &RenderTargetDescriptor,
) {
    let Some(source) = render_texture.source.as_ref() else {
        flight_entity::throw_type_error("RenderTexture has no source");
    };
    let mut source = source.write().unwrap();
    let Some(target) = (&mut *source as &mut dyn Any).downcast_mut::<RenderTarget>() else {
        flight_entity::throw_type_error("RenderTexture source is not a RenderTarget");
    };
    target.width = descriptor.width.max(0.0) as u32;
    target.height = descriptor.height.max(0.0) as u32;
    target.format = descriptor.format;
    target.color_attachments = descriptor.color_attachments;
    target.color_formats.clone_from(&descriptor.color_formats);
    target.sample_count = descriptor.sample_count;
    target.depth = descriptor.depth;
    target.color_space = descriptor
        .color_space
        .unwrap_or(RenderTargetColorSpace::Srgb);
    target.texture_source_fields_mut().version =
        target.texture_source_fields().version.wrapping_add(1);
}

// The first state to use a pool owns it; another state using it is a programmer error.
fn assert_canvas_render_texture_pool_owner(
    state: &CanvasRenderState,
    pool: &mut CanvasRenderTexturePool,
) {
    let id = get_entity_id(state);
    match pool.owner {
        None => pool.owner = Some(id),
        Some(owner) if owner != id => {
            flight_entity::throw_error("CanvasRenderTexturePool cannot cross screen render states");
        }
        Some(_) => {}
    }
}

fn assert_usable_canvas_render_texture_pool(
    state: &CanvasRenderState,
    pool: &mut CanvasRenderTexturePool,
) {
    if pool.destroyed {
        flight_entity::throw_error("CanvasRenderTexturePool has been destroyed");
    }
    assert_canvas_render_texture_pool_owner(state, pool);
}

/// Destroys every free and leased texture's target and every effect scratch target, then makes
/// the pool permanently unusable (TS `destroyCanvasRenderTexturePool`). A second call does nothing.
pub fn destroy_canvas_render_texture_pool(
    state: &CanvasRenderState,
    pool: &mut CanvasRenderTexturePool,
) {
    if pool.destroyed {
        return;
    }
    assert_canvas_render_texture_pool_owner(state, pool);
    for texture in pool.free.drain(..).chain(pool.leased.drain(..)) {
        destroy_canvas_render_texture(state, &*texture.read().unwrap());
    }
    let effect_targets = &mut pool.effect_targets;
    for target in effect_targets
        .free
        .drain(..)
        .chain(effect_targets.in_use.drain(..))
    {
        destroy_canvas_texture_render_target(&mut target.write().unwrap());
    }
    pool.owner = None;
    pool.destroyed = true;
}

fn get_canvas_texture_color_space(
    color_space: Option<RenderTargetColorSpace>,
) -> TextureColorSpace {
    return match color_space.unwrap_or(RenderTargetColorSpace::Srgb) {
        RenderTargetColorSpace::Linear => TextureColorSpace::Linear,
        RenderTargetColorSpace::Srgb => TextureColorSpace::Srgb,
    };
}

/// Returns a leased texture to `pool` and marks its target released (TS
/// `releaseCanvasRenderTexture`). A texture not leased from this pool is a programmer error and
/// throws.
pub fn release_canvas_render_texture(
    state: &CanvasRenderState,
    pool: &mut CanvasRenderTexturePool,
    render_texture: &Ref<RenderTexture>,
) {
    assert_usable_canvas_render_texture_pool(state, pool);
    let Some(index) = pool
        .leased
        .iter()
        .position(|leased| Arc::ptr_eq(leased, render_texture))
    else {
        flight_entity::throw_error(
            "releaseCanvasRenderTexture: texture is not leased from this pool",
        );
    };
    pool.leased.swap_remove(index);
    invalidate_canvas_render_texture(
        state,
        &*render_texture.read().unwrap(),
        Some(CanvasRenderTextureStatus::Released),
    );
    pool.free.push(render_texture.clone());
}

/// Leases one texture per descriptor, runs `callback` with them, and releases every one still
/// leased afterwards, in reverse, even when the callback throws (TS `withCanvasRenderTextures`).
pub fn with_canvas_render_textures<T>(
    state: &CanvasRenderState,
    pool: &mut CanvasRenderTexturePool,
    descriptors: &[RenderTargetDescriptor],
    callback: impl FnOnce(&[Ref<RenderTexture>]) -> T,
) -> T {
    let mut textures = Vec::with_capacity(descriptors.len());
    let result = catch_unwind(AssertUnwindSafe(|| {
        for descriptor in descriptors {
            textures.push(acquire_canvas_render_texture(state, pool, descriptor));
        }
        return callback(&textures);
    }));
    for texture in textures.iter().rev() {
        if pool
            .leased
            .iter()
            .any(|leased| Arc::ptr_eq(leased, texture))
        {
            release_canvas_render_texture(state, pool, texture);
        }
    }
    return result.unwrap_or_else(|payload| resume_unwind(payload));
}
