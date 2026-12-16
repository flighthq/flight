import type {
  FlightDocument as FlightDocumentRaw,
  FlightDocumentRefusalExplanation,
  FlightDocumentResourceDescriptor,
  FlightDocumentResourceResolverRegistry,
  FlightDocumentScene,
  FlightDocumentScene2DMaterialization,
  FlightDocumentScene3DMaterialization,
  FlightDocumentSchemaRegistry,
  FlightDocumentText,
} from '@flighthq/scene-document/contract';
import {
  createFlightDocumentScene2DMaterialization,
  createFlightDocumentScene3DMaterialization,
  explainFlightDocumentRefusal,
  explainFlightDocumentScene3DRefusal,
  formatFlightDocumentText,
  getFlightDocumentResourceDependencies,
  parseFlightDocumentText,
} from '@flighthq/scene-document/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class FlightDocument extends Entity {
  declare readonly raw: FlightDocumentRaw;

  constructor(raw: FlightDocumentRaw) {
    super(raw);
  }

  static override from(raw: FlightDocumentRaw): FlightDocument {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FlightDocument(raw);
    if (wrapper instanceof FlightDocument) return wrapper;
    throw new TypeError('Cannot create FlightDocument: the entity already has a different wrapper');
  }

  static parseText(text: FlightDocumentText): FlightDocument | null {
    const raw = parseFlightDocumentText(text);
    return raw === null || raw === undefined ? raw : FlightDocument.from(raw);
  }

  get defaultScene(): number {
    return this.raw.defaultScene;
  }

  set defaultScene(value: number) {
    this.raw.defaultScene = value;
  }

  get resources(): FlightDocumentResourceDescriptor[] {
    return this.raw.resources;
  }

  set resources(value: FlightDocumentResourceDescriptor[]) {
    this.raw.resources = value;
  }

  get scenes(): [FlightDocumentScene, ...FlightDocumentScene[]] {
    return this.raw.scenes;
  }

  set scenes(value: [FlightDocumentScene, ...FlightDocumentScene[]]) {
    this.raw.scenes = value;
  }

  get version(): 1 {
    return this.raw.version;
  }

  set version(value: 1) {
    this.raw.version = value;
  }

  createScene2DMaterialization(
    schemas: Readonly<FlightDocumentSchemaRegistry>,
    resolvers?: Readonly<FlightDocumentResourceResolverRegistry>,
    sceneIndex?: number,
  ): FlightDocumentScene2DMaterialization | null {
    return createFlightDocumentScene2DMaterialization(this.raw, schemas, resolvers, sceneIndex);
  }

  createScene3DMaterialization(
    schemas: Readonly<FlightDocumentSchemaRegistry>,
    resolvers?: Readonly<FlightDocumentResourceResolverRegistry>,
    sceneIndex?: number,
  ): FlightDocumentScene3DMaterialization | null {
    return createFlightDocumentScene3DMaterialization(this.raw, schemas, resolvers, sceneIndex);
  }

  explainRefusal(
    dimension: 'Scene2D' | 'Scene3D',
    schemas: Readonly<FlightDocumentSchemaRegistry>,
    sceneIndex?: number,
  ): FlightDocumentRefusalExplanation | null {
    return explainFlightDocumentRefusal(this.raw, dimension, schemas, sceneIndex);
  }

  explainScene3DRefusal(
    schemas: Readonly<FlightDocumentSchemaRegistry>,
    sceneIndex?: number,
  ): FlightDocumentRefusalExplanation | null {
    return explainFlightDocumentScene3DRefusal(this.raw, schemas, sceneIndex);
  }

  formatText(): FlightDocumentText {
    return formatFlightDocumentText(this.raw);
  }

  getResourceDependencies(
    schemas: Readonly<FlightDocumentSchemaRegistry>,
  ): readonly Readonly<FlightDocumentResourceDescriptor>[] | null {
    return getFlightDocumentResourceDependencies(this.raw, schemas);
  }
}
