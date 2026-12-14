use super::*;

mod create_audio_emitter {
    use super::*;

    #[test]
    fn is_an_omnidirectional_inverse_distance_emitter_at_the_origin() {
        let emitter = create_audio_emitter();
        let emitter = emitter.read().unwrap();
        assert_eq!(emitter.distance_model, AudioDistanceModel::Inverse);
        assert_eq!(emitter.reference_distance, 1.0);
        assert_eq!(emitter.max_distance, 10_000.0);
        assert_eq!(emitter.rolloff, 1.0);
        assert_eq!(emitter.cone_inner_angle, 360.0);
        assert_eq!(emitter.cone_outer_angle, 360.0);
        assert_eq!(emitter.cone_outer_gain, 0.0);
        assert_eq!(
            (
                emitter.direction_x,
                emitter.direction_y,
                emitter.direction_z
            ),
            (0.0, 0.0, 0.0)
        );
        assert_eq!((emitter.x, emitter.y, emitter.z), (0.0, 0.0, 0.0));
    }
}

mod create_audio_listener {
    use super::*;

    #[test]
    fn faces_negative_z_with_positive_y_up_at_the_origin() {
        let listener = create_audio_listener();
        let listener = listener.read().unwrap();
        assert_eq!(
            (listener.forward_x, listener.forward_y, listener.forward_z),
            (0.0, 0.0, -1.0)
        );
        assert_eq!(
            (listener.up_x, listener.up_y, listener.up_z),
            (0.0, 1.0, 0.0)
        );
        assert_eq!((listener.x, listener.y, listener.z), (0.0, 0.0, 0.0));
    }
}

mod initialize_audio_emitter {
    use super::*;

    #[test]
    fn restores_the_defaults() {
        let emitter = create_audio_emitter();
        let mut emitter = emitter.write().unwrap();
        emitter.rolloff = 4.0;
        emitter.distance_model = AudioDistanceModel::Linear;
        initialize_audio_emitter(&mut emitter);
        assert_eq!(emitter.rolloff, 1.0);
        assert_eq!(emitter.distance_model, AudioDistanceModel::Inverse);
    }
}

mod initialize_audio_listener {
    use super::*;

    #[test]
    fn restores_the_defaults() {
        let listener = create_audio_listener();
        let mut listener = listener.write().unwrap();
        listener.forward_z = 1.0;
        listener.x = 3.0;
        initialize_audio_listener(&mut listener);
        assert_eq!(listener.forward_z, -1.0);
        assert_eq!(listener.x, 0.0);
    }
}
