import type { HostBitmapEncodeCapability, HostBitmapReadbackCapability } from '@flighthq/bitmap/contract';
import type { HostBitmapCapabilities } from '@flighthq/host/contract';

import { webHostBitmapEncode } from './webBitmapEncode.ts';
import { webHostBitmapReadback } from './webBitmapReadback.ts';

export const webHostBitmap: {
  encode: HostBitmapEncodeCapability;
  readback: HostBitmapReadbackCapability;
} = {
  encode: webHostBitmapEncode,
  readback: webHostBitmapReadback,
} satisfies HostBitmapCapabilities;
