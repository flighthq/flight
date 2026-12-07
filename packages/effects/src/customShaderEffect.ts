import type { Bitmap } from '@flighthq/bitmap/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction, EntityWithoutRuntime } from '@flighthq/entity/contract';

import { initializeEffect } from './effect.ts';
import type { CustomShaderEffect } from './types/CustomShaderEffect.ts';

export function createCustomShaderEffect(
  options: Readonly<Omit<EntityWithoutRuntime<CustomShaderEffect>, 'kind'>>,
): CustomShaderEffect {
  const out = allocateEntity<CustomShaderEffect>();
  initializeCustomShaderEffect(out, options);
  return out;
}

export function initializeCustomShaderEffect(
  out: EntityConstruction<CustomShaderEffect>,
  options: Readonly<Omit<EntityWithoutRuntime<CustomShaderEffect>, 'kind'>>,
): void {
  initializeEffect(out, 'CustomShaderEffect');
  out.bitmapInputs = options.bitmapInputs;
  out.shaderKey = options.shaderKey;
  out.uniforms = options.uniforms;
}

export function setCustomShaderEffectBitmapInput(out: CustomShaderEffect, name: string, bitmap: Bitmap): void {
  out.bitmapInputs = { ...out.bitmapInputs, [name]: bitmap };
}
