//! flight-compiler: target-native

use flight_host::AudioDeviceHandle;

use super::*;

mod explain_audio_device_effect {
    use super::*;

    #[test]
    fn says_whether_the_host_applies_the_effect_on_a_voice() {
        let (_, mut device) = audio_host();
        let filter: AudioEffectRef = create_audio_filter_effect();
        let delay: AudioEffectRef = create_audio_delay_effect();
        assert_eq!(
            explain_audio_device_effect(&device, &filter),
            AudioEffectExplanationReason::Ready
        );
        assert_eq!(
            explain_audio_device_effect(&device, &delay),
            AudioEffectExplanationReason::KindUnsupported
        );
        device.set_source_effects = None;
        assert_eq!(
            explain_audio_device_effect(&device, &filter),
            AudioEffectExplanationReason::EffectsUnsupported
        );
    }
}

mod resume_audio_device {
    use super::*;

    #[test]
    fn resumes_the_device_through_the_host() {
        let (state, device) = audio_host();
        resume_audio_device(&device, AudioDeviceHandle(3));
        assert_eq!(state.lock().unwrap().events, ["resume:3"]);
    }
}

mod suspend_audio_device {
    use super::*;

    #[test]
    fn suspends_the_device_through_the_host() {
        let (state, device) = audio_host();
        assert!(suspend_audio_device(&device, AudioDeviceHandle(3)));
        assert_eq!(state.lock().unwrap().events, ["suspend:3"]);
    }

    #[test]
    fn returns_false_when_the_host_cannot_suspend() {
        let (state, mut device) = audio_host();
        device.suspend_device = None;
        assert!(!suspend_audio_device(&device, AudioDeviceHandle(3)));
        assert!(state.lock().unwrap().events.is_empty());
    }
}
