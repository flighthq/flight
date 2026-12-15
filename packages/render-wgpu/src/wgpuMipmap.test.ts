import type {
  WgpuCommandBuffer,
  WgpuCommandEncoder,
  WgpuRenderPassEncoder,
  WgpuRenderState,
  WgpuTexture,
  WgpuTextureDimension,
  WgpuTextureView,
} from './contract.render-wgpu-types.ts';
import { generateWgpuMipmaps, getWgpuMipLevelCount, registerWgpuMipmapGeneration } from './wgpuMipmap.ts';
import { getWgpuRenderStateRuntime } from './wgpuRenderState.ts';
import { createWgpuRenderStateForTest, installWgpuMock } from './wgpuTestHelper.ts';

beforeAll(() => {
  installWgpuMock();
});

function makeTextureSpy(dimension: WgpuTextureDimension = '2d', depthOrArrayLayers = 1): WgpuTexture {
  return {
    createView: vi.fn(() => ({}) as WgpuTextureView),
    depthOrArrayLayers,
    destroy: () => {},
    dimension,
  } as unknown as WgpuTexture;
}

// Replaces the mock device's command encoder with one whose render passes are spies, so a test can
// count how many downsample passes generateWgpuMipmaps opens. Returns the beginRenderPass spy.
function spyEncoderPasses(state: WgpuRenderState): ReturnType<typeof vi.fn> {
  const beginRenderPass = vi.fn(
    () =>
      ({
        setPipeline: vi.fn(),
        setBindGroup: vi.fn(),
        draw: vi.fn(),
        end: vi.fn(),
      }) as unknown as WgpuRenderPassEncoder,
  );
  const encoder = {
    beginRenderPass,
    finish: () => ({}) as WgpuCommandBuffer,
  } as unknown as WgpuCommandEncoder;
  vi.spyOn(state.device, 'createCommandEncoder').mockReturnValue(encoder);
  return beginRenderPass;
}

describe('generateWgpuMipmaps', () => {
  it('renders one downsample pass per generated mip level for a multi-level texture', async () => {
    const state = await createWgpuRenderStateForTest();
    const beginRenderPass = spyEncoderPasses(state);
    const submit = vi.spyOn(state.device.queue, 'submit');
    generateWgpuMipmaps(state, makeTextureSpy(), 4, 4, 'rgba8unorm');
    // 4x4 → 3 levels → 2 downsample passes into levels 1 and 2.
    expect(beginRenderPass).toHaveBeenCalledTimes(2);
    expect(submit).toHaveBeenCalledTimes(1);
  });

  it('renders a chain for every array layer of a cube or array texture through single-layer 2D views', async () => {
    for (const layers of [6, 3]) {
      const state = await createWgpuRenderStateForTest();
      const beginRenderPass = spyEncoderPasses(state);
      const submit = vi.spyOn(state.device.queue, 'submit');
      const texture = makeTextureSpy('2d', layers);
      generateWgpuMipmaps(state, texture, 4, 4, 'rgba8unorm');
      expect(beginRenderPass).toHaveBeenCalledTimes(2 * layers);
      expect(submit).toHaveBeenCalledTimes(1);
      // Each pass reads level-1 and writes level of one layer: (source, destination) per layer, per level.
      const expected = [];
      for (let layer = 0; layer < layers; layer++) {
        for (let level = 1; level < 3; level++) {
          for (const baseMipLevel of [level - 1, level]) {
            expected.push([
              {
                dimension: '2d',
                baseMipLevel,
                mipLevelCount: 1,
                baseArrayLayer: layer,
                arrayLayerCount: 1,
              },
            ]);
          }
        }
      }
      expect(vi.mocked(texture.createView).mock.calls).toEqual(expected);
    }
  });

  it('is a no-op for a 3D texture', async () => {
    const state = await createWgpuRenderStateForTest();
    const beginRenderPass = spyEncoderPasses(state);
    const submit = vi.spyOn(state.device.queue, 'submit');
    const texture = makeTextureSpy('3d', 4);
    generateWgpuMipmaps(state, texture, 4, 4, 'rgba8unorm');
    expect(beginRenderPass).not.toHaveBeenCalled();
    expect(submit).not.toHaveBeenCalled();
    expect(texture.createView).not.toHaveBeenCalled();
    expect(getWgpuRenderStateRuntime(state).context.mipmapPipelineCache.size).toBe(0);
  });

  it('is a no-op for a single-level (1x1) texture', async () => {
    const state = await createWgpuRenderStateForTest();
    const beginRenderPass = spyEncoderPasses(state);
    const submit = vi.spyOn(state.device.queue, 'submit');
    generateWgpuMipmaps(state, makeTextureSpy(), 1, 1, 'rgba8unorm');
    expect(beginRenderPass).not.toHaveBeenCalled();
    expect(submit).not.toHaveBeenCalled();
  });

  it('builds the downsample pipeline once and reuses it across textures', async () => {
    const state = await createWgpuRenderStateForTest();
    spyEncoderPasses(state);
    generateWgpuMipmaps(state, makeTextureSpy(), 4, 4, 'rgba8unorm');
    const pipeline = getWgpuRenderStateRuntime(state).context.mipmapPipelineCache.get('rgba8unorm')?.pipeline;
    expect(pipeline).toBeDefined();
    generateWgpuMipmaps(state, makeTextureSpy(), 8, 8, 'rgba8unorm');
    expect(getWgpuRenderStateRuntime(state).context.mipmapPipelineCache.get('rgba8unorm')?.pipeline).toBe(pipeline);
  });

  it('keeps linear and sRGB downsample pipelines distinct', async () => {
    const state = await createWgpuRenderStateForTest();
    spyEncoderPasses(state);
    generateWgpuMipmaps(state, makeTextureSpy(), 4, 4, 'rgba8unorm');
    generateWgpuMipmaps(state, makeTextureSpy(), 4, 4, 'rgba8unorm-srgb');
    expect(getWgpuRenderStateRuntime(state).context.mipmapPipelineCache.size).toBe(2);
  });
});

describe('getWgpuMipLevelCount', () => {
  it('returns 1 for a 1x1 base', () => {
    expect(getWgpuMipLevelCount(1, 1)).toBe(1);
  });

  it('counts the full chain down to 1x1 using the larger dimension', () => {
    expect(getWgpuMipLevelCount(8, 8)).toBe(4);
    expect(getWgpuMipLevelCount(256, 1)).toBe(9);
    expect(getWgpuMipLevelCount(5, 3)).toBe(3);
  });
});

describe('registerWgpuMipmapGeneration', () => {
  it('installs generateWgpuMipmaps on the runtime slot', async () => {
    const state = await createWgpuRenderStateForTest();
    const runtime = getWgpuRenderStateRuntime(state);
    expect(runtime.mipmapGenerator).toBeNull();
    registerWgpuMipmapGeneration(state);
    expect(runtime.mipmapGenerator).toBe(generateWgpuMipmaps);
  });
});
