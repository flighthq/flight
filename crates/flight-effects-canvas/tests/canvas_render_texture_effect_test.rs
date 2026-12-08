use flight_effects::{EffectRef, create_blur_effect, create_posterize_effect};
use flight_effects_canvas::*;
use flight_render::{CreateRenderTextureOptions, RenderTexture, create_render_texture};
use flight_scene2d_canvas::{
    create_canvas_render_texture_pool, get_canvas_render_texture_target,
    render_into_canvas_render_texture,
};

use crate::support::*;

fn render_texture(size: u32) -> RenderTexture {
    return create_render_texture(&CreateRenderTextureOptions {
        color_attachments: None,
        color_formats: None,
        color_space: None,
        depth: None,
        flip_x: None,
        flip_y: None,
        format: None,
        height: size,
        sample_count: None,
        sampler: None,
        uv_offset: None,
        uv_rotation: None,
        uv_scale: None,
        width: size,
    });
}

fn posterize(levels: f32) -> EffectRef {
    let effect = create_posterize_effect();
    effect.write().unwrap().levels = Some(levels);
    return effect;
}

// A ready 2x2 render texture filled with `css`.
fn filled_texture(canvas: &mut TestCanvas, css: &str) -> RenderTexture {
    let mut texture = render_texture(2);
    render_into_canvas_render_texture(&mut canvas.state, &mut texture, |_state, pass| {
        let ctx = &pass.context.handle;
        ctx.set_fill_style(css);
        ctx.fill_rect(0.0, 0.0, 2.0, 2.0);
    });
    return texture;
}

fn read_texture_pixel(canvas: &TestCanvas, texture: &RenderTexture) -> [u8; 4] {
    let target = get_canvas_render_texture_target(&canvas.state, texture).unwrap();
    return read_test_pixel(&target, 1, 1);
}

mod apply_canvas_effects_to_render_texture {
    use super::*;

    #[test]
    fn chains_registered_effects_and_publishes_the_last_into_dest() {
        let mut canvas = create_test_canvas();
        register_canvas_posterize_effect(&mut canvas.state);
        let source = filled_texture(&mut canvas, "rgb(200,100,40)");
        let mut dest = render_texture(2);
        let mut scratch = render_texture(2);
        let mut pool = create_canvas_render_texture_pool(&canvas.capability);
        let applied = apply_canvas_effects_to_render_texture(
            &mut canvas.state,
            None,
            &mut pool,
            &source,
            &mut dest,
            &mut scratch,
            &[posterize(4.0), create_blur_effect(), posterize(2.0)],
        );
        assert!(applied);
        // The unregistered blur is skipped; two posterize passes run, the last into `dest`.
        assert_eq!(read_texture_pixel(&canvas, &dest), [255, 0, 0, 255]);
        assert_eq!(read_texture_pixel(&canvas, &source), [200, 100, 40, 255]);
    }

    #[test]
    fn runs_on_a_separate_effect_state() {
        let mut canvas = create_test_canvas();
        let mut effects = create_test_canvas();
        register_canvas_posterize_effect(&mut effects.state);
        let source = filled_texture(&mut canvas, "rgb(200,100,40)");
        let mut dest = render_texture(2);
        let mut scratch = render_texture(2);
        let mut pool = create_canvas_render_texture_pool(&canvas.capability);
        assert!(apply_canvas_effects_to_render_texture(
            &mut canvas.state,
            Some(&effects.state),
            &mut pool,
            &source,
            &mut dest,
            &mut scratch,
            &[posterize(2.0)],
        ));
        assert_eq!(read_texture_pixel(&canvas, &dest), [255, 0, 0, 255]);
    }

    #[test]
    fn writes_nothing_without_a_ready_source_or_a_registered_effect() {
        let mut canvas = create_test_canvas();
        let unready = render_texture(2);
        let source = filled_texture(&mut canvas, "rgb(200,100,40)");
        let mut dest = render_texture(2);
        let mut scratch = render_texture(2);
        let mut pool = create_canvas_render_texture_pool(&canvas.capability);
        register_canvas_posterize_effect(&mut canvas.state);
        assert!(!apply_canvas_effects_to_render_texture(
            &mut canvas.state,
            None,
            &mut pool,
            &unready,
            &mut dest,
            &mut scratch,
            &[posterize(2.0)],
        ));
        assert!(!apply_canvas_effects_to_render_texture(
            &mut canvas.state,
            None,
            &mut pool,
            &source,
            &mut dest,
            &mut scratch,
            &[create_blur_effect()],
        ));
        assert!(get_canvas_render_texture_target(&canvas.state, &dest).is_none());
    }

    #[test]
    fn refuses_textures_that_share_a_target() {
        let mut canvas = create_test_canvas();
        let source = filled_texture(&mut canvas, "rgb(200,100,40)");
        let mut alias = source.clone();
        let mut scratch = render_texture(2);
        let mut pool = create_canvas_render_texture_pool(&canvas.capability);
        let message = get_test_thrown_message(|| {
            apply_canvas_effects_to_render_texture(
                &mut canvas.state,
                None,
                &mut pool,
                &source,
                &mut alias,
                &mut scratch,
                &[posterize(2.0)],
            );
        });
        assert!(message.unwrap().contains("must be distinct"));
    }
}
