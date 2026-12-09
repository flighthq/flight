use flight_entity::Ref;
use flight_node::{NodeRef, add_node_child};
use flight_render::register_node_renderer;
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;
use flight_texture::{Texture, TextureFilter, TextureUvTransform};
use flight_trianglebatch::{
    TRIANGLE_BATCH_KIND, TriangleBatch, TriangleBatchCulling, create_triangle_batch,
    resize_triangle_batch, set_triangle_batch_color_range, set_triangle_batch_index_range,
    set_triangle_batch_position_range, set_triangle_batch_uv_range,
};

use crate::support::*;

// A 4x2 rectangle of two triangles: the first (0,1,2) clockwise in y-down space, the second
// (0,2,3) also clockwise.
fn rectangle() -> Ref<TriangleBatch> {
    let batch = create_triangle_batch();
    {
        let mut b = batch.write().unwrap();
        resize_triangle_batch(&mut b, 4, 6);
        set_triangle_batch_position_range(&mut b, 0, &[0.0, 0.0, 4.0, 0.0, 4.0, 2.0, 0.0, 2.0]);
        set_triangle_batch_index_range(&mut b, 0, &[0, 1, 2, 0, 2, 3]);
    }
    return batch;
}

fn render(canvas: &TestCanvas, batch: Ref<TriangleBatch>) {
    let mut state = create_test_scene_render_state(canvas);
    register_node_renderer(
        &mut state,
        TRIANGLE_BATCH_KIND.to_string(),
        &CANVAS_TRIANGLE_BATCH_RENDERER,
    );
    let root: NodeRef = create_display_object();
    let batch: NodeRef = batch;
    add_node_child(&root, &batch);
    render_test_scene(canvas, &mut state, &root, None);
}

mod canvas_triangle_batch_renderer {
    use super::*;

    #[test]
    fn submits_through_draw_canvas_triangle_batch() {
        assert!(std::ptr::fn_addr_eq(
            CANVAS_TRIANGLE_BATCH_RENDERER.submit,
            draw_canvas_triangle_batch
                as fn(&mut CanvasRenderState, &flight_render::RenderProxy2D<CanvasRenderState>)
        ));
    }
}

mod draw_canvas_triangle_batch {
    use super::*;

    #[test]
    fn fills_untextured_triangles_with_their_vertex_color() {
        let canvas = create_test_canvas(4.0, 2.0);
        let batch = rectangle();
        set_triangle_batch_color_range(
            &mut batch.write().unwrap(),
            0,
            &[0xff00_00ff, 0xff00_00ff, 0xff00_00ff, 0xff00_00ff],
        );
        render(&canvas, batch);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [255, 0, 0, 255]);
    }

    #[test]
    fn culls_by_local_winding() {
        let canvas = create_test_canvas(4.0, 2.0);
        let batch = rectangle();
        batch.write().unwrap().data.culling = TriangleBatchCulling::Positive;
        render(&canvas, batch);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn maps_the_texture_view_through_each_triangle_uv_corners() {
        let canvas = create_test_canvas(4.0, 2.0);
        let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
        let texture = create_test_image_texture(&canvas, 2, 1, &pixels);
        if let Texture::Texture2D(texture) = &mut *texture.write().unwrap() {
            texture.texture_fields_mut().sampler.mag_filter = TextureFilter::Nearest;
        }
        let batch = rectangle();
        {
            let mut b = batch.write().unwrap();
            b.data.texture = Some(texture);
            set_triangle_batch_uv_range(
                &mut b,
                0,
                &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0],
            );
        }
        render(&canvas, batch);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [0, 0, 255, 255]);
    }
}
