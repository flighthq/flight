use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use flight_host::AudioDeviceHandle;
use flight_host_cpal::contract::*;
use flight_media::HostAudioDeviceCapability;

fn device_capability(host: &CpalHost) -> HostAudioDeviceCapability {
    return get_cpal_host_audio_capabilities(host)
        .device
        .clone()
        .unwrap();
}

// Pumps until `done`, for at most two seconds.
fn pump_until(host: &mut CpalHost, mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        pump_cpal_host(host);
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return false;
}

mod create_cpal_host {
    use super::*;

    #[test]
    fn provides_device_mixer_and_stream_capabilities_without_opening_a_device() {
        let host = create_cpal_host();
        let capabilities = get_cpal_host_audio_capabilities(&host);
        assert!(capabilities.device.is_some());
        assert!(capabilities.mixer.is_some());
        assert!(capabilities.stream.is_some());
        assert!(flight_media::contract::explain_host_audio_stream(capabilities).is_present);
    }
}

mod destroy_cpal_host {
    use super::*;

    #[test]
    fn makes_retained_capabilities_fail_closed() {
        let host = create_cpal_host();
        let device = device_capability(&host);
        destroy_cpal_host(host);
        assert_eq!((device.create_device)(48_000.0).0, 0);
    }
}

mod get_cpal_host_audio_capabilities {
    use super::*;

    #[test]
    fn lends_every_capability_with_one_provider() {
        let host = create_cpal_host();
        let capabilities = get_cpal_host_audio_capabilities(&host);
        let provider = &capabilities.device.as_ref().unwrap().provider;
        assert!(Arc::ptr_eq(
            provider,
            &capabilities.mixer.as_ref().unwrap().provider
        ));
        assert!(Arc::ptr_eq(
            provider,
            &capabilities.stream.as_ref().unwrap().provider
        ));
    }
}

mod get_cpal_host_audio_device_status {
    use super::*;

    #[test]
    fn is_pending_before_the_first_pump_and_invalid_for_an_unknown_handle() {
        let host = create_cpal_host();
        let handle = (device_capability(&host).create_device)(48_000.0);
        assert_eq!(
            get_cpal_host_audio_device_status(&host, handle),
            SoftwareAudioDeviceStatus::Pending
        );
        assert_eq!(
            get_cpal_host_audio_device_status(&host, AudioDeviceHandle(999)),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod pump_cpal_host {
    use super::*;

    #[test]
    fn drains_a_queued_stream_on_the_default_device() {
        let mut host = create_cpal_host();
        let device = device_capability(&host);
        let stream_host = get_cpal_host_audio_capabilities(&host)
            .stream
            .clone()
            .unwrap();
        let handle = (device.create_device)(48_000.0);
        pump_cpal_host(&mut host);
        match get_cpal_host_audio_device_status(&host, handle) {
            SoftwareAudioDeviceStatus::Ready => {}
            SoftwareAudioDeviceStatus::Failed(message) => {
                eprintln!("SKIPPED drains_a_queued_stream_on_the_default_device: {message}");
                return;
            }
            status => panic!("a pumped device is ready or failed, not {status:?}"),
        }

        // Playing a stream resumes the device, so the native callback drains the queue unprompted.
        let stream = flight_media::create_audio_stream(1, 24_000.0);
        assert!(flight_media::play_audio_stream(
            &device,
            &stream_host,
            handle,
            &stream
        ));
        assert!(flight_media::queue_audio_stream_samples(
            &stream,
            &[0.0; 2_400]
        ));
        assert!(
            pump_until(&mut host, || {
                flight_media::get_audio_stream_pending_length(&stream) == 0
            }),
            "the native stream never drained the queue"
        );
        assert_eq!(flight_media::get_audio_stream_position(&stream), 2_400);
        flight_media::destroy_audio_stream(&stream);
    }

    #[test]
    fn plays_a_silent_source_to_completion_on_the_default_device() {
        let mut host = create_cpal_host();
        let device = device_capability(&host);
        // No device runs at this rate, so the source also proves that the requested rate is optional.
        let handle = (device.create_device)(12_345.0);
        pump_cpal_host(&mut host);
        match get_cpal_host_audio_device_status(&host, handle) {
            SoftwareAudioDeviceStatus::Ready => {}
            SoftwareAudioDeviceStatus::Failed(message) => {
                eprintln!("SKIPPED plays_a_silent_source_to_completion: {message}");
                return;
            }
            status => panic!("a pumped device is ready or failed, not {status:?}"),
        }

        let silence = Arc::new(RwLock::new(vec![0.0_f32; 4_800].into_boxed_slice()));
        let buffer = (device.create_buffer)(handle, 1, 4_800, 48_000.0, &[silence]);
        let source = (device.create_source)(handle, buffer);
        let ended = Arc::new(AtomicBool::new(false));
        let flag = ended.clone();
        (device.on_source_ended)(
            source,
            Some(Arc::new(move || flag.store(true, Ordering::SeqCst))),
        );
        (device.start_source)(source, 0.0, 0.0);
        assert_eq!((device.get_device_time)(handle), 0.0);

        let started = Instant::now();
        (device.resume_device)(handle);
        assert!(
            pump_until(&mut host, || ended.load(Ordering::SeqCst)),
            "the native stream never consumed the source"
        );
        // The device clock counts seconds at the native rate, so it cannot outrun real time by much.
        let clock = (device.get_device_time)(handle);
        assert!(clock >= 0.1, "{clock}");
        assert!(clock < started.elapsed().as_secs_f64() + 1.0, "{clock}");
    }

    #[test]
    fn skips_a_device_destroyed_before_it_was_opened() {
        let mut host = create_cpal_host();
        let device = device_capability(&host);
        let handle = (device.create_device)(48_000.0);
        (device.destroy_device)(handle);
        pump_cpal_host(&mut host);
        assert_eq!(
            get_cpal_host_audio_device_status(&host, handle),
            SoftwareAudioDeviceStatus::Invalid
        );
    }
}

mod write_cpal_output_frames {
    use super::*;

    #[test]
    fn averages_for_mono_copies_stereo_and_silences_other_channels() {
        let frames = [0.5_f32, -0.25, 1.0, 0.0];

        let mut mono = [9.0_f32; 2];
        write_cpal_output_frames(&mut mono, 1, &frames);
        assert_eq!(mono, [0.125, 0.5]);

        let mut stereo = [9.0_f32; 4];
        write_cpal_output_frames(&mut stereo, 2, &frames);
        assert_eq!(stereo, frames);

        let mut quad = [9.0_f32; 8];
        write_cpal_output_frames(&mut quad, 4, &frames);
        assert_eq!(quad, [0.5, -0.25, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn silences_unsigned_formats_at_their_midpoint() {
        let mut out = [0_u16; 4];
        write_cpal_output_frames(&mut out, 2, &[0.0, 0.0]);
        assert_eq!(out, [32_768; 4]);
    }
}
