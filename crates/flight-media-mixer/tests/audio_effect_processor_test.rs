use flight_audio_effects::{
    AudioFilterType, create_audio_compressor_effect, create_audio_delay_effect,
    create_audio_filter_effect, create_audio_reverb_effect,
};
use flight_media_mixer::*;

const RATE: f32 = 48_000.0;

fn assert_samples(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?}");
    for (actual, expected) in actual.iter().zip(expected) {
        assert!((actual - expected).abs() < 1e-5, "{actual} != {expected}");
    }
}

mod create_software_audio_compressor_effect_processor {
    use super::*;

    #[test]
    fn retains_gain_reduction_when_threshold_changes() {
        let compressor = create_audio_compressor_effect();
        let mut params = compressor.write().unwrap();
        params.attack = 0.0;
        params.release = 1.0;
        params.knee = 0.0;
        let mut processor =
            create_software_audio_compressor_effect_processor(&*params, RATE).unwrap();
        let mut peak = [1.0; 2];
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut peak);
        assert!(peak[0] < 0.5);
        params.threshold = 0.0;
        SoftwareAudioEffectProcessor::update(&mut *processor, &*params, RATE);
        let mut next = [1.0; 2];
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut next);
        assert!(next[0] > peak[0] && next[0] < 0.5);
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
    fn retains_filter_history_across_frequency_changes() {
        let filter = create_audio_filter_effect();
        let mut params = filter.write().unwrap();
        let mut processor = create_software_audio_filter_effect_processor(&*params, RATE).unwrap();
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut [1.0, 0.0]);
        params.frequency = 2000.0;
        SoftwareAudioEffectProcessor::update(&mut *processor, &*params, RATE);
        let mut next = [0.0; 2];
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut next);
        assert!(next[0] > 0.0);
        assert_eq!(next[1], 0.0);
    }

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

mod create_software_audio_reverb_effect_processor {
    use super::*;

    #[test]
    fn moving_from_zero_pre_delay_can_read_earlier_input() {
        let room = create_audio_reverb_effect();
        let mut params = room.write().unwrap();
        params.pre_delay = 0.0;
        params.mix = 1.0;
        let mut processor = create_software_audio_reverb_effect_processor(&*params, RATE).unwrap();
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut [1.0, 0.5]);
        params.pre_delay = 1.0 / RATE;
        SoftwareAudioEffectProcessor::update(&mut *processor, &*params, RATE);
        let mut next = [0.0; 2];
        SoftwareAudioEffectProcessor::process(&mut *processor, &mut next);
        assert_samples(&next, &[0.25, 0.125]);
    }
}
