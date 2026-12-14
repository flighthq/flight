import { createAudioFilterEffect } from '@flighthq/audio-effects/contract';
import type { AudioDeviceHandle } from '@flighthq/host/contract';
import type { AudioSourceHandle } from '@flighthq/host/contract';
import type { HostAudioDeviceCapability } from '@flighthq/media/contract';

import {
  getAudioDeviceContext,
  getAudioSourceBufferSourceNode,
  getAudioSourceGainNode,
  hasAudioDeviceWebNodeAccess,
  webHostAudioDevice,
  webHostAudioStream,
} from './webAudioDevice.ts';

describe('getAudioDeviceContext', () => {
  it('resolves the context behind a device handle for a web-bound caller', () => {
    installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(48000);

    expect(getAudioDeviceContext(webHostAudioDevice, device)).not.toBeNull();
  });

  it('returns null for a handle this backend did not create', () => {
    expect(getAudioDeviceContext(webHostAudioDevice, 999 as unknown as AudioDeviceHandle)).toBeNull();
  });

  it('returns null for a backend with no web extension', () => {
    const plain = {} as HostAudioDeviceCapability;
    plain.createDevice = () => 1 as unknown as AudioDeviceHandle;
    expect(getAudioDeviceContext(plain, 1 as unknown as AudioDeviceHandle)).toBeNull();
  });

  it('returns null for a source-node-only extension instead of throwing', () => {
    const out = {} as HostAudioDeviceCapability & Record<string, unknown>;
    out.getSourceGainNode = (): null => null;
    out.getSourceBufferSourceNode = (): null => null;
    const backend = out;

    expect(() => getAudioDeviceContext(backend, 1 as unknown as AudioDeviceHandle)).not.toThrow();
    expect(getAudioDeviceContext(backend, 1 as unknown as AudioDeviceHandle)).toBeNull();
  });

  it('resolves a context-only extension even though it carries no source-node methods', () => {
    const out = {} as HostAudioDeviceCapability & Record<string, unknown>;
    const context = {} as AudioContext;
    out.getDeviceAudioContext = (): AudioContext => context;
    const backend = out;

    expect(getAudioDeviceContext(backend, 1 as unknown as AudioDeviceHandle)).toBe(context);
    expect(hasAudioDeviceWebNodeAccess(backend)).toBe(false);
  });

  it('returns null when the property exists but is not callable', () => {
    const out = {} as HostAudioDeviceCapability & Record<string, unknown>;
    out.getDeviceAudioContext = 'not a function';
    const backend = out;

    expect(getAudioDeviceContext(backend, 1 as unknown as AudioDeviceHandle)).toBeNull();
  });
});

describe('getAudioSourceBufferSourceNode', () => {
  it('returns null for a plain backend', () => {
    expect(getAudioSourceBufferSourceNode(stubBackend(), 1 as unknown as AudioSourceHandle)).toBeNull();
  });

  it('delegates to the web extension when present', () => {
    const mockNode = {} as AudioBufferSourceNode;
    const backend = {
      ...stubBackend(),
      getSourceBufferSourceNode: () => mockNode,
      getSourceGainNode: () => null,
    };
    expect(getAudioSourceBufferSourceNode(backend, 1 as unknown as AudioSourceHandle)).toBe(mockNode);
  });
});

describe('getAudioSourceGainNode', () => {
  it('returns null for a plain backend', () => {
    expect(getAudioSourceGainNode(stubBackend(), 1 as unknown as AudioSourceHandle)).toBeNull();
  });

  it('delegates to the web extension when present', () => {
    const mockNode = {} as GainNode;
    const backend = {
      ...stubBackend(),
      getSourceBufferSourceNode: () => null,
      getSourceGainNode: () => mockNode,
    };
    expect(getAudioSourceGainNode(backend, 1 as unknown as AudioSourceHandle)).toBe(mockNode);
  });
});

describe('hasAudioDeviceWebNodeAccess', () => {
  it('returns false for a plain backend', () => {
    expect(hasAudioDeviceWebNodeAccess(stubBackend())).toBe(false);
  });

  it('returns true when the backend has web extension methods', () => {
    const backend = {
      ...stubBackend(),
      getSourceBufferSourceNode: () => null,
      getSourceGainNode: () => null,
    };
    expect(hasAudioDeviceWebNodeAccess(backend)).toBe(true);
  });
});

