use flight_effects_canvas::*;

use crate::support::*;

mod apply_color_matrix_pass_to_canvas {
    use super::*;

    #[test]
    fn writes_the_source_under_the_matrix() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 2, 1, [100, 50, 20, 255]);
        let dest = create_test_target(&canvas, 2, 1);
        let mut invert = [0.0_f32; 20];
        (invert[0], invert[4], invert[6], invert[9]) = (-1.0, 1.0, -1.0, 1.0);
        (invert[12], invert[14], invert[18]) = (-1.0, 1.0, 1.0);
        apply_color_matrix_pass_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), &invert);
        assert_eq!(read_test_pixel(&dest, 1, 0), [155, 205, 235, 255]);
    }
}

mod apply_color_matrix_to_image_data_bytes {
    use super::*;

    #[test]
    fn scales_the_bias_column_to_bytes_and_clamps() {
        let mut matrix = [0.0_f32; 20];
        (matrix[0], matrix[4], matrix[6], matrix[12], matrix[18]) = (1.0, 0.5, 2.0, 1.0, 1.0);
        let mut data = [10_u8, 200, 30, 255];
        apply_color_matrix_to_image_data_bytes(&mut data, 1, &matrix);
        assert_eq!(data, [138, 255, 30, 255]);
    }

    #[test]
    fn rounds_half_to_even_like_a_clamped_byte_store() {
        let mut matrix = [0.0_f32; 20];
        (matrix[0], matrix[6], matrix[12], matrix[18]) = (0.5, 0.5, 0.5, 1.0);
        let mut data = [5_u8, 7, 9, 255];
        apply_color_matrix_to_image_data_bytes(&mut data, 1, &matrix);
        assert_eq!(data, [2, 4, 4, 255]);
    }

    #[test]
    fn transforms_every_pixel_in_the_run() {
        let mut matrix = [0.0_f32; 20];
        matrix[18] = 1.0;
        matrix[4] = 1.0;
        let mut data = [0_u8, 0, 0, 255, 9, 9, 9, 255];
        apply_color_matrix_to_image_data_bytes(&mut data, 2, &matrix);
        assert_eq!(data, [255, 0, 0, 255, 255, 0, 0, 255]);
    }
}
