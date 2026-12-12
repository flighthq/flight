import { BlendMode } from '@flighthq/materials/contract';
import { withKindMapEntry } from '@flighthq/registry/contract';

import type {
  WgpuBlendComponentRealization,
  WgpuBlendFactor,
  WgpuBlendOperation,
  WgpuBlendRealization,
} from './types/WgpuRenderPipeline.ts';
import type { WgpuRenderState } from './types/WgpuRenderState.ts';
import { getWgpuRenderStateRuntime } from './wgpuRenderState.ts';

export function createWgpuBlendComponentRealization(
  srcFactor: WgpuBlendFactor,
  dstFactor: WgpuBlendFactor,
  operation: WgpuBlendOperation,
): WgpuBlendComponentRealization {
  return { srcFactor, dstFactor, operation };
}

export function createWgpuBlendRealization(
  colorSrcFactor: WgpuBlendFactor,
  colorDstFactor: WgpuBlendFactor,
  colorOperation: WgpuBlendOperation,
  alphaSrcFactor: WgpuBlendFactor,
  alphaDstFactor: WgpuBlendFactor,
  alphaOperation: WgpuBlendOperation,
): WgpuBlendRealization {
  return {
    color: createWgpuBlendComponentRealization(colorSrcFactor, colorDstFactor, colorOperation),
    alpha: createWgpuBlendComponentRealization(alphaSrcFactor, alphaDstFactor, alphaOperation),
  };
}

const normalComponent = { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' } as const;
const normalBlend: WgpuBlendRealization = { color: normalComponent, alpha: normalComponent };

function sharedBlend(
  source: WgpuBlendFactor,
  destination: WgpuBlendFactor,
  operation: WgpuBlendOperation = 'add',
): WgpuBlendRealization {
  return createWgpuBlendRealization(source, destination, operation, source, destination, operation);
}

// Fixed-function defaults. Subtract keeps its existing raw-key behavior; it is not a named BlendMode.
const defaultBlends = /* @__PURE__ */ new Map<BlendMode, WgpuBlendRealization>([
  [BlendMode.Add, /* @__PURE__ */ sharedBlend('one', 'one')],
  [BlendMode.Darken, /* @__PURE__ */ sharedBlend('one', 'one', 'min')],
  [BlendMode.Lighten, /* @__PURE__ */ sharedBlend('one', 'one', 'max')],
  [BlendMode.Multiply, /* @__PURE__ */ sharedBlend('dst', 'one-minus-src-alpha')],
  [BlendMode.Normal, normalBlend],
  [BlendMode.Screen, /* @__PURE__ */ sharedBlend('one', 'one-minus-src')],
  ['Subtract', /* @__PURE__ */ sharedBlend('one', 'one', 'reverse-subtract')],
]);

/** Reports why an unregistered mode draws with normal blending. */
export function explainWgpuBlendMode(state: WgpuRenderState, mode: BlendMode): string | null {
  return isWgpuBlendModeSupported(state, mode)
    ? null
    : `WGPU blend mode "${mode}" is unregistered; using normal blending`;
}

export function getDefaultWgpuBlendRealization(mode: BlendMode | null): WgpuBlendRealization {
  return (mode === null ? null : defaultBlends.get(mode)) ?? normalBlend;
}

export function getWgpuBlendRealizationKey(realization: Readonly<WgpuBlendRealization>): string {
  const { color, alpha } = realization;
  return `${color.srcFactor}:${color.dstFactor}:${color.operation}:${alpha.srcFactor}:${alpha.dstFactor}:${alpha.operation}`;
}

export function isWgpuBlendModeSupported(state: WgpuRenderState, mode: BlendMode): boolean {
  return getWgpuRenderStateRuntime(state).registries.blendRealizations?.has(mode) === true;
}

/** Installs the standard fixed-function blend modes on this render state. */
export function registerDefaultWgpuBlendModes(state: WgpuRenderState): void {
  for (const [mode, realization] of defaultBlends) registerWgpuBlendMode(state, mode, realization);
}

/** Replaces the fixed-function realization for a built-in or vendor mode on this state. */
export function registerWgpuBlendMode(
  state: WgpuRenderState,
  mode: BlendMode,
  realization: Readonly<WgpuBlendRealization>,
): void {
  const registries = getWgpuRenderStateRuntime(state).registries;
  const copy = { color: { ...realization.color }, alpha: { ...realization.alpha } };
  registries.blendRealizations = withKindMapEntry(registries.blendRealizations ?? new Map(), mode, copy);
}

export function resolveWgpuBlendRealization(state: WgpuRenderState, mode: BlendMode | null): WgpuBlendRealization {
  return (
    (mode === null ? null : getWgpuRenderStateRuntime(state).registries.blendRealizations?.get(mode)) ?? normalBlend
  );
}

export function standardWgpuBlendRealizations(): ReadonlyMap<BlendMode, WgpuBlendRealization> {
  return new Map(defaultBlends);
}
