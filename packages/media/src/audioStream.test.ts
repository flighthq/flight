import { createAudioFilterEffect } from '@flighthq/audio-effects/contract';
import type { AudioDeviceHandle, AudioSourceHandle } from '@flighthq/host/contract';
import { connectSignal } from '@flighthq/signals/contract';
import { describe, expect, it } from 'vitest';

import {
  createAudioStream,
  destroyAudioStream,
  getAudioStreamEffects,
  getAudioStreamPendingLength,
  getAudioStreamPosition,
  getAudioStreamSourceHandle,
  isAudioStreamPlaying,
  pauseAudioStream,
  playAudioStream,
  queueAudioStreamSamples,
  resumeAudioStream,
  setAudioStreamEffects,
  setAudioStreamGain,
  setAudioStreamLowWaterLength,
  setAudioStreamMuted,
  setAudioStreamPan,
  setAudioStreamSourceRoute,
} from './audioStream.ts';
import type { AudioStream, HostAudioDeviceCapability, HostAudioStreamCapability } from './types.ts';

interface StreamMock {
  device: HostAudioDeviceCapability;
  events: string[];
  needsSamples: (() => void) | null;
  pending: number;
  position: number;
  refuse: boolean;
  stream: HostAudioStreamCapability;
}

// One event log across both capabilities, so a test reads the order of every host call.
function streamMock(): StreamMock {
  const mock = { events: [] as string[], needsSamples: null, pending: 0, position: 0, refuse: false } as StreamMock;
  let nextSource = 20;
  const log = (event: string): void => {
    mock.events.push(event);
  };
  mock.device = {
    createBuffer: () => 0,
    createDevice: () => 0,
    createSource: () => 0,
    destroyBuffer: () => {},
    destroyDevice: () => {},
    destroySource: (source: AudioSourceHandle) => log(`destroy-source:${source}`),
    getDeviceTime: () => 0,
    onSourceEnded: () => {},
    resumeDevice: (device: AudioDeviceHandle) => log(`resume:${device}`),
    setSourceGain: (source: AudioSourceHandle, gain: number) => log(`gain:${source}:${gain}`),
    setSourcePan: (source: AudioSourceHandle, pan: number) => log(`pan:${source}:${pan}`),
    setSourcePlaybackRate: () => {},
    startSource: (source: AudioSourceHandle, offset: number, duration: number) =>
      log(`start:${source}:${offset}:${duration}`),
    stopSource: (source: AudioSourceHandle) => log(`stop:${source}`),
  } as unknown as HostAudioDeviceCapability;
  mock.stream = {
    createStreamSource: (device, channels, sampleRate) => {
      if (mock.refuse) return 0 as AudioSourceHandle;
      const source = nextSource++ as AudioSourceHandle;
      log(`create-stream:${device}:${channels}:${sampleRate}:${source}`);
      return source;
    },
    getStreamPendingLength: (source) => {
      log(`pending:${source}`);
      return mock.pending;
    },
    onStreamNeedsSamples: (source, lowWaterLength, listener) => {
      log(`needs-samples:${source}:${lowWaterLength}:${listener === null ? 'clear' : 'set'}`);
      mock.needsSamples = listener;
    },
    getStreamPosition: (source) => {
      log(`position:${source}`);
      return mock.position;
    },
    queueStreamSamples: (source, samples) => {
      log(`queue:${source}:${samples.length}`);
      return true;
    },
  };
  return mock;
}

function playing(): { mock: StreamMock; stream: AudioStream } {
  const mock = streamMock();
  const stream = createAudioStream(2, 44100);
  expect(playAudioStream(mock.device, mock.stream, 1 as AudioDeviceHandle, stream)).toBe(true);
  mock.events.length = 0;
  return { mock, stream };
}

function takeEvents(mock: StreamMock): string[] {
  return mock.events.splice(0);
}

