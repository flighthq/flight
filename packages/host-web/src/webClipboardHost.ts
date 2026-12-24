import type {
  HostClipboardCapabilities,
  HostClipboardChangeCapability,
  HostClipboardFormatsCapability,
  HostClipboardImageCapability,
  HostClipboardTextCapability,
} from '@flighthq/clipboard/contract';

import {
  webHostClipboardChange,
  webHostClipboardFormats,
  webHostClipboardImage,
  webHostClipboardText,
} from './webClipboard.ts';

export const webHostClipboard: {
  change: HostClipboardChangeCapability & Required<Pick<HostClipboardChangeCapability, 'subscribe'>>;
  formats: HostClipboardFormatsCapability;
  image: HostClipboardImageCapability;
  text: HostClipboardTextCapability;
} = {
  change: webHostClipboardChange,
  formats: webHostClipboardFormats,
  image: webHostClipboardImage,
  text: webHostClipboardText,
} satisfies HostClipboardCapabilities;