describe('webHostAudioDevice', () => {
  it('is a stable singleton', () => {
    expect(webHostAudioDevice).toBe(webHostAudioDevice);
  });

  it('exposes the expected audio device methods', () => {
    expect(Object.keys(webHostAudioDevice)).toEqual(
      expect.arrayContaining([
        'createBuffer',
        'createDevice',
        'createSource',
        'destroyBuffer',
        'destroyDevice',
        'destroySource',
        'fadeSourceGain',
        'getDeviceAudioContext',
        'getDeviceTime',
        'getSourceBufferSourceNode',
        'getSourceGainNode',
        'isSourceEffectKindSupported',
        'onSourceEnded',
        'resumeDevice',
        'setSourceEffects',
        'setSourceGain',
        'setSourcePan',
        'setSourcePlaybackRate',
        'startSource',
        'stopSource',
        'suspendDevice',
      ]),
    );
  });
});

describe('webHostAudioDevice source effects', () => {
  // A context whose every node is distinct, so the chain's wiring can be read node by node.
  function installChainContext(): {
    biquads: { connect: ReturnType<typeof vi.fn>; disconnect: ReturnType<typeof vi.fn> }[];
    bufferSources: { connect: ReturnType<typeof vi.fn>; disconnect: ReturnType<typeof vi.fn> }[];
    gains: { connect: ReturnType<typeof vi.fn>; disconnect: ReturnType<typeof vi.fn> }[];
    panners: { connect: ReturnType<typeof vi.fn>; disconnect: ReturnType<typeof vi.fn> }[];
  } {
    const nodes = { biquads: [], bufferSources: [], gains: [], panners: [] } as ReturnType<typeof installChainContext>;
    const node = <T extends object>(list: object[], extra: T) => {
      const out = { connect: vi.fn(), disconnect: vi.fn(), ...extra };
      list.push(out);
      return out;
    };
    class FakeAudioContext {
      currentTime = 0;
      destination = {};
      close = async (): Promise<void> => {};
      createBiquadFilter = (): unknown =>
        node(nodes.biquads, { frequency: { value: 0 }, gain: { value: 0 }, Q: { value: 0 }, type: 'lowpass' });
      createBufferSource = (): unknown =>
        node(nodes.bufferSources, {
          buffer: null,
          onended: null,
          playbackRate: { value: 1 },
          start: vi.fn(),
          stop: vi.fn(),
        });
      createGain = (): unknown => node(nodes.gains, { gain: { value: 1 } });
      createStereoPanner = (): unknown => node(nodes.panners, { pan: { value: 0 } });
      resume = async (): Promise<void> => {};
    }
    globalThis.AudioContext = FakeAudioContext as unknown as typeof AudioContext;
    globalThis.AudioBuffer = class {
      copyToChannel = (): void => {};
    } as unknown as typeof AudioBuffer;
    return nodes;
  }

  it('puts the chain between the playing buffer source and its panner, and keeps it for a restart', () => {
    const nodes = installChainContext();
    const device = webHostAudioDevice.createDevice(44100);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 44100, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    webHostAudioDevice.startSource(source, 0, 0);
    const panner = nodes.panners[0]!;
    const playing = nodes.bufferSources[0]!;
    expect(playing.connect).toHaveBeenLastCalledWith(panner);

    expect(webHostAudioDevice.isSourceEffectKindSupported!('AudioFilterEffect')).toBe(true);
    expect(webHostAudioDevice.setSourceEffects!(source, [createAudioFilterEffect()])).toBe(true);
    const input = nodes.gains[1]!;
    const filter = nodes.biquads[0]!;
    expect(playing.disconnect).toHaveBeenCalled();
    expect(playing.connect).toHaveBeenLastCalledWith(input);
    expect(input.connect).toHaveBeenCalledExactlyOnceWith(filter);
    expect(filter.connect).toHaveBeenCalledExactlyOnceWith(panner);

    // A replaced chain disconnects the old stages and wires the new ones from the same input.
    expect(webHostAudioDevice.setSourceEffects!(source, [])).toBe(true);
    expect(filter.disconnect).toHaveBeenCalled();
    expect(input.connect).toHaveBeenLastCalledWith(panner);

    webHostAudioDevice.startSource(source, 0, 0);
    expect(nodes.bufferSources[1]!.connect).toHaveBeenLastCalledWith(input);
    expect(webHostAudioDevice.setSourceEffects!(99 as unknown as AudioSourceHandle, [])).toBe(false);
  });
});

