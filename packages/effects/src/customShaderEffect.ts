import { cloneBitmap } from '@flighthq/bitmap/contract';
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
  out.bitmapInputOrientations = options.bitmapInputOrientations;
  out.chainInputs = options.chainInputs;
  out.blendPreset = options.blendPreset;
  out.inputFilters = options.inputFilters;
  out.inputAddressModes = options.inputAddressModes;
  out.stepName = options.stepName;
  out.shaderKey = options.shaderKey;
  out.uniforms = options.uniforms;
}

export function resolveCustomShaderEffectBitmapInput(
  effect: Readonly<CustomShaderEffect>,
  name: string,
  bitmap: Bitmap,
): Bitmap {
  if (effect.bitmapInputOrientations?.[name] !== 'flip-y') return bitmap;
  let flipped = flippedInputs.get(bitmap);
  if (flipped?.version === bitmap.version) return flipped;
  if (!flipped || flipped.gamut !== bitmap.gamut || flipped.data.length !== bitmap.data.length)
    flipped = cloneBitmap(bitmap);
  flipped.width = bitmap.width;
  flipped.height = bitmap.height;
  flipped.alphaType = bitmap.alphaType;
  flipped.format = bitmap.format;
  const stride = bitmap.width * 4;
  for (let y = 0; y < bitmap.height; y++) {
    flipped.data.set(bitmap.data.subarray(y * stride, (y + 1) * stride), (bitmap.height - 1 - y) * stride);
  }
  flipped.version = bitmap.version;
  flippedInputs.set(bitmap, flipped);
  return flipped;
}

export function setCustomShaderEffectBitmapInput(out: CustomShaderEffect, name: string, bitmap: Bitmap): void {
  if (out.chainInputs) {
    const inputs = { ...out.chainInputs };
    delete inputs[name];
    out.chainInputs = inputs;
  }
  out.bitmapInputs = { ...out.bitmapInputs, [name]: bitmap };
}

/** Reverse the rows of one bitmap sampler without changing the original or any chain input. */
export function setCustomShaderEffectBitmapInputFlipY(out: CustomShaderEffect, name: string, flipY: boolean): void {
  const orientations = { ...out.bitmapInputOrientations };
  if (flipY) orientations[name] = 'flip-y';
  else delete orientations[name];
  out.bitmapInputOrientations = orientations;
}

/** Empty restores the backend default. */
export function setCustomShaderEffectBlend(out: CustomShaderEffect, preset: string): boolean {
  if (preset === '') delete out.blendPreset;
  else if (
    preset === 'replace' ||
    preset === 'premul' ||
    preset === 'add' ||
    preset === 'erase' ||
    preset === 'normal' ||
    preset === 'premultiplied-alpha' ||
    preset === 'straight-alpha' ||
    preset === 'multiply' ||
    preset === 'screen' ||
    preset === 'darken' ||
    preset === 'lighten' ||
    preset === 'subtract'
  )
    out.blendPreset = preset;
  else return false;
  return true;
}

const flippedInputs = new WeakMap<Bitmap, Bitmap>();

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
