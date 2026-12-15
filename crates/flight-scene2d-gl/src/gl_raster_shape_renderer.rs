//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over thread-bound render-gl state

use flight_geometry::{create_matrix, create_rectangle, create_vector2};
use flight_node::{get_node_local_bounds_rectangle, get_node_local_content_revision};
use flight_render::{
    BatchFormat, NodeRenderer, RenderProxy2D, RenderRegistryTable, create_canvas_host_surface,
    destroy_canvas_host_surface, emit_render_registry_miss,
};
use flight_render_gl::{GlRenderState, bind_gl_image_resource_texture};
use flight_scene2d::{compute_raster_origin, compute_raster_pixel_scale, compute_raster_rectangle};
use flight_shape::contract::SHAPE_KIND;
use flight_surface::SurfaceRef;
use flight_texture::TextureColorSpace;

use crate::gl_color_adjustment_material_feature::get_gl_render_proxy_color_adjustment;
use crate::gl_quad_batch_common::{
    current_gl_straight_alpha, pack_gl_proxy_material_instance, resolve_gl_proxy_material_renderer,
};
use crate::gl_quad_batch_writer::{
    QUAD_BATCH_INSTANCE_FLOATS, ensure_gl_quad_batch_shader, prepare_gl_quad_batch_write,
    record_gl_quad_batch_color_scale_bias, write_gl_quad_batch_instance,
};
use crate::gl_shape_commands::{get_gl_shape_commands, get_gl_shape_raster_scale};
use crate::gl_shape_data::{
    acquire_gl_shape_raster_surface, create_gl_shape_data, delete_gl_premultiplied_image_texture,
    destroy_gl_shape_data, get_gl_shape_data,
};
use crate::gl_shape_rasterizer::get_gl_shape_rasterizer;
use crate::scene2d_gl_runtime::invalidate_gl_surface_image;

// The canvas-only shape strategy: every shape rasterizes through the registered rasterizer, and this
// module never references the tessellator. Choosing it means the full canvas command vocabulary must
// be registered on this state, unconditionally: every shape replays its whole command stream.
pub static GL_RASTER_SHAPE_RENDERER: NodeRenderer<GlRenderState> = NodeRenderer {
    format: Some(BatchFormat::Quad),
    create_data: create_gl_shape_data,
    destroy_data: Some(destroy_gl_shape_data),
    is_dirty: None,
    submit: draw_gl_raster_shape,
};

