import { createAudioDelayEffect, createAudioFilterEffect } from '@flighthq/audio-effects/contract';
import { createAudioBuffer, createAudioResource } from '@flighthq/audio/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { AudioDeviceHandle, AudioSourceHandle } from '@flighthq/host/contract';

import {
  destroyAudioChannel,
  fadeAudioChannelGain,
  getAudioChannelCurrentTime,
  getAudioChannelDuration,
  getAudioChannelEffects,
  getAudioChannelSourceHandle,
  hasAudioChannelFade,
  clearAudioChannelLoopRegion,
  isAudioChannelMuted,
  isAudioChannelPlaying,
  pauseAudioChannel,
  playAudioResource,
  resumeAudioChannel,
  setAudioChannelCurrentTime,
  setAudioChannelEffects,
  setAudioChannelGain,
  setAudioChannelLoopRegion,
  setAudioChannelMuted,
  setAudioChannelPan,
  setAudioChannelPlaybackRate,
  setAudioChannelSourceRoute,
  stopAudioChannel,
} from './audioChannel.ts';
import type { HostAudioDeviceCapability } from './types.ts';

let deviceTime = 0;
let nextSourceHandle = 1;
let onEndedCallbacks: Map<number, (() => void) | null>;

const device = 1 as unknown as AudioDeviceHandle;

function createWebMockBackend() {
  return {
    backend: (() => {
      const out = {} as HostAudioDeviceCapability;
      out.createBuffer = vi.fn().mockReturnValue(1);
      out.createDevice = vi.fn().mockReturnValue(1);
      out.createSource = vi.fn(() => nextSourceHandle++ as unknown as AudioSourceHandle);
      out.destroyBuffer = vi.fn();
      out.destroyDevice = vi.fn();
      out.destroySource = vi.fn((source: AudioSourceHandle) => {
        onEndedCallbacks.delete(source as number);
      });
      out.fadeSourceGain = vi.fn();
      out.getDeviceTime = vi.fn(() => deviceTime);
      out.onSourceEnded = vi.fn((source: AudioSourceHandle, cb: (() => void) | null) => {
        onEndedCallbacks.set(source as number, cb);
      });
      out.resumeDevice = vi.fn();
      out.setSourceGain = vi.fn();
      out.setSourcePan = vi.fn();
      out.setSourcePlaybackRate = vi.fn();
      out.startSource = vi.fn();
      out.stopSource = vi.fn();
      return out;
    })(),
  };
}

let webMock: ReturnType<typeof createWebMockBackend>;

beforeEach(() => {
  deviceTime = 0;
  nextSourceHandle = 1;
  onEndedCallbacks = new Map();
  webMock = createWebMockBackend();
});

describe('clearAudioChannelLoopRegion', () => {
  it('returns passes to the whole buffer without touching the loop count', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        loops: 2,
      },
    )!;
    setAudioChannelLoopRegion(channel, 250, 750);
    clearAudioChannelLoopRegion(channel);
    expect(channel.loopStart).toBe(0);
    expect(channel.loopEnd).toBe(0);
    expect(channel.loops).toBe(2);
    stopAudioChannel(channel);
    resumeAudioChannel(channel);
    expect(webMock.backend.startSource).toHaveBeenLastCalledWith(expect.anything(), 0, 0);
  });
});

describe('destroyAudioChannel', () => {
  it('frees the buffer handle', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    destroyAudioChannel(channel);
    expect(webMock.backend.destroyBuffer).toHaveBeenCalled();
    expect(channel.state).toBe('stopped');
  });

  it('destroys the active source before freeing the buffer', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    destroyAudioChannel(channel);
    expect(webMock.backend.destroySource).toHaveBeenCalled();
    expect(webMock.backend.destroyBuffer).toHaveBeenCalled();
  });

  it('is safe to call twice', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    destroyAudioChannel(channel);
    expect(() => destroyAudioChannel(channel)).not.toThrow();
    expect((webMock.backend.destroyBuffer as ReturnType<typeof vi.fn>).mock.calls.length).toBe(1);
  });

  it('does not free the buffer on stop alone', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    stopAudioChannel(channel);
    expect(webMock.backend.destroyBuffer).not.toHaveBeenCalled();
  });

  it('does not free the buffer on completion', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    const cb = onEndedCallbacks.get(1);
    cb?.();
    expect(channel.state).toBe('complete');
    expect(webMock.backend.destroyBuffer).not.toHaveBeenCalled();
  });
});

