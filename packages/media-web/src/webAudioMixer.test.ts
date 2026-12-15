import {
  AudioFilterType,
  createAudioCompressorEffect,
  createAudioDelayEffect,
  createAudioFilterEffect,
  createAudioReverbEffect,
} from '@flighthq/audio-effects/contract';
import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type { AudioDeviceHandle, AudioMixerGraphHandle, AudioSourceHandle } from '@flighthq/host/contract';
import { AudioDistanceModel, createAudioEmitter, createAudioListener } from '@flighthq/media/contract';

import { webHostAudioDevice } from './webAudioDevice.ts';
import { webHostAudioMixer } from './webAudioMixer.ts';

let device: AudioDeviceHandle | null = null;

afterEach(() => {
  if (device !== null) webHostAudioDevice.destroyDevice(device);
  device = null;
  vi.unstubAllGlobals();
});

describe('webHostAudioMixer', () => {
  it('exposes the frozen operation surface', () => {
    expect(Object.keys(webHostAudioMixer).sort()).toEqual([
      'createBusNode',
      'createMixerGraph',
      'destroyBusNode',
      'destroyMixerGraph',
      'fadeBusNodeGain',
      'isEffectKindSupported',
      'routeSourceToBus',
      'routeSourceToDefault',
      'setBusNodeEffects',
      'setBusNodeGain',
      'setBusNodePan',
      'setBusNodeParent',
      'setBusNodeSend',
      'setGraphListener',
      'setMasterGain',
      'setSourceEmitter',
      'setSourceSend',
      'unrouteSource',
    ]);
  });

  it('creates and destroys a master graph for the device context', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 0.75);
    const master = audio.gains[0]!;

    expect(graph).not.toBe(0);
    expect(master.gain.value).toBe(0.75);
    expect(master.connect).toHaveBeenCalledWith(audio.destination);

    webHostAudioMixer.setMasterGain(graph, 0.25);
    expect(master.gain.value).toBe(0.25);
    webHostAudioMixer.destroyMixerGraph(graph);
    expect(master.disconnect).toHaveBeenCalledOnce();
  });

  it('creates, updates, fades, and destroys a bus chain', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const bus = webHostAudioMixer.createBusNode(graph, 0.6, -0.2);
    const master = audio.gains[0]!;
    const gain = audio.gains[1]!;
    const panner = audio.panners[0]!;

    expect(bus).not.toBe(0);
    expect(gain.gain.value).toBe(0.6);
    expect(panner.pan.value).toBe(-0.2);
    expect(gain.connect).toHaveBeenCalledWith(panner);
    expect(panner.connect).toHaveBeenCalledWith(master);

    webHostAudioMixer.setBusNodeGain(graph, bus, 0.4);
    webHostAudioMixer.setBusNodePan(graph, bus, 0.5);
    webHostAudioMixer.fadeBusNodeGain(graph, bus, 0.8, 500);
    expect(gain.gain.cancelScheduledValues).toHaveBeenCalledWith(2);
    expect(gain.gain.setValueAtTime).toHaveBeenCalledWith(0.4, 2);
    expect(gain.gain.linearRampToValueAtTime).toHaveBeenCalledWith(0.8, 2.5);
    expect(panner.pan.value).toBe(0.5);

    webHostAudioMixer.destroyBusNode(graph, bus);
    expect(gain.disconnect).toHaveBeenCalledOnce();
    expect(panner.disconnect).toHaveBeenCalledOnce();
  });

  it('builds a bus effect chain between its input and its gain, leaving out kinds it cannot apply', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const bus = webHostAudioMixer.createBusNode(graph, 1, 0);
    const busGain = audio.gains[1]!;
    const busInput = audio.gains[2]!;
    const filter = createAudioFilterEffect();
    const peak = createAudioFilterEffect();
    peak.filterType = AudioFilterType.Peak;
    peak.q = 2;
    const delay = createAudioDelayEffect();
    const vendor = { kind: 'acme:chorus' } as AudioEffect;

    expect(webHostAudioMixer.isEffectKindSupported!('acme:chorus')).toBe(false);
    expect(webHostAudioMixer.setBusNodeEffects!(graph, bus, [filter, vendor, peak, delay])).toBe(true);
    const [lowPass, peaking] = audio.biquads;
    expect(lowPass!.type).toBe('lowpass');
    expect(lowPass!.Q.value).toBeCloseTo(-3.0103, 3);
    expect(peaking!.type).toBe('peaking');
    expect(peaking!.Q.value).toBe(2);
    expect(busInput.connect).toHaveBeenLastCalledWith(lowPass);
    expect(lowPass!.connect).toHaveBeenLastCalledWith(peaking);
    // The delay stage: input, then dry, wet and feedback gains around the line, then output into the gain.
    const delayInput = audio.gains[3]!;
    const delayOutput = audio.gains[4]!;
    expect(peaking!.connect).toHaveBeenLastCalledWith(delayInput);
    expect(audio.delays[0]!.delayTime.value).toBe(0.25);
    expect(delayOutput.connect).toHaveBeenLastCalledWith(busGain);

    expect(webHostAudioMixer.setBusNodeEffects!(graph, bus, [])).toBe(true);
    expect(lowPass!.disconnect).toHaveBeenCalled();
    expect(busInput.connect).toHaveBeenLastCalledWith(busGain);
  });

  it('builds separate damped delay taps when the channel times differ', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const bus = webHostAudioMixer.createBusNode(graph, 1, 0);
    const delay = createAudioDelayEffect();
    delay.damping = 0.5;
    delay.rightDelayTime = 0.125;
    expect(webHostAudioMixer.setBusNodeEffects!(graph, bus, [delay])).toBe(true);
    expect(audio.delays.map((line) => line.delayTime.value)).toEqual([0.25, 0.125]);
  });

  it('builds a compressor within the browser bounds and a reverb from a synthesized impulse', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const bus = webHostAudioMixer.createBusNode(graph, 1, 0);
    const compressor = createAudioCompressorEffect();
    compressor.ratio = 50;
    const reverb = createAudioReverbEffect();

    expect(webHostAudioMixer.setBusNodeEffects!(graph, bus, [compressor, reverb])).toBe(true);
    expect(audio.compressors[0]!.ratio!.value).toBe(20);
    expect(audio.compressors[0]!.threshold!.value).toBe(-24);
    const impulse = audio.convolvers[0]!.buffer!;
    // 20 ms of silence, then a 1.5 s tail that falls by 60 dB.
    expect(impulse.length).toBe(960 + 72_000);
    const left = impulse.channels[0]!;
    expect(left.slice(0, 960).every((sample) => sample === 0)).toBe(true);
    const energy = (from: number, to: number): number =>
      left.slice(from, to).reduce((sum, sample) => sum + sample * sample, 0);
    expect(energy(960, 960 + 4800)).toBeGreaterThan(energy(left.length - 4800, left.length) * 1000);

    webHostAudioMixer.setBusNodeEffects!(graph, bus, [reverb]);
    expect(Array.from(audio.convolvers[1]!.buffer!.channels[0]!.slice(960, 970))).toEqual(
      Array.from(left.slice(960, 970)),
    );
  });

  it('feeds a bus into a parent bus, refuses a cycle, and frees its children to the master', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const group = webHostAudioMixer.createBusNode(graph, 1, 0);
    const music = webHostAudioMixer.createBusNode(graph, 1, 0);
    const master = audio.gains[0]!;
    const groupInput = audio.gains[2]!;
    const musicPanner = audio.panners[1]!;

    expect(webHostAudioMixer.setBusNodeParent!(graph, music, group)).toBe(true);
    expect(musicPanner.disconnect).toHaveBeenCalledExactlyOnceWith(master);
    expect(musicPanner.connect).toHaveBeenLastCalledWith(groupInput);
    expect(webHostAudioMixer.setBusNodeParent!(graph, group, music)).toBe(false);
    expect(webHostAudioMixer.setBusNodeParent!(graph, group, group)).toBe(false);

    webHostAudioMixer.destroyBusNode(graph, group);
    expect(musicPanner.disconnect).toHaveBeenLastCalledWith(groupInput);
    expect(musicPanner.connect).toHaveBeenLastCalledWith(master);
    expect(webHostAudioMixer.setBusNodeParent!(graph, music, null)).toBe(true);
    expect(musicPanner.connect).toHaveBeenLastCalledWith(master);
  });

  it('taps a bus after its pan into another bus, refuses a cycle, and drops the tap with either bus', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const dry = webHostAudioMixer.createBusNode(graph, 1, 0);
    const aux = webHostAudioMixer.createBusNode(graph, 1, 0);
    const group = webHostAudioMixer.createBusNode(graph, 1, 0);
    const master = audio.gains[0]!;
    const auxInput = audio.gains[4]!;
    const dryPanner = audio.panners[0]!;

    expect(webHostAudioMixer.setBusNodeSend!(graph, dry, aux, 0.5)).toBe(true);
    const tap = audio.gains[7]!;
    expect(tap.gain.value).toBe(0.5);
    expect(dryPanner.connect).toHaveBeenLastCalledWith(tap);
    expect(tap.connect).toHaveBeenCalledExactlyOnceWith(auxInput);
    expect(webHostAudioMixer.setBusNodeSend!(graph, dry, aux, 0.25)).toBe(true);
    expect(audio.gains).toHaveLength(8);
    expect(tap.gain.value).toBe(0.25);

    expect(webHostAudioMixer.setBusNodeSend!(graph, aux, dry, 1)).toBe(false);
    expect(webHostAudioMixer.setBusNodeSend!(graph, dry, dry, 1)).toBe(false);
    expect(webHostAudioMixer.setBusNodeParent!(graph, aux, dry)).toBe(false);

    // Moving the bus to a parent cuts only the master link, keeping the tap.
    expect(webHostAudioMixer.setBusNodeParent!(graph, dry, group)).toBe(true);
    expect(dryPanner.disconnect).toHaveBeenCalledExactlyOnceWith(master);

    expect(webHostAudioMixer.setBusNodeSend!(graph, dry, aux, 0)).toBe(true);
    expect(dryPanner.disconnect).toHaveBeenLastCalledWith(tap);
    expect(tap.disconnect).toHaveBeenCalledOnce();

    expect(webHostAudioMixer.setBusNodeSend!(graph, dry, aux, 1)).toBe(true);
    const nextTap = audio.gains[8]!;
    webHostAudioMixer.destroyBusNode(graph, aux);
    expect(dryPanner.disconnect).toHaveBeenLastCalledWith(nextTap);
    expect(nextTap.disconnect).toHaveBeenCalledOnce();
    expect(webHostAudioMixer.setBusNodeSend!(graph, dry, aux, 1)).toBe(false);
  });

  it('moves a source output between the default destination and a mixer bus', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const bus = webHostAudioMixer.createBusNode(graph, 1, 0);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 48_000, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    const busInput = audio.gains[2]!;
    const sourceGain = audio.gains[3]!;

    expect(sourceGain.connect).toHaveBeenCalledWith(audio.destination);
    webHostAudioMixer.routeSourceToBus(graph, source, bus);
    expect(sourceGain.disconnect).toHaveBeenCalledOnce();
    expect(sourceGain.connect).toHaveBeenLastCalledWith(busInput);

    webHostAudioMixer.unrouteSource(graph, source);
    expect(sourceGain.disconnect).toHaveBeenCalledTimes(2);
    webHostAudioMixer.routeSourceToDefault(graph, source);
    expect(sourceGain.connect).toHaveBeenLastCalledWith(audio.destination);
  });

  it('keeps source taps through rerouting and drops them on source destruction', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const bus = webHostAudioMixer.createBusNode(graph, 1, 0);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 48_000, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    const send = webHostAudioMixer.setSourceSend!;
    expect(send(graph, source, bus, 0.5)).toBe(true);
    const tap = audio.gains[4]!;
    expect(tap.gain.value).toBe(0.5);
    expect(send(graph, source, bus, 0.25)).toBe(true);
    expect(tap.gain.value).toBe(0.25);
    webHostAudioMixer.routeSourceToBus(graph, source, bus);
    expect(audio.gains[3]!.connect).toHaveBeenCalledWith(tap);
    expect(webHostAudioMixer.setSourceEmitter!(graph, source, createAudioEmitter())).toBe(true);
    expect(audio.spatialPanners[0]!.connect).toHaveBeenCalledWith(tap);
    webHostAudioDevice.destroySource(source);
    expect(tap.disconnect).toHaveBeenCalled();
    expect(send(graph, source, bus, 1)).toBe(false);
  });

  it('places the context listener and positions a source through an equal-power panner after its gain', () => {
    const audio = installFakeAudioContext();
    device = webHostAudioDevice.createDevice(48_000);
    const graph = webHostAudioMixer.createMixerGraph(device, 1);
    const bus = webHostAudioMixer.createBusNode(graph, 1, 0);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 48_000, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    const busInput = audio.gains[2]!;
    const sourceGain = audio.gains[3]!;
    const context = sourceGain.context as unknown as { listener: Record<string, { value: number }> };

    const listener = createAudioListener();
    listener.x = 4;
    listener.forwardX = 1;
    listener.forwardZ = 0;
    expect(webHostAudioMixer.setGraphListener!(graph, listener)).toBe(true);
    expect(context.listener.positionX!.value).toBe(4);
    expect(context.listener.forwardX!.value).toBe(1);
    expect(context.listener.forwardZ!.value).toBe(0);
    expect(context.listener.upY!.value).toBe(1);

    webHostAudioMixer.routeSourceToBus(graph, source, bus);
    const emitter = createAudioEmitter();
    emitter.x = 2;
    emitter.distanceModel = AudioDistanceModel.Linear;
    emitter.maxDistance = -5;
    emitter.coneOuterGain = 3;
    expect(webHostAudioMixer.setSourceEmitter!(graph, source, emitter)).toBe(true);
    const spatial = audio.spatialPanners[0]!;
    expect(spatial.panningModel).toBe('equalpower');
    expect(sourceGain.connect).toHaveBeenLastCalledWith(spatial);
    expect(spatial.connect).toHaveBeenCalledExactlyOnceWith(busInput);
    expect(spatial.positionX.value).toBe(2);
    expect(spatial.distanceModel).toBe('linear');
    // Values the browser would throw on are held to what it accepts, and with no axis it is omnidirectional.
    expect(spatial.maxDistance).toBeGreaterThan(0);
    expect(spatial.coneOuterGain).toBe(1);
    expect([spatial.coneInnerAngle, spatial.coneOuterAngle]).toEqual([360, 360]);

    // A second push updates the same panner, and routing now moves the panner instead of the gain.
    emitter.directionZ = -1;
    emitter.coneInnerAngle = 90;
    emitter.coneOuterAngle = 180;
    expect(webHostAudioMixer.setSourceEmitter!(graph, source, emitter)).toBe(true);
    expect(audio.spatialPanners).toHaveLength(1);
    expect([spatial.coneInnerAngle, spatial.coneOuterAngle, spatial.orientationZ.value]).toEqual([90, 180, -1]);
    webHostAudioMixer.routeSourceToDefault(graph, source);
    expect(spatial.connect).toHaveBeenLastCalledWith(audio.destination);

    // Unpositioned, the gain goes back to where the panner was sending it.
    webHostAudioMixer.unrouteSource(graph, source);
    webHostAudioMixer.routeSourceToBus(graph, source, bus);
    expect(webHostAudioMixer.setSourceEmitter!(graph, source, null)).toBe(true);
    expect(sourceGain.disconnect).toHaveBeenLastCalledWith(spatial);
    expect(sourceGain.connect).toHaveBeenLastCalledWith(busInput);

    expect(webHostAudioMixer.setSourceEmitter!(graph, 999 as AudioSourceHandle, emitter)).toBe(false);
    expect(webHostAudioMixer.setGraphListener!(999 as AudioMixerGraphHandle, listener)).toBe(false);
  });

  it('returns zero handles and ignores operations for foreign handles', () => {
    installFakeAudioContext();
    const graph = webHostAudioMixer.createMixerGraph(99 as AudioDeviceHandle, 1);

    expect(graph).toBe(0);
    expect(webHostAudioMixer.createBusNode(graph, 1, 0)).toBe(0);
    expect(() => webHostAudioMixer.destroyMixerGraph(graph)).not.toThrow();
  });
});

