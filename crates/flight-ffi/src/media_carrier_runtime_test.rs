use super::*;
use crate::host_loan_test_support::HostLoanForTest;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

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
        suspend_device: None,
        set_source_effects: None,
        is_source_effect_kind_supported: None,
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
        set_bus_node_parent: None,
        set_bus_node_send: None,
        set_graph_listener: None,
        set_source_send: None,
        set_source_emitter: None,
        update_mixer_graph: None,
        set_bus_node_effects: None,
        is_effect_kind_supported: None,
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
        let device = flight_create_audio_device_handle(audio_host.lend_for_test(), 48_000.0);
        assert!(!device.is_null());
        assert_eq!((*device).0, 48_000);

        let mixer = flight_create_audio_mixer(mixer_host.lend_for_test(), device, std::ptr::null());
        assert!(!mixer.is_null());
        assert_eq!(created_device.load(Ordering::SeqCst), 48_000);
        assert_eq!(
            flight_set_audio_mixer_master_gain(mixer_host.lend_for_test(), mixer, 0.25),
            0.25
        );

        flight_destroy_audio_mixer(mixer_host.lend_for_test(), mixer);
        flight_free_audio_mixer_ref(mixer.cast());
        flight_destroy_audio_device(audio_host.lend_for_test(), device);
        assert_eq!(destroyed.load(Ordering::SeqCst), 48_000);
        flight_free_audio_device_handle(device);
    }
}

#[test]
fn active_channel_vector_clones_an_owned_handle_for_channel_consumers() {
    unsafe {
        let destroyed = Arc::new(AtomicI32::new(0));
        let created_device = Arc::new(AtomicI32::new(0));
        let audio_host = audio_device_host(destroyed.clone());
        let mixer_host = audio_mixer_host(created_device);
        let device = flight_create_audio_device_handle(audio_host.lend_for_test(), 48_000.0);
        let mixer = flight_create_audio_mixer(mixer_host.lend_for_test(), device, std::ptr::null());
        let bus = flight_create_audio_bus();
        let buffer = flight_create_audio_buffer(4, 1, 48_000.0);
        let resource = flight_create_audio_resource(buffer);
        let channel = flight_play_audio_resource(
            audio_host.lend_for_test(),
            device,
            resource,
            std::ptr::null(),
        );
        assert!(!channel.is_null());
        flight_route_audio_channel_to_mixer_bus(mixer_host.lend_for_test(), mixer, channel, bus);

        let channels = flight_vec_ref_audio_channel_create();
        assert!(flight_vec_ref_audio_channel_clone(std::ptr::null(), 0).is_null());
        flight_get_audio_mixer_active_channels(channels, mixer);
        assert_eq!(flight_vec_ref_audio_channel_len(channels), 1);
        assert!(flight_vec_ref_audio_channel_clone(channels, 1).is_null());
        let tag = (*channels).tag;
        (*channels).tag = 0;
        assert!(flight_vec_ref_audio_channel_clone(channels, 0).is_null());
        (*channels).tag = tag;
        let owned = flight_vec_ref_audio_channel_clone(channels, 0);
        assert!(!owned.is_null());
        assert_eq!(flight_get_audio_channel_current_time(owned.cast()), 0.0);

        flight_vec_ref_audio_channel_free(channels);
        flight_unroute_audio_channel_from_mixer_bus(mixer_host.lend_for_test(), mixer, channel);
        flight_destroy_audio_mixer(mixer_host.lend_for_test(), mixer);
        flight_destroy_audio_channel(channel);
        flight_free_audio_channel_ref(channel.cast());
        flight_free_audio_channel_ref(owned);
        flight_free_audio_bus_ref(bus.cast());
        flight_free_audio_mixer_ref(mixer.cast());
        flight_free_audio_resource_ref(resource.cast());
        flight_free_audio_buffer_ref(buffer.cast());
        flight_destroy_audio_device(audio_host.lend_for_test(), device);
        flight_free_audio_device_handle(device);
        assert_eq!(destroyed.load(Ordering::SeqCst), 48_000);
    }
}

fn video_host() -> flight_sdk::HostVideoCapability {
    flight_sdk::HostVideoCapability {
        provider: Arc::new(()),
        add_ended_listener: None,
        attach_stream: None,
        can_play_type: Arc::new(|_| true),
        create_object_url: None,
        create_video_element: None,
        get_current_time: None,
        get_duration: Some(Arc::new(|_| 4.0)),
        get_height: None,
        get_loop: None,
        get_muted: None,
        get_playback_rate: None,
        get_volume: None,
        get_width: None,
        is_ready: None,
        load_url: None,
        pause: None,
        play: None,
        release_element: None,
        remove_ended_listener: None,
        revoke_object_url: None,
        set_current_time: None,
        set_loop: None,
        set_muted: None,
        set_playback_rate: None,
        set_volume: None,
    }
}

