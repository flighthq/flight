import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { CompressedImageResource } from '@flighthq/image/contract';
import type { TextureContainer, TextureContainerFormat } from '@flighthq/texture-formats/contract';
import type { TextureColorSpace } from '@flighthq/texture/contract';

import type {
  WgpuCompressedTextureDecoder,
  WgpuCompressedTextureSupport,
  WgpuDevice,
  WgpuRenderState,
  WgpuTexture,
  WgpuTextureEntry,
  WgpuTextureFormat,
} from './contract.render-wgpu-types.ts';
import { WgpuTextureUsage } from './contract.render-wgpu-types.ts';
import { getWgpuRenderStateDeviceResources, getWgpuRenderStateRuntime } from './wgpuRenderState.ts';

interface WgpuCompressedFormatInfo {
  blockHeight: number;
  blockWidth: number;
  bytesPerBlock: number;
  format: WgpuTextureFormat;
}

export function detectWgpuCompressedTextureSupport(device: WgpuDevice): WgpuCompressedTextureSupport {
  return {
    astc: device.features.has('texture-compression-astc'),
    bc: device.features.has('texture-compression-bc'),
    etc2: device.features.has('texture-compression-etc2'),
  };
}

export function getWgpuCompressedTextureFormat(
  device: WgpuDevice,
  format: TextureContainerFormat,
): WgpuTextureFormat | null {
  const info = getCompressedFormatInfo(format);
  if (info === null) return null;
  const support = detectWgpuCompressedTextureSupport(device);
  if (format.startsWith('bc')) return support.bc ? info.format : null;
  if (format.startsWith('astc')) return support.astc ? info.format : null;
  return support.etc2 ? info.format : null;
}

export function hasWgpuCompressedTextureFormat(
  support: Readonly<WgpuCompressedTextureSupport>,
  format: TextureContainerFormat,
): boolean {
  if (getCompressedFormatInfo(format) === null) return false;
  if (format.startsWith('bc')) return support.bc;
  if (format.startsWith('astc')) return support.astc;
  return support.etc2;
}

function initializeWgpuTextureEntry(
  out: EntityConstruction<WgpuTextureEntry>,
  bindings: WgpuTextureEntry['bindings'],
  mipLevelCount: WgpuTextureEntry['mipLevelCount'],
  sampler: WgpuTextureEntry['sampler'],
  straightAlpha: WgpuTextureEntry['straightAlpha'],
  texture: WgpuTextureEntry['texture'],
  view: WgpuTextureEntry['view'],
): void {
  out.bindings = bindings;
  out.mipLevelCount = mipLevelCount;
  out.sampler = sampler;
  out.straightAlpha = straightAlpha;
  out.texture = texture;
  out.view = view;
}

export function registerWgpuCompressedTextureDecoder(
  state: WgpuRenderState,
  decode: WgpuCompressedTextureDecoder | null,
): void {
  const runtime = getWgpuRenderStateRuntime(state);
  runtime.registries.compressedTextureDecoder = decode;
}

export function registerWgpuCompressedTextureUpload(state: WgpuRenderState, enabled: boolean): void {
  const runtime = getWgpuRenderStateRuntime(state);
  runtime.registries.compressedTextureUpload = enabled ? uploadWgpuCompressedImage : null;
}

