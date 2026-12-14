import { AudioFilterType, createAudioDelayEffect, createAudioFilterEffect } from '@flighthq/audio-effects/contract';
import type { AudioEffect } from '@flighthq/audio-effects/contract';

import {
  buildWebAudioEffectStage,
  clampWebAudioValue,
  connectWebAudioEffectChain,
  isWebAudioEffectKindSupported,
} from './webAudioEffect.ts';

interface FakeNode {
  connect: ReturnType<typeof vi.fn>;
  disconnect: ReturnType<typeof vi.fn>;
}

// A context that builds only biquad filters, enough to wire a filter chain.
function createFakeContext(): { biquads: (FakeNode & { type: string })[]; context: AudioContext } {
  const biquads: (FakeNode & { type: string })[] = [];
  const context = {
    createBiquadFilter: () => {
      const node = {
        connect: vi.fn(),
        disconnect: vi.fn(),
        frequency: { value: 0 },
        gain: { value: 0 },
        Q: { value: 0 },
        type: 'lowpass',
      };
      biquads.push(node);
      return node;
    },
  } as unknown as AudioContext;
  return { biquads, context };
}

function createFakeNode(): FakeNode {
  return { connect: vi.fn(), disconnect: vi.fn() };
}

describe('buildWebAudioEffectStage', () => {
  it('builds a filter as one biquad that is both the input and the output', () => {
    const { biquads, context } = createFakeContext();
    const filter = createAudioFilterEffect();
    filter.filterType = AudioFilterType.Notch;
    const stage = buildWebAudioEffectStage(context, filter);
    expect(stage).not.toBeNull();
    expect(biquads[0]!.type).toBe('notch');
    expect(stage!.input).toBe(biquads[0]);
    expect(stage!.output).toBe(biquads[0]);
  });
  it('returns null for a kind the browser engine has no handler for', () => {
    const { context } = createFakeContext();
    expect(buildWebAudioEffectStage(context, { kind: 'VendorEffect' } as AudioEffect)).toBeNull();
  });
});

describe('clampWebAudioValue', () => {
  it('holds a value to its range and replaces a value that is not finite', () => {
    expect(clampWebAudioValue(5, 0, 1, 0.5)).toBe(1);
    expect(clampWebAudioValue(-5, 0, 1, 0.5)).toBe(0);
    expect(clampWebAudioValue(0.25, 0, 1, 0.5)).toBe(0.25);
    expect(clampWebAudioValue(Number.NaN, 0, 1, 0.5)).toBe(0.5);
  });
});

describe('connectWebAudioEffectChain', () => {
  it('wires the supported effects in order between the input and the output', () => {
    const { biquads, context } = createFakeContext();
    const input = createFakeNode();
    const output = createFakeNode();
    const stages = connectWebAudioEffectChain(
      context,
      input as unknown as AudioNode,
      [createAudioFilterEffect(), { kind: 'VendorEffect' } as AudioEffect, createAudioFilterEffect()],
      output as unknown as AudioNode,
    );
    expect(stages).toHaveLength(2);
    expect(input.connect).toHaveBeenCalledExactlyOnceWith(biquads[0]);
    expect(biquads[0]!.connect).toHaveBeenCalledExactlyOnceWith(biquads[1]);
    expect(biquads[1]!.connect).toHaveBeenCalledExactlyOnceWith(output);
  });
  it('connects the input straight to the output for an empty chain', () => {
    const { context } = createFakeContext();
    const input = createFakeNode();
    const output = createFakeNode();
    expect(
      connectWebAudioEffectChain(context, input as unknown as AudioNode, [], output as unknown as AudioNode),
    ).toEqual([]);
    expect(input.connect).toHaveBeenCalledExactlyOnceWith(output);
  });
});

describe('isWebAudioEffectKindSupported', () => {
  it('names the four shared effect kinds and no others', () => {
    expect(isWebAudioEffectKindSupported(createAudioFilterEffect().kind)).toBe(true);
    expect(isWebAudioEffectKindSupported(createAudioDelayEffect().kind)).toBe(true);
    expect(isWebAudioEffectKindSupported('AudioReverbEffect')).toBe(true);
    expect(isWebAudioEffectKindSupported('AudioCompressorEffect')).toBe(true);
    expect(isWebAudioEffectKindSupported('VendorEffect')).toBe(false);
  });
});
