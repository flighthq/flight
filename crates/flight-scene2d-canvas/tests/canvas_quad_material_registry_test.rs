use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_materials::{Material2D, STANDARD_MATERIAL_KIND, create_standard_material};
use flight_scene2d_canvas::*;

use crate::support::*;

fn create_test_material(kind: &str) -> Ref<dyn Material2D> {
    let mut material = create_standard_material();
    material.kind = kind.to_string();
    return Arc::new(RwLock::new(material));
}

mod apply_canvas_material {
    use super::*;

    #[test]
    fn saves_and_applies_the_registered_draw_state() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        register_canvas_quad_material_renderer(
            &mut state,
            STANDARD_MATERIAL_KIND.to_string(),
            create_test_erasing_material_renderer(),
        );
        let target = create_canvas_screen_render_target(&canvas.surface);
        let pass = begin_canvas_render_pass(&mut state, &target, None);
        fill_test_canvas(&state, "#ff0000");
        let material = create_test_material(STANDARD_MATERIAL_KIND);
        assert!(apply_canvas_material(
            &state,
            Some(&*material.read().unwrap())
        ));
        let context = state.context.clone().unwrap();
        context.handle.fill_rect(0.0, 0.0, 1.0, 1.0);
        context.handle.restore();
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 0, 0)[3], 0);
    }

    #[test]
    fn saves_nothing_without_a_material_or_renderer() {
        let canvas = create_test_canvas(1.0, 1.0);
        let state = create_test_canvas_render_state(&canvas);
        let material = create_test_material(STANDARD_MATERIAL_KIND);
        assert!(!apply_canvas_material(&state, None));
        assert!(!apply_canvas_material(
            &state,
            Some(&*material.read().unwrap())
        ));
    }
}

mod get_canvas_quad_material_renderer {
    use super::*;

    #[test]
    fn returns_the_renderer_registered_for_a_kind() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        assert!(get_canvas_quad_material_renderer(&state, "Tint").is_none());
        register_canvas_quad_material_renderer(
            &mut state,
            "Tint".to_string(),
            create_test_erasing_material_renderer(),
        );
        assert!(get_canvas_quad_material_renderer(&state, "Tint").is_some());
        assert!(get_canvas_quad_material_renderer(&state, "Other").is_none());
    }
}

mod register_canvas_quad_material_renderer {
    use super::*;

    #[test]
    fn replaces_an_earlier_registration() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        register_canvas_quad_material_renderer(
            &mut state,
            "Tint".to_string(),
            create_test_erasing_material_renderer(),
        );
        let replacement = CanvasQuadMaterialRenderer {
            get_state: |_material| CanvasMaterialState {
                composite: None,
                filter: Some("blur(1px)".to_string()),
            },
        };
        register_canvas_quad_material_renderer(&mut state, "Tint".to_string(), replacement);
        let renderer = get_canvas_quad_material_renderer(&state, "Tint").unwrap();
        let material = create_test_material("Tint");
        let draw_state = (renderer.get_state)(&*material.read().unwrap());
        assert_eq!(draw_state.filter.as_deref(), Some("blur(1px)"));
        let table = state.canvas_runtime.material_renderers.as_ref().unwrap();
        assert_eq!(table.key_order, vec!["Tint".to_string()]);
    }
}

mod resolve_canvas_quad_material_renderer {
    use super::*;

    #[test]
    fn falls_back_to_the_standard_material_renderer() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let material = create_test_material("Tint");
        assert!(resolve_canvas_quad_material_renderer(&state, None).is_none());
        register_canvas_quad_material_renderer(
            &mut state,
            STANDARD_MATERIAL_KIND.to_string(),
            create_test_erasing_material_renderer(),
        );
        assert!(resolve_canvas_quad_material_renderer(&state, None).is_some());
        let resolved =
            resolve_canvas_quad_material_renderer(&state, Some(&*material.read().unwrap()));
        assert!(resolved.is_some());
    }
}