describe('fadeAudioChannelGain', () => {
  it('delegates gain automation to the selected host provider', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    const selectedHost = createWebMockBackend().backend;
    fadeAudioChannelGain(selectedHost, channel, 0.5, 500);
    expect(selectedHost.fadeSourceGain).toHaveBeenCalledWith(1, 0.5, 500);
    expect(webMock.backend.fadeSourceGain).not.toHaveBeenCalled();
    expect(channel.gain).toBe(0.5);
  });

  // The portable unit's own contract, separate from what the host then does with it: it hands the
  // host a handle, a target and MILLISECONDS, and converts nothing itself.
  it('delegates to the host in milliseconds rather than converting units itself', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    fadeAudioChannelGain(webMock.backend, channel, 0.25, 750);
    expect(webMock.backend.fadeSourceGain).toHaveBeenCalledWith(expect.anything(), 0.25, 750);
  });

  it('falls back to setSourceGain when no web nodes are available', () => {
    const plainMock = {} as HostAudioDeviceCapability;
    plainMock.createBuffer = vi.fn().mockReturnValue(1);
    plainMock.createDevice = vi.fn().mockReturnValue(1);
    plainMock.createSource = vi.fn(() => nextSourceHandle++ as unknown as AudioSourceHandle);
    plainMock.destroyBuffer = vi.fn();
    plainMock.destroyDevice = vi.fn();
    plainMock.destroySource = vi.fn();
    plainMock.getDeviceTime = vi.fn(() => deviceTime);
    plainMock.onSourceEnded = vi.fn((source: AudioSourceHandle, cb: (() => void) | null) => {
      onEndedCallbacks.set(source as number, cb);
    });
    plainMock.resumeDevice = vi.fn();
    plainMock.setSourceGain = vi.fn();
    plainMock.setSourcePan = vi.fn();
    plainMock.setSourcePlaybackRate = vi.fn();
    plainMock.startSource = vi.fn();
    plainMock.stopSource = vi.fn();
    const channel = playAudioResource(plainMock, device, createAudioResource(createAudioBuffer(44100, 1, 44100)))!;
    fadeAudioChannelGain(plainMock, channel, 0.3, 200);
    expect(plainMock.setSourceGain).toHaveBeenCalledWith(expect.anything(), 0.3);
    expect(channel.gain).toBe(0.3);
  });
});

describe('getAudioChannelCurrentTime', () => {
  it('computes from device time while playing', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    deviceTime = 0.25;
    expect(getAudioChannelCurrentTime(channel)).toBe(250);
  });

  it('returns the stored current time for an inactive channel', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        currentTime: 250,
      },
    )!;
    pauseAudioChannel(channel);
    expect(getAudioChannelCurrentTime(channel)).toBe(250);
  });
});

describe('getAudioChannelDuration', () => {
  it('returns the channel length', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(getAudioChannelDuration(channel)).toBe(1000);
  });
});

describe('getAudioChannelEffects', () => {
  it('reads back a copy of the chain last set', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(getAudioChannelEffects(channel)).toEqual([]);
    const filter = createAudioFilterEffect();
    setAudioChannelEffects(channel, [filter]);
    const effects = getAudioChannelEffects(channel);
    expect(effects).toEqual([filter]);
    effects.pop();
    expect(getAudioChannelEffects(channel)).toEqual([filter]);
  });
});

describe('getAudioChannelSourceHandle', () => {
  it('returns the active opaque source handle', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(getAudioChannelSourceHandle(channel)).toBe(1);
  });

  it('returns the invalid handle sentinel when the source is inactive', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    pauseAudioChannel(channel);
    expect(getAudioChannelSourceHandle(channel)).toBe(0);
  });
});

describe('hasAudioChannelFade', () => {
  it('returns true when web backend is active', () => {
    expect(hasAudioChannelFade(webMock.backend)).toBe(true);
  });

  it('returns false when no web backend is active', () => {
    const plainBackend = {} as HostAudioDeviceCapability;
    plainBackend.createBuffer = vi.fn().mockReturnValue(1);
    plainBackend.createDevice = vi.fn().mockReturnValue(1);
    plainBackend.createSource = vi.fn().mockReturnValue(1);
    plainBackend.destroyBuffer = vi.fn();
    plainBackend.destroyDevice = vi.fn();
    plainBackend.destroySource = vi.fn();
    plainBackend.getDeviceTime = vi.fn().mockReturnValue(0);
    plainBackend.onSourceEnded = vi.fn();
    plainBackend.resumeDevice = vi.fn();
    plainBackend.setSourceGain = vi.fn();
    plainBackend.setSourcePan = vi.fn();
    plainBackend.setSourcePlaybackRate = vi.fn();
    plainBackend.startSource = vi.fn();
    plainBackend.stopSource = vi.fn();
    expect(hasAudioChannelFade(plainBackend)).toBe(false);
  });
});

