import { createAudioDelayEffect, createAudioFilterEffect } from '@flighthq/audio-effects/contract';
import { createAudioBuffer, createAudioResource } from '@flighthq/audio/contract';
import type {
  AudioBusNodeHandle,
  AudioDeviceHandle,
  AudioMixerGraphHandle,
  AudioSourceHandle,
} from '@flighthq/host/contract';

import { pauseAudioChannel, playAudioResource, stopAudioChannel } from './audioChannel.ts';
import {
  addAudioBusToMixer,
  createAudioBus,
  createAudioMixer,
  destroyAudioMixer,
  explainAudioMixerSpatial,
  explainAudioMixerEffect,
  fadeAudioBusGain,
  getAudioBusEffects,
  getAudioMixerActiveChannels,
  initializeAudioBus,
  pauseAllAudioMixerChannels,
  resumeAllAudioMixerChannels,
  routeAudioBusToMixerBus,
  routeAudioChannelToMixerBus,
  routeAudioStreamToMixerBus,
  setAudioBusEffects,
  setAudioBusGain,
  setAudioBusMixerGuard,
  setAudioBusMuted,
  setAudioBusPan,
  setAudioBusSend,
  setAudioChannelEmitter,
  setAudioChannelSend,
  setAudioMixerMasterGain,
  setAudioMixerMasterMuted,
  setAudioStreamEmitter,
  setAudioStreamSend,
  stopAllAudioMixerChannels,
  unrouteAudioBusFromMixerBus,
  unrouteAudioChannelFromMixerBus,
  unrouteAudioStreamFromMixerBus,
  updateAudioMixer,
} from './audioMixer.ts';
import { createAudioEmitter, createAudioListener } from './audioSpatial.ts';
import { createAudioStream, destroyAudioStream, playAudioStream } from './audioStream.ts';
import type {
  AudioChannel,
  HostAudioDeviceCapability,
  HostAudioMixerCapability,
  HostAudioStreamCapability,
} from './types.ts';
import { AudioEffectExplanationReason, AudioMixerSpatialExplanationReason } from './types.ts';

let nextSourceHandle = 1;
let mockBackend: HostAudioDeviceCapability;
let mockMixer: HostAudioMixerCapability;
const device = 1 as unknown as AudioDeviceHandle;
const graph = 1 as unknown as AudioMixerGraphHandle;
const busNode = 1 as unknown as AudioBusNodeHandle;

function createMockBackend(): HostAudioDeviceCapability {
  const out = {} as HostAudioDeviceCapability;
  out.createBuffer = vi.fn().mockReturnValue(1);
  out.createDevice = vi.fn().mockReturnValue(1);
  out.createSource = vi.fn(() => nextSourceHandle++ as unknown as AudioSourceHandle);
  out.destroyBuffer = vi.fn();
  out.destroyDevice = vi.fn();
  out.destroySource = vi.fn();
  out.getDeviceTime = vi.fn().mockReturnValue(0);
  out.onSourceEnded = vi.fn();
  out.resumeDevice = vi.fn();
  out.setSourceGain = vi.fn();
  out.setSourcePan = vi.fn();
  out.setSourcePlaybackRate = vi.fn();
  out.startSource = vi.fn();
  out.stopSource = vi.fn();
  return out;
}

function createMockMixer(): HostAudioMixerCapability {
  const out = {} as HostAudioMixerCapability;
  out.createMixerGraph = vi.fn(() => graph);
  out.destroyMixerGraph = vi.fn();
  out.createBusNode = vi.fn(() => busNode);
  out.destroyBusNode = vi.fn();
  out.setBusNodeGain = vi.fn();
  out.setBusNodePan = vi.fn();
  out.fadeBusNodeGain = vi.fn();
  out.setMasterGain = vi.fn();
  out.routeSourceToBus = vi.fn();
  out.unrouteSource = vi.fn();
  out.routeSourceToDefault = vi.fn();
  return out;
}

// A mixer whose bus nodes are numbered in creation order and whose buses may feed other buses; a bus
// cannot feed itself.
function createMockBusTreeMixer(): HostAudioMixerCapability {
  const out = createMockMixer();
  let nextBusNode = 1;
  out.createBusNode = vi.fn(() => nextBusNode++ as unknown as AudioBusNodeHandle);
  out.setBusNodeParent = vi.fn(
    (_graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, parent: AudioBusNodeHandle | null) => bus !== parent,
  );
  out.setBusNodeSend = vi.fn(
    (_graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, target: AudioBusNodeHandle) => bus !== target,
  );
  return out;
}

