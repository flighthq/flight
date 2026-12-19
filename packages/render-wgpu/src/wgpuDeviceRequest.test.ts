import type { WgpuAdapter } from './contract.render-wgpu-types.ts';
import { getWgpuRequestedFeatures, getWgpuRequestedLimits, WGPU_OPTIONAL_FEATURES } from './wgpuDeviceRequest.ts';

function makeAdapter(features: ReadonlyArray<string>, limits: Record<string, number> = {}): WgpuAdapter {
  return { features: new Set(features), limits } as unknown as WgpuAdapter;
}

describe('getWgpuRequestedFeatures', () => {
  it('requests every offered optional feature and nothing else', () => {
    const adapter = makeAdapter([...WGPU_OPTIONAL_FEATURES, 'timestamp-query']);
    expect(getWgpuRequestedFeatures(adapter)).toEqual([
      'texture-compression-bc',
      'texture-compression-etc2',
      'texture-compression-astc',
      'immediates',
    ]);
  });

  it('requests only what the adapter offers', () => {
    expect(getWgpuRequestedFeatures(makeAdapter(['texture-compression-etc2']))).toEqual(['texture-compression-etc2']);
    expect(getWgpuRequestedFeatures(makeAdapter([]))).toEqual([]);
  });
});

describe('getWgpuRequestedLimits', () => {
  it("raises the immediate size to the adapter's when immediates are offered", () => {
    const adapter = makeAdapter(['immediates'], { maxImmediateSize: 128 });
    const base = { maxBindGroups: 5 };
    expect(getWgpuRequestedLimits(adapter, base)).toEqual({ maxBindGroups: 5, maxImmediateSize: 128 });
    expect(base).toEqual({ maxBindGroups: 5 });
  });

  it('keeps the given limits without immediates', () => {
    const adapter = makeAdapter([], { maxImmediateSize: 128 });
    expect(getWgpuRequestedLimits(adapter, { maxBindGroups: 5 })).toEqual({ maxBindGroups: 5 });
  });
});
