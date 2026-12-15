use flight_audio_effects::{
    AudioFilterType, create_audio_delay_effect, create_audio_filter_effect,
};
use flight_media_mixer::*;

const RATE: f32 = 48_000.0;

fn assert_samples(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?}");
    for (actual, expected) in actual.iter().zip(expected) {
        assert!((actual - expected).abs() < 1e-5, "{actual} != {expected}");
    }
}

mod create_software_audio_delay_effect_processor {
    use super::*;

    #[test]
    fn builds_a_delay_line_for_a_delay_and_declines_other_kinds() {
        let delay = create_audio_delay_effect();
        {
            let mut delay = delay.write().unwrap();
            delay.delay_time = 1.0 / RATE;
            delay.feedback = 0.0;
            delay.mix = 1.0;
        }
        let mut processor =
            create_software_audio_delay_effect_processor(&*delay.read().unwrap(), RATE).unwrap();
        let mut frames = [1.0_f32, 1.0, 0.0, 0.0];
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut frames);
        // Fully wet: the impulse comes out one frame later.
        assert_samples(&frames, &[0.0, 0.0, 1.0, 1.0]);
        let filter = create_audio_filter_effect();
        assert!(
            create_software_audio_delay_effect_processor(&*filter.read().unwrap(), RATE).is_none()
        );
    }
}

mod create_software_audio_filter_effect_processor {
    use super::*;

    #[test]
    fn builds_a_filter_for_a_filter_and_declines_other_kinds() {
        let filter = create_audio_filter_effect();
        filter.write().unwrap().filter_type = AudioFilterType::HighPass;
        let mut processor =
            create_software_audio_filter_effect_processor(&*filter.read().unwrap(), RATE).unwrap();
        let mut frames = vec![1.0_f32; 9_600];
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut frames);
        // A high-pass removes a steady level once it settles.
        assert!(frames[frames.len() - 1].abs() < 1e-3);
        let delay = create_audio_delay_effect();
        assert!(
            create_software_audio_filter_effect_processor(&*delay.read().unwrap(), RATE).is_none()
        );
    }
}