// A mixer whose buses apply effect chains, with handlers for filters only.
function createMockEffectMixer(): HostAudioMixerCapability {
  const out = createMockMixer();
  out.setBusNodeEffects = vi.fn(() => true);
  out.isEffectKindSupported = vi.fn((kind: string) => kind === 'AudioFilterEffect');
  return out;
}

// A mixer that positions sound, recording each listener and emitter push.
function createMockSpatialMixer(): HostAudioMixerCapability {
  const out = createMockMixer();
  out.setGraphListener = vi.fn(() => true);
  out.setSourceEmitter = vi.fn(() => true);
  out.updateMixerGraph = vi.fn();
  return out;
}

function playChannel(): AudioChannel {
  const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
  expect(channel).not.toBeNull();
  return channel!;
}

function createMockStream(): HostAudioStreamCapability {
  const out = {} as HostAudioStreamCapability;
  out.createStreamSource = vi.fn(() => nextSourceHandle++ as unknown as AudioSourceHandle);
  out.getStreamPendingLength = vi.fn().mockReturnValue(0);
  out.getStreamPosition = vi.fn().mockReturnValue(0);
  out.queueStreamSamples = vi.fn().mockReturnValue(true);
  return out;
}

beforeEach(() => {
  nextSourceHandle = 1;
  mockBackend = createMockBackend();
  mockMixer = createMockMixer();
});

describe('addAudioBusToMixer', () => {
  it('registers the bus in the Web Audio graph without error', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus({ name: 'sfx', gain: 0.8 });
    expect(() => addAudioBusToMixer(mockMixer, mixer, bus)).not.toThrow();
    expect(mockMixer.createBusNode).toHaveBeenCalledWith(graph, 0.8, 0);
  });

  it('is idempotent — calling twice does not duplicate the bus', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus({ name: 'music' });
    addAudioBusToMixer(mockMixer, mixer, bus);
    expect(() => addAudioBusToMixer(mockMixer, mixer, bus)).not.toThrow();
    expect(mockMixer.createBusNode).toHaveBeenCalledOnce();
  });
});

describe('createAudioBus', () => {
  it('creates a bus with default values', () => {
    const bus = createAudioBus();
    expect(bus.gain).toBe(1);
    expect(bus.muted).toBe(false);
    expect(bus.name).toBe('');
    expect(bus.pan).toBe(0);
  });

  it('creates a bus with provided options', () => {
    const bus = createAudioBus({ gain: 0.7, muted: true, name: 'sfx', pan: 0.3 });
    expect(bus.gain).toBe(0.7);
    expect(bus.muted).toBe(true);
    expect(bus.name).toBe('sfx');
    expect(bus.pan).toBe(0.3);
  });
});

describe('createAudioMixer', () => {
  it('creates a mixer with default master values', () => {
    const mixer = createAudioMixer(mockMixer, device);
    expect(mixer.masterGain).toBe(1);
    expect(mixer.masterMuted).toBe(false);
    expect(mockMixer.createMixerGraph).toHaveBeenCalledWith(device, 1);
  });

  it('creates a mixer with provided options', () => {
    const mixer = createAudioMixer(mockMixer, device, { masterGain: 0.5, masterMuted: true });
    expect(mixer.masterGain).toBe(0.5);
    expect(mixer.masterMuted).toBe(true);
    expect(mockMixer.createMixerGraph).toHaveBeenCalledWith(device, 0);
  });
});

describe('destroyAudioMixer', () => {
  it('stops routed channels, clears the active set, and is safe to call twice', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(channel).not.toBeNull();
    routeAudioChannelToMixerBus(mockMixer, mixer, channel!, bus);
    destroyAudioMixer(mockMixer, mixer);
    expect(channel!.state).toBe('stopped');
    expect(getAudioMixerActiveChannels(mixer)).toHaveLength(0);
    expect(mockMixer.destroyBusNode).toHaveBeenCalledWith(graph, busNode);
    expect(mockMixer.destroyMixerGraph).toHaveBeenCalledWith(graph);
    expect(() => destroyAudioMixer(mockMixer, mixer)).not.toThrow();
    expect(mockMixer.destroyMixerGraph).toHaveBeenCalledOnce();
  });

  it('leaves a routed stream unrouted for later plays', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const stream = createAudioStream(2, 48000);
    routeAudioStreamToMixerBus(mockMixer, mixer, stream, createAudioBus());
    destroyAudioMixer(mockMixer, mixer);
    expect(playAudioStream(mockBackend, createMockStream(), device, stream)).toBe(true);
    expect(mockMixer.routeSourceToBus).not.toHaveBeenCalled();
  });
});