describe('createAudioStream', () => {
  it('allocates a stopped stream at unit gain and centre pan without a source', () => {
    const stream = createAudioStream(2, 48000);
    expect(stream).toEqual({
      channels: 2,
      gain: 1,
      lowWaterLength: 0,
      muted: false,
      onNeedsSamples: stream.onNeedsSamples,
      pan: 0,
      sampleRate: 48000,
      state: 'stopped',
    });
    expect(getAudioStreamSourceHandle(stream)).toBe(0);
    expect(getAudioStreamPendingLength(stream)).toBe(0);
  });
});

describe('destroyAudioStream', () => {
  it('releases the source once and leaves reads at zero', () => {
    const { mock, stream } = playing();
    mock.pending = 9;
    destroyAudioStream(stream);
    destroyAudioStream(stream);
    expect(takeEvents(mock)).toEqual(['destroy-source:20']);
    expect(stream.state).toBe('stopped');
    expect(getAudioStreamPendingLength(stream)).toBe(0);
    expect(getAudioStreamPosition(stream)).toBe(0);
    expect(queueAudioStreamSamples(stream, new Float32Array(2))).toBe(false);
    expect(takeEvents(mock)).toEqual([]);
  });
});

describe('getAudioStreamEffects', () => {
  it('reads back a copy of the chain last set', () => {
    const stream = createAudioStream(1, 48000);
    const filter = createAudioFilterEffect();
    setAudioStreamEffects(stream, [filter]);
    expect(getAudioStreamEffects(stream)).toEqual([filter]);
  });
});

describe('getAudioStreamPendingLength', () => {
  it('reads the frames the host still holds', () => {
    const { mock, stream } = playing();
    mock.pending = 128;
    expect(getAudioStreamPendingLength(stream)).toBe(128);
    expect(takeEvents(mock)).toEqual(['pending:20']);
  });
});

describe('getAudioStreamPosition', () => {
  it('reads the frames the host has played', () => {
    const { mock, stream } = playing();
    mock.position = 64;
    expect(getAudioStreamPosition(stream)).toBe(64);
    expect(takeEvents(mock)).toEqual(['position:20']);
  });
});

describe('getAudioStreamSourceHandle', () => {
  it('returns the live source and zero after destroy', () => {
    const { stream } = playing();
    expect(getAudioStreamSourceHandle(stream)).toBe(20);
    destroyAudioStream(stream);
    expect(getAudioStreamSourceHandle(stream)).toBe(0);
  });
});

describe('isAudioStreamPlaying', () => {
  it('follows pause and resume', () => {
    const { stream } = playing();
    expect(isAudioStreamPlaying(stream)).toBe(true);
    pauseAudioStream(stream);
    expect(isAudioStreamPlaying(stream)).toBe(false);
    resumeAudioStream(stream);
    expect(isAudioStreamPlaying(stream)).toBe(true);
  });
});

describe('pauseAudioStream', () => {
  it('stops the source once and keeps it', () => {
    const { mock, stream } = playing();
    pauseAudioStream(stream);
    pauseAudioStream(stream);
    expect(takeEvents(mock)).toEqual(['stop:20']);
    expect(stream.state).toBe('paused');
    expect(getAudioStreamSourceHandle(stream)).toBe(20);
  });
});

