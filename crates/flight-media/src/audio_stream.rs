//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_audio::AudioChannelState;
use flight_entity::Ref;
use flight_host::{AudioDeviceHandle, AudioSourceHandle};
use flight_signals::{Signal, create_signal, emit_signal};

use crate::audio_device::apply_audio_voice_effects;
use crate::media_clamp::clamp_media_value;
use crate::types::*;
use flight_audio_effects::contract::AudioEffectRef;

const INVALID_SOURCE: AudioSourceHandle = AudioSourceHandle(0);

/// Allocates a stopped stream for interleaved PCM with the given channel count and sample rate, at
/// unit gain and centre pan. It owns no host source until `play_audio_stream`.
pub fn create_audio_stream(channels: usize, sample_rate: f32) -> Ref<AudioStream> {
    return Arc::new(RwLock::new(AudioStream {
        channels,
        gain: 1.0,
        low_water_length: 0,
        muted: false,
        on_needs_samples: create_signal(),
        pan: 0.0,
        sample_rate,
        source_route: None,
        state: AudioChannelState::Stopped,
        effects: Vec::new(),
        stream_runtime: None,
    }));
}

fn create_needs_samples_listener(signal: Signal<()>) -> AudioStreamNeedsSamplesListener {
    return Arc::new(move || emit_signal(&signal, &()));
}

/// Releases the stream's host source and its queued frames and leaves the stream stopped. Later
/// reads return 0 and later writes change only the stream's fields until it is played again.
/// Repeated teardown is inert.
pub fn destroy_audio_stream(stream: &Ref<AudioStream>) {
    let runtime = {
        let mut stream = stream.write().unwrap();
        stream.state = AudioChannelState::Stopped;
        stream.stream_runtime.take()
    };
    if let Some(runtime) = runtime {
        (runtime.backend.destroy_source)(runtime.source_handle);
    }
}

/// Frames queued on the stream and not yet rendered; 0 once the stream is destroyed.
/// The stream's ordered effect chain, as last set by `set_audio_stream_effects`.
pub fn get_audio_stream_effects(stream: &Ref<AudioStream>) -> Vec<AudioEffectRef> {
    return stream.read().unwrap().effects.clone();
}

pub fn get_audio_stream_pending_length(stream: &Ref<AudioStream>) -> usize {
    let Some((backend, source)) = live_stream_source(stream) else {
        return 0;
    };
    return (backend.get_stream_pending_length)(source);
}

/// Queued frames the stream has played; 0 once the stream is destroyed. The position does not
/// advance while the stream is paused or while its queue is empty, so it measures delivered audio.
pub fn get_audio_stream_position(stream: &Ref<AudioStream>) -> usize {
    let Some((backend, source)) = live_stream_source(stream) else {
        return 0;
    };
    return (backend.get_stream_position)(source);
}

/// The stream's host source handle, or the zero handle once the stream is destroyed.
pub fn get_audio_stream_source_handle(stream: &Ref<AudioStream>) -> AudioSourceHandle {
    return stream
        .read()
        .unwrap()
        .stream_runtime
        .as_ref()
        .map_or(INVALID_SOURCE, |runtime| runtime.source_handle);
}

pub fn is_audio_stream_playing(stream: &Ref<AudioStream>) -> bool {
    return stream.read().unwrap().state == AudioChannelState::Playing;
}

fn live_device_source(
    stream: &Ref<AudioStream>,
) -> Option<(HostAudioDeviceCapability, AudioSourceHandle)> {
    let stream = stream.read().unwrap();
    let runtime = stream.stream_runtime.as_ref()?;
    return Some((runtime.backend.clone(), runtime.source_handle));
}

fn live_stream_source(
    stream: &Ref<AudioStream>,
) -> Option<(HostAudioStreamCapability, AudioSourceHandle)> {
    let stream = stream.read().unwrap();
    let runtime = stream.stream_runtime.as_ref()?;
    return Some((runtime.stream_backend.clone(), runtime.source_handle));
}