#[test]
fn owned_video_resource_moves_into_ref_and_reaches_playback() {
    unsafe {
        assert!(flight_video_resource_into_ref(std::ptr::null_mut()).is_null());
        let raw_resource = flight_create_video_resource();
        assert!(!raw_resource.is_null());
        (*raw_resource).element = Some(Arc::new(flight_sdk::HostImageSource {
            provider: Arc::new(()),
            handle: Arc::new(7_i32),
        }));
        let resource = flight_video_resource_into_ref(raw_resource);
        assert!(!resource.is_null());

        let host_video = video_host();
        let host_spawn = flight_sdk::HostSpawnCapability {
            provider: Arc::new(()),
            spawn: Arc::new(|_| panic!("a host without video.play must not spawn")),
        };
        let runtime_state = flight_create_video_channel_runtime_state();
        let channel = flight_play_video_resource(
            host_video.lend_for_test(),
            host_spawn.lend_for_test(),
            runtime_state,
            resource.cast(),
            std::ptr::null(),
        );
        assert!(!channel.is_null());
        assert_eq!(flight_get_video_channel_duration(channel), 4_000.0);

        flight_destroy_video_channel(host_video.lend_for_test(), channel);
        flight_free_video_channel_ref(channel.cast());
        flight_destroy_video_resource_ref(&host_video, resource);
        flight_free_video_resource_ref(resource);
        flight_free_video_channel_runtime_state_ref(runtime_state);
    }
}

#[test]
fn concrete_texture2_d_ref_moves_into_generic_texture_ref_with_source_identity() {
    unsafe {
        assert!(flight_texture2_d_ref_into_texture_ref(std::ptr::null_mut()).is_null());

        let host_video = video_host();
        let raw_resource = flight_create_video_resource();
        let element = Arc::new(flight_sdk::HostImageSource {
            provider: host_video.provider.clone(),
            handle: Arc::new(11_i32),
        });
        (*raw_resource).element = Some(element.clone());
        let concrete =
            flight_create_video_texture(host_video.lend_for_test(), raw_resource, std::ptr::null());
        assert!(!concrete.is_null());

        let generic = flight_texture2_d_ref_into_texture_ref(concrete.cast());
        assert!(!generic.is_null());
        let generic_ref = &*generic;
        let generic_guard = generic_ref
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let flight_sdk::Texture::Texture2D(texture) = &*generic_guard else {
            panic!("concrete bridge changed the texture dimension");
        };
        let source = texture.source.as_ref().expect("video texture source");
        let source_guard = source
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let source_any: &dyn std::any::Any = &*source_guard;
        let image = source_any
            .downcast_ref::<flight_sdk::ImageResource>()
            .expect("video texture image source");
        assert!(Arc::ptr_eq(&image.source, &element));
        drop(source_guard);
        drop(generic_guard);

        flight_free_texture_ref(generic);
        flight_free_video_resource(raw_resource);
    }
}

#[test]
fn optional_video_playback_outcome_transfers_channel_once() {
    unsafe {
        let host_video = video_host();
        let host_spawn = flight_sdk::HostSpawnCapability {
            provider: Arc::new(()),
            spawn: Arc::new(|_| panic!("a host without video.play must not spawn")),
        };
        let runtime_state = flight_create_video_channel_runtime_state();

        let empty_resource = flight_video_resource_into_ref(flight_create_video_resource());
        let empty_outcome = flight_play_video_resource_outcome(
            &host_video,
            &host_spawn,
            runtime_state,
            empty_resource,
            std::ptr::null(),
        );
        assert!(!empty_outcome.is_null());
        assert!(!flight_video_channel_outcome_has_channel(empty_outcome));
        assert!(flight_video_channel_outcome_take(empty_outcome).is_null());
        flight_video_channel_outcome_free(empty_outcome);
        flight_destroy_video_resource_ref(&host_video, empty_resource);
        flight_free_video_resource_ref(empty_resource);

        assert!(
            flight_play_video_resource_outcome(
                &host_video,
                &host_spawn,
                runtime_state,
                std::ptr::null(),
                std::ptr::null(),
            )
            .is_null()
        );
        let raw_resource = flight_create_video_resource();
        (*raw_resource).element = Some(Arc::new(flight_sdk::HostImageSource {
            provider: Arc::new(()),
            handle: Arc::new(9_i32),
        }));
        let resource = flight_video_resource_into_ref(raw_resource);
        let outcome = flight_play_video_resource_outcome(
            &host_video,
            &host_spawn,
            runtime_state,
            resource,
            std::ptr::null(),
        );
        assert!(!outcome.is_null());
        assert!(flight_video_channel_outcome_has_channel(outcome));
        let channel = flight_video_channel_outcome_take(outcome);
        assert!(!channel.is_null());
        assert!(!flight_video_channel_outcome_has_channel(outcome));
        assert!(flight_video_channel_outcome_take(outcome).is_null());
        assert_eq!(flight_get_video_channel_duration(channel.cast()), 4_000.0);

        flight_video_channel_outcome_free(outcome);
        flight_destroy_video_channel(host_video.lend_for_test(), channel.cast());
        flight_free_video_channel_ref(channel);
        flight_destroy_video_resource_ref(&host_video, resource);
        flight_free_video_resource_ref(resource);
        flight_free_video_channel_runtime_state_ref(runtime_state);
    }
}
