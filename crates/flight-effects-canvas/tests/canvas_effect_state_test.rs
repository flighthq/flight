use std::sync::{Arc, RwLock};

use flight_adjustments::{
    Adjustment, LiftGammaGainAdjustmentOptions, bake_color_lut_for_run, create_color_lut_cache,
    create_color_matrix_adjustment, create_lift_gamma_gain_adjustment, is_color_lut_adjustment,
    sample_color_lut,
};
use flight_effects::{EffectRef, create_blur_effect, create_posterize_effect};
use flight_effects_canvas::*;
use flight_entity::Ref;
use flight_scene2d_canvas::{CanvasRenderTarget, begin_canvas_render_pass, end_canvas_render_pass};

use crate::support::*;

// Fills the open pass's target with one color through its context.
fn fill_test_pass(target: &Ref<CanvasRenderTarget>, css: &str) {
    let guard = target.read().unwrap();
    let ctx = &guard.context.handle;
    ctx.set_fill_style(css);
    ctx.fill_rect(0.0, 0.0, f64::from(guard.width), f64::from(guard.height));
}

fn adjustment<T: Adjustment + 'static>(value: T) -> CanvasEffectOperation {
    let adjustment: Ref<dyn Adjustment> = Arc::new(RwLock::new(value));
    return CanvasEffectOperation::Adjustment(adjustment);
}

mod acquire_canvas_render_target {
    use super::*;

    #[test]
    fn creates_resizes_and_tracks_targets_in_use() {
        let canvas = create_test_canvas();
        let mut pool = create_test_pool(&canvas);
        let first = acquire_canvas_render_target(&mut pool, 3.2, 2.0);
        assert_eq!(
            (first.read().unwrap().width, first.read().unwrap().height),
            (4, 2)
        );
        assert_eq!(pool.in_use.len(), 1);
        release_canvas_render_target(&mut pool, &first);
        let again = acquire_canvas_render_target(&mut pool, 5.0, 5.0);
        assert!(Arc::ptr_eq(&first, &again));
        assert_eq!(again.read().unwrap().width, 5);
        assert!(pool.free.is_empty());
    }
}

mod begin_canvas_effect_pass {
    use super::*;

    #[test]
    fn draws_the_scene_into_a_cleared_scene_target_sized_to_the_pass() {
        let mut canvas = create_test_canvas();
        let screen = create_test_target_filled(&canvas, 3, 2, [0, 0, 255, 255]);
        let screen_pass = begin_canvas_render_pass(&mut canvas.state, &screen, None);
        let mut pipeline = create_canvas_effect_state(&canvas.state, None);
        let scene_pass =
            begin_canvas_effect_pass(&mut canvas.state, &screen_pass, &mut pipeline, None);
        let scene = pipeline.scene_target.clone().unwrap();
        assert!(Arc::ptr_eq(&scene_pass.target, &scene));
        assert_eq!(
            (scene.read().unwrap().width, scene.read().unwrap().height),
            (3, 2)
        );
        assert_eq!(read_test_pixel(&scene, 0, 0), [0, 0, 0, 0]);
        end_canvas_effect_pass(&mut canvas.state, scene_pass, &mut pipeline, &[]);
        end_canvas_render_pass(&mut canvas.state, screen_pass);
    }
}

mod create_canvas_effect_state {
    use super::*;

    #[test]
    fn starts_without_a_scene_target_over_the_state_host() {
        let canvas = create_test_canvas();
        let pipeline = create_canvas_effect_state(&canvas.state, None);
        assert!(pipeline.scene_target.is_none());
        assert!(pipeline.pool.free.is_empty() && pipeline.pool.in_use.is_empty());
        assert!(pipeline.lut_cache.lut.is_none());
    }
}

mod create_canvas_texture_render_target_pool {
    use super::*;

    #[test]
    fn returns_an_empty_pool() {
        let canvas = create_test_canvas();
        let pool = create_canvas_texture_render_target_pool(&canvas.capability);
        assert!(pool.free.is_empty() && pool.in_use.is_empty());
    }
}

mod destroy_canvas_effect_state {
    use super::*;

