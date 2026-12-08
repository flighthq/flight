//! flight-compiler: target-native

//! Render textures on the canvas backend: each texture's pixels live in a hidden offscreen target
//! the state owns, written by a pass and read back as an image a context draws.

// flight-lint: allow-file(contract-vocabulary) D17 render textures are read through the open texture trait, hand out host image handles and take draw callbacks
// flight-lint: allow-file(f64) D1: target extents are the TS Number device-pixel lane HostCanvasCapability carries

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Arc;

use flight_entity::{Ref, get_entity_id};
use flight_host::HostImageSource;
use flight_render::{RenderTarget, RenderTargetClear, RenderTexture};
use flight_surface::get_surface_handle;
use flight_texture::{TextureDimension, TextureUvTransform, TextureVariant};

use crate::canvas_render_pass::{begin_canvas_render_pass, end_canvas_render_pass};
use crate::canvas_render_surface::get_canvas_host;
use crate::canvas_render_target::{
    create_canvas_texture_render_target, destroy_canvas_texture_render_target,
    resize_canvas_texture_render_target,
};
use crate::canvas_texture_resolver::lock_canvas_texture_resolver;
use crate::types::{
    CanvasRenderPass, CanvasRenderState, CanvasRenderTarget, CanvasRenderTextureEntry,
    CanvasRenderTextureExplanation, CanvasRenderTextureStatus, CanvasRenderTextures,
};

/// The image a populated render texture's target holds, without copying pixels (TS
/// `bindCanvasRenderTexture`); `None` unless the texture is ready.
pub fn bind_canvas_render_texture(
    state: &CanvasRenderState,
    render_texture: &dyn TextureVariant,
) -> Option<Arc<HostImageSource>> {
    return get_canvas_render_texture_image(&state.canvas_runtime.render_textures, render_texture);
}

/// Returns a render texture's target surface to the host and forgets it (TS
/// `destroyCanvasRenderTexture`).
pub fn destroy_canvas_render_texture(
    state: &CanvasRenderState,
    render_texture: &dyn TextureVariant,
) {
    let Some(id) = get_canvas_render_texture_source_id(render_texture) else {
        return;
    };
    let entry = lock_canvas_texture_resolver(&state.canvas_runtime.render_textures).remove(&id);
    if let Some(entry) = entry {
        destroy_canvas_texture_render_target(&mut entry.target.write().unwrap());
    }
}

// Returns every render texture target's surface to the host; the state is being destroyed.
pub(crate) fn destroy_canvas_render_textures(state: &CanvasRenderState) {
    let entries = std::mem::take(&mut *lock_canvas_texture_resolver(
        &state.canvas_runtime.render_textures,
    ));
    for entry in entries.into_values() {
        destroy_canvas_texture_render_target(&mut entry.target.write().unwrap());
    }
}

// The texture's target at the texture's extent, with the status it held before this write.
fn ensure_canvas_render_texture_entry(
    state: &CanvasRenderState,
    render_texture: &RenderTexture,
) -> (u64, Ref<CanvasRenderTarget>, CanvasRenderTextureStatus) {
    let Some(id) = get_canvas_render_texture_source_id(render_texture) else {
        flight_entity::throw_type_error("RenderTexture has no RenderTarget source");
    };
    let (width, height) = get_canvas_render_texture_extent(render_texture).unwrap_or((0, 0));
    let existing = lock_canvas_texture_resolver(&state.canvas_runtime.render_textures)
        .get(&id)
        .cloned();
    if let Some(entry) = existing {
        resize_canvas_texture_render_target(
            &mut entry.target.write().unwrap(),
            f64::from(width),
            f64::from(height),
        );
        return (id, entry.target, entry.status);
    }
    let target = create_canvas_texture_render_target(
        get_canvas_host(state),
        f64::from(width),
        f64::from(height),
    );
    lock_canvas_texture_resolver(&state.canvas_runtime.render_textures).insert(
        id,
        CanvasRenderTextureEntry {
            status: CanvasRenderTextureStatus::Unrendered,
            target: target.clone(),
        },
    );
    return (id, target, CanvasRenderTextureStatus::Unrendered);
}

/// What a render texture's target holds (TS `explainCanvasRenderTexture`): its extent and status,
/// or the texture's own extent and `Unrendered` when it has no target.
pub fn explain_canvas_render_texture(
    state: &CanvasRenderState,
    render_texture: &dyn TextureVariant,
) -> CanvasRenderTextureExplanation {
    if let Some(entry) = get_canvas_render_texture_entry(state, render_texture) {
        let target = entry.target.read().unwrap();
        return CanvasRenderTextureExplanation {
            height: target.height,
            status: entry.status,
            width: target.width,
        };
    }
    let (width, height) = get_canvas_render_texture_extent(render_texture).unwrap_or((0, 0));
    return CanvasRenderTextureExplanation {
        height,
        status: CanvasRenderTextureStatus::Unrendered,
        width,
    };
}

fn get_canvas_render_texture_entry(
    state: &CanvasRenderState,
    render_texture: &dyn TextureVariant,
) -> Option<CanvasRenderTextureEntry> {
    let id = get_canvas_render_texture_source_id(render_texture)?;
    return lock_canvas_texture_resolver(&state.canvas_runtime.render_textures)
        .get(&id)
        .cloned();
}

fn get_canvas_render_texture_extent(render_texture: &dyn TextureVariant) -> Option<(u32, u32)> {
    if render_texture.dimension() != TextureDimension::Texture2D {
        return None;
    }
    let source = render_texture.source_2d()?.as_ref()?.clone();
    let source = source.read().unwrap();
    let target = (&*source as &dyn Any).downcast_ref::<RenderTarget>()?;
    return Some((target.width, target.height));
}

