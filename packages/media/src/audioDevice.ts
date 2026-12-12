import type { AudioDeviceHandle } from '@flighthq/host/contract';

import type { HostAudioDeviceCapability } from './types.ts';

// Continues a suspended device, or starts one that has not run yet. Hosts that open devices suspended
// until a user gesture need this before any sound plays.
export function resumeAudioDevice(
  hostAudioDevice: Readonly<HostAudioDeviceCapability>,
  device: AudioDeviceHandle,
): void {
  hostAudioDevice.resumeDevice(device);
}

// Pauses a device's output and clock, keeping its sources, buffers and stream queues, until
// resumeAudioDevice. Returns false, doing nothing, when the host cannot suspend a device.
export function suspendAudioDevice(
  hostAudioDevice: Readonly<HostAudioDeviceCapability>,
  device: AudioDeviceHandle,
): boolean {
  if (hostAudioDevice.suspendDevice === undefined) return false;
  hostAudioDevice.suspendDevice(device);
  return true;
}