/// Stops rendering while keeping the queued frames and the position, so `resume_audio_stream`
/// continues from the next queued frame.
pub fn pause_audio_stream(stream: &Ref<AudioStream>) {
    let live = {
        let mut stream = stream.write().unwrap();
        if stream.state != AudioChannelState::Playing {
            return;
        }
        stream.state = AudioChannelState::Paused;
        stream
            .stream_runtime
            .as_ref()
            .map(|runtime| (runtime.backend.clone(), runtime.source_handle))
    };
    if let Some((backend, source)) = live {
        (backend.stop_source)(source);
    }
}

/// Starts a stream on `device`: creates its host stream source, applies the stream's gain, mute,
/// pan and mixer-bus route, starts the source and resumes the device, as starting a clip channel
/// does. Returns false, changing nothing, when the stream is already playing
/// or paused on a source, its format has a zero channel count or a sample rate that is not
/// positive, or the host refuses the device or format. A destroyed stream may be played again.
pub fn play_audio_stream(
    host_audio_device: &HostAudioDeviceCapability,
    host_audio_stream: &HostAudioStreamCapability,
    device: AudioDeviceHandle,
    stream: &Ref<AudioStream>,
) -> bool {
    let (channels, sample_rate, gain, pan, route, low_water_length, on_needs_samples) = {
        let stream = stream.read().unwrap();
        if stream.stream_runtime.is_some() {
            return false;
        }
        (
            stream.channels,
            stream.sample_rate,
            if stream.muted { 0.0 } else { stream.gain },
            stream.pan,
            stream.source_route.clone(),
            stream.low_water_length,
            stream.on_needs_samples.clone(),
        )
    };
    if channels == 0 || !(sample_rate > 0.0) {
        return false;
    }
    let source = (host_audio_stream.create_stream_source)(device, channels, sample_rate);
    if source == INVALID_SOURCE {
        return false;
    }
    (host_audio_device.set_source_gain)(source, gain);
    (host_audio_device.set_source_pan)(source, pan);
    // A new source starts with no effects, so only a non-empty chain needs applying.
    let effects = stream.read().unwrap().effects.clone();
    if !effects.is_empty() {
        apply_audio_voice_effects(host_audio_device, source, &effects);
    }
    if let Some(route) = route {
        route(source);
    }
    if let Some(on_stream_needs_samples) = host_audio_stream.on_stream_needs_samples.as_ref() {
        on_stream_needs_samples(
            source,
            low_water_length,
            Some(create_needs_samples_listener(on_needs_samples)),
        );
    }
    {
        let mut stream = stream.write().unwrap();
        stream.state = AudioChannelState::Playing;
        stream.stream_runtime = Some(AudioStreamRuntime {
            backend: host_audio_device.clone(),
            device,
            source_handle: source,
            stream_backend: host_audio_stream.clone(),
        });
    }
    (host_audio_device.start_source)(source, 0.0, 0.0);
    (host_audio_device.resume_device)(device);
    return true;
}

/// Appends interleaved samples after the frames already queued. Returns false, queueing nothing,
/// once the stream is destroyed or when `samples` is not a whole number of frames.
pub fn queue_audio_stream_samples(stream: &Ref<AudioStream>, samples: &[f32]) -> bool {
    let channels = stream.read().unwrap().channels;
    if channels == 0 || samples.len() % channels != 0 {
        return false;
    }
    let Some((backend, source)) = live_stream_source(stream) else {
        return false;
    };
    return (backend.queue_stream_samples)(source, samples);
}