// Replays the shape's whole command stream into an offscreen 2D canvas and draws the result as one
// textured quad. Drawing at all is the registered rasterizer's job, so an absent one is reported
// rather than quietly dropping the shape.
// flight-lint: allow(f64) 2D geometry, logical sizes and the device pixel ratio are f64 CPU values (Task Q); they narrow once into f32 GL uniforms, instance floats and the f32 canvas-host and text-layout lanes
pub fn draw_gl_raster_shape(
    state: &mut GlRenderState,
    render_proxy: &RenderProxy2D<GlRenderState>,
) {
    let Some(renderer_data) = &render_proxy.renderer_data else {
        return;
    };
    {
        let source = render_proxy.source.read().unwrap();
        if get_gl_shape_commands(&*source).is_none_or(|commands| commands.is_empty()) {
            return;
        }
    }

    let Some(rasterizer) = get_gl_shape_rasterizer(state) else {
        emit_render_registry_miss(
            state,
            RenderRegistryTable::ShapeRasterizer,
            SHAPE_KIND.to_string(),
        );
        return;
    };

    let Some(material_renderer) = resolve_gl_proxy_material_renderer(state, render_proxy) else {
        return;
    };

    let bounds = get_node_local_bounds_rectangle(&render_proxy.source);
    let source = render_proxy.source.read().unwrap();
    let commands = get_gl_shape_commands(&*source).unwrap_or(&[]);
    let version = i64::from(get_node_local_content_revision(&*source));
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }

    // The raster is the shape's own pixels at the scale it asks for: the display's pixel ratio, a fixed
    // scale the transform then stretches, or the shape's on-screen scale on each axis, capped to the
    // device's largest texture. Its rectangle is the bounds grown outward to whole raster pixels, so the
    // raster holds exactly w * ratio_x by h * ratio_y pixels and the quad below covers exactly that
    // rectangle: each texel lands on one pixel cell, unstretched. The ratios join the invalidation
    // check because a changed scale must re-rasterize.
    let (raster_scale_mode, raster_scale) = get_gl_shape_raster_scale(&*source);
    let display_pixel_ratio = state.render.pixel_ratio;
    let (Some(canvas_host), Some(image_host)) =
        (state.canvas_host.clone(), state.image_host.clone())
    else {
        return;
    };
    let mut guard = renderer_data.write().unwrap();
    let Some(shape_data) = get_gl_shape_data(&mut *guard) else {
        return;
    };
    let mut scale = create_vector2(0.0, 0.0);
    compute_raster_pixel_scale(
        &mut scale,
        raster_scale_mode,
        raster_scale,
        &render_proxy.transform_2d,
        display_pixel_ratio,
        &bounds,
        shape_data.max_texture_size,
    );
    let (ratio_x, ratio_y) = (scale.x, scale.y);
    let mut raster = create_rectangle(0.0, 0.0, 0.0, 0.0);
    compute_raster_rectangle(&mut raster, &bounds, ratio_x, ratio_y);
    let w = raster.width;
    let h = raster.height;
    let pw = (w * ratio_x).round();
    let ph = (h * ratio_y).round();
    let Some(mut surface) = acquire_gl_shape_raster_surface(
        &mut state.gl_runtime.borrow_mut().canvas_host_surfaces,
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
            if let Some(image) = &shape_data.image {
                delete_gl_premultiplied_image_texture(state, image);
            }
            destroy_canvas_host_surface(
                &mut state.gl_runtime.borrow_mut().canvas_host_surfaces,
                &surface,
            );
            let new_surface = create_canvas_host_surface(
                &mut state.gl_runtime.borrow_mut().canvas_host_surfaces,
                &canvas_host,
                alloc_w,
                alloc_h,
            );
            let Some(new_surface) = new_surface else {
                shape_data.surface = None;
                shape_data.image = None;
                shape_data.alloc_w = 0.0;
                shape_data.alloc_h = 0.0;
                return;
            };
            shape_data.surface = Some(new_surface.clone());
            let erased: SurfaceRef = new_surface.clone();
            shape_data.image = image_host
                .create_image_from_surface
                .as_ref()
                .map(|create| create(&erased));
            shape_data.alloc_w = alloc_w;
            shape_data.alloc_h = alloc_h;
            surface = new_surface;
        }
        let context = surface.read().unwrap().context.clone();
        let canvas = context.handle.clone();
        // A raster smaller than the backing must not leave an earlier, larger one around it.
        canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        canvas.clear_rect(0.0, 0.0, shape_data.alloc_w, shape_data.alloc_h);
        canvas.set_transform(
            ratio_x,
            0.0,
            0.0,
            ratio_y,
            -raster.x * ratio_x,
            -raster.y * ratio_y,
        );
        rasterizer(&context, commands, state);
        canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        // Re-reads the surface dimensions and bumps the resource version so the batch's
        // version-aware cache re-uploads from the updated backing store.
        if let Some(image) = &shape_data.image {
            invalidate_gl_surface_image(state, image);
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
    let image = shape_data.image.clone();
    drop(guard);
    drop(source);

    ensure_gl_quad_batch_shader(state);

    let t = &render_proxy.transform_2d;
    let mut origin = create_vector2(0.0, 0.0);
    compute_raster_origin(&mut origin, t, &raster, display_pixel_ratio);
    let (tx, ty) = (origin.x, origin.y);

    let Some(image) = image else {
        return;
    };
    let Ok(texture) = bind_gl_image_resource_texture(
        state,
        &image.read().unwrap(),
        None,
        None,
        true,
        TextureColorSpace::Linear,
    ) else {
        return;
    };
    let straight_alpha = current_gl_straight_alpha(state);
    let start_instance = prepare_gl_quad_batch_write(
        state,
        texture,
        straight_alpha,
        None,
        render_proxy.blend_mode.as_ref(),
        render_proxy.material.as_ref(),
        material_renderer,
        1,
        None,
    );
    let base = start_instance * QUAD_BATCH_INSTANCE_FLOATS;
    let raster_shape_transform = create_matrix(t.a, t.b, t.c, t.d, tx, ty);
    write_gl_quad_batch_instance(
        &mut state
            .gl_runtime
            .borrow_mut()
            .quad_batch_writer_instance_data,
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
    pack_gl_proxy_material_instance(state, render_proxy.material_data.as_ref(), start_instance);
    record_gl_quad_batch_color_scale_bias(
        state,
        get_gl_render_proxy_color_adjustment(render_proxy).as_ref(),
        start_instance,
    );
    state.gl_runtime.borrow_mut().quad_batch_writer_count += 1;
}
