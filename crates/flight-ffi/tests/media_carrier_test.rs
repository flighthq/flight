//! The provider-issued audio-device identity is the root carrier for mixer and audio-channel APIs.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn audio_device_handle_producer_unlocks_mixer_and_play_roots() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_audio_device_handle("));
    assert!(wrappers.contains("&*host }.create_device)(sample_rate)"));
    assert!(wrappers.contains("fn flight_destroy_audio_device("));
    assert!(wrappers.contains("&*host }.destroy_device)(unsafe { *handle })"));
    assert!(wrappers.contains("fn flight_free_audio_device_handle("));
    assert!(header.contains("flight_create_audio_device_handle"));
    assert!(header.contains("flight_destroy_audio_device"));
    assert!(header.contains("flight_free_audio_device_handle"));

    for row in [
        "function|flight_create_audio_device_handle|support|policy-exempt|host_capability",
        "produce|flight_create_audio_device_handle|Box<flight_sdk::AudioDeviceHandle>",
        "function|flight_create_audio_mixer|surface|policy-exempt|host_capability",
        "function|flight_play_audio_resource|surface|policy-exempt|host_capability",
        "function|flight_set_audio_mixer_master_gain|surface|policy-exempt|host_capability",
        "function|flight_free_audio_mixer_ref|support|policy-exempt|host_capability",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "addAudioBusToMixer",
        "createAudioMixer",
        "destroyAudioMixer",
        "fadeAudioBusGain",
        "getAudioMixerActiveChannels",
        "pauseAllAudioMixerChannels",
        "playAudioResource",
        "resumeAllAudioMixerChannels",
        "setAudioMixerMasterGain",
        "setAudioMixerMasterMuted",
        "stopAllAudioMixerChannels",
    ] {
        let row = format!("media\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn typed_active_channel_accessor_unlocks_audio_channel_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let clone = wrappers
        .split_once("fn flight_vec_ref_audio_channel_clone(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(clone.contains("if index >= handle.values.len()"));
    assert!(clone.contains("Box::into_raw(Box::new(handle.values[index].clone()))"));
    assert!(clone.contains("if handle.is_null()"));
    assert!(clone.contains("if handle.tag !="));
    assert!(clone.contains("return std::ptr::null_mut()"));
    assert!(!clone.contains("assert!"));
    assert!(!clone.contains("assert_eq!"));
    assert!(!clone.contains("expect("));
    assert!(header.contains("flight_vec_ref_audio_channel_clone"));

    for row in [
        "function|flight_vec_ref_audio_channel_clone|support|reachable|-",
        "consume|flight_vec_ref_audio_channel_clone|Box<FfiVecRefHandle<flight_sdk::AudioChannel>>",
        "produce|flight_vec_ref_audio_channel_clone|Box<flight_sdk::Ref<flight_sdk::AudioChannel>>",
        "function|flight_get_audio_channel_current_time|surface|reachable|-",
        "function|flight_free_audio_channel_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "clearAudioChannelLoopRegion",
        "destroyAudioChannel",
        "enableAudioChannelSignals",
        "fadeAudioChannelGain",
        "getAudioChannelCurrentTime",
        "getAudioChannelDuration",
        "getAudioChannelSignals",
        "getAudioChannelSourceHandle",
        "isAudioChannelMuted",
        "isAudioChannelPlaying",
        "pauseAudioChannel",
        "resumeAudioChannel",
        "routeAudioChannelToMixerBus",
        "setAudioChannelCurrentTime",
        "setAudioChannelGain",
        "setAudioChannelLoopRegion",
        "setAudioChannelMuted",
        "setAudioChannelPan",
        "setAudioChannelPlaybackRate",
        "stopAudioChannel",
        "unrouteAudioChannelFromMixerBus",
    ] {
        let row = format!("media\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn owned_video_resource_moves_into_playback_ref() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let bridge = wrappers
        .split_once("fn flight_video_resource_into_ref(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(bridge.contains("if resource.is_null()"));
    assert!(bridge.contains("Box::from_raw(resource)"));
    assert!(bridge.contains("std::sync::Arc::new(std::sync::RwLock::new(resource))"));
    assert!(header.contains("flight_video_resource_into_ref"));
    assert!(header.contains("flight_destroy_video_resource_ref"));
    assert!(header.contains("flight_free_video_resource_ref"));

    for row in [
        "function|flight_video_resource_into_ref|support|reachable|-",
        "consume|flight_video_resource_into_ref|Box<flight_sdk::VideoResource>",
        "produce|flight_video_resource_into_ref|Box<flight_sdk::Ref<flight_sdk::VideoResource>>",
        "function|flight_play_video_resource|surface|policy-exempt|host_capability",
        "function|flight_destroy_video_resource_ref|support|policy-exempt|host_capability",
        "function|flight_free_video_resource_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "media\tplayVideoResource\tgenerated\t")
    );
}

#[test]
fn optional_video_playback_outcome_transfers_channel_once() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let take = wrappers
        .split_once("fn flight_video_channel_outcome_take(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(take.contains("outcome.value.take()"));
    assert!(take.contains("return std::ptr::null_mut()"));
    assert!(take.contains("Box::into_raw(Box::new(channel))"));
    assert!(!take.contains("assert!"));
    assert!(!take.contains("expect("));
    assert!(header.contains("flight_play_video_resource_outcome"));
    assert!(header.contains("flight_video_channel_outcome_has_channel"));
    assert!(header.contains("flight_video_channel_outcome_take"));
    assert!(header.contains("flight_video_channel_outcome_free"));

    for row in [
        "function|flight_play_video_resource_outcome|support|policy-exempt|host_capability",
        "produce|flight_play_video_resource_outcome|Box<FfiVideoChannelOutcome>",
        "function|flight_video_channel_outcome_take|support|policy-exempt|host_capability",
        "consume|flight_video_channel_outcome_take|Box<FfiVideoChannelOutcome>",
        "produce|flight_video_channel_outcome_take|Box<flight_sdk::Ref<flight_sdk::VideoChannel>>",
        "function|flight_get_video_channel_duration|surface|policy-exempt|host_capability",
        "function|flight_free_video_channel_ref|support|policy-exempt|host_capability",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "destroyVideoChannel",
        "enableVideoChannelSignals",
        "getVideoChannelCurrentTime",
        "getVideoChannelDuration",
        "getVideoChannelHeight",
        "getVideoChannelSignals",
        "getVideoChannelWidth",
        "isVideoChannelMuted",
        "isVideoChannelPlaying",
        "pauseVideoChannel",
        "resumeVideoChannel",
        "setVideoChannelCurrentTime",
        "setVideoChannelGain",
        "setVideoChannelMuted",
        "setVideoChannelPlaybackRate",
        "stopVideoChannel",
    ] {
        let row = format!("media\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
