import type { HostImageSource } from '@flighthq/host/contract';
import type { HostVideoCapability, VideoResource as VideoResourceRaw } from '@flighthq/video/contract';
import {
  createVideoResource,
  destroyVideoResource,
  disposeVideoResource,
  getVideoResourceDuration,
  getVideoResourceHeight,
  getVideoResourceWidth,
  hasVideoResourceElement,
  isVideoResourceEmpty,
  isVideoResourceReady,
} from '@flighthq/video/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class VideoResource extends Entity {
  declare readonly raw: VideoResourceRaw;

  constructor(raw: VideoResourceRaw = createVideoResource()) {
    super(raw);
  }

  static create(element?: HostImageSource, objectUrl?: string, ownsElement?: boolean): VideoResource {
    return new VideoResource(createVideoResource(element, objectUrl, ownsElement));
  }

  static override from(raw: VideoResourceRaw): VideoResource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new VideoResource(raw);
    if (wrapper instanceof VideoResource) return wrapper;
    throw new TypeError('Cannot create VideoResource: the entity already has a different wrapper');
  }

  get element(): HostImageSource | null {
    return this.raw.element;
  }

  set element(value: HostImageSource | null) {
    this.raw.element = value;
  }

  get objectUrl(): string | null {
    return this.raw.objectUrl;
  }

  set objectUrl(value: string | null) {
    this.raw.objectUrl = value;
  }

  get ownsElement(): boolean {
    return this.raw.ownsElement;
  }

  set ownsElement(value: boolean) {
    this.raw.ownsElement = value;
  }

  destroy(hostVideo: Readonly<HostVideoCapability>): void {
    destroyVideoResource(hostVideo, this.raw);
  }

  dispose(hostVideo: Readonly<HostVideoCapability>): void {
    disposeVideoResource(hostVideo, this.raw);
  }

  getDuration(hostVideo: Readonly<HostVideoCapability>): number {
    return getVideoResourceDuration(hostVideo, this.raw);
  }

  getHeight(hostVideo: Readonly<HostVideoCapability>): number {
    return getVideoResourceHeight(hostVideo, this.raw);
  }

  getWidth(hostVideo: Readonly<HostVideoCapability>): number {
    return getVideoResourceWidth(hostVideo, this.raw);
  }

  hasElement(): boolean {
    return hasVideoResourceElement(this.raw);
  }

  isEmpty(hostVideo: Readonly<HostVideoCapability>): boolean {
    return isVideoResourceEmpty(hostVideo, this.raw);
  }

  isReady(hostVideo: Readonly<HostVideoCapability>): boolean {
    return isVideoResourceReady(hostVideo, this.raw);
  }
}
