import type { HostAudioCodecCapability } from '@flighthq/audio/contract';
import { webHostAudioDevice, webHostAudioMixer, webHostAudioStream } from '@flighthq/media-web/contract';
import type {
  HostAudioCapabilities,
  HostAudioDeviceCapability,
  HostAudioMixerCapability,
  HostAudioStreamCapability,
} from '@flighthq/media/contract';

import { webHostAudio } from './webAudio.ts';

export const webHostAudioGroup: {
  codec: HostAudioCodecCapability;
  device: HostAudioDeviceCapability;
  mixer: HostAudioMixerCapability;
  stream: HostAudioStreamCapability;
} = {
  codec: webHostAudio,
  device: webHostAudioDevice,
  mixer: webHostAudioMixer,
  stream: webHostAudioStream,
} satisfies HostAudioCapabilities;