describe('explainAudioMixerEffect', () => {
  it('says whether the host applies the effect and why not', () => {
    const host = createMockEffectMixer();
    expect(explainAudioMixerEffect(host, createAudioFilterEffect())).toBe(AudioEffectExplanationReason.Ready);
    expect(explainAudioMixerEffect(host, createAudioDelayEffect())).toBe(AudioEffectExplanationReason.KindUnsupported);
    expect(explainAudioMixerEffect(mockMixer, createAudioFilterEffect())).toBe(
      AudioEffectExplanationReason.EffectsUnsupported,
    );
  });
});

describe('explainAudioMixerSpatial', () => {
  it('says whether the host has both a listener and emitters', () => {
    const host = createMockSpatialMixer();
    expect(explainAudioMixerSpatial(host)).toBe(AudioMixerSpatialExplanationReason.Ready);
    host.setGraphListener = undefined;
    expect(explainAudioMixerSpatial(host)).toBe(AudioMixerSpatialExplanationReason.SpatialUnsupported);
  });
});

describe('explicit provider-first mixer operations', () => {
  it('uses the provider supplied to each host operation instead of retaining the construction provider', () => {
    const operationProvider = createMockMixer();
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)))!;

    addAudioBusToMixer(operationProvider, mixer, bus);
    setAudioBusGain(operationProvider, bus, 0.5);
    setAudioBusMuted(operationProvider, bus, true);
    setAudioBusPan(operationProvider, bus, 0.25);
    fadeAudioBusGain(operationProvider, mixer, bus, 0.75, 100);
    setAudioMixerMasterGain(operationProvider, mixer, 0.4);
    setAudioMixerMasterMuted(operationProvider, mixer, true);
    routeAudioChannelToMixerBus(operationProvider, mixer, channel, bus);
    unrouteAudioChannelFromMixerBus(operationProvider, mixer, channel);
    destroyAudioMixer(operationProvider, mixer);

    expect(operationProvider.createBusNode).toHaveBeenCalled();
    expect(operationProvider.setBusNodeGain).toHaveBeenCalled();
    expect(operationProvider.setBusNodePan).toHaveBeenCalled();
    expect(operationProvider.fadeBusNodeGain).toHaveBeenCalled();
    expect(operationProvider.setMasterGain).toHaveBeenCalled();
    expect(operationProvider.routeSourceToBus).toHaveBeenCalled();
    expect(operationProvider.unrouteSource).toHaveBeenCalled();
    expect(operationProvider.routeSourceToDefault).toHaveBeenCalled();
    expect(operationProvider.destroyBusNode).toHaveBeenCalled();
    expect(operationProvider.destroyMixerGraph).toHaveBeenCalled();
    expect(mockMixer.createMixerGraph).toHaveBeenCalledOnce();
    expect(mockMixer.createBusNode).not.toHaveBeenCalled();
  });
});

describe('fadeAudioBusGain', () => {
  it('updates bus gain immediately when no audio context time has passed', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus({ gain: 1 });
    addAudioBusToMixer(mockMixer, mixer, bus);
    fadeAudioBusGain(mockMixer, mixer, bus, 0.5, 500);
    expect(bus.gain).toBe(0.5);
    expect(mockMixer.fadeBusNodeGain).toHaveBeenCalledWith(graph, busNode, 0.5, 500);
  });

  it('updates bus gain data when bus is not in a mixer', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus({ gain: 1 });
    fadeAudioBusGain(mockMixer, mixer, bus, 0.3, 200);
    expect(bus.gain).toBe(0.3);
  });
});

describe('getAudioBusEffects', () => {
  it('returns the chain in order', () => {
    const filter = createAudioFilterEffect();
    const delay = createAudioDelayEffect();
    const bus = createAudioBus();
    setAudioBusEffects(createMockEffectMixer(), bus, [filter, delay]);
    expect(getAudioBusEffects(bus)).toEqual([filter, delay]);
  });
});

describe('getAudioMixerActiveChannels', () => {
  it('returns an empty array for a new mixer', () => {
    const mixer = createAudioMixer(mockMixer, device);
    expect(getAudioMixerActiveChannels(mixer)).toHaveLength(0);
  });

  it('returns routed channels', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(channel).not.toBeNull();
    routeAudioChannelToMixerBus(mockMixer, mixer, channel!, bus);
    expect(getAudioMixerActiveChannels(mixer)).toHaveLength(1);
  });
});

describe('initializeAudioBus', () => {
  it('is the construction initializer of createAudioBus', () => {
    expect(typeof initializeAudioBus).toBe('function');
  });
});

