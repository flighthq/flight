import type { ImportDiagnostic as ImportDiagnosticRaw } from '@flighthq/importdiagnostics/contract';
import type {
  RiveArtboardGraph,
  RiveDocument,
  RiveObjectGraph as RiveObjectGraphRaw,
} from '@flighthq/scene2d-formats/contract';
import { createRiveObjectGraph } from '@flighthq/scene2d-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RiveObjectGraph extends Entity {
  declare readonly raw: RiveObjectGraphRaw;

  constructor(raw: RiveObjectGraphRaw) {
    super(raw);
  }

  static create(document: Readonly<RiveDocument>, diagnostics?: ImportDiagnosticRaw[]): RiveObjectGraph {
    return new RiveObjectGraph(createRiveObjectGraph(document, diagnostics));
  }

  static override from(raw: RiveObjectGraphRaw): RiveObjectGraph {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RiveObjectGraph(raw);
    if (wrapper instanceof RiveObjectGraph) return wrapper;
    throw new TypeError('Cannot create RiveObjectGraph: the entity already has a different wrapper');
  }

  get artboards(): RiveArtboardGraph[] {
    return this.raw.artboards;
  }

  set artboards(value: RiveArtboardGraph[]) {
    this.raw.artboards = value;
  }
}
