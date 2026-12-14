import { webHostAudioDevice, webHostAudioMixer, webHostAudioStream } from '@flighthq/media-web/contract';
import type { HostAudioCapabilities } from '@flighthq/media/contract';

import { webHostAudio } from './webAudio.ts';

export const webHostAudioGroup = {
  codec: webHostAudio,
  device: webHostAudioDevice,
  mixer: webHostAudioMixer,
  stream: webHostAudioStream,
} satisfies HostAudioCapabilities;