describe('webHostAudioDevice source graph', () => {
  it('routes the buffer source through a panner into the gain, and leaves gain as the output', () => {
    const graph = installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(44100);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 44100, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    webHostAudioDevice.startSource(source, 0, 0);

    expect(graph.panner.connect).toHaveBeenCalledWith(graph.gain);
    expect(graph.bufferSource.connect).toHaveBeenCalledWith(graph.panner);
    expect(graph.bufferSource.connect).not.toHaveBeenCalledWith(graph.gain);
    expect(getAudioSourceGainNode(webHostAudioDevice, source)).toBe(graph.gain as unknown as GainNode);
  });

  it('writes the pan value onto the panner param', () => {
    const graph = installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(44100);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 44100, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);

    webHostAudioDevice.setSourcePan(source, -0.5);
    expect(graph.panner.pan.value).toBe(-0.5);
  });

  it('ignores a pan set against an unknown source handle', () => {
    installFakeAudioContext();
    expect(() => webHostAudioDevice.setSourcePan(99 as unknown as AudioSourceHandle, 1)).not.toThrow();
  });

  it('disconnects the panner when the source is destroyed', () => {
    const graph = installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(44100);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 44100, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    webHostAudioDevice.startSource(source, 0, 0);

    webHostAudioDevice.destroySource(source);
    expect(graph.panner.disconnect).toHaveBeenCalled();
    expect(graph.gain.disconnect).toHaveBeenCalled();
  });
});

describe('webHostAudioDevice source graph', () => {
  it('routes the buffer source through a panner into the gain, and leaves gain as the output', () => {
    const graph = installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(44100);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 44100, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    webHostAudioDevice.startSource(source, 0, 0);

    expect(graph.panner.connect).toHaveBeenCalledWith(graph.gain);
    expect(graph.bufferSource.connect).toHaveBeenCalledWith(graph.panner);
    expect(graph.bufferSource.connect).not.toHaveBeenCalledWith(graph.gain);
    expect(getAudioSourceGainNode(webHostAudioDevice, source)).toBe(graph.gain as unknown as GainNode);
  });

  it('writes the pan value onto the panner param', () => {
    const graph = installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(44100);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 44100, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);

    webHostAudioDevice.setSourcePan(source, -0.5);
    expect(graph.panner.pan.value).toBe(-0.5);
  });

  it('ignores a pan set against an unknown source handle', () => {
    installFakeAudioContext();
    expect(() => webHostAudioDevice.setSourcePan(99 as unknown as AudioSourceHandle, 1)).not.toThrow();
  });

  it('disconnects the panner when the source is destroyed', () => {
    const graph = installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(44100);
    const buffer = webHostAudioDevice.createBuffer(device, 1, 1, 44100, [new Float32Array(1)]);
    const source = webHostAudioDevice.createSource(device, buffer);
    webHostAudioDevice.startSource(source, 0, 0);

    webHostAudioDevice.destroySource(source);
    expect(graph.panner.disconnect).toHaveBeenCalled();
    expect(graph.gain.disconnect).toHaveBeenCalled();
  });
});

describe('webHostAudioDevice suspend', () => {
  it('suspends the device context and ignores an unknown device', () => {
    const graph = installFakeAudioContext();
    const device = webHostAudioDevice.createDevice(44100);
    webHostAudioDevice.suspendDevice!(999 as unknown as AudioDeviceHandle);
    expect(graph.suspended).toHaveLength(0);
    webHostAudioDevice.suspendDevice!(device);
    expect(graph.suspended).toHaveLength(1);
  });
});

