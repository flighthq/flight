use std::sync::{Arc, RwLock};

use flight_scene2d_canvas::*;
use flight_texture::Texture;

use crate::support::*;

mod register_canvas_render_texture_resolver {
    use super::*;

    #[test]
    fn resolves_ready_render_textures_to_their_target_image() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        register_canvas_render_texture_resolver(&canvas.resolvers, &state);
        let mut render_texture = create_test_render_texture(2, 2);
        let texture = Arc::new(RwLock::new(Texture::Texture2D(render_texture.clone())));
        assert!(resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).is_none());
        render_into_canvas_render_texture(&mut state, &mut render_texture, |state, _pass| {
            fill_test_canvas(state, "#0000ff");
        });
        let image = resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).unwrap();
        let bound = bind_canvas_render_texture(&state, &render_texture).unwrap();
        assert!(Arc::ptr_eq(&image.handle, &bound.handle));
    }
}
