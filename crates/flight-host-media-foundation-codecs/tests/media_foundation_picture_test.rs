use flight_host_media_foundation_codecs::*;

mod copy_media_foundation_picture_planes {
    use super::*;

    // A 3 x 3 picture in a 4-byte pitch over 4 coded rows: the padding columns and rows are left
    // behind, and NV12's interleaved chroma splits into U and V at half size rounded up.
    #[test]
    fn crops_an_nv12_picture_to_tight_i420_planes() {
        let mut data = vec![
            1, 2, 3, 99, //
            4, 5, 6, 99, //
            7, 8, 9, 99, //
            99, 99, 99, 99, //
        ];
        data.extend_from_slice(&[10, 20, 11, 21, 30, 40, 31, 41]);
        let (y, u, v) = copy_media_foundation_picture_planes(
            MediaFoundationPictureLayout::Nv12,
            &data,
            4,
            4,
            3,
            3,
        )
        .unwrap();
        assert_eq!(&*y, &[1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(&*u, &[10, 11, 30, 31]);
        assert_eq!(&*v, &[20, 21, 40, 41]);
    }

    #[test]
    fn copies_an_i420_picture_with_half_pitch_chroma() {
        let mut data = vec![
            1, 2, 99, 99, //
            3, 4, 99, 99, //
        ];
        data.extend_from_slice(&[5, 99]);
        data.extend_from_slice(&[6, 99]);
        let (y, u, v) = copy_media_foundation_picture_planes(
            MediaFoundationPictureLayout::I420,
            &data,
            4,
            2,
            2,
            2,
        )
        .unwrap();
        assert_eq!(&*y, &[1, 2, 3, 4]);
        assert_eq!(&*u, &[5]);
        assert_eq!(&*v, &[6]);
    }

    #[test]
    fn refuses_a_buffer_shorter_than_its_layout() {
        let data = vec![0u8; 4 * 4 + 4];
        assert!(
            copy_media_foundation_picture_planes(
                MediaFoundationPictureLayout::Nv12,
                &data,
                4,
                4,
                4,
                4
            )
            .is_none()
        );
    }

    #[test]
    fn refuses_a_visible_size_beyond_the_coded_one() {
        let data = vec![0u8; 64];
        let copy = |pitch, coded_height, width, height| {
            return copy_media_foundation_picture_planes(
                MediaFoundationPictureLayout::Nv12,
                &data,
                pitch,
                coded_height,
                width,
                height,
            );
        };
        assert!(copy(4, 4, 5, 4).is_none());
        assert!(copy(4, 4, 4, 5).is_none());
        assert!(copy(4, 4, 0, 4).is_none());
    }
}