function stubBackend(): HostAudioDeviceCapability {
  const out = {} as HostAudioDeviceCapability;
  out.createBuffer = vi.fn().mockReturnValue(1);
  out.createDevice = vi.fn().mockReturnValue(1);
  out.createSource = vi.fn().mockReturnValue(1);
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

describe('webHostAudioStream', () => {
  afterEach(() => vi.unstubAllGlobals());

  it('queues frames before the worklet loads and delivers them, then plays on start', async () => {
    const fake = installFakeWorkletContext();
    const device = webHostAudioDevice.createDevice(48000);
    const source = webHostAudioStream.createStreamSource(device, 2, 24000);
    expect(source).not.toBe(0);
    const samples = new Float32Array([0.1, 0.2, 0.3, 0.4]);
    expect(webHostAudioStream.queueStreamSamples(source, samples)).toBe(true);
    expect(webHostAudioStream.queueStreamSamples(source, [0.5])).toBe(false);
    webHostAudioDevice.startSource(source, 0, 0);
    expect(webHostAudioStream.getStreamPendingLength(source)).toBe(2);
    expect(Array.from(samples)).toEqual([0.1, 0.2, 0.3, 0.4].map(Math.fround));

    await fake.loaded;
    await new Promise((resolve) => setTimeout(resolve, 0));
    const node = fake.nodes[0];
    expect(node.options.processorOptions).toEqual({ channels: 2, sampleRate: 24000 });
    expect(node.connectedTo).toBe(fake.panner);
    expect(node.port.posted.map((message) => (message as { type: string }).type)).toEqual(['queue', 'play']);

    node.port.onmessage!({ data: { type: 'played', frames: 1 } } as MessageEvent);
    expect(webHostAudioStream.getStreamPosition(source)).toBe(1);
    expect(webHostAudioStream.getStreamPendingLength(source)).toBe(1);
    webHostAudioDevice.stopSource(source);
    expect(node.port.posted.at(-1)).toEqual({ type: 'pause' });
    expect(webHostAudioStream.queueStreamSamples(source, [0.6, 0.7])).toBe(true);
    expect(node.port.posted.at(-1)).toMatchObject({ type: 'queue' });
    expect(webHostAudioStream.getStreamPendingLength(source)).toBe(2);
  });

  it('asks for samples once per fall to the low-water length, off the worklet, and re-arms on refill', async () => {
    const fake = installFakeWorkletContext();
    const device = webHostAudioDevice.createDevice(48000);
    const source = webHostAudioStream.createStreamSource(device, 1, 48000);
    let needs = 0;
    webHostAudioStream.onStreamNeedsSamples!(source, 2, () => needs++);
    expect(webHostAudioStream.queueStreamSamples(source, [0.1, 0.1, 0.1, 0.1])).toBe(true);
    webHostAudioDevice.startSource(source, 0, 0);
    await fake.loaded;
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(needs).toBe(0);
    const node = fake.nodes[0];
    node.port.onmessage!({ data: { type: 'played', frames: 1 } } as MessageEvent);
    expect(needs).toBe(0);
    node.port.onmessage!({ data: { type: 'played', frames: 1 } } as MessageEvent);
    expect(needs).toBe(1);
    node.port.onmessage!({ data: { type: 'played', frames: 2 } } as MessageEvent);
    expect(needs).toBe(1);
    expect(webHostAudioStream.queueStreamSamples(source, [0.1, 0.1, 0.1])).toBe(true);
    node.port.onmessage!({ data: { type: 'played', frames: 1 } } as MessageEvent);
    expect(needs).toBe(2);
    webHostAudioStream.onStreamNeedsSamples!(source, 2, null);
    node.port.onmessage!({ data: { type: 'played', frames: 2 } } as MessageEvent);
    expect(needs).toBe(2);
  });

  it('asks a stream that starts dry for samples once it plays', async () => {
    installFakeWorkletContext();
    const device = webHostAudioDevice.createDevice(48000);
    const source = webHostAudioStream.createStreamSource(device, 1, 48000);
    let needs = 0;
    webHostAudioStream.onStreamNeedsSamples!(source, 0, () => needs++);
    await Promise.resolve();
    expect(needs).toBe(0);
    webHostAudioDevice.startSource(source, 0, 0);
    expect(needs).toBe(0);
    await Promise.resolve();
    expect(needs).toBe(1);
  });

  it('shares the source gain and panner with the device operations', async () => {
    const fake = installFakeWorkletContext();
    const device = webHostAudioDevice.createDevice(48000);
    const source = webHostAudioStream.createStreamSource(device, 1, 48000);
    webHostAudioDevice.setSourceGain(source, 0.25);
    webHostAudioDevice.setSourcePan(source, -1);
    expect(fake.gain.gain.value).toBe(0.25);
    expect(fake.panner.pan.value).toBe(-1);
    expect(getAudioSourceGainNode(webHostAudioDevice, source)).toBe(fake.gain);
  });

  it('closes the worklet node on destroy and forgets the stream', async () => {
    const fake = installFakeWorkletContext();
    const device = webHostAudioDevice.createDevice(48000);
    const source = webHostAudioStream.createStreamSource(device, 1, 48000);
    await fake.loaded;
    await new Promise((resolve) => setTimeout(resolve, 0));
    const node = fake.nodes[0];
    webHostAudioDevice.destroySource(source);
    expect(node.port.posted.at(-1)).toEqual({ type: 'close' });
    expect(node.port.closed).toBe(true);
    expect(node.disconnected).toBe(true);
    expect(webHostAudioStream.queueStreamSamples(source, [0.1])).toBe(false);
    expect(webHostAudioStream.getStreamPosition(source)).toBe(0);
  });

  it('refuses a stream source without worklet support or with an empty format', () => {
    installFakeAudioContext();
    const plain = webHostAudioDevice.createDevice(48000);
    expect(webHostAudioStream.createStreamSource(plain, 2, 48000)).toBe(0);
    installFakeWorkletContext();
    const device = webHostAudioDevice.createDevice(48000);
    expect(webHostAudioStream.createStreamSource(device, 0, 48000)).toBe(0);
    expect(webHostAudioStream.createStreamSource(device, 2, 0)).toBe(0);
    expect(webHostAudioStream.createStreamSource(999 as unknown as AudioDeviceHandle, 2, 48000)).toBe(0);
    expect(webHostAudioStream.queueStreamSamples(999 as unknown as AudioSourceHandle, [0.1])).toBe(false);
    expect(webHostAudioStream.getStreamPendingLength(999 as unknown as AudioSourceHandle)).toBe(0);
  });
});

interface FakeWorkletNode {
  connectedTo: unknown;
  disconnected: boolean;
  options: { processorOptions: unknown };
  port: {
    closed: boolean;
    onmessage: ((event: MessageEvent) => void) | null;
    posted: unknown[];
  };
}

function installFakeWorkletContext(): {
  gain: { gain: { value: number } };
  loaded: Promise<void>;
  nodes: FakeWorkletNode[];
  panner: { pan: { value: number } };
} {
  const { gain, panner } = installFakeAudioContext();
  const nodes: FakeWorkletNode[] = [];
  let resolveLoaded!: () => void;
  const loaded = new Promise<void>((resolve) => {
    resolveLoaded = resolve;
  });
  const Base = globalThis.AudioContext as unknown as new () => object;
  class FakeWorkletContext extends Base {
    audioWorklet = {
      addModule: (): Promise<void> => {
        resolveLoaded();
        return loaded;
      },
    };
  }
  globalThis.AudioContext = FakeWorkletContext as unknown as typeof AudioContext;
  vi.stubGlobal(
    'AudioWorkletNode',
    class {
      connectedTo: unknown = null;
      disconnected = false;
      options: { processorOptions: unknown };
      port = {
        closed: false,
        onmessage: null,
        posted: [] as unknown[],
        close(): void {
          this.closed = true;
        },
        postMessage(message: unknown): void {
          this.posted.push(message);
        },
      };
      constructor(_context: unknown, _name: string, options: { processorOptions: unknown }) {
        this.options = options;
        nodes.push(this as unknown as FakeWorkletNode);
      }
      connect(target: unknown): void {
        this.connectedTo = target;
      }
      disconnect(): void {
        this.disconnected = true;
      }
    },
  );
  vi.stubGlobal(
    'URL',
    Object.assign(Object.create(URL), { createObjectURL: () => 'blob:stream', revokeObjectURL: () => {} }),
  );
  return { gain: gain as unknown as { gain: { value: number } }, loaded, nodes, panner };
}

function installFakeAudioContext(): {
  bufferSource: { connect: ReturnType<typeof vi.fn>; disconnect: ReturnType<typeof vi.fn> } & Record<string, unknown>;
  gain: { connect: ReturnType<typeof vi.fn>; disconnect: ReturnType<typeof vi.fn> } & Record<string, unknown>;
  panner: {
    connect: ReturnType<typeof vi.fn>;
    disconnect: ReturnType<typeof vi.fn>;
    pan: { value: number };
  };
  suspended: unknown[];
} {
  const suspended: unknown[] = [];
  const gain = { connect: vi.fn(), disconnect: vi.fn(), gain: { value: 1 } };
  const panner = { connect: vi.fn(), disconnect: vi.fn(), pan: { value: 0 } };
  const bufferSource = {
    buffer: null as unknown,
    connect: vi.fn(),
    disconnect: vi.fn(),
    onended: null as (() => void) | null,
    playbackRate: { value: 1 },
    start: vi.fn(),
    stop: vi.fn(),
  };
  class FakeAudioContext {
    currentTime = 0;
    destination = {};
    close = async (): Promise<void> => {};
    createBufferSource = (): unknown => bufferSource;
    createGain = (): unknown => gain;
    createStereoPanner = (): unknown => panner;
    resume = async (): Promise<void> => {};
    suspend = async (): Promise<void> => {
      suspended.push(this);
    };
  }
  globalThis.AudioContext = FakeAudioContext as unknown as typeof AudioContext;
  globalThis.AudioBuffer = class {
    copyToChannel = (): void => {};
  } as unknown as typeof AudioBuffer;
  return { bufferSource, gain, panner, suspended };
}