describe('pauseAllAudioMixerChannels', () => {
  it('destroys the active source and marks playing channels as paused', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(channel).not.toBeNull();
    routeAudioChannelToMixerBus(mockMixer, mixer, channel!, bus);
    pauseAllAudioMixerChannels(mixer);
    expect(channel!.state).toBe('paused');
    expect(mockBackend.destroySource).toHaveBeenCalled();
  });
});

describe('resumeAllAudioMixerChannels', () => {
  it('creates a new source and marks paused channels as playing', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(channel).not.toBeNull();
    routeAudioChannelToMixerBus(mockMixer, mixer, channel!, bus);
    const createCountBefore = (mockBackend.createSource as ReturnType<typeof vi.fn>).mock.calls.length;
    pauseAllAudioMixerChannels(mixer);
    resumeAllAudioMixerChannels(mixer);
    expect(channel!.state).toBe('playing');
    expect((mockBackend.createSource as ReturnType<typeof vi.fn>).mock.calls.length).toBeGreaterThan(createCountBefore);
    expect(mockMixer.routeSourceToBus).toHaveBeenCalledTimes(2);
  });
});

describe('resumeAllAudioMixerChannels scope', () => {
  function playRouted(mixer: ReturnType<typeof createAudioMixer>, bus: ReturnType<typeof createAudioBus>) {
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)))!;
    routeAudioChannelToMixerBus(mockMixer, mixer, channel, bus);
    return channel;
  }

  function mixerWithBus() {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus({ name: 'sfx' });
    addAudioBusToMixer(mockMixer, mixer, bus);
    return { bus, mixer };
  }

  it('leaves a channel the caller paused independently still paused', () => {
    const { bus, mixer } = mixerWithBus();
    const mixerPaused = playRouted(mixer, bus);
    const callerPaused = playRouted(mixer, bus);

    pauseAudioChannel(callerPaused);
    pauseAllAudioMixerChannels(mixer);
    resumeAllAudioMixerChannels(mixer);

    expect(mixerPaused.state).toBe('playing');
    expect(callerPaused.state).toBe('paused');
  });

  it('resumes the channels it paused', () => {
    const { bus, mixer } = mixerWithBus();
    const channel = playRouted(mixer, bus);

    pauseAllAudioMixerChannels(mixer);
    expect(channel.state).toBe('paused');
    resumeAllAudioMixerChannels(mixer);

    expect(channel.state).toBe('playing');
  });

  it('does not resume a channel unrouted while the mixer was paused', () => {
    const { bus, mixer } = mixerWithBus();
    const channel = playRouted(mixer, bus);

    pauseAllAudioMixerChannels(mixer);
    unrouteAudioChannelFromMixerBus(mockMixer, mixer, channel);
    resumeAllAudioMixerChannels(mixer);

    expect(channel.state).toBe('paused');
  });

  it('does not resume a channel stopped while the mixer was paused', () => {
    const { bus, mixer } = mixerWithBus();
    const channel = playRouted(mixer, bus);

    pauseAllAudioMixerChannels(mixer);
    stopAllAudioMixerChannels(mixer);
    resumeAllAudioMixerChannels(mixer);

    expect(channel.state).toBe('stopped');
  });

  it('does not re-resume on a second call after the caller paused again', () => {
    const { bus, mixer } = mixerWithBus();
    const channel = playRouted(mixer, bus);

    pauseAllAudioMixerChannels(mixer);
    resumeAllAudioMixerChannels(mixer);
    pauseAudioChannel(channel);
    resumeAllAudioMixerChannels(mixer);

    expect(channel.state).toBe('paused');
  });
});

describe('routeAudioBusToMixerBus', () => {
  it('feeds a bus into another, adding both to the mixer', () => {
    const host = createMockBusTreeMixer();
    const mixer = createAudioMixer(host, device);
    const music = createAudioBus();
    const group = createAudioBus();
    expect(routeAudioBusToMixerBus(host, mixer, music, group)).toBe(true);
    expect(host.createBusNode).toHaveBeenCalledTimes(2);
    expect(host.setBusNodeParent).toHaveBeenLastCalledWith(graph, 1, 2);
  });
  it('refuses a cycle and a host whose buses only feed the master', () => {
    const host = createMockBusTreeMixer();
    const mixer = createAudioMixer(host, device);
    const bus = createAudioBus();
    expect(routeAudioBusToMixerBus(host, mixer, bus, bus)).toBe(false);
    const flat = createAudioMixer(mockMixer, device);
    expect(routeAudioBusToMixerBus(mockMixer, flat, bus, createAudioBus())).toBe(false);
    expect(mockMixer.createBusNode).not.toHaveBeenCalled();
  });
});

