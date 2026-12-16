import type { ImportDiagnostic as ImportDiagnosticRaw } from '@flighthq/importdiagnostics/contract';
import type {
  RiveArtboardImport,
  RiveDocumentImportResult as RiveDocumentImportResultRaw,
  RiveFileAsset,
  RiveImportRegistry as RiveImportRegistryRaw,
} from '@flighthq/scene2d-formats/contract';
import { createRiveDocumentImportResult } from '@flighthq/scene2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { RiveImportRegistry } from './riveImportRegistry.ts';

export class RiveDocumentImportResult extends Entity {
  declare readonly raw: RiveDocumentImportResultRaw;

  constructor(raw: RiveDocumentImportResultRaw) {
    super(raw);
  }

  /**
   * Imports a `.riv` into one display subtree per artboard, reading exactly the core types `registry`
   * understands.
   *
   * A Rive file holds several artboards and names none of them "the" one, so import returns them side
   * by side and leaves the choice to the caller. What each object in the stream becomes is the
   * registry's answer rather than this function's: only a registered type contributes, and a type with
   * no handler is reported instead of quietly becoming an empty container. That is what lets a caller
   * import geometry without paint, or a document without its state machines, and pay for neither.
   */
  static create(
    registry: RiveImportRegistry | RiveImportRegistryRaw,
    source: Readonly<Uint8Array>,
    diagnostics?: ImportDiagnosticRaw[],
  ): RiveDocumentImportResult {
    return new RiveDocumentImportResult(
      createRiveDocumentImportResult(registry instanceof Entity ? registry.raw : registry, source, diagnostics),
    );
  }

  static override from(raw: RiveDocumentImportResultRaw): RiveDocumentImportResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RiveDocumentImportResult(raw);
    if (wrapper instanceof RiveDocumentImportResult) return wrapper;
    throw new TypeError('Cannot create RiveDocumentImportResult: the entity already has a different wrapper');
  }

  get artboards(): RiveArtboardImport[] {
    return this.raw.artboards;
  }

  set artboards(value: RiveArtboardImport[]) {
    this.raw.artboards = value;
  }

  get assets(): RiveFileAsset[] {
    return this.raw.assets;
  }

  set assets(value: RiveFileAsset[]) {
    this.raw.assets = value;
  }
}