    #[test]
    fn drops_the_scene_target_and_pool() {
        let mut canvas = create_test_canvas();
        let mut pipeline = create_canvas_effect_state(&canvas.state, None);
        let screen = create_test_target(&canvas, 2, 2);
        let screen_pass = begin_canvas_render_pass(&mut canvas.state, &screen, None);
        let scene_pass =
            begin_canvas_effect_pass(&mut canvas.state, &screen_pass, &mut pipeline, None);
        let blur: EffectRef = create_blur_effect();
        register_canvas_blur_effect(&mut canvas.state);
        end_canvas_effect_pass(
            &mut canvas.state,
            scene_pass,
            &mut pipeline,
            &[CanvasEffectOperation::Effect(blur)],
        );
        end_canvas_render_pass(&mut canvas.state, screen_pass);
        assert!(!pipeline.pool.free.is_empty());
        destroy_canvas_effect_state(&canvas.state, &mut pipeline);
        assert!(pipeline.scene_target.is_none());
        assert!(pipeline.pool.free.is_empty() && pipeline.pool.in_use.is_empty());
    }
}

mod end_canvas_effect_pass {
    use super::*;

    #[test]
    fn presents_the_chain_into_the_enclosing_pass() {
        let mut canvas = create_test_canvas();
        register_canvas_posterize_effect(&mut canvas.state);
        let screen = create_test_target_filled(&canvas, 2, 2, [0, 0, 255, 255]);
        let screen_pass = begin_canvas_render_pass(&mut canvas.state, &screen, None);
        let mut pipeline = create_canvas_effect_state(&canvas.state, None);
        let scene_pass =
            begin_canvas_effect_pass(&mut canvas.state, &screen_pass, &mut pipeline, None);
        fill_test_pass(&scene_pass.target, "rgb(200,100,40)");
        let posterize = create_posterize_effect();
        posterize.write().unwrap().levels = Some(2.0);
        let posterize: EffectRef = posterize;
        end_canvas_effect_pass(
            &mut canvas.state,
            scene_pass,
            &mut pipeline,
            &[CanvasEffectOperation::Effect(posterize)],
        );
        end_canvas_render_pass(&mut canvas.state, screen_pass);
        // floor(c * 2) / 1: 200 and 100 cross half way, 40 does not.
        assert_eq!(read_test_pixel(&screen, 1, 1), [255, 0, 0, 255]);
        assert!(pipeline.pool.in_use.is_empty());
        assert_eq!(pipeline.pool.free.len(), 2);
    }

    #[test]
    fn passes_an_unregistered_effect_through_before_chaining() {
        let mut canvas = create_test_canvas();
        register_canvas_posterize_effect(&mut canvas.state);
        let screen = create_test_target(&canvas, 2, 2);
        let screen_pass = begin_canvas_render_pass(&mut canvas.state, &screen, None);
        let mut pipeline = create_canvas_effect_state(&canvas.state, None);
        let scene_pass =
            begin_canvas_effect_pass(&mut canvas.state, &screen_pass, &mut pipeline, None);
        fill_test_pass(&scene_pass.target, "rgb(200,100,40)");
        let blur: EffectRef = create_blur_effect();
        let posterize = create_posterize_effect();
        posterize.write().unwrap().levels = Some(2.0);
        let posterize: EffectRef = posterize;
        end_canvas_effect_pass(
            &mut canvas.state,
            scene_pass,
            &mut pipeline,
            &[
                CanvasEffectOperation::Effect(blur),
                CanvasEffectOperation::Effect(posterize),
            ],
        );
        end_canvas_render_pass(&mut canvas.state, screen_pass);
        assert_eq!(read_test_pixel(&screen, 0, 0), [255, 0, 0, 255]);
    }

