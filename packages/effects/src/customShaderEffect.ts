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
  out.chainInputs = options.chainInputs;
  out.stepName = options.stepName;
  out.shaderKey = options.shaderKey;
  out.uniforms = options.uniforms;
}

export function setCustomShaderEffectBitmapInput(out: CustomShaderEffect, name: string, bitmap: Bitmap): void {
  if (out.chainInputs) {
    const inputs = { ...out.chainInputs };
    delete inputs[name];
    out.chainInputs = inputs;
  }
  out.bitmapInputs = { ...out.bitmapInputs, [name]: bitmap };
}

/** An empty step selects the original chain source. Otherwise use an earlier step name. */
export function setCustomShaderEffectChainInput(out: CustomShaderEffect, name: string, step: string): void {
  if (out.bitmapInputs) {
    const inputs = { ...out.bitmapInputs };
    delete inputs[name];
    out.bitmapInputs = inputs;
  }
  out.chainInputs = { ...out.chainInputs, [name]: step };
}