// The image a ready render texture's target holds, read from the shared table so the
// render-texture resolver can bind without the state.
pub(crate) fn get_canvas_render_texture_image(
    render_textures: &CanvasRenderTextures,
    render_texture: &dyn TextureVariant,
) -> Option<Arc<HostImageSource>> {
    let id = get_canvas_render_texture_source_id(render_texture)?;
    let entry = lock_canvas_texture_resolver(render_textures)
        .get(&id)
        .cloned()?;
    if entry.status != CanvasRenderTextureStatus::Ready {
        return None;
    }
    let target = entry.target.read().unwrap();
    let handle = get_surface_handle(&*target.surface.read().unwrap())?;
    return Some(Arc::new(HostImageSource {
        provider: handle.provider,
        handle: handle.handle,
    }));
}

// A render texture is keyed by the identity of its render target source, which every handle on
// the same pixels shares.
fn get_canvas_render_texture_source_id(render_texture: &dyn TextureVariant) -> Option<u64> {
    if render_texture.dimension() != TextureDimension::Texture2D {
        return None;
    }
    let source = render_texture.source_2d()?.as_ref()?.clone();
    let source = source.read().unwrap();
    let target = (&*source as &dyn Any).downcast_ref::<RenderTarget>()?;
    return Some(get_entity_id(target));
}

/// A ready render texture's hidden target (TS `getCanvasRenderTextureTarget`), which effect
/// recipes read; `None` unless the texture is ready.
pub fn get_canvas_render_texture_target(
    state: &CanvasRenderState,
    render_texture: &dyn TextureVariant,
) -> Option<Ref<CanvasRenderTarget>> {
    let entry = get_canvas_render_texture_entry(state, render_texture)?;
    return (entry.status == CanvasRenderTextureStatus::Ready).then_some(entry.target);
}

/// Marks a render texture's target `status`, `Unrendered` by default (TS
/// `invalidateCanvasRenderTexture`). A texture with no target is left alone.
pub fn invalidate_canvas_render_texture(
    state: &CanvasRenderState,
    render_texture: &dyn TextureVariant,
    status: Option<CanvasRenderTextureStatus>,
) {
    let Some(id) = get_canvas_render_texture_source_id(render_texture) else {
        return;
    };
    let mut textures = lock_canvas_texture_resolver(&state.canvas_runtime.render_textures);
    if let Some(entry) = textures.get_mut(&id) {
        entry.status = status.unwrap_or(CanvasRenderTextureStatus::Unrendered);
    }
}

/// Whether a render texture's target holds completed content (TS `isCanvasRenderTextureReady`).
pub fn is_canvas_render_texture_ready(
    state: &CanvasRenderState,
    render_texture: &dyn TextureVariant,
) -> bool {
    return get_canvas_render_texture_entry(state, render_texture)
        .is_some_and(|entry| entry.status == CanvasRenderTextureStatus::Ready);
}

/// Clears a render texture's hidden target to transparent and draws `callback` into it through a
/// pass on `state` (TS `renderIntoCanvasRenderTexture`). The enclosing pass is restored even when
/// the callback throws.
pub fn render_into_canvas_render_texture<T>(
    state: &mut CanvasRenderState,
    render_texture: &mut RenderTexture,
    callback: impl FnOnce(&mut CanvasRenderState, &CanvasRenderPass) -> T,
) -> T {
    return write_canvas_render_texture_target(state, render_texture, |state, target| {
        let clear = RenderTargetClear {
            color: Some([0.0, 0.0, 0.0, 0.0]),
            colors: None,
            depth: None,
            stencil: None,
        };
        let pass = begin_canvas_render_pass(state, target, Some(&clear));
        let result = catch_unwind(AssertUnwindSafe(|| callback(state, &pass)));
        end_canvas_render_pass(state, pass);
        return result.unwrap_or_else(|payload| resume_unwind(payload));
    });
}

fn set_canvas_render_texture_status(
    state: &CanvasRenderState,
    id: u64,
    status: CanvasRenderTextureStatus,
) {
    if let Some(entry) =
        lock_canvas_texture_resolver(&state.canvas_runtime.render_textures).get_mut(&id)
    {
        entry.status = status;
    }
}

/// Hands `callback` a render texture's hidden target, created at the texture's extent through the
/// state's canvas host or resized to it (TS `writeCanvasRenderTextureTarget`). Success marks it
/// ready and bumps the texture's version; a throw leaves it unrendered, or still writing when an
/// outer write holds it.
pub fn write_canvas_render_texture_target<T>(
    state: &mut CanvasRenderState,
    render_texture: &mut RenderTexture,
    callback: impl FnOnce(&mut CanvasRenderState, &Ref<CanvasRenderTarget>) -> T,
) -> T {
    let (id, target, previous) = ensure_canvas_render_texture_entry(state, render_texture);
    set_canvas_render_texture_status(state, id, CanvasRenderTextureStatus::Writing);
    let result = catch_unwind(AssertUnwindSafe(|| callback(state, &target)));
    match result {
        Ok(value) => {
            set_canvas_render_texture_status(state, id, CanvasRenderTextureStatus::Ready);
            let fields = render_texture.texture_fields_mut();
            fields.version = fields.version.wrapping_add(1);
            return value;
        }
        Err(payload) => {
            let status = if previous == CanvasRenderTextureStatus::Writing {
                CanvasRenderTextureStatus::Writing
            } else {
                CanvasRenderTextureStatus::Unrendered
            };
            set_canvas_render_texture_status(state, id, status);
            resume_unwind(payload);
        }
    }
}