// Creates and fills a WebGPU texture from a parsed block-compressed container. Native uploads cover
// 2D, cubemap, and 2D-array shapes; the RGBA fallback intentionally covers plain 2D only, matching GL.
// A still-supercompressed payload, volume, cubemap-array, missing feature without decoder, or malformed
// level list returns null without creating a texture.
export function uploadWgpuCompressedTextureContainer(
  state: WgpuRenderState,
  container: Readonly<TextureContainer>,
  payload: Readonly<Uint8Array>,
  decode?: WgpuCompressedTextureDecoder,
  colorSpace?: TextureColorSpace,
): WgpuTexture | null {
  if (
    container.supercompression !== 'None' ||
    container.depth !== 1 ||
    container.layers < 1 ||
    !Number.isInteger(container.layers) ||
    (container.faces !== 1 && !(container.faces === 6 && container.layers === 1)) ||
    container.levels.length !== container.mipLevels * container.layers * container.faces
  ) {
    return null;
  }

  const native = getWgpuCompressedTextureFormatForColorSpace(state.device, container.format, colorSpace);
  if (native !== null) {
    const info = getCompressedFormatInfo(container.format)!;
    const texture = state.device.createTexture({
      size: [container.width, container.height, container.layers * container.faces],
      format: native,
      mipLevelCount: container.mipLevels,
      usage: WgpuTextureUsage.COPY_DST | WgpuTextureUsage.TEXTURE_BINDING,
    });
    for (let flat = 0; flat < container.levels.length; flat++) {
      const level = container.levels[flat];
      const mipLevel = flat % container.mipLevels;
      const slice = Math.floor(flat / container.mipLevels);
      const bytes = payload.subarray(level.byteOffset, level.byteOffset + level.byteLength);
      // TextureContainer accepts a readonly Uint8Array whose backing store may be shared, while
      // WebGPU writeTexture deliberately accepts ArrayBuffer-backed views only. Copy this upload-sized
      // subresource into an ordinary ArrayBuffer view at the API boundary.
      const uploadBytes = new Uint8Array(bytes);
      // A compressed copy covers whole blocks: a mip smaller than one block (2x2 or 1x1 of a 4x4
      // format) still copies one full block, and WebGPU validates the extent against the mip's
      // block-rounded physical size, so the extent is rounded up like the row layout.
      const blockColumns = Math.ceil(level.width / info.blockWidth);
      const blockRows = Math.ceil(level.height / info.blockHeight);
      state.device.queue.writeTexture(
        { texture, mipLevel, origin: [0, 0, slice] },
        uploadBytes,
        {
          bytesPerRow: blockColumns * info.bytesPerBlock,
          rowsPerImage: blockRows,
        },
        [blockColumns * info.blockWidth, blockRows * info.blockHeight, 1],
      );
    }
    return texture;
  }

  if (decode === undefined || container.faces !== 1 || container.layers !== 1) return null;
  const decoded: Uint8Array<ArrayBuffer>[] = [];
  for (const level of container.levels) {
    const bytes = payload.subarray(level.byteOffset, level.byteOffset + level.byteLength);
    const rgba = decode(container.format, level.width, level.height, bytes);
    if (rgba === null || rgba.byteLength !== level.width * level.height * 4) return null;
    decoded.push(rgba);
  }
  const texture = state.device.createTexture({
    size: [container.width, container.height, 1],
    format: colorSpace === 'srgb' ? 'rgba8unorm-srgb' : 'rgba8unorm',
    mipLevelCount: container.mipLevels,
    usage: WgpuTextureUsage.COPY_DST | WgpuTextureUsage.TEXTURE_BINDING,
  });
  for (let mipLevel = 0; mipLevel < container.levels.length; mipLevel++) {
    const level = container.levels[mipLevel];
    state.device.queue.writeTexture(
      { texture, mipLevel },
      decoded[mipLevel],
      { bytesPerRow: level.width * 4, rowsPerImage: level.height },
      [level.width, level.height, 1],
    );
  }
  return texture;
}

function uploadWgpuCompressedImage(
  state: WgpuRenderState,
  image: Readonly<CompressedImageResource>,
  decode: WgpuCompressedTextureDecoder | null,
  colorSpace: TextureColorSpace = 'linear',
): WgpuTextureEntry | null {
  const compressed = image.compressed;
  const container = compressed.container;
  if (container.depth !== 1 || container.faces !== 1 || container.layers !== 1) return null;
  const native = getWgpuCompressedTextureFormatForColorSpace(state.device, container.format, colorSpace) !== null;
  const fallback =
    decode === null
      ? undefined
      : (format: TextureContainerFormat, width: number, height: number, data: Readonly<Uint8Array>) => {
          const rgba = decode(format, width, height, data);
          return rgba !== null ? premultiplyRgba8(rgba) : null;
        };
  const texture = uploadWgpuCompressedTextureContainer(state, container, compressed.payload, fallback, colorSpace);
  if (texture === null) return null;
  const view = texture.createView();
  const resources = getWgpuRenderStateDeviceResources(state);
  const sampler = state.allowSmoothing ? resources.linearSampler : resources.nearestSampler;
  const out = allocateEntity<WgpuTextureEntry>();
  initializeWgpuTextureEntry(out, new Map(), container.mipLevels, sampler, native, texture, view);
  return out;
}

function premultiplyRgba8(data: Readonly<Uint8Array<ArrayBuffer>>): Uint8Array<ArrayBuffer> {
  const out = new Uint8Array(data.length);
  for (let i = 0; i < data.length; i += 4) {
    const alpha = data[i + 3];
    out[i] = (data[i] * alpha) / 255;
    out[i + 1] = (data[i + 1] * alpha) / 255;
    out[i + 2] = (data[i + 2] * alpha) / 255;
    out[i + 3] = alpha;
  }
  return out;
}

