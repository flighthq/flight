//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over render-wgpu state
//! The canvas-only shape strategy (TS `wgpuRasterShapeRenderer.ts`): the shape's whole command
//! stream replays into an offscreen 2D canvas through the registered rasterizer, and the result
//! draws as one textured quad. Mirrors scene2d-gl's raster shape renderer.

use flight_geometry::{create_matrix, create_rectangle, create_vector2};
use flight_node::{Node, get_node_local_bounds_rectangle, get_node_local_content_revision};
use flight_render::{
    BatchFormat, NodeRenderer, RenderProxy2D, RenderRegistryTable, RenderState,
    create_canvas_host_surface, destroy_canvas_host_surface, emit_render_registry_miss,
};
use flight_render_wgpu::{
    WgpuRenderState, bind_wgpu_image_resource_texture, get_wgpu_render_state_native_device,
    get_wgpu_render_state_runtime, get_wgpu_render_state_runtime_mut,
};
use flight_scene2d::{
    RasterScaleMode, compute_raster_origin, compute_raster_pixel_scale, compute_raster_rectangle,
};
use flight_shape::Shape;
use flight_shape::contract::SHAPE_KIND;

use crate::scene2d_wgpu_runtime::{ensure_scene2d_wgpu_runtime, invalidate_wgpu_surface_image};
use crate::wgpu_mesh_shape_renderer::get_wgpu_shape_commands;
use crate::wgpu_quad_batch_writer::{
    QUAD_BATCH_INSTANCE_FLOATS, ensure_wgpu_quad_batch_resources,
    get_wgpu_render_proxy_color_adjustment, pack_wgpu_quad_batch_material_instance,
    prepare_wgpu_quad_batch_write, record_wgpu_quad_batch_color_scale_bias,
    resolve_wgpu_render_proxy_material_renderer, write_wgpu_quad_batch_instance,
};
use crate::wgpu_shape_data::{
    acquire_wgpu_shape_raster_surface, create_wgpu_shape_data, create_wgpu_surface_image,
    destroy_wgpu_shape_data, get_wgpu_shape_data, retire_wgpu_premultiplied_image_texture,
};
use crate::wgpu_shape_rasterizer::get_wgpu_shape_rasterizer;

/// The canvas-only shape strategy (TS `wgpuRasterShapeRenderer`): every shape rasterizes through
/// the registered rasterizer, so the full canvas command vocabulary must be registered.
pub static WGPU_RASTER_SHAPE_RENDERER: NodeRenderer<WgpuRenderState> = NodeRenderer {
    format: Some(BatchFormat::Quad),
    create_data: create_wgpu_shape_data,
    destroy_data: Some(destroy_wgpu_shape_data),
    is_dirty: None,
    submit: draw_wgpu_raster_shape,
};

