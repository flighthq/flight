import { createAudioDelayEffect, createAudioFilterEffect } from '@flighthq/audio-effects/contract';
import type { AudioDeviceHandle } from '@flighthq/host/contract';
import { describe, expect, it } from 'vitest';

import { explainAudioDeviceEffect, resumeAudioDevice, suspendAudioDevice } from './audioDevice.ts';
import type { HostAudioDeviceCapability } from './types.ts';
import { AudioEffectExplanationReason } from './types.ts';

function deviceMock(events: string[], canSuspend: boolean): HostAudioDeviceCapability {
  const device = {
    resumeDevice: (handle: AudioDeviceHandle) => events.push(`resume:${handle}`),
  } as unknown as HostAudioDeviceCapability;
  if (canSuspend) device.suspendDevice = (handle: AudioDeviceHandle) => events.push(`suspend:${handle}`);
  return device;
}

describe('explainAudioDeviceEffect', () => {
  it('says whether the host applies the effect on a voice', () => {
    const device = deviceMock([], true);
    expect(explainAudioDeviceEffect(device, createAudioFilterEffect())).toBe(
      AudioEffectExplanationReason.EffectsUnsupported,
    );
    device.setSourceEffects = () => true;
    device.isSourceEffectKindSupported = (kind: string) => kind === 'AudioFilterEffect';
    expect(explainAudioDeviceEffect(device, createAudioFilterEffect())).toBe(AudioEffectExplanationReason.Ready);
    expect(explainAudioDeviceEffect(device, createAudioDelayEffect())).toBe(
      AudioEffectExplanationReason.KindUnsupported,
    );
  });
});

describe('resumeAudioDevice', () => {
  it('resumes the device through the host', () => {
    const events: string[] = [];
    resumeAudioDevice(deviceMock(events, true), 3 as AudioDeviceHandle);
    expect(events).toEqual(['resume:3']);
  });
});

describe('suspendAudioDevice', () => {
  it('suspends the device through the host', () => {
    const events: string[] = [];
    expect(suspendAudioDevice(deviceMock(events, true), 3 as AudioDeviceHandle)).toBe(true);
    expect(events).toEqual(['suspend:3']);
  });

  it('returns false when the host cannot suspend', () => {
    const events: string[] = [];
    expect(suspendAudioDevice(deviceMock(events, false), 3 as AudioDeviceHandle)).toBe(false);
    expect(events).toEqual([]);
  });
});
