use flight_effects::{FilmGrainEffect, create_film_grain_effect};
use flight_effects_canvas::*;

use crate::support::*;

const GRAY: [u8; 4] = [128, 128, 128, 255];

fn grain(effect: &FilmGrainEffect) -> Vec<u8> {
    let canvas = create_test_canvas();
    let source = create_test_target_filled(&canvas, 16, 16, GRAY);
    let dest = create_test_target(&canvas, 16, 16);
    let mut pool = create_test_pool(&canvas);
    apply_film_grain_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        &mut pool,
        effect,
    );
    assert!(pool.in_use.is_empty());
    assert_eq!(pool.free.len(), 1);
    return read_test_pixels(&dest);
}

fn effect(intensity: f32, seed: f32, size: f64) -> FilmGrainEffect {
    let mut effect = read_test_effect(&create_film_grain_effect());
    effect.intensity = Some(intensity);
    effect.seed = Some(seed);
    effect.size = Some(size);
    return effect;
}

mod apply_film_grain_effect_to_canvas {
    use super::*;

    #[test]
    fn overlays_deterministic_noise_for_a_seed() {
        let first = grain(&effect(1.0, 7.0, 1.0));
        assert_eq!(first, grain(&effect(1.0, 7.0, 1.0)));
        assert_ne!(first, grain(&effect(1.0, 8.0, 1.0)));
        let distinct: std::collections::BTreeSet<u8> =
            first.chunks(4).map(|pixel| pixel[0]).collect();
        assert!(distinct.len() > 8, "{distinct:?}");
        assert!(first.chunks(4).all(|pixel| pixel[3] == 255));
    }

    #[test]
    fn leaves_the_scene_alone_at_zero_intensity() {
        let pixels = grain(&effect(0.0, 7.0, 1.0));
        assert!(pixels.chunks(4).all(|pixel| pixel == GRAY));
    }

    #[test]
    fn grows_cells_with_the_size() {
        let pixels = grain(&effect(1.0, 7.0, 4.0));
        let at = |x: usize, y: usize| pixels[(y * 16 + x) * 4];
        assert_eq!(at(0, 0), at(3, 3));
        assert_eq!(at(4, 0), at(7, 3));
    }
}

mod canvas_film_grain_effect_runner {
    use super::*;

    #[test]
    fn grains_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 16, 16, GRAY);
        let dest = create_test_target(&canvas, 16, 16);
        let film = create_film_grain_effect();
        film.write().unwrap().intensity = Some(1.0);
        let mut pool = create_test_pool(&canvas);
        canvas_film_grain_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*film.read().unwrap(),
        );
        assert!(read_test_pixels(&dest).chunks(4).any(|pixel| pixel != GRAY));
    }
}

mod register_canvas_film_grain_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_film_grain_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "FilmGrainEffect"));
    }
}
