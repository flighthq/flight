import type {
  GlCustomAddressMode,
  GlCustomFilterMode,
  GlCustomSamplerDescriptor as GlCustomSamplerDescriptorRaw,
} from '@flighthq/render-gl/contract';
import {
  createGlCustomSamplerDescriptor,
  setGlCustomSamplerDescriptorAddressModes,
  setGlCustomSamplerDescriptorFilters,
  setGlCustomSamplerDescriptorLodBias,
  setGlCustomSamplerDescriptorLodClamps,
  setGlCustomSamplerDescriptorMaxAnisotropy,
} from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class GlCustomSamplerDescriptor extends Entity {
  declare readonly raw: GlCustomSamplerDescriptorRaw;

  constructor(raw: GlCustomSamplerDescriptorRaw) {
    super(raw);
  }

  static create(filter: GlCustomFilterMode, addressMode: GlCustomAddressMode): GlCustomSamplerDescriptor {
    return new GlCustomSamplerDescriptor(createGlCustomSamplerDescriptor(filter, addressMode));
  }

  static override from(raw: GlCustomSamplerDescriptorRaw): GlCustomSamplerDescriptor {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomSamplerDescriptor(raw);
    if (wrapper instanceof GlCustomSamplerDescriptor) return wrapper;
    throw new TypeError('Cannot create GlCustomSamplerDescriptor: the entity already has a different wrapper');
  }

  get addressModeU(): GlCustomAddressMode {
    return this.raw.addressModeU;
  }

  set addressModeU(value: GlCustomAddressMode) {
    this.raw.addressModeU = value;
  }

  get addressModeV(): GlCustomAddressMode {
    return this.raw.addressModeV;
  }

  set addressModeV(value: GlCustomAddressMode) {
    this.raw.addressModeV = value;
  }

  get addressModeW(): GlCustomAddressMode {
    return this.raw.addressModeW;
  }

  set addressModeW(value: GlCustomAddressMode) {
    this.raw.addressModeW = value;
  }

  get lodMaxClamp(): number {
    return this.raw.lodMaxClamp;
  }

  set lodMaxClamp(value: number) {
    this.raw.lodMaxClamp = value;
  }

  get lodMinClamp(): number {
    return this.raw.lodMinClamp;
  }

  set lodMinClamp(value: number) {
    this.raw.lodMinClamp = value;
  }

  get magFilter(): GlCustomFilterMode {
    return this.raw.magFilter;
  }

  set magFilter(value: GlCustomFilterMode) {
    this.raw.magFilter = value;
  }

  get maxAnisotropy(): number {
    return this.raw.maxAnisotropy;
  }

  set maxAnisotropy(value: number) {
    this.raw.maxAnisotropy = value;
  }

  get minFilter(): GlCustomFilterMode {
    return this.raw.minFilter;
  }

  set minFilter(value: GlCustomFilterMode) {
    this.raw.minFilter = value;
  }

  get mipmapFilter(): GlCustomFilterMode {
    return this.raw.mipmapFilter;
  }

  set mipmapFilter(value: GlCustomFilterMode) {
    this.raw.mipmapFilter = value;
  }

  setAddressModes(u: GlCustomAddressMode, v: GlCustomAddressMode, w: GlCustomAddressMode): boolean {
    return setGlCustomSamplerDescriptorAddressModes(this.raw, u, v, w);
  }

  setFilters(magFilter: GlCustomFilterMode, minFilter: GlCustomFilterMode, mipmapFilter: GlCustomFilterMode): boolean {
    return setGlCustomSamplerDescriptorFilters(this.raw, magFilter, minFilter, mipmapFilter);
  }

  setLodBias(bias: number): boolean {
    return setGlCustomSamplerDescriptorLodBias(this.raw, bias);
  }

  setLodClamps(min: number, max: number): boolean {
    return setGlCustomSamplerDescriptorLodClamps(this.raw, min, max);
  }

  setMaxAnisotropy(maxAnisotropy: number): boolean {
    return setGlCustomSamplerDescriptorMaxAnisotropy(this.raw, maxAnisotropy);
  }
}
