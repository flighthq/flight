import type { Kind } from '@flighthq/entity/contract';
import type { NodeAny } from '@flighthq/node/contract';
import type {
  FlightDocumentFields as FlightDocumentFieldsRaw,
  FlightDocumentInteractiveStateTransitionDescriptor,
  FlightDocumentInteractiveStates,
  FlightDocumentLayoutBinding,
  FlightDocumentLayoutDescriptor,
  FlightDocumentNode as FlightDocumentNodeRaw,
  FlightDocumentRefusalExplanation,
  FlightDocumentSchemaRegistry,
} from '@flighthq/scene-document/contract';
import {
  checkFlightDocumentInteractiveStates,
  checkFlightDocumentLayoutTargets,
  checkFlightDocumentNodeFields,
  createFlightDocumentLayoutBindings,
} from '@flighthq/scene-document/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { FlightDocumentFields } from './flightDocumentFields.ts';

export class FlightDocumentNode extends Entity {
  declare readonly raw: FlightDocumentNodeRaw;

  constructor(raw: FlightDocumentNodeRaw) {
    super(raw);
  }

  static override from(raw: FlightDocumentNodeRaw): FlightDocumentNode {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof FlightDocumentNode
        ? (new Class(raw) as FlightDocumentNode)
        : new FlightDocumentNode(raw);
    }
    if (wrapper instanceof FlightDocumentNode) return wrapper;
    throw new TypeError('Cannot create FlightDocumentNode: the entity already has a different wrapper');
  }

  get children(): FlightDocumentNodeRaw[] {
    return this.raw.children;
  }

  set children(value: FlightDocumentNodeRaw[]) {
    this.raw.children = value;
  }

  get fields(): FlightDocumentFields {
    const raw = this.raw.fields;
    return FlightDocumentFields.from(raw);
  }

  set fields(value: FlightDocumentFields | FlightDocumentFieldsRaw) {
    this.raw.fields = value instanceof Entity ? value.raw : value;
  }

  get interactiveStates(): FlightDocumentInteractiveStates | null | undefined {
    return this.raw.interactiveStates;
  }

  set interactiveStates(value: FlightDocumentInteractiveStates | null | undefined) {
    this.raw.interactiveStates = value;
  }

  get kind(): Kind {
    return this.raw.kind;
  }

  set kind(value: Kind) {
    this.raw.kind = value;
  }

  get transition(): FlightDocumentInteractiveStateTransitionDescriptor | null | undefined {
    return this.raw.transition;
  }

  set transition(value: FlightDocumentInteractiveStateTransitionDescriptor | null | undefined) {
    this.raw.transition = value;
  }

  checkFields(
    schemas: Readonly<FlightDocumentSchemaRegistry>,
    sceneIndex: number,
    nodePath: string,
  ): FlightDocumentRefusalExplanation | null {
    return checkFlightDocumentNodeFields(this.raw, schemas, sceneIndex, nodePath);
  }

  checkInteractiveStates(
    dimension: 'Scene2D' | 'Scene3D',
    schemas: Readonly<FlightDocumentSchemaRegistry>,
    sceneIndex: number,
    nodePath: string,
  ): FlightDocumentRefusalExplanation | null {
    return checkFlightDocumentInteractiveStates(this.raw, dimension, schemas, sceneIndex, nodePath);
  }

  checkLayoutTargets(
    layouts: readonly Readonly<FlightDocumentLayoutDescriptor>[],
    sceneIndex: number,
  ): FlightDocumentRefusalExplanation | null {
    return checkFlightDocumentLayoutTargets(layouts, this.raw, sceneIndex);
  }

  createLayoutBindings<N extends NodeAny>(
    layouts: readonly Readonly<FlightDocumentLayoutDescriptor>[],
    materializedNodes: ReadonlyMap<Readonly<FlightDocumentNodeRaw>, N>,
  ): FlightDocumentLayoutBinding<N>[] | null {
    return createFlightDocumentLayoutBindings(layouts, this.raw, materializedNodes);
  }
}