/// Restarts rendering of a paused stream from its next queued frame and resumes its device.
pub fn resume_audio_stream(stream: &Ref<AudioStream>) {
    let live = {
        let mut stream = stream.write().unwrap();
        if stream.state != AudioChannelState::Paused {
            return;
        }
        let Some(runtime) = stream.stream_runtime.as_ref() else {
            return;
        };
        let live = (
            runtime.backend.clone(),
            runtime.source_handle,
            runtime.device,
        );
        stream.state = AudioChannelState::Playing;
        live
    };
    (live.0.start_source)(live.1, 0.0, 0.0);
    (live.0.resume_device)(live.2);
}

/// Sets the stream's gain through the same per-source path as a clip. A muted stream keeps the
/// value and applies it on unmute.
/// Replaces the ordered effect chain the stream applies before its gain and pan, on its playing source
/// and on every source it later plays on, as `set_audio_channel_effects` does for a channel. Returns
/// whether the host applies effects on voices; a stopped stream keeps the chain for its next play and
/// returns false.
pub fn set_audio_stream_effects(stream: &Ref<AudioStream>, effects: &[AudioEffectRef]) -> bool {
    let (backend, source) = {
        let mut stream = stream.write().unwrap();
        stream.effects = effects.to_vec();
        let Some(runtime) = stream.stream_runtime.as_ref() else {
            return false;
        };
        (runtime.backend.clone(), runtime.source_handle)
    };
    return apply_audio_voice_effects(&backend, source, effects);
}

pub fn set_audio_stream_gain(stream: &Ref<AudioStream>, value: f32) -> f32 {
    let muted = {
        let mut stream = stream.write().unwrap();
        stream.gain = value;
        stream.muted
    };
    if !muted && let Some((backend, source)) = live_device_source(stream) {
        (backend.set_source_gain)(source, value);
    }
    return value;
}

/// Sets the pending-frame count at or below which `on_needs_samples` fires, and applies it to the
/// live source when the stream owns one. Returns the stored value.
pub fn set_audio_stream_low_water_length(stream: &Ref<AudioStream>, value: usize) -> usize {
    let live = {
        let mut stream = stream.write().unwrap();
        stream.low_water_length = value;
        stream.stream_runtime.as_ref().map(|runtime| {
            (
                runtime.stream_backend.clone(),
                runtime.source_handle,
                stream.on_needs_samples.clone(),
            )
        })
    };
    if let Some((backend, source, signal)) = live
        && let Some(on_stream_needs_samples) = backend.on_stream_needs_samples.as_ref()
    {
        on_stream_needs_samples(source, value, Some(create_needs_samples_listener(signal)));
    }
    return value;
}

/// Silences the stream without changing `gain`. A muted stream keeps rendering and advancing.
pub fn set_audio_stream_muted(stream: &Ref<AudioStream>, value: bool) -> bool {
    let gain = {
        let mut stream = stream.write().unwrap();
        stream.muted = value;
        if value { 0.0 } else { stream.gain }
    };
    if let Some((backend, source)) = live_device_source(stream) {
        (backend.set_source_gain)(source, gain);
    }
    return value;
}

/// Places the stream from -1 (hard left) to 1 (hard right) through the same per-source path as a
/// clip. The value is clamped to that range.
pub fn set_audio_stream_pan(stream: &Ref<AudioStream>, value: f32) -> f32 {
    let value = clamp_media_value(value, -1.0, 1.0);
    stream.write().unwrap().pan = value;
    if let Some((backend, source)) = live_device_source(stream) {
        (backend.set_source_pan)(source, value);
    }
    return value;
}

/// Contract-only mixer seam. The route is kept on the stream, applied immediately when the stream
/// owns a live source, and applied to every source a later play creates.
pub fn set_audio_stream_source_route(stream: &Ref<AudioStream>, route: Option<AudioSourceRoute>) {
    let source = {
        let mut stream = stream.write().unwrap();
        stream.source_route = route.clone();
        stream
            .stream_runtime
            .as_ref()
            .map_or(INVALID_SOURCE, |runtime| runtime.source_handle)
    };
    if source != INVALID_SOURCE
        && let Some(route) = route
    {
        route(source);
    }
}