describe('isAudioChannelMuted', () => {
  it('reports the mute state without consulting the device', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(isAudioChannelMuted(channel)).toBe(false);
    setAudioChannelMuted(channel, true);
    expect(isAudioChannelMuted(channel)).toBe(true);
  });

  it('still reports a mute set on a channel with no live source', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    stopAudioChannel(channel);
    setAudioChannelMuted(channel, true);
    expect(isAudioChannelMuted(channel)).toBe(true);
  });
});

describe('isAudioChannelPlaying', () => {
  it('returns true while playing', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(isAudioChannelPlaying(channel)).toBe(true);
  });

  it('returns false when paused', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    pauseAudioChannel(channel);
    expect(isAudioChannelPlaying(channel)).toBe(false);
  });
});

describe('pauseAudioChannel', () => {
  it('preserves playback position and marks the channel as paused', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        currentTime: 100,
      },
    )!;
    pauseAudioChannel(channel);
    expect(channel.currentTime).toBe(100);
    expect(channel.state).toBe('paused');
  });

  it('destroys the active source', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    pauseAudioChannel(channel);
    expect(webMock.backend.destroySource).toHaveBeenCalled();
  });
});

describe('playAudioResource', () => {
  it('creates a buffer from the audio resource', () => {
    playAudioResource(webMock.backend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(webMock.backend.createBuffer).toHaveBeenCalledWith(device, 1, 44100, 44100, [expect.any(Float32Array)]);
  });

  it('creates a source and starts it', () => {
    playAudioResource(webMock.backend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(webMock.backend.createSource).toHaveBeenCalled();
    expect(webMock.backend.startSource).toHaveBeenCalled();
  });

  it('converts the millisecond current time to the source offset in seconds', () => {
    playAudioResource(webMock.backend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)), {
      currentTime: 250,
    });
    expect(webMock.backend.startSource).toHaveBeenCalledWith(expect.anything(), 0.25, 0);
  });

  it('returns null when buffer is null', () => {
    const source = createAudioResource();
    expect(playAudioResource(webMock.backend, device, source)).toBeNull();
  });

  it('returns a playing channel when buffer is available', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        gain: 0.5,
      },
    );
    expect(channel).not.toBeNull();
    expect(channel!.gain).toBe(0.5);
    expect(channel!.state).toBe('playing');
  });

  it('resumes the device after starting', () => {
    playAudioResource(webMock.backend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(webMock.backend.resumeDevice).toHaveBeenCalledWith(device);
  });
});

describe('resumeAudioChannel', () => {
  it('restarts playback from a paused channel', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    pauseAudioChannel(channel);
    resumeAudioChannel(channel);
    expect(channel.state).toBe('playing');
  });

  it('creates a new source on resume', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    const initialCreateCount = (webMock.backend.createSource as ReturnType<typeof vi.fn>).mock.calls.length;
    pauseAudioChannel(channel);
    resumeAudioChannel(channel);
    expect((webMock.backend.createSource as ReturnType<typeof vi.fn>).mock.calls.length).toBe(initialCreateCount + 1);
  });
});

describe('setAudioChannelCurrentTime', () => {
  it('updates and clamps the channel current time', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelCurrentTime(channel, 2000)).toBe(1000);
  });

  it('restarts playback when playing', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    const destroyCalls = (webMock.backend.destroySource as ReturnType<typeof vi.fn>).mock.calls.length;
    setAudioChannelCurrentTime(channel, 500);
    expect((webMock.backend.destroySource as ReturnType<typeof vi.fn>).mock.calls.length).toBeGreaterThan(destroyCalls);
    expect(channel.state).toBe('playing');
  });
});

describe('setAudioChannelEffects', () => {
  it('applies the chain to the playing source and to each later source', () => {
    webMock.backend.setSourceEffects = vi.fn(() => true);
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    const chain = [createAudioFilterEffect(), createAudioDelayEffect()];
    expect(setAudioChannelEffects(channel, chain)).toBe(true);
    expect(webMock.backend.setSourceEffects).toHaveBeenLastCalledWith(1, chain);
    // Pausing releases the source; resuming plays a new one, which takes the same chain.
    pauseAudioChannel(channel);
    resumeAudioChannel(channel);
    expect(getAudioChannelSourceHandle(channel)).toBe(2);
    expect(webMock.backend.setSourceEffects).toHaveBeenLastCalledWith(2, chain);
  });
  it('keeps the chain but returns false on a host whose sources apply no effects', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelEffects(channel, [createAudioFilterEffect()])).toBe(false);
    expect(getAudioChannelEffects(channel)).toHaveLength(1);
  });
});

