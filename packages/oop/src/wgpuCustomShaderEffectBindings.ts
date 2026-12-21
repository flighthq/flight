import type { WgpuCustomShaderEffectBindings as WgpuCustomShaderEffectBindingsRaw } from '@flighthq/effects-wgpu/contract';
import {
  createWgpuCustomShaderEffectBindings,
  setWgpuCustomShaderEffectBitmapBinding,
  setWgpuCustomShaderEffectUniformBinding,
} from '@flighthq/effects-wgpu/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class WgpuCustomShaderEffectBindings extends Entity {
  declare readonly raw: WgpuCustomShaderEffectBindingsRaw;

  constructor(raw: WgpuCustomShaderEffectBindingsRaw) {
    super(raw);
  }

  static create(uniformByteSize: number): WgpuCustomShaderEffectBindings {
    return new WgpuCustomShaderEffectBindings(createWgpuCustomShaderEffectBindings(uniformByteSize));
  }

  static override from(raw: WgpuCustomShaderEffectBindingsRaw): WgpuCustomShaderEffectBindings {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuCustomShaderEffectBindings(raw);
    if (wrapper instanceof WgpuCustomShaderEffectBindings) return wrapper;
    throw new TypeError('Cannot create WgpuCustomShaderEffectBindings: the entity already has a different wrapper');
  }

  get bitmapInputs(): string[] {
    return this.raw.bitmapInputs;
  }

  set bitmapInputs(value: string[]) {
    this.raw.bitmapInputs = value;
  }

  get uniformByteSize(): number {
    return this.raw.uniformByteSize;
  }

  set uniformByteSize(value: number) {
    this.raw.uniformByteSize = value;
  }

  get uniforms(): { name: string; byteOffset: number; valueCount: number; byteStride: number }[] {
    return this.raw.uniforms;
  }

  set uniforms(value: { name: string; byteOffset: number; valueCount: number; byteStride: number }[]) {
    this.raw.uniforms = value;
  }

  setBitmapBinding(name: string): this {
    setWgpuCustomShaderEffectBitmapBinding(this.raw, name);
    return this;
  }

  setUniformBinding(name: string, byteOffset: number, valueCount: number, byteStride: number): this {
    setWgpuCustomShaderEffectUniformBinding(this.raw, name, byteOffset, valueCount, byteStride);
    return this;
  }
}
