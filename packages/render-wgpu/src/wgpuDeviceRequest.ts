import type { WgpuAdapter, WgpuFeatureName } from './contract.render-wgpu-types.ts';

// The optional features to request from `adapter`: those of WGPU_OPTIONAL_FEATURES it offers, in list order.
export function getWgpuRequestedFeatures(adapter: Readonly<WgpuAdapter>): WgpuFeatureName[] {
  return WGPU_OPTIONAL_FEATURES.filter((feature) => adapter.features.has(feature));
}

// `limits` raised to what the requested features need from `adapter`: with immediates offered, the adapter's
// whole immediate data size, since the default of 0 leaves the feature unusable.
export function getWgpuRequestedLimits(
  adapter: Readonly<WgpuAdapter>,
  limits: Readonly<Record<string, number>>,
): Record<string, number> {
  const requested = { ...limits };
  const immediateSize = adapter.limits.maxImmediateSize;
  if (adapter.features.has('immediates') && immediateSize !== undefined) requested.maxImmediateSize = immediateSize;
  return requested;
}

// The optional device features Flight's public API gates on, one list every host requests from:
// - BC, ETC2 and ASTC texture compression: createWgpuTexture and explainWgpuTexture for compressed formats, and
//   the compressed texture upload path.
// - Immediates: a custom draw pipeline with immediate data (explainWgpuImmediateData).
export const WGPU_OPTIONAL_FEATURES: readonly WgpuFeatureName[] = [
  'texture-compression-bc',
  'texture-compression-etc2',
  'texture-compression-astc',
  'immediates',
];
