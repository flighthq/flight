// Generated from crates/flight-color/tests/contract_test.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { describe, expect, it } from 'vitest';

import {
  allocateHslColor,
  allocateHsvColor,
  allocateLinearColor,
  clampLinearRgb,
  colorFromKelvin,
  computeRgbHexString,
  computeRgbaCssString,
  getColorAlpha,
  getColorContrastRatio,
  getColorLuminance,
  getColorRgb,
  getRec2020LuminanceWeights,
  getRec709LuminanceWeights,
  hslToRgb,
  hsvToRgb,
  lerpColor,
  lerpLinearColor,
  linearChannelToSrgb,
  linearRgbToOklab,
  oklabToLinearRgb,
  packColor,
  packLinearToColor,
  packOpaqueColor,
  premultiplyColorAlpha,
  rgbToHsl,
  rgbToHsv,
  setColorAlpha,
  srgbChannelToLinear,
  unpackColorRgba,
  unpackColorToLinear,
  unpremultiplyColorAlpha,
} from './contract.ts';

describe('contractReExports', () => {
  // Rust-only: native constructors match the existing owned allocators
  it('exposes all color from kelvin functions', () => {
    const _color = colorFromKelvin(6500);
  });
  it('exposes all hsl functions and types', () => {
    let hsl = allocateHslColor();
    rgbToHsl(hsl, 0xff0000ff);
    let out = new Float32Array(4).fill(0);
    hslToRgb(out, hsl.h, hsl.s, hsl.l);
  });
  it('exposes all hsv functions and types', () => {
    let hsv = allocateHsvColor();
    rgbToHsv(hsv, 0x00ff00ff);
    let out = new Float32Array(4).fill(0);
    hsvToRgb(out, hsv.h, hsv.s, hsv.v);
  });
  it('exposes all lerp functions', () => {
    const _c = lerpColor(0x000000ff, 0xffffffff, 0.5);
    let out = allocateLinearColor();
    const start = allocateLinearColor();
    const end = allocateLinearColor();
    lerpLinearColor(out, start, end, 0.5);
  });
  it('exposes all luminance functions', () => {
    const _lum = getColorLuminance(0xffffffff);
    const _ratio = getColorContrastRatio(0xffffffff, 0x000000ff);
    let w709 = new Float32Array(3).fill(0);
    getRec709LuminanceWeights(w709);
    let w2020 = new Float32Array(3).fill(0);
    getRec2020LuminanceWeights(w2020);
  });
  it('exposes all oklab functions', () => {
    let lab = new Float32Array(3).fill(0);
    linearRgbToOklab(lab, 1, 0, 0);
    let rgb = new Float32Array(3).fill(0);
    oklabToLinearRgb(rgb, lab[0], lab[1], lab[2]);
    const [r, g, b] = [rgb[0], rgb[1], rgb[2]] as const;
    clampLinearRgb(rgb, r, g, b);
  });
  it('exposes all pack functions and types', () => {
    let linear = allocateLinearColor();
    unpackColorToLinear(linear, 0xff8800ff);
    const _packed = packLinearToColor(linear);
    const _packed2 = packColor(1, 0, 0, 1);
    const _opaque = packOpaqueColor(0xff8800);
    const _alpha = getColorAlpha(0xff8800ff);
    const _rgb = getColorRgb(0xff8800ff);
    const _withAlpha = setColorAlpha(0xff8800ff, 0.5);
    const _hex = computeRgbHexString(0xff8800);
    const _css = computeRgbaCssString(0xff8800ff);
    let rgba = new Float32Array(4).fill(0);
    unpackColorRgba(rgba, 0xff8800ff);
  });
  it('exposes all premultiply functions', () => {
    const _pm = premultiplyColorAlpha(0xff880080);
    const _upm = unpremultiplyColorAlpha(0xff880080);
  });
  it('exposes all srgb transfer functions', () => {
    const _s = linearChannelToSrgb(0.5);
    const _l = srgbChannelToLinear(0.5);
  });
});
