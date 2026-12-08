use flight_effects::{EffectSourceMode, create_drop_shadow_effect, create_outer_glow_effect};
use flight_effects_canvas::*;

use crate::support::*;

mod compute_drop_shadow_effect_css {
    use super::*;

    #[test]
    fn emits_the_default_drop_shadow_string() {
        let effect = read_test_effect(&create_drop_shadow_effect());
        assert_eq!(
            compute_drop_shadow_effect_css(&effect).as_deref(),
            Some("drop-shadow(3px 3px 4px rgba(0,0,0,1.000))")
        );
    }

    #[test]
    fn reads_packed_rgba_and_folds_its_alpha_into_the_effect_alpha() {
        let mut effect = read_test_effect(&create_drop_shadow_effect());
        effect.alpha = Some(0.5);
        effect.color = Some(0x9d55ff80);
        assert_eq!(
            compute_drop_shadow_effect_css(&effect).as_deref(),
            Some("drop-shadow(3px 3px 4px rgba(157,85,255,0.251))")
        );
    }

    #[test]
    fn has_no_css_for_hide_knockout_or_an_anisotropic_blur() {
        for mode in [EffectSourceMode::Hide, EffectSourceMode::Knockout] {
            let mut effect = read_test_effect(&create_drop_shadow_effect());
            effect.source_mode = Some(mode);
            assert!(compute_drop_shadow_effect_css(&effect).is_none());
        }
        let mut effect = read_test_effect(&create_drop_shadow_effect());
        effect.blur_x = Some(2.0);
        assert!(compute_drop_shadow_effect_css(&effect).is_none());
    }

    #[test]
    fn rounds_offsets_half_up_and_prints_fractional_blur() {
        let mut effect = read_test_effect(&create_drop_shadow_effect());
        effect.angle = Some(180.0);
        effect.distance = Some(2.5);
        effect.blur_x = Some(1.5);
        effect.blur_y = Some(1.5);
        assert_eq!(
            compute_drop_shadow_effect_css(&effect).as_deref(),
            Some("drop-shadow(-2px 0px 1.5px rgba(0,0,0,1.000))")
        );
    }
}

mod compute_outer_glow_effect_css {
    use super::*;

    #[test]
    fn emits_the_default_outer_glow_string() {
        let effect = read_test_effect(&create_outer_glow_effect());
        assert_eq!(
            compute_outer_glow_effect_css(&effect).as_deref(),
            Some("drop-shadow(0px 0px 6px rgba(255,0,0,1.000))")
        );
    }

    #[test]
    fn has_no_css_for_non_draw_source_modes() {
        for mode in [EffectSourceMode::Hide, EffectSourceMode::Knockout] {
            let mut effect = read_test_effect(&create_outer_glow_effect());
            effect.source_mode = Some(mode);
            assert!(compute_outer_glow_effect_css(&effect).is_none());
        }
    }
}
