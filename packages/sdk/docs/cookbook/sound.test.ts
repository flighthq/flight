import type { AudioDeviceHandle, HostAudioDeviceCapability } from '@flighthq/sdk';
import { getAudioResourceChannelData, getAudioResourceSampleRate, playAudioResource } from '@flighthq/sdk';

import { createToneSound } from './sound.ts';

describe('createToneSound', () => {
  it('samples a sine of the given pitch and length, faded in and out', () => {
    const sound = createToneSound(1000, 0.05, 8000);
    const samples = getAudioResourceChannelData(sound, 0)!;

    expect(getAudioResourceSampleRate(sound)).toBe(8000);
    expect(samples).toHaveLength(400);
    // 1000 Hz at 8000 samples per second repeats every 8 samples, cresting at 2 of 8. The 5 ms fades
    // (40 samples) hold the ends near silence and leave the middle at full volume.
    expect(samples[0]).toBe(0);
    expect(Math.abs(samples[2]!)).toBeLessThan(0.05);
    expect(samples[202]).toBeCloseTo(0.4, 5);
    expect(samples[206]).toBeCloseTo(-0.4, 5);
    expect(Math.abs(samples[397]!)).toBeLessThan(0.05);
    expect(Math.max(...samples.map(Math.abs))).toBeLessThanOrEqual(Math.fround(0.4));
  });

  it('plays through an audio device like a loaded sound', () => {
    const sound = createToneSound(880, 0.12, 44100);
    const device = createRecordingAudioDevice();

    const channel = playAudioResource(device.capability, 1 as unknown as AudioDeviceHandle, sound);

    expect(channel).not.toBeNull();
    expect(device.buffers).toHaveLength(1);
    expect(device.buffers[0]).toHaveLength(Math.round(0.12 * 44100));
    expect(device.capability.startSource).toHaveBeenCalledTimes(1);
  });
});

// A device that records what it is asked to play; a browser passes webHostAudioDevice instead.
function createRecordingAudioDevice(): { buffers: Float32Array[]; capability: HostAudioDeviceCapability } {
  const buffers: Float32Array[] = [];
  const capability = {
    createBuffer: vi.fn((_device, _channels, _length, _rate, data: readonly Float32Array[]) => {
      buffers.push(data[0]!);
      return buffers.length;
    }),
    createDevice: vi.fn(() => 1),
    createSource: vi.fn(() => 1),
    destroyBuffer: vi.fn(),
    destroyDevice: vi.fn(),
    destroySource: vi.fn(),
    getDeviceTime: vi.fn(() => 0),
    onSourceEnded: vi.fn(),
    resumeDevice: vi.fn(),
    setSourceGain: vi.fn(),
    setSourcePan: vi.fn(),
    setSourcePlaybackRate: vi.fn(),
    startSource: vi.fn(),
    stopSource: vi.fn(),
  } as unknown as HostAudioDeviceCapability;
  return { buffers, capability };
}
