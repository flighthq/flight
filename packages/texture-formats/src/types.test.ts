import { describe, expect, it } from 'vitest';

import {
  getTextureContainerDepth,
  getTextureContainerFaces,
  getTextureContainerHeight,
  getTextureContainerKindFromParseExplanation,
  getTextureContainerLayers,
  getTextureContainerLevelCount,
  getTextureContainerMipLevels,
  getTextureContainerSupercompression,
  getTextureContainerWidth,
} from './types.ts';
import type { TextureContainer } from './types.ts';

describe('getTextureContainerDepth', () => {
  it('returns the base level depth', () => {
    expect(getTextureContainerDepth(container)).toBe(3);
  });
});

describe('getTextureContainerFaces', () => {
  it('returns the face count', () => {
    expect(getTextureContainerFaces(container)).toBe(6);
  });
});

describe('getTextureContainerHeight', () => {
  it('returns the base level height', () => {
    expect(getTextureContainerHeight(container)).toBe(32);
  });
});

describe('getTextureContainerKindFromParseExplanation', () => {
  it('returns the recognized container kind, or null when none was recognized', () => {
    expect(getTextureContainerKindFromParseExplanation({ container: 'ktx2', reason: 'header-truncated' })).toBe('ktx2');
    expect(
      getTextureContainerKindFromParseExplanation({ container: null, reason: 'container-unrecognized' }),
    ).toBeNull();
  });
});

describe('getTextureContainerLayers', () => {
  it('returns the array layer count', () => {
    expect(getTextureContainerLayers(container)).toBe(4);
  });
});

describe('getTextureContainerLevelCount', () => {
  it('returns the number of stored levels', () => {
    expect(getTextureContainerLevelCount(container)).toBe(2);
  });
});

describe('getTextureContainerMipLevels', () => {
  it('returns the recorded mip level count', () => {
    expect(getTextureContainerMipLevels(container)).toBe(5);
  });
});

describe('getTextureContainerSupercompression', () => {
  it('returns the supercompression scheme', () => {
    expect(getTextureContainerSupercompression(container)).toBe('Zstd');
  });
});

describe('getTextureContainerWidth', () => {
  it('returns the base level width', () => {
    expect(getTextureContainerWidth(container)).toBe(64);
  });
});

// Every field holds a distinct value, so each getter is shown to read its own field.
const container: TextureContainer = {
  depth: 3,
  faces: 6,
  format: 'bc7',
  height: 32,
  layers: 4,
  levels: [
    { byteLength: 4096, byteOffset: 0, height: 32, width: 64 },
    { byteLength: 1024, byteOffset: 4096, height: 16, width: 32 },
  ],
  mipLevels: 5,
  supercompression: 'Zstd',
  width: 64,
};