describe('playAudioStream', () => {
  it('creates and starts a stream source with the stream settings', () => {
    const mock = streamMock();
    const stream = createAudioStream(1, 22050);
    setAudioStreamGain(stream, 0.5);
    setAudioStreamPan(stream, -0.25);
    expect(takeEvents(mock)).toEqual([]);
    expect(playAudioStream(mock.device, mock.stream, 7 as AudioDeviceHandle, stream)).toBe(true);
    expect(takeEvents(mock)).toEqual([
      'create-stream:7:1:22050:20',
      'gain:20:0.5',
      'pan:20:-0.25',
      'needs-samples:20:0:set',
      'start:20:0:0',
      'resume:7',
    ]);
    expect(stream.state).toBe('playing');
  });

  it('fires the needs-samples signal from the host listener at the low-water length', () => {
    const mock = streamMock();
    const stream = createAudioStream(2, 44100);
    setAudioStreamLowWaterLength(stream, 512);
    let fired = 0;
    connectSignal(stream.onNeedsSamples, () => fired++);
    expect(playAudioStream(mock.device, mock.stream, 7 as AudioDeviceHandle, stream)).toBe(true);
    expect(takeEvents(mock)).toContain('needs-samples:20:512:set');
    mock.needsSamples?.();
    expect(fired).toBe(1);
  });

  it('plays without a needs-samples listener when the host cannot signal', () => {
    const mock = streamMock();
    delete mock.stream.onStreamNeedsSamples;
    const stream = createAudioStream(2, 44100);
    expect(playAudioStream(mock.device, mock.stream, 7 as AudioDeviceHandle, stream)).toBe(true);
    expect(mock.needsSamples).toBe(null);
  });

  it('plays a muted stream silent', () => {
    const mock = streamMock();
    const stream = createAudioStream(1, 22050);
    setAudioStreamMuted(stream, true);
    expect(playAudioStream(mock.device, mock.stream, 7 as AudioDeviceHandle, stream)).toBe(true);
    expect(takeEvents(mock)[1]).toBe('gain:20:0');
  });

  it('refuses a stream that already owns a source and replays after destroy', () => {
    const mock = streamMock();
    const stream = createAudioStream(2, 44100);
    const device = 1 as AudioDeviceHandle;
    expect(playAudioStream(mock.device, mock.stream, device, stream)).toBe(true);
    pauseAudioStream(stream);
    takeEvents(mock);
    expect(playAudioStream(mock.device, mock.stream, device, stream)).toBe(false);
    expect(takeEvents(mock)).toEqual([]);
    destroyAudioStream(stream);
    expect(playAudioStream(mock.device, mock.stream, device, stream)).toBe(true);
    expect(getAudioStreamSourceHandle(stream)).toBe(21);
  });

  it('refuses an empty format without asking the host', () => {
    const mock = streamMock();
    const device = 1 as AudioDeviceHandle;
    for (const stream of [
      createAudioStream(0, 44100),
      createAudioStream(1.5, 44100),
      createAudioStream(2, 0),
      createAudioStream(2, Number.NaN),
    ]) {
      expect(playAudioStream(mock.device, mock.stream, device, stream)).toBe(false);
      expect(stream.state).toBe('stopped');
    }
    expect(takeEvents(mock)).toEqual([]);
  });

  it('returns false when the host refuses the source', () => {
    const mock = streamMock();
    mock.refuse = true;
    const stream = createAudioStream(2, 44100);
    expect(playAudioStream(mock.device, mock.stream, 1 as AudioDeviceHandle, stream)).toBe(false);
    expect(takeEvents(mock)).toEqual([]);
    expect(getAudioStreamSourceHandle(stream)).toBe(0);
  });
});

describe('queueAudioStreamSamples', () => {
  it('forwards whole frames and refuses a partial frame', () => {
    const { mock, stream } = playing();
    expect(queueAudioStreamSamples(stream, new Float32Array([0.1, 0.2, 0.3, 0.4]))).toBe(true);
    expect(queueAudioStreamSamples(stream, new Float32Array([0.1, 0.2, 0.3]))).toBe(false);
    expect(takeEvents(mock)).toEqual(['queue:20:4']);
  });
});

describe('resumeAudioStream', () => {
  it('restarts only a paused stream', () => {
    const { mock, stream } = playing();
    resumeAudioStream(stream);
    pauseAudioStream(stream);
    resumeAudioStream(stream);
    expect(takeEvents(mock)).toEqual(['stop:20', 'start:20:0:0', 'resume:1']);
    destroyAudioStream(stream);
    takeEvents(mock);
    resumeAudioStream(stream);
    expect(takeEvents(mock)).toEqual([]);
  });
});