describe('setAudioChannelGain', () => {
  it('updates the channel gain through the backend', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelGain(channel, 0.25)).toBe(0.25);
    expect(channel.gain).toBe(0.25);
    expect(webMock.backend.setSourceGain).toHaveBeenCalledWith(expect.anything(), 0.25);
  });
});

describe('setAudioChannelLoopRegion', () => {
  it('bounds the playback pass to the region rather than the whole buffer', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelLoopRegion(channel, 250, 750)).toBe(true);
    stopAudioChannel(channel);
    resumeAudioChannel(channel);
    expect(webMock.backend.startSource).toHaveBeenLastCalledWith(expect.anything(), 0.25, 0.5);
  });

  it('refuses an inverted or empty region and changes nothing', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    setAudioChannelLoopRegion(channel, 100, 900);
    expect(setAudioChannelLoopRegion(channel, 700, 300)).toBe(false);
    expect(setAudioChannelLoopRegion(channel, 400, 400)).toBe(false);
    expect(channel.loopStart).toBe(100);
    expect(channel.loopEnd).toBe(900);
  });

  it('clamps a region that runs past the buffer', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelLoopRegion(channel, -100, 5000)).toBe(true);
    expect(channel.loopStart).toBe(0);
    expect(channel.loopEnd).toBe(1000);
  });

  it('restarts inside the region on a loop, and still spends a loop count doing it', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        loops: 1,
      },
    )!;
    setAudioChannelLoopRegion(channel, 200, 600);
    onEndedCallbacks.get(1)!();
    expect(channel.currentTime).toBe(200);
    expect(webMock.backend.startSource).toHaveBeenLastCalledWith(expect.anything(), 0.2, 0.4);
    onEndedCallbacks.get(2)!();
    expect(channel.state).toBe('complete');
  });

  it('starts inside the region when the caller seeked before it', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    setAudioChannelLoopRegion(channel, 400, 800);
    stopAudioChannel(channel);
    setAudioChannelCurrentTime(channel, 100);
    resumeAudioChannel(channel);
    expect(webMock.backend.startSource).toHaveBeenLastCalledWith(expect.anything(), 0.4, 0.4);
  });
});

describe('setAudioChannelMuted', () => {
  it('silences the device without disturbing the stored gain', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        gain: 0.8,
      },
    )!;
    setAudioChannelMuted(channel, true);
    expect(channel.gain).toBe(0.8);
    expect(isAudioChannelMuted(channel)).toBe(true);
    expect(webMock.backend.setSourceGain).toHaveBeenLastCalledWith(1, 0);
  });

  it('restores the stored gain on unmute rather than a default', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        gain: 0.8,
      },
    )!;
    setAudioChannelMuted(channel, true);
    setAudioChannelMuted(channel, false);
    expect(webMock.backend.setSourceGain).toHaveBeenLastCalledWith(1, 0.8);
  });

  it('keeps a gain change made while muted silent until unmute', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        gain: 0.8,
      },
    )!;
    setAudioChannelMuted(channel, true);
    setAudioChannelGain(channel, 0.25);
    expect(webMock.backend.setSourceGain).toHaveBeenLastCalledWith(1, 0);
    expect(channel.gain).toBe(0.25);
    setAudioChannelMuted(channel, false);
    expect(webMock.backend.setSourceGain).toHaveBeenLastCalledWith(1, 0.25);
  });

  it('is not a pause — the channel keeps playing while muted', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    setAudioChannelMuted(channel, true);
    expect(isAudioChannelPlaying(channel)).toBe(true);
  });

  it('carries the mute onto the next source when the channel restarts', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        gain: 0.6,
      },
    )!;
    setAudioChannelMuted(channel, true);
    stopAudioChannel(channel);
    resumeAudioChannel(channel);
    expect(webMock.backend.setSourceGain).toHaveBeenCalledWith(2, 0);
  });

  it('records the mute on a channel with no live source', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    stopAudioChannel(channel);
    expect(setAudioChannelMuted(channel, true)).toBe(true);
    expect(channel.muted).toBe(true);
  });
});