    #[test]
    fn fuses_a_run_of_matrix_adjustments_into_one_pass() {
        let mut canvas = create_test_canvas();
        let screen = create_test_target(&canvas, 1, 1);
        let screen_pass = begin_canvas_render_pass(&mut canvas.state, &screen, None);
        let mut pipeline = create_canvas_effect_state(&canvas.state, None);
        let scene_pass =
            begin_canvas_effect_pass(&mut canvas.state, &screen_pass, &mut pipeline, None);
        fill_test_pass(&scene_pass.target, "rgb(100,50,20)");
        let mut halve = [0.0_f32; 20];
        (halve[0], halve[6], halve[12], halve[18]) = (0.5, 0.5, 0.5, 1.0);
        let mut swap = [0.0_f32; 20];
        (swap[2], swap[6], swap[10], swap[18]) = (1.0, 1.0, 1.0, 1.0);
        end_canvas_effect_pass(
            &mut canvas.state,
            scene_pass,
            &mut pipeline,
            &[
                adjustment(create_color_matrix_adjustment(halve)),
                adjustment(create_color_matrix_adjustment(swap)),
            ],
        );
        end_canvas_render_pass(&mut canvas.state, screen_pass);
        assert_eq!(read_test_pixel(&screen, 0, 0), [10, 25, 50, 255]);
    }

    #[test]
    fn bakes_a_run_with_a_lut_member_into_one_lut_pass() {
        let mut canvas = create_test_canvas();
        let screen = create_test_target(&canvas, 1, 1);
        let screen_pass = begin_canvas_render_pass(&mut canvas.state, &screen, None);
        let mut pipeline = create_canvas_effect_state(&canvas.state, None);
        let scene_pass =
            begin_canvas_effect_pass(&mut canvas.state, &screen_pass, &mut pipeline, None);
        fill_test_pass(&scene_pass.target, "rgb(100,150,200)");
        let grade = create_lift_gamma_gain_adjustment(Some(&LiftGammaGainAdjustmentOptions {
            gain: Some(0xc08040ff),
            gamma: None,
            lift: None,
        }));
        assert!(is_color_lut_adjustment(&grade));
        let run: Vec<Ref<dyn Adjustment>> = vec![Arc::new(RwLock::new(grade.clone()))];
        end_canvas_effect_pass(
            &mut canvas.state,
            scene_pass,
            &mut pipeline,
            &[adjustment(grade)],
        );
        end_canvas_render_pass(&mut canvas.state, screen_pass);

        let lut = bake_color_lut_for_run(&mut create_color_lut_cache(), &run, None);
        let mut rgb = [0.0_f32; 3];
        sample_color_lut(&lut, &mut rgb, 100.0 / 255.0, 150.0 / 255.0, 200.0 / 255.0);
        let expected = rgb.map(|value| (value * 255.0).round().clamp(0.0, 255.0) as u8);
        assert_test_channel_near(
            read_test_pixel(&screen, 0, 0),
            [expected[0], expected[1], expected[2], 255],
            1,
        );
        assert!(pipeline.lut_cache.lut.is_some());
    }

    #[test]
    fn refuses_to_present_without_an_enclosing_pass() {
        let mut canvas = create_test_canvas();
        let screen = create_test_target(&canvas, 1, 1);
        let screen_pass = begin_canvas_render_pass(&mut canvas.state, &screen, None);
        end_canvas_render_pass(&mut canvas.state, screen_pass.clone());
        let mut pipeline = create_canvas_effect_state(&canvas.state, None);
        let scene_pass =
            begin_canvas_effect_pass(&mut canvas.state, &screen_pass, &mut pipeline, None);
        let message = get_test_thrown_message(|| {
            end_canvas_effect_pass(&mut canvas.state, scene_pass, &mut pipeline, &[]);
        });
        assert!(message.unwrap().contains("no enclosing pass"));
    }
}

mod initialize_canvas_render_target_pool {
    use super::*;

    #[test]
    fn empties_the_pool_over_the_host() {
        let canvas = create_test_canvas();
        let mut pool = create_test_pool(&canvas);
        let target = acquire_canvas_render_target(&mut pool, 1.0, 1.0);
        release_canvas_render_target(&mut pool, &target);
        initialize_canvas_render_target_pool(&mut pool, &canvas.capability);
        assert!(pool.free.is_empty() && pool.in_use.is_empty());
    }
}

mod release_canvas_render_target {
    use super::*;

    #[test]
    fn moves_an_acquired_target_back_to_the_free_list() {
        let canvas = create_test_canvas();
        let mut pool = create_test_pool(&canvas);
        let target = acquire_canvas_render_target(&mut pool, 1.0, 1.0);
        release_canvas_render_target(&mut pool, &target);
        assert!(pool.in_use.is_empty());
        assert!(Arc::ptr_eq(&pool.free[0], &target));
    }
}