function getCompressedFormatInfo(format: TextureContainerFormat): WgpuCompressedFormatInfo | null {
  const fixed = FIXED_FORMATS[format];
  if (fixed !== undefined) return fixed;
  if (!format.startsWith('astc')) return null;
  const match = /^astc(\d+)x(\d+)$/.exec(format);
  if (match === null) return null;
  return {
    blockWidth: Number(match[1]),
    blockHeight: Number(match[2]),
    bytesPerBlock: 16,
    format: `astc-${match[1]}x${match[2]}-unorm` as WgpuTextureFormat,
  };
}

function getWgpuCompressedTextureFormatForColorSpace(
  device: WgpuDevice,
  format: TextureContainerFormat,
  colorSpace: TextureColorSpace | undefined,
): WgpuTextureFormat | null {
  const resolved = colorSpace === undefined ? format : getTextureContainerFormatForColorSpace(format, colorSpace);
  const native = getWgpuCompressedTextureFormat(device, resolved);
  if (native !== null && colorSpace === 'srgb' && format.startsWith('astc')) {
    return `${native}-srgb` as WgpuTextureFormat;
  }
  return native;
}

function getTextureContainerFormatForColorSpace(
  format: TextureContainerFormat,
  colorSpace: TextureColorSpace,
): TextureContainerFormat {
  const pair = SRGB_FORMAT_PAIRS[format];
  if (pair === undefined) return format;
  return colorSpace === 'srgb' ? pair[1] : pair[0];
}

const fixed = (
  format: WgpuTextureFormat,
  bytesPerBlock: number,
  blockWidth = 4,
  blockHeight = 4,
): WgpuCompressedFormatInfo => ({ blockHeight, blockWidth, bytesPerBlock, format });

const FIXED_FORMATS: Partial<Record<TextureContainerFormat, WgpuCompressedFormatInfo>> = {
  bc1: fixed('bc1-rgba-unorm', 8),
  bc1Srgb: fixed('bc1-rgba-unorm-srgb', 8),
  bc2: fixed('bc2-rgba-unorm', 16),
  bc2Srgb: fixed('bc2-rgba-unorm-srgb', 16),
  bc3: fixed('bc3-rgba-unorm', 16),
  bc3Srgb: fixed('bc3-rgba-unorm-srgb', 16),
  bc4: fixed('bc4-r-unorm', 8),
  bc4Snorm: fixed('bc4-r-snorm', 8),
  bc5: fixed('bc5-rg-unorm', 16),
  bc5Snorm: fixed('bc5-rg-snorm', 16),
  bc6hUfloat: fixed('bc6h-rgb-ufloat', 16),
  bc6hSfloat: fixed('bc6h-rgb-float', 16),
  bc7: fixed('bc7-rgba-unorm', 16),
  bc7Srgb: fixed('bc7-rgba-unorm-srgb', 16),
  etc1: fixed('etc2-rgb8unorm', 8),
  etc2Rgb: fixed('etc2-rgb8unorm', 8),
  etc2RgbSrgb: fixed('etc2-rgb8unorm-srgb', 8),
  etc2Rgba: fixed('etc2-rgba8unorm', 16),
  etc2RgbaSrgb: fixed('etc2-rgba8unorm-srgb', 16),
  etc2RgbA1: fixed('etc2-rgb8a1unorm', 8),
  etc2RgbA1Srgb: fixed('etc2-rgb8a1unorm-srgb', 8),
  eacR11: fixed('eac-r11unorm', 8),
  eacR11Snorm: fixed('eac-r11snorm', 8),
  eacRg11: fixed('eac-rg11unorm', 16),
  eacRg11Snorm: fixed('eac-rg11snorm', 16),
};

const SRGB_FORMAT_PAIRS: Partial<
  Record<TextureContainerFormat, readonly [TextureContainerFormat, TextureContainerFormat]>
> = {
  bc1: ['bc1', 'bc1Srgb'],
  bc1Srgb: ['bc1', 'bc1Srgb'],
  bc2: ['bc2', 'bc2Srgb'],
  bc2Srgb: ['bc2', 'bc2Srgb'],
  bc3: ['bc3', 'bc3Srgb'],
  bc3Srgb: ['bc3', 'bc3Srgb'],
  bc7: ['bc7', 'bc7Srgb'],
  bc7Srgb: ['bc7', 'bc7Srgb'],
  etc1: ['etc1', 'etc2RgbSrgb'],
  etc2Rgb: ['etc2Rgb', 'etc2RgbSrgb'],
  etc2RgbSrgb: ['etc2Rgb', 'etc2RgbSrgb'],
  etc2RgbA1: ['etc2RgbA1', 'etc2RgbA1Srgb'],
  etc2RgbA1Srgb: ['etc2RgbA1', 'etc2RgbA1Srgb'],
  etc2Rgba: ['etc2Rgba', 'etc2RgbaSrgb'],
  etc2RgbaSrgb: ['etc2Rgba', 'etc2RgbaSrgb'],
};
