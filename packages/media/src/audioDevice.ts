import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type { AudioDeviceHandle } from '@flighthq/host/contract';

import type { HostAudioDeviceCapability } from './types.ts';
import { AudioEffectExplanationReason } from './types.ts';

/**
 * Whether `hostAudioDevice` applies `effect` on a voice (a channel or stream), and if not, why: the host's
 * sources apply no effects at all, or it has no handler for the effect's kind. A voice given an effect the
 * host cannot apply leaves it out of the chain; this is how a caller learns that instead of hearing it.
 */
export function explainAudioDeviceEffect(
  hostAudioDevice: Readonly<HostAudioDeviceCapability>,
  effect: Readonly<AudioEffect>,
): AudioEffectExplanationReason {
  if (hostAudioDevice.setSourceEffects === undefined || hostAudioDevice.isSourceEffectKindSupported === undefined) {
    return AudioEffectExplanationReason.EffectsUnsupported;
  }
  if (!hostAudioDevice.isSourceEffectKindSupported(effect.kind)) return AudioEffectExplanationReason.KindUnsupported;
  return AudioEffectExplanationReason.Ready;
}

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
