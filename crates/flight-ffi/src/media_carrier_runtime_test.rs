use super::*;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

fn audio_device_host(destroyed: Arc<AtomicI32>) -> flight_sdk::HostAudioDeviceCapability {
    return flight_sdk::HostAudioDeviceCapability {
        provider: Arc::new(()),
        create_buffer: Arc::new(|_, _, _, _, _| flight_sdk::AudioBufferHandle(1)),
        create_device: Arc::new(|sample_rate| flight_sdk::AudioDeviceHandle(sample_rate as i32)),
        create_source: Arc::new(|_, _| flight_sdk::AudioSourceHandle(1)),
        destroy_buffer: Arc::new(|_| {}),
        destroy_device: Arc::new(move |device| destroyed.store(device.0, Ordering::SeqCst)),
        destroy_source: Arc::new(|_| {}),
        fade_source_gain: Some(Arc::new(|_, _, _| {})),
        get_device_time: Arc::new(|_| 0.0),
        on_source_ended: Arc::new(|_, _| {}),
        resume_device: Arc::new(|_| {}),
        set_source_gain: Arc::new(|_, _| {}),
        set_source_pan: Arc::new(|_, _| {}),
        set_source_playback_rate: Arc::new(|_, _| {}),
        start_source: Arc::new(|_, _, _| {}),
        stop_source: Arc::new(|_| {}),
    };
}

fn audio_mixer_host(created_device: Arc<AtomicI32>) -> flight_sdk::HostAudioMixerCapability {
    return flight_sdk::HostAudioMixerCapability {
        provider: Arc::new(()),
        create_mixer_graph: Arc::new(move |device, _| {
            created_device.store(device.0, Ordering::SeqCst);
            flight_sdk::AudioMixerGraphHandle(1)
        }),
        destroy_mixer_graph: Arc::new(|_| {}),
        create_bus_node: Arc::new(|_, _, _| flight_sdk::AudioBusNodeHandle(1)),
        destroy_bus_node: Arc::new(|_, _| {}),
        set_bus_node_gain: Arc::new(|_, _, _| {}),
        set_bus_node_pan: Arc::new(|_, _, _| {}),
        fade_bus_node_gain: Arc::new(|_, _, _, _| {}),
        set_master_gain: Arc::new(|_, _| {}),
        route_source_to_bus: Arc::new(|_, _, _| {}),
        unroute_source: Arc::new(|_, _| {}),
        route_source_to_default: Arc::new(|_, _| {}),
    };
}

#[test]
fn audio_device_handle_reaches_a_mixer_consumer_and_destroys_once() {
    unsafe {
        let destroyed = Arc::new(AtomicI32::new(0));
        let created_device = Arc::new(AtomicI32::new(0));
        let audio_host = audio_device_host(destroyed.clone());
        let mixer_host = audio_mixer_host(created_device.clone());

        assert!(flight_create_audio_device_handle(std::ptr::null(), 48_000.0).is_null());
        let device = flight_create_audio_device_handle(&audio_host, 48_000.0);
        assert!(!device.is_null());
        assert_eq!((*device).0, 48_000);

        let mixer = flight_create_audio_mixer(&mixer_host, device, std::ptr::null());
        assert!(!mixer.is_null());
        assert_eq!(created_device.load(Ordering::SeqCst), 48_000);
        assert_eq!(flight_set_audio_mixer_master_gain(&mixer_host, mixer, 0.25), 0.25);

        flight_destroy_audio_mixer(&mixer_host, mixer);
        flight_free_audio_mixer_ref(mixer.cast());
        flight_destroy_audio_device(&audio_host, device);
        assert_eq!(destroyed.load(Ordering::SeqCst), 48_000);
        flight_free_audio_device_handle(device);
    }
}
