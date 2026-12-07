/**
 * The audio-worklet half of the web stream source: queued interleaved PCM rendered to stereo on the
 * audio rendering thread.
 *
 * `renderPcmStreamBlock` is the whole render step, written as a pure function over plain data so it
 * runs under test exactly as it runs in the worklet. The worklet module is built from that function's
 * own source text, which is why it may reference nothing outside its parameters.
 */

/** The queue one stream processor reads. Chunks are interleaved PCM in arrival order. */
export interface PcmStreamQueue {
  channels: number;
  chunks: Float32Array[];
  // Fraction of the current frame already advanced past, in source frames.
  cursor: number;
  // Index of the current frame within chunks[0].
  frame: number;
  playing: boolean;
}

/**
 * The worklet module source registering the `flight-pcm-stream` processor. The processor takes
 * `{ channels, sampleRate }` as processor options and accepts `queue` (with transferred `samples`),
 * `play`, `pause` and `close` messages; it posts `{ type: 'played', frames }` with the frames it has
 * consumed since its last report.
 */
export function createPcmStreamProcessorSource(): string {
  return `const renderPcmStreamBlock = ${renderPcmStreamBlock.toString()};
class FlightPcmStreamProcessor extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const config = options.processorOptions;
    this.queue = { channels: config.channels, chunks: [], cursor: 0, frame: 0, playing: false };
    this.step = config.sampleRate / sampleRate;
    this.closed = false;
    this.unreported = 0;
    this.port.onmessage = (event) => {
      const message = event.data;
      if (message.type === 'queue') this.queue.chunks.push(message.samples);
      else if (message.type === 'play') this.queue.playing = true;
      else if (message.type === 'pause') this.queue.playing = false;
      else if (message.type === 'close') this.closed = true;
    };
  }
  process(inputs, outputs) {
    if (this.closed) return false;
    const output = outputs[0];
    const left = output[0];
    const right = output.length > 1 ? output[1] : new Float32Array(left.length);
    this.unreported += renderPcmStreamBlock(this.queue, left, right, this.step);
    if (this.unreported >= ${PLAYED_REPORT_FRAMES} || (this.unreported > 0 && this.queue.chunks.length === 0)) {
      this.port.postMessage({ type: 'played', frames: this.unreported });
      this.unreported = 0;
    }
    return true;
  }
}
registerProcessor('${PCM_STREAM_PROCESSOR_NAME}', FlightPcmStreamProcessor);
`;
}

/**
 * Renders one block of queued PCM into `left` and `right`, advancing `step` source frames per output
 * frame, and returns the whole source frames consumed. A mono stream feeds both outputs. A paused or
 * dry queue renders silence and consumes nothing; the cursor waits for the next queued frame.
 */
export function renderPcmStreamBlock(
  queue: PcmStreamQueue,
  left: Float32Array,
  right: Float32Array,
  step: number,
): number {
  let played = 0;
  for (let i = 0; i < left.length; i++) {
    const chunk = queue.chunks[0];
    if (!queue.playing || chunk === undefined) {
      left[i] = 0;
      right[i] = 0;
      continue;
    }
    const base = queue.frame * queue.channels;
    left[i] = chunk[base];
    right[i] = queue.channels > 1 ? chunk[base + 1] : chunk[base];
    queue.cursor += step;
    while (queue.cursor >= 1 && queue.chunks.length > 0) {
      queue.cursor -= 1;
      queue.frame += 1;
      played += 1;
      if (queue.frame * queue.channels >= queue.chunks[0].length) {
        queue.chunks.shift();
        queue.frame = 0;
      }
    }
  }
  return played;
}

/** The name the worklet registers its processor under. */
export const PCM_STREAM_PROCESSOR_NAME = 'flight-pcm-stream';

// The worklet reports consumed frames once this many accumulate, or as soon as its queue runs dry, so
// the main thread's position lags rendering by less than this.
const PLAYED_REPORT_FRAMES = 1024;
