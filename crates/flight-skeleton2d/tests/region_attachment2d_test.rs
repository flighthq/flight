//! flight-compiler: target-native

use flight_skeleton2d::contract::*;

use crate::support::*;

mod compute_skeleton_2d_region_attachment_vertices {
    use super::*;

    fn translated_skeleton(x: f64, y: f64, rotation: f64) -> Skeleton2D {
        let mut root = bone();
        root.x = x;
        root.y = y;
        root.rotation = rotation;
        let mut value = skeleton(vec![root], None);
        compute_skeleton_2d_world_transforms(&mut value);
        return value;
    }

    #[test]
    fn offsets_a_region_rect_by_the_bone_translation() {
        let attachment = region(4.0, 2.0);
        let mut out = [0.0f32; 8];
        compute_skeleton_2d_region_attachment_vertices(
            &mut out,
            &attachment,
            &translated_skeleton(10.0, 20.0, 0.0),
            0,
        );
        assert_eq!(vertex_at(&out, 0), (8.0, 19.0));
        assert_eq!(vertex_at(&out, 1), (8.0, 21.0));
        assert_eq!(vertex_at(&out, 2), (12.0, 21.0));
        assert_eq!(vertex_at(&out, 3), (12.0, 19.0));
    }

    #[test]
    fn rotates_the_region_rect_through_a_ninety_degree_bone() {
        let attachment = region(4.0, 2.0);
        let mut out = [0.0f32; 8];
        compute_skeleton_2d_region_attachment_vertices(
            &mut out,
            &attachment,
            &translated_skeleton(0.0, 0.0, 90.0),
            0,
        );
        assert!(close(f64::from(out[0]), 1.0) && close(f64::from(out[1]), -2.0));
        assert!(close(f64::from(out[2]), -1.0) && close(f64::from(out[3]), -2.0));
    }

    #[test]
    fn applies_the_region_local_offset_and_scale_on_top_of_the_bone() {
        let mut attachment = region(2.0, 2.0);
        attachment.x = 5.0;
        attachment.scale_x = 2.0;
        let mut out = [0.0f32; 8];
        compute_skeleton_2d_region_attachment_vertices(
            &mut out,
            &attachment,
            &translated_skeleton(0.0, 0.0, 0.0),
            0,
        );
        assert!(close(f64::from(out[0]), 3.0) && close(f64::from(out[1]), -1.0));
        assert!(close(f64::from(out[4]), 7.0) && close(f64::from(out[5]), 1.0));
    }

    #[test]
    fn leaves_out_untouched_for_a_bone_index_outside_the_buffer() {
        let attachment = region(2.0, 2.0);
        let mut out = [7.0f32; 8];
        compute_skeleton_2d_region_attachment_vertices(
            &mut out,
            &attachment,
            &translated_skeleton(0.0, 0.0, 0.0),
            4,
        );
        assert_eq!(out, [7.0f32; 8]);
    }
}

mod region_attachment_2d_kind {
    use super::*;

    #[test]
    fn returns_the_region_attachment_kind() {
        assert_eq!(region_attachment_2d_kind(), "RegionAttachment2D");
        assert_eq!(region_attachment_2d_kind(), REGION_ATTACHMENT_2D_KIND);
    }
}
