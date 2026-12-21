import type { AudioResourceReference } from '@flighthq/audio/contract';
import type { ImageResourceReference } from '@flighthq/image/contract';
import type {
  LoadScene2DAudioResourcesOptions,
  ResolveScene2DResourcesOptions,
  Scene2DAudioResources,
  Scene2DDocument as Scene2DDocumentRaw,
  Scene2DDocumentImportContext,
  Scene2DDocumentImporterRegistry as Scene2DDocumentImporterRegistryRaw,
  Scene2DResourceCoverageExplanation,
  Scene2DResources,
} from '@flighthq/scene2d-resources/contract';
import {
  createScene2DDocument,
  createScene2DDocumentFromBytes,
  explainScene2DResourceCoverage,
  loadScene2DAudioResources,
  resolveScene2DResources,
} from '@flighthq/scene2d-resources/contract';
import type { Node2D as Node2DRaw, Scene2DSlotReference } from '@flighthq/scene2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Node2D } from './node2D.ts';
import type { Scene2DDocumentImporterRegistry } from './scene2DDocumentImporterRegistry.ts';

export class Scene2DDocument extends Entity {
  declare readonly raw: Scene2DDocumentRaw;

  constructor(raw: Scene2DDocumentRaw) {
    super(raw);
  }

  /**
   * Creates a scene document over `root`. `backgroundColor` is the authored stage color, a packed 0xRRGGBBAA
   * color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`), or null when the source declares none.
   */
  static create(
    root: Node2D | Node2DRaw,
    slots?: Scene2DSlotReference[],
    sourceKind?: string | null,
    backgroundColor?: number | null,
    imageResources?: ImageResourceReference[],
    audioResources?: AudioResourceReference[],
  ): Scene2DDocument {
    return new Scene2DDocument(
      createScene2DDocument(
        root instanceof Entity ? root.raw : root,
        slots,
        sourceKind,
        backgroundColor,
        imageResources,
        audioResources,
      ),
    );
  }

  static createFromBytes(
    source: Uint8Array,
    registry: Scene2DDocumentImporterRegistry | Readonly<Scene2DDocumentImporterRegistryRaw>,
    context?: Readonly<Scene2DDocumentImportContext>,
  ): Scene2DDocument | null {
    const raw = createScene2DDocumentFromBytes(source, registry instanceof Entity ? registry.raw : registry, context);
    return raw === null || raw === undefined ? raw : Scene2DDocument.from(raw);
  }

  static override from(raw: Scene2DDocumentRaw): Scene2DDocument {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Scene2DDocument(raw);
    if (wrapper instanceof Scene2DDocument) return wrapper;
    throw new TypeError('Cannot create Scene2DDocument: the entity already has a different wrapper');
  }

  get audioResources(): AudioResourceReference[] {
    return this.raw.audioResources;
  }

  set audioResources(value: AudioResourceReference[]) {
    this.raw.audioResources = value;
  }

  get backgroundColor(): number | null {
    return this.raw.backgroundColor;
  }

  set backgroundColor(value: number | null) {
    this.raw.backgroundColor = value;
  }

  get imageResources(): ImageResourceReference[] {
    return this.raw.imageResources;
  }

  set imageResources(value: ImageResourceReference[]) {
    this.raw.imageResources = value;
  }

  get root(): Node2D {
    const raw = this.raw.root;
    return Node2D.from(raw);
  }

  set root(value: Node2D | Node2DRaw) {
    this.raw.root = value instanceof Entity ? value.raw : value;
  }

  get slots(): Scene2DSlotReference[] {
    return this.raw.slots;
  }

  set slots(value: Scene2DSlotReference[]) {
    this.raw.slots = value;
  }

  get sourceKind(): string | null {
    return this.raw.sourceKind;
  }

  set sourceKind(value: string | null) {
    this.raw.sourceKind = value;
  }

  explainResourceCoverage(): Scene2DResourceCoverageExplanation {
    return explainScene2DResourceCoverage(this.raw);
  }

  loadAudioResources(options?: Readonly<LoadScene2DAudioResourcesOptions>): Promise<Scene2DAudioResources> {
    return loadScene2DAudioResources(this.raw, options);
  }

  resolveResources(options?: Readonly<ResolveScene2DResourcesOptions>): Scene2DResources {
    return resolveScene2DResources(this.raw, options);
  }
}