interface FakeAudioGraph {
  biquads: FakeBiquadNode[];
  compressors: Record<string, { value: number }>[];
  convolvers: { buffer: { channels: Float32Array[]; length: number } | null }[];
  delays: FakeDelayNode[];
  destination: object;
  gains: FakeGainNode[];
  panners: FakePannerNode[];
  spatialPanners: FakeSpatialPannerNode[];
}

interface FakeBiquadNode {
  connect: ReturnType<typeof vi.fn>;
  disconnect: ReturnType<typeof vi.fn>;
  frequency: { value: number };
  gain: { value: number };
  Q: { value: number };
  type: string;
}
interface FakeDelayNode {
  connect: ReturnType<typeof vi.fn>;
  delayTime: { value: number };
  disconnect: ReturnType<typeof vi.fn>;
}
interface FakeGainNode {
  connect: ReturnType<typeof vi.fn>;
  context: AudioContext;
  disconnect: ReturnType<typeof vi.fn>;
  gain: {
    cancelScheduledValues: ReturnType<typeof vi.fn>;
    linearRampToValueAtTime: ReturnType<typeof vi.fn>;
    setValueAtTime: ReturnType<typeof vi.fn>;
    value: number;
  };
}

interface FakeSpatialPannerNode {
  coneInnerAngle: number;
  coneOuterAngle: number;
  coneOuterGain: number;
  connect: ReturnType<typeof vi.fn>;
  context: AudioContext;
  disconnect: ReturnType<typeof vi.fn>;
  distanceModel: string;
  maxDistance: number;
  orientationX: { value: number };
  orientationY: { value: number };
  orientationZ: { value: number };
  panningModel: string;
  positionX: { value: number };
  positionY: { value: number };
  positionZ: { value: number };
  refDistance: number;
  rolloffFactor: number;
}

