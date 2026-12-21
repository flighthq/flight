import type { AudioDeviceHandle } from '@flighthq/host/contract';
import type { HostAudioDeviceCapability } from '@flighthq/media/contract';

import { attachWebAudioUnlock, createWebAudioUnlock, ensureWebAudioUnlockDevice } from './webAudioUnlock.ts';

describe('attachWebAudioUnlock', () => {
  it('creates the device on the first gesture and resumes it', () => {
    const { audioDevice, created, resumed } = createFakeAudioDevice('suspended');
    const unlock = createWebAudioUnlock(audioDevice, 44100);
    const target = new EventTarget();
    attachWebAudioUnlock(unlock, target);
    expect(created).toEqual([]);
    target.dispatchEvent(new Event('pointerdown'));
    expect(created).toEqual([44100]);
    expect(resumed).toEqual([unlock.device]);
  });

  it('resumes an existing suspended device on the next gesture, and leaves a running one alone', () => {
    const fake = createFakeAudioDevice('suspended');
    const unlock = createWebAudioUnlock(fake.audioDevice, 48000);
    const device = ensureWebAudioUnlockDevice(unlock);
    const target = new EventTarget();
    attachWebAudioUnlock(unlock, target);
    expect(fake.resumed).toEqual([]);
    target.dispatchEvent(new Event('keydown'));
    expect(fake.resumed).toEqual([device]);
    fake.setState('running');
    target.dispatchEvent(new Event('touchend'));
    expect(fake.resumed).toEqual([device]);
    // Suspended again, as after a phone call: the next gesture resumes it.
    fake.setState('suspended');
    target.dispatchEvent(new Event('pointerup'));
    expect(fake.resumed).toEqual([device, device]);
    expect(fake.created).toHaveLength(1);
  });

  it('resumes on every gesture when the host reports no context state', () => {
    const fake = createFakeAudioDevice(null);
    const unlock = createWebAudioUnlock(fake.audioDevice, 44100);
    const target = new EventTarget();
    attachWebAudioUnlock(unlock, target);
    target.dispatchEvent(new Event('pointerdown'));
    target.dispatchEvent(new Event('pointerdown'));
    expect(fake.resumed).toHaveLength(2);
  });

  it('stops listening once detached', () => {
    const fake = createFakeAudioDevice('suspended');
    const unlock = createWebAudioUnlock(fake.audioDevice, 44100);
    const target = new EventTarget();
    const detach = attachWebAudioUnlock(unlock, target);
    detach();
    target.dispatchEvent(new Event('pointerdown'));
    expect(fake.created).toEqual([]);
    expect(fake.resumed).toEqual([]);
  });

  it('ignores events that are not user gestures', () => {
    const fake = createFakeAudioDevice('suspended');
    const unlock = createWebAudioUnlock(fake.audioDevice, 44100);
    const target = new EventTarget();
    attachWebAudioUnlock(unlock, target);
    target.dispatchEvent(new Event('pointermove'));
    target.dispatchEvent(new Event('scroll'));
    expect(fake.created).toEqual([]);
  });
});

describe('createWebAudioUnlock', () => {
  it('creates no device until first use', () => {
    const fake = createFakeAudioDevice('suspended');
    const unlock = createWebAudioUnlock(fake.audioDevice, 22050);
    expect(unlock.device).toBeNull();
    expect(unlock.sampleRate).toBe(22050);
    expect(fake.created).toEqual([]);
  });
});

describe('ensureWebAudioUnlockDevice', () => {
  it('creates the device once and returns the same handle after', () => {
    const fake = createFakeAudioDevice('suspended');
    const unlock = createWebAudioUnlock(fake.audioDevice, 44100);
    const first = ensureWebAudioUnlockDevice(unlock);
    expect(ensureWebAudioUnlockDevice(unlock)).toBe(first);
    expect(fake.created).toEqual([44100]);
  });
});

// A device capability whose handles carry an AudioContext-like state, or none when state is null.
function createFakeAudioDevice(initial: AudioContextState | null): {
  audioDevice: HostAudioDeviceCapability;
  created: number[];
  resumed: AudioDeviceHandle[];
  setState(state: AudioContextState): void;
} {
  const created: number[] = [];
  const resumed: AudioDeviceHandle[] = [];
  const context = { state: initial };
  const audioDevice = {
    createDevice: (sampleRate: number) => {
      created.push(sampleRate);
      return created.length as AudioDeviceHandle;
    },
    resumeDevice: (device: AudioDeviceHandle) => {
      resumed.push(device);
    },
  } as unknown as HostAudioDeviceCapability;
  if (initial !== null) {
    (audioDevice as unknown as { getDeviceAudioContext(): unknown }).getDeviceAudioContext = () => context;
  }
  return {
    audioDevice,
    created,
    resumed,
    setState: (state) => {
      context.state = state;
    },
  };
}
