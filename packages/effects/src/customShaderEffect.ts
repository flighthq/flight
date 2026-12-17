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
  out.blendPreset = options.blendPreset;
  out.inputFilters = options.inputFilters;
  out.inputAddressModes = options.inputAddressModes;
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

/** Empty restores the backend default. */
export function setCustomShaderEffectBlend(out: CustomShaderEffect, preset: string): boolean {
  if (preset === '') delete out.blendPreset;
  else if (preset === 'replace' || preset === 'premul' || preset === 'add' || preset === 'erase')
    out.blendPreset = preset;
  else return false;
  return true;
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

/** Empty name selects the primary input. Empty values remove the corresponding override. */
export function setCustomShaderEffectInputSampling(
  out: CustomShaderEffect,
  name: string,
  filter: string,
  addressMode: string,
): boolean {
  if (filter !== '' && filter !== 'linear' && filter !== 'nearest') return false;
  if (
    addressMode !== '' &&
    addressMode !== 'clamp-to-edge' &&
    addressMode !== 'repeat' &&
    addressMode !== 'mirror-repeat'
  )
    return false;
  const filters = { ...out.inputFilters };
  const modes = { ...out.inputAddressModes };
  if (filter) filters[name] = filter;
  else delete filters[name];
  if (addressMode) modes[name] = addressMode;
  else delete modes[name];
  out.inputFilters = filters;
  out.inputAddressModes = modes;
  return true;
}
