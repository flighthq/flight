import type {
  AssetDescriptor,
  AssetGroupLoadOptions,
  AssetLibrary as AssetLibraryRaw,
  AssetLibraryRuntime,
  AssetLoadExplanation,
  AssetLoaderAdapter,
  AssetManifest,
  AssetType,
} from '@flighthq/assets/contract';
import {
  acquireAsset,
  areAssetGuardsEnabled,
  createAssetLibrary,
  disableAssetGuards,
  disposeAssetLibrary,
  enableAssetGuards,
  explainAssetLoad,
  getAsset,
  getAssetGroupIds,
  getAssetIds,
  getAssetRefCount,
  loadAssetGroup,
  registerAssetDescriptor,
  registerAssetLoader,
  registerAssetManifest,
  releaseAsset,
  releaseAssetGroup,
} from '@flighthq/assets/contract';
import type { LogState as LogStateRaw } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { LogState } from './logState.ts';

export class AssetLibrary extends Entity {
  declare readonly raw: AssetLibraryRaw;

  constructor(raw: AssetLibraryRaw = createAssetLibrary()) {
    super(raw);
  }

  static create(): AssetLibrary {
    return new AssetLibrary(createAssetLibrary());
  }

  static override from(raw: AssetLibraryRaw): AssetLibrary {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AssetLibrary(raw);
    if (wrapper instanceof AssetLibrary) return wrapper;
    throw new TypeError('Cannot create AssetLibrary: the entity already has a different wrapper');
  }

  get ids(): readonly string[] {
    return getAssetIds(this.raw);
  }

  get runtime(): AssetLibraryRuntime {
    return this.raw.runtime;
  }

  set runtime(value: AssetLibraryRuntime) {
    this.raw.runtime = value;
  }

  acquire<T = unknown>(id: string): Promise<T> {
    return acquireAsset(this.raw, id);
  }

  areGuardsEnabled(): boolean {
    return areAssetGuardsEnabled(this.raw);
  }

  disableGuards(): void {
    disableAssetGuards(this.raw);
  }

  dispose(): void {
    disposeAssetLibrary(this.raw);
  }

  enableGuards(logState: LogState | LogStateRaw, clock: () => number): void {
    enableAssetGuards(this.raw, logState instanceof Entity ? logState.raw : logState, clock);
  }

  explainLoad(id: string): AssetLoadExplanation {
    return explainAssetLoad(this.raw, id);
  }

  get<T = unknown>(id: string): T | null {
    return getAsset(this.raw, id);
  }

  getGroupIds(name: string): readonly string[] {
    return getAssetGroupIds(this.raw, name);
  }

  getRefCount(id: string): number {
    return getAssetRefCount(this.raw, id);
  }

  loadGroup(name: string, options?: Readonly<AssetGroupLoadOptions>): Promise<void> {
    return loadAssetGroup(this.raw, name, options);
  }

  registerDescriptor(descriptor: Readonly<AssetDescriptor>): void {
    registerAssetDescriptor(this.raw, descriptor);
  }

  registerLoader<T>(type: AssetType, adapter: Readonly<AssetLoaderAdapter<T>>): void {
    registerAssetLoader(this.raw, type, adapter);
  }

  registerManifest(manifest: AssetManifest): void {
    registerAssetManifest(this.raw, manifest);
  }

  release(id: string): void {
    releaseAsset(this.raw, id);
  }

  releaseGroup(name: string): void {
    releaseAssetGroup(this.raw, name);
  }
}
