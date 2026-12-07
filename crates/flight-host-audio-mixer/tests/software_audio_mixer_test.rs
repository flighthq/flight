use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

use flight_host::{AudioBufferHandle, AudioDeviceHandle, AudioSourceHandle, ProviderRef};
use flight_host_audio_mixer::*;
use flight_media::{HostAudioDeviceCapability, HostAudioMixerCapability};

const RATE: f32 = 48_000.0;

struct Rig {
    buffer: AudioBufferHandle,
    device: HostAudioDeviceCapability,
    handle: AudioDeviceHandle,
    mixer: HostAudioMixerCapability,
    state: Arc<SoftwareAudioMixer>,
}

// One device and a four-frame stereo buffer: left 0.1..0.4, right 0.5..0.8.
fn rig() -> Rig {
    let provider: ProviderRef = Arc::new(());
    let state = create_software_audio_mixer(&provider);
    let capabilities = create_software_audio_mixer_capabilities(&state);
    let device = capabilities.device.unwrap();
    let handle = (device.create_device)(RATE);
    let left = Arc::new(RwLock::new(vec![0.1_f32, 0.2, 0.3, 0.4].into_boxed_slice()));
    let right = Arc::new(RwLock::new(vec![0.5_f32, 0.6, 0.7, 0.8].into_boxed_slice()));
    let buffer = (device.create_buffer)(handle, 2, 4, RATE, &[left, right]);
    return Rig {
        buffer,
        device,
        handle,
        mixer: capabilities.mixer.unwrap(),
        state,
    };
}

fn start(rig: &Rig) -> AudioSourceHandle {
    let source = (rig.device.create_source)(rig.handle, rig.buffer);
    (rig.device.start_source)(source, 0.0, 0.0);
    return source;
}

fn mix(rig: &Rig, frames: usize) -> Vec<f32> {
    let mut out = vec![9.0; frames * 2];
    mix_software_audio_frames(&mut out, &rig.state, rig.handle);
    return out;
}

fn assert_samples(actual: &[f32], expected: &[f32]) {
    assert_eq!(actual.len(), expected.len());
    for (actual_sample, expected_sample) in actual.iter().zip(expected) {
        assert!(
            (actual_sample - expected_sample).abs() < 1e-6,
            "{actual:?} != {expected:?}"
        );
    }
}

mod create_software_audio_mixer {
    use super::*;

