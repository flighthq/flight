use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_materials::{Material2D, STANDARD_MATERIAL_KIND, create_standard_material};
use flight_node::{NodeRef, add_node_child};
use flight_quadbatch::{QuadTransformType, create_quad_batch};
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;

use crate::support::*;

mod draw_canvas_quad_batch {
    use super::*;

    fn render_batch(
        canvas: &TestCanvas,
        state: &mut CanvasRenderState,
        transform_type: QuadTransformType,
        ids: Vec<u16>,
        transforms: Vec<f32>,
    ) {
        let batch = create_quad_batch();
        {
            let mut batch = batch.write().unwrap();
            batch.data.atlas = Some(create_test_atlas(canvas));
            batch.data.instance_count = ids.len();
            batch.data.ids = ids;
            batch.data.transforms = transforms;
            batch.data.transform_type = transform_type;
        }
        let root: NodeRef = create_display_object();
        let batch: NodeRef = batch;
        add_node_child(&root, &batch);
        render_test_scene(canvas, state, &root, None);
    }

    #[test]
    fn draws_each_instance_region_at_its_offset() {
        let canvas = create_test_canvas(4.0, 1.0);
        let mut state = create_test_scene_render_state(&canvas);
        let transforms = vec![0.0, 0.0, 2.0, 0.0];
        render_batch(
            &canvas,
            &mut state,
            QuadTransformType::Vector2,
            vec![1, 0],
            transforms,
        );
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [0, 0, 0, 0]);
        assert!(state.canvas_runtime.image_smoothing_enabled);
    }

    #[test]
    fn draws_each_instance_under_its_own_transform() {
        let canvas = create_test_canvas(4.0, 1.0);
        let mut state = create_test_scene_render_state(&canvas);
        let transforms = vec![2.0, 0.0, 0.0, 1.0, 1.0, 0.0];
        render_batch(
            &canvas,
            &mut state,
            QuadTransformType::Matrix3x2,
            vec![0],
            transforms,
        );
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn skips_unknown_ids_and_empty_regions() {
        let canvas = create_test_canvas(2.0, 1.0);
        let mut state = create_test_scene_render_state(&canvas);
        let transforms = vec![0.0, 0.0, 1.0, 0.0];
        render_batch(
            &canvas,
            &mut state,
            QuadTransformType::Vector2,
            vec![9, 2],
            transforms,
        );
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn applies_the_proxy_material_draw_state() {
        let canvas = create_test_canvas(2.0, 1.0);
        let mut state = create_test_scene_render_state(&canvas);
        register_canvas_quad_material_renderer(
            &mut state,
            STANDARD_MATERIAL_KIND.to_string(),
            create_test_erasing_material_renderer(),
        );
        let batch = create_quad_batch();
        {
            let mut batch = batch.write().unwrap();
            batch.data.atlas = Some(create_test_atlas(&canvas));
            batch.data.instance_count = 1;
            batch.data.ids = vec![0];
            batch.data.transforms = vec![0.0, 0.0];
            let material: Ref<dyn Material2D> = Arc::new(RwLock::new(create_standard_material()));
            batch.material = Some(material);
        }
        let root: NodeRef = batch;
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        fill_test_canvas(&state, "#00ff00");
        draw_canvas_quad_batch(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 0, 0)[3], 0);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 255, 0, 255]);
    }
}