describe('setAudioStreamEffects', () => {
  function effectsMock(): StreamMock {
    const mock = streamMock();
    mock.device.setSourceEffects = (source, effects) => {
      mock.events.push(`effects:${source}:${effects.map((effect) => effect.kind).join(',')}`);
      return true;
    };
    return mock;
  }
  it('applies the chain to the playing source', () => {
    const mock = effectsMock();
    const stream = createAudioStream(2, 48000);
    expect(playAudioStream(mock.device, mock.stream, 1 as AudioDeviceHandle, stream)).toBe(true);
    mock.events.length = 0;
    expect(setAudioStreamEffects(stream, [createAudioFilterEffect()])).toBe(true);
    expect(mock.events).toEqual(['effects:20:AudioFilterEffect']);
  });
  it('keeps the chain of a stopped stream for its next play', () => {
    const mock = effectsMock();
    const stream = createAudioStream(2, 48000);
    expect(setAudioStreamEffects(stream, [createAudioFilterEffect()])).toBe(false);
    expect(playAudioStream(mock.device, mock.stream, 1 as AudioDeviceHandle, stream)).toBe(true);
    expect(mock.events).toContain('effects:20:AudioFilterEffect');
    expect(mock.events.indexOf('effects:20:AudioFilterEffect')).toBeLessThan(mock.events.indexOf('start:20:0:0'));
  });
});

describe('setAudioStreamGain', () => {
  it('writes the source gain unless muted', () => {
    const { mock, stream } = playing();
    expect(setAudioStreamGain(stream, 0.5)).toBe(0.5);
    setAudioStreamMuted(stream, true);
    setAudioStreamGain(stream, 0.25);
    expect(takeEvents(mock)).toEqual(['gain:20:0.5', 'gain:20:0']);
    expect(stream.gain).toBe(0.25);
  });
});

describe('setAudioStreamLowWaterLength', () => {
  it('stores the mark and re-registers the live source listener', () => {
    const idle = createAudioStream(2, 44100);
    expect(setAudioStreamLowWaterLength(idle, 64)).toBe(64);
    expect(idle.lowWaterLength).toBe(64);
    const { mock, stream } = playing();
    expect(setAudioStreamLowWaterLength(stream, 256)).toBe(256);
    expect(takeEvents(mock)).toEqual(['needs-samples:20:256:set']);
    destroyAudioStream(stream);
    takeEvents(mock);
    setAudioStreamLowWaterLength(stream, 128);
    expect(takeEvents(mock)).toEqual([]);
  });
});

describe('setAudioStreamMuted', () => {
  it('silences and restores the kept gain', () => {
    const { mock, stream } = playing();
    setAudioStreamGain(stream, 0.5);
    setAudioStreamMuted(stream, true);
    setAudioStreamMuted(stream, false);
    expect(takeEvents(mock)).toEqual(['gain:20:0.5', 'gain:20:0', 'gain:20:0.5']);
  });
});

describe('setAudioStreamPan', () => {
  it('clamps and writes the source pan', () => {
    const { mock, stream } = playing();
    expect(setAudioStreamPan(stream, -0.5)).toBe(-0.5);
    expect(setAudioStreamPan(stream, 3)).toBe(1);
    expect(takeEvents(mock)).toEqual(['pan:20:-0.5', 'pan:20:1']);
  });
});

describe('setAudioStreamSourceRoute', () => {
  it('routes the live source now and every replayed source', () => {
    const { mock, stream } = playing();
    const routed: number[] = [];
    setAudioStreamSourceRoute(stream, (source) => routed.push(source));
    destroyAudioStream(stream);
    expect(playAudioStream(mock.device, mock.stream, 1 as AudioDeviceHandle, stream)).toBe(true);
    expect(routed).toEqual([20, 21]);
  });

  it('clears the route for later plays', () => {
    const { mock, stream } = playing();
    const routed: number[] = [];
    setAudioStreamSourceRoute(stream, (source) => routed.push(source));
    setAudioStreamSourceRoute(stream, null);
    destroyAudioStream(stream);
    expect(playAudioStream(mock.device, mock.stream, 1 as AudioDeviceHandle, stream)).toBe(true);
    expect(routed).toEqual([20]);
  });
});
