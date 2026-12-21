// Recipe: a generated sound effect.
//
// A sound does not have to come from a file. createAudioResourceFromSamples wraps sample data you
// compute (one Float32Array per channel, values in -1..1) as an AudioResource that plays like any
// loaded one. Here a short tone with a quick fade in and out, so it starts and ends without a click.
//
// Browsers only let a page start audio after a click or tap, so open the audio device inside the first
// pointer handler, not at load time.
//
// In a browser:
//
//   import { webHostAudioDevice } from '@flighthq/sdk';
//
//   const beep = createToneSound(880, 0.12, 44100);
//   let device: AudioDeviceHandle | null = null;
//   onNodePressed(pointer, target, () => {
//     device ??= webHostAudioDevice.createDevice(44100);
//     playAudioResource(webHostAudioDevice, device, beep);
//   });
import type { AudioResource } from '@flighthq/sdk';
import { createAudioResourceFromSamples } from '@flighthq/sdk';

/** Creates a mono sine tone of `frequency` Hz lasting `durationSeconds`, sampled at `sampleRate`. */
export function createToneSound(frequency: number, durationSeconds: number, sampleRate: number): AudioResource {
  const length = Math.max(1, Math.round(durationSeconds * sampleRate));
  const samples = new Float32Array(length);
  const fadeLength = Math.max(1, Math.min(Math.floor(length / 2), Math.round(TONE_FADE_SECONDS * sampleRate)));
  for (let i = 0; i < length; i++) {
    const envelope = Math.min(1, i / fadeLength, (length - 1 - i) / fadeLength);
    samples[i] = TONE_VOLUME * envelope * Math.sin((2 * Math.PI * frequency * i) / sampleRate);
  }
  return createAudioResourceFromSamples([samples], sampleRate);
}

const TONE_FADE_SECONDS = 0.005;
const TONE_VOLUME = 0.4;
