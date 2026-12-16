import type {
  FontResource as FontResourceRaw,
  FontUrl,
  HostFontLoadingCapability,
  HostFontUrlFetchCapability,
} from '@flighthq/font/contract';
import {
  createFontResource,
  loadFontResourceFromBytes,
  loadFontResourceFromName,
  loadFontResourceFromUrl,
  loadFontResourceFromUrlWithFetch,
  loadFontResourceFromUrls,
  loadFontResourceFromUrlsWithFetch,
} from '@flighthq/font/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class FontResource extends Entity {
  declare readonly raw: FontResourceRaw;

  constructor(raw: FontResourceRaw) {
    super(raw);
  }

  static create(family: string): FontResource {
    return new FontResource(createFontResource(family));
  }

  static override from(raw: FontResourceRaw): FontResource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FontResource(raw);
    if (wrapper instanceof FontResource) return wrapper;
    throw new TypeError('Cannot create FontResource: the entity already has a different wrapper');
  }

  get face(): FontFace | null {
    return this.raw.face;
  }

  set face(value: FontFace | null) {
    this.raw.face = value;
  }

  get family(): string {
    return this.raw.family;
  }

  set family(value: string) {
    this.raw.family = value;
  }

  loadFromBytes(hostFontLoading: Readonly<HostFontLoadingCapability>, bytes: Uint8Array): Promise<FontResourceRaw> {
    return loadFontResourceFromBytes(hostFontLoading, this.raw, bytes);
  }

  loadFromName(hostFontLoading: Readonly<HostFontLoadingCapability>): Promise<FontResourceRaw> {
    return loadFontResourceFromName(hostFontLoading, this.raw);
  }

  loadFromUrl(hostFontLoading: Readonly<HostFontLoadingCapability>, url: string): Promise<FontResourceRaw> {
    return loadFontResourceFromUrl(hostFontLoading, this.raw, url);
  }

  loadFromUrls(hostFontLoading: Readonly<HostFontLoadingCapability>, sources: FontUrl[]): Promise<FontResourceRaw> {
    return loadFontResourceFromUrls(hostFontLoading, this.raw, sources);
  }

  loadFromUrlsWithFetch(
    hostFontLoading: Readonly<HostFontLoadingCapability>,
    hostFontUrlFetch: Readonly<HostFontUrlFetchCapability> | null,
    sources: FontUrl[],
  ): Promise<FontResourceRaw> {
    return loadFontResourceFromUrlsWithFetch(hostFontLoading, hostFontUrlFetch, this.raw, sources);
  }

  loadFromUrlWithFetch(
    hostFontLoading: Readonly<HostFontLoadingCapability>,
    hostFontUrlFetch: Readonly<HostFontUrlFetchCapability> | null,
    url: string,
  ): Promise<FontResourceRaw> {
    return loadFontResourceFromUrlWithFetch(hostFontLoading, hostFontUrlFetch, this.raw, url);
  }
}