describe('routeAudioChannelToMixerBus', () => {
  it('adds the channel to the mixer active channels', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(channel).not.toBeNull();
    routeAudioChannelToMixerBus(mockMixer, mixer, channel!, bus);
    expect(getAudioMixerActiveChannels(mixer)).toContain(channel!);
    expect(mockMixer.routeSourceToBus).toHaveBeenCalledWith(graph, 1, busNode);
  });
});

describe('routeAudioStreamToMixerBus', () => {
  it('routes a live stream at once and each later source on play', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const host = createMockStream();
    const stream = createAudioStream(2, 48000);
    routeAudioStreamToMixerBus(mockMixer, mixer, stream, createAudioBus());
    expect(mockMixer.routeSourceToBus).not.toHaveBeenCalled();
    expect(playAudioStream(mockBackend, host, device, stream)).toBe(true);
    destroyAudioStream(stream);
    expect(playAudioStream(mockBackend, host, device, stream)).toBe(true);
    expect(mockMixer.routeSourceToBus).toHaveBeenNthCalledWith(1, graph, 1, busNode);
    expect(mockMixer.routeSourceToBus).toHaveBeenNthCalledWith(2, graph, 2, busNode);
  });

  it('moves a playing stream to the new bus', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const stream = createAudioStream(2, 48000);
    expect(playAudioStream(mockBackend, createMockStream(), device, stream)).toBe(true);
    routeAudioStreamToMixerBus(mockMixer, mixer, stream, createAudioBus());
    routeAudioStreamToMixerBus(mockMixer, mixer, stream, createAudioBus());
    expect(mockMixer.createBusNode).toHaveBeenCalledTimes(2);
    expect(mockMixer.routeSourceToBus).toHaveBeenCalledTimes(2);
  });
});

describe('setAudioBusEffects', () => {
  it('applies the chain in every mixer and in one joined later', () => {
    const host = createMockEffectMixer();
    const bus = createAudioBus();
    addAudioBusToMixer(host, createAudioMixer(host, device), bus);
    const chain = [createAudioFilterEffect(), createAudioDelayEffect()];
    expect(setAudioBusEffects(host, bus, chain)).toBe(true);
    addAudioBusToMixer(host, createAudioMixer(host, device), bus);
    expect(host.setBusNodeEffects).toHaveBeenCalledTimes(2);
    expect(host.setBusNodeEffects).toHaveBeenLastCalledWith(graph, busNode, chain);
  });
  it('stores the chain but returns false when the host applies no effects', () => {
    const bus = createAudioBus();
    expect(setAudioBusEffects(mockMixer, bus, [createAudioFilterEffect()])).toBe(false);
    expect(getAudioBusEffects(bus)).toHaveLength(1);
  });
});

describe('setAudioBusGain', () => {
  it('updates bus gain', () => {
    const bus = createAudioBus();
    expect(setAudioBusGain(mockMixer, bus, 0.5)).toBe(0.5);
    expect(bus.gain).toBe(0.5);
  });
});

describe('setAudioBusMixerGuard', () => {
  it('reports a bus-property write that reaches no mixer, for each setter', () => {
    const seen: string[] = [];
    setAudioBusMixerGuard((operation) => seen.push(operation));
    try {
      const orphan = createAudioBus({ name: 'orphan' });
      expect(setAudioBusGain(mockMixer, orphan, 0.25)).toBe(0.25);
      setAudioBusMuted(mockMixer, orphan, true);
      setAudioBusPan(mockMixer, orphan, -1);
    } finally {
      setAudioBusMixerGuard(null);
    }
    expect(seen).toEqual(['gain', 'mute', 'pan']);
  });

  it('stays silent for a bus that belongs to a mixer, and once uninstalled', () => {
    const seen: string[] = [];
    setAudioBusMixerGuard((operation) => seen.push(operation));
    try {
      const mixer = createAudioMixer(mockMixer, device);
      const bus = createAudioBus({ name: 'music' });
      addAudioBusToMixer(mockMixer, mixer, bus);
      setAudioBusGain(mockMixer, bus, 0.5);
      setAudioBusMuted(mockMixer, bus, true);
      setAudioBusPan(mockMixer, bus, 0.5);
      expect(seen).toEqual([]);
      expect(mockMixer.setBusNodeGain).toHaveBeenLastCalledWith(graph, busNode, 0);
      expect(mockMixer.setBusNodePan).toHaveBeenCalledWith(graph, busNode, 0.5);
    } finally {
      setAudioBusMixerGuard(null);
    }
    setAudioBusGain(mockMixer, createAudioBus({ name: 'orphan2' }), 0.75);
    expect(seen).toEqual([]);
  });
});

