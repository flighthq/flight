import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { createMatrix } from '@flighthq/geometry/contract';
import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import type { HostImageCapability } from '@flighthq/image/contract';
import { createSampler, createTexture } from '@flighthq/texture/contract';

import { registerCanvasBitmapTextureResolver } from './canvasBitmapTextureResolver.ts';
import { createBitmapPattern, createGradientPattern } from './canvasFillPattern.ts';
import { registerCanvasImageTextureResolver } from './canvasImageTextureResolver.ts';
import { createCanvasTextureResolvers } from './canvasTestSupport.ts';

// A test that wraps a host handle supplies the host: the resource measures through the registered
// resolver, and clearing after each test keeps this file from covering for another's missing one.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

function makeContext(): CanvasRenderingContext2D {
  const canvas = document.createElement('canvas');
  canvas.width = 200;
  canvas.height = 200;
  return canvas.getContext('2d') as CanvasRenderingContext2D;
}

function makeTexture(w = 64, h = 64, repeatX = false, repeatY = false, smooth = true) {
  const canvas = document.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  return createTexture({
    sampler: createSampler({
      magFilter: smooth ? 'linear' : 'nearest',
      minFilter: smooth ? 'linear' : 'nearest',
      mipmaps: false,
      wrapU: repeatX ? 'repeat' : 'clamp-to-edge',
      wrapV: repeatY ? 'repeat' : 'clamp-to-edge',
    }),
    dimension: '2d',
    source: createImageResource(canvas),
  });
}

const host: { readonly graphics: { readonly image: HostImageCapability } } = {
  graphics: { image: { [EntityRuntimeKey]: undefined, loadImageFromUrl: vi.fn() } },
} as { readonly graphics: { readonly image: HostImageCapability } };
const resolvers = createCanvasTextureResolvers();
registerCanvasBitmapTextureResolver(host.graphics.image, resolvers);
registerCanvasImageTextureResolver(resolvers);

describe('createBitmapPattern', () => {
  it('returns null when the texture is unbound', () => {
    const context = makeContext();
    expect(createBitmapPattern(context, createTexture(), resolvers)).toBeNull();
  });

  it('returns a CanvasPattern when the texture is drawable', () => {
    const context = makeContext();
    const result = createBitmapPattern(context, makeTexture(), resolvers);
    expect(result).not.toBeNull();
  });

  it('uses repeat when both sampler axes repeat', () => {
    const context = makeContext();
    const spy = vi.spyOn(context, 'createPattern');
    createBitmapPattern(context, makeTexture(64, 64, true, true), resolvers);
    expect(spy).toHaveBeenCalledWith(expect.anything(), 'repeat');
  });

  it('uses no-repeat when both sampler axes clamp', () => {
    const context = makeContext();
    const spy = vi.spyOn(context, 'createPattern');
    createBitmapPattern(context, makeTexture(), resolvers);
    expect(spy).toHaveBeenCalledWith(expect.anything(), 'no-repeat');
  });

  it('sets imageSmoothingEnabled for a linear sampler', () => {
    const context = makeContext();
    context.imageSmoothingEnabled = false;
    createBitmapPattern(context, makeTexture(), resolvers);
    expect(context.imageSmoothingEnabled).toBe(true);
  });

  it('sets imageSmoothingEnabled false for a nearest sampler', () => {
    const context = makeContext();
    context.imageSmoothingEnabled = true;
    createBitmapPattern(context, makeTexture(64, 64, false, false, false), resolvers);
    expect(context.imageSmoothingEnabled).toBe(false);
  });
});

describe('createGradientPattern', () => {
  it('returns a CanvasGradient for linear type', () => {
    const context = makeContext();
    const result = createGradientPattern(
      context,
      resolvers,
      'linear',
      [0xff0000ff, 0x0000ffff],
      [0, 255],
      null,
      'pad',
      'rgb',
      0,
    );
    expect(result).toBeInstanceOf(CanvasGradient);
  });

  it('returns a CanvasGradient for radial type', () => {
    const context = makeContext();
    const spy = vi.spyOn(context, 'createRadialGradient');
    createGradientPattern(context, resolvers, 'radial', [0xff0000ff, 0x0000ffff], [0, 255], null, 'pad', 'rgb', 0);
    expect(spy).toHaveBeenCalledOnce();
  });

  it('places a sheared pad gradient so its bands follow the matrix', () => {
    const context = makeContext();
    const spy = vi.spyOn(context, 'createLinearGradient');
    const scale = 20 / 1638.4;
    // The gradient's y axis leans 45 degrees, so the bands run diagonally and the end point moves
    // onto the normal of that axis.
    const matrix = createMatrix(scale, 0, scale, scale, 10, 10);
    createGradientPattern(context, resolvers, 'linear', [0xff0000ff, 0x0000ffff], [0, 255], matrix, 'pad', 'rgb', 0);
    const [x1, y1, x2, y2] = spy.mock.calls[0];
    expect([x1, y1]).toEqual([0, 10]);
    expect(x2).toBeCloseTo(10, 9);
    expect(y2).toBeCloseTo(0, 9);
  });

  it('calls createLinearGradient for linear type with pad spread', () => {
    const context = makeContext();
    const spy = vi.spyOn(context, 'createLinearGradient');
    createGradientPattern(context, resolvers, 'linear', [0xff0000ff], [128], null, 'pad', 'rgb', 0);
    expect(spy).toHaveBeenCalledOnce();
  });

  it.each([
    ['repeat', 256],
    ['reflect', 512],
  ] as const)('places the rotated %s tile in gradient space', (spread, width) => {
    const context = makeContext();
    const setTransform = vi.fn();
    const pattern = vi.spyOn(context, 'createPattern').mockReturnValue({ setTransform });
    const scale = 20 / 1638.4;
    const matrix = createMatrix(0, scale, -scale, 0, -4, 0);

    createGradientPattern(context, resolvers, 'linear', [0xff0000ff, 0x0000ffff], [0, 255], matrix, spread, 'rgb', 0);

    expect(pattern).toHaveBeenCalledWith(expect.objectContaining({ width, height: 1 }), 'repeat');
    expect(setTransform).toHaveBeenCalledWith({ a: 0, b: 20 / 256, c: -scale, d: 0, e: -4, f: -10 });
  });

  it('uses focal point for radial gradient', () => {
    const context = makeContext();
    const spy = vi.spyOn(context, 'createRadialGradient');
    createGradientPattern(context, resolvers, 'radial', [0xff0000ff], [128], null, 'pad', 'rgb', 0.5);
    const [fx] = spy.mock.calls[0];
    expect(fx).not.toBe(0);
  });
});