    #[test]
    fn starts_with_no_devices_or_commands() {
        let provider: ProviderRef = Arc::new(());
        let state = create_software_audio_mixer(&provider);
        assert!(take_software_audio_mixer_commands(&state).is_empty());
        assert_eq!(
            get_software_audio_device_status(&state, AudioDeviceHandle(1)),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod create_software_audio_mixer_capabilities {
    use super::*;

    #[test]
    fn refuses_invalid_rates_buffers_and_foreign_handles() {
        let rig = rig();
        assert_eq!((rig.device.create_device)(0.0).0, 0);
        assert_eq!((rig.device.create_device)(f32::NAN).0, 0);
        let short = Arc::new(RwLock::new(vec![0.0_f32; 2].into_boxed_slice()));
        assert_eq!(
            (rig.device.create_buffer)(rig.handle, 1, 4, RATE, &[short]).0,
            0
        );
        assert_eq!(
            (rig.device.create_source)(AudioDeviceHandle(999), rig.buffer).0,
            0
        );
    }

    #[test]
    fn applies_gain_and_pan() {
        let rig = rig();
        let source = start(&rig);
        (rig.device.set_source_gain)(source, 0.5);
        (rig.device.set_source_pan)(source, 1.0);
        assert_samples(&mix(&rig, 2), &[0.0, 0.25, 0.0, 0.3]);
    }

    #[test]
    fn routes_through_master_and_bus_gain_and_fades_a_bus() {
        let rig = rig();
        let graph = (rig.mixer.create_mixer_graph)(rig.handle, 0.5);
        let bus = (rig.mixer.create_bus_node)(graph, 0.0, 0.0);
        let source = start(&rig);
        (rig.mixer.route_source_to_bus)(graph, source, bus);
        (rig.mixer.fade_bus_node_gain)(graph, bus, 1.0, 2.0 / RATE * 1_000.0);
        assert_samples(&mix(&rig, 3), &[0.0, 0.0, 0.05, 0.15, 0.15, 0.35]);
        (rig.mixer.route_source_to_default)(graph, source);
        assert_samples(&mix(&rig, 1), &[0.2, 0.4]);
    }
}

mod dispatch_software_audio_mixer_callbacks {
    use super::*;

    #[test]
    fn runs_a_completion_listener_once_and_only_when_dispatched() {
        let rig = rig();
        let source = start(&rig);
        let ended = Arc::new(AtomicUsize::new(0));
        let counter = ended.clone();
        (rig.device.on_source_ended)(
            source,
            Some(Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            })),
        );
        mix(&rig, 4);
        assert_eq!(ended.load(Ordering::SeqCst), 0);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        dispatch_software_audio_mixer_callbacks(&rig.state);
        assert_eq!(ended.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn skips_a_source_destroyed_after_it_ended() {
        let rig = rig();
        let source = start(&rig);
        (rig.device.on_source_ended)(source, Some(Arc::new(|| panic!("destroyed source"))));
        mix(&rig, 4);
        (rig.device.destroy_source)(source);
        dispatch_software_audio_mixer_callbacks(&rig.state);
    }
}

mod dispose_software_audio_mixer {
    use super::*;

    #[test]
    fn silences_output_and_makes_retained_capabilities_fail_closed() {
        let rig = rig();
        start(&rig);
        dispose_software_audio_mixer(&rig.state);
        assert_samples(&mix(&rig, 2), &[0.0; 4]);
        assert_eq!((rig.device.create_device)(RATE).0, 0);
        assert!(take_software_audio_mixer_commands(&rig.state).is_empty());
    }
}

mod get_software_audio_device_status {
    use super::*;

    #[test]
    fn is_pending_until_a_host_reports_and_invalid_once_destroyed() {
        let rig = rig();
        assert_eq!(
            get_software_audio_device_status(&rig.state, rig.handle),
            SoftwareAudioDeviceStatus::Pending
        );
        (rig.device.destroy_device)(rig.handle);
        assert_eq!(
            get_software_audio_device_status(&rig.state, rig.handle),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod mix_software_audio_frames {
    use super::*;

    #[test]
    fn interleaves_then_overwrites_the_rest_with_silence_and_advances_the_clock() {
        let rig = rig();
        start(&rig);
        assert_samples(
            &mix(&rig, 6),
            &[0.1, 0.5, 0.2, 0.6, 0.3, 0.7, 0.4, 0.8, 0.0, 0.0, 0.0, 0.0],
        );
        assert_eq!(
            (rig.device.get_device_time)(rig.handle),
            6.0 / f64::from(RATE)
        );
    }

    #[test]
    fn sums_sources_and_clamps_the_mix() {
        let rig = rig();
        start(&rig);
        start(&rig);
        assert_samples(&mix(&rig, 1), &[0.2, 1.0]);
    }
}

mod set_software_audio_device_sample_rate {
    use super::*;

    #[test]
    fn resamples_sources_to_the_rate_the_native_stream_opened_at() {
        let rig = rig();
        set_software_audio_device_sample_rate(&rig.state, rig.handle, RATE / 2.0);
        start(&rig);
        assert_samples(&mix(&rig, 3), &[0.1, 0.5, 0.3, 0.7, 0.0, 0.0]);
    }
}

mod set_software_audio_device_status {
    use super::*;

    #[test]
    fn records_the_outcome_for_a_live_device_only() {
        let rig = rig();
        let failed = SoftwareAudioDeviceStatus::Failed("no device".to_string());
        set_software_audio_device_status(&rig.state, rig.handle, failed.clone());
        set_software_audio_device_status(&rig.state, AudioDeviceHandle(999), failed.clone());
        assert_eq!(
            get_software_audio_device_status(&rig.state, rig.handle),
            failed
        );
        assert_eq!(
            get_software_audio_device_status(&rig.state, AudioDeviceHandle(999)),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod take_software_audio_mixer_commands {
    use super::*;

    #[test]
    fn returns_device_work_in_request_order_and_empties_the_queue() {
        let rig = rig();
        (rig.device.resume_device)(rig.handle);
        (rig.device.destroy_device)(rig.handle);
        let commands = take_software_audio_mixer_commands(&rig.state);
        assert!(matches!(
            commands[..],
            [
                SoftwareAudioCommand::Open(opened, RATE),
                SoftwareAudioCommand::Resume(resumed),
                SoftwareAudioCommand::Destroy(destroyed),
            ] if [opened, resumed, destroyed] == [rig.handle; 3]
        ));
        assert!(take_software_audio_mixer_commands(&rig.state).is_empty());
    }
}