describe('setAudioBusMuted', () => {
  it('mutes the bus', () => {
    const bus = createAudioBus();
    expect(setAudioBusMuted(mockMixer, bus, true)).toBe(true);
    expect(bus.muted).toBe(true);
  });
});

describe('setAudioBusPan', () => {
  it('sets bus pan and clamps to [-1, 1]', () => {
    const bus = createAudioBus();
    expect(setAudioBusPan(mockMixer, bus, 0.5)).toBe(0.5);
    expect(setAudioBusPan(mockMixer, bus, 2)).toBe(1);
    expect(setAudioBusPan(mockMixer, bus, -2)).toBe(-1);
  });
});

describe('setAudioBusSend', () => {
  it('copies a bus into another, adding both to the mixer', () => {
    const host = createMockBusTreeMixer();
    const mixer = createAudioMixer(host, device);
    const dry = createAudioBus();
    const aux = createAudioBus();
    expect(setAudioBusSend(host, mixer, dry, aux, 0.25)).toBe(true);
    expect(host.createBusNode).toHaveBeenCalledTimes(2);
    expect(host.setBusNodeSend).toHaveBeenLastCalledWith(graph, 1, 2, 0.25);
  });
  it('sends a negative or non-finite gain as 0, which removes the send', () => {
    const host = createMockBusTreeMixer();
    const mixer = createAudioMixer(host, device);
    const dry = createAudioBus();
    const aux = createAudioBus();
    setAudioBusSend(host, mixer, dry, aux, Number.NaN);
    expect(host.setBusNodeSend).toHaveBeenLastCalledWith(graph, 1, 2, 0);
    setAudioBusSend(host, mixer, dry, aux, -1);
    expect(host.setBusNodeSend).toHaveBeenLastCalledWith(graph, 1, 2, 0);
  });
  it('refuses a cycle, a destroyed mixer and a host with no sends', () => {
    const host = createMockBusTreeMixer();
    const mixer = createAudioMixer(host, device);
    const bus = createAudioBus();
    expect(setAudioBusSend(host, mixer, bus, bus, 1)).toBe(false);
    destroyAudioMixer(host, mixer);
    expect(setAudioBusSend(host, mixer, bus, createAudioBus(), 1)).toBe(false);
    const flat = createAudioMixer(mockMixer, device);
    expect(setAudioBusSend(mockMixer, flat, bus, createAudioBus(), 1)).toBe(false);
    expect(mockMixer.createBusNode).not.toHaveBeenCalled();
  });
});

describe('setAudioChannelEmitter', () => {
  it('positions the channel only from the next update', () => {
    const host = createMockSpatialMixer();
    const mixer = createAudioMixer(host, device);
    const channel = playChannel();
    const emitter = createAudioEmitter();
    setAudioChannelEmitter(mixer, channel, emitter);
    expect(host.setSourceEmitter).not.toHaveBeenCalled();
    expect(updateAudioMixer(host, mixer, createAudioListener())).toBe(true);
    expect(host.setSourceEmitter).toHaveBeenCalledWith(graph, 1, emitter);
  });
});

describe('setAudioChannelSend', () => {
  it('sends the live source and removes the tap at zero gain', () => {
    const host = createMockMixer();
    host.setSourceSend = vi.fn(() => true);
    const mixer = createAudioMixer(host, device);
    const bus = createAudioBus();
    const channel = playChannel();
    expect(setAudioChannelSend(host, mixer, channel, bus, 0.25)).toBe(true);
    expect(host.setSourceSend).toHaveBeenLastCalledWith(graph, 1, 1, 0.25);
    expect(setAudioChannelSend(host, mixer, channel, bus, Number.NaN)).toBe(true);
    expect(host.setSourceSend).toHaveBeenLastCalledWith(graph, 1, 1, 0);
  });
});

describe('setAudioMixerMasterGain', () => {
  it('updates the master gain', () => {
    const mixer = createAudioMixer(mockMixer, device);
    expect(setAudioMixerMasterGain(mockMixer, mixer, 0.5)).toBe(0.5);
    expect(mixer.masterGain).toBe(0.5);
    expect(mockMixer.setMasterGain).toHaveBeenCalledWith(graph, 0.5);
  });
});

describe('setAudioMixerMasterMuted', () => {
  it('mutes the master', () => {
    const mixer = createAudioMixer(mockMixer, device);
    expect(setAudioMixerMasterMuted(mockMixer, mixer, true)).toBe(true);
    expect(mixer.masterMuted).toBe(true);
    expect(mockMixer.setMasterGain).toHaveBeenCalledWith(graph, 0);
  });
});