/// Replays the shape's whole command stream into an offscreen 2D canvas and draws the result as
/// one textured quad (TS `drawWgpuRasterShape`). The surface is sized in device pixels with the
/// replay pre-scaled to match; the quad stays in local units and samples the whole texture.
// flight-lint: allow(f64) 2D geometry, logical sizes and the device pixel ratio are f64 CPU values (Task Q); they narrow once into f32 WGPU uniforms, instance floats, scissor and the f32 canvas-host and text-layout lanes
pub fn draw_wgpu_raster_shape(
    state: &mut WgpuRenderState,
    render_proxy: &RenderProxy2D<WgpuRenderState>,
) {
    if get_wgpu_render_state_runtime(state).render_pass.is_none() {
        return;
    }

    let (commands, version, (raster_scale_mode, raster_scale)) = {
        let source = render_proxy.source.read().unwrap();
        let Some(commands) = get_wgpu_shape_commands(&*source) else {
            return;
        };
        (
            commands.to_vec(),
            get_node_local_content_revision(&*source) as i64,
            get_wgpu_shape_raster_scale(&*source),
        )
    };
    if commands.is_empty() || render_proxy.renderer_data.is_none() {
        return;
    }

    let Some(rasterizer) = get_wgpu_shape_rasterizer(state) else {
        emit_render_registry_miss(
            state,
            RenderRegistryTable::ShapeRasterizer,
            SHAPE_KIND.to_string(),
        );
        return;
    };

    let Some(material_renderer) = resolve_wgpu_render_proxy_material_renderer(state, render_proxy)
    else {
        return;
    };

    let renderer_data = render_proxy.renderer_data.clone().unwrap();
    let mut guard = renderer_data.write().unwrap();
    let Some(shape_data) = get_wgpu_shape_data(&mut *guard) else {
        return;
    };
    let bounds = get_node_local_bounds_rectangle(&render_proxy.source);
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }

    // The raster is sized at the scale the shape asks for (the display's pixel ratio, a fixed scale, or
    // its on-screen scale on each axis, capped to the device's largest texture) over its bounds grown
    // outward to whole raster pixels, so the raster holds exactly w * ratio_x by h * ratio_y pixels and
    // the quad covers exactly that rectangle: each texel lands on one pixel cell, unstretched.
    let display_pixel_ratio = state.render_state().pixel_ratio;
    let max_texture_dimension = f64::from(
        get_wgpu_render_state_native_device(state)
            .device
            .limits()
            .max_texture_dimension_2d,
    );
    let mut scale = create_vector2(0.0, 0.0);
    compute_raster_pixel_scale(
        &mut scale,
        raster_scale_mode,
        raster_scale,
        &render_proxy.transform_2d,
        display_pixel_ratio,
        &bounds,
        max_texture_dimension,
    );
    let (ratio_x, ratio_y) = (scale.x, scale.y);
    let mut raster = create_rectangle(0.0, 0.0, 0.0, 0.0);
    compute_raster_rectangle(&mut raster, &bounds, ratio_x, ratio_y);
    let w = raster.width;
    let h = raster.height;
    let pw = (w * ratio_x).round();
    let ph = (h * ratio_y).round();
    let (Some(canvas_host), Some(image_host)) =
        (state.canvas_host.clone(), state.image_host.clone())
    else {
        return;
    };
    let Some(mut surface) = acquire_wgpu_shape_raster_surface(
        &mut ensure_scene2d_wgpu_runtime(state).canvas_host_surfaces,
        &canvas_host,
        &image_host,
        shape_data,
    ) else {
        return;
    };
    if version != shape_data.last_content_id
        || w != shape_data.last_w
        || h != shape_data.last_h
        || ratio_x != shape_data.last_pixel_ratio_x
        || ratio_y != shape_data.last_pixel_ratio_y
    {
        // The backing only grows, each side to the largest raster it has had to hold.
        if pw > shape_data.alloc_w || ph > shape_data.alloc_h {
            let alloc_w = pw.max(shape_data.alloc_w);
            let alloc_h = ph.max(shape_data.alloc_h);
            // Retired, not destroyed: a quad queued earlier this frame may still sample it.
            if let Some(image) = &shape_data.image {
                retire_wgpu_premultiplied_image_texture(state, image);
            }
            let surfaces = &mut ensure_scene2d_wgpu_runtime(state).canvas_host_surfaces;
            destroy_canvas_host_surface(surfaces, &surface);
            let Some(new_surface) =
                create_canvas_host_surface(surfaces, &canvas_host, alloc_w, alloc_h)
            else {
                shape_data.surface = None;
                shape_data.image = None;
                shape_data.alloc_w = 0.0;
                shape_data.alloc_h = 0.0;
                return;
            };
            shape_data.surface = Some(new_surface.clone());
            shape_data.image = create_wgpu_surface_image(&image_host, &new_surface);
            shape_data.alloc_w = alloc_w;
            shape_data.alloc_h = alloc_h;
            surface = new_surface;
        }
        let context_handle = surface.read().unwrap().context.clone();
        let context = context_handle.handle.clone();
        // A raster smaller than the backing must not leave an earlier, larger one around it.
        context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        context.clear_rect(0.0, 0.0, shape_data.alloc_w, shape_data.alloc_h);
        context.set_transform(
            ratio_x,
            0.0,
            0.0,
            ratio_y,
            -raster.x * ratio_x,
            -raster.y * ratio_y,
        );
        rasterizer(&context_handle, &commands, state);
        context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        if let Some(image) = &shape_data.image {
            invalidate_wgpu_surface_image(state, image);
        }
        shape_data.last_content_id = version;
        shape_data.last_pixel_ratio_x = ratio_x;
        shape_data.last_pixel_ratio_y = ratio_y;
        shape_data.last_w = w;
        shape_data.last_h = h;
    }
    // The raster occupies the backing's top-left pw by ph pixels.
    let u1 = if shape_data.alloc_w > 0.0 {
        (pw / shape_data.alloc_w) as f32
    } else {
        1.0
    };
    let v1 = if shape_data.alloc_h > 0.0 {
        (ph / shape_data.alloc_h) as f32
    } else {
        1.0
    };

    ensure_wgpu_quad_batch_resources(state);

    let t = &render_proxy.transform_2d;
    let mut origin = create_vector2(0.0, 0.0);
    compute_raster_origin(&mut origin, t, &raster, display_pixel_ratio);
    let (tx, ty) = (origin.x, origin.y);

    let Some(image) = shape_data.image.clone() else {
        return;
    };
    drop(guard);
    let Some(texture_entry) = bind_wgpu_image_resource_texture(
        state,
        &image.read().unwrap(),
        Some(false),
        Some(true),
        None,
    ) else {
        return;
    };
    let start_instance = prepare_wgpu_quad_batch_write(
        state,
        &texture_entry,
        None,
        render_proxy.blend_mode.as_ref(),
        render_proxy.material.as_ref(),
        &material_renderer,
        1,
        None,
    );
    let base = start_instance as usize * QUAD_BATCH_INSTANCE_FLOATS;
    let raster_shape_transform = create_matrix(t.a, t.b, t.c, t.d, tx, ty);
    write_wgpu_quad_batch_instance(
        &mut get_wgpu_render_state_runtime_mut(state).quad_batch_writer_instance_data,
        base,
        &raster_shape_transform,
        w,
        h,
        0.0,
        0.0,
        u1,
        v1,
        render_proxy.alpha,
    );
    pack_wgpu_quad_batch_material_instance(
        state,
        render_proxy.material_data.as_ref(),
        start_instance,
    );
    record_wgpu_quad_batch_color_scale_bias(
        state,
        get_wgpu_render_proxy_color_adjustment(render_proxy).as_ref(),
        start_instance,
    );
    get_wgpu_render_state_runtime_mut(state).quad_batch_writer_count += 1;
}

// The raster scale a shape-family node asks to be rasterized at. A plain Shape carries its own; morph and
// scale9 shapes follow the display.
// flight-lint: allow(f64) the raster scale is an f64 CPU value (Task Q)
fn get_wgpu_shape_raster_scale(node: &dyn Node) -> (RasterScaleMode, f64) {
    if let Some(shape) = node.as_any().downcast_ref::<Shape>() {
        return (shape.data.raster_scale_mode, shape.data.raster_scale);
    }
    return (RasterScaleMode::Display, 1.0);
}
