use flight_node::{NodeRef, add_node_child};
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;
use flight_surface::HostCanvasCapability;

use crate::support::*;

fn create_test_preset_state(
    canvas: &TestCanvas,
    mut options: CanvasRenderStateOptions,
) -> CanvasRenderState {
    let host: HostCanvasCapability =
        flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
    options.canvas_host = Some(host);
    options.canvas_texture_resolvers = Some(canvas.resolvers.clone());
    return create_canvas_render_state(Some(&options));
}

// Options that configure nothing: the infrastructure with its two tables cleared.
fn create_test_empty_options() -> CanvasRenderStateOptions {
    let mut options = canvas_render_infrastructure();
    options.blend_mode_application = None;
    options.render_registries.canvas_shape_commands = None;
    return options;
}

mod canvas_render_infrastructure {
    use super::*;

    #[test]
    fn carries_shape_commands_and_blend_modes_but_no_renderers() {
        let options = canvas_render_infrastructure();
        assert!(options.render_registries.node_renderers.is_none());
        let commands = options.render_registries.canvas_shape_commands.as_ref();
        assert!(commands.is_some_and(|table| table.entries.contains_key("beginFill")));
        assert!(options.blend_mode_application.is_some());
    }
}

mod canvas_scene2d_render_preset {
    use super::*;

    #[test]
    fn binds_every_standard_kind() {
        let options = canvas_scene2d_render_preset();
        let renderers = options.render_registries.node_renderers.as_ref().unwrap();
        assert_eq!(renderers.entries.len(), 13);
        let shape = renderers
            .entries
            .get(flight_shape::contract::SHAPE_KIND)
            .copied();
        assert!(shape.is_some_and(|value| std::ptr::eq(value, &CANVAS_SHAPE_RENDERER)));
        assert!(
            renderers
                .entries
                .contains_key(flight_particleemitter::PARTICLE_EMITTER_2D_KIND)
        );
        assert!(
            renderers
                .entries
                .contains_key(flight_render::RENDER_CACHE_KIND)
        );
    }

    #[test]
    fn renders_shapes_and_blend_modes_with_no_further_registration() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_preset_state(&canvas, canvas_scene2d_render_preset());
        let root: NodeRef = create_display_object();
        let under: NodeRef = create_test_filled_shape(0xff0000ff, 2.0, 2.0);
        let over = create_test_filled_shape(0x0000ffff, 2.0, 2.0);
        over.write().unwrap().blend_mode = Some("Add".to_string());
        let over: NodeRef = over;
        add_node_child(&root, &under);
        add_node_child(&root, &over);
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 1), [0, 0, 0, 0]);
    }
}

mod register_canvas_render_preset {
    use super::*;

    #[test]
    fn replaces_preset_kinds_and_keeps_other_kinds() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_preset_state(&canvas, create_test_empty_options());
        flight_render::register_node_renderer(
            &mut state,
            "Custom".to_string(),
            &CANVAS_SPRITE_RENDERER,
        );
        register_canvas_render_preset(&mut state, &canvas_scene2d_render_preset());
        let registries = flight_render::RenderState::render_registries(&state);
        let custom = registries.node_renderers.entries.get("Custom").copied();
        assert!(custom.is_some_and(|value| std::ptr::eq(value, &CANVAS_SPRITE_RENDERER)));
        let shape = registries
            .node_renderers
            .entries
            .get(flight_shape::contract::SHAPE_KIND)
            .copied();
        assert!(shape.is_some_and(|value| std::ptr::eq(value, &CANVAS_SHAPE_RENDERER)));
    }

    #[test]
    fn leaves_unset_option_slots_untouched() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_preset_state(&canvas, create_test_empty_options());
        register_canvas_render_preset(&mut state, &create_test_empty_options());
        assert!(state.apply_blend_mode.is_none());
        let registries = flight_render::RenderState::render_registries(&state);
        assert!(registries.canvas_shape_commands.is_none());
        assert_eq!(registries.node_renderers.entries.len(), 0);
    }
}

mod register_canvas_scene2d_render_preset {
    use super::*;

    #[test]
    fn renders_shapes_and_blend_modes_on_an_existing_state() {
        let canvas = create_test_canvas(4.0, 2.0);
        let mut state = create_test_preset_state(&canvas, create_test_empty_options());
        register_canvas_scene2d_render_preset(&mut state);
        let root: NodeRef = create_display_object();
        let under: NodeRef = create_test_filled_shape(0xff0000ff, 2.0, 2.0);
        let over = create_test_filled_shape(0x0000ffff, 2.0, 2.0);
        over.write().unwrap().blend_mode = Some("Add".to_string());
        let over: NodeRef = over;
        add_node_child(&root, &under);
        add_node_child(&root, &over);
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 1), [0, 0, 0, 0]);
    }
}
