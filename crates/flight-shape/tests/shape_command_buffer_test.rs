//! flight-compiler: target-native

use crate::support::*;
use flight_shape::contract::*;
use std::sync::Arc;

const PACKED: &[f64] = &[
    9., 3., 2., 0., 1., 2., 3., 4., 5., 6., 1., 120., 7., 1., -2.5, 1., 128640., 2., 1., 3., 1.,
    2., 3., 4., 5., 6., 0.,
];

mod read_shape_command_buffer {
    use super::*;
    #[test]
    fn decodes_all_tags_and_retains_texture_identity() {
        let textures = [texture()];
        let mut out = vec![];
        assert!(read_shape_command_buffer(&mut out, PACKED, &textures));
        assert!(matches!(&out[8], ShapeCommandToken::Texture(t) if Arc::ptr_eq(t,&textures[0])));
        let mut copy = vec![0.; PACKED.len()];
        assert_eq!(
            write_shape_command_buffer(&mut copy, &out, &textures),
            PACKED.len()
        );
        assert_eq!(copy, PACKED);
        assert!(read_shape_command_buffer(&mut out, &[0.], &[]));
        assert!(out.is_empty());
    }
    #[test]
    fn rejects_truncation_invalid_tags_lengths_and_unresolved_textures_atomically() {
        let textures = [texture()];
        let mut out = vec![number(42.)];
        for n in 0..PACKED.len() {
            assert!(!read_shape_command_buffer(
                &mut out,
                &PACKED[..n],
                &textures
            ));
        }
        for (index, value) in [
            (0, f64::INFINITY),
            (1, 9.),
            (10, -1.),
            (12, 6.),
            (13, 2.),
            (16, 55296.),
            (17, 0.5),
            (26, 1.),
        ] {
            let mut data = PACKED.to_vec();
            data[index] = value;
            assert!(!read_shape_command_buffer(&mut out, &data, &textures));
        }
        assert!(!read_shape_command_buffer(&mut out, &[0., 1.], &[]));
        assert!(matches!(out.as_slice(), [ShapeCommandToken::Number(42.)]));
    }
}

mod write_shape_command_buffer {
    use super::*;
    #[test]
    fn measures_then_writes_exact_slots_without_partial_updates() {
        let textures = [texture()];
        let commands = [
            string("x"),
            number(7.),
            null_token(),
            ShapeCommandToken::Boolean(true),
            number(-2.5),
            string("🚀"),
            numbers(&[1., 3.]),
            ShapeCommandToken::Matrix(matrix(1., 2., 3., 4., 5., 6.)),
            ShapeCommandToken::Texture(textures[0].clone()),
        ];
        let mut out = vec![42.; PACKED.len() + 1];
        assert_eq!(
            write_shape_command_buffer(&mut [], &commands, &textures),
            PACKED.len()
        );
        assert_eq!(
            write_shape_command_buffer(&mut out[..2], &commands, &textures),
            PACKED.len()
        );
        assert_eq!(write_shape_command_buffer(&mut out, &commands, &[]), 0);
        assert_eq!(
            write_shape_command_buffer(&mut out, &commands[..4], &textures),
            0
        );
        assert!(out.iter().all(|x| *x == 42.));
        assert_eq!(
            write_shape_command_buffer(&mut out, &commands, &textures),
            PACKED.len()
        );
        assert_eq!(&out[..PACKED.len()], PACKED);
        assert_eq!(out[PACKED.len()], 42.);
    }
}
