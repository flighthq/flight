import type {
  ResourceLoadBytes,
  ResourceLoadCounts,
  ResourceLoadHandle,
  ResourceLoadItem,
  ResourceLoadItemStatus,
  ResourceLoadReport,
  ResourceLoader as ResourceLoaderRaw,
  ResourceLoaderItemSignals,
  ResourceLoaderOptions,
} from '@flighthq/loader/contract';
import {
  cancelResourceLoad,
  createResourceLoader,
  disposeResourceLoader,
  enableResourceLoaderItemSignals,
  getResourceLoadBytes,
  getResourceLoadCounts,
  getResourceLoadItemStatus,
  getResourceLoadProgress,
  pauseResourceLoad,
  queueResourceLoad,
  resetResourceLoader,
  resumeResourceLoad,
  setResourceLoadPriority,
  setResourceLoaderConcurrency,
  startResourceLoad,
} from '@flighthq/loader/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ResourceLoader extends Entity {
  declare readonly raw: ResourceLoaderRaw;

  constructor(raw: ResourceLoaderRaw = createResourceLoader()) {
    super(raw);
  }

  static create(options?: Readonly<ResourceLoaderOptions>): ResourceLoader {
    return new ResourceLoader(createResourceLoader(options));
  }

  static override from(raw: ResourceLoaderRaw): ResourceLoader {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ResourceLoader(raw);
    if (wrapper instanceof ResourceLoader) return wrapper;
    throw new TypeError('Cannot create ResourceLoader: the entity already has a different wrapper');
  }

  get loadBytes(): ResourceLoadBytes {
    return getResourceLoadBytes(this.raw);
  }

  get loadCounts(): ResourceLoadCounts {
    return getResourceLoadCounts(this.raw);
  }

  get onCancel(): Signal<void> {
    return this.raw.onCancel;
  }

  set onCancel(value: Signal<void>) {
    this.raw.onCancel = value;
  }

  get onComplete(): Signal<readonly ResourceLoadReport[]> {
    return this.raw.onComplete;
  }

  set onComplete(value: Signal<readonly ResourceLoadReport[]>) {
    this.raw.onComplete = value;
  }

  get onError(): Signal<readonly [unknown, string]> {
    return this.raw.onError;
  }

  set onError(value: Signal<readonly [unknown, string]>) {
    this.raw.onError = value;
  }

  get onPause(): Signal<void> {
    return this.raw.onPause;
  }

  set onPause(value: Signal<void>) {
    this.raw.onPause = value;
  }

  get onProgress(): Signal<number> {
    return this.raw.onProgress;
  }

  set onProgress(value: Signal<number>) {
    this.raw.onProgress = value;
  }

  get onResume(): Signal<void> {
    return this.raw.onResume;
  }

  set onResume(value: Signal<void>) {
    this.raw.onResume = value;
  }

  cancelLoad(): void {
    cancelResourceLoad(this.raw);
  }

  dispose(): void {
    disposeResourceLoader(this.raw);
  }

  enableItemSignals(): ResourceLoaderItemSignals {
    return enableResourceLoaderItemSignals(this.raw);
  }

  getLoadItemStatus(key: string): ResourceLoadItemStatus {
    return getResourceLoadItemStatus(this.raw, key);
  }

  getLoadProgress(group?: string): number {
    return getResourceLoadProgress(this.raw, group);
  }

  pauseLoad(): void {
    pauseResourceLoad(this.raw);
  }

  queueLoad<T>(item: Readonly<ResourceLoadItem<T>> | (() => Promise<T>)): ResourceLoadHandle<T> {
    return queueResourceLoad(this.raw, item);
  }

  reset(): void {
    resetResourceLoader(this.raw);
  }

  resumeLoad(): void {
    resumeResourceLoad(this.raw);
  }

  setConcurrency(maxConcurrent: number): void {
    setResourceLoaderConcurrency(this.raw, maxConcurrent);
  }

  setLoadPriority(key: string, priority: number): void {
    setResourceLoadPriority(this.raw, key, priority);
  }

  startLoad(): void {
    startResourceLoad(this.raw);
  }
}