describe('setAudioStreamEmitter', () => {
  it('positions the stream once it plays', () => {
    const host = createMockSpatialMixer();
    const mixer = createAudioMixer(host, device);
    const stream = createAudioStream(2, 48000);
    const emitter = createAudioEmitter();
    setAudioStreamEmitter(mixer, stream, emitter);
    updateAudioMixer(host, mixer, createAudioListener());
    expect(host.setSourceEmitter).not.toHaveBeenCalled();
    expect(playAudioStream(mockBackend, createMockStream(), device, stream)).toBe(true);
    updateAudioMixer(host, mixer, createAudioListener());
    expect(host.setSourceEmitter).toHaveBeenCalledWith(graph, 1, emitter);
  });
});

describe('setAudioStreamSend', () => {
  it('sends the live source and removes the tap at zero gain', () => {
    const host = createMockMixer();
    host.setSourceSend = vi.fn(() => true);
    const mixer = createAudioMixer(host, device);
    const bus = createAudioBus();
    const stream = createAudioStream(2, 48000);
    expect(setAudioStreamSend(host, mixer, stream, bus, 1)).toBe(false);
    expect(playAudioStream(mockBackend, createMockStream(), device, stream)).toBe(true);
    expect(setAudioStreamSend(host, mixer, stream, bus, 0.25)).toBe(true);
    expect(host.setSourceSend).toHaveBeenLastCalledWith(graph, 1, 1, 0.25);
    expect(setAudioStreamSend(host, mixer, stream, bus, Number.NaN)).toBe(true);
    expect(host.setSourceSend).toHaveBeenLastCalledWith(graph, 1, 1, 0);
  });
});

describe('stopAllAudioMixerChannels', () => {
  it('stops all routed channels and clears the active set', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(channel).not.toBeNull();
    routeAudioChannelToMixerBus(mockMixer, mixer, channel!, bus);
    stopAllAudioMixerChannels(mixer);
    expect(channel!.state).toBe('stopped');
    expect(getAudioMixerActiveChannels(mixer)).toHaveLength(0);
  });

  it('stops the underlying source, not just the channel state', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)))!;
    routeAudioChannelToMixerBus(mockMixer, mixer, channel, bus);
    const stopSource = mockBackend.stopSource as unknown as ReturnType<typeof vi.fn>;
    const destroySource = mockBackend.destroySource as unknown as ReturnType<typeof vi.fn>;
    const before = stopSource.mock.calls.length + destroySource.mock.calls.length;

    stopAllAudioMixerChannels(mixer);

    expect(stopSource.mock.calls.length + destroySource.mock.calls.length).toBeGreaterThan(before);
    expect(channel.state).toBe('stopped');
    expect(channel.currentTime).toBe(0);
  });

  it('stops every routed channel, not only the first', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const first = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)))!;
    const second = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)))!;
    routeAudioChannelToMixerBus(mockMixer, mixer, first, bus);
    routeAudioChannelToMixerBus(mockMixer, mixer, second, bus);

    stopAllAudioMixerChannels(mixer);

    expect(first.state).toBe('stopped');
    expect(second.state).toBe('stopped');
    expect(getAudioMixerActiveChannels(mixer)).toEqual([]);
  });
});
describe('unrouteAudioBusFromMixerBus', () => {
  it('feeds the bus back into the master', () => {
    const host = createMockBusTreeMixer();
    const mixer = createAudioMixer(host, device);
    const music = createAudioBus();
    expect(routeAudioBusToMixerBus(host, mixer, music, createAudioBus())).toBe(true);
    expect(unrouteAudioBusFromMixerBus(host, mixer, music)).toBe(true);
    expect(host.setBusNodeParent).toHaveBeenLastCalledWith(graph, 1, null);
  });
  it('returns false for a bus not in the mixer', () => {
    const host = createMockBusTreeMixer();
    const mixer = createAudioMixer(host, device);
    expect(unrouteAudioBusFromMixerBus(host, mixer, createAudioBus())).toBe(false);
  });
});

describe('unrouteAudioChannelFromMixerBus', () => {
  it('removes the channel from the mixer active channels', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const bus = createAudioBus();
    const channel = playAudioResource(mockBackend, device, createAudioResource(createAudioBuffer(44100, 1, 44100)));
    expect(channel).not.toBeNull();
    routeAudioChannelToMixerBus(mockMixer, mixer, channel!, bus);
    unrouteAudioChannelFromMixerBus(mockMixer, mixer, channel!);
    expect(getAudioMixerActiveChannels(mixer)).toHaveLength(0);
    expect(mockMixer.unrouteSource).toHaveBeenCalledWith(graph, 1);
    expect(mockMixer.routeSourceToDefault).toHaveBeenCalledWith(graph, 1);
  });
});

