import type { PathBooleanKernel } from '@flighthq/path-boolean/contract';
import type {
  Scene2DDocument as Scene2DDocumentRaw,
  Scene2DDocumentFetcher,
  Scene2DDocumentImporter,
  Scene2DDocumentImporterEntry,
  Scene2DDocumentImporterMatcher,
  Scene2DDocumentImporterRegistry as Scene2DDocumentImporterRegistryRaw,
  Scene2DDocumentLoadOptions,
} from '@flighthq/scene2d-resources/contract';
import {
  createScene2DDocumentImporterRegistry,
  loadScene2DDocumentFromUrl,
  registerLottieScene2DDocumentImporter,
  registerRiveScene2DDocumentImporter,
  registerScene2DDocumentImporter,
  registerSvgScene2DDocumentImporter,
  unregisterScene2DDocumentImporter,
} from '@flighthq/scene2d-resources/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Scene2DDocumentImporterRegistry extends Entity {
  declare readonly raw: Scene2DDocumentImporterRegistryRaw;

  constructor(raw: Scene2DDocumentImporterRegistryRaw = createScene2DDocumentImporterRegistry()) {
    super(raw);
  }

  static create(): Scene2DDocumentImporterRegistry {
    return new Scene2DDocumentImporterRegistry(createScene2DDocumentImporterRegistry());
  }

  static override from(raw: Scene2DDocumentImporterRegistryRaw): Scene2DDocumentImporterRegistry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scene2DDocumentImporterRegistry(raw);
    if (wrapper instanceof Scene2DDocumentImporterRegistry) return wrapper;
    throw new TypeError('Cannot create Scene2DDocumentImporterRegistry: the entity already has a different wrapper');
  }

  get entries(): Scene2DDocumentImporterEntry[] {
    return this.raw.entries;
  }

  set entries(value: Scene2DDocumentImporterEntry[]) {
    this.raw.entries = value;
  }

  loadFromUrl(
    url: string,
    fetchDocument: Scene2DDocumentFetcher,
    options?: Readonly<Scene2DDocumentLoadOptions>,
  ): Promise<Scene2DDocumentRaw | null> {
    return loadScene2DDocumentFromUrl(url, this.raw, fetchDocument, options);
  }

  registerImporter(
    kind: string,
    matches: Scene2DDocumentImporterMatcher,
    importDocument: Scene2DDocumentImporter,
  ): void {
    registerScene2DDocumentImporter(this.raw, kind, matches, importDocument);
  }

  registerLottieImporter(): void {
    registerLottieScene2DDocumentImporter(this.raw);
  }

  registerRiveImporter(pathBooleanKernel: Readonly<PathBooleanKernel>): void {
    registerRiveScene2DDocumentImporter(pathBooleanKernel, this.raw);
  }

  registerSvgImporter(): void {
    registerSvgScene2DDocumentImporter(this.raw);
  }

  unregisterImporter(kind: string): boolean {
    return unregisterScene2DDocumentImporter(this.raw, kind);
  }
}
