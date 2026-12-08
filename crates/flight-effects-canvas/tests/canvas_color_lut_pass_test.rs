use flight_adjustments::{ColorLut, sample_color_lut};
use flight_effects_canvas::*;

use crate::support::*;

// A two-cell LUT that inverts every channel.
fn invert_lut() -> ColorLut {
    let mut samples = Vec::new();
    for b in 0..2 {
        for g in 0..2 {
            for r in 0..2 {
                samples.extend([1.0 - r as f32, 1.0 - g as f32, 1.0 - b as f32]);
            }
        }
    }
    return ColorLut { size: 2, samples };
}

mod apply_color_lut_pass_to_canvas {
    use super::*;

    #[test]
    fn samples_every_pixel_and_keeps_alpha() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 2, 2, [255, 0, 51, 255]);
        let dest = create_test_target(&canvas, 2, 2);
        let lut = invert_lut();
        let mut rgb = [0.0_f32; 3];
        sample_color_lut(&lut, &mut rgb, 1.0, 0.0, 0.2);
        assert_eq!(
            rgb.map(|value| (value * 255.0).round() as u8),
            [0, 255, 204]
        );
        apply_color_lut_pass_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), &lut);
        assert_eq!(read_test_pixel(&dest, 1, 1), [0, 255, 204, 255]);
    }
}