interface FakePannerNode {
  connect: ReturnType<typeof vi.fn>;
  context: AudioContext;
  disconnect: ReturnType<typeof vi.fn>;
  pan: { value: number };
}

function installFakeAudioContext(): FakeAudioGraph {
  const destination = {};
  const biquads: FakeBiquadNode[] = [];
  const compressors: Record<string, { value: number }>[] = [];
  const convolvers: { buffer: { channels: Float32Array[]; length: number } | null }[] = [];
  const delays: FakeDelayNode[] = [];
  const gains: FakeGainNode[] = [];
  const panners: FakePannerNode[] = [];
  const spatialPanners: FakeSpatialPannerNode[] = [];

  class FakeAudioContext {
    currentTime = 2;
    destination = destination;
    close = vi.fn(async (): Promise<void> => {});
    resume = vi.fn(async (): Promise<void> => {});

    createBiquadFilter(): BiquadFilterNode {
      const node: FakeBiquadNode = {
        connect: vi.fn(),
        disconnect: vi.fn(),
        frequency: { value: 350 },
        gain: { value: 0 },
        Q: { value: 1 },
        type: 'lowpass',
      };
      biquads.push(node);
      return node as unknown as BiquadFilterNode;
    }

    sampleRate = 48_000;

    createBuffer(channels: number, length: number): AudioBuffer {
      const data = Array.from({ length: channels }, () => new Float32Array(length));
      return { channels: data, getChannelData: (channel: number) => data[channel], length } as unknown as AudioBuffer;
    }

    createConvolver(): ConvolverNode {
      const node = { buffer: null, connect: vi.fn(), disconnect: vi.fn() };
      convolvers.push(node);
      return node as unknown as ConvolverNode;
    }

    createDynamicsCompressor(): DynamicsCompressorNode {
      const params = {
        attack: { value: 0 },
        knee: { value: 0 },
        ratio: { value: 0 },
        release: { value: 0 },
        threshold: { value: 0 },
      };
      compressors.push(params);
      return { ...params, connect: vi.fn(), disconnect: vi.fn() } as unknown as DynamicsCompressorNode;
    }

    createBufferSource(): AudioBufferSourceNode {
      return {
        connect: vi.fn(),
        disconnect: vi.fn(),
        playbackRate: { value: 1 },
        start: vi.fn(),
        stop: vi.fn(),
      } as unknown as AudioBufferSourceNode;
    }

    createChannelSplitter(): ChannelSplitterNode {
      return { connect: vi.fn(), disconnect: vi.fn() } as unknown as ChannelSplitterNode;
    }

    createChannelMerger(): ChannelMergerNode {
      return { connect: vi.fn(), disconnect: vi.fn() } as unknown as ChannelMergerNode;
    }

    createIIRFilter(feedforward: number[], feedback: number[]): IIRFilterNode {
      expect(feedforward).toEqual([0.5]);
      expect(feedback).toEqual([1, -0.5]);
      return { connect: vi.fn(), disconnect: vi.fn() } as unknown as IIRFilterNode;
    }

    createDelay(): DelayNode {
      const node: FakeDelayNode = { connect: vi.fn(), delayTime: { value: 0 }, disconnect: vi.fn() };
      delays.push(node);
      return node as unknown as DelayNode;
    }

    createGain(): GainNode {
      const node: FakeGainNode = {
        connect: vi.fn(),
        context: this as unknown as AudioContext,
        disconnect: vi.fn(),
        gain: {
          cancelScheduledValues: vi.fn(),
          linearRampToValueAtTime: vi.fn(),
          setValueAtTime: vi.fn(),
          value: 1,
        },
      };
      gains.push(node);
      return node as unknown as GainNode;
    }

    listener = Object.fromEntries(
      ['positionX', 'positionY', 'positionZ', 'forwardX', 'forwardY', 'forwardZ', 'upX', 'upY', 'upZ'].map((name) => [
        name,
        { value: 0 },
      ]),
    );

    createPanner(): PannerNode {
      const node: FakeSpatialPannerNode = {
        coneInnerAngle: 360,
        coneOuterAngle: 360,
        coneOuterGain: 0,
        connect: vi.fn(),
        context: this as unknown as AudioContext,
        disconnect: vi.fn(),
        distanceModel: 'inverse',
        maxDistance: 10_000,
        orientationX: { value: 1 },
        orientationY: { value: 0 },
        orientationZ: { value: 0 },
        panningModel: 'HRTF',
        positionX: { value: 0 },
        positionY: { value: 0 },
        positionZ: { value: 0 },
        refDistance: 1,
        rolloffFactor: 1,
      };
      spatialPanners.push(node);
      return node as unknown as PannerNode;
    }

    createStereoPanner(): StereoPannerNode {
      const node: FakePannerNode = {
        connect: vi.fn(),
        context: this as unknown as AudioContext,
        disconnect: vi.fn(),
        pan: { value: 0 },
      };
      panners.push(node);
      return node as unknown as StereoPannerNode;
    }
  }

  class FakeAudioBuffer {
    copyToChannel = vi.fn();
  }

  vi.stubGlobal('AudioContext', FakeAudioContext);
  vi.stubGlobal('AudioBuffer', FakeAudioBuffer);
  return { biquads, compressors, convolvers, delays, destination, gains, panners, spatialPanners };
}
