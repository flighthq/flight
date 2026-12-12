//! flight-compiler: target-native

use flight_host::AudioDeviceHandle;

use super::*;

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
