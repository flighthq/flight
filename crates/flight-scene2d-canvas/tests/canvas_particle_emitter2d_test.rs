use flight_node::{NodeRef, add_node_child};
use flight_particleemitter::{
    PARTICLE_EMITTER_2D_KIND, ParticleEmitter2D, append_particle_emitter_2d_particle,
    create_particle_emitter_2d, set_particle_emitter_2d_particle_alpha,
};
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;

use crate::support::*;

fn add_test_particle(
    emitter: &flight_entity::Ref<ParticleEmitter2D>,
    id: u16,
    x: f32,
    scale: f32,
    alpha: f32,
) {
    let index = append_particle_emitter_2d_particle(emitter, id, x, 0.0, 0.0, scale);
    set_particle_emitter_2d_particle_alpha(emitter, index, alpha);
}

fn render_test_emitter(canvas: &TestCanvas, world_space: bool) {
    let mut state = create_test_scene_render_state(canvas);
    flight_render::register_node_renderer(
        &mut state,
        PARTICLE_EMITTER_2D_KIND.to_string(),
        &CANVAS_PARTICLE_EMITTER2D_RENDERER,
    );
    let emitter = create_particle_emitter_2d();
    {
        let mut guard = emitter.write().unwrap();
        guard.data.atlas = Some(create_test_atlas(canvas));
        guard.data.world_space = world_space;
        guard.x = 1.0;
    }
    add_test_particle(&emitter, 0, 0.0, 1.0, 1.0);
    add_test_particle(&emitter, 1, 2.0, 1.0, 0.5);
    add_test_particle(&emitter, 1, 4.0, 0.0, 1.0);
    add_test_particle(&emitter, 0, 5.0, 1.0, 0.0);
    add_test_particle(&emitter, 2, 6.0, 1.0, 1.0);
    add_test_particle(&emitter, 9, 7.0, 1.0, 1.0);
    let root: NodeRef = create_display_object();
    let emitter: NodeRef = emitter;
    add_node_child(&root, &emitter);
    render_test_scene(canvas, &mut state, &root, None);
}

mod draw_canvas_particle_emitter2d {
    use super::*;

    #[test]
    fn draws_each_live_particle_region_under_the_node_transform() {
        let canvas = create_test_canvas(10.0, 2.0);
        render_test_emitter(&canvas, false);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0)[2], 255);
        assert_eq!(get_test_pixel(&canvas, 3, 0)[3], 128);
        for x in [5, 6, 7, 8] {
            assert_eq!(get_test_pixel(&canvas, x, 0), [0, 0, 0, 0]);
        }
        assert!(std::ptr::fn_addr_eq(
            CANVAS_PARTICLE_EMITTER2D_RENDERER.submit,
            draw_canvas_particle_emitter2d
                as fn(&mut CanvasRenderState, &flight_render::RenderProxy2D<CanvasRenderState>)
        ));
    }

    #[test]
    fn draws_nothing_without_an_atlas() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let emitter = create_particle_emitter_2d();
        add_test_particle(&emitter, 0, 0.0, 1.0, 1.0);
        let root: NodeRef = emitter;
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        let proxy = proxies.entries.iter().flatten().next().unwrap();
        draw_canvas_particle_emitter2d(&mut state, proxy);
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn skips_the_node_transform_for_a_world_space_emitter() {
        let canvas = create_test_canvas(10.0, 2.0);
        render_test_emitter(&canvas, true);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 2, 0)[3], 128);
    }
}
