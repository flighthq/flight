import type { PixelFormat } from '@flighthq/texture/contract';

// CPU colors, channels and untagged buffers are RGBA. Only bitmap storage varies.
export const CHANNEL_OFFSETS = {
  bgra8unorm: [2, 1, 0, 3],
  rgba8unorm: [0, 1, 2, 3],
} as const satisfies Record<PixelFormat, readonly number[]>;
