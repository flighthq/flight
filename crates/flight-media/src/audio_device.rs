//! flight-compiler: target-native

use flight_host::AudioDeviceHandle;

use crate::types::*;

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
