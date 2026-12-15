// The open audio effect family (crates/flight-audio-effects): the shared base every kind extends and
// the built-in descriptors an engine applies in order on a bus or voice.

import type { EntityRaw, EntityRuntime } from '@flighthq/entity/contract';
import type { EntityRuntimeKey } from '@flighthq/entity/contract';

/**
 * The open audio-effect family: plain descriptors an engine applies in order on a bus or voice. An engine
 * with no handler for a kind leaves it out and says so through `explainAudioMixerEffect` or
 * `explainAudioDeviceEffect`.
 */
export interface AudioEffect extends EntityRaw {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  kind: string;
}

/** A dynamic range compressor: above `threshold` dB, the level rises only 1 dB for every `ratio` dB. */
export interface AudioCompressorEffect extends AudioEffect {
  /** Seconds to reach the reduction once the level crosses the threshold. */
  attack: number;
  /** The width in dB of the soft region around the threshold; 0 is a hard knee. */
  knee: number;
  /** Input dB per output dB above the threshold; 1 is no compression. */
  ratio: number;
  /** Seconds to release the reduction once the level falls back under the threshold. */
  release: number;
  /** The level in dB, relative to full scale, where compression starts. */
  threshold: number;
}

/** A repeating echo: the input mixed with itself `delayTime` seconds later, each repeat scaled by `feedback`. */
export interface AudioDelayEffect extends AudioEffect {
  /** Feedback low-pass smoothing, from 0 (clear) to 1 (dark). */
  damping: number;
  /** Seconds between the input and its first repeat. */
  delayTime: number;
  /** How much of each repeat feeds the next, from 0 (one repeat) toward 1 (endless). */
  feedback: number;
  /** Left tap in seconds. Zero uses delayTime. */
  leftDelayTime: number;
  /** The share of the output that is repeats, from 0 (dry) to 1 (only repeats). */
  mix: number;
  /** Right tap in seconds. Zero uses delayTime. */
  rightDelayTime: number;
}

/** A second-order filter of `filterType` at `frequency` Hz. */
export interface AudioFilterEffect extends AudioEffect {
  filterType: AudioFilterType;
  /** The cutoff, centre or corner frequency in Hz. */
  frequency: number;
  /** Boost or cut in dB for the shelves and peak; the other types ignore it. */
  gain: number;
  /**
   * The linear quality factor of the pass, peak and notch types; 0.7071 is the flattest pass band. The
   * shelves use a slope of 1 and ignore it.
   */
  q: number;
}

/**
 * The diffuse tail of a room: the input followed, after `preDelay` seconds, by reflections that die away
 * over `decayTime` seconds.
 */
export interface AudioReverbEffect extends AudioEffect {
  /** How much faster the high frequencies die than the low, from 0 (evenly) to 1 (dark). */
  damping: number;
  /** Seconds for the tail to fall by 60 dB. */
  decayTime: number;
  /** The share of the output that is tail, from 0 (dry) to 1 (only tail). */
  mix: number;
  /** Seconds between the input and the start of the tail. */
  preDelay: number;
}

export const AudioFilterType = {
  BandPass: 'bandPass',
  HighPass: 'highPass',
  HighShelf: 'highShelf',
  LowPass: 'lowPass',
  LowShelf: 'lowShelf',
  Notch: 'notch',
  Peak: 'peak',
} as const;

export type AudioFilterType = (typeof AudioFilterType)[keyof typeof AudioFilterType];
