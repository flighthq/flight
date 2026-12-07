import type { HostAudioCapabilities } from '@flighthq/media/contract';

import { webHostAudio } from './webAudio.ts';
import { webHostAudioDevice, webHostAudioStream } from './webAudioDevice.ts';
import { webHostAudioMixer } from './webAudioMixer.ts';

export const webHostAudioGroup = {
  codec: webHostAudio,
  device: webHostAudioDevice,
  mixer: webHostAudioMixer,
  stream: webHostAudioStream,
} satisfies HostAudioCapabilities;
