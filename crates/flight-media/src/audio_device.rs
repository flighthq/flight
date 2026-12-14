//! flight-compiler: target-native

use flight_host::{AudioDeviceHandle, AudioSourceHandle};

use flight_audio_effects::contract::AudioEffectRef;
use crate::types::*;

// Gives a source its voice's chain; false when the host's sources apply no effects. The zero handle (a
// voice with no live source) is left alone.
pub(crate) fn apply_audio_voice_effects(
    host_audio_device: &HostAudioDeviceCapability,
    source: AudioSourceHandle,
    effects: &[AudioEffectRef],
) -> bool {
    let Some(set_effects) = host_audio_device.set_source_effects.as_ref() else {
        return false;
    };
    if source.0 == 0 {
        return true;
    }
    return set_effects(source, effects);
}

/// Whether `host_audio_device` applies `effect` on a voice (a channel or stream), and if not, why: the
/// host's sources apply no effects at all, or it has no handler for the effect's kind. A voice given an
/// effect the host cannot apply leaves it out of the chain; this is how a caller learns that instead of
/// hearing it.
pub fn explain_audio_device_effect(
    host_audio_device: &HostAudioDeviceCapability,
    effect: &AudioEffectRef,
) -> AudioEffectExplanationReason {
    let (Some(_), Some(is_supported)) = (
        host_audio_device.set_source_effects.as_ref(),
        host_audio_device.is_source_effect_kind_supported.as_ref(),
    ) else {
        return AudioEffectExplanationReason::EffectsUnsupported;
    };
    let kind = effect.read().unwrap().audio_effect_fields().kind.clone();
    if !is_supported(&kind) {
        return AudioEffectExplanationReason::KindUnsupported;
    }
    return AudioEffectExplanationReason::Ready;
}

/// Continues a suspended device, or starts one that has not run yet. Hosts that open devices
/// suspended until a user gesture need this before any sound plays.
pub fn resume_audio_device(
    host_audio_device: &HostAudioDeviceCapability,
    device: AudioDeviceHandle,
) {
    (host_audio_device.resume_device)(device);
}

/// Pauses a device's output and clock, keeping its sources, buffers and stream queues, until
/// `resume_audio_device`. Returns false, doing nothing, when the host cannot suspend a device.
pub fn suspend_audio_device(
    host_audio_device: &HostAudioDeviceCapability,
    device: AudioDeviceHandle,
) -> bool {
    let Some(suspend_device) = host_audio_device.suspend_device.as_ref() else {
        return false;
    };
    suspend_device(device);
    return true;
}