describe('setAudioChannelPan', () => {
  it('starts a channel centred', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(channel.pan).toBe(0);
    expect(webMock.backend.setSourcePan).toHaveBeenCalledWith(1, 0);
  });

  it('places a channel hard left and hard right', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelPan(channel, -1)).toBe(-1);
    expect(webMock.backend.setSourcePan).toHaveBeenLastCalledWith(1, -1);
    expect(setAudioChannelPan(channel, 1)).toBe(1);
    expect(webMock.backend.setSourcePan).toHaveBeenLastCalledWith(1, 1);
    expect(channel.pan).toBe(1);
  });

  it('clamps beyond the stereo range and reports the value it applied', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelPan(channel, -4)).toBe(-1);
    expect(channel.pan).toBe(-1);
    expect(webMock.backend.setSourcePan).toHaveBeenLastCalledWith(1, -1);
    expect(setAudioChannelPan(channel, 4)).toBe(1);
    expect(channel.pan).toBe(1);
    expect(webMock.backend.setSourcePan).toHaveBeenLastCalledWith(1, 1);
  });

  it('takes a live change while the channel is playing', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    setAudioChannelPan(channel, 0.5);
    expect(isAudioChannelPlaying(channel)).toBe(true);
    expect(webMock.backend.setSourcePan).toHaveBeenLastCalledWith(1, 0.5);
  });

  it('records the pan on a stopped channel and applies it to the next source', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    stopAudioChannel(channel);
    setAudioChannelPan(channel, -0.25);
    expect(channel.pan).toBe(-0.25);
    resumeAudioChannel(channel);
    expect(webMock.backend.setSourcePan).toHaveBeenLastCalledWith(2, -0.25);
  });

  it('survives a backend with no web node access', () => {
    const plainMock = {} as HostAudioDeviceCapability;
    plainMock.createBuffer = vi.fn().mockReturnValue(1);
    plainMock.createDevice = vi.fn().mockReturnValue(1);
    plainMock.createSource = vi.fn(() => 1 as unknown as AudioSourceHandle);
    plainMock.destroyBuffer = vi.fn();
    plainMock.destroyDevice = vi.fn();
    plainMock.destroySource = vi.fn();
    plainMock.getDeviceTime = vi.fn(() => 0);
    plainMock.onSourceEnded = vi.fn();
    plainMock.resumeDevice = vi.fn();
    plainMock.setSourceGain = vi.fn();
    plainMock.setSourcePan = vi.fn();
    plainMock.setSourcePlaybackRate = vi.fn();
    plainMock.startSource = vi.fn();
    plainMock.stopSource = vi.fn();
    const channel = playAudioResource(plainMock, device, createAudioResource(createAudioBuffer(44100, 1, 44100)))!;
    expect(setAudioChannelPan(channel, 0.75)).toBe(0.75);
    expect(plainMock.setSourcePan).toHaveBeenLastCalledWith(1, 0.75);
  });
});

describe('setAudioChannelPlaybackRate', () => {
  it('updates the channel playback rate through the backend', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    expect(setAudioChannelPlaybackRate(channel, 2)).toBe(2);
    expect(channel.playbackRate).toBe(2);
    expect(webMock.backend.setSourcePlaybackRate).toHaveBeenCalledWith(expect.anything(), 2);
  });
});

describe('setAudioChannelSourceRoute', () => {
  it('applies the route immediately to the active source', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    const route = vi.fn();
    setAudioChannelSourceRoute(channel, route);
    expect(route).toHaveBeenCalledWith(1);
  });

  it('reapplies the route after resume, seek, and loop source replacement', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        loops: 1,
      },
    )!;
    const route = vi.fn();
    setAudioChannelSourceRoute(channel, route);
    pauseAudioChannel(channel);
    resumeAudioChannel(channel);
    setAudioChannelCurrentTime(channel, 250);
    onEndedCallbacks.get(3)!();
    expect(route.mock.calls).toEqual([[1], [2], [3], [4]]);
  });

  it('retains an inactive route until the next source and allows clearing it', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
    )!;
    pauseAudioChannel(channel);
    const route = vi.fn();
    setAudioChannelSourceRoute(channel, route);
    expect(route).not.toHaveBeenCalled();
    resumeAudioChannel(channel);
    expect(route).toHaveBeenCalledWith(2);
    setAudioChannelSourceRoute(channel, null);
    pauseAudioChannel(channel);
    resumeAudioChannel(channel);
    expect(route).toHaveBeenCalledTimes(1);
  });
});

describe('stopAudioChannel', () => {
  it('stops playback and resets the current time', () => {
    const channel = playAudioResource(
      webMock.backend,
      device,
      createAudioResource(createAudioBuffer(44100, 1, 44100)),
      {
        currentTime: 500,
      },
    )!;
    stopAudioChannel(channel);
    expect(channel.currentTime).toBe(0);
    expect(channel.state).toBe('stopped');
    expect(webMock.backend.destroySource).toHaveBeenCalled();
  });
});