describe('unrouteAudioStreamFromMixerBus', () => {
  it('returns the live source to default and forgets the bus', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const host = createMockStream();
    const stream = createAudioStream(2, 48000);
    routeAudioStreamToMixerBus(mockMixer, mixer, stream, createAudioBus());
    expect(playAudioStream(mockBackend, host, device, stream)).toBe(true);
    unrouteAudioStreamFromMixerBus(mockMixer, mixer, stream);
    expect(mockMixer.unrouteSource).toHaveBeenCalledWith(graph, 1);
    expect(mockMixer.routeSourceToDefault).toHaveBeenCalledWith(graph, 1);
    destroyAudioStream(stream);
    expect(playAudioStream(mockBackend, host, device, stream)).toBe(true);
    expect(mockMixer.routeSourceToBus).toHaveBeenCalledOnce();
  });

  it('ignores a stream the mixer never routed', () => {
    const mixer = createAudioMixer(mockMixer, device);
    unrouteAudioStreamFromMixerBus(mockMixer, mixer, createAudioStream(1, 8000));
    expect(mockMixer.unrouteSource).not.toHaveBeenCalled();
  });

  it('forgets the bus of a stopped stream without touching the host', () => {
    const mixer = createAudioMixer(mockMixer, device);
    const stream = createAudioStream(2, 48000);
    routeAudioStreamToMixerBus(mockMixer, mixer, stream, createAudioBus());
    unrouteAudioStreamFromMixerBus(mockMixer, mixer, stream);
    expect(mockMixer.unrouteSource).not.toHaveBeenCalled();
    expect(mockMixer.routeSourceToDefault).not.toHaveBeenCalled();
  });
});

describe('updateAudioMixer', () => {
  it('places the listener, then each emitter as it stands, then steps the engine', () => {
    const host = createMockSpatialMixer();
    const mixer = createAudioMixer(host, device);
    const channel = playChannel();
    const emitter = createAudioEmitter();
    const listener = createAudioListener();
    setAudioChannelEmitter(mixer, channel, emitter);
    expect(updateAudioMixer(host, mixer, listener)).toBe(true);
    expect(host.setGraphListener).toHaveBeenCalledWith(graph, listener);
    expect(host.setSourceEmitter).toHaveBeenCalledWith(graph, 1, emitter);
    expect(host.updateMixerGraph).toHaveBeenCalledWith(graph);
    const order = [host.setGraphListener, host.setSourceEmitter, host.updateMixerGraph].map(
      (fn) => vi.mocked(fn!).mock.invocationCallOrder[0],
    );
    expect(order).toEqual([...order].sort((a, b) => a! - b!));
  });
  it('unpositions a voice once after its emitter is taken away', () => {
    const host = createMockSpatialMixer();
    const mixer = createAudioMixer(host, device);
    const channel = playChannel();
    const listener = createAudioListener();
    setAudioChannelEmitter(mixer, channel, createAudioEmitter());
    updateAudioMixer(host, mixer, listener);
    setAudioChannelEmitter(mixer, channel, null);
    updateAudioMixer(host, mixer, listener);
    updateAudioMixer(host, mixer, listener);
    const clears = vi.mocked(host.setSourceEmitter!).mock.calls.filter((call) => call[2] === null);
    expect(clears).toEqual([[graph, 1, null]]);
  });
  it('skips a stopped voice', () => {
    const host = createMockSpatialMixer();
    const mixer = createAudioMixer(host, device);
    const channel = playChannel();
    setAudioChannelEmitter(mixer, channel, createAudioEmitter());
    stopAudioChannel(channel);
    updateAudioMixer(host, mixer, createAudioListener());
    expect(host.setSourceEmitter).not.toHaveBeenCalled();
  });
  it('refuses a host that does not position sound and a destroyed mixer', () => {
    const host = createMockSpatialMixer();
    const mixer = createAudioMixer(host, device);
    const listener = createAudioListener();
    expect(updateAudioMixer(mockMixer, createAudioMixer(mockMixer, device), listener)).toBe(false);
    destroyAudioMixer(host, mixer);
    expect(updateAudioMixer(host, mixer, listener)).toBe(false);
    expect(host.setGraphListener).not.toHaveBeenCalled();
  });
});
