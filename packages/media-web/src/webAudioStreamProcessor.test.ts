import { describe, expect, it } from 'vitest';

import {
  createPcmStreamProcessorSource,
  PCM_STREAM_PROCESSOR_NAME,
  renderPcmStreamBlock,
} from './webAudioStreamProcessor.ts';
import type { PcmStreamQueue } from './webAudioStreamProcessor.ts';

function queue(channels: number, ...chunks: number[][]): PcmStreamQueue {
  return { channels, chunks: chunks.map((chunk) => Float32Array.from(chunk)), cursor: 0, frame: 0, playing: true };
}

function render(
  source: PcmStreamQueue,
  frames: number,
  step: number,
): { left: number[]; played: number; right: number[] } {
  const left = new Float32Array(frames).fill(9);
  const right = new Float32Array(frames).fill(9);
  const played = renderPcmStreamBlock(source, left, right, step);
  return { left: Array.from(left), played, right: Array.from(right) };
}

interface FakeProcessor {
  port: { onmessage: ((event: { data: unknown }) => void) | null; posted: unknown[] };
  process(inputs: unknown[], outputs: Float32Array[][]): boolean;
}

// Evaluates the generated module the way a worklet scope would: the processor base class, the
// registration hook and the context's output rate are its only free names.
function loadProcessor(options: { channels: number; sampleRate: number }, outputRate: number): FakeProcessor {
  let registered: (new (options: unknown) => FakeProcessor) | null = null;
  let name = '';
  class AudioWorkletProcessor {
    port = {
      onmessage: null,
      posted: [] as unknown[],
      postMessage(message: unknown): void {
        this.posted.push(message);
      },
    };
  }
  const registerProcessor = (processorName: string, processor: new (options: unknown) => FakeProcessor): void => {
    name = processorName;
    registered = processor;
  };
  new Function('AudioWorkletProcessor', 'registerProcessor', 'sampleRate', createPcmStreamProcessorSource())(
    AudioWorkletProcessor,
    registerProcessor,
    outputRate,
  );
  expect(name).toBe(PCM_STREAM_PROCESSOR_NAME);
  return new registered!({ processorOptions: options });
}

describe('createPcmStreamProcessorSource', () => {
  it('registers a processor that renders queued frames after play and reports them', () => {
    const processor = loadProcessor({ channels: 2, sampleRate: 48000 }, 48000);
    const outputs = [[new Float32Array(4), new Float32Array(4)]];
    processor.port.onmessage!({ data: { type: 'queue', samples: Float32Array.from([0.1, 0.2, 0.3, 0.4]) } });
    expect(processor.process([], outputs)).toBe(true);
    expect(Array.from(outputs[0][0])).toEqual([0, 0, 0, 0]);
    expect(processor.port.posted).toEqual([]);

    processor.port.onmessage!({ data: { type: 'play' } });
    processor.process([], outputs);
    expect(Array.from(outputs[0][0])).toEqual([0.1, 0.3, 0, 0].map(Math.fround));
    expect(Array.from(outputs[0][1])).toEqual([0.2, 0.4, 0, 0].map(Math.fround));
    expect(processor.port.posted).toEqual([{ type: 'played', frames: 2 }]);

    processor.port.onmessage!({ data: { type: 'close' } });
    expect(processor.process([], outputs)).toBe(false);
  });

  it('resamples from the stream rate to the context rate', () => {
    const processor = loadProcessor({ channels: 1, sampleRate: 24000 }, 48000);
    const outputs = [[new Float32Array(4), new Float32Array(4)]];
    processor.port.onmessage!({ data: { type: 'queue', samples: Float32Array.from([0.5, 0.25]) } });
    processor.port.onmessage!({ data: { type: 'play' } });
    processor.process([], outputs);
    expect(Array.from(outputs[0][0])).toEqual([0.5, 0.5, 0.25, 0.25]);
    expect(Array.from(outputs[0][1])).toEqual([0.5, 0.5, 0.25, 0.25]);
  });
});

describe('renderPcmStreamBlock', () => {
  it('renders interleaved stereo frames in order and counts them', () => {
    expect(render(queue(2, [0.1, 0.2, 0.3, 0.4]), 2, 1)).toEqual({
      left: [0.1, 0.3].map(Math.fround),
      played: 2,
      right: [0.2, 0.4].map(Math.fround),
    });
  });

  it('feeds a mono frame to both outputs', () => {
    expect(render(queue(1, [0.5]), 1, 1)).toEqual({ left: [0.5], played: 1, right: [0.5] });
  });

  it('holds each frame for two outputs at half the output rate', () => {
    const source = queue(1, [0.5, 0.25]);
    expect(render(source, 4, 0.5)).toEqual({ left: [0.5, 0.5, 0.25, 0.25], played: 2, right: [0.5, 0.5, 0.25, 0.25] });
    expect(source.chunks).toEqual([]);
  });

  it('continues across queued chunks', () => {
    const source = queue(1, [0.5], [0.25, 0.125]);
    expect(render(source, 3, 1).left).toEqual([0.5, 0.25, 0.125]);
  });

  it('renders silence and consumes nothing while paused or dry, then resumes at the next frame', () => {
    const source = queue(1, [0.5, 0.25]);
    source.playing = false;
    expect(render(source, 2, 1)).toEqual({ left: [0, 0], played: 0, right: [0, 0] });
    source.playing = true;
    expect(render(source, 3, 1)).toEqual({ left: [0.5, 0.25, 0], played: 2, right: [0.5, 0.25, 0] });
    source.chunks.push(Float32Array.from([1]));
    expect(render(source, 1, 1)).toEqual({ left: [1], played: 1, right: [1] });
  });
});
